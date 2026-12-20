# ADR-0018 : serveur branché sur le stockage PostgreSQL, saisie et chiffrement des données de paie

- Statut : acceptée
- Précise : [ADR-0005](ADR-0005-architecture.md), [ADR-0014](ADR-0014-authentification-oidc.md), [ADR-0015](ADR-0015-stockage-postgresql.md), [ADR-0017](ADR-0017-dsn-essai-et-conges-dans-le-serveur.md) (méthodes de congés et de DSN du dépôt)

## Contexte
Le serveur lisait un dépôt en mémoire, rempli au démarrage par les données de démonstration ; `paie-stockage` (RLS forcée, chiffrement par dossier) n'était appelé par aucune crate. Rien ne se saisissait à l'écran : ni dossier, ni établissement, ni salarié, ni contrat. Pour un premier usage réel, il faut saisir les données, les garder dans PostgreSQL et calculer le bulletin à partir d'elles.

## Décision

### Un seul trait de dépôt, deux implémentations, choisies par l'environnement
- Le trait `Depot` du serveur gagne six écritures : créer et modifier un dossier, un établissement, un salarié. Le dépôt en mémoire (démonstration, tests) et le dépôt PostgreSQL (`serveur/postgres.rs`, sur `paie-stockage`) l'implémentent.
- `LIBRE_PAIE_DEPOT=postgresql` choisit PostgreSQL ; il exige l'URL du rôle `lp_execution` (`LIBRE_PAIE_DATABASE_URL`, secret injecté par la plateforme, ou `LIBRE_PAIE_DATABASE_URL_FILE`) et `LIBRE_PAIE_KEK_FILE`. **Échec fermé** : une variable du stockage posée sans ce choix, deux sources d'URL, une KEK absente ou non conforme, un rôle d'exécution hors de sa liste blanche (vérifié au démarrage, ADR-0016) arrêtent le démarrage. Le mode mémoire est refusé avec l'OIDC : les données de démonstration ne sont servies qu'en boucle locale. L'URL n'est jamais écrite (type masqué par `Debug`, messages sans valeur).
- Le module Terraform pose `LIBRE_PAIE_DEPOT=postgresql`.
- **TLS exigé, serveur authentifié** vers PostgreSQL (serveur, `stockage migrer`, `stockage verifier-role`) :
  - l'URL est analysée **une seule fois**, par sqlx, en `PgConnectOptions`. Le contrôle porte sur cet objet, celui qui sert à se connecter : mode TLS **effectif** (`get_ssl_mode`, quelle que soit l'orthographe du paramètre, `sslmode` ou `ssl-mode`, et la dernière occurrence) et hôte **effectif** (`get_host`, après le paramètre `host`). Une seconde lecture de la chaîne divergerait de sqlx, et le contrôle serait contournable ;
  - modes admis : `verify-full` (recommandé : certificat et nom d'hôte vérifiés) et `verify-ca` (certificat vérifié par les racines du système, ou par l'autorité donnée par `sslrootcert`). **`require` est refusé** : il chiffre la connexion sans authentifier le serveur, donc ne protège pas d'un intermédiaire actif qui se ferait passer pour la base. `prefer`, `allow` et `disable` sont refusés aussi (rétrogradation en clair possible) ;
  - refusés en toute circonstance : `hostaddr` (adresse qui remplacerait l'hôte contrôlé) et socket Unix ;
  - **plateforme cible** : la base gérée doit présenter un certificat vérifiable ; si son autorité n'est pas dans les racines du système, l'URL d'exécution doit porter `sslrootcert=<chemin monté>` et `sslmode=verify-full`. C'est une action du mainteneur à vérifier en recette (sinon le serveur refuse de démarrer, échec fermé) ;
  - seule exception, explicite et nommée : `LIBRE_PAIE_DB_TLS=desactive_boucle_locale`, admise seulement si l'hôte effectif est la boucle locale (`127.0.0.1`, `::1`, `localhost`), sans `hostaddr` ni socket ; elle sert au conteneur jetable de `just demo-pg`.
- **Amorçage de la démonstration** (`libre-paie stockage amorcer-demo`, `just demo-pg`) : réservé à la base jetable de la boucle locale. Refus **avant toute connexion et toute lecture de la KEK** sans le drapeau `--je-confirme-base-jetable`, ou sans `LIBRE_PAIE_DB_TLS=desactive_boucle_locale` (qui impose un hôte effectif local) ; refus si le cabinet de démonstration a déjà des dossiers, avant toute écriture. Le rôle d'exécution, sous RLS, ne peut pas compter les dossiers des autres cabinets : c'est la garde de la boucle locale qui protège une base réelle.
- Le bandeau « démonstration » ne s'affiche qu'avec le dépôt en mémoire (`Depot::demonstration`), jamais sur des données saisies.

### Correspondance entre le serveur et la base
- **Codes d'URL = identifiants techniques** (UUID) du dossier, de l'établissement et du salarié. Un code mal formé est « introuvable », comme un dossier d'un autre cabinet.
- **Utilisateur** : l'identifiant de l'annuaire doit être l'UUID de `paie.utilisateur`. Le dépôt ne devine aucune correspondance : un identifiant non conforme est refusé. L'utilisateur de la démonstration locale a donc un UUID fixe, que `just demo-pg` amorce.
- **Double contrôle du cabinet** : avant d'ouvrir la transaction d'un dossier, le dépôt vérifie que ce dossier fait partie des mandats actifs **du cabinet du tenant**. La RLS revérifie ensuite, en base, l'utilisateur et le mandat.

### Schéma : migration 0004
- Trois tables sous RLS forcée, politique `dossier_courant` comme les autres tables métier :
  - `dossier_parametres` et `etablissement_parametres` : **données de l'entreprise**, en clair (adresse du siège, IDCC, catégories d'effectif, régularisation de la RGDU, période, état de la saisie ; nom, NAF, commune, territoire, versement mobilité, horaire collectif, taux AT/MP notifié) ;
  - `document_chiffre` : **toute donnée personnelle ou de paie** qui n'est pas l'identité (déjà chiffrée dans `salarie`).

### Chiffrement des données personnelles et de paie
- **Ce qui est chiffré** par la DEK du dossier (mécanisme de l'ADR-0015, AES-256-GCM) : la fiche de paie de chaque salarié (emploi, position, coefficient, salarié du moteur dont le taux personnalisé du prélèvement à la source, contrat, variables du mois, cumuls, instant de connaissance, confirmation), les données déclaratives de la DSN (NIR, contrats au sens DSN), le paramétrage des congés et le compte de congés de chaque salarié (journal, demandes, absences, qui peuvent révéler un état de santé). En clair ne restent que les données de l'entreprise, le matricule (pseudonyme), les rattachements et les dates techniques.
- **Un document par (nature, objet)**, en JSON du serveur (la crate de stockage ne dépend ni du moteur ni des congés ; elle ne voit que des octets). Relecture en échec fermé : `deny_unknown_fields`, valeurs codées contrôlées, journal de congés rejoué par `Journal::rejouer` ; un document illisible est un refus, jamais une valeur par défaut.
- **Données associées** : `libre-paie/document/v1`, dossier, nature (longueur préfixée), objet (salarié ou dossier), **version**. Un chiffré déplacé vers un autre dossier, une autre nature, un autre objet, ou une ancienne version remise à la place d'une nouvelle, est refusé au déchiffrement.
- **Ajout seul et versions** : aucune colonne chiffrée n'est modifiable (ADR-0015). Chaque écriture ajoute la version suivante ; la base impose une version consécutive et un objet du dossier (déclencheur), refuse toute modification ou suppression (déclencheurs `ajout_seul`) et `lp_execution` n'a que `SELECT` et `INSERT`. L'écriture est **à version attendue** (verrou consultatif, puis contrôle) : une écriture concurrente est refusée, ce qui sert aussi le contrat du compte de congés (ADR-0017). L'historique des versions est l'historique daté des fiches.
- **Effacement** : détruire la DEK rend illisibles l'identité, le registre et tous les documents du dossier (`sec_effacement`).
- **Clôture mensuelle (ADR-0020) sur PostgreSQL** : la liste des clôtures du dossier est un document chiffré (`clotures`, objet : le dossier). `cloturer` écrit, dans **une seule transaction**, chaque compte de congés modifié (à version attendue) puis la liste augmentée (à version attendue) : la période doit être celle du dossier et ne pas être déjà close, un compte périmé annule tout, et deux clôtures concurrentes ne passent pas toutes les deux (verrou consultatif et version). Date d'ancienneté, reprises d'exercice et rémunérations de référence font partie du compte de congés chiffré.
- **Limite** : le propriétaire des tables (`lp_migrations`) peut désactiver `ajout_seul` et supprimer la dernière version d'un document ; la précédente redevient la version lue, sans détection. Même classe de risque que la réécriture du registre (S13, S14) : seul un ancrage externe la fermerait.
- **Protection sociale complémentaire** : les contrats de prévoyance et de frais de santé du dossier (paramètres `psc-*` de portée tenant) se saisissent à l'écran et sont stockés en document chiffré (`contrats_psc`). Les entrées obligatoires du moteur se saisissent sans valeur par défaut : forfait social au niveau du dossier, catégorie de prévoyance (cadre ou non-cadre) au niveau du contrat. Enregistrer les contrats remet les fiches « à confirmer » et porte leur instant de connaissance à celui des contrats, pour que le calcul les voie (ADR-0007).

### Unicité du SIREN par cabinet
- L'unicité globale du SIREN créait un oracle (« ce SIREN est déjà client d'un autre cabinet ») et un déni de service (un cabinet « réserve » un SIREN). Elle est remplacée par `UNIQUE (cabinet_createur, siren)` ; `creer_dossier` pose le cabinet créateur. Deux cabinets peuvent chacun créer un dossier du même SIREN ; chacun ne voit que le sien (mandat). Le transfert d'un dossier d'un cabinet à un autre reste une opération d'administration. Aucun code ne supposait l'unicité globale (le contrôle SIRET/SIREN lit le dossier par son identifiant).
- **Création d'un dossier** par l'application : fonction `creer_dossier`, `SECURITY DEFINER`, qui exige un membre actif du cabinet (`cabinet_admin` ou `cabinet_gestionnaire`) et crée dossier et mandat dans la même transaction. Une politique d'insertion réservée au propriétaire, la plus étroite possible, rend cette création compatible avec la RLS forcée. `lp_execution` n'a toujours aucun droit d'écriture sur `dossier` ni `mandat`.
- La création des cabinets, des utilisateurs et des rôles reste une opération d'administration, hors de l'application (`just demo-pg` l'amorce en superutilisateur, pour la démonstration seulement).

### Saisie
- Formulaires Maud, validés **côté serveur** par des fonctions pures (`serveur/saisie.rs`) : aucun choix présélectionné, un champ obligatoire vide est une erreur, un champ inconnu ou en double refuse la requête. Les clés de contrôle (SIREN, SIRET, NIR) sont vérifiées ; le SIRET commence par le SIREN. Les nombres sont lus exactement (décimaux, jamais de flottant) ; un taux saisi en pourcentage est divisé exactement par cent.
- **Convention Syntec seule** (IDCC 1486), fixée par le formulaire. Les territoires du prélèvement à la source proposés sont ceux du référentiel.
- **Date du fait générateur** d'une paie saisie : le dernier jour de la période (comme les bulletins de référence). **Instant de connaissance** : l'instant de la saisie de la fiche, à la seconde.
- **Cumuls de l'année** : « nuls » doit être choisi explicitement, et il est refusé si le salarié était sous contrat avant ce mois dans la même année ; sinon les quatorze cumuls se saisissent.
- **Identité chiffrée non modifiable** : nom, prénoms et NIR se saisissent à la création seulement (ADR-0015 : aucune colonne chiffrée n'est modifiable).
- **Toute écriture rouvre la saisie du mois**, dans la **même transaction** que l'écriture (dépôt en mémoire : même verrou) : le calcul déjà lancé est annulé (aucun bulletin n'est émis ni validé à ce stade), et la modification d'une fiche la remet « à confirmer ». Changer la période d'un dossier remet toutes les fiches « à confirmer ».
- **`Debug` masqué** sur chaque type qui porte des données personnelles (`Champs` du formulaire, identité, fiche, salarié, comptes et demandes de congés, formes stockées) ; la clé de la mémoire des calculs est écrite champ par champ, jamais par `Debug`.
- Les dossiers de démonstration (entrées des bulletins de référence) sont en lecture seule.
- Chaque formulaire porte le jeton CSRF de la session et est envoyé sans htmx : un refus (422) réaffiche le formulaire avec ses erreurs.

## Conséquences
- Le serveur est utilisable de bout en bout : `just demo` (mémoire) et `just demo-pg` (PostgreSQL jetable).
- Risques résiduels :
  - une session `lp_execution` compromise lit, comme avant, ce que la DEK du dossier visé déchiffre : le chiffrement protège la base au repos, les sauvegardes et l'effacement, pas une session applicative compromise (ADR-0015, contexte non signé) ;
  - les documents gardent toutes leurs versions jusqu'à l'effacement du dossier : le volume croît avec les modifications ;
  - la liste blanche compare les politiques par nom (ADR-0015) : une politique d'une des nouvelles tables relâchée hors de l'application démarrerait ; seuls les tests l'arrêtent ;
  - le dépôt PostgreSQL ouvre une transaction par dossier pour l'écran du cabinet : coût linéaire en nombre de dossiers.
- Non fait : clôture du mois et passage au mois suivant, heures supplémentaires, congés et arrêts à la saisie de la paie, IBAN, saisie à l'écran des données déclaratives DSN et du paramétrage des congés (sur PostgreSQL ils ne s'écrivent encore que par le stockage), annuaire et sessions en base, gestion des utilisateurs dans l'application.
