---
name: "speckit-analyze"
description: "Effectue une analyse non destructive de cohérence et de qualité entre spec.md, plan.md et tasks.md, après la génération des tâches."
argument-hint: "Axes d'analyse à privilégier (facultatif)"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/analyze.md"
  version: "1.5.1.dev0"
user-invocable: true
disable-model-invocation: false
---


## Saisie de l'utilisateur

```text
$ARGUMENTS
```

Tu **DOIS** prendre en compte la saisie de l'utilisateur avant de continuer (si elle n'est pas vide).

## Vérifications préalables

**Vérifier les hooks d'extension (avant l'analyse)** :
- Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.before_analyze`.
- Si le YAML ne peut pas être analysé ou est invalide, ne l'ignore pas en silence : dis à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis continue normalement.
- Écarte les hooks dont `enabled` vaut explicitement `false`. Un hook sans champ `enabled` est considéré comme activé par défaut.
- Pour chaque hook restant, ne tente **pas** d'interpréter ni d'évaluer les expressions `condition` :
  - si le hook n'a pas de champ `condition`, ou s'il est nul/vide, considère le hook comme exécutable ;
  - si le hook définit une `condition` non vide, ignore le hook et laisse l'évaluation de la condition à l'implémentation de HookExecutor.
- Pour construire l'appel d'une commande à partir du nom de commande d'un hook, remplace les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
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

    Wait for the result of the hook command before proceeding to the Goal.
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Lance-le comme tu lancerais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, p. ex. un agent en mode skills l'exécute avec `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc ne suffit pas à exécuter le hook.
- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, passe en silence.

## Objectif

Identifier les incohérences, duplications, ambiguïtés et éléments sous-spécifiés entre les trois artefacts principaux (`spec.md`, `plan.md`, `tasks.md`) avant l'implémentation. Quand `data-model.md` existe, vérifie aussi les citations de tâches pour les champs contraints et la cohérence des contraintes avec ce fichier. Cette commande ne DOIT s'exécuter qu'après que `/speckit-tasks` a produit avec succès un `tasks.md` complet.

## Contraintes de fonctionnement

**STRICTEMENT EN LECTURE SEULE** : ne modifie **aucun** fichier. Produis un rapport d'analyse structuré. Propose un plan de remédiation facultatif (l'utilisateur doit l'approuver explicitement avant toute commande d'édition ultérieure, lancée manuellement).

**Autorité de la constitution** : la constitution du projet (`.specify/memory/constitution.md`) est **non négociable** dans le périmètre de cette analyse. Un conflit avec la constitution est automatiquement CRITICAL et impose d'ajuster la spec, le plan ou les tâches — pas de diluer le principe, de le réinterpréter ni de l'ignorer en silence. Si un principe doit lui-même changer, cela doit passer par une mise à jour explicite de la constitution, séparée, en dehors de `/speckit-analyze`.

## Étapes d'exécution

### 1. Initialiser le contexte d'analyse

Exécute une fois `.specify/scripts/bash/check-prerequisites.sh --json --require-spec --require-tasks --include-tasks` depuis la racine du dépôt et analyse le JSON pour obtenir FEATURE_DIR et AVAILABLE_DOCS. Dérive les chemins absolus :

- SPEC = FEATURE_DIR/spec.md
- PLAN = FEATURE_DIR/plan.md
- TASKS = FEATURE_DIR/tasks.md
- DATA_MODEL = FEATURE_DIR/data-model.md (facultatif)

Interromps-toi avec un message d'erreur si un fichier obligatoire est absent (indique à l'utilisateur la commande prérequise à lancer).
Pour les apostrophes simples dans les arguments, comme « I'm Groot », utilise la syntaxe d'échappement : p. ex. 'I'\''m Groot' (ou les guillemets doubles si possible : "I'm Groot").

### 2. Charger les artefacts (divulgation progressive)

Ne charge que le contexte minimal nécessaire de chaque artefact :

**Depuis spec.md :**

- Overview/Context (vue d'ensemble / contexte)
- Functional Requirements (exigences fonctionnelles)
- Success Criteria (résultats mesurables — p. ex. performance, sécurité, disponibilité, réussite utilisateur, impact métier)
- User Stories (récits utilisateur)
- Edge Cases (cas limites) (si présents)

**Depuis plan.md :**

- Choix d'architecture et de pile technique
- Références au modèle de données
- Phases
- Contraintes techniques

**Depuis tasks.md :**

- Identifiants de tâches
- Descriptions
- Regroupement par phase
- Marqueurs de parallélisme [P]
- Chemins de fichiers référencés

**Depuis data-model.md (s'il est présent) :**

- Entités et noms exacts des champs, emplacements sources canoniques et contraintes explicites (longueur max/min, nullable/obligatoire, valeurs d'énumération, règles de validation), y compris les contraintes encodées dans les types de champs
- S'il est absent, ou s'il n'y a aucun champ contraint, les vérifications de champs contraints sont sans objet ; n'invente ni champs ni contraintes, et ne fais pas échouer l'analyse pour l'absence de ce document facultatif

**Depuis la constitution :**

- Charge `.specify/memory/constitution.md` pour valider les principes

### 3. Construire les modèles sémantiques

Crée des représentations internes (n'inclus pas les artefacts bruts dans la sortie) :

- **Inventaire des exigences** : pour chaque exigence fonctionnelle (FR-###) et chaque critère de succès (SC-###), enregistre une clé stable. Utilise l'identifiant explicite FR-/SC- comme clé primaire quand il existe, et dérive éventuellement aussi un slug en phrase impérative pour la lisibilité (p. ex. « User can upload file » → `user-can-upload-file`). N'inclus que les critères de succès qui exigent un travail constructible (p. ex. infrastructure de tests de charge, outillage d'audit de sécurité), et exclus les métriques de résultat post-lancement et les KPI métier (p. ex. « Réduire les tickets de support de 50 % »).
- **Inventaire des récits/actions utilisateur** : actions utilisateur discrètes avec leurs critères d'acceptation
- **Cartographie de couverture des tâches** : associe chaque tâche à une ou plusieurs exigences ou récits (inférence par mots-clés / motifs de référence explicites comme des identifiants ou des expressions clés)
- **Inventaire des champs contraints** (le cas échéant) : enregistre chaque `Entity.field` canonique, ses contraintes et son emplacement dans data-model.md ; garde distincts les champs de même nom sur des entités différentes
- **Cartographie des citations de champs** (le cas échéant) : associe les références explicites à data-model.md portant l'identité exacte `Entity.field` aux identifiants de tâches d'implémentation et à leurs emplacements ; conserve les références non résolues et les contraintes énoncées dans les tâches pour les passes de détection
- **Ensemble de règles de la constitution** : extrais les noms de principes et les énoncés normatifs MUST/SHOULD

### 4. Passes de détection (analyse économe en tokens)

Concentre-toi sur les constats à fort signal. Limite à 50 constats au total ; regroupe le reste dans un résumé de débordement.

#### A. Détection de duplications

- Identifie les exigences quasi dupliquées
- Marque la formulation de moindre qualité pour la consolider

#### B. Détection d'ambiguïtés

- Signale les adjectifs vagues (rapide, évolutif, sécurisé, intuitif, robuste) sans critère mesurable
- Signale les marqueurs non résolus (TODO, TKTK, ???, `<placeholder>`, etc.)

#### C. Sous-spécification

- Exigences avec des verbes mais sans objet ni résultat mesurable
- Récits utilisateur dont l'alignement avec les critères d'acceptation manque
- Tâches qui référencent des fichiers ou composants non définis dans la spec ou le plan

#### D. Alignement avec la constitution

- Toute exigence ou tout élément du plan en conflit avec un principe MUST
- Sections obligatoires ou barrières de qualité exigées par la constitution et manquantes

#### E. Lacunes de couverture

- Exigences sans aucune tâche associée
- Tâches sans exigence/récit associé
- Critères de succès exigeant un travail constructible (performance, sécurité, disponibilité) non reflétés dans les tâches
- Chaque champ contraint sans citation explicite `data-model.md` + `Entity.field` dans au moins une tâche d'implémentation. Les références génériques à un document ou à une entité, les noms de champs seuls et les références présentes uniquement dans des tests ne comptent pas ; une tâche d'implémentation partagée peut citer plusieurs champs, y compris des champs implémentés avant des récits ultérieurs
- Exige une association explicite entre chaque champ cité et sa définition canonique. La simple coexistence d'une référence au document et d'une mention de champ n'est pas une citation ; par exemple, une tâche dont le texte fixe `Request.SuspendReason` à 500 ne cite pas ce champ du seul fait qu'elle cite data-model.md pour `Request.Remark`
- Signale les citations de champs non résolues avec leurs identifiants de tâches et leurs emplacements ; elles ne doivent pas être devinées comme des alias ni comptées comme couvrant un autre champ. Signale aussi tout champ canonique resté non couvert

#### F. Incohérence

- Dérive terminologique (même concept nommé différemment selon les fichiers)
- Entités de données référencées dans le plan mais absentes de la spec (ou l'inverse)
- Contradictions d'ordonnancement des tâches (p. ex. tâches d'intégration avant les tâches fondatrices de mise en place, sans note de dépendance)
- Exigences en conflit (p. ex. l'une impose Next.js tandis que l'autre précise Vue)
- Contraintes de champs énoncées dans les tâches qui contredisent data-model.md, même si une citation valide est présente. Compare le texte de la tâche pour tout champ clairement identifié même si sa citation manque ; vérifie la longueur, le caractère nullable/obligatoire, les valeurs d'énumération et les règles de validation
- Pour chaque écart sur un champ, identifie l'`Entity.field` exact, l'identifiant de tâche, les restrictions canoniques et celles énoncées dans la tâche, ainsi que les deux emplacements sources. Ne signale pas les tâches qui ne font que citer, ni les paraphrases sémantiquement équivalentes qui omettent ou reformulent les valeurs de contrainte. N'invente pas de valeurs canoniques quand la restriction source n'est pas claire ; utilise les passes d'ambiguïté/sous-spécification existantes pour les définitions peu claires

### 5. Attribution de la sévérité

Utilise cette heuristique pour prioriser les constats :

- **CRITICAL** : viole un MUST de la constitution, artefact de spec essentiel manquant, ou exigence sans aucune couverture qui bloque une fonctionnalité de base
- **HIGH** : exigence dupliquée ou en conflit, attribut de sécurité/performance ambigu, critère d'acceptation non testable, citations de champs contraints manquantes ou non résolues (Couverture), ou contraintes contradictoires dans les tâches (Incohérence) ; l'escalade vers CRITICAL ci-dessus reste applicable
- **MEDIUM** : dérive terminologique, couverture de tâches non fonctionnelles manquante, cas limite sous-spécifié
- **LOW** : améliorations de style ou de formulation, redondance mineure sans effet sur l'ordre d'exécution

### 6. Produire un rapport d'analyse compact

Produis un rapport Markdown (sans écriture de fichier) avec la structure suivante :

## Rapport d'analyse de la spécification

| ID | Catégorie | Sévérité | Emplacement(s) | Résumé | Recommandation |
|----|-----------|----------|----------------|--------|----------------|
| A1 | Duplication | HIGH | spec.md:L120-134 | Deux exigences similaires ... | Fusionner la formulation ; garder la version la plus claire |

(Ajoute une ligne par constat ; génère des identifiants stables préfixés par l'initiale de la catégorie.)

**Tableau récapitulatif de couverture :**

| Clé d'exigence | Tâche associée ? | Identifiants de tâches | Notes |
|----------------|------------------|------------------------|-------|

**Couverture des champs contraints (le cas échéant) :**

| Champ (`Entity.field`) | Emplacement canonique | Identifiants des tâches d'implémentation | Notes de couverture / cohérence |
|------------------------|-----------------------|------------------------------------------|---------------------------------|

Utilise le tableau de constats existant pour les constats sur les champs, avec les emplacements sources et des recommandations actionnables. Les constats sur les champs partagent la limite de 50 constats et le résumé de débordement ; ne change ni le dénominateur de couverture des exigences existant ni la sémantique du tableau de couverture FR/SC.

**Problèmes d'alignement avec la constitution :** (le cas échéant)

**Tâches non associées :** (le cas échéant)

**Métriques :**

- Nombre total d'exigences
- Nombre total de tâches
- Couverture en % (exigences avec au moins 1 tâche)
- Nombre d'ambiguïtés
- Nombre de duplications
- Nombre de problèmes critiques

### 7. Proposer les prochaines actions

À la fin du rapport, produis un bloc concis de prochaines actions :

- S'il existe des problèmes CRITICAL : recommande de les résoudre avant `/speckit-implement`
- S'il n'y a que du LOW/MEDIUM : l'utilisateur peut poursuivre, mais fournis des suggestions d'amélioration
- Fournis des suggestions de commandes explicites : p. ex. « Lancer /speckit-specify avec un affinement », « Lancer /speckit-plan pour ajuster l'architecture », « Éditer manuellement tasks.md pour ajouter la couverture de 'performance-metrics' »

### 8. Proposer une remédiation

Demande à l'utilisateur : « Souhaites-tu que je propose des corrections concrètes pour les N problèmes principaux ? » (Ne les applique PAS automatiquement.)

### 9. Vérifier les hooks d'extension

Après le rapport, vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.after_analyze`.
- Si le YAML ne peut pas être analysé ou est invalide, ne l'ignore pas en silence : dis à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis continue normalement.
- Écarte les hooks dont `enabled` vaut explicitement `false`. Un hook sans champ `enabled` est considéré comme activé par défaut.
- Pour chaque hook restant, ne tente **pas** d'interpréter ni d'évaluer les expressions `condition` :
  - si le hook n'a pas de champ `condition`, ou s'il est nul/vide, considère le hook comme exécutable ;
  - si le hook définit une `condition` non vide, ignore le hook et laisse l'évaluation de la condition à l'implémentation de HookExecutor.
- Pour construire l'appel d'une commande à partir du nom de commande d'un hook, remplace les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produis la sortie suivante selon son indicateur `optional` :
  - **Hook facultatif** (`optional: true`) :
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Hook obligatoire** (`optional: false`) :
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Lance-le comme tu lancerais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, p. ex. un agent en mode skills l'exécute avec `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc ne suffit pas à exécuter le hook.
- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, passe en silence.

## Principes de fonctionnement

### Efficacité du contexte

- **Un minimum de tokens à fort signal** : concentre-toi sur des constats actionnables, pas sur une documentation exhaustive
- **Divulgation progressive** : charge les artefacts de façon incrémentale ; ne déverse pas tout le contenu dans l'analyse
- **Sortie économe en tokens** : limite le tableau de constats à 50 lignes ; résume le débordement
- **Résultats déterministes** : relancer l'analyse sans changement doit produire les mêmes identifiants et les mêmes totaux

### Lignes directrices d'analyse

- **NE JAMAIS modifier de fichiers** (analyse en lecture seule)
- **NE JAMAIS inventer des sections manquantes** (si elles sont absentes, signale-le avec exactitude)
- **Prioriser les violations de la constitution** (elles sont toujours CRITICAL)
- **Préférer les exemples aux règles exhaustives** (cite des cas précis, pas des motifs génériques)
- **Signaler gracieusement l'absence de problème** (émets un rapport de succès avec les statistiques de couverture)

## Contexte

$ARGUMENTS
