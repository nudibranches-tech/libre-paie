-- Contexte de tenant et RLS forcée (ADR-0005).
--
-- Le contexte est posé par transaction (`set_config(..., true)`, équivalent de
-- `SET LOCAL`) : `lp.utilisateur_id` et `lp.dossier_id`. Le dossier n'est accessible
-- que si l'utilisateur y a un rôle employeur actif, ou appartient à un cabinet qui
-- détient un mandat actif sur ce dossier : non révoqué, commencé (`debut <= now()`) et non
-- échu (`fin` absente ou future). L'heure est celle de la base, jamais celle de l'appelant.
-- Sinon `dossier_courant()` vaut NULL et
-- aucune ligne n'est visible ni insérable. Un identifiant mal formé lève une erreur.

CREATE FUNCTION utilisateur_courant() RETURNS uuid
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$ SELECT nullif(current_setting('lp.utilisateur_id', true), '')::uuid $$;

CREATE FUNCTION dossier_demande() RETURNS uuid
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$ SELECT nullif(current_setting('lp.dossier_id', true), '')::uuid $$;

-- Les rôles `salarie` ne donnent pas accès au dossier entier (échec fermé).
CREATE FUNCTION dossier_courant() RETURNS uuid
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path FROM CURRENT
    AS $$
    SELECT c.d
    FROM (SELECT dossier_demande() AS d, utilisateur_courant() AS u) AS c
    WHERE c.d IS NOT NULL
      AND c.u IS NOT NULL
      AND EXISTS (SELECT 1 FROM utilisateur t WHERE t.id = c.u AND t.desactive_le IS NULL)
      AND (
        EXISTS (
            SELECT 1 FROM appartenance a
            WHERE a.utilisateur_id = c.u AND a.dossier_id = c.d AND a.revoque_le IS NULL
              AND a.role IN ('employeur_admin', 'employeur_gestionnaire'))
        OR EXISTS (
            SELECT 1 FROM appartenance a
            JOIN mandat m ON m.cabinet_id = a.cabinet_id
            WHERE a.utilisateur_id = c.u AND m.dossier_id = c.d
              AND a.revoque_le IS NULL AND m.revoque_le IS NULL
              AND m.debut <= now() AND (m.fin IS NULL OR now() < m.fin))
      )
    $$;

REVOKE ALL ON FUNCTION utilisateur_courant(), dossier_demande(), dossier_courant() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION utilisateur_courant(), dossier_demande(), dossier_courant() TO lp_execution;

-- RLS activée et FORCÉE : elle s'applique aussi au propriétaire.
ALTER TABLE cabinet ENABLE ROW LEVEL SECURITY;
ALTER TABLE cabinet FORCE ROW LEVEL SECURITY;
ALTER TABLE dossier ENABLE ROW LEVEL SECURITY;
ALTER TABLE dossier FORCE ROW LEVEL SECURITY;
ALTER TABLE utilisateur ENABLE ROW LEVEL SECURITY;
ALTER TABLE utilisateur FORCE ROW LEVEL SECURITY;
ALTER TABLE appartenance ENABLE ROW LEVEL SECURITY;
ALTER TABLE appartenance FORCE ROW LEVEL SECURITY;
ALTER TABLE mandat ENABLE ROW LEVEL SECURITY;
ALTER TABLE mandat FORCE ROW LEVEL SECURITY;
ALTER TABLE etablissement ENABLE ROW LEVEL SECURITY;
ALTER TABLE etablissement FORCE ROW LEVEL SECURITY;
ALTER TABLE salarie ENABLE ROW LEVEL SECURITY;
ALTER TABLE salarie FORCE ROW LEVEL SECURITY;
ALTER TABLE cle_dossier ENABLE ROW LEVEL SECURITY;
ALTER TABLE cle_dossier FORCE ROW LEVEL SECURITY;
ALTER TABLE parametre_surcharge ENABLE ROW LEVEL SECURITY;
ALTER TABLE parametre_surcharge FORCE ROW LEVEL SECURITY;
ALTER TABLE parametre_validation ENABLE ROW LEVEL SECURITY;
ALTER TABLE parametre_validation FORCE ROW LEVEL SECURITY;
ALTER TABLE registre ENABLE ROW LEVEL SECURITY;
ALTER TABLE registre FORCE ROW LEVEL SECURITY;

-- Les politiques ne s'appliquent qu'à lp_execution et au propriétaire (CURRENT_USER, ici
-- lp_migrations, soumis à la RLS par FORCE) : tout autre rôle sans BYPASSRLS ne voit rien.

-- Tables d'autorisation : chacun ne voit que ce qui le concerne.
CREATE POLICY utilisateur_soi ON utilisateur TO lp_execution, CURRENT_USER
    USING (id = (SELECT utilisateur_courant()));

CREATE POLICY appartenance_soi ON appartenance TO lp_execution, CURRENT_USER
    USING (utilisateur_id = (SELECT utilisateur_courant()));

CREATE POLICY cabinet_membre ON cabinet TO lp_execution, CURRENT_USER
    USING (id IN (
        SELECT a.cabinet_id FROM appartenance a
        WHERE a.utilisateur_id = (SELECT utilisateur_courant()) AND a.revoque_le IS NULL));

-- Un cabinet voit ses mandats en cours (liste des dossiers, sans donnée nominative) ;
-- un employeur voit tous les mandats donnés sur son dossier.
CREATE POLICY mandat_parties ON mandat TO lp_execution, CURRENT_USER
    USING (
        (cabinet_id IN (
            SELECT a.cabinet_id FROM appartenance a
            WHERE a.utilisateur_id = (SELECT utilisateur_courant()) AND a.revoque_le IS NULL)
         AND revoque_le IS NULL AND debut <= now() AND (fin IS NULL OR now() < fin))
        OR dossier_id IN (
            SELECT a.dossier_id FROM appartenance a
            WHERE a.utilisateur_id = (SELECT utilisateur_courant()) AND a.revoque_le IS NULL
              AND a.role IN ('employeur_admin', 'employeur_gestionnaire')));

-- Tables métier : le dossier du contexte, autorisé, et lui seul.
CREATE POLICY dossier_courant ON dossier TO lp_execution, CURRENT_USER
    USING (id = (SELECT dossier_courant()))
    WITH CHECK (id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON etablissement TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON salarie TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON cle_dossier TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON parametre_surcharge TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON parametre_validation TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));
CREATE POLICY dossier_courant ON registre TO lp_execution, CURRENT_USER
    USING (dossier_id = (SELECT dossier_courant()))
    WITH CHECK (dossier_id = (SELECT dossier_courant()));

-- Droits de lp_execution. Aucun DELETE ni TRUNCATE nulle part. La création des
-- cabinets, dossiers, utilisateurs, rôles et mandats est une opération
-- d'administration qui ne passe pas par lp_execution.
GRANT SELECT ON cabinet, utilisateur, appartenance, mandat TO lp_execution;
GRANT SELECT ON dossier TO lp_execution;
GRANT UPDATE (raison_sociale) ON dossier TO lp_execution;
GRANT SELECT, INSERT ON etablissement TO lp_execution;
GRANT SELECT, INSERT ON salarie TO lp_execution;
-- Aucune colonne chiffrée n'est modifiable : remettre un ancien chiffré valide (même dossier,
-- table, colonne et ligne) passerait le déchiffrement. Avant d'ouvrir ce droit, versionner la
-- donnée dans les données associées (ADR-0015).
GRANT UPDATE (etablissement_id, matricule) ON salarie TO lp_execution;
-- Clé de dossier : lecture seule pour l'application. La création passe par la fonction
-- creer_cle_dossier (0003), qui refuse si une clé existe déjà ; la destruction
-- (effacement RGPD) est réservée à lp_administration.
GRANT SELECT ON cle_dossier TO lp_execution;
GRANT SELECT (dossier_id, detruite_le) ON cle_dossier TO lp_administration;
GRANT UPDATE (dek_enveloppee, detruite_le) ON cle_dossier TO lp_administration;
CREATE POLICY administration_effacement ON cle_dossier TO lp_administration
    USING (true)
    WITH CHECK (dek_enveloppee IS NULL AND detruite_le IS NOT NULL);
GRANT SELECT, INSERT ON parametre_surcharge, parametre_validation TO lp_execution;
GRANT SELECT, INSERT ON registre TO lp_execution;
