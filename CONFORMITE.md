# Conformité

*Mis à jour le 2026-12-19.*

**Aucun bulletin n'est émissible à ce jour** : chaque calcul utilise des règles marquées NV dans
`regles/README.md` (au moins `Arrondis`, Agirc-Arrco, montant net social, PAS, `TauxRgdu`), le
périmètre obligatoire n'est pas entièrement calculé (protection sociale complémentaire,
formation professionnelle, taxe d'apprentissage, forfait social) et des valeurs du référentiel
restent `non_validee`. Le moteur le dit dans `motifs_non_emissible`.

## Règles prouvées
Aucune. Une règle n'entre ici qu'avec un test `regle_*` qui cite sa source, dont le résultat
attendu est calculé indépendamment du moteur, et une revue juridique qui la juge conforme, sans
point ouvert : l'arrondi (question juridique ouverte) et les points NV de `regles/README.md` le sont encore.

| Règle | Source | Date de consultation | Test | Revue juridique |
|---|---|---|---|---|
| (aucune) | | | | |

## Règles vérifiées sur des cas, non validées
Le statut vient du tableau « État des règles » de `regles/README.md` (un test vérifie la
concordance). « Recalcul indépendant » : cas refait à la main par un relecteur. « Avis de
lecture » : règle lue sans recalcul de cas.

| Règle | Champs d'application | Statut (`regles/README.md`) | Tests | Recalcul indépendant | Avis de lecture |
|---|---|---|---|---|---|
| Cotisations de sécurité sociale, chômage, AGS, dialogue social, versement mobilité | `CotisationsLegales` | NV (Agirc-Arrco) | `regle_golden_*` | cas 03, 05, 07 (revue juridique 1) ; cas 09 (revue juridique 2) ; cas 01, 02 (revue de code) | revue juridique 2 : assiettes et ordre conformes ; taux lus dans le référentiel, non relus sur leur source |
| Plafond de la période : entrée, sortie, jours d'arrêt non rémunérés | `PlafondPeriode` | NV | `regle_golden_entree_en_cours_de_mois`, `regle_golden_sortie_solde_conges`, `maladie_sans_maintien_reduit_le_plafond_et_refus` | cas 03 (revue juridique 1) ; cas 09 (revue juridique 2) | revue juridique 2 |
| Plafond du temps partiel | `PlafondPeriode` | NV | `regle_golden_temps_partiel` | aucun (cas 04 : aucun avis juridique) | revue juridique 2 (BOSS § 760) |
| Tranches, CET et abattement CSG sur les cumuls | `AssietteCumulee`, `AssietteCsgCrds` | NV | `regle_golden_sortie_solde_conges`, `regle_golden_cadre_au_dessus_de_4_plafonds` | cas 09 (revue juridique 2) ; cas 10 : aucun avis juridique | revue juridique 2 (NC2, NC5) |
| RGDU : SMIC de référence, taux, coefficient, montant, ventilation | `SmicReferenceMois`, `TauxRgdu`, `CoefficientRgdu`, `RgduMois`, `VentilationRgdu` | NV (`SmicReferenceMois`, `TauxRgdu`) | `regle_golden_etam_35h_au_smic`, `regle_golden_sortie_solde_conges` | cas 03, 05, 07 (revue juridique 1) ; cas 09 (revue juridique 2) ; cas 02 (revue de code) | revue juridique 2 |
| Réduction salariale des heures supplémentaires | `ReductionSalariale` | É T R (revue juridique en attente) | `regle_golden_heures_supplementaires` | aucun (cas 06 : aucun avis juridique) | revue juridique 2 (BOSS HS § 350 à 480) |
| Maintien de salaire Syntec et légal | `MaintienSalaire` | NV | `regle_golden_arret_maladie_maintien_syntec` | cas 05 (revue juridique 1) | revue juridique 2 |
| Indemnité de congés payés, dixième ou maintien | `IndemniteConges` | NV | `regle_golden_conges_dixieme`, `regle_golden_conges_maintien`, `regle_golden_sortie_solde_conges` | cas 07 (revue juridique 1) ; cas 09 (revue juridique 2) ; cas 08 : aucun avis juridique | — |

## Congés payés (`paie-conges`) : écarts connus
Rien n'est conforme : les règles `AcquisitionConges`, `ReportMaladie`, `IndemniteConges`, `PeriodePrise`, `Fractionnement`, `EquivalenceOuvres` sont NV (`regles/README.md`) et toutes les valeurs de `referentiel/conges/` et des paramètres Syntec de congés sont `non_validee`. Écarts :
- **Congés d'ancienneté Syntec (5.1, 2.)** non attribués : un dossier Syntec dont le salarié y a droit (5 ans d'ancienneté et plus) est **refusé à l'exécution** (`NonPrisEnCharge`).
- Fractionnement : accord d'entreprise ou de convention qui l'adapte (L. 3141-22, Syntec 5.1, 3.) refusé ; fraction continue de douze jours et limite « au delà du douzième jour » non traitées ; lecture des jours principaux au-delà de 24 (20 ouvrés pour Syntec) NV (question juridique ouverte : fractionnement).
- Équivalence jours ouvrés / ouvrables : Syntec 5/6 (CCN 5.1, 1.) ; hors Syntec, choix du dossier sous un plancher NV (question juridique ouverte : rapport ouvrés / ouvrables).
- Échéance ordinaire d'un exercice (fin de l'exercice suivant), perte et restitution à la reprise : lectures non sourcées (question juridique ouverte : échéance et report).
- Obligation d'information au retour d'arrêt (L. 3141-19-3) : le délai est calculé, aucun contenu n'est produit pour le bulletin.
- Les variables de congés pour le moteur portent leurs valeurs `non_validee` (`VariablesCongesMois::emissible`) ; le moteur ne lit qu'un lot par mois (`docs/dev/demandes-de-contrat/paie-conges.md`).

## Périmètre visé
Convention collective Syntec (IDCC 1486) d'abord ; paie, bulletin, DSN, DPAE, congés. Seul le
calcul du bulletin (moteur) est livré, sur le périmètre ci-dessus ; ni bulletin clarifié, ni
DPAE. La DSN mensuelle P27V01 est générée en **essai** seulement : format et contrôles
déterministes du cahier vérifiés, correspondance des cotisations non validée.

## Écarts connus
- Règles NV utilisées par tout bulletin : `Arrondis`, Agirc-Arrco (taux non relus),
  montant net social, PAS, `TauxRgdu` (statut à confirmer), exonération d'impôt des
  heures, maintien, congés (questions juridiques ouvertes).
- Non calculé : protection sociale complémentaire obligatoire (santé, prévoyance), forfait social,
  formation professionnelle, taxe d'apprentissage, minima Syntec, prime de vacances, acquisition
  des congés, rappels, segmentation, Alsace-Moselle, *de minimis* de la déduction forfaitaire.
- Refusé par le moteur : apprentis, subrogation, maintien de salaire hors Syntec, absence maladie
  sans données d'arrêt, arrêt sans absence, congé sans solde (absence non rémunérée), complément
  contractuel, mois sans rémunération.
- Bulletins de référence sur 2026 seulement (SMIC de référence RGDU 2027 absent) ; APEC 2026
  dans un complément de test (absente du référentiel avant 2027).
- Arrondis du moteur de paie (`crates/paie-moteur`) sans source primaire, en attente de la question juridique ouverte sur les arrondis :
  retenues d'absence, lignes d'heures supplémentaires, cotisations « au titre des heures »,
  prorata d'exonération d'impôt des heures (centime le plus proche, demi-centime s'éloignant de
  zéro, même convention que `Arrondis.montant_au_taux`).
- DSN : la table `crates/paie-dsn/donnees/correspondance-P27V01.toml` est `non_validee`
  (revue juridique à faire) ; questions ouvertes (codes 146 et 148, total arrondi à
  l'euro, rémunérations 028/029, type de taux PAS, rémunérations 002/003/010). Un envoi réel est
  refusé.
- DSN, deux points **ambigus** laissés en l'état, non validés, en attente des questions juridiques
  ouvertes : montant d'assiette (`S21.G00.81.003`) écrit sous les cotisations Agirc-Arrco 131 et 132
  (question « DSN, montant d'assiette des cotisations Agirc-Arrco 131 et 132 ») ; CSG non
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
  contrat court ou toute nature de contrat autre que le CDI de droit privé (01) refuse la DSN.
- DSN : **aucun CDD ne peut être déclaré**. Le générateur n'émet pas la date de fin prévisionnelle
  (`S21.G00.40.010`), donc le contrôle `S21.G00.40.010/CCH-12` refuse toute DSN qui contient un CDD
  (échec fermé ; issue « DSN : déclarer les CDD (date de fin prévisionnelle S21.G00.40.010) »).
- DSN : formation professionnelle, taxe d'apprentissage et prévoyance ne sont pas calculées par le
  moteur, donc pas déclarées ; préalable à tout envoi réel.
- DSN : heures rémunérées (`S21.G00.53.002`), quotités du contrat et ancienneté (`S21.G00.86`)
  sont des entrées libres du générateur, non recoupées avec la paie scellée.
- DSN : le contrôle natif `S21.G00.53.001/CCH-11` lève une activité sans unité hors d'une
  rémunération 002 ; DSN-Val ne lève rien dans ce cas (lecture plus stricte, assumée).
- DSN : le validateur natif n'évalue pas 108 contrôles du cahier (tables externes, historique,
  paragraphes éditoriaux, blocs S21.G00.62/66 et S89 absents du catalogue) ; il le dit dans son
  rapport. Écarts avec DSN-Val sur les fixtures : `S21.G00.40.001/SIG-14` (datation, non
  automatisable) et `S21.G00.78.003/SIG-17` (exige le bloc 62), tous deux non bloquants.
- Archivage légal non couvert par l'hébergeur (voir ADR-0005).
