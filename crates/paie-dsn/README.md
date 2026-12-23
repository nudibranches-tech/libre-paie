# paie-dsn

DSN mensuelle P27V01 : catalogue de la norme, format physique, modèle typé, générateur pur et
validateur natif. Spécification : `specs/001-dsn-mensuelle/`. Dépôt : `docs/dsn/depot.md`.

## Décisions d'architecture
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : génération et validateur natif dans le monolithe.
- [ADR-0007](../../docs/adr/ADR-0007-referentiel-bitemporel.md) : un bulletin non émissible interdit un envoi réel.
- [ADR-0010](../../docs/adr/ADR-0010-dsn-catalogue-et-correspondance.md) : catalogue embarqué, table de correspondance sourcée, essai et réel.
- [ADR-0024](../../docs/adr/ADR-0024-dsn-protection-sociale-complementaire.md) : protection sociale complémentaire et forfait social.

## Interface
```rust
let norme = Norme::p27v01()?;                       // catalogue embarqué, vérifié
let table = Correspondance::p27v01(&norme)?;        // lignes du bulletin → codes DSN
let dsn = generer(&norme, &table, &referentiel, &entree, &scelles)?; // &[BulletinScelle] seulement ; pur
let rapport = valider(&norme, &octets);             // anomalies + contrôles non évalués
```

| Module | Rôle |
|---|---|
| `norme` | Chargement de `fixtures/dsn/P27V01/*.toml` ; références croisées, expressions régulières compilées (au sens ASCII de Java). |
| `physique` | Lecture (entrée non fiable : 64 Mio au plus, 256 caractères par ligne, erreurs typées, aucune valeur dans les messages) et écriture du format §3.4. |
| `message` | Arbre des blocs : parent, ordre, cardinalités (`CST-03`, `GEN-STRUCTURE-*`). |
| `modele` | Un type par bloc émis ; `1..*` porté par `UnOuPlus`, `0..*` par `Vec`. |
| `correspondance` | Table `donnees/correspondance-P27V01.toml`, vérifiée contre le catalogue. |
| `generateur` | `DsnMensuelleEntree` + bulletins **scellés** du moteur (`BulletinScelle`, seule entrée admise ; sceau vérifié) → fichier ; échec fermé ; validation native du résultat. |
| `validation` | Contrôles génériques (longueur, blancs, format, énumération, date, usage O/I, total des rubriques) et contrôles explicites du cahier, un par identifiant. |

## Fait
- Catalogue chargé et vérifié (`dsn_catalogue_*`).
- Parseur et écriture : aller-retour octet pour octet sur la fixture, proptests, cible de fuzzing
  `fuzz/fuzz_targets/fuzz_parse_dsn.rs` (parseur puis validateur complet).
- Validateur : 307 contrôles explicites du cahier implémentés sur 345 classés `deterministe`
  (223 sur 253 en p1), chacun avec un cas positif et un cas négatif (`tests/cas-controles/*.toml`,
  test `controles.rs`) ; le rapport liste les 108 autres contrôles comme **non évalués**, avec leur
  motif. Recoupement avec DSN-Val sur les fixtures (`tests/attendus.rs`).
- Générateur : bulletins des cas de référence 01, 02, 03, 04, 07, 08, 10 et DSN à deux salariés
  (01 + 02) ; fichiers figés dans `fixtures/dsn/generees/`, **0 anomalie avec DSN-Val 2027.1.0.6**
  (relevé local du 2026-12-19, voir son README). Déterminisme et isolation de deux dossiers
  (`tenant_dsn_deux_dossiers_en_parallele`).
- Montant net versé (`S21.G00.50.004`) : net fiscal moins CSG non déductible et CRDS, avant
  prélèvement à la source (définition de la rubrique, expression de la table) ; attendu
  indépendant `regle_dsn_montant_net_verse_avant_pas`. Refus si le bulletin porte un élément que
  la définition ne place pas (versement non soumis, autre retenue, élément du net fiscal hors
  définition) ou si le revenu est intégralement non imposable.
- Entrée réduite à `paie_moteur::BulletinScelle` : déclarer un `Bulletin` nu, un couple entrées + bulletin, un sceau désérialisé, construit ou rendu émissible ne compile pas (doctests `compile_fail` de `generateur.rs`).
- API de production réduite à `generer` : modèle, assemblage et écriture privés ; code d'envoi
  choisi par le générateur, jamais par l'entrée ; `DsnGeneree` non constructible (doctests
  `compile_fail`). Réel seulement si le dossier le demande, que toutes les paies sont émissibles
  et que la correspondance employée est validée ; sinon essai, ou refus si le réel est demandé.
- Réconciliation dans le générateur (Σ81 = lignes du bulletin par organisme, 142 = part
  patronale de la 131, Σ81 Urssaf = Σ23, 22.005 = Σ23 à l'euro = 20.005) ; tests : tables
  déséquilibrées refusées, proptest « aucun déséquilibre ne sort » (tout terme de montant retiré),
  invariants relus sur le fichier produit.
- Compléments maladie et allocations familiales (CTP 635 et 430, codes 907 et 102) par
  ventilation, taux lus dans `referentiel/` à la date du fait générateur (somme = taux du
  bulletin, sinon refus) ; taux en S21.G00.81.007 ; S21.G00.23.005 réservé aux réductions ; blocs
  20, 22 et 23 arrondis à l'euro (L. 130-1 CSS) ; pas de bloc 20 Urssaf en virement.
- Échec fermé testé : bulletin d'un autre mois, ligne inconnue, convention différente, effectifs
  ou établissements mêlés, même paie deux fois, taux AT différents, sceau invalide, NIR mal formé,
  arrêt (05), heures supplémentaires (06), fin de contrat (09), réel demandé sans ses conditions.
- Protection sociale complémentaire (ADR-0024) : adhésions `S21.G00.15` (entrée `adhesions`, une
  par nature de contrat), affiliations `S21.G00.70` (entrée `affiliations` du salarié), base `31`
  nulle, composants et cotisation `059` au total du salarié, réconciliée avec le bulletin ; forfait
  social : base `05`, code `071`, CTP `479`, `taux_exige`. Attendus indépendants :
  `regle_dsn_protection_sociale_complementaire_et_forfait_social` ; échec fermé :
  `dsn_protection_sociale_donnee_manquante_refusee`, `regle_dsn_forfait_social_taux_du_code_exige`.
- Validation linéaire : index des blocs construit une fois (fichier de 35 Mo, 4 000 salariés :
  6 s en build optimisé, contre plus de 6 min pour 1 000 salariés avant l'index).

## Pas fait
- **Aucun envoi réel possible aujourd'hui** : le fichier n'est réel que si le dossier le demande,
  que toutes les paies scellées sont émissibles et que toute la correspondance employée est
  validée ; aucun bulletin n'est émissible et toute la table de
  correspondance est `non_validee` (revue juridique à faire).
- Non pris en charge par le générateur (refus explicite) : arrêts de travail (S21.G00.60),
  suspensions (65), heures supplémentaires (rémunérations 017/018, S21.G00.58 type 01, CTP 003 et
  004), primes (S21.G00.52), fin de contrat (S21.G00.62, absent du catalogue), plusieurs
  contrats ou versements par salarié,
  régularisations, DSN « néant », DSN événementielles.
- Non déclarés, faute d'être calculés par le moteur : formation professionnelle, taxe
  d'apprentissage. Préalable à tout envoi réel.
- Complémentaire : aucun versement à l'organisme (`S21.G00.20`, `55`, facultatifs) ; un contrat
  par nature et par établissement ; types de composants `11`, `24`, `20` déduits des libellés
  (`infere`, question « DSN : types de composants de base des cotisations de prévoyance et de
  santé ») ; ni ayants droit, ni dates d'affiliation, ni cotisations d'établissement (`S21.G00.82`).
  La nature de ligne `non_declaree` reste disponible (avertissement, essai seulement).
- Entrées libres, non recoupées avec la paie scellée : heures rémunérées (`S21.G00.53.002`),
  quotités du contrat, ancienneté (`S21.G00.86`).
- Contrôles non évalués : tables de référence externes (CRE, communes, PCS-ESE, IDCC, organismes),
  historique (CID), paragraphes éditoriaux (datation), blocs absents du catalogue (62, 66, S89),
  date du jour (30.006/CCH-12).
- Le classement de `controles.toml` n'a pas été relu contrôle par contrôle (T008) ; les agents
  ont relevé des priorités p2 qui s'appliquent à la DSN mensuelle (51.010/CCH-11, 51.011/CCH-11,
  78.001/CCH-11…), implémentées quand même.

## Limites connues
- Les contrôles portent des constantes de la norme P27V01 (dates de bascule, codes) dans leur
  code : un nouveau millésime exige de les relire.
- Caractères autorisés (§3.5) : seuls les caractères de contrôle sont refusés ; la liste exacte
  des caractères grisés du cahier n'est pas reprise.
- Correspondance : codes 146 et 148, méthode du total arrondi, rémunérations
  028/029, type de taux PAS, rémunérations 002/003/010 : questions ouvertes.
  Rattachement des codes 907/102 à un composant de base non tranché.
- Le sceau lie la paie à ses entrées, pas à l'identité du salarié déclaré : l'appariement
  bulletin ↔ salarié reste par rang.
- `Debug` masqué pour tout type qui contient un NIR, un nom, une date de naissance, des
  coordonnées (adresses comprises), un IBAN, un BIC ou l'identifiant du taux PAS. Les
  types d'entrée dérivent `Deserialize` : une **erreur de désérialisation TOML peut reproduire la
  ligne fautive** du fichier d'entrée, donc un NIR, un nom ou une adresse. Elle sort de la crate
  telle quelle : l'appelant ne la journalise jamais ni ne l'affiche sans la réduire à sa position
  (ligne, colonne) et au nom du champ.
- `S21.G00.50.008` hors du type de taux 01 : au barème, un contrat court ou une nature de contrat
  autre que le CDI (01) est refusé (question juridique « DSN, identifiant du taux PAS
  (S21.G00.50.008) hors du taux transmis par la DGFiP »).
