# Plan : saisie déclarative, paramétrage des congés et DPAE d'essai

**Spec** : `specs/009-saisie-declarative-dpae/spec.md` ; décision : ADR-0022.

## Conception
- `serveur/declaratif.rs` : formes saisies et stockées (`DonneesDeclaratives` : déclarant, établissements, salariés), validation pure contrôlée par la norme (`Regles` : catalogue P27V01 de `paie-dsn`, catalogue de la nature 10 de `paie-dpae`), assemblage de `ParametresDsn` (entrée du générateur) avec l'identité chiffrée, paramétrage des congés.
- Trait `Depot` : `donnees_declaratives`, `enregistrer_donnees_declaratives` (version attendue), `enregistrer_parametrage_conges` (réouverture et tenue du compteur dans la même écriture). `parametres_dsn` assemble pour un dossier saisi.
- `serveur/dpae.rs` : assemblage de `paie_dpae::Embauche`, heure légale de métropole, appel du générateur.
- Écrans : quatre formulaires (`vues/declaratif.rs`) et l'écran 10 (`vues/dpae.rs`) ; liens depuis le dossier, la fiche salarié et la DSN.

## Constitution
| Principe | Application |
|---|---|
| 1. Règle prouvée | Aucune règle de paie nouvelle. Le délai DPAE reste celui de `paie-dpae` (`non_validee`). |
| 2. Pas de seuil en dur | Délai lu au référentiel ; seules des bornes techniques de saisie (tailles de listes, format à trois chiffres de la période d'essai). L'heure d'été vient de la directive 2000/84/CE (pas un paramètre de paie). |
| 3, 4. IA | Aucune. |
| 5. Multi-tenant | Tests `tenant_*` (mémoire, routes et dépôt) et `tenant_pg_declarations_dsn_et_dpae`, avec contrôles positifs. |
| 6. Pas de donnée réelle | Identifiants fictifs déjà prouvés absents (README de la démonstration) ; NIR d'une commune inexistante. |
| 7. Honnêteté | `STATUS.md`, `CONFORMITE.md`, écarts affichés à l'écran. |
| 8. Échec fermé | Champ manquant, code hors norme, paramètre absent, territoire non pris en charge : refus. |

## Sources
- Cahier technique DSN CT2027.1.3 et tableurs officiels : données factuelles seulement (identifiants de rubriques, types, énumérations), déjà extraits dans `fixtures/dsn/P27V01/` et `fixtures/dpae/P27V01/`.
- Directive 2000/84/CE du 19 janvier 2001, art. 2 et 3 (heure d'été).
- Fiche n° 3300 de net-entreprises (modifiée le 15/10/2026, consultée le 2026-12-20 par le lot ADR-0019) : ouverture de la DPAE en DSN.
