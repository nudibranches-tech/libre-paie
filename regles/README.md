# Règles de paie en Catala

Ce dossier contient les règles de droit de la paie écrites en **Catala
littéraire** (ADR-0003) : chaque fichier entrelace le texte des articles
(avec leur identifiant LEGIARTI ou KALIARTI) et le code qui les formalise.
Les règles seront compilées en Rust par le backend de `catala-rust/`.

**Les premières règles prouvées sont listées dans `CONFORMITE.md`** (ADR-0021) :
des énoncés bornés (un taux, une assiette, un plafond, un seuil, une formule),
chacun avec son test `regle_*` à attendu tiré de la source. Elles sont marquées
**P** dans le tableau ci-dessous. Le reste est écrit et testé, sans revue
juridique conforme. Les textes sont lus dans les données ouvertes de la DILA
(bases JORF, LEGI et KALI, Licence Ouverte 2.0 ; voir
`fixtures/sources/regles/`), que l'ADR-0021 tient pour la source primaire. Les
points d'interprétation sont listés plus bas ; ceux qui touchent une règle
prouvée ont une issue `type:question-juridique`. **Aucun bulletin n'est
émissible** tant qu'une règle utilisée porte NV : l'arrondi au centime
(`Arrondis`) l'est toujours.

## Lancer les tests

```sh
cd regles
clerk test --build-dir=<dossier hors de regles/>   # interpréteur
clerk test -b ocaml --build-dir=<dossier>           # backend OCaml (test différentiel)
python3 -I -B ../scripts/controle_taux.py           # aucun littéral réglementaire
```

Mettre le dossier de build **hors** de `regles/` : sinon `controle_taux.py`
parcourt les fichiers binaires `_build/**/*.catala_fr@test` et échoue.

État au 20/12/2026 : **50 scopes de test, tous verts** (dont deux ajoutés par la revue du moteur : absence non rémunérée, CET et abattement CSG sur les cumuls ; et quatre de la protection sociale complémentaire) avec l'interpréteur et
avec le backend OCaml (Catala 1.3.2). Contrôle des taux en dur : OK.

## Principes appliqués

- **Aucun paramètre chiffré** (ADR-0009) : taux, plafonds, seuils, durées et
  barèmes sont des `entrée`. Les seuls nombres du code sont des constantes de
  structure (0, 1, 2, 3 et 12 écrits `décimal de n`, la précision de calcul,
  le nombre d'itérations), signalés là où ils apparaissent.
- **Arrondis nommés** (ADR-0008) : aucun produit `argent × décimal`.
  On calcule en décimal exact, puis on passe à l'argent par
  `Arrondis.arrondi_centime_plus_proche` ou `Arrondis.montant_au_taux`
  (centime le plus proche, demi-centime s'éloignant de zéro). La règle
  d'arrondi elle-même n'est pas sourcée (question ouverte). L'arrondi du coefficient RGDU
  (dix-millième, D. 241-7 II) et l'entier supérieur des congés (L. 3141-7)
  sont aussi des fonctions nommées de `Arrondis`.
- **Hiérarchie loi, convention, contrat** par les exceptions de Catala : le
  niveau supérieur est une `exception` du niveau inférieur, sous la condition
  d'être plus favorable (minimum garanti, maintien de salaire, acquisition
  des congés).
- **Tests** : chaque résultat attendu est calculé à la main, et le calcul est
  écrit à côté du test avec la source des valeurs d'entrée. Un contrôle
  négatif (attendu faux d'un centime) a vérifié que les assertions échouent
  bien.

## État des règles

Légende : **É** écrite, **T** testée (interpréteur et OCaml), **R** revue
juridique en attente, **NV** non validée (point ouvert), **P** une partie de
la règle est prouvée (énoncé borné de `CONFORMITE.md`, section « Règles
prouvées », résumé dans la dernière colonne ; le reste de la ligne garde son
état). La colonne « Points ouverts » ne dit que ce qui manque : le moteur la
reprend dans les motifs de non-émissibilité d'un bulletin.

| Fichier | Champ d'application | Règle | Articles appliqués | État | Points ouverts | Prouvé (`CONFORMITE.md`) |
|---|---|---|---|---|---|---|
| `legal/arrondis` | — | Arrondi au centime | aucun texte lu | É T R NV | question ouverte : règle d'arrondi | — |
| `legal/assiettes` | `PlafondPeriode` | Plafond de la période : entrée, sortie, option temps partiel, jours d'absence non rémunérée (BOSS Assiette § 840 à 900) | CSS R. 242-2 I ; arrêtés du 22/12/2025 et du 18/11/2026 | É T R NV P | question ouverte : plafond et absences ; arrondi du plafond proratisé ; activité partielle non formalisée | mois complet à temps plein |
| | `AssietteCumulee` | Tranches par la méthode de masse | CSS R. 242-2 II ; ANI du 17/11/2017 art. 44 (régularisation progressive de la retraite complémentaire) | É T R P ; NV pour la limite de quatre plafonds | question ouverte : régularisation de la limite de quatre plafonds (assurance chômage, AGS, Apec), dont les textes ne disent pas la méthode | tranche 1 et tranche 2 |
| | `AssietteCsgCrds` | Réduction de 1,75 % pour frais professionnels, limite de 4 plafonds sur les cumuls (BOSS Assiette § 290) | CSS L. 136-2 I | É T R NV P | question ouverte : limite de 4 plafonds sur les cumuls | réduction de 1,75 % et limite de quatre plafonds sur un premier mois |
| `legal/cotisations` | `CotisationsLegales` | Maladie, vieillesse, AF, AT/MP, CSA, FNAL, chômage, AGS, dialogue social, versement mobilité | CSS D. 242-3, L. 241-3, D. 242-4, L. 241-6, L. 241-5, L. 137-40 ; CCH L. 813-5 ; C. trav. L. 5422-9, L. 3253-18, L. 2135-15-1 ; CGCT L. 2333-64, L. 2333-65 ; convention d'assurance chômage du 15/11/2024 art. 4, règlement art. 49 et 50-1 | É T R P | taux de l'AGS : décision de son conseil d'administration non lue | maladie, vieillesse, allocations familiales, assurance chômage (taux et assiette d'un premier mois), assiette de l'AGS |
| | | Agirc-Arrco (T1, T2, CEG, CET sur les cumuls, APEC) | ANI du 17/11/2017 art. 32, 35 à 38 et 44 ; circulaires Agirc-Arrco 2025-16-SG-DRJ et 2026-4-SG-DRJ (taux relus le 20/12/2026) | É T R NV P | questions ouvertes : CET quand la rémunération cumulée franchit le plafond en cours d'année ; Apec : texte qui fixe le taux, la répartition et l'assiette non lu | tranches 1 et 2, CEG et CET d'un premier mois |
| | | CSG, CRDS | CSS L. 136-8 ; CGI 154 quinquies ; ordonnance n° 96-50 art. 19 | É T R P | — | taux |
| | | Exonération salariale de l'apprenti (hors APEC, BOSS § 110) | C. trav. L. 6243-2, D. 6243-5 ; CSS L. 136-1-1 II 7° | É T R | corrigé (NC3) | — |
| | `PlafondExonerationApprenti` | 50 % du SMIC du mois, proratisé à l'entrée et à la sortie (BOSS § 120) | C. trav. D. 6243-5 | É T R NV | question ouverte : base mensuelle du SMIC des apprentis | — |
| `legal/nets` | `Nets` | Net avant impôt, net à payer | C. trav. R. 3243-1 | É T R | — | — |
| | | Montant net social | C. trav. R. 3243-1 9° bis ; CSS R. 844-1 II | É T R NV | question ouverte : montant net social | — |
| | | Net imposable | CGI 83, 154 quinquies, 81 quater, 81 bis | É T R | — | — |
| `legal/protection_sociale` | `ProtectionSocialeComplementaire` | Prévoyance (taux du contrat du dossier, tranches 1 et 2 des cumuls), frais de santé (forfait mensuel du contrat), forfait social ; planchers (part de l'employeur en santé, part salariale Syntec, 1,50 % des cadres) et limites d'exclusion d'assiette et de déduction fiscale contrôlés chaque mois, refus au-delà | CSS L. 911-7, L. 242-1 II 4°, D. 242-1, L. 137-15, L. 137-16, L. 136-1-1 I, L. 136-2 I ; CGI 83 1° quater ; ANI du 17/11/2017 art. 1er et 2 ; Syntec : accord du 27/03/1997 (art. 1er, annexe art. 2), accord du 07/10/2015 (art. 1.1.5) puis, au 01/01/2027, accord du 27/05/2026 (art. 4.1), accord du 24/10/2023 (art. 1.1, 1.2) | É T R NV | question ouverte : protection sociale complémentaire (tranche 2, cumuls, contrôles mensuels, forfait santé) | — |
| `legal/versement_sante` | `ChampVersementSante` | Salarié qui peut relever du versement santé au lieu du régime collectif de frais de santé : contrat à durée déterminée de trois mois au plus, durée du travail prévue au contrat de quinze heures par semaine au plus ; refus (échec fermé) aussi quand la nature du contrat, son terme ou la durée hebdomadaire d'un temps partiel manquent, et pour un forfait en jours réduit | CSS L. 911-7-1 I et III, D. 911-7 ; Syntec : accord du 07/10/2015 (art. 3.2), accord du 27/05/2026 (art. 4.2) | É T R | lectures prudentes (refus plus large) : décompte des trois mois, forfait en jours réduit, dossiers hors Syntec ; versement santé non calculé (D. 911-8) | — |
| `legal/cotisations` | `Cotisations` | Fonctions de ligne (`ligne`, `ligne_patronale`, `ligne_nulle`) appelées par un autre module : assiette × taux arrondi par ligne | voir `CotisationsLegales` | É T R | — | — |
| `legal/rgdu` | `SmicReferenceMois` | SMIC de référence du mois (temps partiel, forfait jours, absence, heures supplémentaires, branches) ; 1 823,03 € confirmé (BOSS AG § 630) | CSS L. 241-13 III et III bis ; D. 241-7 II bis et IV ; décret n° 2025-1228 (12,02 € l'heure, soit 1 823,03 € par mois selon sa notice) | É T R P ; NV pour les branches | question ouverte : SMIC de référence, dérogation de branche (Syntec 2027) | — |
| | `CoefficientRgdu` | Coefficient, falaise à 3 SMIC, réduction de Tdelta | CSS D. 241-7 I à III | É T R P | question ouverte : seuil de sortie sous dérogation de branche | formule, arrondi au dix-millième, valeur maximale, seuil de trois SMIC |
| | `RgduMois` | Montant du mois : anticipé avec régularisation annuelle, ou progressif | CSS D. 241-8, D. 241-9 | É T R P | — | montant d'un premier mois |
| | `VentilationRgdu` | Imputation Urssaf / retraite complémentaire | CSS D. 241-7 VI A | É T R | — | — |
| | `TauxRgdu` | Somme des taux effectifs du périmètre, somme des taux Urssaf, valeur maximale du coefficient (AT/MP et retraite complémentaire plafonnés) | CSS D. 241-7 III et VI A | É T NV | ajoutée avec les paramètres d'entrée ; statut à confirmer en revue juridique | — |
| `legal/pas` | `PrelevementSource` | Taux personnalisé ou grille, contrat court, bornes proratisées arrondies au centime (BOI-IR-PAS-20-20-30-10 § 180) | CGI 204 F, 204 H | É T R NV | question ouverte : arrondi de la retenue, abattement des contrats courts, grille 2027 | — |
| `legal/heures_supplementaires` | `ReductionSalariale` | Réduction salariale ; taux moyen au-dessus du plafond (BOSS HS § 370) | CSS L. 241-17, D. 241-21 | É T R | corrigé (NC4) | — |
| | `DeductionPatronale` | Déduction forfaitaire patronale | CSS L. 241-18, L. 241-18-1, D. 241-24 | É T R | rachat de jours de repos non formalisé | — |
| | `ExonerationImpot` | Exonération d'impôt plafonnée | CGI 81 quater | É T R NV | question ouverte : exonération des heures supplémentaires | — |
| `syntec/syntec_minima` | `MinimumHierarchique` | Minimum annuel, plancher mensuel 95 % / 92 %, complément au départ et en fin d'année | CCN art. 7.1 ; accord du 26/06/2024 art. 1er et 3 | É T R NV | question ouverte : article 7.1, coefficient de l'ETAM 1.1 | — |
| | `GarantieMinimale` | Loi → convention → contrat | C. trav. L. 2253-1 ; accord 2024 art. 3 | É T R | assiettes SMIC et minimum distinctes | — |
| `syntec/syntec_modalites` | `EligibiliteModalites` | Modalités 2 et 3 : champ et seuils de rémunération | Accord du 22/06/1999, chap. II art. 3, 4.1, 4.4 | É T R NV | question ouverte : modalités 2 et 3, condition de rémunération | — |
| `syntec/syntec_prime_vacances` | `PrimeVacances` | Montant global, primes imputables | CCN art. 7.3 | É T R NV | question ouverte : prime de vacances | — |
| `syntec/syntec_maintien_maladie` | `MaintienSalaire` | Maintien légal (base primes comprises, carence de 7 jours) et conventionnel (en brut, base hors primes, sans carence, plafond net obligatoire), IJSS des seuls jours indemnisés, hiérarchie, subrogation | C. trav. L. 1226-1, D. 1226-1 à D. 1226-5 ; CCN art. 9.2 ; CSS R. 323-1, R. 323-11 | É T R NV | question ouverte : paliers, AT/MP, comparaison ; calcul net à net hors Catala | — |
| `conges/conges_payes` | `AcquisitionConges` | 2,5 j/mois, arrêts non professionnels 2 j/mois (24 max), Syntec 5.5 | C. trav. L. 3141-3, L. 3141-5, L. 3141-5-1, L. 3141-7 ; CCN 5.5 | É T R NV | question ouverte : acquisition, Syntec 5.5 | — |
| | `CongesAnciennete` | Congés d'ancienneté Syntec | CCN 5.1 | É T R NV | question ouverte : congés d'ancienneté | — |
| | `ReportMaladie` | Information dans le mois, report de 15 mois, arrêt d'au moins un an | C. trav. L. 3141-19-1, L. 3141-19-2, L. 3141-19-3 | É T R NV | question ouverte : report | — |
| | `IndemniteConges` | Dixième (arrêts à 80 %) ou maintien | C. trav. L. 3141-24, L. 3141-28 ; CCN 5.6 | É T R NV | question ouverte : dixième au prorata | — |
| | `PeriodePrise` | Une prise est hors période si sa date est hors du 1er mai au 31 octobre de l'année de la période de prise de son exercice | C. trav. L. 3141-13, L. 3141-23 | É T R NV | question ouverte : fractionnement (L. 3141-23) | — |
| | `Fractionnement` | Jours de congé supplémentaires de fractionnement : loi (6 jours hors période et plus : 2 ; 3 à 5 : 1, en ouvrables) ; exception de la convention Syntec (5 et plus : 2 ; 3 ou 4 : 1, en ouvrés) ; jours principaux au-delà de 24 (20 en ouvrés) non comptés (lecture NV) | C. trav. L. 3141-23 ; CCN 5.1, 3. | É T R NV | question ouverte : fractionnement (L. 3141-23, Syntec 5.1) | — |
| | `EquivalenceOuvres` | Rapport jours ouvrés / ouvrables : refus en dessous du plancher (jours décomptés par semaine ÷ 6) ou au-dessus de 1 | C. trav. L. 3141-3 ; CCN 5.1, 1. | É T R NV | question ouverte : rapport jours ouvrés / ouvrables | — |

### Hors périmètre (non formalisé)

Alsace-Moselle ; Mayotte ; tolérance de 151,67 h pour le SMIC de référence
de la RGDU (BOSS AG § 630) ; forfait social hors protection sociale
complémentaire ; formation professionnelle et
taxe d'apprentissage ; dispense d'adhésion aux frais de santé, garanties
facultatives et contrats de santé proratisés ; réintégration des contributions
de protection sociale au-delà des limites d'exclusion et de déduction (refusée) ; apprentis dont le contrat date d'avant le 01/03/2025 ;
réduction du plafond pour activité partielle ; calcul net à net du maintien
de salaire ; rachat de jours de repos des forfaits jours ; exonération d'impôt
des apprentis (cumul annuel de CGI 81 bis, fourni en entrée) ; garantie de
rémunération SMIC (assiette D. 3231-6) ; Syntec : congés de
fractionnement, maternité et paternité, indemnités de rupture.

## Entrées et identifiants du référentiel

**Toutes** les entrées des champs d'application non test de `regles/` sont
classées ci-dessous, dans exactement une des catégories : (a) paramètre
du référentiel, (b) donnée du salarié, du contrat ou de l'établissement,
(c) variable du mois ou cumul, `compteur` (quantité constatée), `contrat`
(valeur individuelle du contrat), (d) valeur fournie par un autre champ
d'application. Une entrée dont le type est une structure déclarée dans
`regles/` (par exemple `Cotisations.TauxCotisations`) est classée champ par
champ ; une liste est classée en bloc.

La table (a) est la table de correspondance de `paie-referentiel` : les noms
ne sont **pas** toujours identiques (par exemple `plafond_jours_total` ↔
`conges-plafond-jours`), seule cette table fait foi.

Le classement est vérifié par `scripts/correspondance_regles.py` (recette
`just correspondance`, dans `just ci`). Le script lit les entrées dans la
forme typée produite par le compilateur (`catala dcalc`), pas dans le texte.
Il échoue si une entrée n'est pas classée ou l'est deux fois, si une ligne ne
correspond plus à aucune entrée, si un identifiant (a) n'a pas de fichier
dans `referentiel/` (une ligne (a) « absent » doit citer son issue), si une
source (d) n'existe pas dans la forme typée, ou si une entrée (b) ou (c) n'a
pas de justification et de donnée réelle (préfixe `fiche salarié`, `fiche
contrat`, `fiche établissement`, `fiche entreprise`, `saisie de paie`,
`événement`, `cumul`, `calendrier de paie` ou `calcul du moteur`) ou évoque un
paramètre réglementaire sans exception nominative (voir plus bas).

Conversions : un paramètre `entier` ou `nombre` alimente une entrée
`décimal` sans perte ; `conges-report-maladie-mois` et
`conges-delai-information-mois` (nombres de mois) alimentent des `durée` en
mois ; le barème `syntec/conges-anciennete-jours` alimente la liste
`paliers` (borne inférieure de chaque tranche, valeur). `fraction_du_smic`
ne vaut que pour les contrats d'apprentissage conclus depuis le 01/03/2025 :
le moteur doit refuser les contrats antérieurs (échec fermé), faute de
dimension « date de conclusion ». Les dimensions (`categorie_effectif`,
`territoire`, `commune`, `idcc`…) sont celles du fichier du référentiel.

### (a) Paramètres du référentiel

<!-- parametre:debut -->
| Entrée Catala | Paramètre du référentiel |
|---|---|
| `Assiettes.AssietteCsgCrds.csg_abattement` | `csg-crds/csg-abattement` |
| `Assiettes.PlafondPeriode.pmss` | `securite-sociale/pmss` |
| `Conges_payes.AcquisitionConges.jours_par_mois` | `conges/conges-jours-par-mois` |
| `Conges_payes.AcquisitionConges.jours_par_mois_arret_non_professionnel` | `conges/conges-jours-par-mois-arret-non-professionnel` |
| `Conges_payes.AcquisitionConges.plafond_jours_arret_non_professionnel` | `conges/conges-plafond-jours-arret-non-professionnel` |
| `Conges_payes.AcquisitionConges.plafond_jours_total` | `conges/conges-plafond-jours` |
| `Conges_payes.Fractionnement.jours_deux_jours` | `conges/conges-fractionnement-jours-deux-jours` |
| `Conges_payes.EquivalenceOuvres.jours_semaine_ouvrables` | `conges/conges-semaine-jours-ouvrables` |
| `Conges_payes.Fractionnement.syntec_jours_deux_jours` | `syntec/conges-syntec-fractionnement-jours-deux-jours` |
| `Conges_payes.Fractionnement.syntec_jours_un_jour` | `syntec/conges-syntec-fractionnement-jours-un-jour` |
| `Conges_payes.Fractionnement.syntec_plafond_principal` | `syntec/conges-syntec-fractionnement-plafond-principal-jours` |
| `Conges_payes.Fractionnement.syntec_seuil_deux_jours` | `syntec/conges-syntec-fractionnement-seuil-deux-jours` |
| `Conges_payes.Fractionnement.syntec_seuil_un_jour` | `syntec/conges-syntec-fractionnement-seuil-un-jour` |
| `Conges_payes.Fractionnement.jours_un_jour` | `conges/conges-fractionnement-jours-un-jour` |
| `Conges_payes.Fractionnement.plafond_principal` | `conges/conges-fractionnement-plafond-principal-jours` |
| `Conges_payes.Fractionnement.seuil_deux_jours` | `conges/conges-fractionnement-seuil-deux-jours` |
| `Conges_payes.Fractionnement.seuil_un_jour` | `conges/conges-fractionnement-seuil-un-jour` |
| `Conges_payes.PeriodePrise.mois_debut` | `conges/conges-periode-prise-mois-debut` |
| `Conges_payes.PeriodePrise.mois_fin` | `conges/conges-periode-prise-mois-fin` |
| `Conges_payes.CongesAnciennete.paliers` | `syntec/conges-anciennete-jours` |
| `Conges_payes.IndemniteConges.fraction_indemnite` | `conges/conges-indemnite-fraction` |
| `Conges_payes.IndemniteConges.prise_en_compte_arrets_non_professionnels` | `conges/conges-prise-en-compte-arrets-non-professionnels` |
| `Conges_payes.ReportMaladie.delai_information` | `conges/conges-delai-information-mois` |
| `Conges_payes.ReportMaladie.duree_report` | `conges/conges-report-maladie-mois` |
| `Cotisations.PlafondExonerationApprenti.duree_legale_mensuelle` | `smic/duree-legale-mensuelle` |
| `Cotisations.PlafondExonerationApprenti.fraction_du_smic` | `divers/apprenti-exoneration-salariale-fraction-smic` |
| `Cotisations.PlafondExonerationApprenti.smic_horaire` | `smic/smic-horaire` |
| `Cotisations.TauxCotisations.aa_ceg_t1_employeur` | `retraite/aa-ceg-t1-employeur` |
| `Cotisations.TauxCotisations.aa_ceg_t1_salarie` | `retraite/aa-ceg-t1-salarie` |
| `Cotisations.TauxCotisations.aa_ceg_t2_employeur` | `retraite/aa-ceg-t2-employeur` |
| `Cotisations.TauxCotisations.aa_ceg_t2_salarie` | `retraite/aa-ceg-t2-salarie` |
| `Cotisations.TauxCotisations.aa_cet_employeur` | `retraite/aa-cet-employeur` |
| `Cotisations.TauxCotisations.aa_cet_salarie` | `retraite/aa-cet-salarie` |
| `Cotisations.TauxCotisations.aa_t1_employeur` | `retraite/aa-t1-employeur` |
| `Cotisations.TauxCotisations.aa_t1_limite_pass` | `retraite/aa-t1-limite-pass` |
| `Cotisations.TauxCotisations.aa_t1_salarie` | `retraite/aa-t1-salarie` |
| `Cotisations.TauxCotisations.aa_t2_employeur` | `retraite/aa-t2-employeur` |
| `Cotisations.TauxCotisations.aa_t2_limite_pass` | `retraite/aa-t2-limite-pass` |
| `Cotisations.TauxCotisations.aa_t2_salarie` | `retraite/aa-t2-salarie` |
| `Cotisations.TauxCotisations.ags_employeur` | `chomage/ags-employeur` |
| `Cotisations.TauxCotisations.allocations_familiales_employeur` | `securite-sociale/allocations-familiales-employeur` |
| `Cotisations.TauxCotisations.apec_employeur` | `retraite/apec-employeur` |
| `Cotisations.TauxCotisations.apec_limite_plafonds` | `retraite/apec-limite-pass` |
| `Cotisations.TauxCotisations.apec_salarie` | `retraite/apec-salarie` |
| `Cotisations.TauxCotisations.at_mp_taux` | `securite-sociale/at-mp-taux` |
| `Cotisations.TauxCotisations.chomage_employeur` | `chomage/chomage-employeur` |
| `Cotisations.TauxCotisations.contribution_dialogue_social` | `securite-sociale/contribution-dialogue-social` |
| `Cotisations.TauxCotisations.crds` | `csg-crds/crds` |
| `Cotisations.TauxCotisations.csa_employeur` | `securite-sociale/csa-employeur` |
| `Cotisations.TauxCotisations.csg_abattement` | `csg-crds/csg-abattement` |
| `Cotisations.TauxCotisations.csg_abattement_limite_pass` | `csg-crds/csg-abattement-limite-pass` |
| `Cotisations.TauxCotisations.csg_deductible` | `csg-crds/csg-deductible` |
| `Cotisations.TauxCotisations.csg_non_deductible` | `csg-crds/csg-non-deductible` |
| `Cotisations.TauxCotisations.fnal_employeur` | `securite-sociale/fnal-employeur` |
| `Cotisations.TauxCotisations.maladie_employeur` | `securite-sociale/maladie-employeur` |
| `Cotisations.TauxCotisations.plafond_chomage_ags_multiple_pass` | `chomage/plafond-chomage-ags-multiple-pass` |
| `Cotisations.TauxCotisations.versement_mobilite_taux` | `securite-sociale/versement-mobilite` |
| `Cotisations.TauxCotisations.vieillesse_deplafonnee_employeur` | `securite-sociale/vieillesse-deplafonnee-employeur` |
| `Cotisations.TauxCotisations.vieillesse_deplafonnee_salarie` | `securite-sociale/vieillesse-deplafonnee-salarie` |
| `Cotisations.TauxCotisations.vieillesse_plafonnee_employeur` | `securite-sociale/vieillesse-plafonnee-employeur` |
| `Cotisations.TauxCotisations.vieillesse_plafonnee_salarie` | `securite-sociale/vieillesse-plafonnee-salarie` |
| `Heures_supplementaires.DeductionPatronale.hs_deduction_forfaitaire_patronale` | `allegements/hs-deduction-forfaitaire-patronale` |
| `Heures_supplementaires.ExonerationImpot.hs_exoneration_ir_plafond` | `allegements/hs-exoneration-ir-plafond` |
| `Heures_supplementaires.ReductionSalariale.aa_ceg_t1_salarie` | `retraite/aa-ceg-t1-salarie` |
| `Heures_supplementaires.ReductionSalariale.aa_t1_salarie` | `retraite/aa-t1-salarie` |
| `Heures_supplementaires.ReductionSalariale.hs_reduction_salariale_taux_max` | `allegements/hs-reduction-salariale-taux-max` |
| `Heures_supplementaires.ReductionSalariale.vieillesse_deplafonnee_salarie` | `securite-sociale/vieillesse-deplafonnee-salarie` |
| `Heures_supplementaires.ReductionSalariale.vieillesse_plafonnee_salarie` | `securite-sociale/vieillesse-plafonnee-salarie` |
| `Pas.PrelevementSource.pas_abattement_contrats_courts` | `pas/pas-abattement-contrats-courts` |
| `Pas.PrelevementSource.pas_taux_non_personnalise` | `pas/pas-taux-non-personnalise` |
| `Rgdu.CoefficientRgdu.rgdu_p` | `allegements/rgdu-p` |
| `Rgdu.CoefficientRgdu.rgdu_seuil_sortie_multiple_smic` | `allegements/rgdu-seuil-sortie-multiple-smic` |
| `Rgdu.CoefficientRgdu.rgdu_tdelta` | `allegements/rgdu-tdelta` |
| `Rgdu.CoefficientRgdu.rgdu_tmin` | `allegements/rgdu-tmin` |
| `Rgdu.RgduMois.rgdu_p` | `allegements/rgdu-p` |
| `Rgdu.RgduMois.rgdu_seuil_sortie_multiple_smic` | `allegements/rgdu-seuil-sortie-multiple-smic` |
| `Rgdu.RgduMois.rgdu_tdelta` | `allegements/rgdu-tdelta` |
| `Rgdu.RgduMois.rgdu_tmin` | `allegements/rgdu-tmin` |
| `Rgdu.SmicReferenceMois.jours_forfait_reference` | `allegements/rgdu-forfait-jours-reference` |
| `Rgdu.SmicReferenceMois.minimum_branche_horaire` | absent : montant de l'arrêté annuel de D. 241-6 I 2°, non publié ; un paramètre national ne peut pas être déclaré sans valeur |
| `Rgdu.SmicReferenceMois.rgdu_heures_annuelles_reference` | `allegements/rgdu-heures-annuelles-reference` |
| `Rgdu.SmicReferenceMois.rgdu_smic_reference_horaire` | `allegements/rgdu-smic-reference-horaire` |
| `Rgdu.TauxRgdu.allocations_familiales_employeur` | `securite-sociale/allocations-familiales-employeur` |
| `Rgdu.TauxRgdu.at_mp_taux` | `securite-sociale/at-mp-taux` |
| `Rgdu.TauxRgdu.chomage_employeur` | `chomage/chomage-employeur` |
| `Rgdu.TauxRgdu.csa_employeur` | `securite-sociale/csa-employeur` |
| `Rgdu.TauxRgdu.fnal_employeur` | `securite-sociale/fnal-employeur` |
| `Rgdu.TauxRgdu.maladie_employeur` | `securite-sociale/maladie-employeur` |
| `Rgdu.TauxRgdu.rgdu_at_mp_taux_imputable_max` | `allegements/rgdu-at-mp-taux-imputable-max` |
| `Rgdu.TauxRgdu.rgdu_part_retraite_complementaire_imputable` | `allegements/rgdu-part-retraite-complementaire-imputable` |
| `Rgdu.TauxRgdu.rgdu_tdelta` | `allegements/rgdu-tdelta` |
| `Rgdu.TauxRgdu.rgdu_tmin` | `allegements/rgdu-tmin` |
| `Rgdu.TauxRgdu.vieillesse_deplafonnee_employeur` | `securite-sociale/vieillesse-deplafonnee-employeur` |
| `Rgdu.TauxRgdu.vieillesse_plafonnee_employeur` | `securite-sociale/vieillesse-plafonnee-employeur` |
| `Syntec_maintien_maladie.ParametresLoi.annees_anciennete_requises` | `divers/maintien-legal-anciennete-requise-annees` |
| `Syntec_maintien_maladie.ParametresLoi.annees_par_periode` | `divers/maintien-legal-annees-par-periode` |
| `Syntec_maintien_maladie.ParametresLoi.jours_ajoutes_par_periode` | `divers/maintien-legal-jours-ajoutes-par-periode` |
| `Syntec_maintien_maladie.ParametresLoi.jours_de_carence` | `divers/maintien-legal-carence-jours` |
| `Syntec_maintien_maladie.ParametresLoi.jours_par_taux_de_base` | `divers/maintien-legal-jours-par-taux-base` |
| `Syntec_maintien_maladie.ParametresLoi.jours_par_taux_maximum` | `divers/maintien-legal-jours-par-taux-max` |
| `Syntec_maintien_maladie.ParametresLoi.taux_premiere_periode` | `divers/maintien-legal-taux-premiere-periode` |
| `Syntec_maintien_maladie.ParametresLoi.taux_seconde_periode` | `divers/maintien-legal-taux-seconde-periode` |
| `Syntec_maintien_maladie.ParametresSyntec.annees_anciennete_requises` | `syntec/maintien-anciennete-requise-annees` |
| `Syntec_maintien_maladie.ParametresSyntec.annees_palier_etam` | `syntec/maintien-palier-etam-annees` |
| `Syntec_maintien_maladie.ParametresSyntec.etam_jours_plein_apres_palier` | `syntec/maintien-etam-jours-plein-apres-palier` |
| `Syntec_maintien_maladie.ParametresSyntec.etam_jours_plein_avant_palier` | `syntec/maintien-etam-jours-plein-avant-palier` |
| `Syntec_maintien_maladie.ParametresSyntec.etam_jours_reduit_apres_palier` | `syntec/maintien-etam-jours-reduit-apres-palier` |
| `Syntec_maintien_maladie.ParametresSyntec.etam_jours_reduit_avant_palier` | `syntec/maintien-etam-jours-reduit-avant-palier` |
| `Syntec_maintien_maladie.ParametresSyntec.ic_jours_plein` | `syntec/maintien-ic-jours-plein` |
| `Syntec_maintien_maladie.ParametresSyntec.ic_jours_reduit` | `syntec/maintien-ic-jours-reduit` |
| `Syntec_maintien_maladie.ParametresSyntec.taux_plein` | `syntec/maintien-taux-plein` |
| `Syntec_maintien_maladie.ParametresSyntec.taux_reduit` | `syntec/maintien-taux-reduit` |
| `Syntec_minima.GarantieMinimale.duree_legale_mensuelle` | `smic/duree-legale-mensuelle` |
| `Syntec_minima.GarantieMinimale.minimum_conventionnel` | `syntec/minimum-conventionnel` |
| `Syntec_minima.GarantieMinimale.smic_horaire` | `smic/smic-horaire` |
| `Syntec_minima.MinimumHierarchique.minimum_conventionnel` | `syntec/minimum-conventionnel` |
| `Syntec_minima.MinimumHierarchique.plancher_mensuel_fraction` | `syntec/plancher-mensuel-fraction` |
| `Syntec_minima.MinimumHierarchique.plancher_mensuel_fraction_avec_treizieme_mois` | `syntec/plancher-mensuel-fraction-treizieme-mois` |
| `Syntec_modalites.EligibiliteModalites.minimum_conventionnel` | `syntec/minimum-conventionnel` |
| `Syntec_modalites.EligibiliteModalites.modalite_2_seuil_minimum_pourcentage` | `syntec/modalite-2-seuil-minimum-pourcentage` |
| `Syntec_modalites.EligibiliteModalites.modalite_2_seuil_pass` | `syntec/modalite-2-seuil-pass` |
| `Syntec_modalites.EligibiliteModalites.modalite_3_jours_annuels` | `syntec/modalite-3-jours-annuels` |
| `Syntec_modalites.EligibiliteModalites.modalite_3_seuil_pass_multiple` | `syntec/modalite-3-seuil-pass-multiple` |
| `Syntec_modalites.EligibiliteModalites.modalite_3_seuil_position_2_3` | `syntec/modalite-3-seuil-position-2-3` |
| `Syntec_modalites.EligibiliteModalites.modalite_3_seuil_position_3_1_et_plus` | `syntec/modalite-3-seuil-position-3-1-et-plus` |
| `Syntec_modalites.EligibiliteModalites.pass` | `securite-sociale/pass` |
| `Syntec_prime_vacances.PrimeVacances.prime_vacances_taux_minimum` | `syntec/prime-vacances-taux-minimum` |
| `Versement_sante.ChampVersementSante.contrat_mois_maximum` | `prevoyance-sante/versement-sante-contrat-mois-max` |
| `Versement_sante.ChampVersementSante.heures_hebdomadaires_maximum` | `prevoyance-sante/versement-sante-heures-hebdomadaires-max` |
| `Versement_sante.ChampVersementSante.jours_forfait_reference` | `allegements/rgdu-forfait-jours-reference` |
| `Assiettes.PlafondPeriode.duree_legale_mensuelle` | `smic/duree-legale-mensuelle` |
| `Syntec_minima.MinimumHierarchique.duree_legale_mensuelle` | `smic/duree-legale-mensuelle` |
| `Protection_sociale.LimitesProtectionSociale.deduction_fraction_plafond` | `prevoyance-sante/psc-deduction-ir-fraction-plafond` |
| `Protection_sociale.LimitesProtectionSociale.deduction_fraction_remuneration` | `prevoyance-sante/psc-deduction-ir-fraction-remuneration` |
| `Protection_sociale.LimitesProtectionSociale.deduction_plafond_fraction` | `prevoyance-sante/psc-deduction-ir-plafond-fraction` |
| `Protection_sociale.LimitesProtectionSociale.deduction_plafond_multiple` | `prevoyance-sante/psc-deduction-ir-plafond-multiple` |
| `Protection_sociale.LimitesProtectionSociale.exclusion_fraction_plafond` | `prevoyance-sante/psc-exclusion-fraction-plafond` |
| `Protection_sociale.LimitesProtectionSociale.exclusion_fraction_remuneration` | `prevoyance-sante/psc-exclusion-fraction-remuneration` |
| `Protection_sociale.LimitesProtectionSociale.exclusion_plafond_fraction` | `prevoyance-sante/psc-exclusion-plafond-fraction` |
| `Protection_sociale.LimitesProtectionSociale.prevoyance_cadre_taux_employeur_minimal` | `syntec/prevoyance-cadre-garantie-employeur-t1` |
| `Protection_sociale.LimitesProtectionSociale.sante_part_employeur_minimale` | `prevoyance-sante/psc-sante-part-employeur-min` |
| `Protection_sociale.ProtectionSocialeComplementaire.forfait_social_taux` | `securite-sociale/forfait-social-prevoyance` |
| `Protection_sociale.ProtectionSocialeComplementaire.prevoyance_part_salariale_maximale` | `syntec/prevoyance-part-salarie-max` |
| `Protection_sociale.ProtectionSocialeComplementaire.sante_cotisation_patronale` | `prevoyance-sante/psc-sante-cotisation-patronale` |
| `Protection_sociale.ProtectionSocialeComplementaire.sante_cotisation_salariale` | `prevoyance-sante/psc-sante-cotisation-salariale` |
| `Protection_sociale.TauxPrevoyance.patronal_tranche_1` | `prevoyance-sante/psc-prevoyance-taux-patronal` |
| `Protection_sociale.TauxPrevoyance.patronal_tranche_2` | `prevoyance-sante/psc-prevoyance-taux-patronal` |
| `Protection_sociale.TauxPrevoyance.salarial_tranche_1` | `prevoyance-sante/psc-prevoyance-taux-salarial` |
| `Protection_sociale.TauxPrevoyance.salarial_tranche_2` | `prevoyance-sante/psc-prevoyance-taux-salarial` |
<!-- parametre:fin -->

### (b) Données du salarié, du contrat ou de l'établissement

<!-- dossier:debut -->
| Entrée Catala | Justification | Donnée réelle |
|---|---|---|
| `Assiettes.PlafondPeriode.date_debut_contrat` | date de début du contrat | fiche contrat : date d'embauche |
| `Assiettes.PlafondPeriode.date_fin_contrat` | date de fin du contrat, si connue | fiche contrat : date de fin |
| `Assiettes.PlafondPeriode.horaire_collectif_mensuel` | horaire collectif de l'établissement ou durée conventionnelle, s'il en existe une ; sinon absent (le défaut légal est appliqué en Catala) | fiche établissement : horaire collectif |
| `Assiettes.PlafondPeriode.option_proratisation_temps_partiel` | option de l'employeur (R. 242-2 I) | fiche établissement : option de paie |
| `Assiettes.PlafondPeriode.temps_partiel` | le contrat est à temps partiel | fiche contrat : type de temps de travail |
| `Conges_payes.AcquisitionConges.convention_syntec_applicable` | convention collective de l'établissement | fiche établissement : IDCC |
| `Conges_payes.Fractionnement.accord_individuel_derogation` | accord individuel du salarié dérogeant à L. 3141-23 | fiche salarié : accord individuel de fractionnement |
| `Conges_payes.Fractionnement.convention_syntec_applicable` | convention collective de l'établissement | fiche établissement : IDCC |
| `Cotisations.CotisationsLegales.apprenti` | contrat d'apprentissage | fiche contrat : nature du contrat |
| `Cotisations.CotisationsLegales.assujetti_assurance_chomage` | salarié relevant de l'assurance chômage | fiche contrat : régime d'assurance chômage |
| `Cotisations.CotisationsLegales.assujetti_versement_mobilite` | établissement assujetti au versement mobilité | fiche établissement : assujettissement au versement mobilité |
| `Cotisations.CotisationsLegales.cadre` | statut cadre | fiche contrat : statut catégoriel |
| `Cotisations.CotisationsLegales.categorie_effectif` | catégorie d'effectif de l'entreprise | fiche entreprise : effectif annuel |
| `Heures_supplementaires.DeductionPatronale.eligible` | conditions de L. 241-18 / L. 241-18-1 remplies | fiche entreprise : conditions de la déduction |
| `Pas.PrelevementSource.contrat_court_premiers_mois` | contrat de deux mois au plus, dans ses deux premiers mois | fiche contrat : durée initiale et date d'embauche |
| `Pas.PrelevementSource.option_taux_non_personnalise` | option du salarié (204 H IV) | fiche salarié : option déclarée |
| `Pas.PrelevementSource.taux_personnalise` | taux transmis par l'administration (compte rendu métier) | fiche salarié : dernier taux reçu dans le compte rendu métier |
| `Rgdu.RgduMois.eligible` | salarié dans le champ de L. 241-13 II | fiche contrat : régime d'assurance chômage et nature du contrat |
| `Rgdu.RgduMois.mode` | mode de régularisation choisi par l'employeur | fiche établissement : option de paie |
| `Rgdu.SmicReferenceMois.forfait_jours` | convention de forfait en jours | fiche contrat : convention de forfait |
| `Syntec_maintien_maladie.MaintienSalaire.categorie` | catégorie ETAM ou IC | fiche contrat : catégorie conventionnelle |
| `Syntec_maintien_maladie.MaintienSalaire.complement_contractuel` | garantie prévue par le contrat, s'il y en a une | fiche contrat : clause de maintien |
| `Syntec_maintien_maladie.MaintienSalaire.conditions_legales_remplies` | conditions de L. 1226-1 (justificatif, prise en charge, lieu des soins) | événement : arrêt de travail saisi avec ses justificatifs |
| `Syntec_maintien_maladie.MaintienSalaire.convention_syntec_applicable` | convention collective de l'établissement | fiche établissement : IDCC |
| `Syntec_maintien_maladie.MaintienSalaire.origine` | origine de l'arrêt | événement : arrêt de travail saisi |
| `Syntec_maintien_maladie.MaintienSalaire.subrogation` | subrogation de l'employeur (R. 323-11) | fiche établissement : subrogation pratiquée |
| `Syntec_minima.GarantieMinimale.horaire_collectif_mensuel` | horaire collectif de l'établissement ou durée conventionnelle, s'il en existe une ; sinon absent (le défaut légal est appliqué en Catala) | fiche établissement : horaire collectif |
| `Syntec_minima.GarantieMinimale.salaire_contractuel` | salaire fixé par le contrat | fiche contrat : salaire de base |
| `Syntec_minima.MinimumHierarchique.horaire_collectif_mensuel` | horaire collectif de l'établissement ou durée conventionnelle, s'il en existe une ; sinon absent (le défaut légal est appliqué en Catala) | fiche établissement : horaire collectif |
| `Syntec_minima.MinimumHierarchique.treizieme_mois` | existence d'un 13e mois | fiche contrat : clause de 13e mois |
| `Syntec_modalites.EligibiliteModalites.accord_entreprise_modalite_2` | accord d'entreprise ouvrant la modalité 2 | fiche entreprise : accords collectifs |
| `Syntec_modalites.EligibiliteModalites.categorie` | catégorie ETAM ou IC | fiche contrat : catégorie conventionnelle |
| `Syntec_modalites.EligibiliteModalites.mandataire_social` | mandataire social | fiche salarié : mandat social |
| `Syntec_modalites.EligibiliteModalites.position` | position de classification | fiche contrat : position de classification |
| `Syntec_prime_vacances.PrimeVacances.primes_versees` | primes versées par l'entreprise dans l'année | cumul : primes versées dans l'année, par nature |
| `Protection_sociale.ProtectionSocialeComplementaire.assujetti_forfait_social` | employeur d'au moins onze salariés (CSS L. 137-15) | fiche entreprise : effectif annuel |
| `Protection_sociale.ProtectionSocialeComplementaire.categorie` | catégorie objective du salarié pour la prévoyance et la santé | fiche contrat : statut catégoriel |
| `Protection_sociale.ProtectionSocialeComplementaire.convention_syntec_applicable` | convention collective de l'établissement | fiche établissement : IDCC |
| `Versement_sante.ChampVersementSante.date_debut_contrat` | date de début du contrat | fiche contrat : date d'embauche |
| `Versement_sante.ChampVersementSante.nature_contrat` | nature du contrat (durée indéterminée ou déterminée) et, pour un contrat à durée déterminée, son terme s'il est précis | fiche contrat : nature du contrat et date de fin |
| `Versement_sante.ChampVersementSante.temps_de_travail` | temps de travail prévu au contrat : durée hebdomadaire en heures, ou temps plein ou partiel sans elle, ou jours de la convention de forfait | fiche contrat : type de temps de travail et durée prévue |
<!-- dossier:fin -->

### (c) Variables du mois et cumuls

<!-- mois:debut -->
| Entrée Catala | Justification | Donnée réelle |
|---|---|---|
| `Assiettes.AssietteCumulee.cumul_assiette_anterieure` | cumul annuel | cumul : cumul assiette anterieure |
| `Assiettes.AssietteCumulee.cumul_plafond_anterieur` | cumul annuel | cumul : cumul plafond anterieur |
| `Assiettes.AssietteCumulee.cumul_remuneration_anterieure` | cumul annuel | cumul : cumul remuneration anterieure |
| `Assiettes.AssietteCumulee.remuneration_periode` | rémunération du mois | calcul du moteur : brut soumis du mois |
| `Assiettes.PlafondPeriode.dernier_jour_du_mois` | période de paie | calendrier de paie |
| `Assiettes.PlafondPeriode.premier_jour_du_mois` | période de paie | calendrier de paie |
| `Conges_payes.IndemniteConges.remuneration_arrets_non_professionnels` | cumul de la période de référence | cumul : remuneration arrets non professionnels |
| `Conges_payes.IndemniteConges.remuneration_maintien` | rémunération qui aurait été perçue pendant le congé | calcul du moteur : salaire de la période de congé |
| `Conges_payes.IndemniteConges.remuneration_reference` | cumul de la période de référence | cumul : remuneration reference |
| `Conges_payes.ReportMaladie.date_fin_periode_reference` | période de référence | fiche établissement : période de référence des congés |
| `Conges_payes.ReportMaladie.date_information` | événement : information du salarié | événement : information remise au salarié |
| `Conges_payes.ReportMaladie.date_reprise` | événement : reprise du travail | événement : reprise du travail |
| `Conges_payes.ReportMaladie.suspendu_depuis_un_an_a_la_fin_de_la_reference` | constat sur l'arrêt à la fin de la période de référence | événement : arrêt de travail saisi |
| `Conges_payes.PeriodePrise.date_prise` | date de la prise | saisie de paie : absences pour congés payés |
| `Conges_payes.PeriodePrise.date_fin_exercice` | dernier jour de la période de référence de l'exercice | fiche établissement : période de référence des congés |
| `Cotisations.CotisationsLegales.elements_csg_sans_reduction` | éléments du mois sans réduction pour frais | calcul du moteur : contributions patronales de prévoyance et de frais de santé (total_patronal de Protection_sociale) |
| `Cotisations.CotisationsLegales.remuneration_brute` | rémunération du mois | calcul du moteur : brut soumis du mois (rubriques) |
| `Cotisations.CumulsAnnuels.apec` | cumul annuel | cumul : apec |
| `Cotisations.CumulsAnnuels.cet` | cumul annuel | cumul : cet |
| `Cotisations.CumulsAnnuels.csg_dans_la_limite` | cumul annuel | cumul : csg_dans_la_limite |
| `Cotisations.CumulsAnnuels.revenus_csg` | cumul annuel | cumul : revenus_csg |
| `Cotisations.CumulsAnnuels.chomage` | cumul annuel | cumul : chomage |
| `Cotisations.CumulsAnnuels.plafond` | cumul annuel | cumul : plafond |
| `Cotisations.CumulsAnnuels.remuneration` | cumul annuel | cumul : remuneration |
| `Cotisations.CumulsAnnuels.tranche_1` | cumul annuel | cumul : tranche 1 |
| `Cotisations.CumulsAnnuels.tranche_2` | cumul annuel | cumul : tranche 2 |
| `Heures_supplementaires.DeductionPatronale.sommes_dues_urssaf` | sommes dues pour le mois | calcul du moteur : total des lignes Urssaf de CotisationsLegales |
| `Heures_supplementaires.ExonerationImpot.cotisations_salariales_deductibles_au_titre_des_heures` | montant du mois | calcul du moteur : cotisations sur la rémunération des heures |
| `Heures_supplementaires.ExonerationImpot.csg_deductible_au_titre_des_heures` | montant du mois | calcul du moteur : CSG déductible sur la rémunération des heures |
| `Heures_supplementaires.ExonerationImpot.cumul_exonere_anterieur` | cumul annuel | cumul : cumul exonere anterieur |
| `Heures_supplementaires.ReductionSalariale.cotisations_dues_au_titre_des_heures` | montant du mois | calcul du moteur : cotisations sur la rémunération des heures |
| `Heures_supplementaires.ReductionSalariale.cotisations_vieillesse_legales_dues` | montant du mois | calcul du moteur : lignes de vieillesse salariale de CotisationsLegales |
| `Heures_supplementaires.ReductionSalariale.cotisations_vieillesse_salariales_totales` | montant du mois | calcul du moteur : lignes de vieillesse et de retraite complémentaire salariales de CotisationsLegales |
| `Heures_supplementaires.ReductionSalariale.lots` | heures supplémentaires du mois | saisie de paie : heures supplémentaires et majorations |
| `Heures_supplementaires.ReductionSalariale.remuneration_totale` | rémunération du mois | calcul du moteur : brut soumis du mois |
| `Nets.Nets.autres_retenues` | retenues du mois | saisie de paie : acomptes, avances, saisies |
| `Nets.Nets.cotisations_salariales_facultatives` | montant du mois | calcul du moteur : cotisations des garanties facultatives |
| `Nets.Nets.cotisations_salariales_non_deductibles` | montant du mois | calcul du moteur : cotisations hors limites de déduction |
| `Nets.Nets.part_patronale_frais_de_sante` | montant du mois | calcul du moteur : cotisation patronale du contrat santé (part_patronale_frais_de_sante de Protection_sociale) |
| `Nets.Nets.remuneration_brute` | rémunération du mois | calcul du moteur : brut du mois (rubriques) |
| `Nets.Nets.salaire_apprenti_exonere_impot` | montant du mois | calcul du moteur : cumul annuel du salaire d'apprenti |
| `Nets.Nets.sommes_brutes_hors_remuneration` | montant du mois | calcul du moteur : parts patronales de protection sociale complémentaire |
| `Nets.Nets.versements_non_soumis` | montant du mois | saisie de paie : frais, indemnités non soumises |
| `Pas.PrelevementSource.coefficient_periode` | période du versement | calendrier de paie : période du versement |
| `Rgdu.RgduMois.cumul_reduction_anterieure` | cumul annuel | cumul : cumul reduction anterieure |
| `Rgdu.RgduMois.cumul_remuneration_anterieure` | cumul annuel | cumul : cumul remuneration anterieure |
| `Rgdu.RgduMois.cumul_smic_anterieur` | cumul annuel | cumul : cumul smic anterieur |
| `Rgdu.RgduMois.dernier_mois` | dernier mois de l'année ou du contrat | calendrier de paie |
| `Rgdu.RgduMois.remuneration_mois` | rémunération du mois | calcul du moteur : brut soumis du mois |
| `Rgdu.SmicReferenceMois.remuneration_affectee_due` | rémunération du mois | calcul du moteur : rubriques affectées par l'absence |
| `Rgdu.SmicReferenceMois.remuneration_affectee_si_present` | rémunération du mois | calcul du moteur : rubriques affectées, mois complet |
| `Syntec_maintien_maladie.MaintienSalaire.ijss_brutes_jours_indemnises_convention` | IJSS de la période | saisie de paie : attestation d'IJSS de la CPAM |
| `Syntec_maintien_maladie.MaintienSalaire.ijss_brutes_jours_indemnises_loi` | IJSS de la période | saisie de paie : attestation d'IJSS de la CPAM |
| `Syntec_maintien_maladie.MaintienSalaire.ijss_nettes_periode` | IJSS de la période | saisie de paie : attestation d'IJSS de la CPAM |
| `Syntec_maintien_maladie.MaintienSalaire.plafond_net_convention` | plafond net à net du mois (calcul hors Catala) | calcul du moteur : net habituel moins IJSS nettes (net à net) |
| `Syntec_maintien_maladie.MaintienSalaire.prevoyance_employeur_jours_indemnises_loi` | prestations de la période | saisie de paie : décompte de l'organisme de prévoyance |
| `Syntec_maintien_maladie.MaintienSalaire.prevoyance_jours_indemnises_convention` | prestations de la période | saisie de paie : décompte de l'organisme de prévoyance |
| `Syntec_maintien_maladie.MaintienSalaire.salaire_journalier_reference_convention` | salaire journalier du mois | calcul du moteur : salaire de base hors primes / jours |
| `Syntec_maintien_maladie.MaintienSalaire.salaire_journalier_reference_loi` | salaire journalier du mois | calcul du moteur : rémunération brute habituelle / jours |
| `Syntec_minima.MinimumHierarchique.depart_en_cours_d_annee` | événement du mois | événement : sortie du salarié |
| `Syntec_minima.MinimumHierarchique.dernier_mois_de_l_annee` | période de paie | calendrier de paie |
| `Syntec_minima.MinimumHierarchique.remuneration_annuelle_retenue` | cumul annuel | cumul : remuneration annuelle retenue |
| `Syntec_minima.MinimumHierarchique.remuneration_mensuelle_retenue` | rémunération du mois | calcul du moteur : rubriques de l'assiette de l'article 7.1 |
| `Syntec_modalites.EligibiliteModalites.remuneration_annuelle` | cumul annuel | cumul : remuneration annuelle |
| `Syntec_prime_vacances.PrimeVacances.masse_indemnites_conges_payes` | cumul annuel de l'entreprise | cumul : masse indemnites conges payes |
| `Protection_sociale.ProtectionSocialeComplementaire.remuneration_brute` | rémunération du mois | calcul du moteur : brut soumis du mois |
<!-- mois:fin -->

### Compteurs constatés pour le salarié

Quantité réellement saisie ou cumulée pour ce salarié (jours, heures, mois,
années), de type entier ou décimal. Colonnes : unité (`jours`, `heures`,
`mois` ou `années`), justification, donnée réelle avec un préfixe `saisie de
paie`, `événement` ou `cumul`. Le motif « durée » y est admis ; les motifs
taux, plafond, SMIC… restent refusés, ainsi qu'un nom de la forme
`<unité>_par_<unité>` ou égal à un identifiant du référentiel.

<!-- compteur:debut -->
| Entrée Catala | Unité | Justification | Donnée réelle |
|---|---|---|---|
| `Assiettes.PlafondPeriode.jours_absence_non_remuneree` | jours | jours calendaires d'arrêt du mois qui n'ont donné lieu à aucune rémunération (jours non couverts par la source retenue de `MaintienSalaire`) | événement : arrêt de travail saisi |
| `Assiettes.PlafondPeriode.heures_complementaires` | heures | heures complémentaires effectuées dans le mois | saisie de paie : heures complémentaires |
| `Conges_payes.AcquisitionConges.mois_arret_avec_maintien_conventionnel` | mois | mois d'arrêt avec maintien conventionnel sur la période de référence | cumul : absences de la période de référence |
| `Conges_payes.AcquisitionConges.mois_arret_non_professionnel` | mois | mois d'arrêt non professionnel sur la période de référence | cumul : absences de la période de référence |
| `Conges_payes.AcquisitionConges.mois_travail_effectif` | mois | mois de travail effectif et assimilés sur la période de référence | cumul : présence de la période de référence |
| `Conges_payes.IndemniteConges.jours_indemnises` | jours | jours de congé pris, ou non pris à la rupture | saisie de paie : absences pour congés payés |
| `Conges_payes.Fractionnement.jours_hors_periode` | jours | jours ouvrables de congé pris hors période de prise sur l'exercice | saisie de paie : absences pour congés payés |
| `Conges_payes.Fractionnement.jours_hors_periode_ouvres` | jours | jours ouvrés de congé pris hors période de prise sur l'exercice | saisie de paie : absences pour congés payés |
| `Conges_payes.IndemniteConges.jours_fractionnement` | jours | jours de congé supplémentaires de fractionnement de l'exercice | cumul : jours de fractionnement de la période de référence |
| `Heures_supplementaires.DeductionPatronale.heures` | heures | heures supplémentaires effectuées dans le mois | saisie de paie : heures supplémentaires |
| `Rgdu.SmicReferenceMois.heures_supplementaires_et_complementaires` | heures | heures supplémentaires et complémentaires du mois | saisie de paie : heures supplémentaires et complémentaires |
| `Syntec_maintien_maladie.MaintienSalaire.jours_arret_periode` | jours | jours d'arrêt de ce salarié dans la période | événement : arrêt de travail saisi |
| `Syntec_maintien_maladie.MaintienSalaire.jours_indemnises_douze_mois_convention` | jours | jours déjà indemnisés par l'employeur au titre de la convention sur douze mois | cumul : jours indemnisés (convention) |
| `Syntec_maintien_maladie.MaintienSalaire.jours_indemnises_douze_mois_loi` | jours | jours déjà indemnisés par l'employeur au titre de la loi sur douze mois | cumul : jours indemnisés (loi) |
| `Syntec_maintien_maladie.MaintienSalaire.jours_meme_arret_anterieurs` | jours | jours du même arrêt avant la période | cumul : jours de l'arrêt en cours |
| `Syntec_minima.MinimumHierarchique.mois_de_presence` | mois | mois de présence dans l'année civile | cumul : présence de l'année |
<!-- compteur:fin -->

### Valeurs individuelles du contrat

Durée ou quantité propre au salarié, tirée de la fiche contrat, de la fiche
salarié ou d'un accord d'entreprise, de type entier ou décimal. Mêmes
refus que pour les compteurs.

<!-- contrat:debut -->
| Entrée Catala | Justification | Donnée réelle |
|---|---|---|
| `Assiettes.PlafondPeriode.duree_contractuelle_mensuelle` | horaire mensuel inscrit au contrat | fiche contrat : horaire mensuel |
| `Conges_payes.EquivalenceOuvres.equivalence_ouvres` | équivalence retenue par le dossier ou la convention (jours ouvrés pour un jour ouvrable) | accord d'entreprise : unité de congés |
| `Conges_payes.EquivalenceOuvres.semaine_decomptee` | jours décomptés dans la semaine de travail du dossier | accord d'entreprise : semaine de travail |
| `Conges_payes.CongesAnciennete.annees_anciennete` | ancienneté du salarié en années révolues | fiche salarié : date d'ancienneté |
| `Rgdu.SmicReferenceMois.heures_contractuelles_mensuelles` | horaire mensuel inscrit au contrat | fiche contrat : horaire mensuel |
| `Rgdu.SmicReferenceMois.jours_forfait_annuel` | nombre de jours de la convention de forfait | fiche contrat : jours du forfait |
| `Syntec_maintien_maladie.MaintienSalaire.annees_anciennete` | ancienneté du salarié en années révolues | fiche salarié : date d'ancienneté |
| `Syntec_minima.GarantieMinimale.heures_contractuelles_mensuelles` | horaire mensuel inscrit au contrat | fiche contrat : horaire mensuel |
| `Syntec_minima.MinimumHierarchique.heures_contractuelles_mensuelles` | horaire mensuel inscrit au contrat | fiche contrat : horaire mensuel |
| `Syntec_modalites.EligibiliteModalites.jours_forfait_entreprise` | nombre de jours du forfait défini dans l'entreprise | accord d'entreprise : jours du forfait |
<!-- contrat:fin -->

### Exceptions nominatives (6, fixées par le contrôle)

Une entrée (b) ou (c) est refusée si son nom ou sa justification contient un
mot qui évoque un paramètre réglementaire (`taux`, `plafond`, `seuil`, `smic`,
`pass`, `pmss`, `minimum`, `coefficient`, `abattement`, `franchise`, `tmin`,
`tdelta` ; sauf pour un booléen ou une date), si elle cite un identifiant du
référentiel, si c'est un `décimal` nommé comme un rapport (`rapport`,
`fraction`, `pourcentage`, `ratio`, `part`), ou si son nom évoque une durée
(`jour`, `mois`, `annee`, `duree`, `delai`, `carence`, `palier`, `heure`) ou
que son type est une durée, pour une entrée entière, décimale ou de type
durée : une quantité constatée va en `compteur`, une valeur du contrat en
`contrat`. Sans exception possible, un champ d'une structure de paramètres
(structure dont un champ est en (a)) et un champ qu'un commentaire Catala
relie à un identifiant du référentiel doivent être en (a) ; chaque ligne (a)
porte ce commentaire au-dessus de sa déclaration Catala (verrou).

Les seules exceptions nominatives admises sont les six ci-dessous, retenues
par la revue 5 des paramètres d'entrée ; leur liste est écrite dans le contrôle
(`EXCEPTIONS_ADMISES`), si bien qu'en ajouter une modifie le contrôle.

<!-- exception:debut -->
| Entrée Catala | Justification de l'exception |
|---|---|
| `Assiettes.AssietteCumulee.cumul_plafond_anterieur` | cumul des plafonds déjà calculés pour ce salarié dans l'année (R. 242-2 II), pas un paramètre |
| `Cotisations.CumulsAnnuels.plafond` | cumul des plafonds déjà calculés pour ce salarié dans l'année (R. 242-2 II), pas un paramètre |
| `Pas.PrelevementSource.coefficient_periode` | rapport de la période du versement au mois (calendrier de paie, CGI 204 H III 1 d) ; méthode de proratisation du BOFiP non lue : reste non validé (question ouverte) |
| `Pas.PrelevementSource.taux_personnalise` | taux individuel du foyer, calculé et transmis par la DGFiP (CGI 204 H I) : propre au salarié, ce n'est pas un paramètre du référentiel |
| `Rgdu.RgduMois.cumul_smic_anterieur` | cumul des SMIC de référence mensuels déjà calculés pour ce salarié (D. 241-9), pas un paramètre |
| `Syntec_maintien_maladie.MaintienSalaire.plafond_net_convention` | provisoire : plafond individuel « net à net » de l'article 9.2, calculé hors de Catala (hors périmètre déclaré) ; passera en (d) quand le calcul sera formalisé |
<!-- exception:fin -->

### (d) Valeurs fournies par un autre champ d'application

<!-- sortie:debut -->
| Entrée Catala | Source (`Module.Scope.sortie`, ou `Module.Scope` qui appelle) |
|---|---|
| `Assiettes.AssietteCsgCrds.elements_sans_reduction` | `Cotisations.CotisationsLegales` |
| `Assiettes.AssietteCsgCrds.revenus_dans_la_limite` | `Assiettes.AssietteCumulee.assiette_periode` |
| `Assiettes.AssietteCsgCrds.revenus_activite` | `Cotisations.CotisationsLegales` (revenus après exonération de l'apprenti) |
| `Assiettes.AssietteCumulee.borne_basse_en_plafonds` | `Cotisations.CotisationsLegales` (bornes des tranches) |
| `Assiettes.AssietteCumulee.borne_haute_en_plafonds` | `Cotisations.CotisationsLegales` (bornes des tranches) |
| `Assiettes.AssietteCumulee.plafond_periode` | `Assiettes.PlafondPeriode.plafond` |
| `Conges_payes.IndemniteConges.jours_droit` | `Conges_payes.AcquisitionConges.jours_acquis` |
| `Conges_payes.Fractionnement.jours_principal_dus` | `Conges_payes.AcquisitionConges.jours_acquis` |
| `Conges_payes.Fractionnement.jours_principal_dus_ouvres` | `Conges_payes.AcquisitionConges.jours_acquis` |
| `Cotisations.CotisationsLegales.plafond_exoneration_apprenti` | `Cotisations.PlafondExonerationApprenti.plafond` |
| `Cotisations.CotisationsLegales.plafond_periode` | `Assiettes.PlafondPeriode.plafond` |
| `Cotisations.PlafondExonerationApprenti.rapport_presence` | `Assiettes.PlafondPeriode.rapport_presence` |
| `Heures_supplementaires.ExonerationImpot.reduction_salariale` | `Heures_supplementaires.ReductionSalariale.reduction` |
| `Heures_supplementaires.ExonerationImpot.remuneration_eligible` | `Heures_supplementaires.ReductionSalariale.remuneration_eligible` |
| `Heures_supplementaires.ReductionSalariale.plafond_periode` | `Assiettes.PlafondPeriode.plafond` |
| `Nets.Nets.cotisations_salariales` | `Cotisations.CotisationsLegales.total_cotisations_salariales` |
| `Nets.Nets.crds` | `Cotisations.CotisationsLegales.crds` |
| `Nets.Nets.csg_deductible` | `Cotisations.CotisationsLegales.csg_deductible` |
| `Nets.Nets.csg_non_deductible` | `Cotisations.CotisationsLegales.csg_non_deductible` |
| `Nets.Nets.heures_supplementaires_exonerees_impot` | `Heures_supplementaires.ExonerationImpot.montant_exonere` |
| `Nets.Nets.prelevement_a_la_source` | `Pas.PrelevementSource.montant` |
| `Nets.Nets.reduction_salariale_heures_supplementaires` | `Heures_supplementaires.ReductionSalariale.reduction` |
| `Pas.PrelevementSource.assiette` | `Nets.Nets.net_imposable` |
| `Rgdu.CoefficientRgdu.remuneration` | `Rgdu.RgduMois` (rémunération du mois ou cumulée) |
| `Rgdu.CoefficientRgdu.smic_reference` | `Rgdu.RgduMois` (SMIC du mois ou cumulé) |
| `Rgdu.CoefficientRgdu.somme_taux_effectifs` | `Rgdu.TauxRgdu.somme_taux_effectifs` |
| `Rgdu.RgduMois.smic_mois` | `Rgdu.SmicReferenceMois.smic_mois` |
| `Rgdu.RgduMois.somme_taux_effectifs` | `Rgdu.TauxRgdu.somme_taux_effectifs` |
| `Rgdu.VentilationRgdu.reduction` | `Rgdu.RgduMois.reduction_mois` |
| `Rgdu.VentilationRgdu.somme_taux_urssaf` | `Rgdu.TauxRgdu.somme_taux_urssaf` |
| `Rgdu.VentilationRgdu.valeur_maximale_coefficient` | `Rgdu.TauxRgdu.valeur_maximale_coefficient` |
| `Protection_sociale.ProtectionSocialeComplementaire.assiette_tranche_1` | `Cotisations.CotisationsLegales.retraite_t1` |
| `Protection_sociale.ProtectionSocialeComplementaire.assiette_tranche_2` | `Cotisations.CotisationsLegales.retraite_t2` |
| `Protection_sociale.ProtectionSocialeComplementaire.plafond_periode` | `Assiettes.PlafondPeriode.plafond` |
<!-- sortie:fin -->

## Fonctionnalités de Catala utilisées

Pour le backend Rust. Tout est volontairement simple.

- Modules (`> Module`, `> Usage de`), y compris des modules qui en utilisent
  d'autres (`Cotisations` → `Assiettes` → `Arrondis`).
- Types : `argent`, `décimal`, `entier`, `booléen`, `date`, `durée`,
  `optionnel de …`, `liste de …`, structures, énumérations sans contenu.
- Champs d'application avec `entrée`, `interne`, `résultat` ; variables
  internes fonctions (`dépend de`) dans les tests ; appel direct
  `résultat de Scope avec { … }` (dont `avec {}` sans argument).
- Déclarations de premier niveau (constantes et fonctions), dont des
  boucles bornées par repli (`combine tout … dans … initialement … avec`).
- `étiquette` et `exception` (exceptions étiquetées et chaînées sur trois
  niveaux, exceptions sur des variables structurées), `sous condition`.
- `selon … sous forme` (filtrage sur `optionnel` et sur énumérations), test
  `x sous forme Présent`.
- `soit … dans`, `si … alors … sinon`, `assertion` (dans le scope et dans une
  expression : `assertion … dans`), `impossible` avec
  `#[error.message = "…"]`.
- Listes : `transforme chaque … parmi … en`, `transforme chaque … tel que`,
  `liste de … parmi … tel que`, `contenu de … parmi … tel que` (rend un
  `optionnel`), `existe … parmi … tel que`, `maximum de … ou si liste vide`,
  `Argent.somme`, `Liste.séquence`.
- Conversions : `décimal de` (entier, argent), `argent de` (entier, décimal),
  `entier de` (décimal).
- Bibliothèque standard : `Argent.min/max/somme`, `Décimal.min/max`,
  `Décimal.arrondi_à_la_décimale`, `Décimal.arrondi_par_défaut`,
  `Décimal.arrondi_par_excès`, `Entier.min/max`, `Date.min/max`,
  `Date.ajout_arrondi_supérieur`, division de durées (`(d2 − d1) / 1 jour`).
- Arithmétique décimale exacte (rationnels) avec arrondi explicite à 30
  décimales dans la racine carrée de Newton (RGDU).

**Piège relevé** : avec Catala 1.3.2 (interpréteur et backend OCaml),
`Liste.séquence de 1, n` exclut la borne de fin, alors que la documentation et
la branche de développement l'incluent. Le code n'en dépend pas (filtre
explicite des bornes). Le backend Rust doit choisir une sémantique et la
tester.

## Sources

Textes des articles : `fixtures/sources/regles/`, extraits des données
ouvertes de la DILA sous Licence Ouverte 2.0 (base LEGI à jour au 18/12/2026 ;
base KALI via `@socialgouv/kali-data` 3.540.0) ; attribution dans
`fixtures/sources/regles/LICENCE.md`. Paramètres de test : `referentiel/` et
une recherche préalable sur sources secondaires (citées dans chaque fichier de
test).
