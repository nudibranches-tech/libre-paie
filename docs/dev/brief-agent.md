# Brief des agents d'implémentation (à lire en entier avant de coder)

Tu réalises une partie de libre-paie : un logiciel de paie français libre, en Rust, multi-tenant, avec des règles de droit en Catala.

## À lire d'abord
- `CLAUDE.md` (manuel d'exploitation, leçons apprises), `docs/dev/checklist-revue.md` et `docs/dev/checklist-revue.d/` : le savoir accumulé de l'équipe. L'auteur les relit avant d'ouvrir la PR ; le relecteur vérifie chaque point applicable.
- `docs/adr/README.md`, puis les ADR citées par ton issue.
- `crates/paie-types` : le contrat gelé. `docs/glossaire.md` : le vocabulaire.

**Ne modifie pas ce qui est gelé** (`paie-types`, traits du moteur). S'il te bloque, écris `docs/dev/demandes-de-contrat/<ton-lot>.md` avec le changement nécessaire et contourne localement (type local dans ta crate).

**Ne devine jamais le droit.** Texte ambigu, sources divergentes, règle sans source : ouvre une issue `type:question-juridique`, bloque la règle, avance sur le reste.

## Environnement
- Travaille dans ton worktree : `git worktree add .wt/<id> -b <type>/<issue>-<slug> origin/main`. Ne travaille que là. **Jamais de `git stash`** (les worktrees le partagent).
- `export CARGO_TARGET_DIR=<racine>/target-<id>` puis `source .orch/env.sh`. Un répertoire de cible par agent.
- Assigne-toi l'issue dès le départ : `gh issue edit <n> --add-assignee @me`.
- Commits en Conventional Commits (`type(portée): description en français`), identité git déjà configurée, **aucun co-auteur IA, aucune ligne « Generated with »**.
- Pousse ta branche (`git push -u origin <branche>`). **Jamais de push sur `main`, jamais de fusion** : le CTO intègre.
- Le dépôt est public : aucun secret, aucune donnée réelle (NIR, IBAN, noms), aucun chemin absolu de machine personnelle dans les fichiers commités.

## Règles de code (clippy et la CI les appliquent)
- Erreurs avec `snafu`. Ni `unwrap`, ni `expect`, ni `panic`, ni indexation de tranche hors des tests. Pas d'`async_trait`. `forbid(unsafe_code)`. `rustls` + ring, jamais OpenSSL.
- Chaque crate a `[lints] workspace = true` et ses champs de paquet hérités du workspace.
- Tout élément public a une doc.
- Montants en décimaux exacts, jamais en flottants. Chaque arrondi est explicite, nommé et sourcé.
- **Aucun taux, plafond, seuil ni barème en dur** : tout vient du référentiel daté. `just taux-en-dur` le contrôle.
- **Aucun arrondi implicite de Catala** dans `regles/` (ADR-0008) : `just arrondis` le contrôle sur les types et exige la chaîne Catala.
- Fonctions pures : la date de calcul est un paramètre, les effets restent en bordure.
- Tests :
  - unitaires à côté du code, `proptest` pour les parseurs et les machines à états ;
  - une règle de paie : test `regle_*` qui cite sa source (article, CCN, BOSS, version DSN, date de consultation) et dont le résultat attendu est calculé **indépendamment du moteur** ;
  - une propriété d'isolation : test `tenant_*` avec son contrôle positif ;
  - un parseur d'entrées non fiables a un point d'entrée de fuzzing.
- Tout est hors ligne : les sources externes sont des fixtures versionnées avec leur date de capture.

## Définition de « terminé »
- `just ci` est vert (fmt, clippy `-D warnings`, tests, `cargo deny`, taux en dur).
- `cargo deny` : une interdiction signifie qu'on choisit une autre dépendance ; on ne modifie pas `deny.toml`.
- Un `README.md` par crate : but, ADR, fait, pas fait.
- Une PR en français avec `Closes #N`, les preuves, les sources juridiques citées et une section **Leçons** (3 lignes au plus).
- Rapport final (250 mots au plus) : la branche, ce qui marche avec les noms des tests, ce qui ne marche pas, les demandes de contrat.

Sois honnête : un bouchon présenté comme terminé est pire qu'un manque signalé.

## Partager ce que tu apprends
- Chaque PR finit par la section **Leçons**.
- Relecteur, si tu découvres une nouvelle classe de défaut, ajoute un **nouveau fichier** dans `docs/dev/checklist-revue.d/` dans ton correctif (un fichier par ligne évite les conflits de fusion).
