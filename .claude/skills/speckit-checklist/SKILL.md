---
name: "speckit-checklist"
description: "Génère une checklist personnalisée pour la fonctionnalité en cours, à partir des besoins de l'utilisateur."
argument-hint: "Domaine ou axe de la checklist"
compatibility: "Requires spec-kit project structure with .specify/ directory"
metadata:
  author: "github-spec-kit"
  source: "templates/commands/checklist.md"
  version: "1.5.1.dev0"
user-invocable: true
disable-model-invocation: false
---


## Objet de la checklist : « tests unitaires pour le français »

**CONCEPT ESSENTIEL** : les checklists sont des **TESTS UNITAIRES DE LA RÉDACTION DES EXIGENCES** — elles valident la qualité, la clarté et l'exhaustivité des exigences dans un domaine donné.

**PAS pour vérifier ou tester** :

- ❌ PAS « Vérifier que le bouton réagit correctement au clic »
- ❌ PAS « Tester que la gestion des erreurs fonctionne »
- ❌ PAS « Confirmer que l'API renvoie 200 »
- ❌ PAS vérifier si le code ou l'implémentation correspond à la spec

**POUR valider la qualité des exigences** :

- ✅ « Les exigences de hiérarchie visuelle sont-elles définies pour tous les types de cartes ? » (exhaustivité)
- ✅ « « Affichage proéminent » est-il quantifié avec des tailles/positions précises ? » (clarté)
- ✅ « Les exigences sur l'état de survol sont-elles cohérentes pour tous les éléments interactifs ? » (cohérence)
- ✅ « Les exigences d'accessibilité sont-elles définies pour la navigation au clavier ? » (couverture)
- ✅ « La spec définit-elle ce qui se passe quand l'image du logo ne se charge pas ? » (cas limites)

**Métaphore** : si ta spec est du code écrit en langage naturel, la checklist est sa suite de tests unitaires. Tu testes si les exigences sont bien rédigées, complètes, non ambiguës et prêtes pour l'implémentation — PAS si l'implémentation fonctionne.

**Propriété et cycle de vie des cases à cocher** :

- Les checklists personnalisées générées par cette commande sont des artefacts de revue de la qualité des exigences, appartenant au relecteur.
- `[x]` signifie que le relecteur a jugé le critère de qualité des exigences satisfait.
- `[x]` ne signifie PAS que le travail d'implémentation est terminé.
- Cette commande génère ou ajoute des éléments de checklist ; elle NE DOIT PAS cocher `[x]` les éléments générés.
- Un agent ne peut aider à évaluer les éléments que si le relecteur le demande explicitement.
- `checklists/requirements.md` est une checklist intégrée distincte, sur la qualité de la spec, maintenue par `/speckit-specify` et `/speckit-clarify` ; cette exception ne s'applique pas aux checklists personnalisées générées ici.

## Saisie de l'utilisateur

```text
$ARGUMENTS
```

Tu **DOIS** prendre en compte la saisie de l'utilisateur avant de continuer (si elle n'est pas vide).

## Vérifications préalables

**Vérifier les hooks d'extension (avant la génération de la checklist)** :
- Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.before_checklist`.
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

    Wait for the result of the hook command before proceeding to the Execution Steps.
    ```
    Après avoir émis le bloc ci-dessus, tu DOIS réellement invoquer le hook et attendre sa fin avant de continuer. Lance-le comme tu lancerais toi-même la commande dans cet agent/cette session (l'invocation peut différer de l'identifiant littéral `{command}` indiqué ci-dessus, p. ex. un agent en mode skills l'exécute avec `/skill:speckit-...` ou `$speckit-...`). Émettre le bloc ne suffit pas à exécuter le hook.
- Si aucun hook n'est enregistré ou si `.specify/extensions.yml` n'existe pas, passe en silence.

## Étapes d'exécution

1. **Mise en place** : exécute `.specify/scripts/bash/check-prerequisites.sh --json --require-spec --template checklist-template` depuis la racine du dépôt et analyse le JSON pour obtenir FEATURE_DIR, la liste AVAILABLE_DOCS et TEMPLATE_CONTENT.
   - Tous les chemins de fichiers doivent être absolus.
   - Pour les apostrophes simples dans les arguments, comme « I'm Groot », utilise la syntaxe d'échappement : p. ex. 'I'\''m Groot' (ou les guillemets doubles si possible : "I'm Groot").

2. **SI ELLE EXISTE** : charge `.specify/memory/constitution.md` pour les principes du projet et les contraintes de gouvernance.

3. **Clarifier l'intention (dynamique)** : dérive jusqu'à TROIS questions de clarification contextuelles initiales (pas de catalogue préétabli). Elles DOIVENT :
   - être générées à partir de la formulation de l'utilisateur + des signaux extraits de la spec/du plan/des tâches ;
   - ne porter que sur des informations qui changent matériellement le contenu de la checklist ;
   - être écartées individuellement si `$ARGUMENTS` les rend déjà non ambiguës ;
   - privilégier la précision à l'étendue.

   Algorithme de génération :
   1. Extraire les signaux : mots-clés de domaine de la fonctionnalité (p. ex. auth, latence, UX, API), indicateurs de risque (« critique », « doit », « conformité »), indices sur les parties prenantes (« QA », « revue », « équipe sécurité ») et livrables explicites (« a11y », « rollback », « contrats »).
   2. Regrouper les signaux en axes candidats (4 au maximum), classés par pertinence.
   3. Identifier le public et le moment probables (auteur, relecteur, QA, livraison) s'ils ne sont pas explicites.
   4. Détecter les dimensions manquantes : étendue du périmètre, profondeur/rigueur, accent sur le risque, bornes d'exclusion, critères d'acceptation mesurables.
   5. Formuler les questions parmi ces archétypes :
      - Affinement du périmètre (p. ex. « Faut-il inclure les points d'intégration avec X et Y ou rester limité à la justesse du module local ? »)
      - Priorisation des risques (p. ex. « Lesquels de ces domaines de risque doivent recevoir des contrôles bloquants obligatoires ? »)
      - Calibrage de la profondeur (p. ex. « S'agit-il d'une liste de vérification légère avant commit ou d'une barrière formelle de livraison ? »)
      - Cadrage du public (p. ex. « Sera-t-elle utilisée par l'auteur seul ou par les pairs pendant la revue de PR ? »)
      - Exclusion de bornes (p. ex. « Faut-il exclure explicitement les éléments d'optimisation de performance pour ce tour ? »)
      - Lacune de classe de scénario (p. ex. « Aucun flux de reprise détecté — les chemins de rollback / d'échec partiel sont-ils dans le périmètre ? »)

   Règles de formulation des questions :
   - Si tu présentes des options, génère un tableau compact avec les colonnes : Option | Candidat | Pourquoi c'est important
   - Limite-toi à A–E options au maximum ; omets le tableau si une réponse libre est plus claire
   - Ne demande jamais à l'utilisateur de reformuler ce qu'il a déjà dit
   - Évite les catégories spéculatives (pas d'invention). En cas d'incertitude, demande explicitement : « Confirmer si X relève du périmètre. »

   Valeurs par défaut quand l'interaction est impossible :
   - Profondeur : Standard
   - Public : relecteur (PR) si lié au code ; auteur sinon
   - Axe : les 2 premiers groupes de pertinence

   Produis les questions (étiquettes Q1/Q2/Q3). Après les réponses : si au moins 2 classes de scénarios (Alternatif / Exception / Reprise / domaine non fonctionnel) restent floues, tu PEUX poser jusqu'à DEUX questions de suivi ciblées de plus (Q4/Q5), avec une justification d'une ligne chacune (p. ex. « Risque de chemin de reprise non résolu »). Ne dépasse pas cinq questions au total. Saute l'escalade si l'utilisateur refuse explicitement d'en dire plus.

4. **Comprendre la demande de l'utilisateur** : combine `$ARGUMENTS` + les réponses de clarification :
   - Dérive le thème de la checklist (p. ex. sécurité, revue, déploiement, ux)
   - Consolide les éléments indispensables mentionnés explicitement par l'utilisateur
   - Associe les axes retenus à l'ossature des catégories
   - Infère tout contexte manquant à partir de la spec/du plan/des tâches (sans rien inventer)

5. **Charger le contexte de la fonctionnalité** : lis depuis FEATURE_DIR :
   - spec.md : exigences et périmètre de la fonctionnalité
   - plan.md : détails techniques, dépendances
   - tasks.md (s'il existe) : tâches d'implémentation

   **Stratégie de chargement du contexte** :
   - Ne charge que les parties nécessaires, pertinentes pour les axes actifs (évite de déverser des fichiers entiers)
   - Préfère résumer les longues sections en puces concises de scénarios/exigences
   - Utilise la divulgation progressive : n'ajoute une lecture complémentaire que si des lacunes sont détectées
   - Si les documents sources sont volumineux, génère des éléments de synthèse intermédiaires au lieu d'intégrer le texte brut

6. **Générer la checklist** — utilise TEMPLATE_CONTENT comme modèle de structure et crée des « tests unitaires pour les exigences » :
   - Crée le répertoire `FEATURE_DIR/checklists/` s'il n'existe pas
   - Génère un nom de fichier de checklist unique :
     - Utilise un nom court et descriptif fondé sur le domaine (p. ex. `ux.md`, `api.md`, `security.md`)
     - Format : `[domaine].md`
   - Comportement selon l'état du fichier :
     - Si le fichier n'existe PAS : crée-le et numérote les éléments à partir de CHK001
     - Si le fichier existe : ajoute les nouveaux éléments à la suite, en poursuivant depuis le dernier identifiant CHK (p. ex. si le dernier élément est CHK015, les nouveaux commencent à CHK016)
   - Ne supprime ni ne remplace jamais le contenu existant d'une checklist — conserve-le toujours et ajoute à la suite
   - Laisse chaque nouvel élément généré non coché (`[ ]`) ; l'état des cases appartient au relecteur

   **PRINCIPE FONDAMENTAL — tester les exigences, pas l'implémentation** :
   Chaque élément de checklist DOIT évaluer les EXIGENCES ELLES-MÊMES sur :
   - **Exhaustivité (Completeness)** : toutes les exigences nécessaires sont-elles présentes ?
   - **Clarté (Clarity)** : les exigences sont-elles non ambiguës et précises ?
   - **Cohérence (Consistency)** : les exigences s'accordent-elles entre elles ?
   - **Mesurabilité (Measurability)** : les exigences peuvent-elles être vérifiées objectivement ?
   - **Couverture (Coverage)** : tous les scénarios/cas limites sont-ils traités ?

   **Structure des catégories** — regroupe les éléments par dimensions de qualité des exigences :
   - **Requirement Completeness** (Toutes les exigences nécessaires sont-elles documentées ?)
   - **Requirement Clarity** (Les exigences sont-elles précises et non ambiguës ?)
   - **Requirement Consistency** (Les exigences s'accordent-elles sans conflit ?)
   - **Acceptance Criteria Quality** (Les critères de succès sont-ils mesurables ?)
   - **Scenario Coverage** (Tous les flux/cas sont-ils traités ?)
   - **Edge Case Coverage** (Les conditions aux limites sont-elles définies ?)
   - **Non-Functional Requirements** (Performance, sécurité, accessibilité, etc. — sont-elles spécifiées ?)
   - **Dependencies & Assumptions** (Sont-elles documentées et validées ?)
   - **Ambiguities & Conflicts** (Qu'est-ce qui demande une clarification ?)

   **COMMENT RÉDIGER LES ÉLÉMENTS — « tests unitaires pour le français »** :

   ❌ **FAUX** (test de l'implémentation) :
   - « Vérifier que la page d'accueil affiche 3 cartes d'épisode »
   - « Tester que les états de survol fonctionnent sur ordinateur »
   - « Confirmer que le clic sur le logo ramène à l'accueil »

   ✅ **CORRECT** (test de la qualité des exigences) :
   - « Le nombre exact et la disposition des épisodes mis en avant sont-ils spécifiés ? » [Completeness]
   - « « Affichage proéminent » est-il quantifié avec des tailles/positions précises ? » [Clarity]
   - « Les exigences sur l'état de survol sont-elles cohérentes pour tous les éléments interactifs ? » [Consistency]
   - « Les exigences de navigation au clavier sont-elles définies pour toute l'interface interactive ? » [Coverage]
   - « Le comportement de repli est-il spécifié quand l'image du logo ne se charge pas ? » [Edge Cases]
   - « Les états de chargement sont-ils définis pour les données d'épisodes asynchrones ? » [Completeness]
   - « La spec définit-elle la hiérarchie visuelle entre éléments d'interface concurrents ? » [Clarity]

   **STRUCTURE D'UN ÉLÉMENT** :
   Chaque élément suit ce schéma :
   - Forme de question portant sur la qualité d'une exigence
   - Centré sur ce qui est ÉCRIT (ou non écrit) dans la spec/le plan
   - Inclure la dimension de qualité entre crochets [Completeness/Clarity/Consistency/etc.]
   - Référencer la section de la spec `[Spec §X.Y]` quand on vérifie des exigences existantes
   - Utiliser le marqueur `[Gap]` quand on cherche des exigences manquantes

   **EXEMPLES PAR DIMENSION DE QUALITÉ** :

   Exhaustivité :
   - « Les exigences de gestion d'erreur sont-elles définies pour tous les modes d'échec de l'API ? [Gap] »
   - « Les exigences d'accessibilité sont-elles spécifiées pour tous les éléments interactifs ? [Completeness] »
   - « Les exigences de points de rupture mobiles sont-elles définies pour les mises en page adaptatives ? [Gap] »

   Clarté :
   - « « Chargement rapide » est-il quantifié avec des seuils de durée précis ? [Clarity, Spec §NFR-2] »
   - « Les critères de sélection des « épisodes associés » sont-ils définis explicitement ? [Clarity, Spec §FR-5] »
   - « « Proéminent » est-il défini par des propriétés visuelles mesurables ? [Ambiguity, Spec §FR-4] »

   Cohérence :
   - « Les exigences de navigation sont-elles alignées sur toutes les pages ? [Consistency, Spec §FR-10] »
   - « Les exigences du composant carte sont-elles cohérentes entre la page d'accueil et la page de détail ? [Consistency] »

   Couverture :
   - « Des exigences sont-elles définies pour les scénarios d'état vide (aucun épisode) ? [Coverage, Edge Case] »
   - « Les scénarios d'interaction simultanée d'utilisateurs sont-ils traités ? [Coverage, Gap] »
   - « Des exigences sont-elles spécifiées pour les échecs de chargement partiel des données ? [Coverage, Exception Flow] »

   Mesurabilité :
   - « Les exigences de hiérarchie visuelle sont-elles mesurables/testables ? [Acceptance Criteria, Spec §FR-1] »
   - « Le « poids visuel équilibré » peut-il être vérifié objectivement ? [Measurability, Spec §FR-2] »

   **Classification et couverture des scénarios** (accent sur la qualité des exigences) :
   - Vérifie si des exigences existent pour : scénarios Primary, Alternate, Exception/Error, Recovery, Non-Functional
   - Pour chaque classe de scénario, demande : « Les exigences de [type de scénario] sont-elles complètes, claires et cohérentes ? »
   - Si une classe de scénario manque : « Les exigences de [type de scénario] sont-elles volontairement exclues ou manquantes ? [Gap] »
   - Inclus la résilience/le rollback quand il y a mutation d'état : « Des exigences de rollback sont-elles définies pour les échecs de migration ? [Gap] »

   **Exigences de traçabilité** :
   - MINIMUM : ≥ 80 % des éléments DOIVENT comporter au moins une référence de traçabilité
   - Chaque élément doit référencer : la section de la spec `[Spec §X.Y]`, ou utiliser les marqueurs : `[Gap]`, `[Ambiguity]`, `[Conflict]`, `[Assumption]`
   - S'il n'existe pas de système d'identifiants : « Un schéma d'identifiants pour les exigences et les critères d'acceptation est-il établi ? [Traceability] »

   **Faire émerger et résoudre les problèmes** (problèmes de qualité des exigences) :
   Pose des questions sur les exigences elles-mêmes :
   - Ambiguïtés : « Le terme « rapide » est-il quantifié par des métriques précises ? [Ambiguity, Spec §NFR-1] »
   - Conflits : « Les exigences de navigation sont-elles en conflit entre §FR-10 et §FR-10a ? [Conflict] »
   - Hypothèses : « L'hypothèse d'une « API de podcast toujours disponible » est-elle validée ? [Assumption] »
   - Dépendances : « Les exigences relatives à l'API de podcast externe sont-elles documentées ? [Dependency, Gap] »
   - Définitions manquantes : « La « hiérarchie visuelle » est-elle définie par des critères mesurables ? [Gap] »

   **Consolidation du contenu** :
   - Plafond souple : si les éléments candidats bruts dépassent 40, priorise par risque/impact
   - Fusionne les quasi-doublons qui vérifient le même aspect d'une exigence
   - S'il y a plus de 5 cas limites à faible impact, crée un seul élément : « Les cas limites X, Y, Z sont-ils traités dans les exigences ? [Coverage] »

   **🚫 ABSOLUMENT INTERDIT** — cela en ferait un test d'implémentation, pas un test d'exigences :
   - ❌ Tout élément commençant par « Vérifier », « Tester », « Confirmer », « Contrôler » + un comportement d'implémentation
   - ❌ Les références à l'exécution de code, aux actions de l'utilisateur, au comportement du système
   - ❌ « S'affiche correctement », « fonctionne bien », « se comporte comme prévu »
   - ❌ « Cliquer », « naviguer », « afficher (render) », « charger », « exécuter »
   - ❌ Cas de test, plans de test, procédures de QA
   - ❌ Détails d'implémentation (frameworks, API, algorithmes)

   **✅ FORMULATIONS REQUISES** — elles testent la qualité des exigences :
   - ✅ « Les exigences de [type d'exigence] sont-elles définies/spécifiées/documentées pour [scénario] ? »
   - ✅ « [Terme vague] est-il quantifié/clarifié avec des critères précis ? »
   - ✅ « Les exigences sont-elles cohérentes entre [section A] et [section B] ? »
   - ✅ « [Exigence] peut-elle être mesurée/vérifiée objectivement ? »
   - ✅ « Les [cas limites/scénarios] sont-ils traités dans les exigences ? »
   - ✅ « La spec définit-elle [aspect manquant] ? »

7. **Référence de structure** : génère la checklist en suivant le modèle canonique de `.specify/templates/checklist-template.md` pour le titre, la section méta, les titres de catégories, la note de propriété, la section de notes et le format des identifiants. Si le modèle n'est pas disponible, utilise : un titre H1, des lignes méta objectif/création, une note de propriété expliquant que `[x]` signifie l'approbation par le relecteur de la qualité des exigences, des sections de catégorie `##` contenant des lignes `- [ ] CHK### <élément d'exigence>` avec des identifiants globalement croissants à partir de CHK001, et des notes précisant que `/speckit-implement` lit l'état de la checklist mais ne modifie pas les marqueurs.

8. **Rapport** : indique le chemin complet du fichier de checklist, le nombre d'éléments, et précise si l'exécution a créé un nouveau fichier ou ajouté à un fichier existant. Résume :
   - Les axes retenus
   - Le niveau de profondeur
   - L'acteur et le moment
   - Les éléments indispensables spécifiés explicitement par l'utilisateur et intégrés

**Important** : chaque invocation de `/speckit-checklist` utilise un nom de fichier de checklist court et descriptif, et soit crée un nouveau fichier, soit ajoute à un fichier existant. Cela permet :

- plusieurs checklists de types différents (p. ex. `ux.md`, `test.md`, `security.md`) ;
- des noms de fichiers simples et mémorisables qui indiquent l'objet de la checklist ;
- une identification et une navigation faciles dans le dossier `checklists/`.

Pour éviter l'encombrement, utilise des types descriptifs et supprime les checklists obsolètes quand elles ne servent plus.

## Exemples de types de checklists et d'éléments

**Qualité des exigences UX :** `ux.md`

Exemples d'éléments (qui testent les exigences, PAS l'implémentation) :

- « Les exigences de hiérarchie visuelle sont-elles définies avec des critères mesurables ? [Clarity, Spec §FR-1] »
- « Le nombre et le positionnement des éléments d'interface sont-ils spécifiés explicitement ? [Completeness, Spec §FR-1] »
- « Les exigences d'état d'interaction (survol, focus, actif) sont-elles définies de façon cohérente ? [Consistency] »
- « Les exigences d'accessibilité sont-elles spécifiées pour tous les éléments interactifs ? [Coverage, Gap] »
- « Le comportement de repli est-il défini quand les images ne se chargent pas ? [Edge Case, Gap] »
- « L'« affichage proéminent » peut-il être mesuré objectivement ? [Measurability, Spec §FR-4] »

**Qualité des exigences d'API :** `api.md`

Exemples d'éléments :

- « Les formats de réponse d'erreur sont-ils spécifiés pour tous les scénarios d'échec ? [Completeness] »
- « Les exigences de limitation de débit sont-elles quantifiées avec des seuils précis ? [Clarity] »
- « Les exigences d'authentification sont-elles cohérentes sur tous les points d'accès ? [Consistency] »
- « Les exigences de nouvelle tentative/de délai d'attente sont-elles définies pour les dépendances externes ? [Coverage, Gap] »
- « La stratégie de versionnage est-elle documentée dans les exigences ? [Gap] »

**Qualité des exigences de performance :** `performance.md`

Exemples d'éléments :

- « Les exigences de performance sont-elles quantifiées avec des métriques précises ? [Clarity] »
- « Des objectifs de performance sont-ils définis pour tous les parcours utilisateur critiques ? [Coverage] »
- « Les exigences de performance sous différentes conditions de charge sont-elles spécifiées ? [Completeness] »
- « Les exigences de performance peuvent-elles être mesurées objectivement ? [Measurability] »
- « Des exigences de dégradation sont-elles définies pour les scénarios de forte charge ? [Edge Case, Gap] »

**Qualité des exigences de sécurité :** `security.md`

Exemples d'éléments :

- « Les exigences d'authentification sont-elles spécifiées pour toutes les ressources protégées ? [Coverage] »
- « Les exigences de protection des données sont-elles définies pour les informations sensibles ? [Completeness] »
- « Le modèle de menaces est-il documenté et les exigences y sont-elles alignées ? [Traceability] »
- « Les exigences de sécurité sont-elles cohérentes avec les obligations de conformité ? [Consistency] »
- « Des exigences de réponse aux défaillances/violations de sécurité sont-elles définies ? [Gap, Exception Flow] »

## Contre-exemples : ce qu'il ne faut PAS faire

**❌ FAUX — ces éléments testent l'implémentation, pas les exigences :**

```markdown
- [ ] CHK001 - Vérifier que la page d'accueil affiche 3 cartes d'épisode [Spec §FR-001]
- [ ] CHK002 - Tester que les états de survol fonctionnent correctement sur ordinateur [Spec §FR-003]
- [ ] CHK003 - Confirmer que le clic sur le logo ramène à la page d'accueil [Spec §FR-010]
- [ ] CHK004 - Contrôler que la section des épisodes associés montre 3 à 5 éléments [Spec §FR-005]
```

**✅ CORRECT — ces éléments testent la qualité des exigences :**

```markdown
- [ ] CHK001 - Le nombre et la disposition des épisodes mis en avant sont-ils spécifiés explicitement ? [Completeness, Spec §FR-001]
- [ ] CHK002 - Les exigences sur l'état de survol sont-elles définies de façon cohérente pour tous les éléments interactifs ? [Consistency, Spec §FR-003]
- [ ] CHK003 - Les exigences de navigation sont-elles claires pour tous les éléments de marque cliquables ? [Clarity, Spec §FR-010]
- [ ] CHK004 - Les critères de sélection des épisodes associés sont-ils documentés ? [Gap, Spec §FR-005]
- [ ] CHK005 - Les exigences d'état de chargement sont-elles définies pour les données d'épisodes asynchrones ? [Gap]
- [ ] CHK006 - Les exigences de « hiérarchie visuelle » peuvent-elles être mesurées objectivement ? [Measurability, Spec §FR-001]
```

**Différences clés :**

- Faux : teste si le système fonctionne correctement
- Correct : teste si les exigences sont correctement rédigées
- Faux : vérification d'un comportement
- Correct : validation de la qualité des exigences
- Faux : « Est-ce que ça fait X ? »
- Correct : « X est-il clairement spécifié ? »

## Vérifications postérieures à l'exécution

**Vérifier les hooks d'extension (après la génération de la checklist)** :
Vérifie si `.specify/extensions.yml` existe à la racine du projet.
- S'il existe, lis-le et cherche les entrées sous la clé `hooks.after_checklist`.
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
