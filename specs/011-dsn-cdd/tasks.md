# Tâches : CDD dans la DSN mensuelle d'essai

Légende : `[x]` fait ; `[ ]` à faire.

- [x] T001 Table de correspondance : natures à fin prévisionnelle, natures à terme admises, motifs de recours admis, vérifiés au chargement. Test `dsn_table_contrat_a_terme_incoherente_refusee`
- [x] T002 Générateur : entrée `fin_previsionnelle` et `motif_recours`, contrôles d'échec fermé, émission de `S21.G00.40.010` et `S21.G00.40.021`. Tests `regle_dsn_cdd_fin_previsionnelle_et_motif_de_recours`, `dsn_generation_cdd_refus_explicites`, `dsn_generation_contrat_court_au_bareme_refuse`
- [x] T003 Fixture `fixtures/dsn/generees/03-entree-en-cours-de-mois-cdd.dsn`, relue par DSN-Val 2027.1.0.6 en local (0 anomalie) avec témoins positifs (sans `.010` : `CCH-12` levé ; sans `.021` : `SIG-11` levé)
- [x] T004 Serveur : saisie des deux champs (validation pure, écran, pré-remplissage), assemblage de l'entrée du générateur. Test `salarie_cdd_valide_et_refus`
- [x] T005 DPAE : fin prévisionnelle lue dans les données déclaratives. Tests `natures_admises_par_le_signalement`, `parcours_cdd_dsn_et_dpae_en_memoire`
- [x] T006 Isolation et stockage chiffré. Tests `tenant_cdd_d_un_autre_cabinet`, `tenant_pg_cdd_dsn_et_dpae`
- [ ] T010 Fin de contrat dans le mois (`S21.G00.62`) et indemnité de fin de contrat
- [ ] T011 Autres natures à terme et autres motifs (après vérification de leurs règles propres)
- [ ] T012 CDD au barème du PAS (question juridique sur `S21.G00.50.008`)
