# paie-stockage

Accès aux données : PostgreSQL, isolation par tenant (RLS forcée), chiffrement par
dossier, registre append-only chaîné, surcharges de paramètres.

## Décisions d'architecture
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : PostgreSQL, RLS forcée, registre
  append-only, clé par dossier, frontière d'isolation = dossier employeur.
- [ADR-0015](../../docs/adr/ADR-0015-stockage-postgresql.md) : trois rôles, contexte
  transactionnel, enveloppe KEK/DEK, encodage du registre, tests sur PostgreSQL jetable.
- [ADR-0007](../../docs/adr/ADR-0007-referentiel-bitemporel.md) et
  [ADR-0009](../../docs/adr/ADR-0009-format-referentiel.md) (révision 2) : surcharges de
  paramètres de portée `tenant` et `etablissement`, mêmes champs et même règle de lecture.
- [ADR-0008](../../docs/adr/ADR-0008-montant-et-types-geles.md) : identifiants
  `DossierId`, `EtablissementId`. L'étanchéité ne repose pas sur le typage : elle repose sur
  la RLS et sur les tests ci-dessous.

## Modèle

```mermaid
erDiagram
    CABINET ||--o{ MANDAT : detient
    DOSSIER ||--o{ MANDAT : accorde
    DOSSIER ||--|{ ETABLISSEMENT : "SIRET"
    ETABLISSEMENT ||--o{ SALARIE : affecte
    UTILISATEUR ||--o{ APPARTENANCE : "role"
    APPARTENANCE }o--o| CABINET : "cabinet_*"
    APPARTENANCE }o--o| DOSSIER : "employeur_* ou salarie"
    DOSSIER ||--o| CLE_DOSSIER : "DEK enveloppee"
    DOSSIER ||--o{ REGISTRE : "chaine prev_hash/hash"
    DOSSIER ||--o{ PARAMETRE_SURCHARGE : "ADR-0009"
    PARAMETRE_SURCHARGE ||--o{ PARAMETRE_VALIDATION : avis
    DOSSIER ||--o| DOSSIER_PARAMETRES : "periode, cycle"
    ETABLISSEMENT ||--o| ETABLISSEMENT_PARAMETRES : "NAF, commune, AT/MP"
    SALARIE ||--o| SALARIE_PAIE : "contrat, variables (JSON)"
```

Migrations : `migrations/0001_schema.sql`, `0002_contexte_rls.sql`, `0003_integrite.sql` et
`0004_saisie.sql`.
Elles sont embarquées dans le binaire et appliquées par `appliquer_migrations(conn, schéma)`,
dans le **schéma cible** (`paie` en production, `NomSchema::paie()`). Le lanceur crée le schéma et
fixe, pour chaque migration, `search_path = "<schéma>", pg_catalog, pg_temp`. Les migrations ne
qualifient aucun objet, et chaque fonction fige ce chemin (`SET search_path FROM CURRENT`). Les
connexions de la crate reçoivent le même chemin dès l'ouverture : `pg_temp` en dernier, `public`
absent. Le journal et l'empreinte SHA-256 de chaque migration vivent dans `<schéma>_migrations`.
Une migration modifiée après son application est refusée. Le lanceur **refuse un schéma cible ou
de journal qui existe sans appartenir à `lp_migrations`** (`SchemaUsurpe`) : un rôle qui a le droit
`CREATE` sur la base aurait pu y préparer des objets que les migrations utiliseraient. Il
**refuse aussi de migrer sous un autre rôle que `lp_migrations`, ou si ce rôle est
superutilisateur ou `BYPASSRLS`** (`RoleNonConforme`).

## Rôles

| Rôle | Usage | Droits |
|---|---|---|
| `lp_migrations` | migrations, à la main | propriétaire de tout le schéma `paie`, **soumis à la RLS** (`FORCE`) |
| `lp_execution` | l'application, seul rôle qu'elle reçoit | liste blanche exacte (`LISTE_EXECUTION`) |
| `lp_administration` | effacement RGPD, à la main, jamais par l'application | lit `dossier_id`/`detruite_le` de `cle_dossier` et ne peut écrire qu'une destruction de DEK |

- La migration 1 refuse de s'appliquer si `lp_execution` ou `lp_administration` est
  superutilisateur, `BYPASSRLS` ou membre du rôle propriétaire.
- Les politiques RLS ne s'appliquent qu'à `lp_execution` et au propriétaire. Tout autre rôle
  sans `BYPASSRLS` ne voit rien.
- **`verifier_role_execution`** et **`verifier_role_administration`**
  contrôlent chacun son rôle, connecté avec ce rôle. Chacun a sa propre **liste blanche
  fermée** ; tout ce qui n'y figure pas est refusé :
  - attributs : ni `SUPERUSER`, ni `CREATEROLE`, ni `CREATEDB`, ni `REPLICATION`, ni
    `BYPASSRLS`, et `NOINHERIT` ;
  - appartenances (`pg_auth_members`) : le rôle n'est membre d'aucun rôle, même de façon
    transitive, et aucun rôle n'est membre de lui ;
  - privilèges **effectifs** (directs, hérités ou accordés à `PUBLIC`) : bases (`CREATE` et
    `TEMPORARY` sur aucune base de l'instance ; `CONNECT` exigé sur la base courante),
    tablespaces, schémas, tables, colonnes, séquences et fonctions de tous les schémas non
    système ;
  - ACL explicites accordées au rôle ou à `PUBLIC` : types, privilèges par défaut et
    privilèges sur paramètres (`GRANT SET` / `ALTER SYSTEM`). Ces derniers sont décisifs :
    `SET session_replication_role` couperait tous les déclencheurs d'intégrité ;
  - propriété : le rôle ne possède aucun objet ;
  - paramètres par défaut (`pg_db_role_setting`) qui s'appliquent à ses sessions, qu'ils
    soient posés sur le rôle (`ALTER ROLE … SET`, permis au rôle sur lui-même), sur la base
    ou pour tous les rôles : seuls `statement_timeout`, `idle_in_transaction_session_timeout`
    et `lock_timeout` sont admis (ADR-0016) ;
  - grands objets, qui échappent à la RLS : aucun grand objet dans la base,
    `lo_compat_privileges` désactivé. L'exécution des fonctions `lo_*` n'est pas vérifiée
    (ADR-0016) ;
  - catalogue : ensemble exact des tables, RLS forcée, ensemble exact des politiques, de leurs
    rôles (jamais `PUBLIC`) et de la condition d'effacement, déclencheurs de garantie actifs.

  Pour `lp_administration`, la liste ne contient que `SELECT (dossier_id, detruite_le)` et
  `UPDATE (dek_enveloppee, detruite_le)` sur `cle_dossier`.

  La vérification est séparée en deux : `collecter` relève les faits du catalogue, et
  `analyser`, une fonction pure, les compare à la liste blanche. Les configurations qu'aucun rôle
  de test ne peut poser (privilège sur paramètre, appartenance, attributs) sont ainsi testées sur
  un état simulé, en plus des attaques réelles posées dans le conteneur de test.
- **Aucune exception.** La vérification est stricte et générique : aucun profil d'hébergeur,
  aucun écart toléré. Un déploiement conforme demande donc : rôles `NOINHERIT`, `TEMPORARY` et
  `CREATE` retirés à `PUBLIC` sur toutes les bases, aucun `CREATE` sur `public` ni sur le
  schéma de libre-paie pour les rôles vérifiés, aucun privilège qui les vise, aucun paramètre
  par défaut hors des trois délais admis, aucun grand objet, `lo_compat_privileges` désactivé.
  Rien de cela n'exige un superutilisateur : un administrateur de PostgreSQL géré suffit
  (ADR-0016).
  Une plateforme qui accorde d'office l'un de ces droits, sans qu'on puisse le retirer, ne
  convient pas.
- **Limite** : un rôle peut toujours changer son propre mot de passe (`ALTER ROLE … PASSWORD`) ;
  aucun droit PostgreSQL ne l'interdit et la liste blanche ne le voit pas. Un attaquant qui
  tient une session `lp_execution` peut donc couper l'application (déni de service) ou se
  ménager un accès durable avec le même rôle, sans gagner de droit.

## Saisie depuis l'application (migration 4)
- **`dossier_parametres`**, **`etablissement_parametres`** : données de l'**entreprise** saisies
  dans l'interface, en clair (adresse, convention, catégories d'effectif, période et cycle du
  mois ; désignation, NAF, commune, territoire, versement mobilité, horaire collectif, taux
  AT/MP et sa notification). Mêmes règles que les autres tables métier : clé `dossier_id`, clés
  étrangères composites, RLS forcée, politique `dossier_courant`. `lp_execution` y a `SELECT`,
  `INSERT` et `UPDATE` sur les seules colonnes non clés ; aucune suppression. La base contrôle
  les valeurs codées et la grammaire des nombres (`CHECK`).
- **`document_chiffre`** (ADR-0018) : **toute donnée personnelle ou de paie** hors identité :
  fiche de paie du salarié, données déclaratives DSN, paramétrage et comptes de congés
  (`NatureDocument`). Contenu chiffré par la DEK du dossier (AES-256-GCM), opaque pour cette
  crate (`TransactionDossier::{lire_document, lire_documents, ecrire_document}`). Données
  associées : `libre-paie/document/v1`, dossier, nature, objet (salarié ou dossier), **version**.
  Table en **ajout seul** : `lp_execution` n'a que `SELECT` et `INSERT`, les déclencheurs
  `ajout_seul` refusent toute modification, `objet_et_version` impose un objet du dossier
  (`LPD01`) et une version consécutive. L'écriture est **à version attendue**
  (`VersionConcurrente` sinon), sérialisée par un verrou consultatif. `verrouiller_nature` prend un verrou consultatif de transaction sur toute une nature de documents du dossier, pour une écriture qui décide d'après leur existence (figement du paramétrage des congés, ADR-0022). La dernière version fait
  foi ; les précédentes forment l'historique. Détruire la DEK les rend toutes illisibles.
- **Unicité du SIREN par cabinet** : `dossier_cabinet_siren` (`UNIQUE (cabinet_createur,
  siren)`) remplace l'unicité globale ; `creer_dossier` pose le cabinet créateur. Aucun refus ne
  révèle le dossier d'un autre cabinet, et aucun cabinet ne « réserve » un SIREN pour les autres.
- **Création d'un dossier** : `Stockage::creer_dossier(utilisateur, cabinet, siren, raison)`
  appelle la fonction `creer_dossier`, seconde fonction `SECURITY DEFINER` du schéma
  (`search_path` fixé, exécution accordée à `lp_execution` seul). Elle refuse **elle-même**
  (`42501`, avant toute écriture) un utilisateur absent, désactivé, ou qui n'est pas membre
  actif du cabinet avec le rôle `cabinet_admin` ou `cabinet_gestionnaire`. Sinon elle crée le
  dossier, puis le mandat du cabinet (début `now()`), dans la transaction de l'appelant. La
  crate pose alors le contexte du nouveau dossier, revérifie `dossier_courant()` et rend la
  transaction ouverte, sans DEK : l'appelant crée la clé, écrit, valide. Sans validation, rien
  n'est créé.
- **Politique `creation_dossier`** (sur `dossier`, `FOR INSERT`, propriétaire seul) : le
  propriétaire est soumis à la RLS (`FORCE`) et la politique `dossier_courant` exige un mandat,
  qui ne peut exister avant le dossier (clé étrangère). Cette politique n'admet que la ligne dont
  la fonction a posé l'identifiant dans `lp.dossier_cree`, local à la transaction. Elle ne vise
  jamais `lp_execution`, qui n'a d'ailleurs aucun `INSERT` sur `dossier`. La liste blanche
  vérifie ses rôles (propriétaire seul) et sa condition exacte.
- **Liste des dossiers d'un cabinet** : `Stockage::dossiers_du_cabinet(utilisateur, cabinet)`
  (mandats actifs du cabinet, si l'utilisateur en est membre actif et non désactivé) et
  `Stockage::cabinet(utilisateur, cabinet)` (dénomination) n'ouvrent qu'un contexte
  utilisateur. Le détail d'un dossier se lit ensuite par `Stockage::ouvrir`.
- `SalarieId::depuis_texte` et `UtilisateurId::depuis_texte` relisent la forme écrite par
  `Display` (UUID en minuscules, avec tirets), et seulement elle.

## Contexte de tenant
- Le contexte est posé **par transaction** (`set_config(..., true)`, équivalent de
  `SET LOCAL`) sous la forme d'un **jeton signé** `lp.contexte` (ADR-0024) :
  `v1:<utilisateur>:<dossier ou vide>:<pid>:<expiration>:<HMAC-SHA256>`, signé par la
  `CleContexte` (fichier `LIBRE_PAIE_CLE_CONTEXTE_FILE`, distincte de la KEK). Aucun `SET` de
  session n'est jamais émis.
- La base vérifie le jeton dans `paie.contexte_verifie()` (`SECURITY DEFINER`) : la clé vit
  dans `paie.cle_contexte`, illisible par `lp_execution`, installée par
  `installer_cle_contexte` (connecté en `lp_migrations`, appelé par `libre-paie stockage
  migrer`). Un jeton mal formé, mal signé, d'une autre session ou expiré lève `LPC01`
  (`ErreurStockage::ContexteNonVerifie`). Les anciens paramètres `lp.utilisateur_id` et
  `lp.dossier_id` ne sont plus lus. `Stockage::connecter` refuse de s'ouvrir si la base n'a
  pas la même clé.
- `paie.dossier_courant()` ne renvoie le dossier que si l'utilisateur est actif (non
  désactivé) **et** :
  - il a dans ce dossier un rôle employeur actif ; ou
  - son appartenance au cabinet est active, et ce cabinet a sur le dossier un mandat non
    révoqué, commencé (`debut <= now()`) et non échu (`fin` absente ou future).

  L'heure est celle de la base, jamais celle de l'appelant. Sinon, aucune ligne n'est
  visible ni insérable. Un contexte absent, ou d'utilisateur seul, ne donne aucune ligne de
  dossier ; un jeton invalide est une erreur.
- Le rôle `salarie` n'ouvre aucun accès au dossier (échec fermé).
- Côté Rust, le seul chemin vers les données est `Stockage::ouvrir(ContexteDossier)`. Il
  refuse (`ContexteRefuse`) un contexte non autorisé avant toute requête.
- **Pool** : `Stockage::connecter` refuse une connexion neuve qui porte déjà un `lp.*` (par
  exemple `options=-c lp.…` dans l'URL, que `RESET` ne retire pas). À chaque emprunt, il remet
  la session à zéro : `ROLLBACK` (une transaction ouverte en SQL brut et rendue au pool est
  annulée, au lieu d'être validée par l'emprunteur suivant), `CLOSE ALL` (un curseur
  `WITH HOLD` garde, après la validation, les lignes lues sous le contexte qui l'a ouvert),
  `UNLISTEN *`, `pg_advisory_unlock_all()`, `RESET ALL`, `SET SESSION AUTHORIZATION DEFAULT`,
  `RESET ROLE` (`RESET ALL` ne remet pas le rôle courant), `DISCARD TEMP` et
  `DISCARD SEQUENCES`. C'est `DISCARD ALL` précédé de `ROLLBACK` et suivi de `RESET ROLE`, sans
  `DEALLOCATE ALL` ni `DISCARD PLANS` : les requêtes préparées, qui ne portent aucune donnée,
  sont gardées. Il vérifie ensuite qu'aucun `lp.*` ne subsiste et jette la connexion sinon. Une
  transaction, un contexte, un rôle, un curseur ou un objet temporaire laissé par erreur dans
  la session ne survit donc pas au retour dans le pool.
- Clés étrangères composites `(dossier_id, id)` : une ligne ne peut pas référencer une ligne
  d'un autre dossier.

## Chiffrement par dossier (enveloppe)
- **KEK** : 256 bits, lue dans le fichier `LIBRE_PAIE_KEK_FILE` monté par Terraform
  (`/run/secrets/libre-paie/kek`). Format : 64 chiffres hexadécimaux, au plus un saut de
  ligne final. Le chemin doit mener, liens suivis, à un fichier ordinaire. Seuls les modes
  `0400` et `0600` sont admis. Le chemin n'est résolu qu'une fois, par une ouverture non
  bloquante (`O_NONBLOCK`) : un FIFO est refusé au lieu de bloquer le démarrage. Type et mode
  sont lus sur le descripteur ouvert, qui est celui qu'on lit ensuite, et la lecture s'arrête
  à 66 octets.
- **Aucune colonne chiffrée n'est modifiable** par `lp_execution` (`UPDATE` accordé seulement
  sur `etablissement_id` et `matricule` de `salarie`). Les données associées lient un chiffré à
  son dossier, sa table, sa colonne et sa ligne, mais pas à une version : remettre un ancien
  chiffré de la même cellule passerait le déchiffrement. Ouvrir la modification d'une donnée
  chiffrée (changement d'IBAN, par exemple) exige d'abord une version dans les données
  associées (ADR-0015).
- **DEK** : 256 bits par dossier, tirés de l'aléa du système (`getrandom`). Elle est stockée
  enveloppée par la KEK (AES-256-GCM, données associées = dossier) dans `paie.cle_dossier`,
  avec l'empreinte publique de la KEK. Les clés en clair ne vivent qu'en mémoire, dans des
  tampons effacés à la libération (`zeroize`), comme le contenu déchiffré du registre.
- **Écriture des clés** : `lp_execution` n'a aucun droit d'écriture sur `paie.cle_dossier`.
  La création passe par `paie.creer_cle_dossier`, fonction `SECURITY DEFINER`
  (`search_path` fixé ; l'autre est `creer_dossier`, voir « Saisie »). Elle refuse si le contexte n'est pas autorisé ou si le dossier a
  déjà une clé, vivante ou détruite. Un déclencheur refuse de remplacer une DEK vivante, sauf
  rotation de KEK (empreinte changée), et refuse de modifier une clé détruite.
- **Champs chiffrés** : nom, prénoms, NIR et IBAN du salarié, ainsi que le contenu de chaque
  entrée du registre. Chiffrement AES-256-GCM (crate RustCrypto `aes-gcm` 0.10, sans
  OpenSSL), nonce aléatoire de 96 bits. Données associées : dossier, table, colonne et ligne
  (pour le registre : dossier, séquence, nature). Un chiffré copié vers une autre ligne ou un
  autre dossier est refusé.
- **Effacement RGPD** : `Administration::detruire_cle_dossier`, connecté en
  `lp_administration`, met la DEK enveloppée à `NULL`. `detruite_le` est fixé par la base. Une
  clé détruite ne peut être ni
  recréée ni restaurée.

### Ce qui reste lisible après effacement
- Le dossier : SIREN, raison sociale, dates ; les SIRET des établissements.
- Les identifiants techniques (UUID), les **matricules** des salariés, les dates de création,
  les rattachements salarié → établissement.
- Les cabinets, utilisateurs (`sujet_oidc`), rôles et mandats.
- Le registre : séquence, **nature** (`bulletin`, `dsn`…), horodatage, taille du chiffré,
  empreintes. La chaîne reste vérifiable, car elle porte sur les chiffrés.
- Les surcharges de paramètres et leurs avis (données non nominatives, en clair).

### Limite de l'effacement : sauvegardes, WAL et tas
Détruire la DEK ne l'efface pas partout. L'ancienne DEK enveloppée reste lisible avec la KEK :
- dans le tas PostgreSQL, jusqu'au `VACUUM` ;
- dans les WAL archivés ;
- dans les sauvegardes, pendant toute leur durée de conservation.

Tant que la KEK ne tourne pas, l'effacement n'est donc effectif qu'après l'expiration des
sauvegardes et des WAL. L'ADR-0005 et la documentation RGPD doivent le dire.

## Registre append-only
- Chaque dossier a sa chaîne : `prev_hash` et `hash`, un SHA-256 sur un encodage v1 documenté
  (`src/registre.rs`). Le calcul est identique en SQL (`paie.registre_empreinte`).
- La base recalcule elle-même l'empreinte à l'insertion. Elle refuse toute entrée mal chaînée
  ou d'empreinte fausse (`LPR01`), y compris un trou de séquence.
- `lp_execution` n'a ni `UPDATE`, ni `DELETE`, ni `TRUNCATE` (`42501`). Les déclencheurs
  `ajout_seul*` refusent aussi la modification aux autres rôles (`LPA01`), mais **pas
  partout** : le propriétaire `lp_migrations` peut faire `DISABLE TRIGGER`, et un
  superutilisateur peut passer par `session_replication_role`.
- **Ce que la chaîne prouve, et ce qu'elle ne prouve pas.** Un SHA-256 sans clé, sur des
  données toutes stockées en base, détecte une altération **accidentelle ou partielle** : une
  entrée modifiée ou supprimée au milieu de la chaîne. Il ne détecte **pas** une réécriture
  complète par un acteur qui a l'écriture (propriétaire, superutilisateur, sauvegarde
  restaurée) : il lui suffit de recalculer toute la chaîne. Il ne détecte pas non plus la
  suppression des dernières entrées. Seul un ancrage périodique de la tête de chaîne hors de
  la base le permettrait. Il n'est pas fait ; une issue le suit.
- Les ajouts d'un même dossier sont sérialisés par un verrou consultatif de transaction.

## Surcharges de paramètres (ADR-0009, révision 2)
- Mêmes champs que les `[[valeur]]` des fichiers. Les annulations (`annule`) et les avis
  `[[validation]]` sont stockés à part.
- **`saisi_le` est fixé par la base** : `now()` tronqué à la seconde, en UTC. L'appelant ne
  peut ni antidater ni postdater une saisie.
- **À l'écriture**, `ajouter_surcharge(referentiel, …)` vérifie la déclaration du paramètre :
  existence, portée listée dans `surchargeable_par`, dimensions exactes de la clé, type et
  grammaire de la valeur (nombre décimal ou fraction, 64 caractères au plus ; booléen ;
  barème aux bornes décimales). Elle vérifie aussi que l'`id` n'entre en conflit avec aucun
  `id` des fichiers.
- **La base revérifie** la grammaire et la taille (`CHECK`). Elle refuse l'annulation d'une
  annulation et les entrées indépartageables (`LPS01`). Les paramètres de type `texte` ne
  sont pas surchargeables en base.
- **À la lecture**, `charger_surcharges` renvoie un `SurchargesDossier` qui implémente
  `paie_referentiel::Surcharges`. La règle de l'ADR-0009 n'est écrite qu'une fois, dans
  `Referentiel::resoudre`. Un paramètre non chargé fait échouer la résolution.
- Le rang des avis est propre au dossier (aucune séquence partagée entre tenants).

## Tests
- Unitaires (`cargo test`) :
  - chiffrement : `sec_crypto_chiffre_deplace_refuse`,
    `sec_crypto_aad_registre_liee_a_la_sequence`, `sec_kek_fichier_droits` (0400 et 0600
    acceptés ; 0440, 0644, 0604, 0700 et 4600 refusés ; fichier absent ; répertoire),
    `sec_kek_fichier_lecture_bornee_et_descripteur`, `sec_kek_lecture_bornee`,
    `sec_kek_fifo_refuse_sans_blocage` (un FIFO sans écrivain est refusé sans bloquer) ;
  - liste blanche sur états simulés : `sec_liste_blanche_etat_conforme`,
    `sec_liste_blanche_parametres_defaut_admis`, `sec_liste_blanche_attaques_simulees`, `sec_liste_blanche_catalogue_de_paie` ;
  - chiffrement : `format_et_nonce_frais`, `erreurs_typees_du_dechiffrement` (chaque octet
    altéré, chaque troncature), `erreurs_typees_de_l_enveloppe`,
    `domaines_des_donnees_associees_disjoints`, `erreur_kek_format_typee` ;
  - registre : `vecteurs_independants` (empreintes calculées hors du moteur, en Python),
    `chaque_champ_est_couvert` (nature, horodatage, contenu, `prev_hash`, `hash`, séquence,
    ordre, suppression, rejeu), `troncature_de_queue_non_detectee` (limite documentée),
    `encodage_sans_ambiguite` ;
  - erreurs : `messages_sans_donnee_et_types`, `source_conservee` ;
  - grammaire des surcharges, masquage `Debug`, noms de schéma.
- **`tenant_*` et `sec_*` sur un vrai PostgreSQL** (`tests/pg.rs`), chacun avec son contrôle
  positif :
  - `tenant_dossier_a_ne_lit_pas_b`, `tenant_dossier_a_n_ecrit_pas_b` ;
  - `tenant_cabinet_sans_mandat_ne_voit_rien`, `tenant_mandat_futur`, `tenant_mandat_expire`,
    `tenant_salarie_n_a_pas_acces_au_dossier`, `tenant_sans_contexte_rien`,
    `tenant_siret_du_dossier` ;
  - `tenant_surcharges_isolees_et_lecture_bitemporelle` ;
  - saisie : `tenant_parametres_isoles` (les trois tables, par l'API et en SQL direct),
    `tenant_creer_dossier_reserve_au_cabinet` (gestionnaire et administrateur du cabinet ;
    refus pour un autre cabinet, un employeur, un salarié, un inconnu, sans contexte, un membre
    révoqué ou désactivé, refus prononcé par la fonction elle-même ; dossier invisible des
    autres), `tenant_dossiers_du_cabinet`, `tenant_siren_unique_par_cabinet`,
    `sec_politique_creation_dossier`, `sec_creer_dossier_mandat_refuse_par_la_rls` (sans le
    contrôle de la fonction, la RLS du mandat refuse encore), `saisie_aller_retour` (versions,
    écriture concurrente refusée, objet étranger refusé) ;
  - documents chiffrés : `sec_document_chiffre_lie_et_illisible_en_base` (aucun clair en base ;
    ancienne version rejouée et chiffré déplacé refusés au déchiffrement) ;
  - `sec_utilisateur_desactive`, `sec_membre_cabinet_revoque`, `sec_mandat_revoque` ;
  - `sec_role_execution`, `sec_role_execution_liste_blanche`, `sec_rls_toutes_tables`,
    `sec_execution_ne_contourne_pas_rls`, `sec_pool_contexte`, `sec_pool_objets_temporaires`,
    `tenant_pool_curseur_with_hold`, `sec_pool_role_residuel`, `sec_pool_transaction_ouverte`,
    `sec_grand_objet_present_refuse`, `sec_lo_compat_privileges_refuse`,
    `sec_parametres_par_defaut_du_role`, `sec_chiffres_non_modifiables`,
    `sec_role_attaques_reelles`, `sec_migrations_refusent_un_schema_usurpe`,
    `sec_migrations_refusent_un_role_qui_contourne_la_rls`,
    `sec_role_administration_liste_blanche`, `sec_detruite_le_et_connexion_neuve` ;
  - `sec_registre_refuse_modification`, `sec_registre_chaine_detecte_alteration`,
    `sec_registre_empreinte_sql_vecteurs` (le calcul SQL rend les vecteurs indépendants) ;
  - `sec_dek_ecriture_reservee`, `sec_creer_cle_format_controle`, `sec_effacement` (identité,
    registre et documents illisibles après destruction de la DEK, aucun clair en base),
    `sec_crypto_chiffre_deplace_en_base`.

### Lancer les tests PostgreSQL
```sh
just test-pg
```
`scripts/test-pg.sh` compile `tests/pg.rs` (fonction `test-pg` de la crate) et le lance.
Le harnais démarre **un conteneur PostgreSQL jetable par exécution** : image `postgres:17` figée
par empreinte, publiée sur `127.0.0.1` seulement, mots de passe tirés au hasard pour
l'exécution. Aucune base distante n'est utilisée. Le harnais **crée et détruit** son
conteneur : un processus enfant attend la fin du processus de test (réussite, échec, `Ctrl-C`
ou `SIGKILL`) puis supprime le conteneur. Le script vérifie ensuite qu'aucun conteneur de
l'exécution ne reste ; sinon il le supprime et **échoue**. Moteur : `docker` par défaut,
`podman` avec `LP_TEST_PG_MOTEUR=podman`. La crate `testcontainers` n'est pas utilisée :
toutes ses versions dépendent d'`async-trait`, refusé par `deny.toml` (ADR-0015).

La gestion du conteneur (image, étiquette, rôles, ramasseur) vit dans
`tests/commun/conteneur.rs`, sans dépendance au reste du harnais : un autre harnais de test
peut l'inclure par `#[path = ".../commun/conteneur.rs"] mod conteneur;` et obtient les mêmes
garanties de destruction (un conteneur par processus de test).

- Dans le conteneur, le superutilisateur crée `lp_migrations`, `lp_execution` et
  `lp_administration` (`NOINHERIT`), donne `CREATE` sur la base à `lp_migrations`, retire à
  `PUBLIC` l'exécution des fonctions serveur de grand objet et retire
  `TEMPORARY` à `PUBLIC` sur toutes les bases : la configuration d'un déploiement conforme.
- Chaque test crée son **schéma** `lp_t_<exécution>_<n>`, y applique les migrations en
  `lp_migrations`, puis le supprime à la fin, même en cas d'échec. Les tests tournent l'un
  après l'autre : la liste blanche parcourt tous les schémas de la base, et certains tests
  modifient un rôle le temps d'une attaque.
- Les assertions passent par les **rôles réels**, jamais par le superutilisateur. Celui-ci
  ne sert qu'à préparer : amorcer les données, altérer une ligne ou couper un déclencheur
  hors application, poser une attaque (`GRANT SET ON PARAMETER`, appartenance, attribut,
  droit sur une base, un schéma ou un tablespace, privilège par défaut). La RLS n'est jamais
  désactivée pour préparer un test.

Sans moteur de conteneurs, `just test-pg` **échoue** en le disant. `just ci` les lance aussi
(`test-pg-si-moteur`) quand un moteur est utilisable ; sinon il les ignore en affichant
« test-pg : IGNORÉS », jamais en silence. Ils ne font pas partie de `cargo test --workspace`.
`just lint` passe clippy sur `tests/pg.rs`.

## Fait
- Schéma multi-tenant, trois rôles, RLS forcée, contexte transactionnel autorisé en base,
  mandats bornés dans le temps, pool qui remet la session à zéro.
- Vérification du rôle d'exécution par liste blanche exacte.
- Chiffrement en enveloppe, création des clés par fonction dédiée, effacement réservé à
  `lp_administration`.
- Registre chaîné, sans modification possible par l'application, vérifiable.
- Surcharges de paramètres conformes à l'ADR-0009 r2, lues par `paie-referentiel`.

## Pas fait
- **Création** des cabinets, utilisateurs, rôles et mandats sur un dossier existant : c'est une
  opération d'administration, qui ne passe pas par `lp_execution` (les tests l'amorcent en
  superutilisateur). Aucune API ne l'offre encore. Seule la création d'un dossier par un membre
  de cabinet existe (`creer_dossier`).
- Historique des paramètres de l'entreprise : `dossier_parametres` et
  `etablissement_parametres` gardent la dernière valeur (mise à jour en place). Les documents
  chiffrés, eux, gardent toutes leurs versions.
- Accès du salarié à ses propres bulletins (`sec_salarie_ses_bulletins`).
- Droits fins par rôle (lecture seule, gestionnaire…) : la RLS ne distingue pas les rôles
  employeur ou cabinet entre eux.
- Rotation de la KEK : le schéma l'autorise, mais aucune API ne la fait.
- Index aveugle (recherche par NIR), chiffrement des objets (PDF, DSN).
- Ancrage externe de la tête de chaîne du registre (issue dédiée).
- Refus d'effacement pendant la conservation légale : à faire par l'appelant
  d'`Administration`.
- Commande `libre-paie admin verifier-roles`, à lancer après chaque migration sur un
  environnement réel.

## Risques résiduels
- **Le contexte est de confiance.** Il est posé par l'application, pas prouvé à la base. La RLS
  protège contre une requête oubliée ou mal filtrée. Elle ne protège pas contre une session
  `lp_execution` compromise (injection SQL, accès direct avec l'identifiant du rôle) : celle-ci
  peut poser n'importe quel couple utilisateur/dossier autorisé et lire le dossier visé. Ce
  code n'écrit que des requêtes paramétrées. Voir `docs/securite/stockage-menaces.md`.
- **La KEK est en mémoire du processus**, et quiconque lit le fichier monté peut la lire. Il
  n'y a pas de KMS. Perdre la KEK, c'est perdre toutes les données.
- **Registre** : réécriture complète ou troncature en queue non détectées sans ancrage externe
  (voir plus haut).
- **Effacement** : effectif seulement après l'expiration des sauvegardes et des WAL, tant que
  la KEK ne tourne pas (voir plus haut).
- `enregistre_le` vient de l'horloge PostgreSQL. Rien n'empêche `lp_execution` d'insérer en
  SQL brut une entrée antidatée, ou datée avant la précédente, tant qu'elle est bien chaînée
  (issue dédiée).
- La vérification des rôles compare les politiques RLS par nom et par rôles, pas par leurs
  expressions `USING` / `WITH CHECK` (sauf la politique d'effacement) : une politique recréée
  plus large sous le même nom n'est pas détectée. Elle ne compare pas non plus le corps des
  fonctions ni la fonction liée à chaque déclencheur : le propriétaire peut remplacer
  `dossier_courant()` ou une fonction de garantie sans changer de nom (issue dédiée).
- **Documents chiffrés** : une session `lp_execution` compromise lit ce que la DEK du dossier
  visé déchiffre (le contexte n'est pas signé) ; le chiffrement protège la base au repos, les
  sauvegardes et l'effacement. Toutes les versions sont gardées jusqu'à l'effacement.
- La politique `creation_dossier` élargit les droits du propriétaire (`lp_migrations`) : il
  peut insérer un dossier sans mandat en posant `lp.dossier_cree`. Il pouvait déjà retirer la
  RLS de ses tables : ce n'est pas un droit nouveau en substance.
- Les messages d'erreur PostgreSQL peuvent citer des valeurs en clair (matricule, SIRET),
  jamais un NIR, un IBAN ou un nom, qui ne sont stockés que chiffrés.
- Nonces aléatoires de 96 bits : limite pratique d'environ 2^32 chiffrements par DEK.
- `pg_stat_user_tables` révèle le nombre de lignes par table, tous dossiers confondus
  (inhérent au schéma partagé). `LISTEN`/`NOTIFY` ne sont pas cloisonnés ; l'application ne
  s'en sert pas.
