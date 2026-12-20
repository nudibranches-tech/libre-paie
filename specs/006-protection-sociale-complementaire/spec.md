# Spécification : protection sociale complémentaire (prévoyance, frais de santé, forfait social)

**Statut** : livrée en essai (règles non validées, revue juridique à faire)
**Issue** : « Moteur : protection sociale complémentaire (santé, prévoyance) non calculée »

## Contexte

Le moteur ne calculait ni la prévoyance ni les frais de santé : cotisations absentes du bulletin,
part patronale de santé absente du net imposable (CGI 83 1° quater), assiette de la CSG et de la
CRDS amputée des contributions patronales, net versé de la DSN faux par voie de conséquence. Le
moteur le disait (`PERIMETRE_INCOMPLET`) et la règle des nets recevait un zéro.

Les taux et montants dépendent du **contrat souscrit par l'employeur**, pas de la loi : ce sont des
paramètres datés du dossier. La loi et la convention Syntec fixent des **planchers** (part de
l'employeur, part salariale maximale, 1,50 % des cadres) et le régime social et fiscal (exclusion
d'assiette, CSG, forfait social, déduction et réintégration fiscales).

## Histoires

### Histoire 1 : cotisations du contrat au bulletin (P1)

Un gestionnaire saisit les contrats de prévoyance et de frais de santé du dossier (taux par
catégorie et par tranche, forfait mensuel de santé). Le bulletin porte les cotisations salariales et
patronales, la CSG et la CRDS sur les contributions patronales, le forfait social, la part
patronale de santé au net imposable ; les nets en tiennent compte.

**Tests** : `regle_golden_*` (10 bulletins de référence recalculés, un cadre et un ETAM au moins
recalculés par un relecteur indépendant), `TestPscNonCadre`, `TestPscCadre` (Catala),
`regle_psc_part_patronale_sante_au_net_imposable`, `regle_psc_forfait_social_selon_l_effectif`.

### Histoire 2 : échec fermé sur un contrat non conforme (P1)

Un contrat sous un plancher, des contributions au-delà des limites d'exclusion ou de déduction, un
contrat absent : le moteur refuse de calculer et dit pourquoi.

**Tests** : `regle_psc_sante_part_employeur_sous_le_minimum_refusee`,
`regle_psc_prevoyance_part_salariale_syntec_refusee`,
`regle_psc_cadre_sous_un_virgule_cinq_pour_cent_refuse`, `regle_psc_syntec_sans_prevoyance_refuse`,
`regle_psc_sante_absente_refusee`, `regle_psc_limite_d_exclusion_d_assiette`,
`regle_psc_ingenieur_cadre_hors_categorie_cadre_refuse`,
`regle_psc_contrats_du_dossier_absents_echec_ferme`, `TestPscPlanchers`, `TestPscLimites`.

### Histoire 3 : DSN cohérente, jamais réelle sans les blocs de la complémentaire (P1)

Le montant net versé retire la part patronale de santé réintégrée (définition de
`S21.G00.50.004`). Les blocs de la complémentaire (`S21.G00.15`, `70`, `78` base 31, `81`) et le
code du forfait social au bordereau ne sont pas encore produits : la DSN n'est produite qu'en
essai, avec un avertissement par ligne, et un envoi réel est refusé.

**Tests** : `regle_dsn_montant_net_verse_avant_pas`,
`regle_dsn_net_verse_sans_la_part_patronale_de_sante_refuse`,
`dsn_protection_sociale_non_declaree_essai_seulement` ; fichiers figés `fixtures/dsn/generees/`
(0 anomalie DSN-Val, relevé local).

## Hors périmètre (écarts écrits dans `CONFORMITE.md`)

Blocs DSN de la complémentaire et code du forfait social ; dispense d'adhésion ; garanties
facultatives ; contrat de santé proratisé à l'entrée ou à la sortie ; structure « isolé/famille » ;
réintégration de l'excédent au-delà des limites (refusée) ; forfait social sur d'autres sommes ;
Alsace-Moselle.
