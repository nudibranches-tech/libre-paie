-- Schéma multi-tenant de libre-paie (ADR-0005).
-- Exécuté par `lp_migrations`, qui devient propriétaire de tous les objets.
-- `lp_execution` (application) et `lp_administration` (effacement RGPD, jamais utilisé par
-- l'application) ne sont ni superutilisateurs, ni BYPASSRLS, ni membres du rôle propriétaire :
-- la migration refuse de s'appliquer sinon (échec fermé).

DO $garde$
DECLARE
    r record;
    nom text;
BEGIN
    FOREACH nom IN ARRAY ARRAY['lp_execution', 'lp_administration'] LOOP
        IF current_user = nom THEN
            RAISE EXCEPTION 'les migrations ne doivent pas être lancées par %', nom;
        END IF;
        SELECT rolsuper, rolbypassrls INTO r FROM pg_catalog.pg_roles WHERE rolname = nom;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'le rôle % n''existe pas', nom;
        END IF;
        IF r.rolsuper OR r.rolbypassrls THEN
            RAISE EXCEPTION '% est superutilisateur ou BYPASSRLS : refus', nom;
        END IF;
        IF pg_catalog.pg_has_role(nom, current_user, 'MEMBER') THEN
            RAISE EXCEPTION '% est membre du rôle propriétaire : refus', nom;
        END IF;
    END LOOP;
END
$garde$;

-- Le schéma cible est créé par le lanceur de migrations, qui le place en tête du search_path
-- de chaque migration (`<schéma>, pg_catalog, pg_temp`) : les objets ci-dessous y sont créés, et
-- chaque fonction fige ce chemin (`SET search_path FROM CURRENT`).
DO $droits$
BEGIN
    EXECUTE format('REVOKE ALL ON SCHEMA %I FROM PUBLIC', current_schema());
    EXECUTE format('GRANT USAGE ON SCHEMA %I TO lp_execution, lp_administration', current_schema());
END
$droits$;

-- Hiérarchie : cabinet → dossier employeur (SIREN) → établissement (SIRET) → salarié.

CREATE TABLE cabinet (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    denomination text NOT NULL CHECK (length(denomination) BETWEEN 1 AND 200),
    cree_le timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE dossier (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    siren text NOT NULL UNIQUE CHECK (siren ~ '^[0-9]{9}$'),
    raison_sociale text NOT NULL CHECK (length(raison_sociale) BETWEEN 1 AND 200),
    cree_le timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE utilisateur (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    sujet_oidc text NOT NULL UNIQUE CHECK (length(sujet_oidc) BETWEEN 1 AND 255),
    desactive_le timestamptz
);

-- Rôle d'un utilisateur, soit dans un cabinet, soit dans un dossier employeur.
CREATE TABLE appartenance (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    utilisateur_id uuid NOT NULL REFERENCES utilisateur (id),
    cabinet_id uuid REFERENCES cabinet (id),
    dossier_id uuid REFERENCES dossier (id),
    role text NOT NULL,
    cree_le timestamptz NOT NULL DEFAULT now(),
    revoque_le timestamptz,
    CHECK ((cabinet_id IS NULL) <> (dossier_id IS NULL)),
    CHECK (
        (cabinet_id IS NOT NULL AND role IN ('cabinet_admin', 'cabinet_gestionnaire'))
        OR (dossier_id IS NOT NULL AND role IN ('employeur_admin', 'employeur_gestionnaire', 'salarie'))
    )
);
CREATE INDEX appartenance_utilisateur ON appartenance (utilisateur_id);

-- Mandat d'un cabinet sur un dossier employeur.
CREATE TABLE mandat (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    cabinet_id uuid NOT NULL REFERENCES cabinet (id),
    dossier_id uuid NOT NULL REFERENCES dossier (id),
    debut timestamptz NOT NULL DEFAULT now(),
    fin timestamptz,
    revoque_le timestamptz,
    CHECK (fin IS NULL OR fin > debut)
);
CREATE INDEX mandat_cabinet ON mandat (cabinet_id);
CREATE INDEX mandat_dossier ON mandat (dossier_id);

CREATE TABLE etablissement (
    dossier_id uuid NOT NULL REFERENCES dossier (id),
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    siret text NOT NULL CHECK (siret ~ '^[0-9]{14}$'),
    cree_le timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (dossier_id, id),
    UNIQUE (dossier_id, siret)
);

-- Les champs nominatifs sont chiffrés par la clé du dossier (AES-256-GCM).
CREATE TABLE salarie (
    dossier_id uuid NOT NULL,
    id uuid NOT NULL,
    etablissement_id uuid NOT NULL,
    matricule text NOT NULL CHECK (length(matricule) BETWEEN 1 AND 64),
    nom_chiffre bytea NOT NULL,
    prenoms_chiffre bytea NOT NULL,
    nir_chiffre bytea NOT NULL,
    iban_chiffre bytea,
    cree_le timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (dossier_id, id),
    UNIQUE (dossier_id, matricule),
    FOREIGN KEY (dossier_id, etablissement_id) REFERENCES etablissement (dossier_id, id)
);

-- Clé de données du dossier (DEK), enveloppée par la KEK. NULL = détruite (effacement).
CREATE TABLE cle_dossier (
    dossier_id uuid PRIMARY KEY REFERENCES dossier (id),
    dek_enveloppee bytea,
    kek_empreinte text NOT NULL,
    cree_le timestamptz NOT NULL DEFAULT now(),
    detruite_le timestamptz,
    CHECK ((dek_enveloppee IS NULL) = (detruite_le IS NOT NULL))
);

-- Tranches d'un barème (ADR-0009 r2) : tableau non vide d'objets {borne_inf, borne_sup?, valeur},
-- bornes décimales, valeur décimale ou fraction, 64 caractères au plus chacune.
CREATE FUNCTION tranches_valides(t jsonb) RETURNS boolean
    LANGUAGE sql IMMUTABLE STRICT
    SET search_path FROM CURRENT
    AS $$
    SELECT jsonb_typeof(t) = 'array' AND jsonb_array_length(t) >= 1 AND NOT EXISTS (
        SELECT 1 FROM jsonb_array_elements(t) AS e(x)
        WHERE jsonb_typeof(x) <> 'object'
           OR EXISTS (SELECT 1 FROM jsonb_object_keys(x) AS k(c)
                      WHERE c NOT IN ('borne_inf', 'borne_sup', 'valeur'))
           OR jsonb_typeof(x -> 'borne_inf') IS DISTINCT FROM 'string'
           OR jsonb_typeof(x -> 'valeur') IS DISTINCT FROM 'string'
           OR (x ? 'borne_sup' AND jsonb_typeof(x -> 'borne_sup') <> 'string')
           OR length(x ->> 'borne_inf') > 64 OR length(x ->> 'valeur') > 64
           OR length(coalesce(x ->> 'borne_sup', '')) > 64
           OR (x ->> 'borne_inf') !~ '^-?(0|[1-9][0-9]*)(\.[0-9]{1,12})?$'
           OR (x ? 'borne_sup' AND (x ->> 'borne_sup') !~ '^-?(0|[1-9][0-9]*)(\.[0-9]{1,12})?$')
           OR (x ->> 'valeur') !~
               '^(-?(0|[1-9][0-9]*)(\.[0-9]{1,12})?|-?(0|[1-9][0-9]*)/[1-9][0-9]*)$')
    $$;

-- Surcharges de paramètres de portée tenant (dossier) ou établissement : mêmes champs
-- que les entrées `[[valeur]]` du référentiel (ADR-0009).
CREATE TABLE parametre_surcharge (
    dossier_id uuid NOT NULL REFERENCES dossier (id),
    id text NOT NULL CHECK (length(id) BETWEEN 1 AND 200),
    identifiant text CHECK (identifiant ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    portee text CHECK (portee IN ('tenant', 'etablissement')),
    etablissement_id uuid,
    cle jsonb,
    effet_debut date,
    effet_fin date,
    publie_le date,
    -- Fixé par la base (déclencheur) : now() tronqué à la seconde (ADR-0009 r2).
    saisi_le timestamptz NOT NULL,
    saisi_par text NOT NULL CHECK (length(saisi_par) BETWEEN 1 AND 200),
    -- Nombre (décimal ou fraction, ADR-0009 r2) ou booléen, 64 caractères au plus. Les
    -- paramètres de type `texte` ne sont pas surchargeables en base (échec fermé).
    valeur text CHECK (valeur IS NULL OR (length(valeur) <= 64 AND valeur ~
        '^(-?(0|[1-9][0-9]*)(\.[0-9]{1,12})?|-?(0|[1-9][0-9]*)/[1-9][0-9]*|vrai|faux)$')),
    tranches jsonb CHECK (tranches IS NULL OR tranches_valides(tranches)),
    annule text,
    source_reference text NOT NULL CHECK (length(source_reference) >= 1),
    source_url text NOT NULL,
    source_consulte_le date NOT NULL,
    PRIMARY KEY (dossier_id, id),
    FOREIGN KEY (dossier_id, etablissement_id) REFERENCES etablissement (dossier_id, id),
    FOREIGN KEY (dossier_id, annule) REFERENCES parametre_surcharge (dossier_id, id),
    CHECK (
        -- Annulation : seulement id, annule, saisi_le, saisi_par et source.
        (annule IS NOT NULL AND identifiant IS NULL AND portee IS NULL AND etablissement_id IS NULL
            AND cle IS NULL AND effet_debut IS NULL AND effet_fin IS NULL AND publie_le IS NULL
            AND valeur IS NULL AND tranches IS NULL)
        OR
        (annule IS NULL AND identifiant IS NOT NULL AND portee IS NOT NULL AND cle IS NOT NULL
            AND jsonb_typeof(cle) = 'object' AND effet_debut IS NOT NULL AND publie_le IS NOT NULL
            AND (effet_fin IS NULL OR effet_fin >= effet_debut)
            AND ((valeur IS NULL) <> (tranches IS NULL))
            AND (tranches IS NULL OR jsonb_typeof(tranches) = 'array')
            AND ((portee = 'etablissement') = (etablissement_id IS NOT NULL)))
    )
);

-- Avis de relecture : une valeur n'est jamais modifiée, on ajoute un avis.
CREATE TABLE parametre_validation (
    dossier_id uuid NOT NULL,
    -- Rang d'insertion propre au dossier (déclencheur) : aucune séquence partagée entre tenants.
    rang integer NOT NULL CHECK (rang >= 1),
    valeur_id text NOT NULL,
    relu_par text NOT NULL CHECK (length(relu_par) BETWEEN 1 AND 200),
    relu_le date NOT NULL,
    primaire boolean NOT NULL,
    avis text NOT NULL CHECK (avis IN ('conforme', 'non_conforme')),
    PRIMARY KEY (dossier_id, rang),
    FOREIGN KEY (dossier_id, valeur_id) REFERENCES parametre_surcharge (dossier_id, id)
);

-- Registre append-only, chaîné par dossier. `hash` = SHA-256 de l'encodage v1
-- (voir registre_empreinte) ; `prev_hash` = `hash` de l'entrée précédente,
-- 32 octets nuls pour la première.
CREATE TABLE registre (
    dossier_id uuid NOT NULL REFERENCES dossier (id),
    sequence bigint NOT NULL CHECK (sequence >= 1),
    nature text NOT NULL CHECK (nature ~ '^[a-z][a-z0-9_]{0,63}$'),
    enregistre_le timestamptz NOT NULL,
    contenu_chiffre bytea NOT NULL,
    prev_hash bytea NOT NULL CHECK (octet_length(prev_hash) = 32),
    hash bytea NOT NULL CHECK (octet_length(hash) = 32),
    PRIMARY KEY (dossier_id, sequence),
    UNIQUE (dossier_id, hash),
    UNIQUE (dossier_id, prev_hash)
);
