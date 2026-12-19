---
name: "speckit-plan"
description: "Exécute le workflow de planification d'implémentation à partir du modèle de plan pour générer les artefacts de conception."
argument-hint: "Consignes facultatives pour la phase de planification"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/plan.md"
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

**Vérifier les hooks d'extension (avant la planification)** :
- Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.before_plan`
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

1. **Mise en place** : exécute `.specify/scripts/bash/setup-plan.sh --json` depuis la racine du dépôt et analyse le JSON pour obtenir FEATURE_SPEC, IMPL_PLAN, FEATURE_DIR, BRANCH. Pour les apostrophes dans les arguments comme « I'm Groot », utilise la syntaxe d'échappement : p. ex. 'I'\''m Groot' (ou les guillemets doubles si possible : "I'm Groot").

2. **Charger le contexte** : lis FEATURE_SPEC et `.specify/memory/constitution.md`. Charge le modèle IMPL_PLAN (déjà copié).

3. **Exécuter le workflow de planification** : suis la structure du modèle IMPL_PLAN pour :
   - Remplir le Contexte technique (marque les inconnues « NEEDS CLARIFICATION »)
   - Remplir la section Vérification de la constitution (Constitution Check) à partir de la constitution (voir « Vérification de la constitution » ci-dessous)
   - Évaluer les portes de contrôle (ERREUR si des violations ne sont pas justifiées)
   - Phase 0 : générer research.md (résoudre tous les NEEDS CLARIFICATION)
   - Phase 1 : générer data-model.md, contracts/, quickstart.md
   - Réévaluer la Vérification de la constitution après la conception

### Vérification de la constitution (libre-paie)

La vérification de la constitution ne se limite pas à relire `.specify/memory/constitution.md`. Pour libre-paie, elle DOIT :

- **Citer les ADR** (`docs/adr/`, index `README.md`) qui s'appliquent à la fonctionnalité : pour chaque choix de conception, nomme l'ADR qui le fonde ou qui le contraint. Si une décision n'est couverte par aucune ADR, note-le et prévois d'en rédiger une.
- **Exiger, pour toute règle de paie, la source juridique** : article du Code, de la convention collective (CCN) ou de l'avenant, rubrique BOSS ou version du cahier technique DSN, avec la **date de consultation**. Une règle de paie sans source juridique citée ne passe pas la vérification : marque-la comme porte en échec (ERREUR) et ne la laisse pas entrer dans le plan.
- **Ne jamais deviner le droit** : si un texte est ambigu, si deux sources divergent ou si une règle n'a pas de source, ouvre une issue `type:question-juridique` qui cite les sources, bloque cette règle et avance sur le reste.
- **Vérifier qu'aucun taux, plafond, seuil ou barème n'est en dur** : tout paramètre réglementaire vient du référentiel versionné (`referentiel/`).
- **Prévoir la revue juridique indépendante** dès que le plan touche une règle, un paramètre, un calcul ou un format de déclaration (voir `speckit-tasks`).

## Hooks obligatoires après l'exécution

**Tu DOIS terminer cette section avant de rendre compte de l'achèvement à l'utilisateur.**

Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il n'existe pas, ou si aucun hook n'est enregistré sous `hooks.after_plan`, passe directement au Rapport d'achèvement.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.after_plan`.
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

La commande se termine après la conception de la Phase 1. Indique la branche, le chemin de IMPL_PLAN et les artefacts générés.

## Phases

### Phase 0 : Plan et recherche

1. **Extraire les inconnues du Contexte technique** ci-dessus :
   - Pour chaque NEEDS CLARIFICATION → une tâche de recherche
   - Pour chaque dépendance → une tâche de bonnes pratiques
   - Pour chaque intégration → une tâche de patrons de conception

2. **Générer et dispatcher des agents de recherche** :

   ```text
   For each unknown in Technical Context:
     Task: "Research {unknown} for {feature context}"
   For each technology choice:
     Task: "Find best practices for {tech} in {domain}"
   ```

3. **Consolider les résultats** dans `research.md` au format suivant :
   - Décision : [ce qui a été choisi]
   - Justification : [pourquoi ce choix]
   - Alternatives envisagées : [ce qui a été évalué d'autre]

**Sortie** : research.md avec tous les NEEDS CLARIFICATION résolus

### Phase 1 : Conception et contrats

**Prérequis :** `research.md` terminé

1. **Extraire les entités de la spécification** → `data-model.md` :
   - Nom de l'entité, champs, relations
   - Règles de validation issues des exigences
   - Transitions d'état le cas échéant

2. **Définir les contrats d'interface** (si le projet a des interfaces externes) → `/contracts/` :
   - Identifier les interfaces que le projet expose aux utilisateurs ou à d'autres systèmes
   - Documenter le format de contrat adapté au type de projet
   - Exemples : API publiques pour les bibliothèques, schémas de commandes pour les outils en ligne de commande, points d'accès pour les services web, grammaires pour les analyseurs, contrats d'interface pour les applications
   - Ignorer si le projet est purement interne (scripts de build, outils jetables, etc.)

3. **Créer le guide de validation rapide** → `quickstart.md` :
   - Documenter des scénarios de validation exécutables qui prouvent que la fonctionnalité marche de bout en bout
   - Inclure les prérequis, les commandes de mise en place, les commandes de test/d'exécution et les résultats attendus
   - Utiliser des liens ou des références vers les contrats et le modèle de données plutôt que les dupliquer
   - Ne pas inclure de code d'implémentation complet, de corps de modèles/services/contrôleurs, de migrations ni de suites de tests complètes
   - Garder cet artefact comme un guide de validation/d'exécution ; les détails d'implémentation relèvent de `tasks.md` et de la phase d'implémentation

**Sortie** : data-model.md, /contracts/*, quickstart.md

## Règles clés

- Utilise des chemins absolus pour les opérations sur le système de fichiers ; utilise des chemins relatifs au projet pour les références dans la documentation
- ERREUR en cas d'échec d'une porte de contrôle ou de clarification non résolue

## Terminé quand

- [ ] Le workflow de planification est exécuté et les artefacts de conception sont générés
- [ ] Les hooks d'extension sont dispatchés ou ignorés selon les règles de la section Hooks obligatoires après l'exécution ci-dessus
- [ ] L'achèvement est rapporté à l'utilisateur avec la branche, le chemin du plan et les artefacts générés
