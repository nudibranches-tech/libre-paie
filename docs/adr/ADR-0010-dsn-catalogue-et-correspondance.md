# ADR-0010 : DSN, catalogue de la norme et table de correspondance en données

- Statut : proposée. Répond à la tâche T009 de `specs/001-dsn-mensuelle/tasks.md`.
- Contexte : ADR-0003 (le format DSN est une norme technique, pas une règle de droit), ADR-0005 (`paie-dsn`), ADR-0007 (émissibilité).

## Décision

### 1. Catalogue de la norme : données embarquées, chargées et vérifiées
- Le catalogue `fixtures/dsn/<millésime>/{blocs,rubriques,types,controles}.toml` est **embarqué**
  dans le binaire (`include_str!`) et chargé au démarrage par `Norme::charger`, qui refuse tout
  catalogue incohérent (parent, type ou rubrique inconnus, doublon, longueurs, cardinalités,
  expression régulière qui ne compile pas).
- Pas de code engendré par `build.rs` : changer de millésime revient à fournir d'autres fichiers et
  une nouvelle constante d'embarquement. Le générateur et le validateur ne lisent jamais le disque.
- Le **modèle typé** de la DSN mensuelle (`modele.rs`) est écrit à la main, bloc par bloc, à partir
  du catalogue : un test compare ses cardinalités à `blocs.toml`, et tout message construit passe le
  validateur natif (rubriques obligatoires, formats, énumérations) avant d'être écrit.

### 2. Correspondance « lignes du bulletin → codes DSN » : une donnée sourcée, par millésime
- `crates/paie-dsn/donnees/correspondance-P27V01.toml` relie chaque ligne du bulletin du moteur aux
  rémunérations (S21.G00.51), bases (78), composants (79), cotisations individuelles (81) et
  cotisations agrégées Urssaf (S21.G00.23, CTP). Le code n'écrit **aucun** code de cotisation.
- Chaque entrée cite ses sources, porte une **confiance** (primaire, primaire ancienne, déduite) et
  un **statut** (`validee` après revue juridique, sinon `non_validee`).
- Ventilations déclaratives : quand une cotisation du bulletin se déclare en deux parts (complément
  maladie et allocations familiales sous les CTP 635 et 430 depuis 2026), les deux taux sont des
  **paramètres datés de `referentiel/`** (ADR-0009, statut `non_validee` tant qu'ils ne sont pas
  relus sur la source primaire) ; la table ne porte que leurs identifiants, jamais un taux.
  `generer` reçoit le référentiel et les résout à la date du fait générateur de chaque bulletin,
  tels que connus à l'instant `declaration.referentiel_connu_a` (paramètre, aucune horloge). Une
  valeur absente refuse la DSN ; une valeur non validée interdit le réel. Leur somme doit être
  exactement le taux du bulletin, sinon refus : une répartition changée d'un seul côté est
  refusée, une répartition complète datée est suivie. Le complément vaut
  assiette × taux, arrondi au centime comme toute cotisation (ADR-0008) : c'est le seul calcul de
  montant fait par `paie-dsn`, avec l'arrondi à l'euro des blocs agrégés (L. 130-1 CSS ; guide
  Urssaf v5.2, § 1.6 ; méthode du total en question).
- La correspondance des **codes** n'est pas un paramètre bitemporel de `referentiel/` (ADR-0009) :
  elle suit le millésime de la norme, comme le catalogue. Tout taux, lui, vit dans le référentiel. Une évolution en cours d'année (nouveau CTP) se fait
  par une nouvelle table et une révision de cette ADR.
- La table est vérifiée au chargement : sources connues, codes présents dans les énumérations du
  catalogue, chaque ligne Urssaf couverte par une cotisation individuelle **et** une agrégée, chaque
  ligne Agirc-Arrco par une cotisation individuelle.

### 3. Essai et réel : échec fermé
- Le générateur ne reçoit que des `paie_moteur::BulletinScelle` : l'émissibilité vient du sceau du moteur, liée à l'empreinte des entrées, et un sceau qui ne se vérifie plus bloque la DSN. Aucune autre forme de paie n'est acceptée (tests `compile_fail`).
- Le code « essai ou réel » (`S10.G00.00.005`) ne vient **jamais** de l'entrée : ses deux valeurs
  sont des données de la table, et le générateur choisit. Le fichier est **réel** seulement si le
  dossier est configuré pour le réel (`demande_envoi_reel`), que toutes les paies scellées sont
  émissibles et que toute la correspondance employée (codes d'envoi compris) est `validee`. Sinon :
  un **essai** si le dossier ne demande pas le réel, un **refus** s'il le demande. Aujourd'hui,
  aucun envoi réel n'est possible (table entièrement `non_validee`, aucun bulletin émissible).
- La seule API qui produit un fichier est `generer(&[BulletinScelle], …)` : le modèle, son
  assemblage et l'écriture du format physique sont privés à la crate, et `DsnGeneree` ne se
  construit pas hors de `generer` (tests `compile_fail`).
- Réconciliation vérifiée avant toute écriture : pour chaque salarié, cotisations individuelles
  Urssaf et Agirc-Arrco = lignes du bulletin de l'organisme, ventilation 142 = part patronale de la
  131 ; pour l'établissement, Σ81 Urssaf = Σ23 exacte, 22.005 = Σ23 arrondie à l'euro = 20.005.
  Un écart refuse la DSN.
- Contrôles d'ensemble : une même paie scellée déclarée deux fois, une convention du dossier
  différente de celle de l'établissement, des effectifs ou des établissements mêlés, des taux
  agrégés différents : refus.
- Une ligne de bulletin inconnue de la table, ou reconnue mais non prise en charge (arrêt, heures
  supplémentaires, prime, fin de contrat), bloque toute la DSN.

### 4. DSN-Val : oracle local, jamais en CI
- DSN-Val n'est ni versionné ni appelé par la CI (`docs/dsn/depot.md`). Les fichiers générés sont
  figés dans `fixtures/dsn/generees/` et passés à DSN-Val à la main ; le relevé est joint à la PR.

## Conséquences
- Les contrôles du cahier sont du code Rust (un par identifiant), avec des constantes de la norme
  (dates de bascule, codes) propres au millésime P27V01 : un nouveau millésime exige de les relire.
- La revue juridique valide la table entrée par entrée en passant `statut` à `validee`.
