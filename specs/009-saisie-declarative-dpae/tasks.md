# Tâches : saisie déclarative, congés et DPAE d'essai

Légende : `[x]` fait ; `[ ]` à faire.

- [x] T001 Formes et validation pure (`declaratif.rs`). Tests `declarant_valide_et_refus`, `etablissement_declare_valide_et_refus`, `salarie_declare_valide_et_refus`, `parametrage_conges_valide_et_refus`, `tenue_du_compteur`, `assemblage_impose_ce_qui_ne_se_saisit_pas`, `debug_masque_sur_chaque_type_declaratif`
- [x] T002 Trait `Depot`, dépôt en mémoire. Tests `tenant_depot_declaratif_et_parametrage`, `demonstration_en_lecture_seule_au_niveau_du_depot`
- [x] T003 Dépôt PostgreSQL (document chiffré `parametres_dsn`, version attendue ; verrou des comptes de congés pour le figement du paramétrage). Tests `tenant_pg_declarations_dsn_et_dpae` (dont l'utilisateur membre de deux cabinets), `tenant_pg_figement_du_parametrage_sans_course`
- [x] T004 Formulaires et routes, CSRF, rôles. Tests `declarations_refusees_sans_valeur_par_defaut`, `declarations_exigent_le_jeton_csrf`, `tenant_declarations_d_un_autre_cabinet`, `roles_sur_chaque_route_de_saisie`, `matrice_des_roles`, `dpae_sensible_et_reservee_au_cabinet`
- [x] T005 DPAE d'essai (écran 10, fichier). Tests `parcours_saisie_dsn_et_dpae_en_memoire`, `dpae_tardive_refusee`, `dpae_refusee_hors_metropole`, `heure_legale_bascules_2027`, `natures_admises_par_le_signalement`
- [x] T006 Parcours de bout en bout en mémoire et sur PostgreSQL ; `just demo-pg` à la main ; fichiers relus par DSN-Val (hors CI)
- [ ] T010 Médecine du travail interne (second contact, objet 17)
- [ ] T011 Établissements hors métropole (heure légale du territoire)
- [ ] T012 Prélèvement (BIC, IBAN) des organismes ; adresse du salarié à l'étranger
- [ ] T013 Date de versement par salarié et par mois (aujourd'hui : une date pour le dossier, à mettre à jour chaque mois)
