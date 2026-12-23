# ADR-0024 : contexte de dossier signé, vérifié par la base

- Statut : acceptée
- Précise : [ADR-0015](ADR-0015-stockage-postgresql.md), [ADR-0016](ADR-0016-liste-blanche-postgresql-gere.md)

## Contexte
Jusqu'ici, l'application posait le contexte de la transaction par `set_config('lp.utilisateur_id', …)` et `set_config('lp.dossier_id', …)`. La base vérifiait que le couple (utilisateur, dossier) était autorisé (rôle employeur, mandat en cours), mais pas que **l'application** l'avait posé. Une session `lp_execution` compromise (injection SQL, identifiants du rôle volés) pouvait poser n'importe quel couple autorisé et lire le dossier visé : menace S3 du modèle de menaces, non couverte.

Il faut que la base elle-même refuse un contexte que l'application n'a pas émis, sans extension (un PostgreSQL géré n'en garantit aucune), et sans complexité d'exploitation.

## Options étudiées

| Option | Ce qu'elle arrête | Coût | Verdict |
|---|---|---|---|
| **A. Jeton signé HMAC-SHA256, vérifié par une fonction `SECURITY DEFINER`**, clé dans une table illisible par `lp_execution` | une session compromise sans la clé ne fabrique aucun contexte ; un jeton capturé ne sert que dans sa session et jusqu'à son expiration | une clé de plus à monter et à installer ; un aller-retour de plus par transaction (pid) ; SHA-256 du cœur de PostgreSQL (≥ 11), aucune extension | **retenue** |
| B. Table des autorisations de session, écrite par un rôle distinct | idem, si le rôle distinct n'est jamais compromis avec `lp_execution` | un second pool et un second identifiant dans l'application (qui détient alors les deux : le gain s'effondre si l'hôte est compromis), écriture à chaque requête, nettoyage des lignes | rejetée : plus de pièces mobiles, même frontière (l'hôte de l'application) |
| C. Un rôle PostgreSQL par dossier | le contexte devient le rôle de connexion | un rôle, un mot de passe et un pool par dossier ; `SET ROLE` exigerait que `lp_execution` soit membre de tous, ce qui annule le gain | rejetée : ne passe pas à l'échelle, contraire à la liste blanche (aucune appartenance) |
| D. Jeton signé par clé asymétrique (Ed25519) | comme A, et la base ne détient qu'une clé publique | aucune vérification Ed25519 dans le cœur de PostgreSQL : extension requise | rejetée : dépend d'une extension |

## Décision
- **Jeton.** L'application ne pose plus qu'un paramètre de transaction, `lp.contexte` :

  ```text
  v1:<utilisateur>:<dossier, ou vide>:<pid du processus serveur>:<expiration Unix>:<HMAC-SHA256 en hexadécimal>
  ```

  La signature (RFC 2104) couvre tout ce qui précède le dernier `:`. Les identifiants sont des UUID en minuscules avec tirets ; un dossier vide donne un contexte d'utilisateur seul (liste des dossiers d'un cabinet, création d'un dossier).
- **Vérification en base** (migration `0005_contexte_signe.sql`) :
  - `contexte_verifie()`, `SECURITY DEFINER`, chemin de recherche figé (`<schéma>, pg_catalog, pg_temp` : une table temporaire ne masque jamais la clé), lit la clé, recalcule le HMAC et compare les deux empreintes rehachées (la durée de la comparaison ne renseigne pas sur la signature attendue) ;
  - elle refuse (erreur `LPC01`, jamais un repli) un jeton mal formé, mal signé, posé dans une autre session (`pg_backend_pid()` différent) ou expiré (comparé à `now()`, heure de début de la transaction prise par la base) ;
  - un jeton absent donne un contexte vide : aucune ligne visible ;
  - `utilisateur_courant()` et `dossier_demande()` ne lisent plus que le contexte vérifié. Les anciens paramètres `lp.utilisateur_id` et `lp.dossier_id` ne sont plus lus ; le pool jette encore une connexion qui en porte.
- **Clé de contexte** :
  - 256 bits, **distincte de la KEK** : elle ne déchiffre rien, et une fuite de l'une n'entraîne pas l'autre ;
  - côté application, lue dans le fichier `LIBRE_PAIE_CLE_CONTEXTE_FILE`, aux mêmes règles que la KEK (64 chiffres hexadécimaux, fichier ordinaire `0400` ou `0600`, ouverture non bloquante, lecture bornée) ;
  - côté base, rangée dans `cle_contexte` sous la forme utile au HMAC (clé combinée à `ipad` et à `opad`), une seule ligne, RLS forcée, politique réservée au propriétaire, **aucun droit** pour `lp_execution` ni `lp_administration` ;
  - installée ou remplacée par `installer_cle_contexte`, exécutable par le propriétaire seul, que `libre-paie stockage migrer` appelle à chaque passage avec la clé du fichier.
- **Démarrage en échec fermé** : `Stockage::connecter` soumet un jeton d'essai ; si la base ne le reconnaît pas (clé absente ou autre), le serveur ne démarre pas.
- **Durée de validité** : 300 secondes (`DUREE_JETON_SECONDES`, constante technique, non réglementaire). Le jeton reste valable pendant toute la transaction qui l'a posé, puisque la base compare à l'heure de début de la transaction. Un décalage d'horloge de plus de 300 secondes, base en avance, fait refuser toutes les requêtes : échec fermé, visible au démarrage.
- **Liste blanche** (ADR-0016) : `cle_contexte` entre dans les tables attendues, sa politique `cle_contexte_proprietaire` n'admet que le propriétaire, `contexte_verifie` entre dans les fonctions exécutables de `lp_execution`, et rien d'autre. Un droit de lecture de la clé ou d'exécution de son installation accordé à `lp_execution` est refusé au démarrage.

## Ce que cela garantit, et ce que cela ne garantit pas
- **Garanti** : une session `lp_execution` qui ne détient pas la clé (injection SQL, identifiants du rôle volés) ne lit ni n'écrit aucun dossier, et une injection dans une requête légitime reste enfermée dans le contexte de cette requête. Un jeton capturé ne sert ni dans une autre session, ni après son expiration.
- **Pas garanti** :
  - la compromission de l'hôte de l'application, qui détient la clé (comme la KEK) : hors de ce que la base peut arrêter ;
  - le propriétaire (`lp_migrations`) ou le superutilisateur, qui peuvent lire la clé ou remplacer `contexte_verifie()` : même classe que S13 et S14 ;
  - les grands objets, hors RLS : une session compromise peut encore en déposer et en relire (ADR-0016). Ils ne donnent accès à aucune ligne d'un dossier ; la liste blanche refuse la base au démarrage tant qu'il en reste ;
  - un journal du serveur qui enregistrerait les paramètres liés des requêtes contiendrait des jetons : ils restent liés à leur session et courts.

## Conséquences
- Une clé de plus à créer, monter (`deploy/terraform`, variable `cle_contexte_secret_name`) et installer par `stockage migrer`. Changer la clé : remplacer le secret, relancer `stockage migrer`, redémarrer l'application. Entre les deux, les requêtes sont refusées.
- Un aller-retour de plus par transaction (lecture du pid), et deux HMAC-SHA256 par requête, calculés en SQL : négligeable devant le reste.
- Preuves (sur PostgreSQL réel, `just test-pg`), chacune avec son contrôle positif :
  - `tenant_contexte_pose_sans_signature_ignore` : la menace de l'issue, les anciens paramètres posés à la main n'ouvrent rien ;
  - `tenant_jeton_forge_refuse` : autre clé, dossier ou utilisateur remplacé, signature d'un autre jeton, dossier ajouté ;
  - `tenant_jeton_rejoue_refuse` : autre session, jeton expiré ;
  - `sec_cle_contexte_illisible`, `sec_cle_contexte_table_temporaire_ignoree`, `sec_cle_contexte_absente_ou_differente` (dont la rotation), `sec_liste_blanche_cle_contexte`, `sec_pg_demarrage_verifie_le_role` (serveur) ;
  - `hmac_vecteurs_rfc_4231` : le HMAC de l'application sur les vecteurs de la RFC 4231 ; l'accord entre Rust et SQL est prouvé par chaque contrôle positif.
- Sur une base déjà en service : `stockage migrer` applique la migration 5 et installe la clé en une fois ; le serveur de la version précédente, qui pose encore les anciens paramètres, ne voit plus rien dès la migration appliquée. Migrer et changer l'image ensemble.
