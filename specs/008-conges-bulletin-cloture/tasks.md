# Tâches : congés dans le bulletin, clôture mensuelle et congés d'ancienneté Syntec

Légende : `[x]` fait et prouvé dans la PR ; `[ ]` à faire.

## paie-conges
- [x] T001 Congés d'ancienneté attribués le mois d'ouverture de la période de prise, date d'ancienneté déclarée, refus hors du cas couvert, pas de double attribution. Tests `annees_revolues_aux_anniversaires`, `regle_anciennete_syntec_paliers_a_la_date_d_ouverture`, `anciennete_echec_ferme`, `anciennete_pas_de_double_attribution`, `anciennete_sans_effet_hors_mois_d_ouverture`.
- [x] T002 Dixième non dilué par les jours supplémentaires. Test `regle_indemnite_non_diluee_par_l_anciennete` (et `regle_dixieme_non_dilue_par_le_fractionnement_l3141_24`).
- [x] T003 Reprise d'un exercice (droit, jours supplémentaires, jours pris). Tests `reprise_d_un_exercice`, `reprise_refusee`.
- [x] T004 Maintien au prorata et jours décomptés du mois. Tests `regle_maintien_au_prorata_des_jours_du_mois`, `jours_decomptes_d_un_mois`.

## Serveur
- [x] T010 Reprise des congés validés dans le bulletin (`reprise_conges.rs`). Tests `regle_reprise_conges_reproduit_les_bulletins_de_reference_07_et_08`, `conges_valide_produit_le_bulletin`, `conges_saisi_valide_puis_paye_par_le_bulletin`, `reprise_conges_cas_non_couverts_refuses`, `reprise_conges_periode_de_reference_et_types`, `conges_valide_dans_la_periode_bloque_bulletin_et_dsn`.
- [x] T011 Clôture mensuelle (`cloture.rs`, route, action, dépôt). Tests `cloture_acquiert_cumule_et_fige`, `cloture_fige_les_conges_du_mois`, `cloture_refusee_si_paie_incomplete`, `cloture_roles_et_csrf`, `tenant_cloture_autre_cabinet_introuvable`, `tenant_cloture_controle_positif`, `tenant_depot_clotures`, `cloture_atomique_et_unique`, `cloture_preparation_pure`, `regle_cloture_de_mai_attribue_l_anciennete`.
- [x] T012 Écrans 05 (clôture) et 09 (rémunérations de référence, date d'ancienneté).
- [x] T013 Démonstration : les congés des cas 07 et 08 viennent du journal ; ancienneté attribuée (EXEMPLE Alice) ; compteur incomplet sans date d'ancienneté (PLAFOND Marc).

## Reste à faire (hors de cette PR)
- [x] T014 Suites de la revue juridique : compteur incomplet refusé dans le bulletin (`regle_compteur_incomplet_refuse_la_reprise_du_conge`), formulaires de la date d'ancienneté et de la reprise (`compte_saisies_anciennete_et_reprise`, `compte_saisies_roles_et_csrf`, `tenant_compte_saisies`), mois repris non réinscrit à la clôture, période de la clôture vérifiée par le dépôt.
- [ ] T020 Parts de mois depuis les absences et arrêts du bulletin, régularisation du compteur dans l'interface (issue « Congés : acquisition d'un mois incomplet, régularisation et reprise d'exercice depuis l'interface »).
- [ ] T021 Dépôt PostgreSQL : clôtures, rémunérations de référence, date d'ancienneté (issue « Serveur : données DSN et congés dans le dépôt PostgreSQL »).
- [ ] T022 Fractionnement déclenché par la clôture de fin de période de prise.
- [ ] T023 Plusieurs lots de congés par mois (demande de contrat au moteur).
