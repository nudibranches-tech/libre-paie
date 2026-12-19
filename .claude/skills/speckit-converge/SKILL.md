---
name: "speckit-converge"
description: "Évaluer le code actuel au regard de la spec, du plan et des tâches de la fonctionnalité, puis ajouter le travail restant non réalisé sous forme de nouvelles tâches dans tasks.md afin que implement puisse l'achever."
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/converge.md"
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

**Vérifier les hooks d'extension (avant la convergence)** :

- Vérifier si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, le lire et chercher les entrées sous la clé `hooks.before_converge`
- Si le YAML ne peut pas être analysé ou est invalide, ne pas l'ignorer en silence : indiquer à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis continuer normalement
- Écarter les hooks dont `enabled` vaut explicitement `false`. Considérer les hooks sans champ `enabled` comme activés par défaut.
- Pour chaque hook restant, ne **pas** tenter d'interpréter ni d'évaluer les expressions `condition` :
  - Si le hook n'a pas de champ `condition`, ou s'il est nul/vide, le considérer comme exécutable
  - Si le hook définit une `condition` non vide, ignorer le hook et laisser l'évaluation de la condition à l'implémentation HookExecutor
- Pour construire les invocations de commande à partir des noms de commande des hooks, remplacer les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produire la sortie suivante selon son indicateur `optional` :
  - **Hook optionnel** (`optional: true`) :

    ```text
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

  - **Hook obligatoire** (`optional: false`) :

    ```text
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Goal.
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Exécute-le comme tu exécuterais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, par ex. un agent en mode skills l'exécute comme `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc seul n'exécute pas le hook.

- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, ignorer en silence

## Objectif

Combler l'écart entre ce que demandent la spécification, le plan et les tâches d'une fonctionnalité
(dans le projet libre-paie : `specs/NNN-<slug>/{spec,plan,tasks}.md`) et ce que le code implémente
actuellement. Lire `spec.md`, `plan.md` et `tasks.md` comme **seule source d'intention** (la
constitution, `.specify/memory/constitution.md`, jouant le rôle de contraintes directrices), évaluer
l'état actuel du code, déterminer quelles exigences, quels critères d'acceptation, quelles décisions
du plan et quelles tâches existantes ne sont pas satisfaits, sont incomplets ou ne le sont que
partiellement, et **ajouter chaque élément de travail restant comme nouvelle tâche traçable** en bas
de `tasks.md`, afin que `/speckit-implement` puisse l'achever. Cette commande DOIT s'exécuter
uniquement après que `/speckit-implement` a été exécutée sur le `tasks.md` courant, et après que
`/speckit-tasks` a produit un `tasks.md` complet.

Ce n'est **pas** un outil de différences et il ne suit **pas** les modifications. Il évalue l'état
présent du code relativement aux artefacts de la fonctionnalité — pas de git, pas de comparaison de
branches, pas d'historique.

## Contraintes de fonctionnement

**AJOUT UNIQUEMENT, JAMAIS DE RÉÉCRITURE** : la **seule** écriture de la commande est l'ajout d'une
nouvelle section `## Phase N: Convergence` à `tasks.md`. Elle NE DOIT PAS :

- modifier `spec.md` ou `plan.md` de quelque manière que ce soit ;
- réécrire, renuméroter, réordonner ou supprimer une tâche existante (y compris les tâches d'une
  phase Convergence antérieure) ;
- modifier, créer ou supprimer du code applicatif — l'achèvement des tâches ajoutées est le travail
  de `/speckit-implement`.

Lorsque le code satisfait déjà tout, la commande DOIT laisser `tasks.md` **inchangé octet pour
octet** (pas d'en-tête Convergence vide) et signaler un résultat propre.

**Autorité de la constitution** : la constitution du projet (`.specify/memory/constitution.md`) est
**non négociable**. Un code qui viole un principe MUST constitue le constat de plus haute gravité et
produit une tâche de remédiation correspondante. Si la constitution est un gabarit non rempli,
ignorer les vérifications de constitution sans échouer.

## Étapes d'exécution

### 1. Initialiser le contexte de convergence

Exécuter une seule fois `.specify/scripts/bash/check-prerequisites.sh --json --require-spec --require-tasks --include-tasks` depuis la racine du dépôt et analyser le JSON pour FEATURE_DIR et AVAILABLE_DOCS. Dériver les chemins absolus :

- SPEC = FEATURE_DIR/spec.md
- PLAN = FEATURE_DIR/plan.md
- TASKS = FEATURE_DIR/tasks.md
- CONSTITUTION = `.specify/memory/constitution.md` (si présent)
Si `spec.md`, `plan.md` ou `tasks.md` est absent, S'ARRÊTER avec un message clair et exploitable nommant la
commande préalable à exécuter (`/speckit-specify` pour une spec manquante, `/speckit-plan` pour un plan manquant,
`/speckit-tasks` pour des tâches manquantes). Ne produire aucune sortie partielle.
Pour les apostrophes simples dans les arguments comme "I'm Groot", utiliser la syntaxe d'échappement : p. ex. 'I'\''m Groot' (ou des guillemets doubles si possible : "I'm Groot").

### 2. Charger les artefacts (divulgation progressive)

Ne charger que le contexte minimal nécessaire de chaque artefact :

**Depuis spec.md :**

- Exigences fonctionnelles (FR-###)
- Critères de succès (SC-###) — n'inclure que les éléments nécessitant un travail de construction ;
  exclure les métriques de résultats post-lancement et les indicateurs métier
- Récits utilisateur et leurs scénarios d'acceptation
- Cas limites (s'il y en a)

**Depuis plan.md :**

- Choix d'architecture/de pile technique et décisions techniques
- Références du modèle de données
- Phases et points de contact nommés (fichiers/composants que le plan dit devoir être créés ou modifiés)
- Contraintes techniques

**Depuis tasks.md :**

- Identifiants de tâches (pour calculer le prochain ID et le prochain numéro de phase)
- Descriptions, regroupement par phase et chemins de fichiers référencés

**Depuis la constitution (si ce n'est pas un gabarit non rempli) :**

- Noms des principes et énoncés normatifs MUST/SHOULD

### 3. Construire l'inventaire des intentions

Créer un modèle interne (ne pas répéter les artefacts bruts) :

- **Inventaire des exigences** : une clé stable par FR-### / SC-### / scénario d'acceptation de récit
  utilisateur (p. ex. `US1/AC2`), plus les décisions du plan et les principes de la constitution qui
  imposent des obligations constructibles.
- **Carte du périmètre de code** : à partir des chemins de fichiers nommés dans `plan.md` et
  `tasks.md`, plus une recherche par mots-clés des concepts que décrit chaque exigence, dériver
  l'ensemble des fichiers source et composants à évaluer. Borner l'évaluation à ceux-ci — ne **pas**
  extrapoler un périmètre au-delà de ce que définissent les artefacts.

### 4. Évaluer le code et classer les constats

Inclure dans l'inventaire des intentions chaque tâche existante, quel que soit l'état de sa case à
cocher ou sa phase Convergence : les déclarations d'achèvement ne sont pas des preuves. Vérifier le
comportement actuel par rapport à la spec, au plan, aux tâches et à la constitution ; pour les
chaînes de tâches correctives, évaluer le comportement résultant, non les détails d'implémentation
remplacés. Vérifier à la fois les obligations non satisfaites et l'implémentation qui contredit,
excède ou sort de l'intention énoncée.

Pour chaque élément de l'inventaire des intentions, inspecter le code actuel dans le périmètre et
produire un `Finding` uniquement lorsqu'il y a un écart. Classer chaque constat par **type d'écart** :

- **`missing`** : le travail requis est totalement absent du code.
- **`partial`** : le travail existe mais ne satisfait pas encore pleinement l'exigence / le critère
  d'acceptation / la décision du plan.
- **`contradicts`** : le code fait quelque chose qui entre en conflit avec l'intention énoncée ou
  avec un principe MUST de la constitution.
- **`unrequested`** : le code contient du travail non demandé par la spec, le plan ou les tâches
  (signalé pour information — converge ne supprime **pas** de code, il ajoute seulement une tâche
  pour le revoir/le justifier ou le retirer).

Chaque `Finding` consigne : un identifiant stable, la `source-ref` à laquelle il se rattache, le
`gap-type`, une gravité, et une courte description lisible avec la preuve (le fichier/la zone observé).

**Cas limites :**

- **Peu ou pas de code pour l'instant** : traiter tout le périmètre spécifié comme travail restant
  `missing` plutôt que d'échouer.
- **Plus rien à faire** : produire zéro constat et suivre la branche « convergé » de l'étape 7.

### 5. Attribuer la gravité

- **CRITICAL** : viole un principe MUST de la constitution, ou écart `missing`/`contradicts` qui
  bloque la fonctionnalité de base d'un récit utilisateur P1.
- **HIGH** : écart `missing` ou `partial` sur une exigence fonctionnelle centrale ou un critère
  d'acceptation.
- **MEDIUM** : écart `partial` sur une exigence secondaire, ou ajout `unrequested` dont la
  justification n'est pas claire.
- **LOW** : écarts partiels mineurs, finitions, ou ajouts `unrequested` à faible risque.

### 6. Présenter la synthèse des constats en session

Avant d'ajouter quoi que ce soit, produire une synthèse compacte classée par gravité (aucune écriture
de fichier pour l'instant) :

## Constats de convergence

| ID | Type d'écart | Gravité | Source | Preuve | Travail restant |
|----|--------------|---------|--------|--------|-----------------|
| F1 | missing      | HIGH    | FR-008 | Exemple : aucune garde « ajout uniquement » détectée dans chemin/vers/module.py lors de l'écriture de tasks.md | Ajouter l'application de la règle d'ajout uniquement |

**Métriques de synthèse :**

- Exigences / critères d'acceptation vérifiés
- Décisions du plan vérifiées
- Principes de la constitution vérifiés (ou « ignoré — gabarit »)
- Constats par type d'écart (missing / partial / contradicts / unrequested)
- Constats par gravité

### 7. Ajouter les tâches de convergence (ou signaler la convergence)

**S'il y a un ou plusieurs constats exploitables** (résultat `tasks_appended`) :

Ajouter à la **fin** de `tasks.md`, selon le contrat d'ajout :

1. Parcourir tous les identifiants de tâches existants ; soit `M` le maximum. Déterminer le prochain
   numéro de phase `N` (plus haute phase existante + 1).
2. Écrire un seul nouvel en-tête de section `## Phase N: Convergence`.
3. Émettre un élément de liste de contrôle par constat exploitable, classés CRITICAL/HIGH en premier,
   en attribuant des identifiants complétés par des zéros `T{M+1:03d}, T{M+2:03d}, …` :

   ```markdown
   - [ ] T042 <imperative description> per <source-ref> (<gap-type>)
   ```

   `<source-ref>` rattache la tâche à son origine : p. ex. `FR-003`, `SC-002`,
   `US1/AC2`, `plan: storage decision`, `Constitution II`.

   `<gap-type>` vaut l'une des valeurs `missing`, `partial`, `contradicts`, `unrequested`.

   Les tâches de violation de la constitution DOIVENT être émises en premier et décrites comme
   `CRITICAL`.
4. Ne jamais réutiliser ni renuméroter d'identifiants existants. Si une phase Convergence antérieure
   existe, ajouter en dessous une nouvelle phase numérotée séparément — ne pas toucher l'ancienne.

**S'il n'y a aucun constat exploitable** (résultat `converged`) :

- Ne **pas** modifier `tasks.md` du tout — pas d'en-tête de phase vide.
- Signaler : **« ✅ Convergé — l'implémentation satisfait la spec, le plan et les tâches. »**
- Inclure les décomptes de synthèse de ce qui a été vérifié.

### 8. Fournir les prochaines actions (passation)

- Sur `tasks_appended` : indiquer combien de tâches ont été ajoutées et sous quelle phase, et
  recommander d'exécuter `/speckit-implement` pour les achever ; préciser qu'une nouvelle exécution
  de converge trouvera moins d'éléments restants, voire aucun.
- Sur `converged` : recommander de passer à la relecture / à l'ouverture d'une PR. Aucune passe
  d'implémentation supplémentaire n'est nécessaire pour le périmètre spécifié de cette fonctionnalité.

### 9. Vérifier les hooks d'extension

Après avoir produit le résultat, vérifier si `.specify/extensions.yml` existe à la racine du projet.

- S'il existe, le lire et chercher les entrées sous la clé `hooks.after_converge`
- Si le YAML ne peut pas être analysé ou est invalide, ne pas l'ignorer en silence : indiquer à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis continuer normalement
- Écarter les hooks dont `enabled` vaut explicitement `false`. Considérer les hooks sans champ `enabled` comme activés par défaut.
- Pour chaque hook restant, ne **pas** tenter d'interpréter ni d'évaluer les expressions `condition` :
  - Si le hook n'a pas de champ `condition`, ou s'il est nul/vide, le considérer comme exécutable
  - Si le hook définit une `condition` non vide, ignorer le hook et laisser l'évaluation de la condition à l'implémentation HookExecutor
- Signaler le résultat de la convergence (`converged` ou `tasks_appended`) en session avant de lister
  les hooks, afin que les utilisateurs puissent décider d'exécuter ou non les commandes optionnelles de suite.
- Pour construire les invocations de commande à partir des noms de commande des hooks, remplacer les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produire la sortie suivante selon son indicateur `optional` :
  - **Hook optionnel** (`optional: true`) :

    ```text
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

  - **Hook obligatoire** (`optional: false`) :

    ```text
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Exécute-le comme tu exécuterais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, par ex. un agent en mode skills l'exécute comme `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc seul n'exécute pas le hook.

- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, ignorer en silence
