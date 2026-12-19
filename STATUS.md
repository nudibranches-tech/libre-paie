# État du projet

*Mis à jour le 2026-12-19 (DSN mensuelle). Ce fichier ne contient que ce que les tests prouvent.*

## Ce qui est prouvé
- Le workspace compile ; `just ci` (fmt, clippy `-D warnings`, tests, `cargo deny`, contrôle « pas de taux en dur ») est vert.
- `paie-types` : `Montant` (centimes entiers, opérations vérifiées), `CabinetId`, `DossierId`, `EtablissementId`, `Periode`, avec tests unitaires et proptests.

- `paie-dsn` (tests `cargo test -p paie-dsn`) : catalogue P27V01 chargé et vérifié ; parseur DSN fuzzé ; validateur natif avec 307 contrôles du cahier (cas positif et négatif chacun) et la liste des 108 contrôles non évalués ; générateur pur, alimenté seulement par des bulletins scellés, qui réconcilie ses montants avant d'écrire et produit des DSN mensuelles d'**essai** figées dans `fixtures/dsn/generees/` (le réel exige un dossier configuré, des paies émissibles et une correspondance validée). Ces huit fichiers donnent 0 anomalie avec DSN-Val 2027.1.0.6 (relevé local du 2026-12-19, hors CI).

## Ce qui n'est pas fait
- **Aucune DSN réelle ne peut être produite aujourd'hui** : aucun bulletin n'est émissible et la table de correspondance des cotisations est entièrement `non_validee` ; un dossier qui demande le réel est refusé. Arrêts, heures supplémentaires, primes, fin de contrat et prévoyance ne sont pas déclarables (refus explicite).
- **Aucune règle de paie n'est implémentée.** Aucune DPAE, aucun congé.
- Le référentiel, le stockage, l'isolation par tenant (RLS) et l'IA locale sont des squelettes vides.
- Aucun déploiement.

## Verdict
**Ne pas utiliser pour une vraie paie.**
