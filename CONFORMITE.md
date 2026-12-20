# Conformité

*Mis à jour le 2026-12-20.*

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
| Indemnité de congés payés, dixième ou maintien | `IndemniteConges` | NV | `regle_golden_conges_dixieme`, `regle_golden_conges_maintien`, `regle_golden_sortie_solde_conges`, `regle_reprise_conges_reproduit_les_bulletins_de_reference_07_et_08`, `regle_indemnite_non_diluee_par_l_anciennete` | cas 07 (revue juridique 1) ; cas 09 (revue juridique 2) ; cas 08 : aucun avis juridique | — |
| Congés d'ancienneté Syntec | `CongesAnciennete` (CCN 5.1, 2.) | NV | `regle_anciennete_syntec_paliers_a_la_date_d_ouverture`, `regle_cloture_de_mai_attribue_l_anciennete` | aucun (attendus de l'auteur) | — |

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
- Clôture mensuelle : acquisition limitée aux mois entiers de travail effectif ou assimilé (congés payés compris) ; un mois incomplet rend le compteur incomplet (équivalence de L. 3141-4 non formalisée) ; aucune réversion.
- Clôture mensuelle, risque produit : **un seul bulletin refusé bloque la clôture de tout le dossier** (par exemple un congé sans solde ou pour événement familial validé), donc l'acquisition des congés de tous ses salariés ; aucune régularisation de compteur ni correction d'une rémunération de référence n'est possible depuis l'interface (issue « Congés : acquisition d'un mois incomplet, régularisation et reprise d'exercice depuis l'interface »).
- Indemnité : la plus favorable du dixième et du maintien est comparée **prise par prise** (mois par mois), jamais défavorable au salarié mais non tranchée (question « Congés payés : comparaison du dixième et du maintien par prise ou sur l'ensemble du congé (L. 3141-24 II) »).
- Lectures de texte écrites en Rust et non en Catala : retrait des jours supplémentaires (fractionnement, ancienneté) du dénominateur du dixième (L. 3141-24 I, dernier alinéa ; `paie_conges::variables_du_mois_indemnite`) et rattachement des congés d'ancienneté à la période de référence qui contient la date d'ouverture de la période de prise (`paie-conges`, `anciennete_du_mois`). Elles ne sont pas relues par la chaîne Catala.
- Ancienneté Syntec : définie par l'art. 3.7 de la CCN (KALIARTI000047513829, contrats antérieurs et longs arrêts) ; libre-paie ne la calcule pas, il compte des années révolues depuis la date **déclarée** par le gestionnaire, qui doit en être corrigée.
- Un compteur incomplet (acquisition refusée) refuse la reprise d'un congé dans le bulletin : jamais un dixième sur des jours de droit faux.
- Calendrier des jours fériés chômés : donnée du dossier, non vérifiée par libre-paie (L. 3133-1 liste les fêtes légales ; leur chômage relève de l'accord ou de l'employeur, sauf le 1er mai).

## Périmètre visé
Convention collective Syntec (IDCC 1486) d'abord ; paie, bulletin, DSN, DPAE, congés. Sont livrés, sur le périmètre ci-dessus : le
calcul du bulletin (moteur), le bulletin clarifié (HTML et PDF) et le serveur avec authentification
OIDC. Le calcul des congés (`paie-conges`) est branché sur le serveur (compteurs, demandes,
décisions, clôture mensuelle) et sur le bulletin pour les congés payés du cas couvert (ADR-0020). Pas de DPAE. La DSN mensuelle P27V01 est générée en **essai**
seulement, y compris depuis l'interface : format et contrôles déterministes du cahier vérifiés,
correspondance des cotisations non validée.

## Écarts connus
- Règles NV utilisées par tout bulletin : `Arrondis`, Agirc-Arrco (taux non relus),
  montant net social, PAS, `TauxRgdu` (statut à confirmer), exonération d'impôt des
  heures, maintien, congés (questions juridiques ouvertes).
- Non calculé : protection sociale complémentaire obligatoire (santé, prévoyance ; issue « Moteur : protection sociale complémentaire (santé, prévoyance) non calculée »), forfait social,
  formation professionnelle, taxe d'apprentissage, minima Syntec, prime de vacances, acquisition
  des congés d'un mois incomplet, rappels, segmentation, Alsace-Moselle, *de minimis* de la déduction forfaitaire.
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
- DSN : formation professionnelle, taxe d'apprentissage et prévoyance ne sont pas calculées par le
  moteur, donc pas déclarées ; préalable à tout envoi réel.
- DSN : heures rémunérées (`S21.G00.53.002`), quotités du contrat et ancienneté (`S21.G00.86`)
  sont des entrées libres du générateur, non recoupées avec la paie scellée.
- DSN : le contrôle natif `S21.G00.53.001/CCH-11` lève une activité sans unité hors d'une
  rémunération 002 ; DSN-Val ne lève rien dans ce cas (lecture plus stricte, assumée).
- DSN : le cadre au forfait jours n'a aucun bloc activité (`S21.G00.53`), et l'activité de
  l'ETAM est déclarée sans unité (`S21.G00.53.003` absente). DSN-Val ne lève rien sur ces
  fichiers ; à traiter avant tout envoi réel.
- DSN, montant net versé (`S21.G00.50.004`) : calculé selon la définition de la rubrique (cahier
  CT2027.1.3) : net fiscal, moins CSG non déductible, moins CRDS, moins part patronale « frais de
  santé » réintégrée ; le prélèvement à la source n'est pas déduit. Test à attendu indépendant
  `regle_dsn_montant_net_verse_avant_pas` (cadre au PAS non nul, ETAM au PAS nul). Point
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
- Archivage légal non couvert par l'hébergeur (voir ADR-0005).
- Authentification OIDC : **jamais exécutée contre un vrai fournisseur d'identité** (fournisseur simulé
  en processus seulement). La preuve de la MFA exige un `acr` ou `amr` distinctif du fournisseur (issue
  « Preuve de la MFA dans l'ID token du fournisseur d'identité »). Sessions en mémoire (un seul
  réplica), annuaire en fichier, journal d'audit sur la sortie d'erreur, pas de limitation de débit
  des requêtes, écrans non adaptés aux rôles employeur et salarié. Constats mineurs ouverts : issue
  « Authentification : constats mineurs de la contre-revue de sécurité ».
- Stockage PostgreSQL : **jamais exécuté contre une base gérée**, et `paie-stockage` n'est branché sur
  aucune autre crate (le serveur lit un dépôt en mémoire). Le contexte de dossier posé en base n'est
  pas prouvé : une session compromise du rôle d'exécution peut lire un autre dossier (issue
  « Stockage : contexte de dossier signé, vérifié en base »). Autres constats ouverts : issues
  « Stockage : constats de la dernière revue (gabarits, grands objets, isolation des tests) »,
  « Registre : contraindre l'horodatage des entrées en base » et « Liste blanche des rôles : comparer
  les expressions des politiques RLS ». Préparation de la base gérée : issue « Préparer la base
  PostgreSQL gérée pour la liste blanche du rôle d'exécution » (action d'un mainteneur). Les tests
  `tenant_*` et `sec_*` de PostgreSQL sont sautés par `just ci` sans moteur de conteneurs.
- Hook `pre-push` de confidentialité : le contenu des commits intermédiaires et le message et le
  tagueur d'un tag annoté ne sont pas contrôlés (issues « Hook pre-push : le contenu des commits
  intermédiaires n'est pas contrôlé » et « Hook pre-push : le message et le tagueur d'un tag annoté
  ne sont pas contrôlés ») ; suites de la contre-revue : issue « Hook pre-push : suites de la
  contre-revue (tests, nombre de refs) ». Un commit publié par la cible mais absent du clone
  n'exclut rien : ses ancêtres sont relus.
