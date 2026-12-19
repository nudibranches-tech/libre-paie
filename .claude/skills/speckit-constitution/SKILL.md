---
name: "speckit-constitution"
description: "Créer ou mettre à jour la constitution du projet à partir de principes fournis ou saisis de façon interactive."
argument-hint: "Principes ou valeurs pour la constitution du projet"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/constitution.md"
  version: "1.5.1.dev0"
user-invocable: true
disable-model-invocation: false
---


## Entrée utilisateur

```text
$ARGUMENTS
```

Tu **DOIS** prendre en compte l'entrée utilisateur avant de continuer (si elle n'est pas vide).

## Garde-fou de périmètre

Le travail propre à cette commande se limite à la mise à jour de la constitution du projet elle-même.
Les modèles et commandes dépendants lisent la constitution à l'exécution et ne sont pas modifiés ici.

- Classer chaque partie de l'entrée utilisateur comme contenu de constitution ou comme intention
  distincte, hors gouvernance.
- Si l'entrée comprend des demandes d'implémentation de fonctionnalité, de génération de code, de
  refactorisation, de construction ou de déploiement, tu **NE DOIS PAS** les exécuter. Extrais-les
  comme intentions différées.
- Tu **NE DOIS PAS** créer, modifier ou supprimer des fichiers source d'application, des routes
  de fonctionnalité, des composants, des tests, des fichiers de déploiement ou tout autre artefact
  étranger au processus de la constitution.
- S'il n'est pas clair qu'une instruction relève du contenu de la constitution, demande des
  précisions avant de modifier quoi que ce soit.
- Une fois la mise à jour de la constitution terminée, inclus une section `Next Actions` pour chaque
  intention différée. Indique l'intention d'origine et suggère la commande Spec Kit de suite
  appropriée, par exemple `/speckit-specify`, sans l'invoquer.
- S'il n'y a aucune intention hors gouvernance, omets la section `Next Actions`.

## Vérifications préalables

**Vérifier les hooks d'extension (avant la mise à jour de la constitution)** :
- Vérifier si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, le lire et chercher les entrées sous la clé `hooks.before_constitution`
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

Tu mets à jour la constitution du projet dans `.specify/memory/constitution.md`. Le gabarit actif
de la constitution est résolu à l'exécution depuis `constitution-template` via la pile de résolution
des préréglages/modèles de Spec Kit.

**Attention — constitution écrite à la main** : dans le projet libre-paie, `.specify/memory/constitution.md`
est rédigée à la main par les mainteneurs du projet. Elle fait foi. Ne l'écrase jamais aveuglément :
charge-la d'abord, conserve tout ce qui reste applicable (principes, formulations, dates, version),
n'applique que les modifications demandées, et signale clairement à l'utilisateur ce qui change
avant d'écrire.

Suis ce déroulement :

1. Exécuter `.specify/scripts/bash/resolve-template.sh constitution-template --json` depuis la racine du dépôt et analyser `TEMPLATE_CONTENT` comme le gabarit actif.
   - Le résolveur partagé applique les surcharges du projet, les couches de préréglages composables et les couches d'extension
     avant le repli sur le gabarit de base. Il DOIT réussir avant de continuer.
   - En cas d'échec, s'arrêter et signaler l'erreur de résolution ; ne pas continuer avec une seule
     couche de gabarit contributrice.
   - Si `.specify/memory/constitution.md` existe, le charger comme source des valeurs et amendements
     propres au projet en vigueur. Conserver les informations toujours applicables lors de
     l'application du nouveau gabarit résolu.
   - S'il n'existe pas, utiliser le gabarit résolu comme document initial.
   - Ne rien réécrire dans une couche de gabarit versionnée.
   - Identifier chaque jeton de substitution de la forme `[ALL_CAPS_IDENTIFIER]`.
   **IMPORTANT** : l'utilisateur peut demander moins ou plus de principes que le gabarit n'en prévoit. Si un nombre est précisé, le respecter, en suivant le gabarit général. Tu mettras le document à jour en conséquence.

2. Collecter/déduire les valeurs des jetons de substitution :
   - Si l'entrée utilisateur (conversation) fournit une valeur, l'utiliser.
   - Sinon, la déduire du contexte existant du dépôt (README, documentation, versions antérieures de la constitution si intégrées).
   - Pour les dates de gouvernance : `RATIFICATION_DATE` est la date d'adoption initiale (si inconnue, demander ou marquer TODO), `LAST_AMENDED_DATE` est la date du jour si des modifications sont faites, sinon conserver la précédente.
   - `CONSTITUTION_VERSION` doit être incrémentée selon les règles du versionnement sémantique :
     - MAJEURE : suppressions ou redéfinitions de gouvernance/principes incompatibles avec l'existant.
     - MINEURE : nouveau principe/nouvelle section ajouté(e) ou consignes sensiblement étoffées.
     - CORRECTIF : clarifications, reformulations, corrections de coquilles, affinements non sémantiques.
   - Si le type d'incrément est ambigu, exposer le raisonnement avant de finaliser.

3. Rédiger le contenu mis à jour de la constitution en utilisant le gabarit résolu comme structure obligatoire :
   - Remplacer chaque jeton par un texte concret (aucun jeton entre crochets ne doit subsister, sauf emplacements de gabarit volontairement conservés parce que le projet a choisi de ne pas les définir encore — justifier explicitement chacun).
   - Préserver la hiérarchie des titres ; les commentaires peuvent être supprimés une fois remplacés, sauf s'ils apportent encore des consignes utiles.
   - Veiller à ce que chaque section de principe comporte : une ligne de nom concise, un paragraphe (ou une liste à puces) énonçant les règles non négociables, et une justification explicite si elle n'est pas évidente.
   - Veiller à ce que la section Gouvernance énonce la procédure d'amendement, la politique de versionnement et les attentes de revue de conformité.

4. Produire un rapport d'impact de synchronisation (Sync Impact Report) sous forme de commentaire HTML en tête du fichier de constitution après mise à jour.
   Ce rapport est un support temporaire destiné à la relecture humaine de l'amendement, et non
   du contenu de gouvernance ; il est censé être retiré avant que le fichier de constitution amendé soit commité.
   - Changement de version : ancienne → nouvelle
   - Liste des principes modifiés (ancien titre → nouveau titre en cas de renommage)
   - Sections ajoutées
   - Sections supprimées
   - Tâches TODO de suivi, le cas échéant (jetons volontairement différés).

5. Validation avant la sortie finale :
   - Aucun jeton entre crochets non expliqué ne subsiste.
   - La ligne de version correspond au rapport.
   - Les dates sont au format ISO AAAA-MM-JJ (YYYY-MM-DD).
   - Les principes sont déclaratifs, testables et exempts de langage vague (« devrait » → remplacer par MUST/SHOULD avec justification lorsque c'est approprié).

6. Écrire la constitution complétée dans `.specify/memory/constitution.md` (écrasement), après avoir vérifié qu'aucun contenu écrit à la main et toujours applicable n'est perdu.

7. Produire un résumé final à l'attention de l'utilisateur avec :
   - La nouvelle version et la justification de l'incrément.
   - Les jetons TODO ou éléments différés nécessitant un suivi manuel.
   - Un message de commit suggéré (p. ex. `docs: amend constitution to vX.Y.Z (principle additions + governance update)`).
   - Une section `Next Actions` pour toute intention différée hors gouvernance.

Exigences de format et de style :

- Utiliser les titres Markdown exactement comme dans le gabarit (ne pas rétrograder/promouvoir les niveaux).
- Couper les longues lignes de justification pour garder la lisibilité (<100 caractères idéalement) sans l'imposer au prix de coupures maladroites.
- Conserver une seule ligne vide entre les sections.
- Éviter les espaces en fin de ligne.

Si l'utilisateur fournit des mises à jour partielles (p. ex. la révision d'un seul principe), effectuer tout de même les étapes de validation et de décision de version.

Si une information critique manque (p. ex. date de ratification réellement inconnue), insérer `TODO(<FIELD_NAME>): explication` et l'inclure dans le rapport d'impact de synchronisation sous les éléments différés.

Écrire uniquement `.specify/memory/constitution.md` ; ne pas créer ni modifier les fichiers sources de gabarit.

## Vérifications postérieures

**Vérifier les hooks d'extension (après la mise à jour de la constitution)** :
Vérifier si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, le lire et chercher les entrées sous la clé `hooks.after_constitution`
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
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Exécute-le comme tu exécuterais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, par ex. un agent en mode skills l'exécute comme `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc seul n'exécute pas le hook.
- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, ignorer en silence
