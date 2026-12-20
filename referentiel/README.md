# Référentiel des paramètres

Paramètres réglementaires et conventionnels datés et sourcés, au format de l'[ADR-0009](../docs/adr/ADR-0009-format-referentiel.md) (révision 1). Un fichier TOML par paramètre : `referentiel/<domaine>/<identifiant>.toml`.

Vérification : `libre-paie referentiel verifier` (`just referentiel`, dans `just ci`) : schéma, décimaux, dimensions, barèmes, chevauchements, sources, annulations, statut dérivé. Le script `python3 -I scripts/verifie-referentiel.py` et ses tests (`python3 -I scripts/tests/test_verifie_referentiel.py`) restent l'oracle différentiel : `cargo test -p paie-referentiel` compare ses verdicts à ceux de la crate.

## État : ce qui est validé, ce qui ne l'est pas

L'index ci-dessous est **engendré à partir des fichiers** et vérifié par un test (`cargo test -p paie-referentiel --test readme`) : il ne peut pas dire autre chose que l'état réel. Le validateur donne le même décompte (`just referentiel`).

Une valeur est `validee` quand sa dernière relecture est **primaire**, **conforme** et faite par **un autre que l'auteur de la saisie** (ADR-0009). Le statut n'est jamais stocké : il est dérivé des blocs `[[validation]]`. Avec une valeur `non_validee`, un bulletin peut être calculé, pas émis (ADR-0007).

**Qui a relu.** Toutes les relectures viennent d'agents de revue, aucune d'un humain :

| Relecteur | Ce qu'il a ouvert | Effet |
|---|---|---|
| `agent:revue-juridique-r49` | articles du code du travail et de la convention Syntec, dans les bases LEGI et KALI | source primaire : les valeurs restent `validee` |
| `agent:revue-juridique-r26` | BOSS (table des paramètres, rubriques), urssaf.fr, service-public.gouv.fr, BOFiP, Chiffr'Agirc-Arrco | reprise du texte, pas le texte : chaque valeur a été soit relue sur la source primaire par `agent:v4-regles`, soit **requalifiée** par un bloc `primaire = false` (41 valeurs), et elle est alors `non_validee` |
| `agent:v4-regles` | Journal officiel, codes et conventions dans les données ouvertes de la DILA (JORF, LEGI, KALI) ; circulaires de l'Agirc-Arrco pour les taux du régime | source primaire au sens de l'ADR-0021 |
| `agent:v4-regles-relecture` | circulaire Agirc-Arrco 2025-16-SG-DRJ, pour l'Apec de 2026 | l'Agirc-Arrco recouvre l'Apec sans la fixer : requalifiée, `non_validee` |

Le commentaire qui précède chaque bloc `[[validation]]` dit ce qui a été lu. **Avant la première paie réelle, un mainteneur relit les valeurs utilisées** : issue « Relecture humaine des valeurs du référentiel » (`type:action-humaine`). Les valeurs dont la preuve est écrite (test `regle_*` à attendu tiré de la source) sont listées dans `CONFORMITE.md`, section « Règles prouvées ».

**Source primaire** (ADR-0021) : le Journal officiel et les textes consolidés, lus dans les données ouvertes de la DILA ; le document de l'organisme qui fixe la valeur. Le BOSS, le BOFiP, urssaf.fr, service-public.gouv.fr, les éditeurs et l'organisme qui recouvre une cotisation sans la fixer n'en sont pas : une valeur lue seulement là porte `primaire = false` et reste `non_validee`.

## Index

<!-- index:debut -->
**214 valeurs, dont 109 `validee` et 105 `non_validee`.**

| Domaine | Paramètre | Valeurs | Validées | Période d'effet | Relecteurs |
|---|---|---|---|---|---|
| allegements | [`hs-deduction-forfaitaire-patronale`](allegements/hs-deduction-forfaitaire-patronale.toml) | 2 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`hs-exoneration-ir-plafond`](allegements/hs-exoneration-ir-plafond.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`hs-reduction-salariale-taux-max`](allegements/hs-reduction-salariale-taux-max.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-at-mp-taux-imputable-max`](allegements/rgdu-at-mp-taux-imputable-max.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-forfait-jours-reference`](allegements/rgdu-forfait-jours-reference.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r49, agent:v4-regles |
| allegements | [`rgdu-heures-annuelles-reference`](allegements/rgdu-heures-annuelles-reference.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-p`](allegements/rgdu-p.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-part-retraite-complementaire-imputable`](allegements/rgdu-part-retraite-complementaire-imputable.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-seuil-sortie-multiple-smic`](allegements/rgdu-seuil-sortie-multiple-smic.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-smic-reference-horaire`](allegements/rgdu-smic-reference-horaire.toml) | 1 | 1 | 2026-01-01 → 2026-12-31 | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-tdelta`](allegements/rgdu-tdelta.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| allegements | [`rgdu-tmin`](allegements/rgdu-tmin.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| avantages | [`avantage-nature-logement-1-piece`](avantages/avantage-nature-logement-1-piece.toml) | 1 | 0 | 2026-01-01 → 2026-12-31 | agent:revue-juridique-r26, agent:v4-regles |
| avantages | [`avantage-nature-logement-piece-supplementaire`](avantages/avantage-nature-logement-piece-supplementaire.toml) | 1 | 0 | 2026-01-01 → 2026-12-31 | agent:revue-juridique-r26, agent:v4-regles |
| avantages | [`avantage-nature-repas-forfait`](avantages/avantage-nature-repas-forfait.toml) | 1 | 0 | 2026-01-01 → 2026-12-31 | agent:revue-juridique-r26, agent:v4-regles |
| avantages | [`titre-restaurant-exoneration-max`](avantages/titre-restaurant-exoneration-max.toml) | 1 | 0 | 2026-01-01 → 2026-12-31 | agent:revue-juridique-r26, agent:v4-regles |
| avantages | [`titre-restaurant-participation-max`](avantages/titre-restaurant-participation-max.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| avantages | [`titre-restaurant-participation-min`](avantages/titre-restaurant-participation-min.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| chomage | [`ags-employeur`](chomage/ags-employeur.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| chomage | [`chomage-employeur`](chomage/chomage-employeur.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| chomage | [`plafond-chomage-ags-multiple-pass`](chomage/plafond-chomage-ags-multiple-pass.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| conges | [`conges-delai-information-mois`](conges/conges-delai-information-mois.toml) | 1 | 1 | 2024-04-24 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-fractionnement-jours-deux-jours`](conges/conges-fractionnement-jours-deux-jours.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| conges | [`conges-fractionnement-jours-un-jour`](conges/conges-fractionnement-jours-un-jour.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| conges | [`conges-fractionnement-plafond-principal-jours`](conges/conges-fractionnement-plafond-principal-jours.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| conges | [`conges-fractionnement-seuil-deux-jours`](conges/conges-fractionnement-seuil-deux-jours.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| conges | [`conges-fractionnement-seuil-un-jour`](conges/conges-fractionnement-seuil-un-jour.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| conges | [`conges-indemnite-fraction`](conges/conges-indemnite-fraction.toml) | 1 | 1 | 2024-04-24 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-jours-par-mois`](conges/conges-jours-par-mois.toml) | 1 | 1 | 2016-08-10 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-jours-par-mois-arret-non-professionnel`](conges/conges-jours-par-mois-arret-non-professionnel.toml) | 1 | 1 | 2024-04-24 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-periode-prise-mois-debut`](conges/conges-periode-prise-mois-debut.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| conges | [`conges-periode-prise-mois-fin`](conges/conges-periode-prise-mois-fin.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| conges | [`conges-plafond-jours`](conges/conges-plafond-jours.toml) | 1 | 1 | 2016-08-10 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-plafond-jours-arret-non-professionnel`](conges/conges-plafond-jours-arret-non-professionnel.toml) | 1 | 1 | 2024-04-24 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-prise-en-compte-arrets-non-professionnels`](conges/conges-prise-en-compte-arrets-non-professionnels.toml) | 1 | 1 | 2024-04-24 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-report-maladie-mois`](conges/conges-report-maladie-mois.toml) | 1 | 1 | 2024-04-24 → ouvert | agent:revue-juridique-r49 |
| conges | [`conges-semaine-jours-ouvrables`](conges/conges-semaine-jours-ouvrables.toml) | 1 | 0 | 2016-08-10 → ouvert | — |
| csg-crds | [`crds`](csg-crds/crds.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| csg-crds | [`csg-abattement`](csg-crds/csg-abattement.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| csg-crds | [`csg-abattement-limite-pass`](csg-crds/csg-abattement-limite-pass.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| csg-crds | [`csg-deductible`](csg-crds/csg-deductible.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| csg-crds | [`csg-non-deductible`](csg-crds/csg-non-deductible.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| divers | [`apprenti-exoneration-salariale-fraction-smic`](divers/apprenti-exoneration-salariale-fraction-smic.toml) | 1 | 1 | 2025-03-01 → ouvert | agent:revue-juridique-r49 |
| divers | [`dpae-delai-anticipation-max-jours`](divers/dpae-delai-anticipation-max-jours.toml) | 1 | 0 | 2011-08-01 → ouvert | — |
| divers | [`maintien-legal-anciennete-requise-annees`](divers/maintien-legal-anciennete-requise-annees.toml) | 1 | 1 | 2008-06-27 → ouvert | agent:revue-juridique-r49 |
| divers | [`maintien-legal-annees-par-periode`](divers/maintien-legal-annees-par-periode.toml) | 1 | 1 | 2008-07-20 → ouvert | agent:revue-juridique-r49 |
| divers | [`maintien-legal-carence-jours`](divers/maintien-legal-carence-jours.toml) | 1 | 1 | 2008-07-20 → ouvert | agent:revue-juridique-r49 |
| divers | [`maintien-legal-jours-ajoutes-par-periode`](divers/maintien-legal-jours-ajoutes-par-periode.toml) | 1 | 1 | 2008-07-20 → ouvert | agent:revue-juridique-r49 |
| divers | [`maintien-legal-jours-par-taux-base`](divers/maintien-legal-jours-par-taux-base.toml) | 1 | 1 | 2008-05-01 → ouvert | agent:revue-juridique-r49 |
| divers | [`maintien-legal-jours-par-taux-max`](divers/maintien-legal-jours-par-taux-max.toml) | 1 | 1 | 2008-07-20 → ouvert | agent:revue-juridique-r49 |
| divers | [`maintien-legal-taux-premiere-periode`](divers/maintien-legal-taux-premiere-periode.toml) | 1 | 1 | 2008-05-01 → ouvert | agent:revue-juridique-r49 |
| divers | [`maintien-legal-taux-seconde-periode`](divers/maintien-legal-taux-seconde-periode.toml) | 1 | 1 | 2008-05-01 → ouvert | agent:revue-juridique-r49 |
| pas | [`pas-abattement-contrats-courts`](pas/pas-abattement-contrats-courts.toml) | 1 | 0 | 2026-06-01 → ouvert | — |
| pas | [`pas-taux-non-personnalise`](pas/pas-taux-non-personnalise.toml) | 3 | 0 | 2026-05-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| prevoyance-sante | [`psc-deduction-ir-fraction-plafond`](prevoyance-sante/psc-deduction-ir-fraction-plafond.toml) | 1 | 0 | 2025-06-19 → ouvert | — |
| prevoyance-sante | [`psc-deduction-ir-fraction-remuneration`](prevoyance-sante/psc-deduction-ir-fraction-remuneration.toml) | 1 | 0 | 2025-06-19 → ouvert | — |
| prevoyance-sante | [`psc-deduction-ir-plafond-fraction`](prevoyance-sante/psc-deduction-ir-plafond-fraction.toml) | 1 | 0 | 2025-06-19 → ouvert | — |
| prevoyance-sante | [`psc-deduction-ir-plafond-multiple`](prevoyance-sante/psc-deduction-ir-plafond-multiple.toml) | 1 | 0 | 2025-06-19 → ouvert | — |
| prevoyance-sante | [`psc-exclusion-fraction-plafond`](prevoyance-sante/psc-exclusion-fraction-plafond.toml) | 1 | 0 | 2022-09-23 → ouvert | — |
| prevoyance-sante | [`psc-exclusion-fraction-remuneration`](prevoyance-sante/psc-exclusion-fraction-remuneration.toml) | 1 | 0 | 2022-09-23 → ouvert | — |
| prevoyance-sante | [`psc-exclusion-plafond-fraction`](prevoyance-sante/psc-exclusion-plafond-fraction.toml) | 1 | 0 | 2022-09-23 → ouvert | — |
| prevoyance-sante | [`psc-prevoyance-taux-patronal`](prevoyance-sante/psc-prevoyance-taux-patronal.toml) | 0 | 0 | aucune valeur (paramètre du dossier ou de l'établissement) | — |
| prevoyance-sante | [`psc-prevoyance-taux-salarial`](prevoyance-sante/psc-prevoyance-taux-salarial.toml) | 0 | 0 | aucune valeur (paramètre du dossier ou de l'établissement) | — |
| prevoyance-sante | [`psc-sante-cotisation-patronale`](prevoyance-sante/psc-sante-cotisation-patronale.toml) | 0 | 0 | aucune valeur (paramètre du dossier ou de l'établissement) | — |
| prevoyance-sante | [`psc-sante-cotisation-salariale`](prevoyance-sante/psc-sante-cotisation-salariale.toml) | 0 | 0 | aucune valeur (paramètre du dossier ou de l'établissement) | — |
| prevoyance-sante | [`psc-sante-part-employeur-min`](prevoyance-sante/psc-sante-part-employeur-min.toml) | 1 | 0 | 2016-01-01 → ouvert | — |
| prevoyance-sante | [`versement-sante-contrat-mois-max`](prevoyance-sante/versement-sante-contrat-mois-max.toml) | 1 | 0 | 2016-01-01 → ouvert | — |
| prevoyance-sante | [`versement-sante-heures-hebdomadaires-max`](prevoyance-sante/versement-sante-heures-hebdomadaires-max.toml) | 1 | 0 | 2016-01-01 → ouvert | — |
| retraite | [`aa-ceg-t1-employeur`](retraite/aa-ceg-t1-employeur.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-ceg-t1-salarie`](retraite/aa-ceg-t1-salarie.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-ceg-t2-employeur`](retraite/aa-ceg-t2-employeur.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-ceg-t2-salarie`](retraite/aa-ceg-t2-salarie.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-cet-employeur`](retraite/aa-cet-employeur.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-cet-salarie`](retraite/aa-cet-salarie.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-repartition-employeur`](retraite/aa-repartition-employeur.toml) | 2 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-t1-employeur`](retraite/aa-t1-employeur.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-t1-limite-pass`](retraite/aa-t1-limite-pass.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-t1-salarie`](retraite/aa-t1-salarie.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-t2-employeur`](retraite/aa-t2-employeur.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-t2-limite-pass`](retraite/aa-t2-limite-pass.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-t2-salarie`](retraite/aa-t2-salarie.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-taux-appel`](retraite/aa-taux-appel.toml) | 2 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-taux-contractuel-t1`](retraite/aa-taux-contractuel-t1.toml) | 2 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`aa-taux-contractuel-t2`](retraite/aa-taux-contractuel-t2.toml) | 2 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| retraite | [`apec-employeur`](retraite/apec-employeur.toml) | 2 | 0 | 2026-01-01 → ouvert | agent:v4-regles, agent:v4-regles-relecture |
| retraite | [`apec-limite-pass`](retraite/apec-limite-pass.toml) | 2 | 0 | 2026-01-01 → ouvert | agent:v4-regles, agent:v4-regles-relecture |
| retraite | [`apec-salarie`](retraite/apec-salarie.toml) | 2 | 0 | 2026-01-01 → ouvert | agent:v4-regles, agent:v4-regles-relecture |
| securite-sociale | [`allocations-familiales-employeur`](securite-sociale/allocations-familiales-employeur.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`allocations-familiales-employeur-complement-ctp-430`](securite-sociale/allocations-familiales-employeur-complement-ctp-430.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| securite-sociale | [`allocations-familiales-employeur-part-ctp-100`](securite-sociale/allocations-familiales-employeur-part-ctp-100.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| securite-sociale | [`at-mp-taux`](securite-sociale/at-mp-taux.toml) | 0 | 0 | aucune valeur (paramètre du dossier ou de l'établissement) | — |
| securite-sociale | [`contribution-dialogue-social`](securite-sociale/contribution-dialogue-social.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`csa-employeur`](securite-sociale/csa-employeur.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`fnal-employeur`](securite-sociale/fnal-employeur.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`forfait-social-prevoyance`](securite-sociale/forfait-social-prevoyance.toml) | 2 | 0 | 2022-01-01 → ouvert | — |
| securite-sociale | [`forfait-social-retraite-supplementaire`](securite-sociale/forfait-social-retraite-supplementaire.toml) | 1 | 0 | 2027-01-01 → ouvert | — |
| securite-sociale | [`maladie-employeur`](securite-sociale/maladie-employeur.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`maladie-employeur-complement-ctp-635`](securite-sociale/maladie-employeur-complement-ctp-635.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| securite-sociale | [`maladie-employeur-part-ctp-100`](securite-sociale/maladie-employeur-part-ctp-100.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| securite-sociale | [`pass`](securite-sociale/pass.toml) | 3 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`plafond-horaire-ss`](securite-sociale/plafond-horaire-ss.toml) | 2 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`plafond-journalier-ss`](securite-sociale/plafond-journalier-ss.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`pmss`](securite-sociale/pmss.toml) | 2 | 2 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`versement-mobilite`](securite-sociale/versement-mobilite.toml) | 21 | 0 | 2011-06-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`vieillesse-deplafonnee-employeur`](securite-sociale/vieillesse-deplafonnee-employeur.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`vieillesse-deplafonnee-salarie`](securite-sociale/vieillesse-deplafonnee-salarie.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`vieillesse-plafonnee-employeur`](securite-sociale/vieillesse-plafonnee-employeur.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| securite-sociale | [`vieillesse-plafonnee-salarie`](securite-sociale/vieillesse-plafonnee-salarie.toml) | 1 | 1 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| smic | [`duree-legale-hebdomadaire`](smic/duree-legale-hebdomadaire.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| smic | [`duree-legale-mensuelle`](smic/duree-legale-mensuelle.toml) | 1 | 0 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| smic | [`smic-horaire`](smic/smic-horaire.toml) | 7 | 7 | 2026-01-01 → ouvert | agent:revue-juridique-r26, agent:v4-regles |
| syntec | [`conges-anciennete-jours`](syntec/conges-anciennete-jours.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`conges-ratio-ouvres-ouvrables`](syntec/conges-ratio-ouvres-ouvrables.toml) | 1 | 0 | 2023-05-01 → ouvert | — |
| syntec | [`conges-syntec-fractionnement-jours-deux-jours`](syntec/conges-syntec-fractionnement-jours-deux-jours.toml) | 1 | 0 | 2023-05-01 → ouvert | — |
| syntec | [`conges-syntec-fractionnement-jours-un-jour`](syntec/conges-syntec-fractionnement-jours-un-jour.toml) | 1 | 0 | 2023-05-01 → ouvert | — |
| syntec | [`conges-syntec-fractionnement-plafond-principal-jours`](syntec/conges-syntec-fractionnement-plafond-principal-jours.toml) | 1 | 0 | 2023-05-01 → ouvert | — |
| syntec | [`conges-syntec-fractionnement-seuil-deux-jours`](syntec/conges-syntec-fractionnement-seuil-deux-jours.toml) | 1 | 0 | 2023-05-01 → ouvert | — |
| syntec | [`conges-syntec-fractionnement-seuil-un-jour`](syntec/conges-syntec-fractionnement-seuil-un-jour.toml) | 1 | 0 | 2023-05-01 → ouvert | — |
| syntec | [`maintien-anciennete-requise-annees`](syntec/maintien-anciennete-requise-annees.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-etam-jours-plein-apres-palier`](syntec/maintien-etam-jours-plein-apres-palier.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-etam-jours-plein-avant-palier`](syntec/maintien-etam-jours-plein-avant-palier.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-etam-jours-reduit-apres-palier`](syntec/maintien-etam-jours-reduit-apres-palier.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-etam-jours-reduit-avant-palier`](syntec/maintien-etam-jours-reduit-avant-palier.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-ic-jours-plein`](syntec/maintien-ic-jours-plein.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-ic-jours-reduit`](syntec/maintien-ic-jours-reduit.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-palier-etam-annees`](syntec/maintien-palier-etam-annees.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-taux-plein`](syntec/maintien-taux-plein.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`maintien-taux-reduit`](syntec/maintien-taux-reduit.toml) | 1 | 1 | 2023-05-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`minimum-conventionnel`](syntec/minimum-conventionnel.toml) | 17 | 17 | 2025-01-01 → ouvert | agent:v4-regles |
| syntec | [`modalite-2-duree-hebdomadaire-max`](syntec/modalite-2-duree-hebdomadaire-max.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`modalite-2-jours-annuels-max`](syntec/modalite-2-jours-annuels-max.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`modalite-2-seuil-minimum-pourcentage`](syntec/modalite-2-seuil-minimum-pourcentage.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`modalite-2-seuil-pass`](syntec/modalite-2-seuil-pass.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`modalite-3-jours-annuels`](syntec/modalite-3-jours-annuels.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`modalite-3-seuil-pass-multiple`](syntec/modalite-3-seuil-pass-multiple.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`modalite-3-seuil-position-2-3`](syntec/modalite-3-seuil-position-2-3.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`modalite-3-seuil-position-3-1-et-plus`](syntec/modalite-3-seuil-position-3-1-et-plus.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
| syntec | [`plancher-mensuel-fraction`](syntec/plancher-mensuel-fraction.toml) | 1 | 1 | 2024-07-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`plancher-mensuel-fraction-treizieme-mois`](syntec/plancher-mensuel-fraction-treizieme-mois.toml) | 1 | 1 | 2024-07-01 → ouvert | agent:revue-juridique-r49 |
| syntec | [`prevoyance-branche-taux`](syntec/prevoyance-branche-taux.toml) | 4 | 0 | 2013-01-01 → ouvert | — |
| syntec | [`prevoyance-cadre-garantie-employeur-t1`](syntec/prevoyance-cadre-garantie-employeur-t1.toml) | 2 | 0 | 2019-01-01 → ouvert | — |
| syntec | [`prevoyance-part-salarie-max`](syntec/prevoyance-part-salarie-max.toml) | 3 | 0 | 2013-01-01 → ouvert | — |
| syntec | [`prime-vacances-taux-minimum`](syntec/prime-vacances-taux-minimum.toml) | 1 | 0 | 2026-01-01 → ouvert | — |
<!-- index:fin -->

## Ce qui est fixé à 2027, ce qui est reporté de 2026

- **Plafonds de la sécurité sociale** : valeurs mensuelle et journalière de 2026 (4 005 € et 220 €) et de 2027 (4 075 € et 224 €) relues dans les arrêtés du 22/12/2025 et du 18/11/2026 (base JORF). Le plafond annuel (48 060 €, 48 900 €) n'est écrit dans aucun des deux arrêtés : c'est le produit 12 × valeur mensuelle ; comme le plafond horaire de 2027 (30 €), il est déduit de CSS D. 242-19, et ces valeurs déduites restent `non_validee`.
- **Taux de cotisations** (maladie, vieillesse, allocations familiales, CSA, FNAL, chômage, dialogue social, CSG, CRDS) : saisis avec une date d'effet au 01/01/2026 et sans fin. Relus le 20/12/2026 dans les articles en vigueur (bases LEGI et JORF à jour au 19/12/2026), qui n'ont pas de date de fin : c'est ce que l'on sait à cette date. Un texte de fin d'année (loi de financement, décret) arrivera par une nouvelle entrée. Le taux de l'AGS n'a pas été relu sur l'acte qui le fixe.
- **Agirc-Arrco** : 2026 et 2027 relus dans les circulaires 2025-16-SG-DRJ du 30/10/2025 et 2026-4-SG-DRJ du 19/11/2026, et dans l'ANI du 17/11/2017 (base KALI). **Apec** : valeurs de 2026 (saisies le 20/12/2026) et de 2027 lues dans ces circulaires seulement, `non_validee` (question « Apec : texte qui fixe le taux, la répartition et l'assiette de la cotisation »). Les taux de calcul des points, le pourcentage d'appel et la répartition de 2027 sont saisis d'après la circulaire 2026-4-SG-DRJ, `non_validee`.
- **SMIC** : 12,02 € au 01/01/2026, 12,31 € au 01/06/2026, 12,51 € au 01/12/2026, Mayotte 10,03 € au 01/01/2027, relus dans les décrets et l'arrêté (base JORF). Pas de relèvement métropolitain de janvier 2027 publié au 20/12/2026.
- **Valeurs 2027 sans entrée** (échec fermé, volontairement sans entrée 2027) : SMIC de référence de la RGDU (**ambigu** : la rédaction de D. 241-7 applicable en 2027, décret n° 2026-1037, art. 1er, II, 1° et art. 3, II, vise le SMIC du 01/01/2026, quand le décret n° 2026-509, art. 2, limite ces mots à 2026 ; décision du mainteneur attendue), et valeurs non publiées : titre-restaurant, forfait d'avantage en nature repas, barème d'avantage en nature logement. La liste est figée par le test `parametres_absents_au_1er_janvier_2027` (`crates/paie-referentiel/tests/parametres_2027.rs`) et suivie par l'issue « Paramètres 2027 à saisir à parution ». La grille du PAS du 01/05/2026 reste en vigueur tant que la loi de finances pour 2027 n'est pas publiée.

## Manques connus

- **Relecture humaine** : aucune. Les valeurs relues seulement sur le BOSS, urssaf.fr ou service-public.gouv.fr restent à relire sur le texte (issue « Relecture humaine des valeurs du référentiel »). Légifrance refuse les robots ; les données ouvertes de la DILA (JORF, LEGI, KALI) donnent les mêmes textes.
- **LFSS 2027 et loi de finances 2027** : non promulguées selon les sources lues. Tout taux ou seuil modifié par ces textes sera ajouté par une nouvelle entrée (`saisi_le` plus récent).
- **RGDU 2027** : Tmin, Tdelta et P lus dans D. 241-7 (sans date de fin) et tenus pour valables en 2027, alors que le SMIC de référence du même article ne l'est pas (lecture ambiguë, voir plus haut) : incohérence assumée jusqu'à la décision ; décret n° 2026-1037 (minimum de branche à la place du SMIC pour les branches listées par arrêté attendu en janvier 2027) : la liste des branches n'est pas connue, l'impact sur Syntec n'est pas établi.
- **Forfait social 2026**, **maladie Alsace-Moselle (1,30 %)**, **taux de formation et taxe d'apprentissage**, **plafond trimestriel/hebdomadaire de la sécurité sociale**, **PMSS Mayotte 2027** : non saisis (hors périmètre ou sans source lue).
- **Versement mobilité** : seuls Paris (751xx) et Montpellier (34172) sont saisis, à titre d'exemple. Le versement mobilité régional et rural (0,15 % à Montpellier depuis le 01/11/2025) relève d'une table Urssaf distincte, non reprise. L'import de la table complète est à faire.
- **AT/MP** : paramètre de portée `etablissement`, déclaré sans valeur par défaut (le taux est notifié par la Carsat). Un établissement sans taux fait échouer le calcul.
- **PAS** : grille du 01/01 au 30/04/2026 non saisie ; grille 2027 non publiée ; pas d'entrée pour la grille « DOM » autre que les trois territoires de la grille BOFiP.
- **Syntec** : grille des salaires minimaux relue dans l'accord du 26/06/2024 (base KALI) ; aucun accord ultérieur dans la base au 18/12/2026 ; seuils des modalités 2 et 3 et prime de vacances issus de sources secondaires ; prévoyance : texte de l'avenant n° 8 non lu.
- **Indemnités de rupture, apprentis, stagiaires, saisies, congés** : non couverts à ce stade.

- **Ventilations déclaratives de la DSN** (`*-part-ctp-100`, `*-complement-ctp-635`, `*-complement-ctp-430`) : répartition, entre le CTP 100 et son complément, des taux maladie et allocations familiales du bulletin, lue par `paie-dsn` à la date du fait générateur (ADR-0010). Saisie `agent:correctif-dsn`. Les compléments (6,00 % sous le CTP 635, 1,80 % sous le CTP 430) se lisent dans la table Urssaf des codes types de personnel (données ouvertes, jeu `histocodestypescsv` mis à jour le 2026-12-07) ; le guide Urssaf de la DSN dit quel CTP employer, sans donner ces taux. Les parts sous le CTP 100 (7,00 % et 3,45 %) ne sont écrites dans aucune source : elles sont déduites (taux du bulletin moins le complément) et recoupées avec le taux déplafonné du CTP 100 (13,26 % = 7,00 + 3,45 + 2,11 + 0,40 + 0,30). La somme des deux parts doit égaler le taux du bulletin (`maladie-employeur`, `allocations-familiales-employeur`) : un test le vérifie.

- **Valeur déduite** (convention) : une valeur écrite dans aucune source, obtenue par un calcul sur des valeurs sourcées, le dit dans le commentaire de son fichier et dans `source.reference` (« Valeur déduite », le calcul et la source de chaque terme). Son `publie_le` n'est pas une date de publication : c'est la date de la source la plus récente utilisée pour la déduire, marquée comme telle dans le commentaire du fichier. Aujourd'hui : les deux parts sous le CTP 100 (`publie_le = 2026-12-07`, date de mise à jour de la table des CTP).

- **Licence des données ouvertes de l'Urssaf** : la « Table CTP avec historique » (jeu `histocodestypescsv` d'open.urssaf.fr) est publiée sous **Open Database License (ODbL) 1.0**, pas sous la Licence Ouverte d'Etalab. Le dépôt n'en reprend que des valeurs isolées (taux et libellé d'une ligne), chacune avec sa source, sa date et la ligne lue ; il ne copie pas la table, ni dans `referentiel/` ni en fixture dans `fixtures/sources/`. Question ouverte : « Référentiel et DSN : licence ODbL des données ouvertes Urssaf (table des CTP, équivalence DI/DA) ».

- **Règles Catala** : paramètres `input` des règles (maintien de salaire légal et Syntec, congés payés, barème d'ancienneté Syntec, apprentis, RGDU forfait jours, APEC). Saisie `agent:i6-referentiel`, sans aucune validation. Le taux de la seconde période du maintien légal est saisi en fraction exacte `"2/3"` (ADR-0009 révision 2). Les congés payés de droit commun sont dans le domaine `conges`. Les dates d'effet suivent la version de l'article lue dans LEGI ou KALI ; les dates `publie_le` sont celles du JO du texte (loi, décret ou arrêté d'extension) relevées dans les métadonnées LEGI et KALI de la DILA. `retraite/apec-limite-pass` reste non vérifiable (ANI APEC non lu, source secondaire).

## Questions juridiques ouvertes

- « RGDU 2027 : SMIC de référence et dérogation de branche » ;
- « AGS : décision du conseil d'administration fixant le taux » ;
- « Apec : texte qui fixe le taux, la répartition et l'assiette de la cotisation » ;
- « Contribution au dialogue social : texte qui fixe le taux depuis le 16/02/2025 » ;
- « RGDU : cotisations de retraite complémentaire dans la somme des taux de l'employeur » ;
- « Syntec : coefficients des ETAM et application du salaire minimal hiérarchique » ;
- « Limite de quatre plafonds (assurance chômage, AGS, Apec) : régularisation mensuelle ou sur les cumuls » ;
- sans issue à ce jour : seuil de la modalité 2 de Syntec, grille du prélèvement à la source de 2027, valeurs de 2027 de source secondaire (forfait social).
