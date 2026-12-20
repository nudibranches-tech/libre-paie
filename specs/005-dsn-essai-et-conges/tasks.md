# Tâches : DSN d'essai et congés dans le serveur

Légende : `[x]` fait et prouvé dans la PR ; `[ ]` à faire.

## Socle
- [x] T001 Spec, plan, tâches ; ADR-0017.
- [x] T002 Autorisations : `PreparerDsn`, `LireCongesDossier`, `LireConges`, `DemanderConge`, `GererCongesEquipe` (employeur ou manager), `DeciderCongeGestionnaire`, `AnnulerConge` ; matrice `matrice_des_roles` étendue.
- [x] T003 Trait `Depot` : `parametres_dsn`, `parametrage_conges`, `compte_conges`, `enregistrer_compte_conges` (comparaison de version) ; dépôt en mémoire ; test `tenant_depot_dsn_et_conges`.
- [x] T004 Démonstration : `demo/dsn.toml` (NIR fictifs de la commune 999), `demo/conges.toml` (paramétrage, reprise, acquisitions, demandes rejouées).
- [x] T005 Horloge injectée (`Etat::horloge`) ; catalogue DSN chargé une fois (`Etat::dsn`).

## H1 : DSN d'essai
- [x] T010 `serveur/dsn.rs` : assemblage, essai forcé, refus expliqués, salarié nommé. Tests `dsn_bout_en_bout_saisie_calcul_essai_telechargement`, `dsn_mode_reel_inaccessible`, `dsn_refus_expliques_et_sans_fichier`, `dsn_reservee_au_cabinet`, `dsn_explications_groupees_et_nommees`.
- [x] T011 Écran 07 et téléchargement ; `tenant_dsn_autre_cabinet_introuvable`, `tenant_dsn_controle_positif`.
- [x] T012 Relevé DSN-Val local du fichier Gamma (0 anomalie).

## H2 et H3 : congés
- [x] T020 `serveur/conges.rs` : saisie, décisions, effets sur le journal, compteurs ; `Journal::pris_exercice` dans `paie-conges` (test `journal_pris_exercice_annulations_deduites`).
- [x] T021 Écrans 08 et 09 ; tests `conges_compteurs_du_salarie`, `conges_workflow_complet_et_transitions_interdites`, `conges_saisies_refusees`, `conges_roles`, `conges_csrf_exige`, `tenant_conges_*`, `conges_ecriture_concurrente_refusee`.

## H4 : bulletin
- [x] T030 Échec fermé : congé validé dans la période → calcul refusé (étape « congés »). Test `conges_valide_dans_la_periode_bloque_bulletin_et_dsn`.

## Reste à faire (hors de cette PR)
- [ ] T040 Implémentation PostgreSQL des quatre méthodes du trait, avec tests `tenant_*`.
- [ ] T041 Reprise des congés validés dans le bulletin (rémunérations de la période de référence, plusieurs lots par mois : demande de contrat au moteur).
- [ ] T042 Clôture mensuelle des congés (acquisitions déclenchées par la paie du mois), report, pertes, fractionnement depuis l'interface.
- [ ] T043 Saisie des données déclaratives DSN et du paramétrage des congés dans l'interface.
- [ ] T044 Conservation du fichier DSN et de son empreinte au registre lors d'un dépôt réel (hors M1).
