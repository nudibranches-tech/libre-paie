# libre-paie

Binaire unique du projet : serveur axum, ligne de commande et worker de calcul.

## Décisions d'architecture
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : monolithe modulaire, un binaire.

## Ligne de commande
- `libre-paie` : affiche sa version.
- `libre-paie serveur [--adresse hôte:port] [--referentiel chemin] [--hote hôte:port]... [--demonstration-sans-authentification]` :
  sert l'interface de démonstration (écrans 01 à 06) sur `127.0.0.1:8080` par défaut, jusqu'à
  Ctrl-C. **Refuse de démarrer hors boucle locale** (code 1) sans le drapeau explicite
  `--demonstration-sans-authentification`, qui affiche alors un bandeau rouge sur chaque page ;
  le Terraform ne l'utilise jamais. `--hote` ajoute un nom admis dans l'en-tête `Host`.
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

- **Données** : trait `Depot` (`depot.rs`), méthodes `async` natives ; toute lecture reçoit le
  `Tenant` de la session. Implémentation en mémoire (`memoire.rs`), rangée par cabinet. Le
  stockage PostgreSQL (`paie-stockage`, à venir) implémentera le même trait.
- **Calcul** : `calcul.rs` résout l'instantané, appelle `paie_moteur::calculer_scelle` puis
  `paie_bulletin::produire(&BulletinScelle, …)`. Le contrôle et le bulletin ne lisent que la sortie scellée. L'interface n'additionne ni n'arrondit aucun montant. Le moteur étant
  pur, les issues sont gardées en mémoire, indexées par l'empreinte des entrées.
- **Session** : `session.rs` injecte une session fixe (gestionnaire de démonstration). C'est le point
  d'insertion d'OIDC : **TODO : authentification OIDC, à venir** (aucune authentification aujourd'hui).
- **Garde-fous** (`garde.rs`, échec fermé) : écoute sur une boucle locale seulement, sauf mode
  démonstration explicite ; en-tête `Host` en liste blanche (421 sinon, contre le rebinding DNS) ;
  toute méthode non sûre exige `Sec-Fetch-Site: same-origin` ou un `Origin` égal à l'hôte servi
  (403 sinon). Le jeton CSRF lié à la session viendra avec l'authentification OIDC.
- **Démonstration** : `demo/cabinet.toml` et les entrées des bulletins de référence
  (`tests/golden/cas/`), voir [`demo/README.md`](demo/README.md). Le référentiel est lu sur le
  disque (`--referentiel`) et complété par `tests/golden/referentiel-complement/`.
- **Aucune ressource externe** : polices, feuille de style et htmx sont inclus dans le binaire
  (`statique/`) ; chaque réponse porte `Content-Security-Policy: default-src 'self'…`.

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

## Tests (`src/serveur/tests.rs`)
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
- `exposition_refusee_hors_boucle_locale_sans_mode_demonstration`,
  `mode_demonstration_expose_affiche_un_bandeau`, et dans `tests/cli.rs`
  `serveur_refuse_une_adresse_publique_sans_mode_demonstration` (le binaire s'arrête, code 1).
- `hote_hors_liste_blanche_refuse` et `post_d_une_autre_origine_refuse`, avec leurs contrôles
  positifs ; mutations vérifiées (garde retirée : les tests échouent).
- `just deploiement-garde-fous` : le module Terraform ne déploie pas l'application par défaut,
  refuse `deploy_app` sans `authentification_activee`, n'expose rien par défaut (contrôle
  statique, testé par 6 mutations ; `tofu test` impossible hors ligne, le provider n'est pas
  téléchargeable).
- `accessibilite_de_base_des_six_ecrans` (+ deux contrôles positifs) : `lang`, lien d'évitement,
  repères, un seul `h1`, aucun saut de niveau de titre, chaque champ étiqueté, chaque tableau
  légendé, chaque `th` avec `scope`, aucun bouton sans texte.
- `nom_du_test_golden` : le test cité dans la chaîne de preuve existe dans le harnais du moteur.

## Pas fait
- **Authentification** (OIDC, à venir), rôles, jeton CSRF lié à la session.
- Saisie et modification : variables, contrat, taux AT/MP, paramétrage (mutuelle, prévoyance).
  Les écrans les affichent en lecture seule ; seules la confirmation de la saisie et le lancement
  du calcul sont des actions.
- Validation des bulletins : le bouton est désactivé, car aucun bulletin n'est émissible.
- Écarts avec le mois précédent : pas d'historique sans stockage.
- Compteurs de congés payés (crate `paie-conges`), écrans 07 à 09.
- Accessibilité : contrôles structurels automatiques seulement. Les contrastes des couples texte et
  fond de la feuille ont été calculés avec la formule WCAG 2 (le plus faible : 4,71:1, gris
  secondaire sur fond rouge pâle), pas mesurés sur les pages rendues ; aucun test avec un lecteur
  d'écran ; pas d'audit RGAA.
- Mode sombre, mode compact.
