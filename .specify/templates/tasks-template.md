---

description: "Gabarit de liste de tâches pour l'implémentation d'une fonctionnalité"
---

# Tâches : [NOM DE LA FONCTIONNALITÉ]

**Entrée** : documents de conception de `specs/[NNN-slug]/`

**Prérequis** : plan.md (obligatoire), spec.md (obligatoire pour les histoires utilisateur), research.md, data-model.md, contracts/

**Tests** : les exemples ci-dessous incluent des tâches de test. Les tests sont FACULTATIFS sauf pour toute règle de paie : une règle sans test `regle_*` sourcé n'entre pas dans `CONFORMITE.md`.

**Organisation** : les tâches sont regroupées par histoire utilisateur pour permettre l'implémentation et le test indépendants de chacune.

**Rappels constitutionnels** : *aucun taux, plafond, seuil ou barème en dur* (tout vient du référentiel `referentiel/`) ; l'IA ne calcule jamais un montant ; aucune donnée réelle ; échec fermé. Dès qu'une règle, un paramètre, un calcul ou un format de déclaration est touché, ajoute une tâche **Revue juridique indépendante** (agent distinct de l'auteur, conclusion `conforme` / `ambigu` / `non conforme`).

## Format : `[ID] [P?] [Histoire] Description`

- **[P]** : peut s'exécuter en parallèle (fichiers différents, aucune dépendance)
- **[Histoire]** : histoire utilisateur concernée (ex. US1, US2, US3)
- Indique les chemins de fichiers exacts dans les descriptions

## Conventions de chemins

- **Projet unique** : `src/`, `tests/` à la racine du dépôt
- **Application web** : `backend/src/`, `frontend/src/`
- Les chemins ci-dessous supposent un projet unique : adapte-les à la structure de plan.md

<!--
  ============================================================================
  IMPORTANT : les tâches ci-dessous sont des EXEMPLES, donnés à titre d'illustration.

  La commande /speckit-tasks DOIT les remplacer par de vraies tâches fondées sur :
  - les histoires utilisateur de spec.md (avec leurs priorités P1, P2, P3…)
  - les exigences et le plan de plan.md
  - les entités de data-model.md
  - les points d'accès de contracts/

  Les tâches DOIVENT être organisées par histoire utilisateur pour que chacune puisse être :
  - implémentée indépendamment
  - testée indépendamment
  - livrée comme incrément de produit minimal viable

  NE CONSERVE PAS ces tâches d'exemple dans le fichier tasks.md généré.
  ============================================================================
-->

## Phase 1 : Mise en place (infrastructure partagée)

**Objectif** : initialisation du projet et structure de base

- [ ] T001 Créer la structure du projet selon le plan d'implémentation
- [ ] T002 Initialiser le projet [langage] avec les dépendances [framework]
- [ ] T003 [P] Configurer les outils de lint et de formatage (fmt, clippy `-D warnings`)

---

## Phase 2 : Fondations (prérequis bloquants)

**Objectif** : infrastructure de base qui DOIT être terminée avant TOUTE histoire utilisateur

**⚠️ CRITIQUE** : aucune histoire utilisateur ne peut commencer avant la fin de cette phase

Exemples de tâches de fondation (à adapter) :

- [ ] T004 Mettre en place le schéma de base de données et les migrations (RLS forcée par tenant)
- [ ] T005 [P] Implémenter l'authentification et l'autorisation
- [ ] T006 [P] Mettre en place le routage de l'API et les intergiciels
- [ ] T007 Créer les modèles/entités de base dont dépendent toutes les histoires
- [ ] T008 Configurer la gestion des erreurs et la journalisation (sans donnée personnelle)
- [ ] T009 Mettre en place la gestion de la configuration (aucun secret dans le dépôt)

**Point de contrôle** : fondations prêtes, les histoires peuvent démarrer en parallèle

---

## Phase 3 : Histoire 1 - [Titre] (Priorité : P1) 🎯 MVP

**Objectif** : [description brève de ce que livre cette histoire]

**Test indépendant** : [comment vérifier que cette histoire fonctionne seule]

### Tests pour l'histoire 1 ⚠️ (obligatoires pour toute règle de paie : test `regle_*` sourcé)

> **NOTE : écris ces tests EN PREMIER et vérifie qu'ils ÉCHOUENT avant l'implémentation**

- [ ] T010 [P] [US1] Test de contrat pour [point d'accès] in tests/contract/test_[name].py
- [ ] T011 [P] [US1] Test d'intégration pour [parcours utilisateur] in tests/integration/test_[name].py

### Implémentation de l'histoire 1

- [ ] T012 [P] [US1] Créer le modèle [Entité1] in src/models/[entity1].py
- [ ] T013 [P] [US1] Créer le modèle [Entité2] in src/models/[entity2].py
- [ ] T014 [US1] Implémenter [Service] dans src/services/[service].py (dépend de T012, T013)
- [ ] T015 [US1] Implémenter [point d'accès/fonctionnalité] dans src/[location]/[file].py
- [ ] T016 [US1] Ajouter la validation et la gestion des erreurs (échec fermé)
- [ ] T017 [US1] Ajouter la journalisation des opérations de l'histoire 1

**Point de contrôle** : l'histoire 1 doit être pleinement fonctionnelle et testable seule

---

## Phase 4 : Histoire 2 - [Titre] (Priorité : P2)

**Objectif** : [description brève de ce que livre cette histoire]

**Test indépendant** : [comment vérifier que cette histoire fonctionne seule]

### Tests pour l'histoire 2 ⚠️

- [ ] T018 [P] [US2] Test de contrat pour [point d'accès] in tests/contract/test_[name].py
- [ ] T019 [P] [US2] Test d'intégration pour [parcours utilisateur] in tests/integration/test_[name].py

### Implémentation de l'histoire 2

- [ ] T020 [P] [US2] Créer le modèle [Entité] in src/models/[entity].py
- [ ] T021 [US2] Implémenter [Service] dans src/services/[service].py
- [ ] T022 [US2] Implémenter [point d'accès/fonctionnalité] dans src/[location]/[file].py
- [ ] T023 [US2] Intégrer avec les composants de l'histoire 1 (si nécessaire)

**Point de contrôle** : les histoires 1 ET 2 doivent fonctionner chacune indépendamment

---

## Phase 5 : Histoire 3 - [Titre] (Priorité : P3)

**Objectif** : [description brève de ce que livre cette histoire]

**Test indépendant** : [comment vérifier que cette histoire fonctionne seule]

### Tests pour l'histoire 3 ⚠️

- [ ] T024 [P] [US3] Test de contrat pour [point d'accès] in tests/contract/test_[name].py
- [ ] T025 [P] [US3] Test d'intégration pour [parcours utilisateur] in tests/integration/test_[name].py

### Implémentation de l'histoire 3

- [ ] T026 [P] [US3] Créer le modèle [Entité] in src/models/[entity].py
- [ ] T027 [US3] Implémenter [Service] dans src/services/[service].py
- [ ] T028 [US3] Implémenter [point d'accès/fonctionnalité] dans src/[location]/[file].py

**Point de contrôle** : toutes les histoires doivent être indépendamment fonctionnelles

---

[Ajoute d'autres phases d'histoires si nécessaire, sur le même modèle]

---

## Phase N : Finitions et préoccupations transverses

**Objectif** : améliorations touchant plusieurs histoires

- [ ] TXXX [P] Mise à jour de la documentation dans docs/
- [ ] TXXX Nettoyage et refactorisation du code
- [ ] TXXX Optimisation des performances sur l'ensemble des histoires
- [ ] TXXX [P] Tests unitaires complémentaires dans tests/unit/
- [ ] TXXX Durcissement de la sécurité (tests `tenant_*` avec contrôle positif)
- [ ] TXXX **Revue juridique indépendante** (obligatoire dès qu'une règle, un paramètre, un calcul ou un format de déclaration est touché) : un agent qui n'a pas écrit le code relit la source, refait le cas à la main et conclut `conforme`, `ambigu` ou `non conforme`
- [ ] TXXX Vérifier qu'aucun taux, plafond, seuil ou barème n'est en dur (tout vient du référentiel)
- [ ] TXXX Mettre à jour `STATUS.md` et `CONFORMITE.md` (sources et dates de consultation)
- [ ] TXXX Valider quickstart.md

---

## Dépendances et ordre d'exécution

### Dépendances entre phases

- **Mise en place (phase 1)** : aucune dépendance, peut démarrer immédiatement
- **Fondations (phase 2)** : dépend de la mise en place, BLOQUE toutes les histoires
- **Histoires (phase 3 et suivantes)** : toutes dépendent des fondations
  - Elles peuvent ensuite avancer en parallèle (si les moyens le permettent)
  - Ou séquentiellement par priorité (P1 → P2 → P3)
- **Finitions (dernière phase)** : dépend de l'achèvement des histoires voulues

### Dépendances entre histoires

- **Histoire 1 (P1)** : peut démarrer après les fondations, sans dépendance aux autres histoires
- **Histoire 2 (P2)** : peut démarrer après les fondations, peut s'intégrer à US1 mais doit rester testable seule
- **Histoire 3 (P3)** : peut démarrer après les fondations, peut s'intégrer à US1/US2 mais doit rester testable seule

### Au sein de chaque histoire

- Les tests DOIVENT être écrits et ÉCHOUER avant l'implémentation
- Modèles avant services
- Services avant points d'accès
- Implémentation de base avant intégration
- Histoire terminée avant de passer à la priorité suivante

### Possibilités de parallélisme

- Toutes les tâches de mise en place marquées [P] peuvent s'exécuter en parallèle
- Toutes les tâches de fondation marquées [P] peuvent s'exécuter en parallèle (dans la phase 2)
- Une fois les fondations terminées, toutes les histoires peuvent démarrer en parallèle
- Tous les tests d'une histoire marqués [P] peuvent s'exécuter en parallèle
- Les modèles d'une histoire marqués [P] peuvent s'exécuter en parallèle
- Des histoires différentes peuvent être traitées en parallèle par des agents différents

---

## Exemple de parallélisme : histoire 1

```bash
# Lancer ensemble tous les tests de l'histoire 1 :
Task: "Test de contrat pour [point d'accès] in tests/contract/test_[name].py"
Task: "Test d'intégration pour [parcours utilisateur] in tests/integration/test_[name].py"

# Lancer ensemble tous les modèles de l'histoire 1 :
Task: "Créer le modèle [Entité1] in src/models/[entity1].py"
Task: "Créer le modèle [Entité2] in src/models/[entity2].py"
```

---

## Stratégie d'implémentation

### D'abord le produit minimal (histoire 1 seule)

1. Terminer la phase 1 : mise en place
2. Terminer la phase 2 : fondations (CRITIQUE, bloque toutes les histoires)
3. Terminer la phase 3 : histoire 1
4. **S'ARRÊTER et VALIDER** : tester l'histoire 1 indépendamment
5. Démontrer si prêt (aucun déploiement sur un vrai environnement sans un mainteneur)

### Livraison incrémentale

1. Terminer mise en place + fondations → fondations prêtes
2. Ajouter l'histoire 1 → tester seule → démonstration (produit minimal !)
3. Ajouter l'histoire 2 → tester seule → démonstration
4. Ajouter l'histoire 3 → tester seule → démonstration
5. Chaque histoire apporte de la valeur sans casser les précédentes

### Stratégie d'équipe en parallèle

Avec plusieurs agents :

1. L'équipe termine ensemble mise en place + fondations
2. Une fois les fondations faites :
   - Agent A : histoire 1
   - Agent B : histoire 2
   - Agent C : histoire 3
3. Les histoires se terminent et s'intègrent indépendamment

---

## Notes

- tâches [P] = fichiers différents, aucune dépendance
- l'étiquette [Histoire] relie la tâche à une histoire pour la traçabilité
- chaque histoire doit pouvoir être terminée et testée indépendamment
- vérifie que les tests échouent avant d'implémenter
- committe après chaque tâche ou groupe logique
- arrête-toi à chaque point de contrôle pour valider l'histoire seule
- à éviter : tâches vagues, conflits sur un même fichier, dépendances entre histoires qui cassent l'indépendance
