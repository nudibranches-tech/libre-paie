-- Saisie des dossiers depuis l'application : paramètres du dossier, de l'établissement et de
-- la paie du salarié, et création d'un dossier par un membre de cabinet.
--
-- Les trois tables suivent la règle des tables métier : clé `dossier_id`, RLS forcée,
-- politique `dossier_courant`, aucune suppression. Elles ne portent aucune donnée
-- nominative : nom, prénoms et NIR restent chiffrés dans `salarie`.
--
-- Code SQLSTATE : 42501 pour une création de dossier refusée (contexte absent ou non
-- autorisé), comme `creer_cle_dossier`.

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

-- Paie du salarié : emploi, classification et entrées du moteur (JSON, sans donnée
-- nominative : salarié, contrat, variables et cumuls du mois en cours).
CREATE TABLE salarie_paie (
    dossier_id uuid NOT NULL,
    salarie_id uuid NOT NULL,
    emploi text NOT NULL CHECK (length(emploi) BETWEEN 1 AND 200),
    position text NOT NULL CHECK (length(position) BETWEEN 1 AND 20),
    coefficient integer NOT NULL CHECK (coefficient BETWEEN 1 AND 9999),
    entrees jsonb NOT NULL CHECK (jsonb_typeof(entrees) = 'object'),
    connu_a timestamptz NOT NULL,
    variables_confirmees boolean NOT NULL,
    PRIMARY KEY (dossier_id, salarie_id),
    FOREIGN KEY (dossier_id, salarie_id) REFERENCES salarie (dossier_id, id)
);

ALTER TABLE dossier_parametres ENABLE ROW LEVEL SECURITY;
ALTER TABLE dossier_parametres FORCE ROW LEVEL SECURITY;
ALTER TABLE etablissement_parametres ENABLE ROW LEVEL SECURITY;
ALTER TABLE etablissement_parametres FORCE ROW LEVEL SECURITY;
ALTER TABLE salarie_paie ENABLE ROW LEVEL SECURITY;
ALTER TABLE salarie_paie FORCE ROW LEVEL SECURITY;

CREATE POLICY dossier_courant ON dossier_parametres TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON etablissement_parametres TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON salarie_paie TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));

-- Aucune clé n'est modifiable ; aucune suppression.
GRANT SELECT, INSERT ON dossier_parametres, etablissement_parametres, salarie_paie TO lp_execution;
GRANT UPDATE (adresse, idcc, convention, categorie_effectif, categorie_effectif_hs,
              regularisation_rgdu, periode, cycle)
    ON dossier_parametres TO lp_execution;
GRANT UPDATE (nom, naf, commune_libelle, commune_insee, territoire, assujetti_versement_mobilite,
              horaire_collectif_mensuel, at_mp_taux, at_mp_source)
    ON etablissement_parametres TO lp_execution;
GRANT UPDATE (emploi, position, coefficient, entrees, connu_a, variables_confirmees)
    ON salarie_paie TO lp_execution;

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
    INSERT INTO dossier (id, siren, raison_sociale) VALUES (d, p_siren, p_raison_sociale);
    PERFORM set_config('lp.dossier_cree', '', true);
    INSERT INTO mandat (cabinet_id, dossier_id) VALUES (p_cabinet, d);
    RETURN d;
END
$$;

REVOKE ALL ON FUNCTION creer_dossier(uuid, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION creer_dossier(uuid, text, text) TO lp_execution;
