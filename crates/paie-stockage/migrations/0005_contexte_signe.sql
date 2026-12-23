-- Contexte de dossier signé, vérifié en base (ADR-0024).
--
-- L'application ne pose plus `lp.utilisateur_id` ni `lp.dossier_id`, que la base ne lit plus.
-- Elle pose un seul paramètre de transaction, `lp.contexte`, un jeton signé en HMAC-SHA256 :
--
--   v1:<utilisateur>:<dossier, ou vide>:<pid du processus serveur>:<expiration, secondes Unix>:<signature>
--
-- Les identifiants sont des UUID en minuscules avec tirets ; la signature, 64 chiffres
-- hexadécimaux en minuscules, couvre tout ce qui précède le dernier `:`. La clé n'est lisible que
-- par le propriétaire : table `cle_contexte`, sans aucun droit pour lp_execution. Seule
-- `contexte_verifie()`, SECURITY DEFINER, la lit.
--
-- Un jeton absent donne un contexte vide (aucune ligne visible). Un jeton présent mais mal formé,
-- mal signé, posé par une autre session ou expiré lève l'erreur `LPC01` : la requête échoue.
-- L'expiration est comparée à `now()`, l'heure de début de la transaction, prise par la base.

-- Clé de contexte, sous la forme utile au HMAC (RFC 2104) : la clé complétée à 64 octets, puis
-- combinée par OU exclusif avec 0x36 (`cle_interne`) et avec 0x5c (`cle_externe`). Une seule
-- ligne. Écrite par `installer_cle_contexte`, réservée au propriétaire.
CREATE TABLE cle_contexte (
    id smallint PRIMARY KEY CHECK (id = 1),
    cle_interne bytea NOT NULL CHECK (octet_length(cle_interne) = 64),
    cle_externe bytea NOT NULL CHECK (octet_length(cle_externe) = 64),
    installee_le timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE cle_contexte ENABLE ROW LEVEL SECURITY;
ALTER TABLE cle_contexte FORCE ROW LEVEL SECURITY;
REVOKE ALL ON cle_contexte FROM PUBLIC;
-- Le propriétaire seul (et donc les fonctions SECURITY DEFINER) ; aucun autre rôle.
CREATE POLICY cle_contexte_proprietaire ON cle_contexte TO CURRENT_USER
    USING (true);

-- Installe ou remplace la clé de contexte (32 octets). Réservée au propriétaire : aucun droit
-- EXECUTE n'est accordé. Appelée par le lanceur (`stockage migrer`), avec la clé lue dans le
-- fichier `LIBRE_PAIE_CLE_CONTEXTE_FILE`.
CREATE FUNCTION installer_cle_contexte(p_cle bytea) RETURNS void
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
DECLARE
    k bytea;
    i bytea;
    o bytea;
BEGIN
    IF p_cle IS NULL OR octet_length(p_cle) <> 32 THEN
        RAISE EXCEPTION USING ERRCODE = 'LPC02', MESSAGE = 'clé de contexte : 32 octets attendus';
    END IF;
    k := p_cle || pg_catalog.decode(pg_catalog.repeat('00', 32), 'hex');
    i := k;
    o := k;
    FOR n IN 0..63 LOOP
        i := pg_catalog.set_byte(i, n, pg_catalog.get_byte(k, n) # x'36'::int);
        o := pg_catalog.set_byte(o, n, pg_catalog.get_byte(k, n) # x'5c'::int);
    END LOOP;
    INSERT INTO cle_contexte (id, cle_interne, cle_externe) VALUES (1, i, o)
    ON CONFLICT (id) DO UPDATE
        SET cle_interne = EXCLUDED.cle_interne,
            cle_externe = EXCLUDED.cle_externe,
            installee_le = now();
END
$$;

REVOKE ALL ON FUNCTION installer_cle_contexte(bytea) FROM PUBLIC;

-- Contexte vérifié de la transaction : (utilisateur, dossier), tous deux NULL sans jeton.
-- SECURITY DEFINER : seule fonction qui lit `cle_contexte`. Elle ne renvoie jamais rien de la
-- clé ni de la signature attendue. Les deux empreintes comparées sont rehachées : la durée de la
-- comparaison ne renseigne pas sur la signature attendue.
CREATE FUNCTION contexte_verifie(OUT utilisateur uuid, OUT dossier uuid)
    LANGUAGE plpgsql STABLE SECURITY DEFINER
    SET search_path FROM CURRENT
    AS $$
DECLARE
    jeton text := pg_catalog.current_setting('lp.contexte', true);
    uuid_re constant text := '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$';
    p text[];
    corps text;
    ci bytea;
    ce bytea;
    attendue bytea;
BEGIN
    IF jeton IS NULL OR jeton = '' THEN
        RETURN;
    END IF;
    p := pg_catalog.string_to_array(jeton, ':');
    IF pg_catalog.array_length(p, 1) IS DISTINCT FROM 6
       OR p[1] IS DISTINCT FROM 'v1'
       OR p[2] !~ uuid_re
       OR (p[3] <> '' AND p[3] !~ uuid_re)
       OR p[4] !~ '^[1-9][0-9]{0,9}$'
       OR p[5] !~ '^[1-9][0-9]{0,17}$'
       OR p[6] !~ '^[0-9a-f]{64}$' THEN
        RAISE EXCEPTION USING ERRCODE = 'LPC01',
            MESSAGE = 'contexte de dossier refusé : jeton mal formé';
    END IF;
    SELECT c.cle_interne, c.cle_externe INTO ci, ce FROM cle_contexte c WHERE c.id = 1;
    IF ci IS NULL OR ce IS NULL THEN
        RAISE EXCEPTION USING ERRCODE = 'LPC01',
            MESSAGE = 'contexte de dossier refusé : clé de contexte absente de la base';
    END IF;
    corps := pg_catalog.left(jeton, pg_catalog.length(jeton) - 65);
    attendue := pg_catalog.sha256(ce || pg_catalog.sha256(ci || pg_catalog.convert_to(corps, 'UTF8')));
    IF pg_catalog.sha256(attendue) <> pg_catalog.sha256(pg_catalog.decode(p[6], 'hex')) THEN
        RAISE EXCEPTION USING ERRCODE = 'LPC01',
            MESSAGE = 'contexte de dossier refusé : signature invalide';
    END IF;
    IF p[4]::bigint <> pg_catalog.pg_backend_pid() THEN
        RAISE EXCEPTION USING ERRCODE = 'LPC01',
            MESSAGE = 'contexte de dossier refusé : jeton d''une autre session';
    END IF;
    IF p[5]::numeric < pg_catalog.date_part('epoch', pg_catalog.now())::numeric THEN
        RAISE EXCEPTION USING ERRCODE = 'LPC01',
            MESSAGE = 'contexte de dossier refusé : jeton expiré';
    END IF;
    utilisateur := p[2]::uuid;
    dossier := NULLIF(p[3], '')::uuid;
END
$$;

REVOKE ALL ON FUNCTION contexte_verifie() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION contexte_verifie() TO lp_execution;

-- Le contexte lu par `dossier_courant()` et par toutes les politiques est désormais celui du
-- jeton vérifié, et lui seul.
CREATE OR REPLACE FUNCTION utilisateur_courant() RETURNS uuid
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$ SELECT (contexte_verifie()).utilisateur $$;

CREATE OR REPLACE FUNCTION dossier_demande() RETURNS uuid
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$ SELECT (contexte_verifie()).dossier $$;
