# ADR-0023 : CDD de droit privé dans la DSN mensuelle d'essai, périmètre fermé

- Statut : proposée. Répond à l'issue « DSN : déclarer les CDD (date de fin prévisionnelle S21.G00.40.010) » et à `specs/011-dsn-cdd/`.
- Précise : [ADR-0010](ADR-0010-dsn-catalogue-et-correspondance.md), [ADR-0019](ADR-0019-dpae-signalement-dsn.md), [ADR-0022](ADR-0022-saisie-declarative-et-dpae-dans-le-serveur.md).

## Contexte
Aucun CDD n'était déclarable : le générateur n'émettait ni la date de fin prévisionnelle ni le motif de recours. La DPAE prenait la date de fin de la fiche de paie, qui est la fin effective du contrat (proratisation, sortie), pas son terme prévisionnel.

## Décision
- La date de fin prévisionnelle et le motif de recours sont des **données déclaratives du contrat**, saisies à l'écran, sans valeur par défaut. La DSN et la DPAE lisent la même donnée. La date de fin de la fiche de paie garde son sens (fin effective) et son effet (une fin dans le mois refuse la DSN, bloc `S21.G00.62` non pris en charge).
- Périmètre fermé, porté par la table de correspondance (`[contrat]`) et non par le code : nature `02` seule parmi les natures à fin prévisionnelle ; motifs `01`, `02`, `12`, `13`. Tout le reste est refusé, avec son motif.
- Une fin prévisionnelle dans le mois déclaré ou avant lui est refusée : elle appellerait la fin de contrat, l'indemnité de fin de contrat (C. trav. L1243-8) et l'indemnité compensatrice de congés, hors périmètre.
- La modulation possible de la contribution d'assurance chômage selon la nature du contrat (C. trav. L5422-12, 2°) n'est pas vérifiée : tout CDD produit un avertissement, ce qui interdit l'envoi réel (question juridique ouverte).

## Conséquences
- Pas de migration : les deux champs vivent parmi les codes du contrat du document déclaratif chiffré.
- Le CDD de droit public (nature `10`), que la DPAE savait produire, n'est plus saisissable à l'écran tant qu'il n'est pas déclarable en DSN.
- Un renouvellement se saisit en changeant la date à la main ; aucun historique des dates n'est tenu.
