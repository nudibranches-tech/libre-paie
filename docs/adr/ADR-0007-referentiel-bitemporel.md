# ADR-0007 : paramètres réglementaires bitemporels et sourcés

- Statut : acceptée
- Contexte : au 2026-12-18, la LFSS 2027, la loi de finances 2027, le SMIC de janvier et la grille du PAS 2027 ne sont pas publiés. Il faudra recalculer des bulletins déjà émis.

## Décision
- Chaque paramètre (taux, plafond, seuil, barème, minimum conventionnel) est une donnée versionnée dans `referentiel/`. Chaque valeur porte :
  - sa **date d'effet** (de/à) ;
  - sa **date de connaissance** (publication ou saisie) ;
  - sa **source** : référence et URL, plus la date de consultation ;
  - son **statut** : `validee` après relecture sur la source primaire, `non_validee` sinon.
- Le moteur reçoit une vue du référentiel figée « à la date de fait générateur, telle que connue au moment du calcul ». Un paramètre absent fait échouer le calcul.
- Avec un paramètre `non_validee`, un bulletin peut être calculé mais ne peut **pas** être émis. Le gestionnaire peut lever ce blocage explicitement, et la levée est journalisée dans le registre.
