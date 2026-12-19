# ADR-0015 : stockage PostgreSQL multi-tenant

- Statut : acceptée
- Précise : [ADR-0005](ADR-0005-architecture.md)

## Contexte
L'ADR-0005 fixe le principe : PostgreSQL, RLS forcée, une clé par dossier employeur, un registre append-only chaîné. Il reste à décider comment l'appliquer, et comment prouver l'étanchéité sur un vrai PostgreSQL sans base distante.

## Décision
- **Trois rôles**, aucun superutilisateur ni `BYPASSRLS` :
  - `lp_migrations` est propriétaire du schéma et reste soumis à la RLS (`FORCE ROW LEVEL SECURITY`) ;
  - `lp_execution` est le seul rôle de l'application. Il reçoit une liste blanche exacte de droits ;
  - `lp_administration` ne sert qu'à l'effacement, en détruisant la DEK.

  Chaque rôle est vérifié au démarrage par une liste blanche **fermée** (`verifier_role_*`) : tout ce qui n'y figure pas est refusé.
- **Contexte tenant transactionnel** : utilisateur et dossier posés par `set_config(..., true)` dans la transaction, puis contrôlés en base (appartenance ou mandat en cours). Le pool remet la session à zéro à chaque emprunt.
- **Chiffrement d'enveloppe** :
  - la KEK fait 256 bits et vient d'un fichier en mode `0400` ou `0600` ;
  - chaque dossier a sa DEK, enveloppée par la KEK en AES-256-GCM ;
  - chaque champ est chiffré avec un nonce aléatoire de 96 bits et des données associées (dossier, table, colonne, ligne) ;
  - l'effacement détruit la DEK.
- **Registre** :
  - chaque entrée a pour empreinte SHA-256 un encodage v1 à longueurs préfixées (`src/registre.rs`), calculé à l'identique en Rust et en SQL. Le déclencheur refuse une entrée mal chaînée ;
  - aucune modification ni suppression n'est possible par l'application.
- **Tests** : les tests `tenant_*` et `sec_*` tournent sur un PostgreSQL jetable, local, dans un conteneur. Le harnais crée ce conteneur et le détruit à la fin du processus de test, quelle qu'en soit la cause. Il se connecte avec les rôles réels. Les recettes :
  - `just test-pg` échoue sans moteur de conteneurs ;
  - `just ci` lance ces tests si un moteur est disponible. Sinon, il les ignore en le disant.
- **Pas de crate `testcontainers`.** Toutes ses versions dépendent d'`async-trait`, que `deny.toml` refuse. Le harnais pilote directement le moteur de conteneurs (`docker` ou `podman`). Adopter `testcontainers` demanderait de modifier `deny.toml`, ce qui est une décision des mainteneurs.

## Conséquences
- L'étanchéité repose sur la RLS et sur les tests, pas sur le typage.
- Limites connues, suivies dans des issues :
  - la troncature en queue du registre n'est pas détectée sans ancrage externe de la tête ;
  - `enregistre_le` n'est pas contraint par la base ;
  - la vérification des rôles ne compare pas les expressions des politiques RLS ;
  - il n'y a pas de KMS, et la rotation de la KEK n'est pas implémentée.
