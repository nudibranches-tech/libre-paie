# Complément de référentiel des bulletins de référence

Ces fichiers **ne sont pas** le référentiel : ils complètent `referentiel/` pour les seuls tests
de `tests/golden/`, sur des paramètres que les règles Catala exigent mais qui manquent encore au
référentiel au 19/12/2026. Le harnais (`crates/paie-moteur/tests/golden.rs`) les fusionne ainsi :

- si `referentiel/<domaine>/<id>.toml` existe, seules les entrées `[[valeur]]` du complément y sont
  ajoutées (identifiants de valeur préfixés `golden-`, jamais réutilisés) ;
- sinon, le fichier du complément est ajouté tel quel.

Le chargeur applique ensuite toutes les règles de l'ADR-0009 (chevauchements, `id` uniques…).
Toutes ces valeurs sont `non_validee` : un bulletin qui les utilise n'est **pas émissible**
(ADR-0007), et les tests le vérifient.

| Paramètre | Pourquoi | Origine |
|---|---|---|
| `retraite/apec-salarie`, `apec-employeur`, `apec-limite-pass` (2026) | le référentiel n'avait que 2027 quand les cas ont été écrits ; il a les valeurs de 2026 depuis le 20/12/2026 à 6 h UTC, mais les cas lisaient à un instant antérieur (3 h UTC) et ont donc gardé ce complément ; ils lisent désormais à 11 h UTC, où les deux valeurs, identiques, sont visibles : le complément est redondant et reste à retirer | taux inchangés, source secondaire |

Les autres paramètres (maintien de salaire, congés, RGDU forfait jours) sont arrivés dans
`referentiel/` avec les paramètres d'entrée des règles (saisis le 19/12/2026 à 14 h UTC) : les cas de référence les lisent
à l'instant `2026-12-19T15:00:00Z` (`2026-12-20T03:00:00Z` depuis l'arrivée des paramètres de protection sociale complémentaire, saisis le 20/12/2026 entre 1 h et 2 h 30 UTC ; `2026-12-20T11:00:00Z` depuis l'arrivée des plafonds du versement santé, saisis le 20/12/2026 à 10 h 30 UTC).

Quand ces paramètres arrivent dans `referentiel/`, retirer le fichier correspondant ici **et** avancer l'instant de lecture des cas (`connu_a`) : les deux vont ensemble, et l'empreinte de l'instantané de chaque bulletin change.
