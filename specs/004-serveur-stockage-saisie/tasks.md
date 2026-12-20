# Tâches : serveur branché sur le stockage, et saisie

Légende : `[x]` fait ; `[ ]` à faire. Chaque tâche de code nomme son test. Un test de refus vient avec son contrôle positif.

## Stockage
- [x] T001 Migration 0004 : `dossier_parametres`, `etablissement_parametres`, `document_chiffre` (chiffré, versionné, ajout seul), unicité du SIREN par cabinet, RLS forcée, droits, `creer_dossier`. Tests `tenant_parametres_isoles`, `tenant_creer_dossier_reserve_au_cabinet`, `tenant_dossiers_du_cabinet`, `sec_creer_dossier_siren_existant`, `sec_politique_creation_dossier`
- [x] T002 Liste blanche du rôle d'exécution mise à jour. Tests `sec_role_execution_liste_blanche`, `sec_rls_toutes_tables`
- [x] T003 Harnais du conteneur extrait (`tests/commun/conteneur.rs`), réutilisé par le serveur

## Serveur
- [x] T010 Trait `Depot` : six écritures ; dépôt en mémoire. Tests `tenant_saisie_d_un_autre_cabinet_refusee`, `demonstration_en_lecture_seule`
- [x] T011 Validation pure des formulaires. Tests `dossier_valide_et_refus`, `etablissement_valide_et_refus`, `fiche_valide_et_refus`, `identite_valide_et_refus`, `cles_de_controle`, `aller_retour_des_formulaires`
- [x] T012 Formulaires Maud et routes. Tests `saisie_de_bout_en_bout_jusqu_au_bulletin`, `saisie_refusee_sans_valeur_par_defaut`, `saisie_exige_le_jeton_csrf`, `saisie_echappee_a_l_affichage`, `formulaires_accessibles`, `modification_rouvre_la_saisie`
- [x] T013 Autorisations `CreerDossier`, `SaisirDossier`. Test `matrice_des_roles`
- [x] T014 Dépôt PostgreSQL. Tests `tenant_pg_*` (serveur sur PostgreSQL jetable)
- [x] T015 Configuration du dépôt. Tests `memoire_par_defaut_seulement_sans_rien`, `postgresql_complet_ou_refuse`, `url_jamais_affichee`
- [x] T016 Commandes `stockage migrer` et `stockage verifier-role`
- [x] T017 Recettes `just demo` et `just demo-pg` ; README de la crate

## Suites
- [ ] T020 Clôture du mois et passage au mois suivant (cumuls reportés)
- [ ] T021 Historique daté du contrat (avenants)
- [ ] T022 Heures supplémentaires, congés, arrêts, indemnité compensatrice à la saisie
- [ ] T023 Annuaire et sessions en base ; gestion des utilisateurs
- [x] T024 Chiffrer les données de paie et de congés (version dans les données associées). Tests `sec_document_chiffre_lie_et_illisible_en_base`, `sec_effacement`, `tenant_pg_conges_et_dsn`
- [x] T025 Revue de sécurité : SIREN par cabinet (`tenant_siren_unique_par_cabinet`), `Debug` masqués (`debug_masque_sur_chaque_type_personnel`), écriture et réouverture atomiques, TLS exigé (`tls_exige_sauf_boucle_locale_nommee`), bandeau de démonstration
- [x] T026 Saisie à l'écran des données déclaratives DSN et du paramétrage des congés (PostgreSQL) : `specs/009-saisie-declarative-dpae/`, ADR-0022
