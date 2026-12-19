---
name: "speckit-implement"
description: "Exécuter le plan d'implémentation en traitant et en exécutant toutes les tâches définies dans tasks.md"
argument-hint: "Consignes d'implémentation ou filtre de tâches (facultatif)"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/implement.md"
  version: "1.5.1.dev0"
user-invocable: true
disable-model-invocation: false
---


## Entrée utilisateur

```text
$ARGUMENTS
```

Tu **DOIS** prendre en compte l'entrée utilisateur avant de continuer (si elle n'est pas vide).

## Vérifications préalables

**Vérifier les hooks d'extension (avant l'implémentation)** :
- Vérifier si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, le lire et chercher les entrées sous la clé `hooks.before_implement`
- Si le YAML ne peut pas être analysé ou est invalide, ne pas l'ignorer en silence : indiquer à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis continuer normalement
- Écarter les hooks dont `enabled` vaut explicitement `false`. Considérer les hooks sans champ `enabled` comme activés par défaut.
- Pour chaque hook restant, ne **pas** tenter d'interpréter ni d'évaluer les expressions `condition` :
  - Si le hook n'a pas de champ `condition`, ou s'il est nul/vide, le considérer comme exécutable
  - Si le hook définit une `condition` non vide, ignorer le hook et laisser l'évaluation de la condition à l'implémentation HookExecutor
- Pour construire les invocations de commande à partir des noms de commande des hooks, remplacer les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produire la sortie suivante selon son indicateur `optional` :
  - **Hook optionnel** (`optional: true`) :
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Hook obligatoire** (`optional: false`) :
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Exécute-le comme tu exécuterais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, par ex. un agent en mode skills l'exécute comme `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc seul n'exécute pas le hook.
- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, ignorer en silence

## Plan d'exécution

1. Exécuter `.specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks` depuis la racine du dépôt et analyser FEATURE_DIR et la liste AVAILABLE_DOCS. Tous les chemins doivent être absolus. Pour les apostrophes simples dans les arguments comme "I'm Groot", utiliser la syntaxe d'échappement : p. ex. 'I'\''m Groot' (ou des guillemets doubles si possible : "I'm Groot").

2. **Vérifier l'état des listes de contrôle** (si FEATURE_DIR/checklists/ existe) :
   - Traiter les marqueurs des listes de contrôle comme une barrière en lecture seule : parcourir l'état des cases, signaler le statut, et demander avant de poursuivre si nécessaire ; ne PAS modifier les fichiers ni les marqueurs des listes de contrôle
   - `checklists/requirements.md` est la liste de contrôle intégrée de qualité de la spec, maintenue par `/speckit-specify` et `/speckit-clarify` ; les listes de contrôle personnalisées générées par `/speckit-checklist` sont des artefacts de revue de la qualité des exigences, appartenant au relecteur
   - Pour les listes de contrôle personnalisées, `[x]` signifie que le relecteur a jugé le critère de qualité des exigences satisfait ; cela ne signifie PAS que le travail d'implémentation est terminé
   - Parcourir tous les fichiers de liste de contrôle du répertoire checklists/
   - Pour chaque liste de contrôle, compter :
     - Éléments au total : toutes les lignes correspondant à `- [ ]` ou `- [X]` ou `- [x]`
     - Éléments cochés : lignes correspondant à `- [X]` ou `- [x]`
     - Éléments non cochés : lignes correspondant à `- [ ]`
   - Créer un tableau d'état :

     ```text
     | Checklist | Total | Checked | Unchecked | Status |
     |-----------|-------|---------|-----------|--------|
     | ux.md     | 12    | 12      | 0         | ✓ PASS |
     | test.md   | 8     | 5       | 3         | ✗ FAIL |
     | security.md | 6   | 6       | 0         | ✓ PASS |
     ```

   - Calculer le statut global :
     - **PASS** : toutes les listes de contrôle ont 0 élément non coché
     - **FAIL** : une ou plusieurs listes de contrôle ont des éléments non cochés

   - **Si une liste de contrôle a des éléments non cochés** :
     - Afficher le tableau avec le nombre d'éléments non cochés
     - **S'ARRÊTER** et demander : « Certaines listes de contrôle ont des éléments non cochés. Veux-tu poursuivre l'implémentation malgré tout ? (oui/non) »
     - Attendre la réponse de l'utilisateur avant de continuer
     - Si l'utilisateur répond « non », « attends » ou « stop », interrompre l'exécution
     - Si l'utilisateur répond « oui », « poursuis » ou « continue », passer à l'étape 3

   - **Si toutes les listes de contrôle sont cochées** :
     - Afficher le tableau montrant que toutes les listes de contrôle sont validées
     - Passer automatiquement à l'étape 3

3. Charger et analyser le contexte d'implémentation :
   - **OBLIGATOIRE** : lire tasks.md pour la liste complète des tâches et le plan d'exécution
   - **OBLIGATOIRE** : lire plan.md pour la pile technique, l'architecture et la structure des fichiers
   - **S'IL EXISTE** : lire data-model.md pour les entités et leurs relations
   - **S'IL EXISTE** : lire contracts/ pour les spécifications d'API et les exigences de test
   - **S'IL EXISTE** : lire research.md pour les décisions techniques et les contraintes
   - **S'IL EXISTE** : lire .specify/memory/constitution.md pour les contraintes de gouvernance (constitution du projet libre-paie, écrite à la main par les mainteneurs : elle fait foi et ne doit jamais être modifiée par cette commande)
   - **S'IL EXISTE** : lire quickstart.md pour les scénarios d'intégration

4. **Vérification de la configuration du projet** :
   - **OBLIGATOIRE** : créer/vérifier les fichiers d'ignorance selon la configuration réelle du projet :

   **Logique de détection et de création** :
   - Vérifier si la commande suivante réussit pour déterminer si le dépôt est un dépôt git (créer/vérifier .gitignore le cas échéant) :

     ```sh
     git rev-parse --git-dir 2>/dev/null
     ```

   - Vérifier si Dockerfile* existe ou si Docker figure dans plan.md → créer/vérifier .dockerignore
   - Vérifier si .eslintrc* existe → créer/vérifier .eslintignore
   - Vérifier si eslint.config.* existe → s'assurer que les entrées `ignores` de la configuration couvrent les motifs requis
   - Vérifier si .prettierrc* existe → créer/vérifier .prettierignore
   - Vérifier si .npmrc ou package.json existe → créer/vérifier .npmignore (en cas de publication)
   - Vérifier si des fichiers terraform (*.tf) existent → créer/vérifier .terraformignore
   - Vérifier si .helmignore est nécessaire (charts helm présents) → créer/vérifier .helmignore

   **Si le fichier d'ignorance existe déjà** : vérifier qu'il contient les motifs essentiels, n'ajouter que les motifs critiques manquants
   **Si le fichier d'ignorance est absent** : le créer avec l'ensemble complet des motifs de la technologie détectée

   **Motifs courants par technologie** (d'après la pile technique de plan.md) :
   - **Node.js/JavaScript/TypeScript** : `node_modules/`, `dist/`, `build/`, `*.log`, `.env*`
   - **Python** : `__pycache__/`, `*.pyc`, `.venv/`, `venv/`, `dist/`, `*.egg-info/`
   - **Java** : `target/`, `*.class`, `*.jar`, `.gradle/`, `build/`
   - **C#/.NET** : `bin/`, `obj/`, `*.user`, `*.suo`, `packages/`
   - **Go** : `*.exe`, `*.test`, `vendor/`, `*.out`
   - **Ruby** : `.bundle/`, `log/`, `tmp/`, `*.gem`, `vendor/bundle/`
   - **PHP** : `vendor/`, `*.log`, `*.cache`, `*.env`
   - **Rust** : `target/`, `debug/`, `release/`, `*.rs.bk`, `*.rlib`, `*.prof*`, `.idea/`, `*.log`, `.env*`
   - **Kotlin** : `build/`, `out/`, `.gradle/`, `.idea/`, `*.class`, `*.jar`, `*.iml`, `*.log`, `.env*`
   - **C++** : `build/`, `bin/`, `obj/`, `out/`, `*.o`, `*.so`, `*.a`, `*.exe`, `*.dll`, `.idea/`, `*.log`, `.env*`
   - **C** : `build/`, `bin/`, `obj/`, `out/`, `*.o`, `*.a`, `*.so`, `*.exe`, `*.dll`, `autom4te.cache/`, `config.status`, `config.log`, `.idea/`, `*.log`, `.env*`
   - **Swift** : `.build/`, `DerivedData/`, `*.swiftpm/`, `Packages/`
   - **R** : `.Rproj.user/`, `.Rhistory`, `.RData`, `.Ruserdata`, `*.Rproj`, `packrat/`, `renv/`
   - **Universel** : `.DS_Store`, `Thumbs.db`, `*.tmp`, `*.swp`, `.vscode/`, `.idea/`

   **Motifs spécifiques aux outils** :
   - **Docker** : `node_modules/`, `.git/`, `Dockerfile*`, `.dockerignore`, `*.log*`, `.env*`, `coverage/`
   - **ESLint** : `node_modules/`, `dist/`, `build/`, `coverage/`, `*.min.js`
   - **Prettier** : `node_modules/`, `dist/`, `build/`, `coverage/`, `package-lock.json`, `yarn.lock`, `pnpm-lock.yaml`
   - **Terraform** : `.terraform/`, `*.tfstate*`, `*.tfvars`, `.terraform.lock.hcl`
   - **Secrets et clés (infrastructure)** : `*.tfstate`, `*.tfvars`, `.terraform/`, `secrets/`, `*.secret.*`, `*.key`, `*.crt`

5. Analyser la structure de tasks.md et en extraire :
   - **Phases de tâches** : Mise en place (Setup), Tests, Cœur (Core), Intégration, Finitions (Polish)
   - **Dépendances entre tâches** : règles d'exécution séquentielle ou parallèle
   - **Détails des tâches** : ID, description, chemins de fichiers, marqueurs de parallélisme [P]
   - **Flux d'exécution** : ordre et exigences de dépendance

6. Exécuter l'implémentation en suivant le plan de tâches :
   - **Exécution phase par phase** : terminer chaque phase avant de passer à la suivante
   - **Respecter les dépendances** : exécuter les tâches séquentielles dans l'ordre ; les tâches parallèles [P] peuvent s'exécuter ensemble
   - **Suivre l'approche TDD** : exécuter les tâches de test avant les tâches d'implémentation correspondantes
   - **Coordination par fichier** : les tâches touchant les mêmes fichiers doivent s'exécuter séquentiellement
   - **Points de validation** : vérifier l'achèvement de chaque phase avant de continuer

7. Règles d'exécution de l'implémentation :
   - **La mise en place d'abord** : initialiser la structure du projet, les dépendances, la configuration
   - **Les tests avant le code** : s'il faut écrire des tests pour les contrats, les entités et les scénarios d'intégration
   - **Développement du cœur** : implémenter les modèles, services, commandes CLI, points d'accès
   - **Travail d'intégration** : connexions aux bases de données, intergiciels, journalisation, services externes
   - **Finitions et validation** : tests unitaires, optimisation des performances, documentation

8. Suivi de progression et gestion des erreurs :
   - Rendre compte de la progression après chaque tâche terminée
   - Interrompre l'exécution si une tâche non parallèle échoue
   - Pour les tâches parallèles [P], continuer avec celles qui réussissent et signaler celles qui échouent
   - Fournir des messages d'erreur clairs avec le contexte nécessaire au débogage
   - Suggérer les prochaines étapes si l'implémentation ne peut pas se poursuivre
   - **IMPORTANT** Pour les tâches terminées, veiller à les cocher [X] dans le fichier des tâches.

9. Validation de l'achèvement :
   - Vérifier que toutes les tâches requises sont terminées
   - Contrôler que les fonctionnalités implémentées correspondent à la spécification d'origine
   - Valider que les tests passent et que la couverture répond aux exigences
   - Confirmer que l'implémentation suit le plan technique

Remarque : cette commande suppose qu'une décomposition complète en tâches existe dans tasks.md. Si les tâches sont incomplètes ou absentes, suggérer d'exécuter d'abord `/speckit-tasks` pour régénérer la liste des tâches.

## Hooks obligatoires après exécution

**Tu DOIS terminer cette section avant de signaler l'achèvement à l'utilisateur.**

Vérifier si `.specify/extensions.yml` existe à la racine du projet.
- S'il n'existe pas, ou si aucun hook n'est enregistré sous `hooks.after_implement`, passer au Rapport d'achèvement.
- S'il existe, le lire et chercher les entrées sous la clé `hooks.after_implement`.
- Si le YAML ne peut pas être analysé ou est invalide, ne pas l'ignorer en silence : indiquer à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis passer au Rapport d'achèvement.
- Écarter les hooks dont `enabled` vaut explicitement `false`. Considérer les hooks sans champ `enabled` comme activés par défaut.
- Pour chaque hook restant, ne **pas** tenter d'interpréter ni d'évaluer les expressions `condition` :
  - Si le hook n'a pas de champ `condition`, ou s'il est nul/vide, le considérer comme exécutable
  - Si le hook définit une `condition` non vide, ignorer le hook et laisser l'évaluation de la condition à l'implémentation HookExecutor
- Pour construire les invocations de commande à partir des noms de commande des hooks, remplacer les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produire la sortie suivante selon son indicateur `optional` :
  - **Hook obligatoire** (`optional: false`) — **Tu DOIS émettre `EXECUTE_COMMAND:` pour chaque hook obligatoire** :
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Exécute-le comme tu exécuterais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, par ex. un agent en mode skills l'exécute comme `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc seul n'exécute pas le hook.
  - **Hook optionnel** (`optional: true`) :
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

## Rapport d'achèvement

Rendre compte de l'état final avec un résumé du travail accompli.

## Critères d'achèvement

- [ ] Toutes les tâches de tasks.md sont terminées et cochées `[X]`
- [ ] Implémentation validée par rapport à la spécification, au plan et à la couverture de tests
- [ ] Hooks d'extension exécutés ou ignorés selon les règles de la section « Hooks obligatoires après exécution » ci-dessus
- [ ] Achèvement signalé à l'utilisateur avec un résumé du travail accompli
