---
name: "speckit-specify"
description: "Crée ou met à jour la spécification de la fonctionnalité à partir d'une description en langage naturel."
argument-hint: "Décris la fonctionnalité à spécifier"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/specify.md"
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

**Vérifier les hooks d'extension (avant la spécification)** :
- Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.before_specify`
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

Le texte que l'utilisateur a saisi après `/speckit-specify` dans le message déclencheur **est** la description de la fonctionnalité. Considère qu'elle est toujours disponible dans cette conversation, même si `$ARGUMENTS` apparaît littéralement ci-dessous. Ne demande pas à l'utilisateur de la répéter, sauf s'il a fourni une commande vide.

À partir de cette description de fonctionnalité, procède ainsi :

1. **Générer un nom court et concis** (2 à 4 mots) pour la fonctionnalité :
   - Analyse la description de la fonctionnalité et extrais les mots-clés les plus significatifs
   - Crée un nom court de 2 à 4 mots qui en résume l'essentiel
   - Utilise le format action-nom quand c'est possible (p. ex. « add-user-auth », « fix-payment-bug »)
   - Conserve les termes techniques et les acronymes (OAuth2, API, JWT, etc.)
   - Reste concis mais assez descriptif pour comprendre la fonctionnalité d'un coup d'œil
   - Exemples :
     - "I want to add user authentication" → "user-auth"
     - "Implement OAuth2 integration for the API" → "oauth2-api-integration"
     - "Create a dashboard for analytics" → "analytics-dashboard"
     - "Fix payment processing timeout bug" → "fix-payment-timeout"

2. **Création de branche** (facultative, via un hook) :

   Si un hook `before_specify` s'est exécuté avec succès dans les Vérifications préalables ci-dessus, il aura créé/basculé sur une branche git et produit un JSON contenant `BRANCH_NAME` et `FEATURE_NUM`. Note ces valeurs pour référence, mais le nom de la branche ne dicte **pas** le nom du répertoire de la spécification.

   Si l'utilisateur a explicitement fourni `GIT_BRANCH_NAME`, transmets-le au hook pour que le script de branche utilise la valeur exacte comme nom de branche (en contournant toute génération de préfixe/suffixe).

3. **Créer le répertoire de la spécification** :

   Les spécifications vivent sous le répertoire `specs/` par défaut, sauf si l'utilisateur fournit explicitement `SPECIFY_FEATURE_DIRECTORY`. Dans libre-paie, la structure est `specs/NNN-<slug>/{spec,plan,tasks}.md`.

   **Ordre de résolution de `SPECIFY_FEATURE_DIRECTORY`** :
   1. Si l'utilisateur a explicitement fourni `SPECIFY_FEATURE_DIRECTORY` (p. ex. via une variable d'environnement, un argument ou la configuration), utilise-le tel quel
   2. Sinon, génère-le automatiquement sous `specs/` :
      - Consulte `.specify/init-options.json` pour `feature_numbering` (préféré) ou `branch_numbering` (obsolète, réservé à la migration — sera supprimé dans une version future)
      - Si `"timestamp"` : le préfixe est `YYYYMMDD-HHMMSS` (horodatage courant)
      - Si `"sequential"` ou absent : le préfixe est `NNN` (prochain nombre à 3 chiffres disponible après avoir parcouru les répertoires existants de `specs/`)
      - Construis le nom du répertoire : `<préfixe>-<nom-court>` (p. ex. `003-user-auth` ou `20260319-143022-user-auth`)
      - Définis `SPECIFY_FEATURE_DIRECTORY` à `specs/<nom-du-répertoire>`
      - Si `branch_numbering` a été utilisé (et que `feature_numbering` était absent), émets un avertissement d'une ligne : "⚠️ `branch_numbering` in init-options.json is deprecated. Rename to `feature_numbering`."

   **Créer le répertoire et le fichier de spécification** :
   - Exécute `.specify/scripts/bash/resolve-template.sh spec-template --json` depuis la racine du dépôt et analyse `TEMPLATE_CONTENT` comme le `spec-template` actif. Le résolveur partagé compose les surcharges du projet, les couches de presets et les couches d'extensions par-dessus le modèle de base, y compris les stratégies `append`, `prepend` et `wrap`. En cas d'échec, arrête-toi et signale l'erreur de résolution ; ne continue pas avec une seule des couches de modèle contributrices.
   - `mkdir -p SPECIFY_FEATURE_DIRECTORY`
   - Écris `TEMPLATE_CONTENT` dans `SPECIFY_FEATURE_DIRECTORY/spec.md` comme point de départ. Ne copie pas un fichier de modèle depuis le disque à la place : lorsqu'un preset compose `spec-template`, aucun fichier unique ne contient le modèle complet.
   - Définis `SPEC_FILE` à `SPECIFY_FEATURE_DIRECTORY/spec.md`
   - Enregistre le chemin résolu dans `.specify/feature.json` :
     ```json
     {
       "feature_directory": "<resolved feature dir>"
     }
     ```
     Écris la valeur réelle du chemin de répertoire résolu (par exemple `specs/003-user-auth`), pas la chaîne littérale `SPECIFY_FEATURE_DIRECTORY`.
     Cela permet aux commandes suivantes (`/speckit-plan`, `/speckit-tasks`, etc.) de localiser le répertoire de la fonctionnalité sans dépendre des conventions de nommage des branches git.

   **IMPORTANT** :
   - Tu ne dois créer qu'une seule fonctionnalité par invocation de `/speckit-specify`
   - Le nom du répertoire de la spécification et le nom de la branche git sont indépendants — ils peuvent être identiques, mais c'est le choix de l'utilisateur
   - Le répertoire et le fichier de spécification sont toujours créés par cette commande, jamais par le hook

4. Utilise `TEMPLATE_CONTENT` pour comprendre les sections obligatoires.

5. **S'IL EXISTE** : charge `.specify/memory/constitution.md` pour les principes du projet et les contraintes de gouvernance.

6. Suis ce flux d'exécution :
    1. Analyse la description de l'utilisateur à partir des arguments
       Si elle est vide : ERREUR "No feature description provided"
    2. Extrais les concepts clés de la description
       Identifie : acteurs, actions, données, contraintes
    3. Pour les aspects peu clairs :
       - Fais des hypothèses éclairées d'après le contexte et les standards du secteur
       - Ne marque avec [NEEDS CLARIFICATION: question précise] que si :
         - Le choix a un impact significatif sur le périmètre de la fonctionnalité ou l'expérience utilisateur
         - Plusieurs interprétations raisonnables existent, avec des implications différentes
         - Aucune valeur par défaut raisonnable n'existe
       - **LIMITE : 3 marqueurs [NEEDS CLARIFICATION] au maximum au total**
       - Priorise les clarifications par impact : périmètre > sécurité/vie privée > expérience utilisateur > détails techniques
       - **Droit de la paie** : ne devine jamais le droit. Une règle dont la source juridique est ambiguë, contradictoire ou absente n'est pas une hypothèse raisonnable : c'est une `type:question-juridique` à ouvrir, qui cite les sources (voir « Règles propres à libre-paie » ci-dessous)
    4. Remplis la section Scénarios utilisateur et tests
       S'il n'y a pas de parcours utilisateur clair : ERREUR "Cannot determine user scenarios"
    5. Génère les exigences fonctionnelles
       Chaque exigence doit être testable
       Utilise des valeurs par défaut raisonnables pour les détails non précisés (documente les hypothèses dans la section Hypothèses)
    6. Définis les critères de succès
       Crée des résultats mesurables et indépendants de la technologie
       Inclus des métriques quantitatives (temps, performance, volume) et des mesures qualitatives (satisfaction des utilisateurs, achèvement des tâches)
       Chaque critère doit être vérifiable sans détails d'implémentation
    7. Identifie les entités clés (si des données sont impliquées)
    8. Retourne : SUCCÈS (spécification prête pour la planification)

7. Écris la spécification dans SPEC_FILE en suivant la structure du modèle, en remplaçant les espaces réservés par des détails concrets issus de la description de la fonctionnalité (arguments), tout en conservant l'ordre des sections et les titres.

8. **Validation de la qualité de la spécification** : après avoir écrit la spécification initiale, valide-la selon des critères de qualité :

   a. **Créer la liste de contrôle de qualité de la spécification** : génère un fichier de liste de contrôle dans `SPECIFY_FEATURE_DIRECTORY/checklists/requirements.md` en suivant la structure du modèle de liste de contrôle, avec ces éléments de validation :

      ```markdown
      # Specification Quality Checklist: [FEATURE NAME]

      **Purpose**: Validate specification completeness and quality before proceeding to planning
      **Created**: [DATE]
      **Feature**: [Link to spec.md]

      ## Content Quality

      - [ ] No implementation details (languages, frameworks, APIs)
      - [ ] Focused on user value and business needs
      - [ ] Written for non-technical stakeholders
      - [ ] All mandatory sections completed

      ## Requirement Completeness

      - [ ] No [NEEDS CLARIFICATION] markers remain
      - [ ] Requirements are testable and unambiguous
      - [ ] Success criteria are measurable
      - [ ] Success criteria are technology-agnostic (no implementation details)
      - [ ] All acceptance scenarios are defined
      - [ ] Edge cases are identified
      - [ ] Scope is clearly bounded
      - [ ] Dependencies and assumptions identified

      ## Feature Readiness

      - [ ] All functional requirements have clear acceptance criteria
      - [ ] User scenarios cover primary flows
      - [ ] Feature meets measurable outcomes defined in Success Criteria
      - [ ] No implementation details leak into specification

      ## Notes

      - Items marked incomplete require spec updates before `/speckit-clarify` or `/speckit-plan`
      ```

      Pour libre-paie, ajoute à cette liste les éléments suivants dès que la fonctionnalité touche une règle de paie, un paramètre, un calcul ou un format de déclaration :

      ```markdown
      ## Conformité juridique

      - [ ] Chaque règle, paramètre, calcul ou format de déclaration touché cite sa source juridique (article, rubrique BOSS ou version du cahier technique DSN, avec la date de consultation)
      - [ ] Aucun taux, plafond, seuil ou barème n'est en dur : tout vient du référentiel versionné
      - [ ] Une tâche de revue juridique indépendante est prévue (conforme / ambigu / non conforme)
      ```

   b. **Exécuter la vérification de validation** : passe la spécification en revue au regard de chaque élément de la liste de contrôle :
      - Pour chaque élément, détermine s'il est satisfait ou non
      - Documente les problèmes précis constatés (cite les passages concernés de la spécification)

   c. **Traiter les résultats de la validation** :

      - **Si tous les éléments sont satisfaits** : marque la liste de contrôle comme terminée et passe à la section Hooks obligatoires après l'exécution

      - **Si des éléments échouent (hors [NEEDS CLARIFICATION])** :
        1. Liste les éléments en échec et les problèmes précis
        2. Mets à jour la spécification pour traiter chaque problème
        3. Relance la validation jusqu'à ce que tous les éléments soient satisfaits (3 itérations au maximum)
        4. Si des éléments échouent encore après 3 itérations, documente les problèmes restants dans les notes de la liste de contrôle et avertis l'utilisateur

      - **Si des marqueurs [NEEDS CLARIFICATION] subsistent** :
        1. Extrais tous les marqueurs [NEEDS CLARIFICATION: ...] de la spécification
        2. **CONTRÔLE DE LA LIMITE** : s'il y a plus de 3 marqueurs, garde uniquement les 3 plus critiques (par impact sur le périmètre/la sécurité/l'expérience utilisateur) et fais des hypothèses éclairées pour les autres
        3. Pour chaque clarification nécessaire (3 au maximum), présente les options à l'utilisateur dans ce format :

           ```markdown
           ## Question [N]: [Topic]

           **Context**: [Quote relevant spec section]

           **What we need to know**: [Specific question from NEEDS CLARIFICATION marker]

           **Suggested Answers**:

           | Option | Answer | Implications |
           |--------|--------|--------------|
           | A      | [First suggested answer] | [What this means for the feature] |
           | B      | [Second suggested answer] | [What this means for the feature] |
           | C      | [Third suggested answer] | [What this means for the feature] |
           | Custom | Provide your own answer | [Explain how to provide custom input] |

           **Your choice**: _[Wait for user response]_
           ```

        4. **CRITIQUE — Formatage des tableaux** : veille à ce que les tableaux markdown soient correctement formatés :
           - Utilise un espacement cohérent avec les barres verticales alignées
           - Chaque cellule doit avoir des espaces autour du contenu : `| Contenu |` et non `|Contenu|`
           - Le séparateur d'en-tête doit avoir au moins 3 tirets : `|--------|`
           - Vérifie que le tableau s'affiche correctement dans l'aperçu markdown
        5. Numérote les questions séquentiellement (Q1, Q2, Q3 — 3 au maximum au total)
        6. Présente toutes les questions ensemble avant d'attendre les réponses
        7. Attends que l'utilisateur réponde avec ses choix pour toutes les questions (p. ex. « Q1: A, Q2: Custom - [détails], Q3: B »)
        8. Mets à jour la spécification en remplaçant chaque marqueur [NEEDS CLARIFICATION] par la réponse choisie ou fournie par l'utilisateur
        9. Relance la validation une fois toutes les clarifications résolues

   d. **Mettre à jour la liste de contrôle** : après chaque itération de validation, mets à jour le fichier de liste de contrôle avec l'état réussi/échoué courant

## Hooks obligatoires après l'exécution

**Tu DOIS terminer cette section avant de rendre compte de l'achèvement à l'utilisateur.**

Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il n'existe pas, ou si aucun hook n'est enregistré sous `hooks.after_specify`, passe directement au Rapport d'achèvement.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.after_specify`.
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

Rends compte de l'achèvement à l'utilisateur avec :
- `SPECIFY_FEATURE_DIRECTORY` — le chemin du répertoire de la fonctionnalité
- `SPEC_FILE` — le chemin du fichier de spécification
- Un résumé des résultats de la liste de contrôle
- L'état de préparation pour la phase suivante (`/speckit-clarify` ou `/speckit-plan`)

**REMARQUE :** la création de la branche est gérée par le hook `before_specify` (extension git). La création du répertoire et du fichier de spécification est toujours gérée par cette commande de base.

## Consignes rapides

- Concentre-toi sur le **QUOI** et le **POURQUOI** des besoins des utilisateurs.
- Évite le COMMENT de l'implémentation (pas de pile technique, d'API ni de structure de code).
- Écris pour des parties prenantes métier, pas pour des développeurs.
- NE crée PAS de listes de contrôle intégrées à la spécification. Ce sera une commande distincte.

### Règles propres à libre-paie

- **Revue juridique indépendante** : dès qu'une règle, un paramètre, un calcul ou un format de déclaration est touché, la spécification DOIT prévoir une revue juridique indépendante, confiée à un agent qui n'a pas écrit le code, qui relit la source, refait le cas à la main et conclut **conforme**, **ambigu** ou **non conforme**. Mentionne-la dans les exigences ou les critères d'acceptation, pour que `/speckit-tasks` en tire une tâche dédiée.
- **Aucun taux, plafond, seuil ou barème en dur** : tout vient du référentiel versionné. Une exigence qui fixe une valeur réglementaire dans le code est refusée ; elle renvoie au référentiel.
- **Sources juridiques** : pour chaque règle touchée, cite la source (article du Code, de la CCN ou de l'avenant, rubrique BOSS ou version du cahier technique DSN) avec la date de consultation. Ne devine jamais le droit.

### Exigences des sections

- **Sections obligatoires** : doivent être remplies pour chaque fonctionnalité
- **Sections facultatives** : à inclure uniquement lorsqu'elles sont pertinentes pour la fonctionnalité
- Lorsqu'une section ne s'applique pas, supprime-la entièrement (ne la laisse pas avec « N/A »)

### Pour la génération par IA

Lorsque tu crées cette spécification à partir d'une demande de l'utilisateur :

1. **Fais des hypothèses éclairées** : utilise le contexte, les standards du secteur et les patrons courants pour combler les lacunes
2. **Documente les hypothèses** : consigne les valeurs par défaut raisonnables dans la section Hypothèses
3. **Limite les clarifications** : 3 marqueurs [NEEDS CLARIFICATION] au maximum — à utiliser uniquement pour les décisions critiques qui :
   - Ont un impact significatif sur le périmètre de la fonctionnalité ou l'expérience utilisateur
   - Ont plusieurs interprétations raisonnables aux implications différentes
   - N'ont aucune valeur par défaut raisonnable
4. **Priorise les clarifications** : périmètre > sécurité/vie privée > expérience utilisateur > détails techniques
5. **Pense en testeur** : toute exigence vague doit échouer à l'élément de liste de contrôle « testable et non ambiguë »
6. **Domaines courants nécessitant une clarification** (uniquement s'il n'y a pas de valeur par défaut raisonnable) :
   - Périmètre et limites de la fonctionnalité (inclure/exclure des cas d'usage précis)
   - Types d'utilisateurs et permissions (si plusieurs interprétations conflictuelles sont possibles)
   - Exigences de sécurité/conformité (lorsqu'elles ont des conséquences juridiques ou financières)

**Exemples de valeurs par défaut raisonnables** (ne pose pas de question à ce sujet) :

- Conservation des données : pratiques standard du secteur pour le domaine
- Objectifs de performance : attentes standard d'une application web/mobile, sauf indication contraire
- Gestion des erreurs : messages compréhensibles avec des solutions de repli appropriées
- Méthode d'authentification : session standard ou OAuth2 pour les applications web
- Patrons d'intégration : utilise les patrons adaptés au projet (REST/GraphQL pour les services web, appels de fonctions pour les bibliothèques, arguments en ligne de commande pour les outils, etc.)

### Consignes pour les critères de succès

Les critères de succès doivent être :

1. **Mesurables** : inclure des métriques précises (temps, pourcentage, nombre, taux)
2. **Indépendants de la technologie** : aucune mention de frameworks, langages, bases de données ou outils
3. **Centrés sur l'utilisateur** : décrire des résultats du point de vue de l'utilisateur/du métier, pas des rouages internes du système
4. **Vérifiables** : testables/validables sans connaître l'implémentation

**Bons exemples** :

- "Users can complete checkout in under 3 minutes"
- "System supports 10,000 concurrent users"
- "95% of searches return results in under 1 second"
- "Task completion rate improves by 40%"

**Mauvais exemples** (centrés sur l'implémentation) :

- "API response time is under 200ms" (trop technique, utilise plutôt « Users see results instantly »)
- "Database can handle 1000 TPS" (détail d'implémentation, utilise plutôt une métrique côté utilisateur)
- "React components render efficiently" (spécifique à un framework)
- "Redis cache hit rate above 80%" (spécifique à une technologie)

## Terminé quand

- [ ] La spécification est écrite dans `SPEC_FILE` et validée selon la liste de contrôle de qualité
- [ ] Les hooks d'extension sont dispatchés ou ignorés selon les règles de la section Hooks obligatoires après l'exécution ci-dessus
- [ ] L'achèvement est rapporté à l'utilisateur avec le répertoire de la fonctionnalité, le chemin du fichier de spécification et les résultats de la liste de contrôle
