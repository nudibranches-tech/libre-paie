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

  Chaque rôle est vérifié au démarrage par une liste blanche **fermée** (`verifier_role_*`) : tout ce qui n'y figure pas est refusé. Elle couvre aussi les paramètres par défaut qui s'appliquent au rôle (seuls des délais sont admis) et les grands objets, qui échappent à la RLS (aucun grand objet présent, `lo_compat_privileges` désactivé). Ces deux points sont précisés par l'[ADR-0016](ADR-0016-liste-blanche-postgresql-gere.md), pour rester compatibles avec un PostgreSQL géré. Le lanceur de migrations refuse un autre rôle que `lp_migrations`, ou ce rôle s'il est superutilisateur ou `BYPASSRLS`.
- **Contexte tenant transactionnel, posé par l'application** : utilisateur et dossier sont posés par `set_config(..., true)` dans la transaction. La base n'authentifie pas ce contexte : elle le **déclare**, ne le prouve pas. Ce que la base garantit, c'est que, pour un couple (utilisateur, dossier) donné, seules les lignes de ce dossier sont visibles ou insérables, et seulement si cet utilisateur actif y a un rôle employeur actif ou un mandat de cabinet en cours (`dossier_courant()`). Ce qui protège un dossier contre un autre :
  - la RLS forcée, contre une requête oubliée ou mal filtrée de l'application ;
  - le fait que l'application ne pose le contexte qu'à partir d'un utilisateur authentifié, avec des requêtes paramétrées seulement ;
  - la remise à zéro complète de la session à chaque emprunt du pool : transaction restée ouverte (annulée), curseurs, abonnements, verrous consultatifs, paramètres, rôle courant, objets temporaires.

  Le contexte est désormais un jeton signé que la base vérifie ([ADR-0024](ADR-0024-contexte-dossier-signe.md)) : une session `lp_execution` compromise sans la clé de contexte ne pose plus le contexte d'un autre couple. Voir le modèle de menaces `docs/securite/stockage-menaces.md`.
- **Chiffrement d'enveloppe** :
  - la KEK fait 256 bits et vient d'un fichier en mode `0400` ou `0600` ;
  - chaque dossier a sa DEK, enveloppée par la KEK en AES-256-GCM ;
  - chaque champ est chiffré avec un nonce aléatoire de 96 bits et des données associées (dossier, table, colonne, ligne) ;
  - aucune colonne chiffrée n'est modifiable par l'application. Les données associées ne portent pas de version : un ancien chiffré de la même cellule passerait le déchiffrement. **Toute future mise à jour d'une donnée chiffrée exige d'abord une version dans les données associées**, ou une trace de chaque modification dans le registre, avant d'accorder le droit `UPDATE` ;
  - la KEK est lue sur un seul descripteur, ouvert sans blocage (`O_NONBLOCK` : un FIFO est refusé au lieu de bloquer le démarrage), avec le type et le mode vérifiés sur ce descripteur et une lecture bornée ;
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
  - la vérification des rôles ne compare ni les expressions des politiques RLS, ni le corps des fonctions et la fonction liée à chaque déclencheur ;
  - le contexte tenant n'était pas signé : couvert depuis par l'[ADR-0024](ADR-0024-contexte-dossier-signe.md) (jeton signé, vérifié en base) ;
  - un rôle peut changer son propre mot de passe, et aucun droit ne l'interdit ;
  - il n'y a pas de KMS, et la rotation de la KEK n'est pas implémentée.
