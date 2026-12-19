-- Intégrité : tables en ajout seul, chaîne du registre, cycle de vie de la clé de
-- dossier, cohérence SIREN/SIRET et règles d'insertion des surcharges (ADR-0009).
--
-- Codes SQLSTATE propres :
--   LPA01  modification ou suppression refusée sur une table en ajout seul ;
--   LPR01  entrée de registre mal chaînée ou empreinte fausse ;
--   LPK01  clé de dossier détruite ou modification interdite ;
--   LPE01  SIRET incohérent avec le SIREN du dossier ;
--   LPS01  surcharge refusée (annulation d'annulation, départage impossible).

CREATE FUNCTION refuser_modification() RETURNS trigger
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
BEGIN
    RAISE EXCEPTION USING
        ERRCODE = 'LPA01',
        MESSAGE = format('table %s en ajout seul : %s refusé', TG_TABLE_NAME, TG_OP);
END
$$;

CREATE TRIGGER ajout_seul BEFORE UPDATE OR DELETE ON registre
    FOR EACH ROW EXECUTE FUNCTION refuser_modification();
CREATE TRIGGER ajout_seul_troncature BEFORE TRUNCATE ON registre
    FOR EACH STATEMENT EXECUTE FUNCTION refuser_modification();
CREATE TRIGGER ajout_seul BEFORE UPDATE OR DELETE ON parametre_surcharge
    FOR EACH ROW EXECUTE FUNCTION refuser_modification();
CREATE TRIGGER ajout_seul_troncature BEFORE TRUNCATE ON parametre_surcharge
    FOR EACH STATEMENT EXECUTE FUNCTION refuser_modification();
CREATE TRIGGER ajout_seul BEFORE UPDATE OR DELETE ON parametre_validation
    FOR EACH ROW EXECUTE FUNCTION refuser_modification();
CREATE TRIGGER ajout_seul_troncature BEFORE TRUNCATE ON parametre_validation
    FOR EACH STATEMENT EXECUTE FUNCTION refuser_modification();

-- Empreinte v1 d'une entrée du registre. Encodage (tous entiers en gros-boutiste) :
--   "libre-paie/registre/v1" | dossier_id (16 o) | sequence (i64)
--   | longueur nature (i32) | nature (UTF-8) | enregistre_le en µs Unix (i64)
--   | longueur contenu (i32) | contenu_chiffre | prev_hash (32 o)
-- Le Rust (`registre::empreinte`) calcule la même valeur ; un test le vérifie.
CREATE FUNCTION registre_empreinte(
    p_dossier uuid, p_sequence bigint, p_nature text, p_enregistre_le timestamptz,
    p_contenu bytea, p_prev bytea
) RETURNS bytea
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
    SELECT sha256(
        convert_to('libre-paie/registre/v1', 'UTF8')
        || uuid_send(p_dossier)
        || int8send(p_sequence)
        || int4send(octet_length(convert_to(p_nature, 'UTF8')))
        || convert_to(p_nature, 'UTF8')
        || int8send((extract(epoch FROM p_enregistre_le) * 1000000)::bigint)
        || int4send(octet_length(p_contenu))
        || p_contenu
        || p_prev)
    $$;

CREATE FUNCTION registre_avant_insertion() RETURNS trigger
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
DECLARE
    attendu bytea;
BEGIN
    IF NEW.sequence = 1 THEN
        attendu := decode(repeat('00', 32), 'hex');
    ELSE
        SELECT r.hash INTO attendu FROM registre r
        WHERE r.dossier_id = NEW.dossier_id AND r.sequence = NEW.sequence - 1;
        IF NOT FOUND THEN
            RAISE EXCEPTION USING ERRCODE = 'LPR01',
                MESSAGE = format('registre : entrée %s sans prédécesseur', NEW.sequence);
        END IF;
    END IF;
    IF NEW.prev_hash IS DISTINCT FROM attendu THEN
        RAISE EXCEPTION USING ERRCODE = 'LPR01',
            MESSAGE = format('registre : prev_hash faux pour l''entrée %s', NEW.sequence);
    END IF;
    IF NEW.hash IS DISTINCT FROM registre_empreinte(
        NEW.dossier_id, NEW.sequence, NEW.nature, NEW.enregistre_le,
        NEW.contenu_chiffre, NEW.prev_hash) THEN
        RAISE EXCEPTION USING ERRCODE = 'LPR01',
            MESSAGE = format('registre : empreinte fausse pour l''entrée %s', NEW.sequence);
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER chainage BEFORE INSERT ON registre
    FOR EACH ROW EXECUTE FUNCTION registre_avant_insertion();

-- Clé de dossier : création, ré-enveloppement (rotation de KEK) ou destruction.
-- Une clé détruite ne revit pas ; la ligne n'est jamais supprimée.
CREATE FUNCTION cle_dossier_avant_modification() RETURNS trigger
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION USING ERRCODE = 'LPK01', MESSAGE = 'clé de dossier : suppression refusée';
    END IF;
    IF OLD.dek_enveloppee IS NULL THEN
        RAISE EXCEPTION USING ERRCODE = 'LPK01', MESSAGE = 'clé de dossier détruite : modification refusée';
    END IF;
    IF NEW.dossier_id IS DISTINCT FROM OLD.dossier_id OR NEW.cree_le IS DISTINCT FROM OLD.cree_le THEN
        RAISE EXCEPTION USING ERRCODE = 'LPK01', MESSAGE = 'clé de dossier : champ immuable';
    END IF;
    -- L'instant de destruction est celui de la base, jamais celui de l'appelant.
    IF NEW.dek_enveloppee IS NULL THEN
        NEW.detruite_le := now();
    END IF;
    -- Remplacer une DEK vivante n'est admis que pour une rotation de KEK (empreinte changée).
    IF NEW.dek_enveloppee IS NOT NULL AND NEW.kek_empreinte IS NOT DISTINCT FROM OLD.kek_empreinte
       AND NEW.dek_enveloppee IS DISTINCT FROM OLD.dek_enveloppee THEN
        RAISE EXCEPTION USING ERRCODE = 'LPK01',
            MESSAGE = 'clé de dossier : remplacement refusé hors rotation de KEK';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER cycle_de_vie BEFORE UPDATE OR DELETE ON cle_dossier
    FOR EACH ROW EXECUTE FUNCTION cle_dossier_avant_modification();
CREATE TRIGGER sans_troncature BEFORE TRUNCATE ON cle_dossier
    FOR EACH STATEMENT EXECUTE FUNCTION refuser_modification();

-- Création de la DEK du dossier du contexte. SECURITY DEFINER (propriétaire, toujours soumis
-- à la RLS par FORCE) : lp_execution n'a aucun droit d'écriture sur cle_dossier. Refuse
-- si le contexte n'est pas autorisé, ou si le dossier a déjà une clé, vivante ou détruite.
CREATE FUNCTION creer_cle_dossier(p_dek_enveloppee bytea, p_kek_empreinte text) RETURNS void
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path FROM CURRENT
    AS $$
DECLARE
    d uuid := dossier_courant();
BEGIN
    IF d IS NULL THEN
        RAISE EXCEPTION USING ERRCODE = '42501', MESSAGE = 'clé de dossier : contexte absent ou non autorisé';
    END IF;
    IF p_dek_enveloppee IS NULL OR octet_length(p_dek_enveloppee) <> 61
       OR p_kek_empreinte IS NULL OR p_kek_empreinte !~ '^[0-9a-f]{16}$' THEN
        RAISE EXCEPTION USING ERRCODE = 'LPK01', MESSAGE = 'clé de dossier : enveloppe ou empreinte mal formée';
    END IF;
    IF EXISTS (SELECT 1 FROM cle_dossier c WHERE c.dossier_id = d) THEN
        RAISE EXCEPTION USING ERRCODE = 'LPK01', MESSAGE = 'clé de dossier : le dossier a déjà une clé';
    END IF;
    INSERT INTO cle_dossier (dossier_id, dek_enveloppee, kek_empreinte)
    VALUES (d, p_dek_enveloppee, p_kek_empreinte);
END
$$;

-- Le SIRET commence par le SIREN du dossier.
CREATE FUNCTION etablissement_siret() RETURNS trigger
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM dossier d
        WHERE d.id = NEW.dossier_id AND d.siren = left(NEW.siret, 9)) THEN
        RAISE EXCEPTION USING ERRCODE = 'LPE01',
            MESSAGE = 'le SIRET ne correspond pas au SIREN du dossier';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER siret_du_dossier BEFORE INSERT OR UPDATE ON etablissement
    FOR EACH ROW EXECUTE FUNCTION etablissement_siret();

-- Surcharges : on n'annule pas une annulation ; deux entrées de même clé, d'effets
-- qui se recouvrent et de même `saisi_le` sont refusées (départage, ADR-0009).
CREATE FUNCTION parametre_surcharge_avant_insertion() RETURNS trigger
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
BEGIN
    -- L'instant de connaissance est celui de la base, tronqué à la seconde (ADR-0009 r2) :
    -- l'appelant ne peut ni antidater ni postdater une saisie.
    NEW.saisi_le := date_trunc('second', now());
    IF NEW.annule IS NOT NULL THEN
        IF EXISTS (
            SELECT 1 FROM parametre_surcharge s
            WHERE s.dossier_id = NEW.dossier_id AND s.id = NEW.annule AND s.annule IS NOT NULL) THEN
            RAISE EXCEPTION USING ERRCODE = 'LPS01', MESSAGE = 'on n''annule pas une annulation';
        END IF;
        RETURN NEW;
    END IF;
    IF EXISTS (
        SELECT 1 FROM parametre_surcharge s
        WHERE s.dossier_id = NEW.dossier_id
          AND s.annule IS NULL
          AND s.identifiant = NEW.identifiant
          AND s.portee = NEW.portee
          AND s.etablissement_id IS NOT DISTINCT FROM NEW.etablissement_id
          AND s.cle = NEW.cle
          AND s.saisi_le = NEW.saisi_le
          AND daterange(s.effet_debut, s.effet_fin, '[]')
              && daterange(NEW.effet_debut, NEW.effet_fin, '[]')) THEN
        RAISE EXCEPTION USING ERRCODE = 'LPS01',
            MESSAGE = 'surcharge indépartageable : même clé, effets recouvrants, même saisi_le';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER regles_adr_0009 BEFORE INSERT ON parametre_surcharge
    FOR EACH ROW EXECUTE FUNCTION parametre_surcharge_avant_insertion();

-- Rang d'un avis, propre au dossier : 1, 2, 3… Les ajouts d'un dossier sont sérialisés.
CREATE FUNCTION parametre_validation_rang() RETURNS trigger
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(hashtextextended('lp.validation:' || NEW.dossier_id::text, 0));
    SELECT coalesce(max(v.rang), 0) + 1 INTO NEW.rang
    FROM parametre_validation v WHERE v.dossier_id = NEW.dossier_id;
    RETURN NEW;
END
$$;

CREATE TRIGGER rang_du_dossier BEFORE INSERT ON parametre_validation
    FOR EACH ROW EXECUTE FUNCTION parametre_validation_rang();

REVOKE ALL ON FUNCTION
    refuser_modification(), registre_empreinte(uuid, bigint, text, timestamptz, bytea, bytea),
    registre_avant_insertion(), cle_dossier_avant_modification(),
    etablissement_siret(), parametre_surcharge_avant_insertion(),
    parametre_validation_rang(), creer_cle_dossier(bytea, text), tranches_valides(jsonb)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION creer_cle_dossier(bytea, text) TO lp_execution;
-- Évaluée par la contrainte CHECK de parametre_surcharge, avec les droits de l'appelant.
GRANT EXECUTE ON FUNCTION tranches_valides(jsonb) TO lp_execution;
GRANT EXECUTE ON FUNCTION registre_empreinte(uuid, bigint, text, timestamptz, bytea, bytea)
    TO lp_execution;
