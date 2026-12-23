# libre-paie

Binaire unique du projet : serveur axum, ligne de commande et worker de calcul.

## Décisions d'architecture
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : monolithe modulaire, un binaire.
- [ADR-0017](../../docs/adr/ADR-0017-dsn-essai-et-conges-dans-le-serveur.md) : DSN d'essai et congés dans le serveur.
- [ADR-0020](../../docs/adr/ADR-0020-conges-bulletin-cloture.md) : congés dans le bulletin, clôture mensuelle, congés d'ancienneté Syntec.

## Démarrer en deux minutes

```sh
just demo      # démonstration en mémoire : six dossiers fictifs, http://127.0.0.1:8080/
just demo-pg   # PostgreSQL jetable (docker ou podman) : mêmes dossiers fictifs, chiffrés en base
```

- **`just demo`** lance le serveur en boucle locale, sans connexion, sur le dépôt en mémoire et
  les données de démonstration (`demo/`). Les dossiers de démonstration sont en lecture seule ;
  « Nouveau dossier » crée un dossier saisissable (perdu à l'arrêt).
- **`just demo-pg`** (`scripts/demo-pg.sh`) démarre un PostgreSQL **jetable** (image figée,
  publié sur 127.0.0.1 seulement), crée les trois rôles comme un déploiement conforme, applique
  les migrations (`libre-paie stockage migrer`), amorce le cabinet de démonstration et son
  gestionnaire fictif (seule étape en superutilisateur : l'application ne crée ni cabinet ni
  utilisateur), tire une KEK au hasard, **recrée les dossiers fictifs de la démonstration par le
  dépôt PostgreSQL** (`libre-paie stockage amorcer-demo` : dossiers, contrats de protection
  sociale, établissements, salariés et fiches chiffrées, paramétrage et comptes de congés ; pas les
  données DSN, qui ne se saisissent pas encore sur PostgreSQL), puis lance le serveur en
  `LIBRE_PAIE_DEPOT=postgresql`.
  Au démarrage, le serveur vérifie le rôle `lp_execution` par sa liste blanche fermée. **Ctrl-C
  arrête le serveur et supprime le conteneur, l'URL et la KEK** : les données sont perdues. Si le
  script est tué brutalement, `docker ps --filter label=libre-paie.demo-pg` montre le conteneur
  restant (`docker rm -f` pour le supprimer).

Parcours de test (dans les deux modes) : « Nouveau dossier » → « Ajouter un établissement »
(taux AT/MP en pourcentage, par exemple 0,9) → « Prévoyance et santé » (contrats du dossier :
sans eux, le calcul est refusé) → « Ajouter un salarié » (contrat Syntec, variables
du mois, cumuls) → « Variables du mois » : confirmer → « Lancer le calcul » → contrôle et
bulletin (non émissible : le référentiel n'est pas validé). Exemple fictif qui reproduit le
bulletin de référence 02 : SIREN 999999915, SIRET 99999991500013 (libres dans les deux
démonstrations, dont les dossiers fictifs occupent les autres SIREN), commune 75108, territoire
`metropole`, période 2026-12, forfait social « oui », ETAM non-cadre, entrée le 2026-12-01,
1 897,39 €, 151,67 h, 154 unités théoriques, grille du taux non personnalisé, cumuls nuls ;
contrats de `tests/golden/contrats-psc.toml` (non-cadres : prévoyance 0,4 % et 0,45 % en tranche
1, 0,55 % et 0,55 % en tranche 2, santé 32,20 € et 48,30 €). NIR fictif : 180019999999940.

## Ligne de commande
- `libre-paie` : affiche sa version.
- `libre-paie stockage migrer` : applique les migrations de `paie-stockage`, connecté en
  `lp_migrations` (`LIBRE_PAIE_MIGRATIONS_DATABASE_URL` ou `…_FILE`, schéma `LIBRE_PAIE_SCHEMA`,
  `paie` par défaut).
- `libre-paie stockage amorcer-demo --je-confirme-base-jetable [--referentiel chemin]` : recrée la
  démonstration fictive dans la base jetable de `just demo-pg`. Refus **avant toute connexion et
  toute lecture de la KEK** sans le drapeau, ou sans `LIBRE_PAIE_DB_TLS=desactive_boucle_locale`
  (qui impose un hôte effectif de la boucle locale) ; refus si le cabinet de démonstration a déjà
  des dossiers (le rôle d'exécution, sous RLS, ne voit pas les dossiers des autres cabinets).
- `libre-paie stockage verifier-role` : vérifie le rôle d'exécution par sa liste blanche fermée
  (ADR-0016), avec l'URL du serveur ; à lancer après chaque migration sur un environnement réel.
- `libre-paie serveur [--adresse hôte:port] [--referentiel chemin] [--hote hôte:port]... [--annuaire fichier.toml]` :
  sert l'interface (écrans 01 à 09) sur `127.0.0.1:8080` par défaut, jusqu'à Ctrl-C.
  - Sans configuration OIDC : démonstration **locale** (gestionnaire fictif, sans connexion), et
    **refus de démarrer hors boucle locale** (code 1).
  - Avec la configuration OIDC (variables ci-dessous) et un annuaire : la découverte et le JWKS
    sont lus et validés **avant** l'écoute ; un échec arrête le démarrage (code 1). Alors
    seulement, une adresse publique est admise.
  - `--hote` ajoute un nom admis dans l'en-tête `Host` ; l'hôte de l'URL publique l'est d'office.
- `libre-paie referentiel verifier [chemin] [--statuts]` : valide `referentiel/` (ADR-0009) avec `paie-referentiel` ; code de sortie 0 si conforme, 1 sinon, 2 si l'usage est invalide.
- `libre-paie referentiel resoudre <id> --effet AAAA-MM-JJ --connu <instant RFC 3339> [--cle dimension=valeur]` : lit un paramètre ; une date seule pour `--connu` est refusée.

## Serveur de l'interface (`src/serveur/`)

| Écran | Route | Contenu |
|---|---|---|
| 01 Cabinet | `GET /` | dossiers, état de la paie, alertes bloquantes, filtre (htmx) |
| 02 Dossier | `GET /dossiers/{d}` | employeur, établissements (taux AT/MP), salariés, filtre (htmx) |
| 03 Fiche salarié | `GET /dossiers/{d}/salaries/{s}` | identité, contrat, prélèvement à la source, mois en cours |
| 04 Variables | `GET /dossiers/{d}/variables` | éléments du mois, confirmation par salarié (`POST …/confirmer`), lancement du calcul (`POST /dossiers/{d}/calcul`) |
| 05 Contrôle | `GET /dossiers/{d}/controle[?salarie=&deplier=]` | bulletins, refus, non-émission, **chaîne de preuve** de chaque montant |
| 06 Bulletin | `GET /dossiers/{d}/salaries/{s}/bulletin` et `…/bulletin.pdf` | bulletin clarifié de `paie-bulletin`, filigrane, PDF déterministe |
| Saisie : dossier | `GET /dossiers/nouveau`, `POST /dossiers` ; `GET`/`POST /dossiers/{d}/modifier` | raison sociale, SIREN, adresse, période, effectifs, régularisation RGDU (Syntec) |
| Saisie : établissement | `GET …/etablissements/nouveau`, `POST /dossiers/{d}/etablissements` ; `GET`/`POST …/etablissements/{e}/modifier` | SIRET, NAF, commune et code INSEE, territoire, versement mobilité, horaire collectif, taux AT/MP notifié |
| Saisie : salarié | `GET …/salaries/nouveau`, `POST /dossiers/{d}/salaries` ; `GET`/`POST …/salaries/{s}/modifier` | identité et NIR (création seulement), emploi, statut, position, coefficient, contrat, prélèvement à la source, variables du mois, cumuls |
| Saisie : déclarant | `GET`/`POST /dossiers/{d}/declarations` | émetteur, contact (et son objet dans la DPAE), siège, point de dépôt, type d'envoi, numéro d'ordre, date de versement des salaires du mois (ADR-0022) |
| Saisie : déclarations d'un établissement | `GET`/`POST …/etablissements/{e}/declarations` | adresse, Urssaf, retraite complémentaire (NIC et IDCC imposés) |
| Saisie : déclarations d'un salarié | `GET`/`POST …/salaries/{s}/declarations` | naissance, sexe, adresse, contrat au sens DSN (codes de la norme en listes), ancienneté, taux PAS, heures, embauche (heure, période d'essai, santé au travail) ; nom, prénoms et NIR imposés par l'identité chiffrée |
| Saisie : paramétrage des congés | `GET`/`POST /dossiers/{d}/conges/parametrage` | unité, politique de solde, début de la période de référence, jours décomptés, fractionnement stipulé, calendrier des jours fériés chômés |
| 10 DPAE d'essai | `GET …/salaries/{s}/dpae` et `…/dpae/fichier` | signalement DPAE de `paie-dpae` (nature 10, **essai**), délai légal, rapport du validateur natif, téléchargement (`no-store`, nom sans donnée personnelle) ; rien n'est transmis |
| 07 DSN d'essai | `GET /dossiers/{d}/dsn` et `GET /dossiers/{d}/dsn/{établissement}/fichier` | DSN mensuelle **d'essai** par établissement (`paie-dsn`), rapport du validateur natif, non-émissibilité expliquée, téléchargement (octets exacts, `no-store`) ; aucun mode réel, rien n'est transmis |
| 08 Congés du dossier | `GET /dossiers/{d}/conges` | paramétrage (unité, période de référence, fériés chômés), compteurs de chaque salarié, demandes en attente |
| 09 Congés d'un salarié | `GET /dossiers/{d}/salaries/{s}/conges` | compteurs par période de référence (acquis, pris, solde, échéance), journal, demandes et historique ; saisie (`POST …/conges/demandes`), décisions (`POST …/conges/demandes/{n}/{valider-employeur,refuser-employeur,valider-gestionnaire,refuser-gestionnaire,annuler}`) |

- **Données** (ADR-0018) : trait `Depot` (`depot.rs`), méthodes `async` natives ; toute lecture
  et toute écriture reçoivent le `Tenant` de la session. Deux implémentations :
  - en mémoire (`memoire.rs`), rangée par cabinet : démonstration et tests ;
  - PostgreSQL (`postgres.rs`) sur `paie-stockage` : une transaction de dossier par opération,
    contexte posé en base et RLS forcée ; le dépôt vérifie d'abord que le dossier fait partie
    des mandats actifs du cabinet du tenant. Codes d'URL = UUID. L'identifiant de l'annuaire doit
    être l'UUID de `paie.utilisateur` (sinon refus). Toute donnée personnelle est chiffrée par la
    clé du dossier : nom, prénoms et NIR, et, en documents versionnés en ajout seul
    (`documents.rs`), la fiche de paie, les données DSN, le paramétrage et les comptes de congés
    (ADR-0018). Chaque écriture de saisie remet la paie du mois en saisie dans la même
    transaction. TLS exigé vers PostgreSQL, serveur authentifié (`sslmode=verify-full` ou `verify-ca`).
- **Saisie** (`saisie.rs`, `vues/saisie.rs`) : formulaires validés côté serveur par des fonctions
  pures, sans valeur par défaut (choix jamais présélectionnés, champ inconnu ou en double
  refusé), clés de SIREN, SIRET et NIR vérifiées, nombres exacts. Un refus réaffiche le
  formulaire (422) avec les erreurs sous chaque champ et un récapitulatif. Toute écriture rouvre
  la saisie du mois (calcul annulé) ; une fiche modifiée redevient « à confirmer ». Les dossiers
  de démonstration sont en lecture seule.
- **Données déclaratives** (`declaratif.rs`, `vues/declaratif.rs`, ADR-0022) : validation pure,
  chaque code contrôlé par la norme (catalogues de `paie-dsn` et `paie-dpae`), ce qui ne se saisit
  pas imposé par le serveur ; document chiffré par dossier, écrit à version attendue.
- **DPAE** (`dpae.rs`, `vues/dpae.rs`) : assemble l'embauche de `paie-dpae`, date et heure de la
  déclaration en heure légale de métropole ; essai seulement, rien n'est transmis.
- **DSN** (`dsn.rs`) : assemble l'entrée de `paie_dsn::generer` (données déclaratives + bulletins
  scellés), **force l'essai** et refuse un résultat réel. Rien n'est transmis.
- **Congés** (`conges.rs`, `reprise_conges.rs`, `cloture.rs`) : seuls modules qui appellent
  `paie-conges` (décompte, solde, transitions, prises, acquisitions). Un congé payé validé dans la
  période de paie est repris par le bulletin dans le cas couvert (ADR-0020) ; tout autre congé
  validé **bloque** le calcul du salarié (étape « congés »), avec son motif. La clôture mensuelle
  (`POST /dossiers/{d}/cloture`, écran 05) fige le mois, acquiert les congés, attribue en mai les
  congés d'ancienneté Syntec et cumule les rémunérations de référence.
- **Calcul** : `calcul.rs` résout l'instantané, appelle `paie_moteur::calculer_scelle` puis
  `paie_bulletin::produire(&BulletinScelle, …)`. Le contrôle et le bulletin ne lisent que la sortie scellée. L'interface n'additionne ni n'arrondit aucun montant. Le moteur étant
  pur, les issues sont gardées en mémoire, indexées par l'empreinte des entrées.
- **Authentification** (`src/serveur/auth/`) : voir la section dédiée ci-dessous. Un handler
  n'obtient le `Tenant` (cabinet et utilisateur) que par `Session::autoriser(Action)`.
- **Garde-fous** (`garde.rs`, échec fermé) : écoute hors boucle locale seulement avec l'OIDC
  validé au démarrage ; en-tête `Host` en liste blanche (421 sinon, contre le rebinding DNS) ;
  toute méthode non sûre exige `Sec-Fetch-Site: same-origin` ou un `Origin` égal à l'hôte servi
  (403 sinon ; en mode OIDC, en `https://` seulement), **puis** le jeton CSRF de la session.
- **Démonstration** : `demo/cabinet.toml` et les entrées des bulletins de référence
  (`tests/golden/cas/`), voir [`demo/README.md`](demo/README.md). Le référentiel est lu sur le
  disque (`--referentiel`) et complété par `tests/golden/referentiel-complement/`.
- **Aucune ressource externe** : polices, feuille de style et htmx sont inclus dans le binaire
  (`statique/`) ; chaque réponse porte `Content-Security-Policy: default-src 'self'…`.

## Authentification et autorisations (ADR-0014)

Modèle de menaces : [`docs/securite/authentification-menaces.md`](../../docs/securite/authentification-menaces.md).

```mermaid
sequenceDiagram
    participant N as Navigateur
    participant L as libre-paie
    participant F as Fournisseur OIDC
    N->>L: GET /auth/connexion?retour=/…
    L->>L: flux : state, nonce, vérificateur PKCE, retour (10 min), chiffré et authentifié
    L-->>N: 303 vers F (code, S256, acr_values) + cookie de flux __Host-lp_flux (le flux chiffré)
    N->>F: authentification (second facteur selon le rôle)
    F-->>N: 303 /auth/retour?code&state
    N->>L: GET /auth/retour + cookie de flux (state égal, flux jamais consommé)
    L->>F: POST code + vérificateur (+ secret du client)
    F-->>L: ID token (le jeton d'accès est ignoré)
    L->>L: JWKS (cache), iss, aud/azp, exp, iat, nonce → (iss, sub)
    L->>L: annuaire : utilisateur actif ? habilitations ? MFA exigée et prouvée ?
    L-->>N: 303 + cookie __Host-lp_session (HttpOnly, Secure, SameSite=Lax), nouvel identifiant
```

- **Aucun jeton dans le navigateur** : la session vit côté serveur ; le cookie ne porte qu'un
  identifiant opaque de 256 bits, régénéré à chaque connexion (l'ancienne session est fermée).
  La table des sessions est indexée par l'empreinte SHA-256 de l'identifiant. Session : 8 h au
  plus, 30 min d'inactivité.
- **Flux sans état serveur** : un flux ouvert n'occupe aucune place côté serveur ; il voyage dans
  le cookie de flux, chiffré et authentifié (ChaCha20-Poly1305, clé tirée au démarrage). L'usage
  unique est gardé par une table bornée des flux consommés, qui évince le plus ancien au lieu de
  refuser. Un anonyme ne peut donc pas bloquer les connexions des autres.
- **ID token** (`auth/jeton.rs`, fonction pure, heure en paramètre) : algorithmes `RS256`,
  `PS256`, `ES256` seulement (jamais `none` ni HMAC) ; clé choisie par `kid` **et** algorithme ;
  `iss` égal octet pour octet ; `aud` contient le client, `azp` exigé si plusieurs audiences ;
  `exp`, `iat`, `nbf` (60 s de tolérance, 10 min d'âge au plus) ; `nonce` comparé en temps
  constant.
  JWKS en cache 1 h, relu au plus une fois par minute sur `kid` inconnu.
- **Les revendications identifient, l'annuaire autorise** (`auth/annuaire.rs`) : (`iss`, `sub`)
  désigne un utilisateur de libre-paie ; ses rôles et rattachements viennent de l'annuaire, relu
  **à chaque requête**. Un utilisateur inconnu, désactivé, sans habilitation ou rattaché à
  plusieurs cabinets est refusé ; une désactivation ferme la session à la requête suivante.
- **Rôles** (`auth/autorisation.rs`, fonction pure, matrice testée) :

  | Rôle | Accordé | MFA |
  |---|---|---|
  | Responsable, Gestionnaire (cabinet) | écrans 01 à 09 des dossiers du cabinet, confirmation de la saisie, calcul, clôture du mois, DSN d'essai, congés : saisie pour le salarié, décision du gestionnaire, annulation | exigée |
  | Employeur (un dossier) | lecture de son dossier (02 à 06, 08, 09) ; décision de l'employeur sur une demande de congé | exigée |
  | Salarié | ses bulletins (06 et PDF), ses congés (09) : demande et annulation | non |
  | Manager (dossier, équipe) | congés de son équipe (09) : lecture et décision de premier niveau | non |

  Hors périmètre : 404, comme une donnée inexistante. Rôle insuffisant : 403.
- **MFA** : `LIBRE_PAIE_MFA_ACR` et `LIBRE_PAIE_MFA_AMR` listent les valeurs qui prouvent un
  second facteur. Les `acr` sont demandées au fournisseur (`acr_values`). Un rôle qui exige la MFA
  sans preuve dans le jeton est refusé ; une session sans MFA dont l'utilisateur reçoit un tel
  rôle est fermée.
- **CSRF** : jeton aléatoire par session, champ `_csrf` des formulaires ou en-tête
  `x-csrf-token`, vérifié en temps constant sur toute méthode non sûre, après le contrôle
  d'origine de `garde.rs`. Un champ en double est refusé.
- **Journal d'audit** (`auth/audit.rs`) : connexions réussies et refusées (motif codé),
  déconnexions, sessions révoquées, changements d'habilitations, refus d'accès, refus CSRF,
  actions sensibles (avant exécution). Ajout seul (une seule opération, `consigner`), une ligne
  JSON par événement préfixée `audit ` sur la sortie d'erreur. Aucun jeton, code, `state`,
  `nonce`, cookie ni secret : les événements sont des types fermés ; le sujet d'une identité
  inconnue n'y figure que sous forme d'empreinte courte. Les valeurs venues du client ou du
  fournisseur (chemin, codes, `acr`, `amr`) sont bornées (`ChampBorne`). Les refus de connexion
  qu'un anonyme provoque à volonté sont limités à 20 lignes par minute ; le surplus est compté
  (`refus_anonymes_ecartes`). Un échec d'échange porte sa cause dans une liste fermée
  (`fournisseur_injoignable`, code d'erreur OAuth reconnu, classe du statut…). Journal
  indisponible : action refusée.
- **Déconnexion** : `POST /auth/deconnexion` (CSRF) ferme la session et renvoie vers
  `/auth/deconnecte` (redirection locale : `form-action 'self'` interdit à un formulaire
  d'aboutir chez le fournisseur). Cette page propose la déconnexion chez le fournisseur
  (`end_session_endpoint`, s'il en annonce un) par un lien qui ne porte que `client_id` : aucun
  jeton ne passe par le navigateur, et le fournisseur demande confirmation.

### Configuration du dépôt (`serveur/config.rs`)

| Variable | Rôle |
|---|---|
| `LIBRE_PAIE_DEPOT` | `memoire` (défaut si aucune variable du stockage n'est posée) ou `postgresql` |
| `LIBRE_PAIE_DATABASE_URL` ou `LIBRE_PAIE_DATABASE_URL_FILE` | URL du rôle `lp_execution` (secret), l'une ou l'autre |
| `LIBRE_PAIE_KEK_FILE` | KEK (64 chiffres hexadécimaux, fichier 0400 ou 0600) |
| `LIBRE_PAIE_SCHEMA` | schéma, `paie` par défaut |
| `LIBRE_PAIE_DB_CONNEXIONS` | taille du pool, 8 par défaut |
| `LIBRE_PAIE_DB_TLS` | `desactive_boucle_locale` seulement : connexion sans TLS admise vers la boucle locale effective (conteneur de `just demo-pg`) ; sans elle, l'URL doit porter `sslmode=verify-full` (recommandé) ou `verify-ca` ; `require` est refusé (pas d'authentification du serveur), comme `hostaddr` et les sockets |
| `LIBRE_PAIE_IA` | `desactivee` (défaut) ou `passerelle` : explication du bulletin par l'IA locale (ADR-0024) |
| `LIBRE_PAIE_IA_URL` | point `chat/completions` de la passerelle ; `https` exigé, sauf `http` vers `127.0.0.1` ou `[::1]` |
| `LIBRE_PAIE_IA_MODELE` | nom réel du modèle épinglé ; une réponse d'un autre modèle est refusée |
| `LIBRE_PAIE_IA_CLE_FILE` | fichier de la clé d'API (jamais la clé elle-même) |
| `LIBRE_PAIE_IA_DELAI` | délai d'un échange en secondes, 20 par défaut (1 à 120) |

Échec fermé : une variable du stockage sans `LIBRE_PAIE_DEPOT=postgresql`, deux sources d'URL,
une KEK absente ou trop ouverte, un rôle hors de sa liste blanche arrêtent le démarrage ; le mode
mémoire est refusé avec l'OIDC. L'URL n'est jamais écrite.

### Configuration OIDC

| Variable | Rôle |
|---|---|
| `OIDC_ISSUER_URL` | émetteur (https), comparé exactement à `iss` et au document de découverte |
| `OIDC_CLIENT_ID` | client (audience attendue) |
| `OIDC_CLIENT_SECRET` | secret d'un client confidentiel (absent : client public) ; jamais affiché. Envoyé en `client_secret_basic` si le fournisseur l'annonce (ou n'annonce rien), sinon en `client_secret_post` ; aucune méthode compatible avec `token_endpoint_auth_methods_supported` : refus au démarrage |
| `OIDC_SCOPES` | portées, `openid` obligatoire |
| `OIDC_HOTES_ADMIS` | facultatif : hôtes (`hôte[:port]`, virgules) admis pour les points du fournisseur en plus de l'hôte de l'émetteur ; sans elle, un point annoncé sur un autre hôte arrête le démarrage |
| `LIBRE_PAIE_URL_PUBLIQUE` | origine publique (https) ; redirection : `<origine>/auth/retour` |
| `LIBRE_PAIE_MFA_ACR`, `LIBRE_PAIE_MFA_AMR` | valeurs qui prouvent un second facteur ; au moins une |
| `LIBRE_PAIE_ANNUAIRE_FILE` (ou `--annuaire`) | annuaire TOML des utilisateurs |

Une configuration partielle arrête le démarrage. Format de l'annuaire : `[[utilisateur]]` (`id`,
`emetteur`, `sujet`, `nom`, `actif`) et ses `[[utilisateur.habilitation]]` (`role`, `cabinet` en
UUID, `dossier`, `salarie`, `equipe` selon le rôle) ; tout champ inconnu est refusé.

### Choix des dépendances OIDC
- **`jsonwebtoken` 9.3** (sans fonctionnalité par défaut) pour la vérification des signatures :
  elle s'appuie directement sur **ring**, seul fournisseur cryptographique admis.
  - `openidconnect` 4 est écarté : il tire `rsa` (RUSTSEC-2023-0071, attaque Marvin, sans
    correctif) et `chrono`, que `cargo deny` refuse.
  - `jsonwebtoken` 10 et suivantes n'offrent que `aws_lc_rs` (interdit) ou `rust_crypto`
    (`rsa`, même avis).
  - La validation des revendications reste écrite ici (`jeton.rs`), avec l'heure en paramètre :
    `jsonwebtoken` ne fait que la signature.
- **Transport** : `hyper-util` + `hyper-rustls` (ring, racines du système, HTTP/1, https
  seulement), 10 s et 1 Mio au plus par réponse. `reqwest` 0.13 est écarté : son vérificateur
  tire `webpki-root-certs` (licence CDLA-Permissive-2.0, hors liste).
- Aucune de ces crates ne dépend d'`async-trait` ; les traits du module (`Transport`,
  `Annuaire`, `Journal`) rendent des futures en boîte, utilisables en objets.
- rustls marque `crypto::ring::default_provider` comme déprécié (pas d'échange de clés
  post-quantique) : l'usage est assumé et commenté, faute d'autre fournisseur admis.

### Suites du branchement sur `paie-stockage`
- **Données** : fait (ADR-0018), voir « Données » plus haut.
- **Annuaire** : une implémentation PostgreSQL du trait `Annuaire` lira `utilisateur`,
  `appartenance` et `mandat`. Correspondance des rôles : `cabinet_admin` → Responsable,
  `cabinet_gestionnaire` → Gestionnaire, `employeur_admin` et `employeur_gestionnaire` →
  Employeur, `salarie` → Salarié. À ajouter au schéma : l'**émetteur** à côté de `sujet_oidc`
  (unicité sur le couple), le rôle **manager** et son équipe, et l'accès d'un salarié à ses
  bulletins (la RLS du stockage ne lui ouvre rien).
- **Contexte tenant** : fait. Le dépôt PostgreSQL pose `lp.utilisateur_id` et `lp.dossier_id`
  par transaction (`Stockage::ouvrir`) ; la RLS revérifie en base l'appartenance et le mandat.
- **Journal d'audit** : une table en ajout seul (droits `INSERT` seuls pour `lp_execution`),
  ou le registre chaîné.
- **Sessions** : une table, pour que plusieurs réplicas partagent les sessions.

### Direction visuelle : « le registre et le code »
- Une interface de travail dense : **Source Sans 3** (Adobe, variable, chiffres tabulaires
  `tabular-nums` sur tous les montants), corps 15 px, tableaux serrés, alignement à droite des
  montants.
- **La loi parle dans une autre voix** : **Spectral** (Production Type, fonderie parisienne), en
  bordeaux, réservée au texte applicable de la chaîne de preuve, au `§` de la marque et des
  boutons « pourquoi ». Rien d'autre n'est en Spectral.
- **La couleur porte l'état**, toujours doublée d'un pictogramme et d'un texte : à préparer
  (ardoise, ○), calculée (bleu, ∑), validée (vert, ●), bloquée (rouge plein, ✕). **Non émissible**
  a sa propre matière : le hachuré ambre, repris du filigrane du bulletin (pastille, bandeau de
  démonstration, bord du bulletin).
- Le cycle du mois (variables, calcul, contrôle, validation, DSN) est une vraie séquence : seul
  endroit numéroté.
- Le différenciateur (écran 05) : chaque ligne se déplie en quatre maillons reliés par un fil :
  calcul, paramètres (valeur, `id`, statut validée ou non), **§ texte applicable**, règle Catala
  (fichier:ligne) et test `regle_golden_*` qui la rejoue. Lien direct : `?salarie=…&deplier=<rubrique>`.
- Pas de mode sombre (optionnel dans la demande, non fait).

### Ressources tierces (vendorées, vérifiées le 2026-12-19)
| Fichier | Origine | Licence |
|---|---|---|
| `statique/js/htmx-2.0.11.min.js` | paquet npm `htmx.org` 2.0.11 | 0BSD ([`LICENCE-htmx.txt`](statique/js/LICENCE-htmx.txt)) |
| `statique/polices/source-sans-3-latin-wght-*.woff2` | paquet npm `@fontsource-variable/source-sans-3` 5.3.2 | SIL OFL 1.1 ([`OFL-source-sans-3.txt`](statique/polices/OFL-source-sans-3.txt)) |
| `statique/polices/spectral-latin-{400,600}-*.woff2` | paquet npm `@fontsource/spectral` 5.3.1 | SIL OFL 1.1 ([`OFL-spectral.txt`](statique/polices/OFL-spectral.txt)) |

L'OFL autorise la redistribution des polices avec un logiciel, y compris commercial, à condition
de joindre la licence et de ne pas vendre les polices seules : compatible avec la BUSL 1.1, la licence
commerciale et la bascule en AGPL (ADR-0013). Sous-ensemble « latin » seulement : un glyphe hors de ce jeu s'affiche dans la
police de repli.

## Tests (`src/serveur/tests/`)
- **Saisie** (`tests/saisie.rs`, dépôt en mémoire) : `saisie_de_bout_en_bout_jusqu_au_bulletin`
  (les entrées assemblées depuis les formulaires ont l'empreinte de celles du bulletin de
  référence 02), `saisie_refusee_sans_valeur_par_defaut`, `saisie_exige_le_jeton_csrf`,
  `saisie_echappee_a_l_affichage`, `demonstration_en_lecture_seule`, `formulaires_accessibles`,
  `modification_rouvre_la_saisie`, `tenant_saisie_d_un_autre_cabinet_refusee` (avec contrôle
  positif) ; validation pure dans `saisie.rs` (chaque champ obligatoire retiré est une erreur
  sur ce champ, aller-retour des formulaires) ; configuration dans `config.rs`.
- **Sur PostgreSQL** (`tests/pg.rs`, fonction `test-pg`, lancés par `just test-pg`, conteneur
  jetable du harnais de `paie-stockage`) : les mêmes parcours sur le dépôt PostgreSQL, et les
  tests `tenant_pg_*` (avec contrôle positif) — voir la liste dans le fichier.
- `routes_des_six_ecrans`, `routes_introuvables`, `pdf_du_bulletin` : statut et contenu clé.
- `regle_golden_montants_affiches_par_le_controle` : le net à payer affiché pour chaque salarié
  calculé est le net attendu de son bulletin de référence.
- `echec_ferme_taux_at_mp_manquant_et_parametre_2027_absent`,
  `calcul_refuse_tant_que_la_saisie_n_est_pas_confirmee` : refus, 409, aucun bulletin.
- `tenant_un_cabinet_ne_voit_pas_les_dossiers_d_un_autre` et `tenant_controle_positif`
  (le premier échoue si le dépôt ignore le tenant : vérifié par mutation).
- `aucune_url_externe` (+ contrôle positif) : attributs `src`, `href`, `action`, `hx-*` locaux
  (ni `//`, ni `\`), `url()` de la feuille sous `/statique/`, aucune URL dans les fichiers texte
  servis.
- `csp_exacte_et_fermee` (+ `csp_controle_positif`) : sur chaque réponse, l'en-tête est égal à la
  politique écrite en dur dans le test, et chaque source de chaque directive est `'self'` ou
  `'none'`. Mutations vérifiées : `'unsafe-inline'` ou `*` ajoutés au serveur font échouer le test.
- `hote_hors_liste_blanche_refuse` et `post_d_une_autre_origine_refuse`, avec leurs contrôles
  positifs ; mutations vérifiées (garde retirée : les tests échouent).
- `just deploiement-garde-fous` : le module Terraform ne déploie pas l'application par défaut,
  refuse `deploy_app` sans `oidc`, n'expose rien par défaut, et les environnements du dépôt gardent
  `deploy_app` faux et `oidc` nul, et impose un seul réplica avec `oidc` (contrôle statique,
  10 mutations refusées).
- **Authentification** (`src/serveur/auth/tests/mod.rs`, `src/serveur/tests/oidc.rs`), avec un
  fournisseur d'identité **simulé en processus** (`auth/tests/idp_simule.rs` : découverte, JWKS RSA et
  ECDSA, point de jeton qui vérifie PKCE, client et usage unique du code ; aucun réseau). Chaque
  refus a son contrôle positif :
  - ID token : `signature_refusee`, `hmac_refuse`, `emetteur_refuse`, `audience_refusee`,
    `expiration_et_emission`, `nbf_futur_refuse`, `nonce_et_sujet_refuses`,
    `jetons_forges_refuses`, `controle_positif_rs256_et_es256` ;
  - flux : `connexion_complete_cookie_de_session_sans_jeton`,
    `jeton_refuse_signature_iss_aud_expire`, `nonce_et_retour_rejoues_refuses`,
    `flux_lie_au_navigateur_et_borne_dans_le_temps`, `sans_session_redirige_ou_refuse`,
    `retour_local_seulement`, `retour_local_refuse_les_chemins_douteux`,
    `retour_non_ascii_ramene_a_la_racine`, `redirection_toujours_avec_location`,
    `flux_d_un_tiers_n_empechent_pas_la_connexion`, `cookie_de_flux_authentifie`,
    `flux_sans_plafond_et_table_des_consommes_bornee` ;
  - utilisateurs : `utilisateur_inconnu_ou_desactive_refuse`,
    `mfa_exigee_pour_gestionnaire_et_responsable`, `les_revendications_ne_donnent_aucun_role`,
    `changement_de_role_journalise_et_applique` ;
  - autorisations : `matrice_des_roles`, `tenant_autre_cabinet_par_oidc`,
    `salarie_ne_lit_que_ses_bulletins`, `employeur_lit_son_dossier_sans_agir` ;
  - `csrf_exige_sur_les_formulaires`, `session_regeneree_expiree_et_fermee`,
    `origine_http_refusee_en_mode_oidc`, `cookie_en_double_refuse`,
    `journal_sans_secret`, `journal_borne_les_valeurs_du_client`,
    `retours_invalides_anonymes_limites_dans_le_journal`,
    `cause_d_echec_du_fournisseur_journalisee`, `demarrage_exige_un_fournisseur_valide`,
    `decouverte_refusee_hors_de_l_hote_de_l_emetteur`,
    `methode_d_authentification_du_client_annoncee`, `echange_avec_la_methode_retenue`,
    `jwks_relu_une_fois_par_minute_au_plus` ;
  - `exposition_refusee_hors_boucle_locale_sans_oidc`, et dans `tests/cli.rs`
    `serveur_refuse_une_adresse_publique_sans_oidc`,
    `serveur_refuse_une_configuration_oidc_partielle`.
- **Tests de mutation** (`cargo mutants -p libre-paie` sur `src/serveur/auth/*.rs` et `garde.rs`,
  hors modules de test et `bornes.rs`, hors affichage : `Debug`, libellés, descriptions) :
  389 mutants, 317 tués, 57 non compilables, 15 survivants au premier passage. Chacun a reçu un
  test (rôles multiples, habilitations incohérentes, découverte en http ou sans S256, bornes,
  rattachements superflus, purge des flux…). Le second passage (`--iterate`, 53 mutants) en a
  laissé 2, couverts à leur tour ; une vérification ciblée en a trouvé un dernier
  (responsable lu comme gestionnaire), tué par `rattachements_superflus_refuses`. Constat notable : le contrôle d'origine n'était plus testé,
  masqué par le CSRF ; `post_d_une_autre_origine_refuse` envoie désormais un jeton valide.
  **Ces chiffres précèdent le flux sans état serveur, le limiteur du journal et le choix de la
  méthode du client** : `cargo mutants` n'a pas été relancé sur ce code.
- `accessibilite_de_base_des_six_ecrans` (+ deux contrôles positifs) : `lang`, lien d'évitement,
  repères, un seul `h1`, aucun saut de niveau de titre, chaque champ étiqueté, chaque tableau
  légendé, chaque `th` avec `scope`, aucun bouton sans texte.
- `nom_du_test_golden` : le test cité dans la chaîne de preuve existe dans le harnais du moteur.

## Pas fait
- **Écarts de l'authentification** (ADR-0014) :
  - la preuve de la MFA dépend du fournisseur : il doit émettre un `acr` (ou un `amr`) qui
    distingue une authentification à deux facteurs. Sans cela, les gestionnaires, responsables et
    employeurs ne peuvent pas se connecter (échec fermé) ;
  - sessions, clé des flux et flux consommés en mémoire du processus : un seul réplica
    (précondition du module Terraform) tant que le stockage ne les porte pas ; un redémarrage
    déconnecte tout le monde et invalide les connexions en cours ;
  - pas de déconnexion par canal arrière : une session survit à la déconnexion chez le
    fournisseur jusqu'à son expiration ;
  - annuaire en fichier TOML, chargé au démarrage (un changement exige un redémarrage) ; la
    gestion des utilisateurs et des rôles dans l'application n'existe pas ;
  - une clé retirée du JWKS reste acceptée jusqu'à une heure (durée du cache) ;
  - les écrans ne sont pas adaptés aux rôles employeur et salarié (pas de maquette) : le
    serveur refuse ce qui n'est pas permis, mais la navigation affiche des liens refusés ;
  - pas de reconnexion forcée après un délai (`max_age`, `auth_time`), ni d'élévation de niveau
    d'authentification pour une action sensible.
- Saisie : heures supplémentaires, congés pris, arrêts, indemnité compensatrice, plusieurs
  primes ; historique daté du contrat (avenants) ; clôture du mois et passage au mois suivant
  (les cumuls se saisissent) ; IBAN ; données déclaratives non couvertes (ADR-0022) : médecine
  du travail interne, établissement hors métropole, prélèvement des organismes, adresse du
  salarié à l'étranger, date de versement par salarié.
- Validation des bulletins : le bouton est désactivé, car aucun bulletin n'est émissible.
- Écarts avec le mois précédent : pas d'historique des bulletins.
- Compteurs de congés payés (crate `paie-conges`), écrans 07 à 09.
- Accessibilité : contrôles structurels automatiques seulement. Les contrastes des couples texte et
  fond de la feuille ont été calculés avec la formule WCAG 2 (le plus faible : 4,71:1, gris
  secondaire sur fond rouge pâle), pas mesurés sur les pages rendues ; aucun test avec un lecteur
  d'écran ; pas d'audit RGAA.
- Mode sombre, mode compact.
