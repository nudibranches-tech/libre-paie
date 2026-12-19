---
name: "speckit-tasks"
description: "Génère un tasks.md actionnable, ordonné par dépendances, pour la fonctionnalité, à partir des artefacts de conception disponibles."
argument-hint: "Contraintes facultatives pour la génération des tâches"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/tasks.md"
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

**Vérifier les hooks d'extension (avant la génération des tâches)** :
- Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.before_tasks`
- Si le YAML ne peut pas être analysé ou est invalide, ne l'ignore pas en silence : indique à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis continue normalement
- Écarte les hooks dont `enabled` vaut explicitement `false`. Un hook sans champ `enabled` est considéré comme activé par défaut.
- Pour chaque hook restant, n'essaie **pas** d'interpréter ni d'évaluer les expressions `condition` :
  - Si le hook n'a pas de champ `condition`, ou s'il est nul/vide, considère le hook comme exécutable
  - Si le hook définit une `condition` non vide, ignore le hook et laisse l'évaluation de la condition à l'implémentation de HookExecutor
- Pour construire les invocations de commande à partir des noms de commande des hooks, remplace les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produis la sortie suivante selon son indicateur `optional` :
  - **Hook facultatif** (`optional: true`) :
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
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Lance-le comme tu lancerais la commande toi-même dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, par exemple un agent en mode skills l'exécute sous la forme `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc seul n'exécute pas le hook.
- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, passe sans rien dire

## Plan d'exécution

1. **Mise en place** : exécute `.specify/scripts/bash/setup-tasks.sh --json` depuis la racine du dépôt et analyse FEATURE_DIR, TASKS_TEMPLATE_CONTENT, TASKS_TEMPLATE et la liste AVAILABLE_DOCS. `FEATURE_DIR` et `TASKS_TEMPLATE` doivent être des chemins absolus lorsqu'ils sont fournis. `AVAILABLE_DOCS` est une liste de noms/chemins relatifs de documents disponibles sous `FEATURE_DIR` (par exemple `research.md` ou `contracts/`). Pour les apostrophes dans les arguments comme « I'm Groot », utilise la syntaxe d'échappement : p. ex. 'I'\''m Groot' (ou les guillemets doubles si possible : "I'm Groot").

2. **Charger les documents de conception** : lis depuis FEATURE_DIR :
   - **Obligatoires** : plan.md (pile technique, bibliothèques, structure), spec.md (user stories avec priorités)
   - **Facultatifs** : data-model.md (entités), contracts/ (contrats d'interface), research.md (décisions), quickstart.md (scénarios de test)
   - **S'IL EXISTE** : charge `.specify/memory/constitution.md` pour les principes du projet et les contraintes de gouvernance
   - Remarque : tous les projets n'ont pas tous les documents. Génère les tâches à partir de ce qui est disponible.

3. **Exécuter le workflow de génération des tâches** :
   - Charge plan.md et extrais la pile technique, les bibliothèques, la structure du projet
   - Charge spec.md et extrais les user stories avec leurs priorités (P1, P2, P3, etc.)
   - Si data-model.md existe : extrais les entités et les champs contraints, y compris les contraintes encodées dans les types de champs, et rattache-les aux user stories
   - Si contracts/ existe : rattache les contrats d'interface aux user stories
   - Si research.md existe : extrais les décisions pour les tâches de mise en place
   - Génère les tâches organisées par user story (voir les Règles de génération des tâches ci-dessous)
   - Génère le graphe de dépendances montrant l'ordre d'achèvement des user stories
   - Crée des exemples d'exécution en parallèle pour chaque user story
   - Valide la complétude des tâches (chaque user story a toutes les tâches nécessaires et est testable indépendamment)
   - Si data-model.md a des champs contraints : vérifie que chaque champ contraint a une citation explicite et résolvable vers `data-model.md` et son `Entité.champ` dans au moins une tâche d'implémentation ; corrige les citations manquantes ou non résolues avant de rendre tasks.md
   - **Détecter les tâches qui touchent au droit** : dès qu'une user story, une exigence ou une tâche touche une règle de paie, un paramètre réglementaire, un calcul ou un format de déclaration, ajoute la tâche de revue juridique indépendante décrite dans « Revue juridique indépendante » ci-dessous

4. **Générer tasks.md** : utilise TASKS_TEMPLATE_CONTENT (issu du JSON ci-dessus) comme structure. Pour la compatibilité avec d'anciens scripts de mise en place qui omettent TASKS_TEMPLATE_CONTENT, lis TASKS_TEMPLATE à la place. Remplis avec :
   - Le nom correct de la fonctionnalité d'après plan.md
   - Phase 1 : tâches de mise en place (initialisation du projet)
   - Phase 2 : tâches fondatrices (prérequis bloquants pour toutes les user stories)
   - Phase 3+ : une phase par user story (dans l'ordre de priorité de spec.md)
   - Chaque phase comprend : l'objectif de la story, les critères de test indépendant, les tests (si demandés), les tâches d'implémentation
   - Dernière phase : finitions et préoccupations transverses
   - Toutes les tâches doivent respecter le format strict de liste à cocher (voir les Règles de génération des tâches ci-dessous)
   - Des chemins de fichiers clairs pour chaque tâche
   - Une section Dépendances montrant l'ordre d'achèvement des stories
   - Des exemples d'exécution en parallèle par story
   - Une section Stratégie d'implémentation (MVP d'abord, livraison incrémentale)

## Hooks obligatoires après l'exécution

**Tu DOIS terminer cette section avant de rendre compte de l'achèvement à l'utilisateur.**

Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il n'existe pas, ou si aucun hook n'est enregistré sous `hooks.after_tasks`, passe directement au Rapport d'achèvement.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.after_tasks`.
- Si le YAML ne peut pas être analysé ou est invalide, ne l'ignore pas en silence : indique à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis passe au Rapport d'achèvement.
- Écarte les hooks dont `enabled` vaut explicitement `false`. Un hook sans champ `enabled` est considéré comme activé par défaut.
- Pour chaque hook restant, n'essaie **pas** d'interpréter ni d'évaluer les expressions `condition` :
  - Si le hook n'a pas de champ `condition`, ou s'il est nul/vide, considère le hook comme exécutable
  - Si le hook définit une `condition` non vide, ignore le hook et laisse l'évaluation de la condition à l'implémentation de HookExecutor
- Pour construire les invocations de commande à partir des noms de commande des hooks, remplace les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produis la sortie suivante selon son indicateur `optional` :
  - **Hook obligatoire** (`optional: false`) — **Tu DOIS émettre `EXECUTE_COMMAND:` pour chaque hook obligatoire** :
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Lance-le comme tu lancerais la commande toi-même dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, par exemple un agent en mode skills l'exécute sous la forme `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc seul n'exécute pas le hook.
  - **Hook facultatif** (`optional: true`) :
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

## Rapport d'achèvement

Indique le chemin du tasks.md généré et un résumé :
- Nombre total de tâches
- Nombre de tâches par user story
- Opportunités de parallélisation identifiées
- Critères de test indépendant pour chaque story
- Périmètre MVP suggéré (en général la seule User Story 1)
- Validation du format : confirme que TOUTES les tâches respectent le format de liste à cocher (case, ID, étiquettes, chemins de fichiers)

Contexte pour la génération des tâches : $ARGUMENTS

Le tasks.md doit être immédiatement exécutable : chaque tâche doit être assez précise pour qu'un LLM puisse la réaliser sans autre contexte que les documents de conception de la fonctionnalité. Cela n'oblige pas à recopier ces documents dans les descriptions des tâches.

## Règles de génération des tâches

**CRITIQUE** : les tâches DOIVENT être organisées par user story pour permettre une implémentation et des tests indépendants.

**Les tests sont FACULTATIFS** : ne génère des tâches de test que si la spécification de la fonctionnalité le demande explicitement ou si l'utilisateur demande une approche TDD.

### Format de liste à cocher (OBLIGATOIRE)

Chaque tâche DOIT suivre strictement ce format :

```text
- [ ] [TaskID] [P?] [Story?] Description with file path
```

**Composants du format** :

1. **Case à cocher** : commence TOUJOURS par `- [ ]` (case à cocher markdown)
2. **ID de tâche** : numéro séquentiel (T001, T002, T003...) dans l'ordre d'exécution
3. **Marqueur [P]** : à inclure UNIQUEMENT si la tâche est parallélisable (fichiers différents, aucune dépendance envers des tâches inachevées)
4. **Étiquette [Story]** : OBLIGATOIRE uniquement pour les tâches des phases de user story
   - Format : [US1], [US2], [US3], etc. (correspond aux user stories de spec.md)
   - Phase de mise en place : PAS d'étiquette de story
   - Phase fondatrice : PAS d'étiquette de story
   - Phases de user story : étiquette de story OBLIGATOIRE
   - Phase de finitions : PAS d'étiquette de story
5. **Description** : action claire avec le chemin exact du fichier

**Exemples** :

- ✅ CORRECT : `- [ ] T001 Create project structure per implementation plan`
- ✅ CORRECT : `- [ ] T005 [P] Implement authentication middleware in src/middleware/auth.py`
- ✅ CORRECT : `- [ ] T012 [P] [US1] Create User model in src/models/user.py`
- ✅ CORRECT : `- [ ] T014 [US1] Implement UserService in src/services/user_service.py`
- ❌ INCORRECT : `- [ ] Create User model` (ID et étiquette de story manquants)
- ❌ INCORRECT : `T001 [US1] Create model` (case à cocher manquante)
- ❌ INCORRECT : `- [ ] [US1] Create User model` (ID de tâche manquant)
- ❌ INCORRECT : `- [ ] T001 [US1] Create model` (chemin de fichier manquant)

### Organisation des tâches

1. **À partir des user stories (spec.md)** — ORGANISATION PRINCIPALE :
   - Chaque user story (P1, P2, P3...) a sa propre phase
   - Rattache tous les composants associés à leur story :
     - Les modèles nécessaires à cette story
     - Les services nécessaires à cette story
     - Les interfaces/IHM nécessaires à cette story
     - Si des tests sont demandés : les tests propres à cette story
   - Signale les dépendances entre stories (la plupart des stories doivent être indépendantes)

2. **À partir des contrats** :
   - Rattache chaque contrat d'interface → à la user story qu'il sert
   - Si des tests sont demandés : chaque contrat d'interface → une tâche de test de contrat [P] avant l'implémentation dans la phase de cette story

3. **À partir du modèle de données** :
   - Rattache chaque entité à la ou aux user stories qui en ont besoin
   - Si une entité sert plusieurs stories : place-la dans la première story ou dans la phase de mise en place
   - Relations → tâches de couche service dans la phase de story appropriée
   - data-model.md est la source canonique des contraintes de champs (longueur max/min, nullable/obligatoire, valeurs d'énumération, règles de validation), y compris les contraintes encodées dans les types de champs
   - Cite explicitement chaque champ contraint avec `data-model.md` et son `Entité.champ` exact dans la description de la tâche d'implémentation ; du texte brut ou des liens sont acceptables si les deux sont sans ambiguïté. Une tâche commune d'implémentation peut citer plusieurs champs
   - Associe explicitement chaque champ cité à sa définition canonique. Une mention d'un champ ailleurs dans la tâche n'est pas une citation du simple fait que d'autres champs de cette tâche citent data-model.md
   - Utilise des citations plutôt que de répéter les contraintes en prose. N'exige pas de copies mot pour mot des contraintes dans tasks.md. Ne répète pas les contraintes inchangées ; n'énonce une contrainte que si la tâche complète ou restreint la règle canonique, et identifie cet ajout ou cette restriction propre à la tâche. Les contraintes propres à une tâche NE DOIVENT PAS contredire la définition canonique du champ

4. **À partir de la mise en place/de l'infrastructure** :
   - Infrastructure partagée → phase de mise en place (Phase 1)
   - Tâches fondatrices/bloquantes → phase fondatrice (Phase 2)
   - Mise en place propre à une story → dans la phase de cette story

### Revue juridique indépendante (libre-paie)

Dès qu'une user story, une exigence ou une tâche touche une **règle de paie, un paramètre, un calcul ou un format de déclaration** (DSN, DPAE, etc.), tasks.md DOIT contenir une tâche de **revue juridique indépendante**, dans la phase de la story concernée :

- Elle est confiée à **un agent qui n'a pas écrit le code** (jamais l'auteur de la règle ou du calcul).
- Le relecteur relit la source juridique (article du Code, de la CCN ou de l'avenant, rubrique BOSS ou version du cahier technique DSN, avec la date de consultation), refait le cas à la main et conclut **`conforme`**, **`ambigu`** ou **`non conforme`**. Un `ambigu` ouvre une issue `type:question-juridique` qui cite les sources et bloque la règle concernée.
- Cette tâche dépend des tâches d'implémentation et de test qu'elle relit, et la story n'est pas terminée tant que la conclusion n'est pas `conforme`.
- Exemple : `- [ ] T020 [US1] Revue juridique indépendante (agent distinct de l'auteur) de la règle de plafond dans regles/plafond.catala_fr : relire la source, refaire le cas à la main, conclure conforme / ambigu / non conforme`

**Rappel** : aucun taux, plafond, seuil ou barème en dur. Tout paramètre réglementaire vient du référentiel versionné (`referentiel/`). Toute tâche qui ajoute un tel paramètre l'ajoute au référentiel (avec sa date d'effet, sa source et son auteur), jamais dans le code.

### Structure des phases

- **Phase 1** : mise en place (initialisation du projet)
- **Phase 2** : fondations (prérequis bloquants — DOIVENT être terminés avant les user stories)
- **Phase 3+** : user stories par ordre de priorité (P1, P2, P3...)
  - Dans chaque story : tests (si demandés) → modèles → services → points d'accès → intégration
  - Chaque phase doit être un incrément complet, testable indépendamment
- **Dernière phase** : finitions et préoccupations transverses

## Terminé quand

- [ ] tasks.md est généré avec toutes les phases, les ID de tâches et les chemins de fichiers
- [ ] Les hooks d'extension sont dispatchés ou ignorés selon les règles de la section Hooks obligatoires après l'exécution ci-dessus
- [ ] L'achèvement est rapporté à l'utilisateur avec le nombre de tâches, la répartition par story et le périmètre MVP
