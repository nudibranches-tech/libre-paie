# Plan d'implémentation : DSN mensuelle P27V01

**Spec** : `specs/001-dsn-mensuelle/spec.md`

## Résumé

Un crate `paie-dsn` (ADR-0005) qui, à partir du catalogue de données `fixtures/dsn/P27V01/`, fournit : un **parseur** du format physique, un **modèle** de message, un **générateur** pur et un **validateur natif**. DSN-Val reste un oracle manuel, hors dépôt (`docs/dsn/depot.md`). La phase 1 livre les documents, le catalogue, la liste des contrôles et les fixtures ; **aucun code Rust**, puisque le workspace cargo est créé à part.

## Contexte technique

- **Langage** : Rust, édition du workspace, `forbid(unsafe_code)`. Aucun OCaml, aucun Catala dans ce crate.
- **Dépendances prévues** : `snafu` (erreurs), `serde` et `toml` (lecture du catalogue), `regex` (formats du cahier, MIT ou Apache-2.0), `rust_decimal` (montants exacts). Aucune n'est ajoutée sans passer `cargo deny` (licences compatibles AGPL). `proptest` et `cargo-fuzz` en développement seulement.
- **Entrée du générateur** : un type du crate (`DsnMensuelleEntree`) construit à partir des sorties du moteur. **Les types du domaine (`paie-types`) sont gelés** : si une donnée manque, on dépose une demande de révision numérotée, on n'élargit pas le contrat en douce.
- **Stockage** : aucun dans ce crate. Le fichier généré, son empreinte et la version du catalogue sont enregistrés par `paie-stockage` (registre append-only, RLS, clé par dossier).
- **Tests** : unitaires (`regle_*`, `dsn_*`), golden (fixtures), propriétés, fuzzing (`fuzz_parse_dsn`). Hors ligne : tous les fichiers viennent du dépôt.
- **Contraintes** : pas de `unwrap`/`expect`/`panic`/indexation hors tests ; fonctions pures ; pas d'`async_trait` ; pas de littéral réglementaire.

## ADR et sources sur lesquelles on s'appuie

| Référence | Usage |
|---|---|
| ADR-0005 (monolithe modulaire) | `paie-dsn` : « génération et validateur natif » ; un seul binaire, pas de service séparé |
| ADR-0003 (règles en Catala) | Frontière : les **règles de droit** vont en Catala. Le format DSN est une **norme technique** (rubriques, formats, contrôles) : il vit en données, lues par du Rust. Aucune règle de calcul dans `paie-dsn` |
| ADR-0006 (IA locale, jamais dans le calcul) | L'IA peut expliquer une anomalie ou pré-remplir ; elle ne produit ni ne modifie jamais un fichier déclaré, et ne décide pas de le transmettre |
| ADR-0007 et ADR-0009 (référentiel bitemporel) | Codes de cotisation, taux et plafonds viennent du référentiel, résolus à la date du fait générateur et passés en entrée. Le catalogue DSN (norme, par millésime) est **un autre objet** : il n'est pas un paramètre bitemporel |
| ADR-0013 (BUSL 1.1 + licence commerciale) | Le catalogue est dérivé de documents du GIP-MDS : licence de réutilisation à établir (question juridique ouverte) avant la première version publique |
| ADR-0002 (français) | Docs, commits, PR en français ; identifiants de code en anglais sauf termes officiels (`dsn`, `rubrique`…) |
| Cahier technique NEODeS CT2027.1.3 | §3.4 (format physique), §4 (contrôles), §8 (arborescence), tableau des usages. Détail dans `fixtures/dsn/P27V01/README.md` |
| Recherche préalable sur le déclaratif DSN et DPAE | norme, dépôt, DSN-Val ; architecture « compilateur de norme » |

**À acter** : le choix « catalogue en données chargé à l'exécution plutôt que code généré par `build.rs` » est une décision d'architecture : à consigner dans une ADR (numéro attribué par le CTO) avant la phase 2.

## Vérification des principes de `CLAUDE.md`

(Le fichier `.specify/memory/constitution.md` n'existe pas encore. On vérifie contre les huit principes de `CLAUDE.md`.)

| Principe | Résultat | Justification |
|---|---|---|
| 1. Une règle n'existe que si elle est prouvée | **Réserve** | Chaque contrôle implémenté a un test `regle_*` qui cite son identifiant du cahier et la date de consultation, et dont l'attendu est **indépendant** du code : fixtures et sortie de DSN-Val. Les contrôles non testés vont dans une liste `non_implemente`, pas dans `CONFORMITE.md`. Le classement du catalogue est une première passe non relue |
| 2. Aucun taux en dur | Conforme | `paie-dsn` ne contient ni taux, ni plafond, ni barème. Les limites de la **norme** (longueurs, énumérations, quotité ≤ 31 jours) viennent du catalogue. La CI « pas de taux en dur » s'applique |
| 3. L'IA ne calcule ni ne décide | Conforme | Aucun appel d'IA dans le crate. Voir ADR-0006 |
| 4. IA locale uniquement | Conforme | Pas d'IA ; aucun service externe en CI ni en test |
| 5. Multi-tenant par conception | Conforme, preuve en phase 2 | Aucun état global, contexte de dossier en paramètre. Test `tenant_dsn_*` : deux dossiers générés en parallèle ne partagent rien, avec son contrôle positif. La RLS est l'affaire de `paie-stockage` |
| 6. Aucune donnée réelle | Conforme | Fixtures synthétiques (SIREN `999999980` vérifié absent de l'annuaire public, NIR valides en forme, clé exacte, mais de commune `999` inexistante). Le validateur ne journalise que rubrique et code de contrôle. Un test refuse tout NIR hors fixtures dans le dépôt (liste blanche) |
| 7. Honnêteté | Conforme, à tenir | Le rapport du validateur liste les contrôles non évalués. `STATUS.md` ne dit que ce que les tests prouvent. Les montants des fixtures sont arbitraires et le disent |
| 8. Échec fermé | Conforme | Un paramètre manquant, une valeur hors catalogue ou un millésime inconnu est une erreur ; aucun fichier partiel n'est produit |

Aucune violation injustifiée. **Réserve sur 1** : le périmètre de conformité se limite aux contrôles testés ; il n'est pas dit « conforme DSN ».

## Revue juridique

Obligatoire (CLAUDE.md, processus 5) dès que la PR touche un format de déclaration. Le relecteur (Opus ou Fable) relit le cahier, refait à la main au moins : un contrôle de syntaxe (clé SIREN/SIRET), un contrôle de cohérence (CCH-11 du NIR), un contrôle de structure (total de rubriques), et conclut `conforme`, `ambigu` ou `non conforme`. Un `ambigu` ouvre une `type:question-juridique` (déjà : licence du catalogue et DSN du forfait jours).

## Phase 0 : recherche (faite en phase 1)

- **Cahier et tableurs téléchargés** (net-entreprises.fr, 2026-12-18). Le PDF CT2027.1.3 et le tableur `datatypes` (révision 20261203) ne portent pas la même date : recoupement exhaustif à faire (tâche T012).
- **dsn-info.fr injoignable** depuis l'environnement de travail : tables de référence non capturées (voir `fixtures/dsn/P27V01/README.md`).
- **DSN-Val 2027.1.0.6 utilisable comme oracle local** en mode batch (Java), sans réseau avec `-nc`. Il valide en mode « norme P03V01 » interne pour un message déclarant `P27V01`.
- **Flou sur `S20.G00.05`** : cardinalité absente du tableur. Posée à `1..*`. À confirmer.
- **Forfait jours** : règle de déclaration non établie (question juridique ouverte). La fixture porte le choix `18.17` jours par mois, marqué `non_validee`.

## Phase 1 : conception

### Architecture du crate

```mermaid
flowchart LR
  CAT[(fixtures/dsn/P27V01<br/>blocs, rubriques, types, contrôles)] --> MOD[modèle de norme<br/>chargé et vérifié]
  ENT[Entrée canonique<br/>DsnMensuelleEntree] --> GEN[Générateur pur]
  MOD --> GEN
  GEN --> FIC[Fichier DSN<br/>Latin-1 + empreinte]
  FIC --> PAR[Parseur<br/>fuzzé]
  PAR --> VAL[Validateur natif]
  MOD --> VAL
  VAL --> RAP[Rapport : anomalies<br/>+ contrôles non évalués]
  ORA[DSN-Val local<br/>oracle manuel, hors dépôt] -. recoupement .-> RAP
```

### Modules prévus (`crates/paie-dsn/src/`)

`norme/` (chargement et vérification du catalogue ; refus d'un catalogue incohérent), `physique/` (format §3.4, parseur, écriture), `generateur/` (entrée → arbre de blocs → lignes ; ordre des blocs tiré de `blocs.toml`), `validation/` (structure, formats, énumérations, contrôles `deterministe` ; chacun nommé `regle_<bloc>_<rubrique>_<type><n>`), `rapport.rs` (anomalies, contrôles non évalués), `erreur.rs` (`snafu`).
Interfaces : `charger_norme(&str) -> Result<Norme>`, `generer(&Norme, &Entree) -> Result<Vec<u8>>`, `valider(&Norme, &[u8]) -> Rapport`. Aucune ne lit l'horloge ni le disque.

### Ordre de construction

1. Chargeur de catalogue + vérifications croisées (T010 à T013).
2. Parseur + fuzzing (T014 à T016).
3. Validateur : structure et formats, puis contrôles `deterministe` p1 par bloc, par ordre d'impact sur la fixture (T017 à T021).
4. Générateur, jusqu'au golden octet pour octet (T022 à T024).
5. Recoupement avec DSN-Val, documentation, `CONFORMITE.md` (T025 à T027).

## Risques

| Risque | Parade |
|---|---|
| Le classement des contrôles (mots-clés) est faux sur certains cas | Relecture par un agent distinct (T008) ; tout contrôle dont le classement change est consigné |
| Les expressions régulières du cahier (syntaxe Java) ne compilent pas en Rust ou diffèrent (ancrage, `\s`) | T013 : compilation de toutes les expressions ; tests de non-régression sur les valeurs limites |
| La fixture ne couvre pas les cas réels (arrêts, temps partiel, plusieurs contrats) | Hors M3 : les cas viennent avec les bulletins `tests/golden/` ; la couverture est mesurée, pas affirmée |
| Licence du catalogue dérivé non établie | Le catalogue est régénérable ; retrait possible avant publication de version |
| Dépôt réel impossible faute de charte/environnement de test | Canal A manuel ; DSN-Val local ; première déclaration réelle faite par un humain |
| Les 5 février/15 février arrivent avant la revue juridique complète | Périmètre réduit au socle p1 ; le reste est listé `non_implemente` dans `CONFORMITE.md`, pas caché |
