---
name: "speckit-clarify"
description: "Repère les zones sous-spécifiées de la spec de la fonctionnalité en cours en posant jusqu'à 5 questions de clarification très ciblées, et reporte les réponses dans la spec."
argument-hint: "Zones de la spec à clarifier (facultatif)"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/clarify.md"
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

**Vérifier les hooks d'extension (avant la clarification)** :
- Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.before_clarify`.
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

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Lance-le comme tu lancerais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, p. ex. un agent en mode skills l'exécute avec `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc ne suffit pas à exécuter le hook.
- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, passe en silence.

## Plan d'ensemble

Objectif : détecter et réduire l'ambiguïté ou les points de décision manquants dans la spécification de la fonctionnalité active, et consigner les clarifications directement dans le fichier de spec.

Note : ce flux de clarification est censé s'exécuter (et se terminer) AVANT l'invocation de `/speckit-plan`. Si l'utilisateur déclare explicitement qu'il saute la clarification (p. ex. un spike exploratoire), tu peux continuer, mais tu dois avertir que le risque de reprise en aval augmente.

Étapes d'exécution :

1. Exécute **une seule fois** `.specify/scripts/bash/check-prerequisites.sh --json --paths-only` depuis la racine du dépôt (mode combiné `--json --paths-only` / `-Json -PathsOnly`). Analyse les champs minimaux de la charge JSON :
   - `FEATURE_DIR`
   - `FEATURE_SPEC`
   - (Capture éventuellement `IMPL_PLAN` et `TASKS` pour de futurs flux enchaînés.)
   - Si l'analyse du JSON échoue, interromps-toi et demande à l'utilisateur de relancer `/speckit-specify` ou de vérifier l'environnement de la branche de fonctionnalité.
   - Pour les apostrophes simples dans les arguments, comme « I'm Groot », utilise la syntaxe d'échappement : p. ex. 'I'\''m Groot' (ou les guillemets doubles si possible : "I'm Groot").

2. **SI ELLE EXISTE** : charge `.specify/memory/constitution.md` pour les principes du projet et les contraintes de gouvernance.

3. Charge le fichier de spec actuel. Effectue un balayage structuré des ambiguïtés et de la couverture selon cette taxonomie. Pour chaque catégorie, marque le statut : Clear (clair) / Partial (partiel) / Missing (manquant). Produis une carte de couverture interne servant à la priorisation (n'affiche pas la carte brute, sauf si aucune question ne sera posée).

   Périmètre fonctionnel et comportement :
   - Objectifs utilisateur essentiels et critères de succès
   - Déclarations explicites de hors-périmètre
   - Différenciation des rôles / personas

   Domaine et modèle de données :
   - Entités, attributs, relations
   - Règles d'identité et d'unicité
   - Cycle de vie / transitions d'état
   - Hypothèses de volume / d'échelle des données

   Interaction et parcours UX :
   - Parcours / séquences utilisateur critiques
   - États d'erreur / vide / chargement
   - Notes d'accessibilité ou de localisation

   Attributs de qualité non fonctionnels :
   - Performance (objectifs de latence, de débit)
   - Évolutivité (horizontale/verticale, limites)
   - Fiabilité et disponibilité (temps de fonctionnement, attentes de reprise)
   - Observabilité (journalisation, métriques, signaux de traçage)
   - Sécurité et vie privée (authN/Z, protection des données, hypothèses de menace)
   - Contraintes de conformité / réglementaires (le cas échéant)

   Intégration et dépendances externes :
   - Services/API externes et modes de défaillance
   - Formats d'import/export de données
   - Hypothèses de protocole/de versionnage

   Cas limites et gestion des échecs :
   - Scénarios négatifs
   - Limitation de débit / étranglement
   - Résolution de conflits (p. ex. modifications concurrentes)

   Contraintes et compromis :
   - Contraintes techniques (langage, stockage, hébergement)
   - Compromis explicites ou alternatives écartées

   Terminologie et cohérence :
   - Termes canoniques du glossaire
   - Synonymes à éviter / termes obsolètes

   Signaux d'achèvement :
   - Testabilité des critères d'acceptation
   - Indicateurs mesurables de type définition de « terminé »

   Divers / marqueurs :
   - Marqueurs TODO / décisions non résolues
   - Adjectifs ambigus (« robuste », « intuitif ») sans quantification

   Pour chaque catégorie au statut Partial ou Missing, ajoute une occasion de question candidate, sauf si :
   - la clarification ne changerait pas matériellement la stratégie d'implémentation ou de validation ;
   - l'élément porte spécifiquement sur la méthode d'implémentation, la comparaison de piles techniques ou le découpage en tâches (à noter en interne).

4. Génère (en interne) une file priorisée de questions de clarification candidates (5 au maximum). Ne les affiche PAS toutes d'un coup. Applique ces contraintes :
    - Maximum de 5 questions au total sur toute la session.
    - Chaque question doit pouvoir recevoir comme réponse SOIT :
       - un choix court à réponses multiples (2 à 5 options distinctes et mutuellement exclusives), SOIT
       - une réponse en un mot / une courte expression (contrainte explicite : « Répondre en 5 mots maximum »).
    - N'inclus que les questions dont les réponses ont un impact matériel sur l'architecture, la modélisation des données, le découpage des tâches, la conception des tests, le comportement UX, la disponibilité opérationnelle ou la validation de conformité.
    - Assure un équilibre de couverture des catégories : essaie de couvrir d'abord les catégories non résolues à plus fort impact ; évite de poser deux questions à faible impact quand un seul domaine à fort impact (p. ex. la posture de sécurité) reste non résolu.
    - Exclus les questions déjà résolues, les préférences stylistiques triviales et les détails d'exécution au niveau du plan (sauf s'ils bloquent la justesse).
    - Privilégie les clarifications qui réduisent le risque de reprise en aval ou évitent des tests d'acceptation mal alignés.
    - Si plus de 5 catégories restent non résolues, retiens les 5 premières selon l'heuristique (Impact × Incertitude).

5. Boucle de questions séquentielle (interactive) :
    - Présente EXACTEMENT UNE question à la fois.
    - **Qualité de rédaction des questions (s'applique à chaque question, à choix multiples ou à réponse courte) :**
       - Commence par `**Question:**` suivi d'une interrogation complète qui se termine par `?`. Le texte de la question avant le `?` doit se comprendre seul.
       - N'utilise JAMAIS une étiquette de sujet, un intitulé de section ou un identifiant d'exigence comme question elle-même. Par exemple, `Matrice appareils/environnements d'exécution d'acceptation (FR-023)` est INVALIDE — c'est une étiquette, pas une question.
       - Après le `?`, le seul suffixe autorisé est un identifiant facultatif d'exigence/de question entre parenthèses. Format exact : `**Question:** <interrogation>?` ou `**Question:** <interrogation>? (FR-023)`. Ne mets jamais l'identifiant avant le `?`, et n'utilise jamais l'identifiant (seul ou avec une étiquette de sujet) comme énoncé complet.
       - Juste après la ligne de question, ajoute une phrase en langage courant « Pourquoi c'est important » (l'enjeu pour l'acceptation ou la livraison) avant la recommandation/les options.
       - Utilise des mots de tous les jours ; n'introduis du jargon que s'il est défini dans la même phrase. Auto-contrôle : un lecteur qui ne connaît pas Spec Kit doit pouvoir répondre à partir de la seule ligne Question. Concis, c'est bien ; des étiquettes cryptiques, non.
    - Pour les questions à choix multiples :
       - **Analyse toutes les options** et détermine **l'option la plus adaptée** d'après :
          - les bonnes pratiques pour le type de projet ;
          - les schémas courants dans des implémentations similaires ;
          - la réduction des risques (sécurité, performance, maintenabilité) ;
          - l'alignement sur les objectifs ou contraintes explicites du projet visibles dans la spec.
       - Présente ton **option recommandée de façon visible** en tête, avec un raisonnement clair (1 à 2 phrases expliquant pourquoi c'est le meilleur choix).
       - Format : `**Recommended:** Option [X] - <raisonnement>`
       - Puis affiche toutes les options sous forme de tableau Markdown :

       | Option | Description |
       |--------|-------------|
       | A | <description de l'option A> |
       | B | <description de l'option B> |
       | C | <description de l'option C> (ajoute D/E au besoin, jusqu'à 5) |
       | Short | Proposer une autre réponse courte (5 mots maximum) (à inclure seulement si une alternative libre est appropriée) |

       - Après le tableau, ajoute : `Tu peux répondre par la lettre de l'option (p. ex. « A »), accepter la recommandation en disant « oui » ou « recommandé », ou donner ta propre réponse courte.`
    - Pour le style à réponse courte (sans options discrètes pertinentes) :
       - Fournis ta **réponse suggérée** fondée sur les bonnes pratiques et le contexte.
       - Format : `**Suggested:** <ta réponse proposée> - <bref raisonnement>`
       - Puis affiche : `Format : réponse courte (5 mots maximum). Tu peux accepter la suggestion en disant « oui » ou « suggéré », ou donner ta propre réponse.`
    - Après la réponse de l'utilisateur :
       - Si l'utilisateur répond « oui », « recommandé » ou « suggéré » (« yes », « recommended » ou « suggested »), utilise comme réponse ta recommandation/suggestion énoncée précédemment.
       - Sinon, vérifie que la réponse correspond à une option ou respecte la contrainte de 5 mots maximum.
       - Si elle est ambiguë, demande une désambiguïsation rapide (cela compte pour la même question ; n'avance pas).
       - Une fois satisfaisante, consigne-la en mémoire de travail (n'écris pas encore sur le disque) et passe à la question suivante de la file.
    - Arrête de poser des questions quand :
       - toutes les ambiguïtés critiques sont résolues tôt (les éléments restants de la file deviennent inutiles), OU
       - l'utilisateur signale la fin (« terminé », « ça va », « plus de questions »), OU
       - tu as posé 5 questions.
    - Ne révèle jamais à l'avance les questions futures de la file.
    - S'il n'existe aucune question valable dès le départ, signale immédiatement l'absence d'ambiguïtés critiques.

6. Intégration après CHAQUE réponse acceptée (approche de mise à jour incrémentale) :
    - Maintiens une représentation en mémoire de la spec (chargée une fois au début) ainsi que le contenu brut du fichier.
    - Pour la première réponse intégrée de cette session :
       - Assure-toi qu'une section `## Clarifications` existe (crée-la juste après la section de contexte/vue d'ensemble de plus haut niveau selon le modèle de spec, si elle manque).
       - Dessous, crée (si absent) un sous-titre `### Session YYYY-MM-DD` pour aujourd'hui.
    - Ajoute une ligne à puce immédiatement après l'acceptation : `- Q: <question> → A: <réponse finale>`.
    - Puis applique aussitôt la clarification à la ou aux sections les plus appropriées :
       - Ambiguïté fonctionnelle → mets à jour ou ajoute une puce dans Functional Requirements.
       - Interaction utilisateur / distinction d'acteurs → mets à jour User Stories ou la sous-section Actors (si présente) avec le rôle, la contrainte ou le scénario clarifié.
       - Forme des données / entités → mets à jour Data Model (ajout de champs, types, relations) en préservant l'ordre ; note succinctement les contraintes ajoutées.
       - Contrainte non fonctionnelle → ajoute/modifie des critères mesurables dans Success Criteria > Measurable Outcomes (convertis l'adjectif vague en métrique ou en objectif explicite).
       - Cas limite / flux négatif → ajoute une nouvelle puce sous Edge Cases / Error Handling (ou crée cette sous-section si le modèle fournit un emplacement pour elle).
       - Conflit de terminologie → normalise le terme dans toute la spec ; ne conserve l'original que si nécessaire, en ajoutant une fois `(formerly referred to as "X")`.
    - Si la clarification invalide un énoncé ambigu antérieur, remplace cet énoncé au lieu de le dupliquer ; ne laisse aucun texte obsolète contradictoire.
    - Enregistre le fichier de spec APRÈS chaque intégration pour minimiser le risque de perte de contexte (écrasement atomique).
    - Préserve la mise en forme : ne réordonne pas les sections sans rapport ; garde la hiérarchie des titres intacte.
    - Garde chaque clarification insérée minimale et testable (évite la dérive narrative).

7. Validation (effectuée après CHAQUE écriture, puis en passe finale) :
   - La session de clarifications contient exactement une puce par réponse acceptée (aucun doublon).
   - Le total des questions posées (acceptées) est ≤ 5.
   - Les sections mises à jour ne contiennent plus de marqueurs vagues que la nouvelle réponse devait résoudre.
   - Aucun énoncé antérieur contradictoire ne subsiste (vérifie que les choix alternatifs devenus invalides sont supprimés).
   - Structure Markdown valide ; seuls nouveaux titres autorisés : `## Clarifications`, `### Session YYYY-MM-DD`.
   - Cohérence terminologique : le même terme canonique est utilisé dans toutes les sections mises à jour.

8. Réécris la spec mise à jour dans `FEATURE_SPEC`.

9. **Revalider la checklist de qualité de la spec** (si elle existe) :
   - Vérifie si `FEATURE_DIR/checklists/requirements.md` existe.
   - S'il n'existe PAS, saute cette étape en silence.
   - S'il existe :
     1. Lis le fichier de checklist.
     2. Identifie toutes les lignes de cases à cocher de liste de tâches GitHub — les lignes correspondant à `- [ ]`, `- [x]` ou `- [X]` (insensible à la casse, tolérant l'indentation initiale pour les éléments imbriqués) hors des blocs de code. Ignore tout autre contenu (titres, notes, puces sans case, métadonnées).
     3. Pour chaque ligne de case à cocher, enregistre l'état actuel du marqueur (coché ou non coché) et le texte de l'élément dans une liste d'instantané « avant ».
     4. Réévalue chaque élément à cocher par rapport à la spec **mise à jour** (la version qui vient d'être enregistrée à l'étape 7).
     5. Pour chaque élément, ne modifie que si l'état coché/non coché change réellement :
        - si l'élément passe maintenant et était non coché : change `[ ]` en `[x]` ;
        - si l'élément échoue maintenant et était coché : change `[x]`/`[X]` en `[ ]` ;
        - si l'état est inchangé : laisse le marqueur tel quel (préserve la casse existante pour éviter des différences cosmétiques).
     6. Enregistre le fichier de checklist mis à jour. **Ne bascule que la partie marqueur `[ ]`/`[x]` des lignes dont l'état a changé.** Tout le reste du fichier — titres, métadonnées, notes, ordre des lignes, espaces — doit rester inchangé pour éviter des différences parasites.
     7. Compare l'instantané « avant » à l'état actuel pour calculer trois listes destinées au rapport d'achèvement :
        - **Newly passing** (nouvellement validés) : éléments passés de non coché à coché.
        - **Regressions** (régressions) : éléments passés de coché à non coché.
        - **Still unchecked** (toujours non cochés) : éléments qui restent non cochés.
     8. Enregistre les totaux avant/après sous la forme éléments cochés/total (p. ex. « 12/16 → 15/16 éléments validés »).

Règles de comportement :

- Si aucune ambiguïté significative n'est trouvée (ou si toutes les questions potentielles seraient à faible impact), réponds : « Aucune ambiguïté critique ne justifie une clarification formelle. » et suggère de poursuivre.
- Si le fichier de spec est absent, demande à l'utilisateur de lancer d'abord `/speckit-specify` (ne crée pas de nouvelle spec ici).
- Ne dépasse jamais 5 questions posées au total (les relances de clarification pour une même question ne comptent pas comme de nouvelles questions).
- Évite les questions spéculatives sur la pile technique, sauf si leur absence bloque la clarté fonctionnelle.
- Respecte les signaux d'arrêt anticipé de l'utilisateur (« stop », « terminé », « continuer »).
- Si aucune question n'est posée parce que la couverture est complète, produis un résumé de couverture compact (toutes les catégories Clear) puis suggère d'avancer.
- Si le quota est atteint alors qu'il reste des catégories à fort impact non résolues, signale-les explicitement sous Deferred avec la justification.

Contexte pour la priorisation : $ARGUMENTS

## Hooks obligatoires après l'exécution

**Tu DOIS terminer cette section avant de rendre compte de l'achèvement à l'utilisateur.**

Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il n'existe pas, ou si aucun hook n'est enregistré sous `hooks.after_clarify`, passe directement au rapport d'achèvement.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.after_clarify`.
- Si le YAML ne peut pas être analysé ou est invalide, ne l'ignore pas en silence : dis à l'utilisateur que `.specify/extensions.yml` n'a pas pu être lu (avec l'erreur de l'analyseur) et qu'aucun hook n'a été vérifié, y compris les hooks obligatoires (`optional: false`) qui y sont enregistrés, puis passe au rapport d'achèvement.
- Écarte les hooks dont `enabled` vaut explicitement `false`. Un hook sans champ `enabled` est considéré comme activé par défaut.
- Pour chaque hook restant, ne tente **pas** d'interpréter ni d'évaluer les expressions `condition` :
  - si le hook n'a pas de champ `condition`, ou s'il est nul/vide, considère le hook comme exécutable ;
  - si le hook définit une `condition` non vide, ignore le hook et laisse l'évaluation de la condition à l'implémentation de HookExecutor.
- Pour construire l'appel d'une commande à partir du nom de commande d'un hook, remplace les points (`.`) par des tirets (`-`). Par exemple, `speckit.git.commit` → `/speckit-git-commit`.
- Pour chaque hook exécutable, produis la sortie suivante selon son indicateur `optional` :
  - **Hook obligatoire** (`optional: false`) — **tu DOIS émettre `EXECUTE_COMMAND:` pour chaque hook obligatoire** :
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Lance-le comme tu lancerais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, p. ex. un agent en mode skills l'exécute avec `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc ne suffit pas à exécuter le hook.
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

Rends compte de l'achèvement (une fois la boucle de questions terminée ou interrompue) :
- Nombre de questions posées et répondues.
- Chemin de la spec mise à jour.
- Sections modifiées (liste des noms).
- État de la checklist de qualité de la spec (si `FEATURE_DIR/checklists/requirements.md` a été revalidée) : indique les totaux avant/après (p. ex. « Checklist de qualité de la spec : 12/16 → 15/16 éléments validés ») et liste les éléments dont l'état a changé — à la fois les nouvellement cochés (non coché → coché) et les régressions (coché → non coché). Si des éléments restent non cochés, liste-les comme points nécessitant de l'attention.
- Tableau récapitulatif de couverture listant chaque catégorie de la taxonomie avec son statut : Resolved (résolu : était Partial/Missing et traité), Deferred (reporté : dépasse le quota de questions, ou l'élément restant porte spécifiquement sur la méthode d'implémentation, la comparaison de piles techniques ou le découpage en tâches), Clear (clair : déjà suffisant), Outstanding (en suspens : toujours Partial/Missing mais à faible impact).
- S'il reste des éléments Outstanding ou Deferred, recommande de passer à `/speckit-plan` ou de relancer `/speckit-clarify` plus tard, après le plan.
- Prochaine commande suggérée.

## Critères d'achèvement

- [ ] Ambiguïtés de la spec identifiées et clarifications intégrées dans le fichier de spec
- [ ] Checklist de qualité de la spec revalidée par rapport à la spec mise à jour (si `FEATURE_DIR/checklists/requirements.md` existe)
- [ ] Hooks d'extension lancés ou ignorés selon les règles de la section « Hooks obligatoires après l'exécution » ci-dessus
- [ ] Achèvement signalé à l'utilisateur avec les questions répondues, les sections modifiées, l'état de la checklist et le résumé de couverture
