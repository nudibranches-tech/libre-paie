# Contexte de dossier signé (ADR-0024)

- Une fonction, une politique ou une requête qui a besoin du contexte le lit par `utilisateur_courant()`, `dossier_demande()` ou `dossier_courant()`, jamais par `current_setting('lp.…')` : seul le jeton vérifié par `contexte_verifie()` fait foi. Un nouveau paramètre `lp.*` lu par une politique est un contournement de la signature.
- Une fonction `SECURITY DEFINER` fige son chemin (`SET search_path FROM CURRENT`, `pg_temp` en dernier) et qualifie par `pg_catalog.` les fonctions qu'elle appelle ; un test montre qu'un objet temporaire du même nom ne la détourne pas.
- Aucun droit de `lp_execution` ni de `lp_administration` sur `cle_contexte` ou `installer_cle_contexte` ; toute nouvelle table qui porte un secret suit le même modèle (RLS forcée, politique du propriétaire seul) et entre dans la liste blanche.
- Un test d'attaque du contexte a son contrôle positif **sur la même connexion** : le vrai jeton y ouvre le dossier visé.
