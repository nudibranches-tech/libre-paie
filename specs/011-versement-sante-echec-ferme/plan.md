# Plan : versement santé, échec fermé

## Vérification de la constitution
- **Règle prouvée** : tests `regle_versement_sante_*` (moteur) et 14 tests Catala, attendus tirés de D. 911-7 et des accords Syntec ; bornes (trois mois pile, quinze heures pile) testées.
- **Aucun seuil en dur** : `prevoyance-sante/versement-sante-contrat-mois-max` (3) et `prevoyance-sante/versement-sante-heures-hebdomadaires-max` (15), nationaux, non surchargeables, source CSS D. 911-7 (base LEGI) ; forfait de référence `allegements/rgdu-forfait-jours-reference` (218, D. 241-7 IV).
- **Échec fermé** : toute donnée manquante refuse ; toute lecture incertaine élargit le refus.
- **IA** : aucune. **Tenant** : aucune donnée nouvelle en base hors de la fiche de paie chiffrée existante (aucun test `tenant_*` nouveau : le chemin de stockage ne change pas).
- **ADR** : ADR-0023 (cette décision), ADR-0003 (Catala), ADR-0009 (référentiel), ADR-0021 (source primaire).

## Sources
- CSS L. 911-7-1 (LEGIARTI000037950320), D. 911-7 (LEGIARTI000031808536), D. 911-8 (LEGIARTI000031808538) : base LEGI, archive du 08/11/2026 et mises à jour jusqu'au 19/12/2026, lus le 20/12/2026 (`fixtures/sources/regles/legi-articles.txt`).
- Accord Syntec du 07/10/2015, art. 3.2 (KALIARTI000044040185, `kali-psc-articles.txt`) ; accord du 27/05/2026, art. 4.2 (BOCC n° 2026/27, capturé par la PR de l'extension de l'accord de 2026).
- Décret n° 2015-1883 du 30/12/2015 (JORFTEXT000031740777), Journal officiel n° 0303 du 31/12/2015 (base JORF) : date de publication des plafonds.

## Conception
1. Règle Catala `regles/legal/versement_sante.catala_fr`, champ d'application `ChampVersementSante` : entrées en énumérations (nature et terme du contrat ; temps de travail), plafonds du référentiel, sorties booléennes (`contrat_de_courte_duree`, `duree_du_contrat_inconnue`, `temps_de_travail_reduit`, `horaire_hebdomadaire_inconnu`, `forfait_jours_reduit`, `regime_collectif_applicable`). Décompte des mois par `date arrondi supérieur`.
2. Moteur : `Contrat.nature` et `Contrat.heures_hebdomadaires` (facultatifs en lecture, absents de la sérialisation quand ils sont vides), appel de la règle juste après la validation, refus `NonPrisEnCharge` avec le motif.
3. Serveur : deux champs de la fiche de paie.
4. Bulletins de référence : nature `cdi` partout, 24 h par semaine pour le cas 04, instant de connaissance avancé à 11 h UTC (paramètres saisis à 10 h 30 UTC).
