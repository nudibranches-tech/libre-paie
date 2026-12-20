-- Saisie des dossiers depuis l'application (ADR-0018) : paramètres du dossier et de
-- l'établissement (données de l'entreprise, en clair), documents chiffrés (données personnelles
-- et de paie), création d'un dossier par un membre de cabinet, unicité du SIREN par cabinet.
--
-- Les trois tables suivent la règle des tables métier : clé `dossier_id`, RLS forcée,
-- politique `dossier_courant`, aucune suppression. Aucune donnée personnelle en clair : nom,
-- prénoms et NIR sont chiffrés dans `salarie`, tout le reste du salarié dans `document_chiffre`.
--
-- Codes SQLSTATE : 42501 pour une création de dossier refusée (contexte absent ou non
-- autorisé), comme `creer_cle_dossier` ; LPD01 pour un document refusé (objet étranger au
-- dossier, version non consécutive).

-- Paramètres du dossier employeur. `periode` est le mois de paie en cours (AAAA-MM),
-- `cycle` l'état de sa saisie.
CREATE TABLE dossier_parametres (
    dossier_id uuid PRIMARY KEY REFERENCES dossier (id),
    -- Lignes d'adresse du siège : 1 à 4 chaînes non vides de 200 caractères au plus.
    adresse jsonb NOT NULL CHECK (
        jsonb_typeof(adresse) = 'array'
        AND jsonb_array_length(adresse) BETWEEN 1 AND 4
        AND NOT jsonb_path_exists(adresse, '$[*] ? (@.type() != "string")')
        AND NOT jsonb_path_exists(adresse,
            '$[*] ? (@.type() == "string" && !(@ like_regex "^.{1,200}$" flag "s"))')),
    idcc text CHECK (idcc ~ '^[0-9]{4}$'),
    convention text NOT NULL CHECK (length(convention) BETWEEN 1 AND 200),
    categorie_effectif text NOT NULL CHECK (categorie_effectif IN ('moins_de_50', '50_et_plus')),
    categorie_effectif_hs text NOT NULL
        CHECK (categorie_effectif_hs IN ('moins_de_20', '20_et_plus')),
    regularisation_rgdu text NOT NULL CHECK (regularisation_rgdu IN ('progressive', 'annuelle')),
    assujetti_forfait_social boolean NOT NULL,
    periode text NOT NULL CHECK (periode ~ '^[0-9]{4}-(0[1-9]|1[0-2])$'),
    cycle text NOT NULL CHECK (cycle IN ('saisie', 'calcule'))
);

-- Paramètres d'un établissement. Nombres décimaux positifs, 64 caractères au plus.
CREATE TABLE etablissement_parametres (
    dossier_id uuid NOT NULL,
    etablissement_id uuid NOT NULL,
    nom text NOT NULL CHECK (length(nom) BETWEEN 1 AND 200),
    naf text NOT NULL CHECK (naf ~ '^[0-9]{4}[A-Z]$'),
    commune_libelle text NOT NULL CHECK (length(commune_libelle) BETWEEN 1 AND 200),
    commune_insee text NOT NULL CHECK (commune_insee ~ '^([0-9]{2}|2A|2B)[0-9]{3}$'),
    territoire text NOT NULL CHECK (territoire ~ '^[a-z_]{1,40}$'),
    assujetti_versement_mobilite boolean NOT NULL,
    horaire_collectif_mensuel text CHECK (horaire_collectif_mensuel IS NULL OR (
        length(horaire_collectif_mensuel) <= 64
        AND horaire_collectif_mensuel ~ '^(0|[1-9][0-9]*)(\.[0-9]{1,12})?$')),
    at_mp_taux text CHECK (at_mp_taux IS NULL OR (
        length(at_mp_taux) <= 64 AND at_mp_taux ~ '^(0|[1-9][0-9]*)(\.[0-9]{1,12})?$')),
    at_mp_source text CHECK (at_mp_source IS NULL OR length(at_mp_source) BETWEEN 1 AND 300),
    CHECK ((at_mp_taux IS NULL) = (at_mp_source IS NULL)),
    PRIMARY KEY (dossier_id, etablissement_id),
    FOREIGN KEY (dossier_id, etablissement_id) REFERENCES etablissement (dossier_id, id)
);

-- Documents chiffrés d'un dossier (ADR-0018) : données personnelles et de paie (fiche de paie
-- d'un salarié, données déclaratives de la DSN, paramétrage et comptes de congés). Contenu chiffré
-- par la DEK du dossier ; données associées : dossier, nature, objet, version. En ajout seul : une
-- écriture ajoute la version suivante, jamais de modification d'une colonne chiffrée (ADR-0015).
-- L'effacement (destruction de la DEK) les rend illisibles.
CREATE TABLE document_chiffre (
    dossier_id uuid NOT NULL REFERENCES dossier (id),
    nature text NOT NULL
        CHECK (nature IN ('paie_salarie', 'parametres_dsn', 'parametrage_conges', 'compte_conges',
                          'contrats_psc', 'clotures')),
    objet uuid NOT NULL,
    version integer NOT NULL CHECK (version >= 1),
    contenu_chiffre bytea NOT NULL CHECK (octet_length(contenu_chiffre) BETWEEN 29 AND 1048576),
    cree_le timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (dossier_id, nature, objet, version)
);

-- L'objet d'un document de salarié est un salarié du même dossier ; celui d'un document de
-- dossier est le dossier lui-même. La version écrite suit la dernière (1, 2, 3…).
CREATE FUNCTION document_avant_insertion() RETURNS trigger
    LANGUAGE plpgsql SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
BEGIN
    IF NEW.nature IN ('paie_salarie', 'compte_conges') THEN
        IF NOT EXISTS (SELECT 1 FROM salarie s WHERE s.dossier_id = NEW.dossier_id AND s.id = NEW.objet) THEN
            RAISE EXCEPTION USING ERRCODE = 'LPD01', MESSAGE = 'document : salarié inconnu du dossier';
        END IF;
    ELSIF NEW.objet IS DISTINCT FROM NEW.dossier_id THEN
        RAISE EXCEPTION USING ERRCODE = 'LPD01', MESSAGE = 'document : objet différent du dossier';
    END IF;
    IF NEW.version <> coalesce((SELECT max(d.version) FROM document_chiffre d
            WHERE d.dossier_id = NEW.dossier_id AND d.nature = NEW.nature AND d.objet = NEW.objet), 0) + 1 THEN
        RAISE EXCEPTION USING ERRCODE = 'LPD01', MESSAGE = 'document : version non consécutive';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER objet_et_version BEFORE INSERT ON document_chiffre
    FOR EACH ROW EXECUTE FUNCTION document_avant_insertion();
CREATE TRIGGER ajout_seul BEFORE UPDATE OR DELETE ON document_chiffre
    FOR EACH ROW EXECUTE FUNCTION refuser_modification();
CREATE TRIGGER ajout_seul_troncature BEFORE TRUNCATE ON document_chiffre
    FOR EACH STATEMENT EXECUTE FUNCTION refuser_modification();
REVOKE ALL ON FUNCTION document_avant_insertion() FROM PUBLIC;

-- Unicité du SIREN par cabinet créateur, et non dans toute la base : un cabinet n'apprend rien
-- des dossiers des autres (ni oracle d'existence, ni SIREN « réservé » par un autre cabinet).
-- Les dossiers existants reçoivent le cabinet de leur premier mandat ; un dossier sans mandat
-- fait échouer la migration (échec fermé).
ALTER TABLE dossier ADD COLUMN cabinet_createur uuid REFERENCES cabinet (id);
UPDATE dossier d SET cabinet_createur = (
    SELECT m.cabinet_id FROM mandat m WHERE m.dossier_id = d.id ORDER BY m.debut, m.id LIMIT 1);
ALTER TABLE dossier ALTER COLUMN cabinet_createur SET NOT NULL;
ALTER TABLE dossier DROP CONSTRAINT dossier_siren_key;
ALTER TABLE dossier ADD CONSTRAINT dossier_cabinet_siren UNIQUE (cabinet_createur, siren);

ALTER TABLE dossier_parametres ENABLE ROW LEVEL SECURITY;
ALTER TABLE dossier_parametres FORCE ROW LEVEL SECURITY;
ALTER TABLE etablissement_parametres ENABLE ROW LEVEL SECURITY;
ALTER TABLE etablissement_parametres FORCE ROW LEVEL SECURITY;
ALTER TABLE document_chiffre ENABLE ROW LEVEL SECURITY;
ALTER TABLE document_chiffre FORCE ROW LEVEL SECURITY;

CREATE POLICY dossier_courant ON dossier_parametres TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON etablissement_parametres TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON document_chiffre TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));

-- Aucune clé n'est modifiable ; aucune suppression.
GRANT SELECT, INSERT ON dossier_parametres, etablissement_parametres, document_chiffre TO lp_execution;
GRANT UPDATE (adresse, idcc, convention, categorie_effectif, categorie_effectif_hs,
              regularisation_rgdu, periode, cycle, assujetti_forfait_social)
    ON dossier_parametres TO lp_execution;
GRANT UPDATE (nom, naf, commune_libelle, commune_insee, territoire, assujetti_versement_mobilite,
              horaire_collectif_mensuel, at_mp_taux, at_mp_source)
    ON etablissement_parametres TO lp_execution;

-- Création d'un dossier par le propriétaire, dans la seule fonction `creer_dossier` : la
-- politique `dossier_courant` exige un mandat, qui ne peut exister avant le dossier (clé
-- étrangère). Cette politique n'admet que l'insertion par le propriétaire (jamais
-- lp_execution, qui n'a d'ailleurs aucun INSERT sur `dossier`) de la ligne dont la fonction a
-- posé l'identifiant dans `lp.dossier_cree`, local à la transaction.
CREATE POLICY creation_dossier ON dossier FOR INSERT TO CURRENT_USER
    WITH CHECK (id = nullif(current_setting('lp.dossier_cree', true), '')::uuid);

-- Crée un dossier (SIREN, raison sociale) et le mandat du cabinet `p_cabinet` sur lui.
-- SECURITY DEFINER (propriétaire, soumis à la RLS par FORCE). Refuse si l'utilisateur du
-- contexte est absent, désactivé, ou n'est pas membre actif du cabinet avec un rôle
-- `cabinet_admin` ou `cabinet_gestionnaire`. Le mandat commence à `now()` : il passe la
-- politique `mandat_parties` et ouvre le dossier au contexte dès cette transaction.
CREATE FUNCTION creer_dossier(p_cabinet uuid, p_siren text, p_raison_sociale text) RETURNS uuid
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path FROM CURRENT
    AS $$
DECLARE
    u uuid := utilisateur_courant();
    d uuid := gen_random_uuid();
BEGIN
    IF u IS NULL OR p_cabinet IS NULL
       OR NOT EXISTS (SELECT 1 FROM utilisateur t WHERE t.id = u AND t.desactive_le IS NULL)
       OR NOT EXISTS (
           SELECT 1 FROM appartenance a
           WHERE a.utilisateur_id = u AND a.cabinet_id = p_cabinet AND a.revoque_le IS NULL
             AND a.role IN ('cabinet_admin', 'cabinet_gestionnaire')) THEN
        RAISE EXCEPTION USING ERRCODE = '42501',
            MESSAGE = 'création de dossier : contexte absent ou non autorisé';
    END IF;
    PERFORM set_config('lp.dossier_cree', d::text, true);
    INSERT INTO dossier (id, siren, raison_sociale, cabinet_createur)
    VALUES (d, p_siren, p_raison_sociale, p_cabinet);
    PERFORM set_config('lp.dossier_cree', '', true);
    INSERT INTO mandat (cabinet_id, dossier_id) VALUES (p_cabinet, d);
    RETURN d;
END
$$;

REVOKE ALL ON FUNCTION creer_dossier(uuid, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION creer_dossier(uuid, text, text) TO lp_execution;
