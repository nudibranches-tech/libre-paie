# paie-moteur

Pipeline de calcul du bulletin de paie, **pur** et déterministe : ni entrée-sortie, ni horloge, ni
aléa. Il enchaîne les champs d'application Catala de `regles/`, compilés en Rust dans
`paie-regles`, avec des paramètres lus dans un `Instantane` du référentiel.

## Décisions d'architecture
- [ADR-0003](../../docs/adr/ADR-0003-regles-catala.md) : règles en Catala, compilées par `catala-rust`.
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : pipeline pur ; version du moteur, du référentiel et empreinte des entrées dans chaque bulletin.
- [ADR-0007](../../docs/adr/ADR-0007-referentiel-bitemporel.md) : une valeur `non_validee` permet de calculer mais pas d'émettre.
- [ADR-0008](../../docs/adr/ADR-0008-montant-et-types-geles.md) : `Montant` en centimes, arrondis nommés.
- [ADR-0009](../../docs/adr/ADR-0009-format-referentiel.md) : instantané, instant exact de connaissance.

## Interface
```rust
let besoins = paie_moteur::besoins(&entrees);                       // (identifiant, clé) à résoudre
let instantane = paie_moteur::resoudre_instantane(&referentiel, &besoins,
    entrees.date_fait_generateur, connu_a, &surcharges)?;          // bordure : référentiel déjà chargé
let bulletin = paie_moteur::calculer(&entrees, &instantane)?;       // noyau pur
```
`calculer` refuse un instantané résolu à une autre date que `date_fait_generateur`, et tout
paramètre absent de l'instantané (`ErreurCalcul::ParametreAbsent`) : aucune valeur par défaut.

## Pipeline

Chaque ligne du bulletin porte sa **justification** : la règle (champ d'application Catala, fichier
et ligne de la définition dans `regles/`, article cité au-dessus) ou, pour les quelques étapes
écrites en Rust, la fonction et la méthode ; les paramètres utilisés (identifiant, clé, `id` de la
valeur, statut) ; l'arrondi nommé.

| # | Étape | Où | Détail |
|---|---|---|---|
| 0 | Validation et refus | moteur | `valider` : tout nombre négatif (liste `CHAMPS_SIGNES` des exceptions, vide), taux PAS hors de [0, 1], dénominateurs nuls, modalité, dates → `EntreeInvalide { champ }`. Refus avant tout appel aux règles : apprenti, subrogation, maintien hors Syntec (aucun paramètre conventionnel demandé), absence non rémunérée, absence maladie sans données d'arrêt, arrêt sans absence, complément contractuel, mois sans rémunération → `NonPrisEnCharge`. Instantané d'une autre date → `DateInstantane`. |
| 0 bis | Versement santé | `ChampVersementSante` | salarié qui peut relever du versement santé au lieu du régime collectif (CSS L. 911-7-1 III, D. 911-7), ou contrat sans nature, sans terme, temps partiel sans durée hebdomadaire → `NonPrisEnCharge` (ADR-0023). |
| 1 | Salaire de base | moteur | `salaire_base_mensuel`. |
| 2 | Absences | moteur | une ligne négative par absence : `salaire_base × unités / unites_theoriques_mois`, arrondi au centime le plus proche, demi-centime s'éloignant de zéro (`ModeArrondi::PlusProcheDemiHorsZero`). Méthode des unités réelles : aucune méthode légale n'est imposée (jurisprudence, recherche préalable) ; c'est un choix du moteur, à porter en Catala. |
| 3 | Congés pris | `IndemniteConges` | ligne « absence congés payés » `−remuneration_maintien`, ligne « indemnité de congés payés » = `indemnite` (max du dixième au prorata et du maintien). |
| 4 | Indemnité compensatrice | `IndemniteConges` | ligne = `indemnite`, sans retenue. |
| 5 | Heures supplémentaires | moteur | une ligne par lot : `taux_horaire × heures × (1 + majoration)`, même arrondi qu'en 2. |
| 6 | Primes | moteur | une ligne par prime. |
| 7 | Maintien maladie | `MaintienSalaire` | ligne `indemnite_complementaire` ; `convention_syntec_applicable` = `idcc == "1486"`. Sans subrogation. |
| 8 | **Brut** | moteur | somme des gains 1 à 7. |
| 9 | Plafond | `PlafondPeriode` | PMSS, dates du contrat, temps partiel ; durée à temps plein = `smic/duree-legale-mensuelle` ; heures complémentaires = heures des lots si temps partiel ; jours d'arrêt sans aucune rémunération (aucun maintien, ou jours non couverts par la source retenue de `MaintienSalaire`) retirés des jours d'emploi (R. 242-2 I ; BOSS Assiette § 840 à 900). |
| 10 | Cotisations | `CotisationsLegales` | 17 lignes (maladie, vieillesse, AF, AT/MP, CSA, FNAL, chômage, AGS, dialogue social, VM, Agirc-Arrco T1/T2, CEG T1/T2, CET, APEC) et CSG/CRDS ; tranches, CET (ANI art. 32 et 37) et limite de 4 plafonds de l'abattement CSG (BOSS Assiette § 290) par la méthode des cumuls, avec régularisation négative possible. Seules les lignes non nulles sont affichées. |
| 10 bis | Protection sociale complémentaire | `ProtectionSocialeComplementaire` | voir plus bas ; second passage de `CotisationsLegales` avec les contributions patronales dans l'assiette de la CSG et de la CRDS, sans réduction pour frais professionnels. |
| 11 | RGDU | `SmicReferenceMois`, `RgduMois`, `VentilationRgdu` | voir plus bas. |
| 12 | Heures supplémentaires | `ReductionSalariale`, `DeductionPatronale`, `ExonerationImpot` | voir plus bas. |
| 13 | Net imposable | `Nets` | premier passage, PAS nul (le net imposable ne dépend pas du PAS). |
| 14 | PAS | `PrelevementSource` | assiette = net imposable ; taux personnalisé ou grille `pas/pas-taux-non-personnalise` du territoire ; `coefficient_periode` = 1. |
| 15 | Nets | `Nets` | second passage avec le PAS : net avant impôt, net social, net imposable, net à payer. |
| 16 | Cumuls | moteur | nouveaux cumuls (sommes exactes). |

### Protection sociale complémentaire (étape 10 bis)
- Contrats du dossier : paramètres de portée `tenant` (`referentiel/prevoyance-sante/psc-*`), par
  catégorie objective (`Contrat.categorie_prevoyance` : cadre ou assimilé, non-cadre) ; aucune
  valeur par défaut, pas même le taux de branche Syntec. `ContratsPsc` décrit un contrat et le
  fournit comme surcharges (bulletins de référence : `tests/golden/contrats-psc.toml`).
- Prévoyance : taux du contrat sur les assiettes du mois des tranches 1 et 2 (`retraite_t1`,
  `retraite_t2` du premier passage, méthode des cumuls) ; frais de santé : forfait mensuel du
  contrat ; forfait social : taux national sur le total patronal, si
  `Dossier.assujetti_forfait_social` (onze salariés et plus, L. 137-15).
- Refus (`NonPrisEnCharge`) : santé absente ou part de l'employeur sous le minimum (L. 911-7 ;
  Syntec, accord du 07/10/2015, art. 1.1.5, puis accord du 27/05/2026, art. 4.1, au 01/01/2027) ; Syntec sans prévoyance sur la tranche 1 ou part salariale au-delà de 50 %
  (accord du 27/03/1997) ; cadre sous 1,50 % patronal sur la tranche 1 (ANI du 17/11/2017, art.
  1er) ; contributions au-delà des limites d'exclusion d'assiette (D. 242-1) ou de déduction
  fiscale (CGI 83 1° quater), contrôlées chaque mois sur le plafond de la période (plus strict que
  la limite annuelle). Un ingénieur ou cadre classé non-cadre : `EntreeInvalide`.
- Nets : cotisations salariales (déductibles), part patronale de santé ajoutée au net imposable,
  parts patronales parmi les sommes hors rémunération du montant net social. La CSG proratisée au
  titre des heures supplémentaires reste celle du salaire (premier passage).

### RGDU (étape 11)
- `SmicReferenceMois` : SMIC horaire de référence `allegements/rgdu-smic-reference-horaire`,
  `minimum_branche_horaire` absent (aucune branche listée par l'arrêté de L. 241-13 III bis ; question juridique ouverte),
  heures annuelles `allegements/rgdu-heures-annuelles-reference`, heures contractuelles (forfait
  jours : `jours_annuels` et `allegements/rgdu-forfait-jours-reference`), heures supplémentaires =
  somme des heures des lots ; rémunération affectée due = salaire de base − retenues d'absence
  (non rémunérée, hors contrat, maladie) + indemnité complémentaire maladie, et si présent = salaire
  de base. Les congés payés n'affectent pas le SMIC de référence.
- `TauxRgdu` (ajouté par la revue des paramètres d'entrée) : somme des taux effectifs du périmètre, somme des taux Urssaf et valeur
  maximale du coefficient (D. 241-7 III et VI A), calculées en Catala.
- `RgduMois` : éligible si `assujetti_assurance_chomage` ; rémunération du mois = brut ; cumuls de
  rémunération, de SMIC et de réduction des entrées ; dernier mois = décembre ou fin de contrat dans
  le mois.
- `VentilationRgdu` : valeurs de `TauxRgdu`. Deux lignes patronales négatives.

### Heures supplémentaires (étape 12)
- `ReductionSalariale` : `somme_taux_vieillesse_salariaux` = vieillesse plafonnée + déplafonnée +
  Agirc-Arrco T1 + CEG T1 salarié ; cotisations vieillesse salariales totales = vieillesse
  (plafonnée, déplafonnée), T1, T2, CEG T1, CEG T2, CET ; cotisations dues au titre des heures =
  rémunération des heures × `somme_taux_vieillesse_salariaux`, arrondie (2) ; cotisations
  vieillesse légales = vieillesse plafonnée + déplafonnée.
- `DeductionPatronale` : éligible seulement à temps plein (heures supplémentaires, pas complémentaires, BOSS HS § 570) et dans le champ de la RGDU (L. 241-18 I) ; `hs-deduction-forfaitaire-patronale` de la catégorie d'effectif ; sommes
  dues à l'Urssaf = parts patronales Urssaf (maladie, vieillesse, AF, AT/MP, CSA, FNAL, chômage, AGS,
  dialogue social, VM) − part Urssaf de la RGDU.
- `ExonerationImpot` : montant net des heures = brut des heures réduit de la seule CSG déductible
  (arrêté du 25/02/2016, art. 1er IV) : les cotisations « au titre des heures » sont celles que
  la réduction compense ; CSG déductible au prorata de la rémunération éligible, arrondi (2).

## Sortie scellée
`calculer_scelle` rend un `BulletinScelle` (entrées, bulletin, émissibilité recalculée, empreinte) sans champ public ni setter ; `calculer` est inchangé. Voir `docs/dev/demandes-de-contrat/paie-bulletin.md` (révision 1).

## Aucune E/S
Le code engendré n'écrit rien : l'opérateur `debug_print` de Catala (émis avant l'échec d'une
assertion) va à un puits de trace passé en argument, muet par défaut (`catala-runtime`,
`PuitsMuet`). Le moteur n'en branche aucun. `tests/sans_es.rs` vérifie que la sortie d'erreur reste
vide quand une assertion de `Nets` échoue, avec un contrôle positif (puits explicite).

## Rejouabilité
Le bulletin contient la version du moteur (version de la crate et empreinte SHA-256 du code
engendré de `paie-regles`), l'empreinte SHA-256 des entrées (JSON canonique) et celle de
l'instantané (`Instantane::empreinte`), avec sa date d'effet et son instant de connaissance.

## Fait
- Pipeline des étapes 0 à 16 ci-dessus, pur (aucune E/S, aucune horloge), sur les 13 modules
  engendrés de `paie-regles` ; arithmétique exacte (rationnels), opérations vérifiées, aucun flottant.
- `besoins` et `resoudre_instantane` : liste des paramètres, résolution bitemporelle, **tous** les
  paramètres absents rapportés ensemble (`ParametresAbsents`).
- Justification de chaque ligne : règle Catala localisée dans le texte de `regles/` (fichier, ligne
  de la définition, article), paramètres avec l'`id` de valeur et le statut, arrondi nommé.
- Émissibilité (ADR-0007), en échec fermé : `emissible = false` avec ses motifs dès qu'une règle
  utilisée est marquée NV dans `regles/README.md` **ou n'y a pas de ligne**. Les règles utilisées
  (`regles_utilisees`) viennent mécaniquement des appels (nom du type de résultat du code engendré)
  et de leurs dépendances lues dans le code engendré, jamais d'une liste tenue à la main ; que le périmètre obligatoire n'est pas
  calculé (formation professionnelle, taxe d'apprentissage) ou
  qu'une valeur du référentiel est `non_validee`. Aujourd'hui, aucun bulletin n'est émissible.
- Rejouabilité : version du moteur (crate + SHA-256 du code engendré), empreinte des entrées et de
  l'instantané, date d'effet et instant de connaissance.
- Validation des cumuls (assiettes cumulées ≤ rémunération cumulée, CET cumulée nulle ou égale à
  T1 + T2, part CSG dans la limite ≤ revenus CSG), de l'horaire collectif (> 0) et des jours
  d'arrêt (jours calendaires entiers, au plus les jours d'emploi du mois ; compteurs sur douze
  mois bornés) : `EntreeInvalide` avant Catala.
- Tests :
  - `tests/protection_sociale.rs` : 13 tests `regle_psc_*` de bout en bout (planchers lus sur la source primaire et non relevables par le dossier, plancher de santé inchangé par l'accord Syntec du 27/05/2026, refusés avec
    leur contrôle positif, limite d'exclusion au centime, catégorie des cadres, forfait social
    selon l'effectif, part patronale de santé au net imposable) ;
  - `tests/golden.rs` : 11 bulletins de référence de `tests/golden/cas/` (un test `regle_golden_*`
    par cas), calculés à la main indépendamment du moteur, calcul et sources en commentaires ; le
    harnais vérifie aussi qu'aucune ligne inattendue n'apparaît et que chaque cas a son test ;
  - `tests/justification.rs` : pour chaque ligne des bulletins de référence, la position citée est
    la définition de la variable qui produit le montant (table écrite dans le test, relue dans
    `regles/`) ;
  - `tests/sans_es.rs` : aucune écriture sur stderr pendant un calcul en échec ;
  - `tests/proprietes.rs` : entrées invalides toutes refusées (proptest, champ nommé), refus du
    mois sans paie et du maintien hors Syntec,  bilan au centime (brut − retenues = net avant impôt ; coût employeur),
    cotisations jamais négatives, monotonie du net, RGDU nulle à 3 SMIC et au-delà, coefficient
    décroissant et borné par Tmin + Tdelta, rejeu octet pour octet, échec fermé (AT/MP absent,
    paramètre retiré de l'instantané, instantané d'une autre date, apprenti, absence non
    rémunérée, absence supérieure au mois).

## Pas fait
- **Non pris en charge (refus `NonPrisEnCharge` avant tout appel aux règles)** : apprentis ;
  subrogation des IJSS ; maintien hors Syntec ; absence de nature « non rémunérée » (congé sans
  solde : les jours calendaires ne sont pas saisis) ; absence maladie sans données d'arrêt ; arrêt
  avec complément contractuel ; mois sans rémunération (division par zéro dans `CoefficientRgdu`) ;
  salarié qui peut relever du **versement santé** (CDD de trois mois au plus, quinze heures par
  semaine au plus, ou contrat sans nature, sans terme ou temps partiel sans durée hebdomadaire :
  règle `ChampVersementSante`, appelée juste après la validation, ADR-0023) ; le versement
  (CSS D. 911-8) n'est pas calculé. La réduction du plafond pour les jours d'arrêt sans aucune rémunération est, elle,
  formalisée (`PlafondPeriode.jours_absence_non_remuneree`, R. 242-2 I ; BOSS Assiette § 840 à 900).
- **Absent du calcul** : formation professionnelle et taxe
  d'apprentissage ; pour la protection sociale complémentaire : dispense d'adhésion, garanties
  facultatives, contrat de santé proratisé ou à structure « isolé/famille », réintégration de
  l'excédent au-delà des limites (refusée), forfait social sur d'autres sommes, minima conventionnels Syntec (`MinimumHierarchique`, `GarantieMinimale`),
  prime de vacances, acquisition des congés, acomptes et saisies, rappels sur période antérieure,
  segmentation d'un mois à paramètres multiples, Alsace-Moselle, option vieillesse à temps plein
  (L. 241-3-1).
- Pas de modèle de présentation : les lignes sont des rubriques du moteur ; l'arrêté du 25/02/2016 est appliqué par `paie-bulletin`.
- Les bulletins de référence portent sur 2026 : en 2027, `rgdu-smic-reference-horaire` n'a pas de
  valeur (non publiée), le cas 11 le montre (échec fermé).

## Limites connues
- Déduction forfaitaire patronale : la règle *de minimis* (D. 241-24 III) n'est pas appliquée.
- Une exception Catala (par exemple `chomage` non assujetti) est justifiée par la première
  `définition` de la variable, le cas général (question juridique ouverte).
- La sortie est une liste de rubriques, pas le bulletin clarifié de l'arrêté du 25/02/2016 (il est produit par `paie-bulletin`).

## Risques
- **Toutes les valeurs ne sont pas validées** : aucun bulletin n'est émissible aujourd'hui.
- Les bulletins de référence dépendent d'un **complément de référentiel de test**
  (`tests/golden/referentiel-complement/` : hypothèses de test et valeurs absentes du référentiel).
- Glue entre champs d'application écrite en Rust (absences, heures, somme des taux de la RGDU,
  prorata des heures) : interprétations listées comme question juridique ouverte, à relire en revue juridique.
- Les cas de référence ont été écrits par un agent qui a lu la spécification de ce README : un écart
  entre la spécification et le droit se retrouve dans le cas et dans le moteur. La revue juridique
  doit relire la spécification, pas seulement comparer les chiffres.
