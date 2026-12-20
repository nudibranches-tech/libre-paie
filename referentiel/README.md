# Référentiel des paramètres (janvier 2027)

Paramètres réglementaires et conventionnels datés et sourcés, au format de l'[ADR-0009](../docs/adr/ADR-0009-format-referentiel.md) (révision 1). Un fichier TOML par paramètre : `referentiel/<domaine>/<identifiant>.toml`.

Saisie du 18/12/2026 par `agent:i5`. **Aucune valeur n'est `validee`** : aucun fichier ne contient de `[[validation]]`, le statut dérivé est donc `non_validee` partout, et aucun bulletin ne peut être émis sur ces valeurs avant relecture indépendante sur la source officielle (ADR-0007).

Vérification : `libre-paie referentiel verifier` (`just referentiel`, dans `just ci`) : schéma, décimaux, dimensions, barèmes, chevauchements, sources, annulations, statut dérivé. Le script `python3 -I scripts/verifie-referentiel.py` et ses tests (`python3 -I scripts/tests/test_verifie_referentiel.py`) restent l'oracle différentiel : `cargo test -p paie-referentiel` compare ses verdicts à ceux de la crate.

## Niveau de lecture des sources

- **source officielle lue** : toutes les sources du fichier sont des sites officiels que l'agent a ouverts lui-même (BOSS, Urssaf, BOFiP, Agirc-Arrco, service-public.gouv.fr). Cela ne vaut pas validation : Légifrance a répondu 403, donc les textes juridiques (arrêtés, décrets, articles du Code) n'ont pas été relus au Journal officiel, seulement leur reprise par le BOSS ou le BOFiP.
- **secondaire seule** : éditeur social ou site tiers (LégiSocial, juristique.org, PayFit, L'Expertise droit social, travail-industrie.com). À relire sur la source primaire.

## Index

| Domaine | Paramètre | Valeurs | Période d'effet | Sources | Statut |
|---|---|---|---|---|---|
| allegements | [`hs-deduction-forfaitaire-patronale`](allegements/hs-deduction-forfaitaire-patronale.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`hs-exoneration-ir-plafond`](allegements/hs-exoneration-ir-plafond.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`hs-reduction-salariale-taux-max`](allegements/hs-reduction-salariale-taux-max.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-at-mp-taux-imputable-max`](allegements/rgdu-at-mp-taux-imputable-max.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-forfait-jours-reference`](allegements/rgdu-forfait-jours-reference.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-heures-annuelles-reference`](allegements/rgdu-heures-annuelles-reference.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-p`](allegements/rgdu-p.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-part-retraite-complementaire-imputable`](allegements/rgdu-part-retraite-complementaire-imputable.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-seuil-sortie-multiple-smic`](allegements/rgdu-seuil-sortie-multiple-smic.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-smic-reference-horaire`](allegements/rgdu-smic-reference-horaire.toml) | 1 | 2026-01-01 → 2026-12-31 | source officielle lue | non_validee |
| allegements | [`rgdu-tdelta`](allegements/rgdu-tdelta.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| allegements | [`rgdu-tmin`](allegements/rgdu-tmin.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| avantages | [`avantage-nature-logement-1-piece`](avantages/avantage-nature-logement-1-piece.toml) | 1 | 2026-01-01 → 2026-12-31 | source officielle lue | non_validee |
| avantages | [`avantage-nature-logement-piece-supplementaire`](avantages/avantage-nature-logement-piece-supplementaire.toml) | 1 | 2026-01-01 → 2026-12-31 | source officielle lue | non_validee |
| avantages | [`avantage-nature-repas-forfait`](avantages/avantage-nature-repas-forfait.toml) | 1 | 2026-01-01 → 2026-12-31 | source officielle lue | non_validee |
| avantages | [`titre-restaurant-exoneration-max`](avantages/titre-restaurant-exoneration-max.toml) | 1 | 2026-01-01 → 2026-12-31 | source officielle lue | non_validee |
| avantages | [`titre-restaurant-participation-max`](avantages/titre-restaurant-participation-max.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| avantages | [`titre-restaurant-participation-min`](avantages/titre-restaurant-participation-min.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| chomage | [`ags-employeur`](chomage/ags-employeur.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| chomage | [`chomage-employeur`](chomage/chomage-employeur.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| chomage | [`plafond-chomage-ags-multiple-pass`](chomage/plafond-chomage-ags-multiple-pass.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| csg-crds | [`crds`](csg-crds/crds.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| csg-crds | [`csg-abattement-limite-pass`](csg-crds/csg-abattement-limite-pass.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| csg-crds | [`csg-abattement`](csg-crds/csg-abattement.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| csg-crds | [`csg-deductible`](csg-crds/csg-deductible.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| csg-crds | [`csg-non-deductible`](csg-crds/csg-non-deductible.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| divers | [`apprenti-exoneration-salariale-fraction-smic`](divers/apprenti-exoneration-salariale-fraction-smic.toml) | 1 | 2025-03-01 → ouvert | source officielle lue | non_validee |
| conges | [`conges-delai-information-mois`](conges/conges-delai-information-mois.toml) | 1 | 2024-04-24 → ouvert | source officielle lue | non_validee |
| conges | [`conges-indemnite-fraction`](conges/conges-indemnite-fraction.toml) | 1 | 2024-04-24 → ouvert | source officielle lue | non_validee |
| conges | [`conges-jours-par-mois`](conges/conges-jours-par-mois.toml) | 1 | 2016-08-10 → ouvert | source officielle lue | non_validee |
| conges | [`conges-jours-par-mois-arret-non-professionnel`](conges/conges-jours-par-mois-arret-non-professionnel.toml) | 1 | 2024-04-24 → ouvert | source officielle lue | non_validee |
| conges | [`conges-plafond-jours`](conges/conges-plafond-jours.toml) | 1 | 2016-08-10 → ouvert | source officielle lue | non_validee |
| conges | [`conges-plafond-jours-arret-non-professionnel`](conges/conges-plafond-jours-arret-non-professionnel.toml) | 1 | 2024-04-24 → ouvert | source officielle lue | non_validee |
| conges | [`conges-prise-en-compte-arrets-non-professionnels`](conges/conges-prise-en-compte-arrets-non-professionnels.toml) | 1 | 2024-04-24 → ouvert | source officielle lue | non_validee |
| conges | [`conges-report-maladie-mois`](conges/conges-report-maladie-mois.toml) | 1 | 2024-04-24 → ouvert | source officielle lue | non_validee |
| conges | [`conges-semaine-jours-ouvrables`](conges/conges-semaine-jours-ouvrables.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| conges | [`conges-fractionnement-jours-deux-jours`](conges/conges-fractionnement-jours-deux-jours.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| conges | [`conges-fractionnement-jours-un-jour`](conges/conges-fractionnement-jours-un-jour.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| conges | [`conges-fractionnement-plafond-principal-jours`](conges/conges-fractionnement-plafond-principal-jours.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| conges | [`conges-fractionnement-seuil-deux-jours`](conges/conges-fractionnement-seuil-deux-jours.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| conges | [`conges-fractionnement-seuil-un-jour`](conges/conges-fractionnement-seuil-un-jour.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| conges | [`conges-periode-prise-mois-debut`](conges/conges-periode-prise-mois-debut.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| conges | [`conges-periode-prise-mois-fin`](conges/conges-periode-prise-mois-fin.toml) | 1 | 2016-08-10 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| divers | [`maintien-legal-anciennete-requise-annees`](divers/maintien-legal-anciennete-requise-annees.toml) | 1 | 2008-06-27 → ouvert | source officielle lue | non_validee |
| divers | [`maintien-legal-annees-par-periode`](divers/maintien-legal-annees-par-periode.toml) | 1 | 2008-07-20 → ouvert | source officielle lue | non_validee |
| divers | [`maintien-legal-carence-jours`](divers/maintien-legal-carence-jours.toml) | 1 | 2008-07-20 → ouvert | source officielle lue | non_validee |
| divers | [`maintien-legal-jours-ajoutes-par-periode`](divers/maintien-legal-jours-ajoutes-par-periode.toml) | 1 | 2008-07-20 → ouvert | source officielle lue | non_validee |
| divers | [`maintien-legal-jours-par-taux-base`](divers/maintien-legal-jours-par-taux-base.toml) | 1 | 2008-05-01 → ouvert | source officielle lue | non_validee |
| divers | [`maintien-legal-jours-par-taux-max`](divers/maintien-legal-jours-par-taux-max.toml) | 1 | 2008-07-20 → ouvert | source officielle lue | non_validee |
| divers | [`maintien-legal-taux-premiere-periode`](divers/maintien-legal-taux-premiere-periode.toml) | 1 | 2008-05-01 → ouvert | source officielle lue | non_validee |
| divers | [`maintien-legal-taux-seconde-periode`](divers/maintien-legal-taux-seconde-periode.toml) | 1 | 2008-05-01 → ouvert | source officielle lue | non_validee |
| divers | [`dpae-delai-anticipation-max-jours`](divers/dpae-delai-anticipation-max-jours.toml) | 1 | 2011-08-01 → ouvert | base LEGI (DILA) lue, pas la source officielle | non_validee |
| pas | [`pas-abattement-contrats-courts`](pas/pas-abattement-contrats-courts.toml) | 1 | 2026-06-01 → ouvert | source officielle lue | non_validee |
| pas | [`pas-taux-non-personnalise`](pas/pas-taux-non-personnalise.toml) | 3 | 2026-05-01 → ouvert | source officielle lue | non_validee |
| retraite | [`aa-ceg-t1-employeur`](retraite/aa-ceg-t1-employeur.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-ceg-t1-salarie`](retraite/aa-ceg-t1-salarie.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-ceg-t2-employeur`](retraite/aa-ceg-t2-employeur.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-ceg-t2-salarie`](retraite/aa-ceg-t2-salarie.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-cet-employeur`](retraite/aa-cet-employeur.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-cet-salarie`](retraite/aa-cet-salarie.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-repartition-employeur`](retraite/aa-repartition-employeur.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| retraite | [`aa-t1-employeur`](retraite/aa-t1-employeur.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-t1-limite-pass`](retraite/aa-t1-limite-pass.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| retraite | [`aa-t1-salarie`](retraite/aa-t1-salarie.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-t2-employeur`](retraite/aa-t2-employeur.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-t2-limite-pass`](retraite/aa-t2-limite-pass.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| retraite | [`aa-t2-salarie`](retraite/aa-t2-salarie.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| retraite | [`aa-taux-appel`](retraite/aa-taux-appel.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| retraite | [`aa-taux-contractuel-t1`](retraite/aa-taux-contractuel-t1.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| retraite | [`aa-taux-contractuel-t2`](retraite/aa-taux-contractuel-t2.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| retraite | [`apec-employeur`](retraite/apec-employeur.toml) | 1 | 2027-01-01 → ouvert | secondaire seule | non_validee |
| retraite | [`apec-limite-pass`](retraite/apec-limite-pass.toml) | 1 | 2027-01-01 → ouvert | secondaire seule | non_validee |
| retraite | [`apec-salarie`](retraite/apec-salarie.toml) | 1 | 2027-01-01 → ouvert | secondaire seule | non_validee |
| securite-sociale | [`allocations-familiales-employeur`](securite-sociale/allocations-familiales-employeur.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`allocations-familiales-employeur-complement-ctp-430`](securite-sociale/allocations-familiales-employeur-complement-ctp-430.toml) | 1 | 2026-01-01 → ouvert | source officielle lue (table des CTP, données ouvertes) | non_validee |
| securite-sociale | [`allocations-familiales-employeur-part-ctp-100`](securite-sociale/allocations-familiales-employeur-part-ctp-100.toml) | 1 | 2026-01-01 → ouvert | déduite (taux du bulletin moins le complément), recoupée avec la table des CTP | non_validee |
| securite-sociale | [`at-mp-taux`](securite-sociale/at-mp-taux.toml) | 0 | — | déclaration sans valeur | non_validee |
| securite-sociale | [`contribution-dialogue-social`](securite-sociale/contribution-dialogue-social.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`csa-employeur`](securite-sociale/csa-employeur.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`fnal-employeur`](securite-sociale/fnal-employeur.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`forfait-social-prevoyance`](securite-sociale/forfait-social-prevoyance.toml) | 1 | 2027-01-01 → ouvert | secondaire seule | non_validee |
| securite-sociale | [`forfait-social-retraite-supplementaire`](securite-sociale/forfait-social-retraite-supplementaire.toml) | 1 | 2027-01-01 → ouvert | secondaire seule | non_validee |
| securite-sociale | [`maladie-employeur`](securite-sociale/maladie-employeur.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`maladie-employeur-complement-ctp-635`](securite-sociale/maladie-employeur-complement-ctp-635.toml) | 1 | 2026-01-01 → ouvert | source officielle lue (table des CTP, données ouvertes) | non_validee |
| securite-sociale | [`maladie-employeur-part-ctp-100`](securite-sociale/maladie-employeur-part-ctp-100.toml) | 1 | 2026-01-01 → ouvert | déduite (taux du bulletin moins le complément), recoupée avec la table des CTP | non_validee |
| securite-sociale | [`pass`](securite-sociale/pass.toml) | 2 | 2026-01-01 → ouvert | mixte | non_validee |
| securite-sociale | [`plafond-horaire-ss`](securite-sociale/plafond-horaire-ss.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`plafond-journalier-ss`](securite-sociale/plafond-journalier-ss.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`pmss`](securite-sociale/pmss.toml) | 2 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`versement-mobilite`](securite-sociale/versement-mobilite.toml) | 21 | 2011-06-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`vieillesse-deplafonnee-employeur`](securite-sociale/vieillesse-deplafonnee-employeur.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`vieillesse-deplafonnee-salarie`](securite-sociale/vieillesse-deplafonnee-salarie.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`vieillesse-plafonnee-employeur`](securite-sociale/vieillesse-plafonnee-employeur.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| securite-sociale | [`vieillesse-plafonnee-salarie`](securite-sociale/vieillesse-plafonnee-salarie.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| smic | [`duree-legale-hebdomadaire`](smic/duree-legale-hebdomadaire.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| smic | [`duree-legale-mensuelle`](smic/duree-legale-mensuelle.toml) | 1 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| smic | [`smic-horaire`](smic/smic-horaire.toml) | 7 | 2026-01-01 → ouvert | source officielle lue | non_validee |
| syntec | [`conges-anciennete-jours`](syntec/conges-anciennete-jours.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`conges-ratio-ouvres-ouvrables`](syntec/conges-ratio-ouvres-ouvrables.toml) | 1 | 2023-05-01 → ouvert | base KALI (DILA) lue, pas la source officielle | non_validee |
| syntec | [`conges-syntec-fractionnement-jours-deux-jours`](syntec/conges-syntec-fractionnement-jours-deux-jours.toml) | 1 | 2023-05-01 → ouvert | base KALI (DILA) lue, pas la source officielle | non_validee |
| syntec | [`conges-syntec-fractionnement-jours-un-jour`](syntec/conges-syntec-fractionnement-jours-un-jour.toml) | 1 | 2023-05-01 → ouvert | base KALI (DILA) lue, pas la source officielle | non_validee |
| syntec | [`conges-syntec-fractionnement-plafond-principal-jours`](syntec/conges-syntec-fractionnement-plafond-principal-jours.toml) | 1 | 2023-05-01 → ouvert | base KALI (DILA) lue, pas la source officielle | non_validee |
| syntec | [`conges-syntec-fractionnement-seuil-deux-jours`](syntec/conges-syntec-fractionnement-seuil-deux-jours.toml) | 1 | 2023-05-01 → ouvert | base KALI (DILA) lue, pas la source officielle | non_validee |
| syntec | [`conges-syntec-fractionnement-seuil-un-jour`](syntec/conges-syntec-fractionnement-seuil-un-jour.toml) | 1 | 2023-05-01 → ouvert | base KALI (DILA) lue, pas la source officielle | non_validee |
| syntec | [`maintien-anciennete-requise-annees`](syntec/maintien-anciennete-requise-annees.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-etam-jours-plein-apres-palier`](syntec/maintien-etam-jours-plein-apres-palier.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-etam-jours-plein-avant-palier`](syntec/maintien-etam-jours-plein-avant-palier.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-etam-jours-reduit-apres-palier`](syntec/maintien-etam-jours-reduit-apres-palier.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-etam-jours-reduit-avant-palier`](syntec/maintien-etam-jours-reduit-avant-palier.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-ic-jours-plein`](syntec/maintien-ic-jours-plein.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-ic-jours-reduit`](syntec/maintien-ic-jours-reduit.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-palier-etam-annees`](syntec/maintien-palier-etam-annees.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-taux-plein`](syntec/maintien-taux-plein.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`maintien-taux-reduit`](syntec/maintien-taux-reduit.toml) | 1 | 2023-05-01 → ouvert | source officielle lue | non_validee |
| syntec | [`minimum-conventionnel`](syntec/minimum-conventionnel.toml) | 17 | 2025-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-2-duree-hebdomadaire-max`](syntec/modalite-2-duree-hebdomadaire-max.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-2-jours-annuels-max`](syntec/modalite-2-jours-annuels-max.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-2-seuil-minimum-pourcentage`](syntec/modalite-2-seuil-minimum-pourcentage.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-2-seuil-pass`](syntec/modalite-2-seuil-pass.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-3-jours-annuels`](syntec/modalite-3-jours-annuels.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-3-seuil-pass-multiple`](syntec/modalite-3-seuil-pass-multiple.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-3-seuil-position-2-3`](syntec/modalite-3-seuil-position-2-3.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`modalite-3-seuil-position-3-1-et-plus`](syntec/modalite-3-seuil-position-3-1-et-plus.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`plancher-mensuel-fraction`](syntec/plancher-mensuel-fraction.toml) | 1 | 2024-07-01 → ouvert | source officielle lue | non_validee |
| syntec | [`plancher-mensuel-fraction-treizieme-mois`](syntec/plancher-mensuel-fraction-treizieme-mois.toml) | 1 | 2024-07-01 → ouvert | source officielle lue | non_validee |
| syntec | [`prevoyance-branche-taux`](syntec/prevoyance-branche-taux.toml) | 4 | 2013-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`prevoyance-cadre-garantie-employeur-t1`](syntec/prevoyance-cadre-garantie-employeur-t1.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |
| syntec | [`prevoyance-part-salarie-max`](syntec/prevoyance-part-salarie-max.toml) | 1 | 2026-07-01 → ouvert | secondaire seule | non_validee |
| syntec | [`prime-vacances-taux-minimum`](syntec/prime-vacances-taux-minimum.toml) | 1 | 2026-01-01 → ouvert | secondaire seule | non_validee |

## Ce qui est fixé à 2027, ce qui est reporté de 2026

- **Plafonds de la sécurité sociale** : PMSS 4 075 € et plafond journalier 224 € (arrêté du 18/11/2026, JO du 28/11/2026). Le PASS 2027 (48 900 €) et le plafond horaire 2027 (30 €) sont déduits de CSS D. 242-19 : 12 × PMSS, et 12 × PMSS / 1 607 h arrondi à l'euro.
- **Taux de cotisations** (maladie, vieillesse, allocations familiales, CSA, FNAL, chômage, AGS, dialogue social, CSG, CRDS) : saisis avec une date d'effet au 01/01/2026 et sans fin, comme dans la table des paramètres du BOSS. Leur reconduction en 2027 est confirmée par LégiSocial (source secondaire), non par un texte officiel de 2027.
- **Agirc-Arrco** : 2026 lu dans le PDF Chiffr'Agirc-Arrco 2026 ; taux effectifs 2027 repris de LégiSocial, puis taux de calcul des points, pourcentage d'appel et répartition 2027 saisis d'après la circulaire 2026-4-SG-DRJ du 19/11/2026 (lue le 20/12/2026).
- **SMIC** : 12,51 €/h depuis le 01/12/2026 (BOSS), Mayotte 10,03 € au 01/01/2027. Pas de revalorisation métropolitaine de janvier 2027 publiée.
- **Valeurs 2027 sans entrée** (échec fermé, volontairement sans entrée 2027) : SMIC de référence de la RGDU (**ambigu** : la rédaction de D. 241-7 applicable en 2027, décret n° 2026-1037, art. 1er, II, 1° et art. 3, II, vise le SMIC du 01/01/2026, quand le décret n° 2026-509, art. 2, limite ces mots à 2026 ; décision du mainteneur attendue), et valeurs non publiées : titre-restaurant, forfait d'avantage en nature repas, barème d'avantage en nature logement. La liste est figée par le test `parametres_absents_au_1er_janvier_2027` (`crates/paie-referentiel/tests/parametres_2027.rs`) et suivie par l'issue « Paramètres 2027 à saisir à parution ». La grille du PAS du 01/05/2026 reste en vigueur tant que la loi de finances pour 2027 n'est pas publiée.

## Manques connus

- **Aucune relecture primaire** : toutes les valeurs restent à valider par un relecteur indépendant. Légifrance (403) et PISTE n'ont pas été utilisables.
- **LFSS 2027 et loi de finances 2027** : non promulguées selon les sources lues. Tout taux ou seuil modifié par ces textes sera ajouté par une nouvelle entrée (`saisi_le` plus récent).
- **RGDU 2027** : Tmin, Tdelta et P lus dans D. 241-7 (sans date de fin) et tenus pour valables en 2027, alors que le SMIC de référence du même article ne l'est pas (lecture ambiguë, voir plus haut) : incohérence assumée jusqu'à la décision ; décret n° 2026-1037 (minimum de branche à la place du SMIC pour les branches listées par arrêté attendu en janvier 2027) : la liste des branches n'est pas connue, l'impact sur Syntec n'est pas établi.
- **Forfait social 2026**, **APEC 2026**, **maladie Alsace-Moselle (1,30 %)**, **taux de formation et taxe d'apprentissage**, **plafond trimestriel/hebdomadaire de la sécurité sociale**, **PMSS Mayotte 2027** : non saisis (hors périmètre ou sans source lue).
- **Versement mobilité** : seuls Paris (751xx) et Montpellier (34172) sont saisis, à titre d'exemple. Le versement mobilité régional et rural (0,15 % à Montpellier depuis le 01/11/2025) relève d'une table Urssaf distincte, non reprise. L'import de la table complète est à faire.
- **AT/MP** : paramètre de portée `etablissement`, déclaré sans valeur par défaut (le taux est notifié par la Carsat). Un établissement sans taux fait échouer le calcul.
- **PAS** : grille du 01/01 au 30/04/2026 non saisie ; grille 2027 non publiée ; pas d'entrée pour la grille « DOM » autre que les trois territoires de la grille BOFiP.
- **Syntec** : minima 2025 relevés sur un site tiers (l'accord n'a pas été lu) ; aucune revalorisation 2026 ou 2027 publiée ; seuils des modalités 2 et 3 et prime de vacances issus de sources secondaires ; prévoyance : texte de l'avenant n° 8 non lu.
- **Indemnités de rupture, apprentis, stagiaires, saisies, congés** : non couverts à ce stade.

- **Ventilations déclaratives de la DSN** (`*-part-ctp-100`, `*-complement-ctp-635`, `*-complement-ctp-430`) : répartition, entre le CTP 100 et son complément, des taux maladie et allocations familiales du bulletin, lue par `paie-dsn` à la date du fait générateur (ADR-0010). Saisie `agent:correctif-dsn`. Les compléments (6,00 % sous le CTP 635, 1,80 % sous le CTP 430) se lisent dans la table Urssaf des codes types de personnel (données ouvertes, jeu `histocodestypescsv` mis à jour le 2026-12-07) ; le guide Urssaf de la DSN dit quel CTP employer, sans donner ces taux. Les parts sous le CTP 100 (7,00 % et 3,45 %) ne sont écrites dans aucune source : elles sont déduites (taux du bulletin moins le complément) et recoupées avec le taux déplafonné du CTP 100 (13,26 % = 7,00 + 3,45 + 2,11 + 0,40 + 0,30). La somme des deux parts doit égaler le taux du bulletin (`maladie-employeur`, `allocations-familiales-employeur`) : un test le vérifie.

- **Valeur déduite** (convention) : une valeur écrite dans aucune source, obtenue par un calcul sur des valeurs sourcées, le dit dans le commentaire de son fichier et dans `source.reference` (« Valeur déduite », le calcul et la source de chaque terme). Son `publie_le` n'est pas une date de publication : c'est la date de la source la plus récente utilisée pour la déduire, marquée comme telle dans le commentaire du fichier. Aujourd'hui : les deux parts sous le CTP 100 (`publie_le = 2026-12-07`, date de mise à jour de la table des CTP).

- **Licence des données ouvertes de l'Urssaf** : la « Table CTP avec historique » (jeu `histocodestypescsv` d'open.urssaf.fr) est publiée sous **Open Database License (ODbL) 1.0**, pas sous la Licence Ouverte d'Etalab. Le dépôt n'en reprend que des valeurs isolées (taux et libellé d'une ligne), chacune avec sa source, sa date et la ligne lue ; il ne copie pas la table, ni dans `referentiel/` ni en fixture dans `fixtures/sources/`. Question ouverte : « Référentiel et DSN : licence ODbL des données ouvertes Urssaf (table des CTP, équivalence DI/DA) ».

- **Règles Catala** : paramètres `input` des règles (maintien de salaire légal et Syntec, congés payés, barème d'ancienneté Syntec, apprentis, RGDU forfait jours, APEC). Saisie `agent:i6-referentiel`, sans aucune validation. Le taux de la seconde période du maintien légal est saisi en fraction exacte `"2/3"` (ADR-0009 révision 2). Les congés payés de droit commun sont dans le domaine `conges`. Les dates d'effet suivent la version de l'article lue dans LEGI ou KALI ; les dates `publie_le` sont celles du JO du texte (loi, décret ou arrêté d'extension) relevées dans les métadonnées LEGI et KALI de la DILA. `retraite/apec-limite-pass` reste non vérifiable (ANI APEC non lu, source secondaire).

## Contradictions entre sources (questions juridiques ouvertes)

Questions ouvertes : coefficient ETAM 1.1, seuil de la modalité 2, SMIC et RGDU 2027, grille PAS 2027, valeurs 2027 de source secondaire.
