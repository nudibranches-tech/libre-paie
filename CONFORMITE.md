# Conformité

*Mis à jour le 2026-12-20.*

**Aucun bulletin n'est émissible à ce jour** : chaque calcul utilise des règles marquées NV dans
`regles/README.md` (au moins `Arrondis`, Agirc-Arrco, montant net social, PAS, `TauxRgdu`,
protection sociale complémentaire), le périmètre obligatoire n'est pas entièrement calculé
(formation professionnelle, taxe d'apprentissage) et des valeurs du référentiel restent
`non_validee`. Le moteur le dit dans `motifs_non_emissible`.

## Règles prouvées
Une ligne est un **énoncé borné** (ADR-0021) : ce qui est écrit dans la première colonne, rien de plus. Chaque test cité compare le moteur ou le référentiel à un attendu **tiré de la source primaire**, relue le jour indiqué dans les données ouvertes de la DILA (Journal officiel, codes, conventions) ou dans le document de l'organisme qui fixe la valeur ; un relecteur indépendant a refait les calculs sans le moteur. Chaque ligne nomme ses paramètres du référentiel : ils sont tous `validee`, relus sur la source primaire (la garde automatique le vérifie).

**L'arrondi au centime d'une ligne est hors de la preuve** : aucun texte lu ne le fixe (question juridique « Arrondi au centime des lignes du bulletin : aucun texte ne fixe la règle »). Un test n'attend un montant que si le produit de l'assiette par le taux tombe juste ; sinon il vérifie l'assiette et le taux. **Aucun bulletin n'est émissible pour autant** : chaque bulletin passe par des règles NV et des écarts connus, listés plus bas.

Sauf mention contraire, les cas de moteur sont ceux d'un salarié Syntec (cadre ou ETAM) en décembre 2026, entré le premier jour du mois, sans cumul antérieur.

| Règle prouvée | Source primaire | Consultée le | Tests | Paramètres du référentiel (tous `validee`) | Champ d'application et statut (`regles/README.md`) | Hors de la preuve | Recalcul et revue |
|---|---|---|---|---|---|---|---|
| Plafond de la sécurité sociale : 4 005 € par mois et 220 € par jour en 2026, 4 075 € et 224 € en 2027 ; pour un mois entier à temps plein, le plafond de la paie est la valeur mensuelle | arrêté du 22/12/2025 (JORFTEXT000053143451), art. 1 ; arrêté du 18/11/2026 (JORFTEXT000055159295), art. 1 ; CSS R. 242-2 I | 2026-12-20 | `regle_plafond_2026_et_2027_valeurs_des_arretes`, `regle_plafond_mensuel_2026_mois_complet` | `pmss`, `plafond-journalier-ss` | `PlafondPeriode` (NV : entrée, sortie, temps partiel, absences) | plafond réduit (entrée ou sortie en cours de mois, temps partiel, absence non rémunérée, activité partielle) et son arrondi ; plafond annuel (valeur déduite, non validée) ; Mayotte | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Maladie : 13 % à la charge de l'employeur sur toute la rémunération, sans taux réduit depuis le 01/01/2026 | CSS D. 242-3 ; L. 241-2-1 abrogé au 01/01/2026 | 2026-12-20 | `regle_maladie_13_pour_cent_sur_la_totalite`, `regle_taux_de_securite_sociale_valeurs_des_decrets` | `maladie-employeur` | `CotisationsLegales` (NV pour d'autres lignes : Agirc-Arrco sur les cumuls, apprenti) | Alsace-Moselle ; personnes de CSS L. 131-9 (part salariale) ; apprentis | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Vieillesse : 6,9 % (salarié) et 8,55 % (employeur) dans la limite du plafond ; 0,40 % et 2,11 % sur toute la rémunération | CSS D. 242-4 (tableau « à compter du 1er janvier 2026 »), L. 241-3, R. 242-2 I | 2026-12-20 | `regle_vieillesse_plafonnee_dans_la_limite_du_plafond`, `regle_vieillesse_deplafonnee_sur_la_totalite`, `regle_taux_de_securite_sociale_valeurs_des_decrets` | `vieillesse-plafonnee-salarie`, `vieillesse-plafonnee-employeur`, `vieillesse-deplafonnee-salarie`, `vieillesse-deplafonnee-employeur` | `CotisationsLegales` (NV pour d'autres lignes : Agirc-Arrco sur les cumuls, apprenti) | plafond réduit ; apprentis | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Régularisation progressive : la tranche 1 et la tranche 2 d'un mois se calculent sur la masse des rémunérations depuis l'embauche, dans la limite de la somme des plafonds | CSS R. 242-2 II ; ANI du 17/11/2017, art. 44 | 2026-12-20 | `regle_regularisation_progressive_des_tranches` | `pmss`, `aa-t1-limite-pass`, `aa-t2-limite-pass` | `AssietteCumulee` (NV pour la limite de quatre plafonds) | limite de quatre plafonds (assurance chômage, AGS, Apec) sur les cumuls ; CET quand la rémunération franchit le plafond en cours d'année ; changement d'année ; plusieurs contrats | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Allocations familiales : 5,25 % à la charge de l'employeur sur toute la rémunération, sans taux réduit depuis le 01/01/2026 | CSS L. 241-6 1°, D. 241-3-1 ; L. 241-6-1 abrogé au 01/01/2026 | 2026-12-20 | `regle_allocations_familiales_5_25_pour_cent_sans_taux_reduit`, `regle_taux_de_securite_sociale_valeurs_des_decrets` | `allocations-familiales-employeur` | `CotisationsLegales` (NV pour d'autres lignes : Agirc-Arrco sur les cumuls, apprenti) | réductions spécifiques restées sous l'ancien régime (loi n° 2025-199, art. 18, IX) | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| CSG et CRDS sur les salaires : réduction de 1,75 % pour frais professionnels, limitée à la part de la rémunération inférieure à quatre plafonds ; CSG 9,2 % dont 6,8 points déductibles ; CRDS 0,5 % | CSS L. 136-2 I, L. 136-8 I 1° ; CGI 154 quinquies I ; ordonnance n° 96-50 du 24/01/1996, art. 14 et 19 | 2026-12-20 | `regle_csg_crds_reduction_de_1_75_pour_cent_sous_quatre_plafonds`, `regle_csg_crds_taux_et_reduction_valeurs_des_textes` | `csg-deductible`, `csg-non-deductible`, `crds`, `csg-abattement`, `csg-abattement-limite-pass` | `AssietteCsgCrds` (NV : limite de quatre plafonds sur les cumuls), `CotisationsLegales` (NV pour d'autres lignes : Agirc-Arrco sur les cumuls, apprenti) | limite de quatre plafonds appréciée sur les cumuls de l'année ; contributions patronales de prévoyance et de santé dans l'assiette (règle `ProtectionSocialeComplementaire`, NV : données du test) ; revenus de remplacement ; apprentis | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Assurance chômage : 4 % à la charge de l'employeur, sur la rémunération dans la limite de quatre plafonds ; AGS : même assiette | convention du 15/11/2024 relative à l'assurance chômage, art. 4, § 1er et art. 11, § 3, et règlement général, art. 49 et 50-1 (agréés par arrêté du 19/12/2024) ; C. trav. L. 3253-18 | 2026-12-20 | `regle_chomage_4_pour_cent_et_assiette_ags_sous_quatre_plafonds`, `regle_chomage_valeurs_de_la_convention_du_15_novembre_2024` | `chomage-employeur`, `plafond-chomage-ags-multiple-pass` | `CotisationsLegales` (NV pour d'autres lignes : Agirc-Arrco sur les cumuls, apprenti), `AssietteCumulee` (NV pour la limite de quatre plafonds) | **taux de l'AGS** (0,25 % lu sur la fiche de l'Unédic ; décision du conseil d'administration de l'AGS non lue) ; régularisation de la limite sur les cumuls (question juridique ouverte) ; **taux modulé des articles 50-2 à 51 du règlement (bonus-malus), que le moteur ne calcule pas** ; contrats d'usage, intermittents, Mayotte | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Agirc-Arrco : tranche 1 jusqu'au plafond (3,15 % salarié, 4,72 % employeur ; CEG 0,86 % et 1,29 %) ; tranche 2 du plafond à huit plafonds (8,64 % et 12,95 % ; CEG 1,08 % et 1,62 %), en 2026 et en 2027 | ANI du 17/11/2017, art. 32, 35 à 38 ; circulaires Agirc-Arrco 2025-16-SG-DRJ du 30/10/2025 et 2026-4-SG-DRJ du 19/11/2026 | 2026-12-20 | `regle_agirc_arrco_tranche_1_et_ceg`, `regle_agirc_arrco_tranche_2_de_un_a_huit_plafonds`, `regle_agirc_arrco_valeurs_des_circulaires_2026_et_2027` | `aa-t1-salarie`, `aa-t1-employeur`, `aa-t2-salarie`, `aa-t2-employeur`, `aa-ceg-t1-salarie`, `aa-ceg-t1-employeur`, `aa-ceg-t2-salarie`, `aa-ceg-t2-employeur`, `aa-t1-limite-pass`, `aa-t2-limite-pass` | `CotisationsLegales` (NV pour d'autres lignes : Agirc-Arrco sur les cumuls, apprenti) | taux ou assiettes supérieurs d'une obligation antérieure au 02/01/1993 et répartition dérogatoire (ANI, art. 32, 35, 39) ; apprentis ; aucun calcul du moteur en 2027 (voir RGDU) | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Agirc-Arrco, CET : 0,14 % (salarié) et 0,21 % (employeur) sur les tranches 1 et 2, due seulement si la rémunération dépasse le plafond | ANI du 17/11/2017, art. 37 ; circulaire Agirc-Arrco 2025-16-SG-DRJ | 2026-12-20 | `regle_agirc_arrco_cet_si_le_salaire_excede_la_tranche_1` | `aa-cet-salarie`, `aa-cet-employeur` | `CotisationsLegales` (NV pour d'autres lignes : Agirc-Arrco sur les cumuls, apprenti) | CET quand la rémunération cumulée franchit le plafond en cours d'année (lecture sur les cumuls, question juridique ouverte) | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| RGDU 2026, salarié à temps plein présent tout le mois : coefficient = Tmin + Tdelta × [(1/2) × (3 × SMIC / rémunération − 1)]^1,75, arrondi au dix-millième le plus proche ; Tmin 0,0200 ; Tdelta 0,3781 (moins de 50 salariés) ou 0,3821 ; valeur maximale Tmin + Tdelta au SMIC ; aucune réduction à partir de trois SMIC ; SMIC de référence 12,02 € l'heure ; réduction du mois = rémunération × coefficient | CSS L. 241-13 II et III, D. 241-7 I à IV (version du 11/11/2026), D. 241-2-4, D. 241-8 ; décret n° 2025-1228 du 17/12/2025, art. 1 | 2026-12-20 | `regle_rgdu_coefficient_et_montant`, `regle_rgdu_valeur_maximale_au_smic`, `regle_rgdu_nulle_a_partir_de_trois_smic`, `regle_rgdu_parametres_du_decret` | `rgdu-tmin`, `rgdu-tdelta`, `rgdu-p`, `rgdu-seuil-sortie-multiple-smic`, `rgdu-smic-reference-horaire`, `rgdu-heures-annuelles-reference`, `rgdu-forfait-jours-reference`, `rgdu-at-mp-taux-imputable-max` | `CoefficientRgdu`, `RgduMois`, `SmicReferenceMois` (NV pour les branches), `TauxRgdu` (NV) | **année 2027** (aucun SMIC de référence : échec fermé, question juridique ouverte) ; dérogation de branche (L. 241-13 III bis) ; temps partiel, forfait en jours de moins de 218 jours, absence, heures supplémentaires ; régularisation sur plusieurs mois ; Tdelta réduit quand les taux de l'employeur sont inférieurs ; répartition entre l'Urssaf et la retraite complémentaire ; **hypothèse des cas** : la somme des taux de l'employeur atteint Tmin + Tdelta, avec 6,01 % de retraite complémentaire (question « RGDU : cotisations de retraite complémentaire dans la somme des taux de l'employeur ») ; arrondi au centime de la fraction mensuelle du SMIC (1 823,03 € selon la notice du décret) : les cas donnent le même coefficient avec ou sans cet arrondi | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| SMIC horaire brut en métropole : 12,02 € du 01/01/2026, 12,31 € du 01/06/2026, 12,51 € du 01/12/2026 | décret n° 2025-1228 du 17/12/2025 ; arrêté du 22/05/2026 ; décret n° 2026-1082 du 25/11/2026 | 2026-12-20 | `regle_smic_horaire_valeurs_et_dates_des_textes` | `smic-horaire` | valeur du référentiel, sans champ d'application | la garantie de rémunération au SMIC n'est pas appliquée par le moteur (assiette de C. trav. D. 3231-6 non formalisée) ; relèvement de janvier 2027 non publié au 20/12/2026 | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |
| Salaires minimaux hiérarchiques Syntec (IDCC 1486) : grille mensuelle de l'accord du 26/06/2024, en vigueur depuis le 01/01/2025 (ETAM de 1 815 € à 2 490 €, ingénieurs et cadres de 2 135 € à 5 755 €) | accord du 26/06/2024, art. 3 et annexe (KALIARTI000050228709, KALIARTI000050228718) ; arrêté d'extension du 08/11/2024 (JO du 27/11/2024) | 2026-12-20 | `regle_minima_syntec_grille_de_l_accord_du_26_juin_2024` | `minimum-conventionnel` | valeur du référentiel ; `MinimumHierarchique` (NV) pour l'application | **le moteur ne contrôle pas le salaire minimal** : la grille est prouvée, pas son application (assiette de l'article 7.1, plancher de 95 % ou 92 %, prorata) ; coefficients des ETAM (question « Syntec : coefficients des ETAM et application du salaire minimal hiérarchique ») ; SMIC supérieur au minimum des premières positions des ETAM | recalcul indépendant du 2026-12-20 ; revue juridique du 2026-12-20 (sur la PR qui ajoute la ligne) : conforme |

## Règles vérifiées sur des cas, non validées
Le statut vient du tableau « État des règles » de `regles/README.md` (un test vérifie la
concordance). « Recalcul indépendant » : cas refait à la main par un relecteur. « Avis de
lecture » : règle lue sans recalcul de cas.

| Règle | Champs d'application | Statut (`regles/README.md`) | Tests | Recalcul indépendant | Avis de lecture |
|---|---|---|---|---|---|
| Cotisations de sécurité sociale, chômage, AGS, dialogue social, versement mobilité | `CotisationsLegales` | NV (Agirc-Arrco) | `regle_golden_*` | cas 03, 05, 07 (revue juridique 1) ; cas 09 (revue juridique 2) ; cas 01, 02 (revue de code) | revue juridique 2 : assiettes et ordre conformes ; taux relus sur leur source le 2026-12-20 (voir « Règles prouvées ») |
| Plafond de la période : entrée, sortie, jours d'arrêt non rémunérés | `PlafondPeriode` | NV | `regle_golden_entree_en_cours_de_mois`, `regle_golden_sortie_solde_conges`, `maladie_sans_maintien_reduit_le_plafond_et_refus` | cas 03 (revue juridique 1) ; cas 09 (revue juridique 2) | revue juridique 2 |
| Plafond du temps partiel | `PlafondPeriode` | NV | `regle_golden_temps_partiel` | aucun (cas 04 : aucun avis juridique) | revue juridique 2 (BOSS § 760) |
| Tranches, CET et abattement CSG sur les cumuls | `AssietteCumulee`, `AssietteCsgCrds` | NV | `regle_golden_sortie_solde_conges`, `regle_golden_cadre_au_dessus_de_4_plafonds` | cas 09 (revue juridique 2) ; cas 10 : aucun avis juridique | revue juridique 2 (NC2, NC5) |
| RGDU : SMIC de référence, taux, coefficient, montant, ventilation | `SmicReferenceMois`, `TauxRgdu`, `CoefficientRgdu`, `RgduMois`, `VentilationRgdu` | NV (`SmicReferenceMois`, `TauxRgdu`) | `regle_golden_etam_35h_au_smic`, `regle_golden_sortie_solde_conges` | cas 03, 05, 07 (revue juridique 1) ; cas 09 (revue juridique 2) ; cas 02 (revue de code) | revue juridique 2 |
| Réduction salariale des heures supplémentaires | `ReductionSalariale` | É T R (revue juridique en attente) | `regle_golden_heures_supplementaires` | aucun (cas 06 : aucun avis juridique) | revue juridique 2 (BOSS HS § 350 à 480) |
| Maintien de salaire Syntec et légal | `MaintienSalaire` | NV | `regle_golden_arret_maladie_maintien_syntec` | cas 05 (revue juridique 1) | revue juridique 2 |
| Indemnité de congés payés, dixième ou maintien | `IndemniteConges` | NV | `regle_golden_conges_dixieme`, `regle_golden_conges_maintien`, `regle_golden_sortie_solde_conges`, `regle_reprise_conges_reproduit_les_bulletins_de_reference_07_et_08`, `regle_indemnite_non_diluee_par_l_anciennete` | cas 07 (revue juridique 1) ; cas 09 (revue juridique 2) ; cas 08 : aucun avis juridique | — |
| Congés d'ancienneté Syntec | `CongesAnciennete` (CCN 5.1, 2.) | NV | `regle_anciennete_syntec_paliers_a_la_date_d_ouverture`, `regle_cloture_de_mai_attribue_l_anciennete` | aucun (attendus de l'auteur) | — |
| Protection sociale complémentaire : prévoyance (taux du contrat du dossier, tranches 1 et 2), frais de santé (forfait du contrat), forfait social, CSG et CRDS sur les contributions patronales, part patronale de santé au net imposable ; planchers et limites contrôlés, refus au-delà | `ProtectionSocialeComplementaire` | NV | `regle_golden_*` (10 cas recalculés), `regle_psc_*` (13 tests de bout en bout), `TestPscNonCadre`, `TestPscCadre`, `TestPscPlanchers`, `TestPscLimites`, `regle_dsn_montant_net_verse_avant_pas` | cas 01 (cadre) et 02 (ETAM) recalculés par un relecteur indépendant, hors du moteur, avant la revue de la PR ; revue juridique à faire | — |
| Versement santé, échec fermé : refus du salarié qui peut relever du versement santé au lieu du régime collectif de frais de santé (contrat à durée déterminée de trois mois au plus, durée du travail prévue au contrat de quinze heures par semaine au plus, bornes comprises) et du contrat dont la nature, le terme ou la durée hebdomadaire d'un temps partiel manque ; le versement n'est pas calculé | `ChampVersementSante` | É T R (revue juridique en attente) | `regle_versement_sante_*` (9 tests de bout en bout, `crates/paie-moteur/tests/versement_sante.rs`), 14 tests Catala (`regles/tests/test_versement_sante.catala_fr`) | aucun (attendus de l'auteur, tirés de CSS D. 911-7 et des accords Syntec) | — |

## Congés payés (`paie-conges`) : écarts connus
Rien n'est conforme : les règles `AcquisitionConges`, `ReportMaladie`, `IndemniteConges`, `PeriodePrise`, `Fractionnement`, `EquivalenceOuvres` sont NV (`regles/README.md`) et toutes les valeurs de `referentiel/conges/` et des paramètres Syntec de congés sont `non_validee`. Écarts :
- **Congés d'ancienneté Syntec (5.1, 2.)** : attribués par l'acquisition du mois d'ouverture de la période de prise (1er mai), selon l'ancienneté à cette date, à la période de référence qui la contient ; lecture à confirmer (question « Congés d'ancienneté Syntec (CCN 5.1, 2.) : ancienneté dans l'entreprise, rattachement et unité »). Échec fermé : date d'ancienneté non déclarée (aucune valeur par défaut), dossier en jours ouvrables ou autre période de référence quand des jours sont dus, jours supplémentaires déjà repris.
- Indemnité : les jours supplémentaires (fractionnement, ancienneté) ne diluent pas le dixième (L. 3141-24 I, dernier alinéa), même lecture pour les deux.
- Fractionnement : accord d'entreprise ou de convention qui l'adapte (L. 3141-22, Syntec 5.1, 3.) refusé ; fraction continue de douze jours et limite « au delà du douzième jour » non traitées ; lecture des jours principaux au-delà de 24 (20 ouvrés pour Syntec) NV (question juridique ouverte : fractionnement).
- Équivalence jours ouvrés / ouvrables : Syntec 5/6 (CCN 5.1, 1.) ; hors Syntec, choix du dossier sous un plancher NV (question juridique ouverte : rapport ouvrés / ouvrables).
- Échéance ordinaire d'un exercice (fin de l'exercice suivant), perte et restitution à la reprise : lectures non sourcées (question juridique ouverte : échéance et report).
- Obligation d'information au retour d'arrêt (L. 3141-19-3) : le délai est calculé, aucun contenu n'est produit pour le bulletin.
- Les variables de congés pour le moteur portent leurs valeurs `non_validee` (`VariablesCongesMois::emissible`) ; le moteur ne lit qu'un lot par mois (`docs/dev/demandes-de-contrat/paie-conges.md`).
- Serveur (ADR-0020) : un congé payé validé est repris par le bulletin dans un **cas couvert fermé** ; tout autre cas refuse le calcul du salarié (congé sans solde, événement familial, prise sur la période de référence en cours, deux périodes de référence dans un mois, rémunérations de référence incomplètes, temps partiel, autre absence ou arrêt dans le mois). Points à confirmer (question « Congés payés : assiette de la rémunération de référence, maintien pendant le congé et mois incomplets (L. 3141-24) ») : rémunération de référence limitée au salaire, à l'absence et à l'indemnité de congés payés (tout autre élément rend la période non indemnisable) ; maintien = salaire de base du mois × jours ouvrés de congé ÷ jours ouvrés du mois, arrondi au centime (méthode des unités réelles du moteur, arrondi non sourcé). Les compteurs affichés sont ceux de `paie-conges`, donc non validés eux aussi.
- Acquisition hors du contrat : refusée par `paie-conges` pour un mois entièrement antérieur à l'entrée ou postérieur à la sortie (L. 3141-3, « par mois de travail effectif chez le même employeur » ; `regle_aucune_acquisition_hors_du_contrat_l3141_3`) ; une donnée de démonstration qui le ferait fait échouer le démarrage (`regle_demo_aucune_acquisition_hors_du_contrat`, `regle_demo_acquisition_avant_l_entree_refusee`). Le mois d'entrée ou de sortie couvert en partie s'acquiert selon la part déclarée par l'appelant ; la clôture le refuse (compteur incomplet, ci-dessous). Attendus de l'auteur, sans relecture indépendante à ce jour. La reprise d'une période de référence n'est pas bornée par la date d'entrée du contrat (issue « Congés : reprise d'une période de référence antérieure à l'entrée du contrat »).
- Clôture mensuelle : acquisition limitée aux mois entiers de travail effectif ou assimilé (congés payés compris) ; un mois incomplet rend le compteur incomplet (équivalence de L. 3141-4 non formalisée) ; aucune réversion.
- Clôture mensuelle, risque produit : **un seul bulletin refusé bloque la clôture de tout le dossier** (par exemple un congé sans solde ou pour événement familial validé), donc l'acquisition des congés de tous ses salariés ; aucune régularisation de compteur ni correction d'une rémunération de référence n'est possible depuis l'interface (issue « Congés : acquisition d'un mois incomplet, régularisation et reprise d'exercice depuis l'interface »).
- Indemnité : la plus favorable du dixième et du maintien est comparée **prise par prise** (mois par mois), jamais défavorable au salarié mais non tranchée (question « Congés payés : comparaison du dixième et du maintien par prise ou sur l'ensemble du congé (L. 3141-24 II) »).
- Lectures de texte écrites en Rust et non en Catala : retrait des jours supplémentaires (fractionnement, ancienneté) du dénominateur du dixième (L. 3141-24 I, dernier alinéa ; `paie_conges::variables_du_mois_indemnite`) et rattachement des congés d'ancienneté à la période de référence qui contient la date d'ouverture de la période de prise (`paie-conges`, `anciennete_du_mois`). Elles ne sont pas relues par la chaîne Catala.
- Ancienneté Syntec : définie par l'art. 3.7 de la CCN (KALIARTI000047513829, contrats antérieurs et longs arrêts) ; libre-paie ne la calcule pas, il compte des années révolues depuis la date **déclarée** par le gestionnaire, qui doit en être corrigée.
- Un compteur incomplet (acquisition refusée) refuse la reprise d'un congé dans le bulletin : jamais un dixième sur des jours de droit faux Ce refus est définitif tant que la régularisation n'existe pas dans l'interface (déclarer la date d'ancienneté après coup ne relance rien), et il porte sur tout le compte, même une période antérieure complète.
- Reprise d'une période de référence : elle porte les mois de travail effectif déjà acquis ; l'arrondi à l'entier supérieur (L. 3141-7) et le plafond de 30 jours ouvrables (L. 3141-3) portent sur le cumul de toute la période, reprise comprise (`regle_reprise_dans_le_cumul_arrondi_et_plafond_sur_la_periode` ; borne basse plafonnée au-delà de douze mois : `regle_borne_basse_du_droit_repris_plafonnee_l3141_3`). Refusée si le droit repris dépasse celui du cumul ou est inférieur au droit des mois déclarés avant l’arrondi de L. 3141-7, si le dernier mois repris n'est pas antérieur à la paie en cours, ou si un montant ou un nombre est négatif ; un mois couvert par la reprise ne s'acquiert jamais une seconde fois. La reprise ne porte pas de mois d'arrêt (formulaire) : un historique avec arrêts n'est pas repris exactement.
- Calendrier des jours fériés chômés : donnée du dossier, non vérifiée par libre-paie (L. 3133-1 liste les fêtes légales ; leur chômage relève de l'accord ou de l'employeur, sauf le 1er mai).

## Paie de 2027 : paramètres
**Janvier 2027 n'est pas calculable** au 20/12/2026 : il manque le SMIC de référence de la
réduction générale pour 2027 (`rgdu-smic-reference-horaire`), dont la lecture est **ambiguë**.
D'un côté, le décret n° 2026-1037 (JO du 10/11/2026), art. 1er, II, 1°, modifie l'alinéa de
CSS D. 241-7, II qui fixe la référence, et son art. 3, II l'applique aux périodes d'emploi
courant à compter du 01/01/2027 : la rédaction applicable en 2027 vise toujours le SMIC
« applicable au 1er janvier 2026 » (lecture littérale : 12,02 €, hors dérogation de branche).
De l'autre, le décret n° 2026-509 (JO du 14/06/2026), art. 2, applique ces mots « au titre de
l'année 2026 ». Aucun texte paru depuis (JORF lu jusqu'au 20/12/2026) ne tranche. Aucune valeur
n'est saisie : le calcul échoue fermé jusqu'à la décision demandée au mainteneur (issue
« Paramètres 2027 à saisir à parution » ; question « RGDU 2027 : SMIC de référence et
dérogation de branche »). **Incohérence assumée** : Tmin, Tdelta et P, écrits dans le même
article et la même version, sont tenus pour valables en 2027 (texte sans date de fin), alors que
la référence ne l'est pas ; le même raisonnement donnerait 12,02 €, et c'est la portée de
l'art. 2 du décret n° 2026-509 qui empêche de le retenir sans décision. C'est le **seul**
paramètre absent d'une paie de janvier 2027 :
`regle_janvier_2027_etam_seul_le_smic_de_reference_rgdu_manque`,
`regle_janvier_2027_cadre_forfait_jours_seul_le_smic_de_reference_rgdu_manque` et leur contrôle
positif `regle_janvier_2027_controle_positif_seul_ce_parametre_bloque`
(`crates/paie-moteur/tests/janvier_2027.rs`).

| Paramètre | Valeur 2027 | Source | Statut |
|---|---|---|---|
| `aa-taux-appel`, `aa-taux-contractuel-t1`, `aa-taux-contractuel-t2`, `aa-repartition-employeur` | 127 % ; 6,20 % ; 17,00 % ; 0,6 (déduite) | circulaire Agirc-Arrco 2026-4-SG-DRJ du 19/11/2026 | `non_validee` ; tests `regle_agirc_arrco_2027_*` |
| `pass`, `plafond-horaire-ss` | 48 900 € ; 30 € (déduites) | CSS D. 242-19 et arrêté du 18/11/2026 (JO du 28/11/2026) | `non_validee` ; test `regle_plafond_annuel_et_horaire_2027_deduits_de_d_242_19` |
| `rgdu-smic-reference-horaire` | **absente** | **ambigu** : D. 241-7 dans sa rédaction applicable en 2027 (décret n° 2026-1037, art. 1er, II, 1° et art. 3, II) vise le SMIC du 01/01/2026 ; décret n° 2026-509, art. 2 : « au titre de l'année 2026 » | échec fermé jusqu'à décision ; `regle_rgdu_2027_smic_de_reference_absent_echec_ferme` |
| `titre-restaurant-exoneration-max`, `avantage-nature-repas-forfait`, `avantage-nature-logement-1-piece`, `avantage-nature-logement-piece-supplementaire` | **absentes** | revalorisation 2027 non publiée | échec fermé, hors du calcul d'aujourd'hui |

La liste des absences est figée par `parametres_absents_au_1er_janvier_2027`
(`crates/paie-referentiel/tests/parametres_2027.rs`). Les autres paramètres ont une valeur au
01/01/2027 parce que leur texte est en vigueur sans date de fin ; la loi de financement de la
sécurité sociale et la loi de finances pour 2027, non publiées, peuvent en changer.

## Périmètre visé
Convention collective Syntec (IDCC 1486) d'abord ; paie, bulletin, DSN, DPAE, congés. Sont livrés, sur le périmètre ci-dessus : le
calcul du bulletin (moteur), le bulletin clarifié (HTML et PDF) et le serveur avec authentification
OIDC, branché sur le stockage PostgreSQL, avec la saisie des dossiers, établissements, salariés et
contrats Syntec (ADR-0018). Le calcul des congés (`paie-conges`) est branché sur le serveur (compteurs, demandes,
décisions, clôture mensuelle) et sur le bulletin pour les congés payés du cas couvert (ADR-0020). La DPAE (`paie-dpae`) est produite en **essai** seulement, sous la
forme du signalement DSN de nature 10, depuis la fiche d'un salarié (ADR-0022) : format, contrôles du cahier et délai légal
vérifiés, aucune règle prouvée. La DSN mensuelle P27V01 est générée en **essai**
seulement, y compris depuis l'interface : format et contrôles déterministes du cahier vérifiés,
correspondance des cotisations non validée.

## Écarts connus
- Saisie déclarative et DPAE dans le serveur (ADR-0022) : aucune règle de droit nouvelle. Le contrôle des saisies se limite au format de la norme (longueur, énumération, format) ; la cohérence est laissée au validateur natif, qui relit chaque fichier. Non couverts, refusés ou non saisissables : médecine du travail interne (second contact, objet 17), établissement hors métropole (heure légale), prélèvement des organismes (BIC, IBAN), adresse du salarié à l'étranger. La date de versement est une seule date par dossier, à mettre à jour chaque mois. Le code « aucun dispositif » (`99`) est omis dans la DPAE (`S21.G00.40.008/CCH-17`). La DPAE omet les mentions du R. 1221-1, 1° absentes du format (question juridique « DPAE en DSN : mentions du R. 1221-1, 1° (code APE, dénomination, adresse de l'employeur) absentes du signalement de nature 10 »), écart affiché à l'écran ; délai `non_validee`.
- **Apec** (0,024 % salarié et 0,036 % employeur sur le salaire des cadres, dans la limite de quatre
  plafonds) : vérifiée sur cas (`apec_cadres_dans_la_limite_de_quatre_plafonds`,
  `apec_valeurs_des_circulaires_2026_et_2027`), **pas prouvée**. Les valeurs sont lues dans les
  circulaires de l'Agirc-Arrco, qui recouvre la cotisation sans la fixer ; le texte qui la fixe n'est
  pas lu, et les valeurs `apec-*` sont `non_validee` (question « Apec : texte qui fixe le taux, la
  répartition et l'assiette de la cotisation »).
- Règles NV utilisées par tout bulletin : `Arrondis`, Agirc-Arrco (CET sur les cumuls, Apec sur les cumuls),
  montant net social, PAS, `TauxRgdu` (statut à confirmer), exonération d'impôt des
  heures, maintien, congés (questions juridiques ouvertes).
- Non calculé : formation professionnelle, taxe d'apprentissage, minima Syntec, prime de vacances, acquisition
  des congés d'un mois incomplet, rappels, segmentation, Alsace-Moselle, *de minimis* de la déduction forfaitaire.
- Refusé par le moteur : apprentis, subrogation, maintien de salaire hors Syntec, absence maladie
  sans données d'arrêt, arrêt sans absence, congé sans solde (absence non rémunérée), complément
  contractuel, mois sans rémunération.
- Protection sociale complémentaire (règle `ProtectionSocialeComplementaire`, NV ; question juridique
  « Protection sociale complémentaire : tranche 2, cumuls, contrôles mensuels et forfait de
  santé ») :
  - les taux et forfaits sont ceux du **contrat du dossier** (paramètres de portée tenant, sans
    valeur par défaut) : le moteur ne vérifie pas que les garanties égalent celles du régime de
    branche Syntec, ni que les contrats sont collectifs, obligatoires et responsables
    (L. 242-1 II 4°, L. 871-1) : c'est une hypothèse du dossier ;
  - tranche 2 de prévoyance lue « de une à huit fois le plafond » (« plafonné à la tranche C »)
    et calculée par la méthode des cumuls de la retraite complémentaire : déduction, non validée ;
  - part de l'employeur en santé contrôlée sur toute la cotisation obligatoire du contrat
    (L. 911-7 III vise la couverture collective à adhésion obligatoire) ; 1,50 % des cadres
    contrôlé sur la seule cotisation patronale de **prévoyance** de la tranche 1 (l'imputation de
    la santé n'est pas admise : plus strict) ;
  - limites d'exclusion d'assiette (D. 242-1) et de déduction fiscale (CGI 83 1° quater)
    contrôlées **chaque mois** sur le plafond de la période : plus strict que la limite annuelle ;
    au-delà, refus (réintégration non formalisée) ;
  - forfait de santé dû en entier pour tout mois d'emploi (entrée ou sortie en cours de mois) :
    hypothèse sur le contrat ; un contrat qui proratise n'est pas pris en charge ;
  - refusé ou non pris en charge : dispense d'adhésion, garanties facultatives, structure
    « isolé/famille », forfait social sur d'autres sommes, Alsace-Moselle ; un brut trop faible
    pour couvrir le forfait de santé (net négatif) est refusé par la règle `Nets` ;
  - valeurs nationales relevées sur la source primaire (LEGI, KALI) mais `non_validee` tant
    qu'aucun relecteur ne les a relues.
  - hypothèses du dossier, non contrôlées par le moteur : le contrat de santé couvre au moins le
    panier minimal (L. 911-7 II, niveau fixé par décret) ; la cotisation de 1,50 % des cadres est
    affectée par priorité au décès (ANI du 17/11/2017, art. 1er) ; un ETAM des positions 3.2 et 3.3
    (assimilé cadre, accord Syntec du 24/10/2023, art. 1.2) est bien classé « cadre » (le moteur ne
    refuse que l'ingénieur ou cadre classé non-cadre) ;
  - la cotisation de prévoyance Syntec n'est pas due pendant le versement des prestations
    d'incapacité ou d'invalidité (annexe de l'accord du 27/03/1997, art. 2, point 3) : non
    formalisé (question juridique « Prévoyance Syntec : cotisation non due pendant le versement des
    prestations d'incapacité ou d'invalidité ») ;
  - accord Syntec du 27/05/2026 relatif à la complémentaire santé, étendu par l'arrêté du
    11/12/2026 (JORF du 20/12/2026) : lu le 2026-12-20 dans le Bulletin officiel des conventions
    collectives n° 2026/27 (il n'est pas dans la base KALI au 18/12/2026) et capturé
    (`fixtures/sources/regles/bocc-syntec-sante-2026.txt`, arrêté dans `jorf-textes.txt`). Il
    remplace l'accord du 07/10/2015 le 01/01/2027 (art. 10 : premier jour du mois civil qui suit
    la publication de l'arrêté d'extension), pour tous les employeurs du champ de la convention.
    **Aucun paramètre ni contrôle du moteur ne change** : la part de l'employeur reste d'au moins
    50 % (art. 4.1, rédaction de l'ancien art. 1.1.5), sans montant minimal ni distinction de
    catégorie ; `regle_psc_sante_plancher_inchange_par_l_accord_syntec_du_27_05_2026` le vérifie
    sur les textes capturés et sur le référentiel, la veille et le jour de l'effet. Lecture non
    encore refaite par un relecteur indépendant ;
  - stipulations de cet accord que le moteur n'applique pas (hypothèses du dossier) : garanties
    minimales de la « base conventionnelle » (annexe I, étendue sous réserve de CSS R. 871-2) ;
    cotisations de l'annexe II (tarif des organismes recommandés, dont la recommandation n'a
    « aucune valeur contraignante », art. 5 : l'accord ne fixe pas de montant minimal de
    participation) ; dispenses d'adhésion (art. 1.3 : plus de dispense conventionnelle) ; maintien
    ou suspension de la cotisation pendant une suspension du contrat (art. 3.1) ; portabilité
    (art. 3.2, étendu sous réserves) ; délai de trois mois des entreprises en création (art. 10) ;
  - versement santé : le salarié dont le contrat dure trois mois au plus, ou dont la durée du
    travail est de quinze heures par semaine au plus, relève du seul versement santé (accord du
    27/05/2026, art. 4.2 ; avant lui, accord du 07/10/2015, art. 3.2). Le moteur refuse son
    bulletin (échec fermé, règle `ChampVersementSante`) et ne calcule pas le versement : voir
    l'écart « Versement santé » ci-dessous ;
  - refuser d'imputer la part patronale de santé sur le 1,50 % des cadres bloque un cas courant
    (employeur Syntec adhérent au régime de branche, 0,85 % sur la tranche 1, complété par la
    santé) : échec fermé, à trancher avant le premier client (question « Protection sociale
    complémentaire : tranche 2, cumuls, contrôles mensuels et forfait de santé », point 4).
- Versement santé (règle `ChampVersementSante` ; issue « Versement santé Syntec : contrats de trois
  mois au plus et temps très partiel non reconnus par le moteur » ; ADR-0023) :
  - **refusé, non calculé** : le salarié en contrat à durée déterminée de trois mois au plus, ou dont
    la durée du travail prévue au contrat est de quinze heures par semaine au plus (CSS
    L. 911-7-1 III, D. 911-7 ; Syntec : accord du 07/10/2015, art. 3.2, accord du 27/05/2026,
    art. 4.2), ainsi que le contrat sans nature (CDI ou CDD), le CDD sans terme précis et le temps
    partiel sans durée hebdomadaire saisie ; le montant du versement (D. 911-8), son plafond
    conventionnel, son régime social et fiscal, sa ligne de bulletin et sa déclaration ne sont pas
    faits (question juridique « Complémentaire santé Syntec : versement santé avant 2027, accord du
    27/05/2026 absent de KALI, contrats de trois mois ») ;
  - lectures prudentes, qui refusent plus large que le texte : le même refus s'applique hors Syntec
    (un accord d'entreprise ou une décision unilatérale peut y placer ces salariés : un dossier qui
    les couvre par son régime collectif est refusé à tort) ; décompte des trois mois de date à date
    et premier jour compris à la fois ; forfait annuel en jours de moins de 218 jours refusé (question
    juridique « Versement santé : forfait annuel en jours réduit et seuil de quinze heures par
    semaine ») ; renouvellements et contrats successifs non cumulés ;
  - la durée hebdomadaire est celle **saisie** au contrat, jamais déduite de l'horaire mensuel ; la
    nature du contrat du moteur n'est pas rapprochée de celle déclarée en DSN (S21.G00.40.007) ;
  - plafonds du référentiel (`versement-sante-contrat-mois-max`, `versement-sante-heures-hebdomadaires-max`)
    relevés sur la source primaire (LEGI) par l'auteur, `non_validee` tant qu'un autre ne les a pas relus.
- Bulletins de référence sur 2026 seulement : **aucun bulletin de 2027 ne se calcule** (SMIC de
  référence de la RGDU 2027 **ambigu**, non saisi : échec fermé ; question « RGDU 2027 : SMIC de référence et
  dérogation de branche »). L'Apec 2026 est dans le référentiel depuis le 20/12/2026 ; les bulletins
  de référence, lus désormais à 11 h UTC, voient aussi leur complément de test (mêmes valeurs), qui reste à retirer.
- Valeurs du référentiel : toutes les relectures viennent d'agents de revue, aucune d'un humain
  (issue « Relecture humaine des valeurs du référentiel »). Les 41 valeurs relues seulement sur le BOSS, urssaf.fr, service-public.gouv.fr ou le BOFiP sont
  requalifiées `non_validee` (ADR-0021). Restent ainsi sans relecture sur la source
  primaire, parmi les valeurs que lit un bulletin : le taux de l'AGS (question « AGS : décision du
  conseil d'administration fixant le taux »), le plafond annuel et la part de retraite
  complémentaire imputable à la RGDU (valeurs déduites), les durées légales, le versement mobilité,
  le prélèvement à la source, le forfait social de 2027, la contribution au dialogue social (question
  « Contribution au dialogue social : texte qui fixe le taux depuis le 16/02/2025 »).
- Assurance chômage : le taux modulé (bonus-malus, règlement général, art. 50-2 à 51) n'est pas
  calculé : le moteur applique 4 % à tout employeur. Un employeur de onze salariés et plus d'un
  secteur concerné n'est pas pris en charge.
- Arrondis du moteur de paie (`crates/paie-moteur`) sans source primaire, en attente de la question juridique ouverte sur les arrondis :
  retenues d'absence, lignes d'heures supplémentaires, cotisations « au titre des heures »,
  prorata d'exonération d'impôt des heures (centime le plus proche, demi-centime s'éloignant de
  zéro, même convention que `Arrondis.montant_au_taux`).
- DSN : la table `crates/paie-dsn/donnees/correspondance-P27V01.toml` est `non_validee`
  (revue juridique à faire) ; questions ouvertes (issues « DSN, codes de cotisation individuelle 146 et 148 »,
  « DSN, rémunérations 028 et 029 pour une absence non rémunérée » et « DSN, montants des
  rémunérations 003 et 010 », puis les questions sur le total arrondi, le type de taux PAS et la
  rémunération 002 citées plus bas). Un envoi réel est
  refusé.
- DSN, deux points **ambigus** laissés en l'état, non validés, en attente des questions juridiques
  ouvertes : montant d'assiette (`S21.G00.81.003`) écrit sous les cotisations Agirc-Arrco 131 et 132
  (question « DSN, montant d'assiette des cotisations Agirc-Arrco 131 et 132 (S21.G00.81.003) ») ; CSG non
  déductible déclarée sous 072 avec la CSG déductible, CRDS seule sous 079 (question « DSN, codes
  072 et 079 pour la CSG non déductible et la CRDS »).
- DSN : taux de ventilation (part sous le CTP 100, complément sous les CTP 635 et 430) lus dans
  `referentiel/securite-sociale/`, `non_validee`. Les compléments se lisent dans la table Urssaf
  des codes types de personnel (données ouvertes) ; les parts sous le CTP 100 ne sont écrites dans
  aucune source : elles sont déduites (taux du bulletin moins le complément) et recoupées avec le
  taux déplafonné du CTP 100 de la même table.
- DSN, point **ambigu** : rémunération 002 émise pour tout contrat (requise en mensuelle,
  `S21.G00.51.011/CCH-11`), au montant du brut, y compris pour un salarié non assujetti à
  l'assurance chômage ; aucune source primaire ne fixe ce montant, et une source secondaire
  indique zéro (question « DSN, montant de la rémunération 002 pour un salarié non assujetti à
  l'assurance chômage »).
- DSN, point **ambigu** : l'identifiant du taux PAS (`S21.G00.50.008`) n'est émis qu'avec le type
  de taux 01 (taux transmis par la DGFiP), où il est obligatoire ; il est refusé avec tout autre
  type. La définition de la rubrique prévoit pourtant une valeur convenue pour un CDD court ou à
  terme imprécis, dont l'usage au barème n'est pas tranché (question « DSN, identifiant du taux PAS
  (S21.G00.50.008) hors du taux transmis par la DGFiP »). Échec fermé en attendant : au barème, un
  contrat court ou toute nature de contrat autre que le CDI de droit privé (01) refuse la DSN. Un contrat
  marqué court avec une nature à durée indéterminée est refusé quel que soit le type de taux, et
  le barème hors métropole (types 23 et 33) n'a aucune entrée dans la table : refusé.
- DSN : **aucun CDD ne peut être déclaré**. Le générateur n'émet pas la date de fin prévisionnelle
  (`S21.G00.40.010`), donc le contrôle `S21.G00.40.010/CCH-12` refuse toute DSN qui contient un CDD
  (échec fermé ; issue « DSN : déclarer les CDD (date de fin prévisionnelle S21.G00.40.010) »).
- DSN : seul le montant net versé (`S21.G00.50.004`) a un test à attendu indépendant recalculé depuis la
  définition de sa rubrique. Les autres montants déclarés ne sont prouvés que par la réconciliation
  du générateur avec le bulletin scellé et par les 0 anomalie de DSN-Val (relevé local, hors CI), qui
  ne prouvent aucun montant. Suites de la dernière revue du générateur : issue « DSN : suites de la
  revue du montant net versé (nature 91, refus) » (nature 91 absente des natures à durée
  indéterminée, motif d'un refus inexact, comparaison par total et non terme à terme, deux refus sans
  bulletin d'essai par le générateur).
- DSN : formation professionnelle et taxe d'apprentissage ne sont pas calculées par le moteur, donc
  pas déclarées ; préalable à tout envoi réel.
- DSN : la prévoyance, les frais de santé et le forfait social sont **calculés mais pas déclarés** :
  ni blocs de la complémentaire (`S21.G00.15` adhésion, `S21.G00.70` affiliation, `S21.G00.78`
  base 31, `S21.G00.81`), ni code du forfait social au bordereau Urssaf. Le générateur les écrit en
  avertissement (nature `non_declaree` de la table) : la DSN n'est produite qu'en essai et un envoi
  réel est refusé (issue « DSN : déclarer la protection sociale complémentaire et le forfait
  social »). L'assiette et les montants de CSG et de CRDS, eux, comprennent les contributions
  patronales.
- DSN : heures rémunérées (`S21.G00.53.002`), quotités du contrat et ancienneté (`S21.G00.86`)
  sont des entrées libres du générateur, non recoupées avec la paie scellée.
- DSN : le contrôle natif `S21.G00.53.001/CCH-11` lève une activité sans unité hors d'une
  rémunération 002 ; DSN-Val ne lève rien dans ce cas (lecture plus stricte, assumée).
- DSN : le cadre au forfait jours n'a aucun bloc activité (`S21.G00.53`), et l'activité de
  l'ETAM est déclarée sans unité (`S21.G00.53.003` absente). DSN-Val ne lève rien sur ces
  fichiers ; à traiter avant tout envoi réel.
- DSN, montant net versé (`S21.G00.50.004`) : calculé selon la définition de la rubrique (cahier
  CT2027.1.3) : net fiscal, moins CSG non déductible, moins CRDS, moins part patronale « frais de
  santé » réintégrée (part patronale de la ligne `frais_sante`) ; le prélèvement à la source n'est
  pas déduit. Tests à attendu indépendant `regle_dsn_montant_net_verse_avant_pas` (cadre au PAS non
  nul, ETAM au PAS nul, part patronale de santé non nulle) et
  `regle_dsn_net_verse_sans_la_part_patronale_de_sante_refuse` (table amputée du terme : refus). Point
  **ambigu** : la définition ne dit pas où placer un versement non soumis (frais, indemnités
  journalières subrogées), une autre retenue (acompte, saisie), une cotisation salariale non
  déductible ni une exonération d'impôt (heures supplémentaires, apprenti). Échec fermé : un
  bulletin qui en porte un est refusé, de même qu'un revenu intégralement non imposable (question
  « DSN, montant net versé (S21.G00.50.004) : éléments hors de la définition »).
- DSN, point **ambigu** : total du bordereau Urssaf (`S21.G00.22.005`) écrit comme la somme des
  cotisations arrondie à l'euro ; la somme des montants arrondis par CTP diffère d'un euro sur le
  cadre seul (question « DSN, méthode d'arrondi du total du bordereau Urssaf (S21.G00.22.005) »).
- Référentiel : la table Urssaf des CTP est sous ODbL 1.0 ; le dépôt n'en reprend que des valeurs
  isolées sourcées, sans copier la table (question « Référentiel et DSN : licence ODbL des données
  ouvertes Urssaf (table des CTP, équivalence DI/DA) »).
- DSN : le validateur natif n'évalue pas 108 contrôles du cahier (tables externes, historique,
  paragraphes éditoriaux, blocs S21.G00.62/66 et S89 absents du catalogue) ; il le dit dans son
  rapport. Écarts avec DSN-Val sur les fixtures : `S21.G00.40.001/SIG-14` (datation, non
  automatisable) et `S21.G00.78.003/SIG-17` (exige le bloc 62), tous deux non bloquants.
- DPAE (`paie-dpae`, ADR-0019) : **essai seulement**, aucune transmission ; le service DPAE en DSN
  n'ouvre qu'à la fin du premier semestre 2027 (fiche n° 3300 de la base de connaissances net-entreprises « Déclaration préalable à l'embauche (DPAE) en DSN », modifiée le 15/10/2026, consultée le 2026-12-20) : d'ici
  là, la DPAE se fait à la main. Règles implémentées, **non validées** : délai d'anticipation de
  huit jours (C. trav. R. 1221-4, paramètre `dpae-delai-anticipation-max-jours` `non_validee`, lu
  dans la base LEGI de la DILA et non relu sur Légifrance) et déclaration préalable à l'embauche
  (L. 1221-10), tests `regle_dpae_*` à attendus calculés au calendrier ; aucune revue juridique.
  Le délai est vérifié à la date de constitution du fichier, pas à celle de l'envoi : un envoi
  réel devra le revérifier. Une déclaration tardive est refusée par le générateur : elle reste due
  et se fait alors à la main.
- DPAE, point **ambigu** : le signalement de nature 10 ne porte ni code APE, ni dénomination, ni
  voie de l'adresse de l'entreprise, que cite le R. 1221-1, 1° (question « DPAE en DSN : mentions
  du R. 1221-1, 1° (code APE, dénomination, adresse de l'employeur) absentes du signalement de
  nature 10 »).
- DPAE, point **ambigu** : décompte des six mois de la période d'essai d'un CDD (C. trav.
  R. 1221-1, 4°, contrôle `S21.G00.40.082/CCH-12`) : date de fin comprise ou non, et DSN-Val
  2027.1.0.6 applique un autre seuil (début 11/01/2027 : levé à partir d'une fin au 14/07 ; début
  01/03/2027 : levé pour une fin au 01/09, pas au 31/08). Borne d'attente en échec fermé : période
  d'essai exigée dès que la fin atteint le début augmenté de six mois ; elle refuse tout ce que
  DSN-Val refuse sur ces séries, et aussi des CDD qu'il accepte (11/01 → 11, 12 ou 13/07). Le test
  `regle_dpae_periode_essai_r1221_1` fixe cette borne, pas une règle prouvée (question « DPAE :
  décompte des six mois du R. 1221-1, 4° et du contrôle S21.G00.40.082/CCH-12 (date de fin comprise
  ou non, écart avec DSN-Val) »).
- DPAE, validateur natif : 62 contrôles du cahier évalués sur 141 ; 79 non évalués et listés dans
  le rapport (45 sur des rubriques que libre-paie n'émet pas, 15 tables externes ou SIRENE, 14 sans
  objet dans le modèle DPAE, 4 éditoriaux, 1 historique) ; traitement des contrôles relu par
  l'auteur seulement. Contrôle `S20.G00.07.004/CCH-11` appliqué selon le cahier alors que DSN-Val
  2027.1.0.6 ne le lève pas en nature 10. Format DPAE historique de l'Urssaf non couvert (issue
  « DPAE : obtenir le dessin d'enregistrement officiel du format historique de l'Urssaf »). Date
  de naissance partiellement inconnue non prise en charge par le générateur.
- Archivage légal non couvert par l'hébergeur (voir ADR-0005).
- Authentification OIDC : **jamais exécutée contre un vrai fournisseur d'identité** (fournisseur simulé
  en processus seulement). La preuve de la MFA exige un `acr` ou `amr` distinctif du fournisseur (issue
  « Preuve de la MFA dans l'ID token du fournisseur d'identité »). Sessions en mémoire (un seul
  réplica), annuaire en fichier, journal d'audit sur la sortie d'erreur, pas de limitation de débit
  des requêtes, écrans non adaptés aux rôles employeur et salarié. Constats mineurs ouverts : issue
  « Authentification : constats mineurs de la contre-revue de sécurité ».
- Stockage PostgreSQL : **jamais exécuté contre une base gérée** (conteneurs jetables seulement) ; le
  serveur s'y branche par `LIBRE_PAIE_DEPOT=postgresql` (ADR-0018). Le contexte de dossier posé en base n'est
  pas prouvé : une session compromise du rôle d'exécution peut lire un autre dossier (issue
  « Stockage : contexte de dossier signé, vérifié en base »). Autres constats ouverts : issues
  « Stockage : constats de la dernière revue (gabarits, grands objets, isolation des tests) »,
  « Registre : contraindre l'horodatage des entrées en base » et « Liste blanche des rôles : comparer
  les expressions des politiques RLS ». Préparation de la base gérée : issue « Préparer la base
  PostgreSQL gérée pour la liste blanche du rôle d'exécution » (action d'un mainteneur). Les tests
  `tenant_*` et `sec_*` de PostgreSQL sont sautés par `just ci` sans moteur de conteneurs.
- Saisie (ADR-0018) : ni heures supplémentaires, ni congés pris, ni arrêt, ni indemnité
  compensatrice, une seule prime ; pas de clôture du mois (les cumuls de l'année se saisissent à la
  main) ni d'historique daté du contrat ; la position et le coefficient Syntec ne sont pas contrôlés
  contre la grille de classification, ni le salaire contre les minima conventionnels (non calculés,
  voir plus haut). Sur PostgreSQL, les données déclaratives DSN et le paramétrage des congés ne se
  saisissent pas encore à l'écran (ils ne s'écrivent que par le stockage).
- Entrepreneur individuel (question ouverte) : la raison sociale et l'adresse du siège d'un
  dossier sont stockées en clair, comme des données d'entreprise. Pour un entrepreneur individuel,
  ce sont le nom et souvent l'adresse personnelle d'une personne physique : données personnelles au
  sens du RGPD, non chiffrées par la clé du dossier. À trancher : chiffrer ces champs pour tous les
  dossiers, ou pour les seuls entrepreneurs individuels.
- Hook `pre-push` de confidentialité : le contenu des commits intermédiaires et le message et le
  tagueur d'un tag annoté ne sont pas contrôlés (issues « Hook pre-push : le contenu des commits
  intermédiaires n'est pas contrôlé » et « Hook pre-push : le message et le tagueur d'un tag annoté
  ne sont pas contrôlés ») ; suites de la contre-revue : issue « Hook pre-push : suites de la
  contre-revue (tests, nombre de refs) ». Un commit publié par la cible mais absent du clone
  n'exclut rien : ses ancêtres sont relus.
