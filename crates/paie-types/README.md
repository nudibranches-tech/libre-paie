# paie-types

Types de base gelés du domaine : montants, identifiants de tenant, période de paie.

## Décisions d'architecture
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : place dans le workspace (contrat gelé).
- [ADR-0008](../../docs/adr/ADR-0008-montant-et-types-geles.md) : représentation du montant et des identifiants.

## Fait
- `Montant` (centimes, `i64`, arithmétique vérifiée), `CabinetId`, `DossierId`, `EtablissementId`, `Periode`, avec tests et proptests.

## Pas fait
- Taux, assiettes, salarié, contrat, rubrique : à venir par révisions numérotées.
