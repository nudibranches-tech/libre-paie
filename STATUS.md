# État du projet

*Mis à jour le 2026-12-18. Ce fichier ne contient que ce que les tests prouvent.*

## Ce qui est prouvé
- Le workspace compile ; `just ci` (fmt, clippy `-D warnings`, tests, `cargo deny`, contrôle « pas de taux en dur ») est vert.
- `paie-types` : `Montant` (centimes entiers, opérations vérifiées), `CabinetId`, `DossierId`, `EtablissementId`, `Periode`, avec tests unitaires et proptests.

## Ce qui n'est pas fait
- **Aucune règle de paie n'est implémentée.** Aucun calcul, aucun bulletin, aucune DSN, aucune DPAE, aucun congé.
- Le référentiel, le stockage, l'isolation par tenant (RLS) et l'IA locale sont des squelettes vides.
- Aucun déploiement.

## Verdict
**Ne pas utiliser pour une vraie paie.**
