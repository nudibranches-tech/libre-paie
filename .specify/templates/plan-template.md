# Plan d'implémentation : [FONCTIONNALITÉ]

**Branche** : `[<type>/<issue>-<slug>]` | **Date** : [DATE] | **Spécification** : [spec.md](./spec.md)

**Note** : ce gabarit est rempli par la commande `/speckit-plan` ; sa définition décrit le déroulé.

## Résumé

[Extrait de la spécification : exigence principale + approche technique issue de la recherche]

## Contexte technique

<!--
  ACTION REQUISE : remplace le contenu de cette section par les détails techniques
  du projet. La structure est indicative et guide l'itération.
-->

**Langage/Version** : [ex. Rust 1.75, Catala, ou À CLARIFIER]

**Dépendances principales** : [ex. axum, sqlx, ou À CLARIFIER]

**Stockage** : [le cas échéant, ex. PostgreSQL avec RLS forcée, ou N/A]

**Tests** : [ex. cargo test, clerk test (Catala), tests `regle_*` et `tenant_*`, bulletins de référence `tests/golden/`]

**Plateforme cible** : [ex. Hyperfluid via Terraform, ou À CLARIFIER]

**Type de projet** : [ex. bibliothèque / service web / CLI / règles Catala]

**Objectifs de performance** : [propres au domaine, ou À CLARIFIER]

**Contraintes** : [propres au domaine, ex. IA locale uniquement, coût d'exploitation minimal]

**Échelle/Périmètre** : [ex. nombre de dossiers employeurs, de salariés, de bulletins par mois]

## Vérification de la constitution

*PORTE : doit passer avant la recherche (phase 0). À revérifier après la conception (phase 1).*

Lis `.specify/memory/constitution.md` et vérifie chaque principe. Cite les ADR (`docs/adr/`) qui justifient chaque choix structurant, et signale tout écart.

- [ ] **Règle prouvée** : chaque règle de paie touchée a une **source juridique** (article du Code, de la CCN ou de l'avenant, rubrique BOSS ou version du cahier technique DSN) avec sa **date de consultation**, et un test `regle_*` dont le résultat attendu est calculé indépendamment du moteur. Sources : [liste]
- [ ] **Aucun taux en dur** : tout taux, plafond, seuil ou barème vient du référentiel `referentiel/` (versionné, bitemporel) ; la CI bloque tout littéral réglementaire. Paramètres : [liste]
- [ ] **IA** : l'IA ne calcule jamais un montant et ne décide de rien ; elle ne produit que des propositions typées et sourcées, validées par du code puis par un humain.
- [ ] **IA locale uniquement** : aucun service d'IA externe (production, CI, tests).
- [ ] **Multi-tenant** : aucune donnée accessible hors contexte tenant (RLS PostgreSQL forcée) ; tests `tenant_*` avec contrôle positif prévus.
- [ ] **Aucune donnée réelle** : fixtures synthétiques (ni NIR, ni IBAN, ni nom réel), aucun secret.
- [ ] **Honnêteté** : `STATUS.md` et `CONFORMITE.md` mis à jour avec ce que les tests prouvent, y compris les écarts connus.
- [ ] **Échec fermé** : un paramètre manquant est une erreur, jamais une valeur par défaut.
- [ ] **Revue juridique indépendante** prévue (agent distinct de l'auteur) dès qu'une règle, un paramètre, un calcul ou un format de déclaration est touché.

**ADR citées** : [ADR-NNNN : titre, ou « aucune, à créer : … »]

## Structure du projet

### Documentation (cette fonctionnalité)

```text
specs/[NNN-slug]/
├── plan.md              # Ce fichier (sortie de la commande /speckit-plan)
├── research.md          # Sortie de la phase 0 (/speckit-plan)
├── data-model.md        # Sortie de la phase 1 (/speckit-plan)
├── quickstart.md        # Sortie de la phase 1 (/speckit-plan)
├── contracts/           # Sortie de la phase 1 (/speckit-plan)
└── tasks.md             # Sortie de la phase 2 (/speckit-tasks, PAS créé par /speckit-plan)
```

### Code source (racine du dépôt)
<!--
  ACTION REQUISE : remplace l'arborescence d'exemple ci-dessous par l'organisation
  concrète de cette fonctionnalité. Supprime les options inutilisées et développe
  la structure retenue avec les vrais chemins. Le plan livré ne doit pas
  contenir de libellés « Option ».
-->

```text
# [À SUPPRIMER SI INUTILISÉ] Option 1 : projet unique (PAR DÉFAUT)
src/
├── models/
├── services/
├── cli/
└── lib/

tests/
├── contract/
├── integration/
└── unit/

# [À SUPPRIMER SI INUTILISÉ] Option 2 : application web (« frontend » + « backend » détectés)
backend/
├── src/
│   ├── models/
│   ├── services/
│   └── api/
└── tests/

frontend/
├── src/
│   ├── components/
│   ├── pages/
│   └── services/
└── tests/
```

**Décision de structure** : [documente la structure retenue et référence les
répertoires réels ci-dessus]

## Suivi de la complexité

> **À remplir UNIQUEMENT si la vérification de la constitution révèle des écarts qui doivent être justifiés**

| Écart | Pourquoi c'est nécessaire | Alternative plus simple écartée parce que |
|-------|---------------------------|-------------------------------------------|
| [ex. 4e projet] | [besoin actuel] | [pourquoi 3 projets ne suffisent pas] |
| [ex. motif Repository] | [problème précis] | [pourquoi l'accès direct à la base ne suffit pas] |
