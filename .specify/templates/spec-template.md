# Spécification de fonctionnalité : [NOM DE LA FONCTIONNALITÉ]

**Branche** : `[<type>/<issue>-<slug>]` | **Dossier** : `specs/[NNN-slug]/`

**Créée le** : [DATE]

**Statut** : Brouillon

**Issue** : [#N]

**Entrée** : description fournie : « $ARGUMENTS »

## Scénarios utilisateur et tests *(obligatoire)*

<!--
  IMPORTANT : les histoires utilisateur doivent être PRIORISÉES, par ordre d'importance.
  Chaque histoire doit être TESTABLE INDÉPENDAMMENT : si une seule est livrée,
  elle doit déjà constituer un produit minimal viable qui apporte de la valeur.

  Attribue une priorité (P1, P2, P3…) à chaque histoire, P1 étant la plus critique.
  Chaque histoire est une tranche autonome : développable, testable, déployable
  et démontrable indépendamment.
-->

### Histoire 1 - [Titre court] (Priorité : P1)

[Décris ce parcours utilisateur en langage courant]

**Pourquoi cette priorité** : [valeur apportée et raison du niveau de priorité]

**Test indépendant** : [comment la tester seule, ex. « testable entièrement par [action précise] et apporte [valeur précise] »]

**Scénarios d'acceptation** :

1. **Étant donné** [état initial], **quand** [action], **alors** [résultat attendu]
2. **Étant donné** [état initial], **quand** [action], **alors** [résultat attendu]

---

### Histoire 2 - [Titre court] (Priorité : P2)

[Décris ce parcours utilisateur en langage courant]

**Pourquoi cette priorité** : [valeur apportée et raison du niveau de priorité]

**Test indépendant** : [comment la tester seule]

**Scénarios d'acceptation** :

1. **Étant donné** [état initial], **quand** [action], **alors** [résultat attendu]

---

### Histoire 3 - [Titre court] (Priorité : P3)

[Décris ce parcours utilisateur en langage courant]

**Pourquoi cette priorité** : [valeur apportée et raison du niveau de priorité]

**Test indépendant** : [comment la tester seule]

**Scénarios d'acceptation** :

1. **Étant donné** [état initial], **quand** [action], **alors** [résultat attendu]

---

[Ajoute d'autres histoires si nécessaire, chacune avec sa priorité]

### Cas limites

<!--
  ACTION REQUISE : le contenu de cette section est un exemple à remplacer
  par les vrais cas limites (ex. : entrée/sortie en cours de mois, temps partiel,
  arrondis, changement de taux en cours de période, salarié multi-employeurs).
-->

- Que se passe-t-il quand [condition limite] ?
- Comment le système gère-t-il [cas d'erreur] ? (rappel : échec fermé, jamais de valeur par défaut)

## Exigences *(obligatoire)*

<!--
  ACTION REQUISE : le contenu de cette section est un exemple à remplacer
  par les vraies exigences fonctionnelles.
-->

### Exigences fonctionnelles

- **EF-001** : le système DOIT [capacité précise, ex. « calculer la base de cotisation du mois »]
- **EF-002** : le système DOIT [capacité précise, ex. « refuser le calcul si un paramètre est absent du référentiel »]
- **EF-003** : l'utilisateur DOIT pouvoir [interaction clé]
- **EF-004** : le système DOIT [exigence de données, ex. « isoler les données par tenant »]
- **EF-005** : le système DOIT [comportement, ex. « journaliser tout événement de sécurité »]

*Exemple de marquage d'une exigence floue :*

- **EF-006** : le système DOIT appliquer [À CLARIFIER : règle non précisée, article ou source à identifier]

### Règles de droit concernées *(obligatoire dès qu'une règle, un paramètre, un calcul ou un format de déclaration est touché)*

<!--
  Pour chaque règle de paie touchée, cite la source : article du Code, de la CCN
  ou de l'avenant, rubrique BOSS ou version du cahier technique DSN, avec la date
  de consultation. Ne devine jamais le droit : une règle sans source est bloquée
  et ouvre une issue `type:question-juridique`.
  AUCUN taux, plafond, seuil ou barème en dur : tout vient du référentiel
  versionné et bitemporel (`referentiel/`).
-->

| Règle | Source (article / rubrique / version) | Date de consultation | Paramètres du référentiel |
|-------|---------------------------------------|----------------------|---------------------------|
| [règle] | [source] | [AAAA-MM-JJ] | [clés du référentiel, jamais de valeur en dur] |

### Entités clés *(si la fonctionnalité manipule des données)*

- **[Entité 1]** : [ce qu'elle représente, attributs clés sans détail d'implémentation]
- **[Entité 2]** : [ce qu'elle représente, relations avec les autres entités]

## Critères de succès *(obligatoire)*

<!--
  ACTION REQUISE : définis des critères de succès mesurables, indépendants
  de la technologie.
-->

### Résultats mesurables

- **CS-001** : [métrique mesurable, ex. « le bulletin de référence est rejoué à l'euro près »]
- **CS-002** : [métrique mesurable, ex. « un tenant ne peut lire aucune donnée d'un autre tenant (test `tenant_*` et contrôle positif) »]
- **CS-003** : [métrique d'usage, ex. « un gestionnaire saisit une demande de congé en moins de 2 minutes »]
- **CS-004** : [métrique métier]

## Revue juridique indépendante *(obligatoire dès qu'une règle, un paramètre, un calcul ou un format de déclaration est touché)*

- Une revue par un agent qui n'a pas écrit le code relit la source, refait le cas à la main et conclut `conforme`, `ambigu` ou `non conforme`.
- Un `ambigu` ouvre une issue `type:question-juridique` et bloque la règle concernée.

## Hypothèses

<!--
  ACTION REQUISE : le contenu de cette section est un exemple à remplacer
  par les hypothèses raisonnables retenues quand la description ne précisait pas un détail.
-->

- [Hypothèse sur les utilisateurs cibles, ex. « le gestionnaire de paie valide chaque bulletin avant transmission »]
- [Hypothèse sur le périmètre, ex. « la DSN événementielle est hors périmètre de cette version »]
- [Hypothèse sur les données ou l'environnement]
- [Dépendance à un composant existant]
