# Spécification : congés dans le bulletin, clôture mensuelle et congés d'ancienneté Syntec

**Issues** : « Congés : reprise des congés validés dans le bulletin et clôture mensuelle » ; « Congés d'ancienneté Syntec : attribution dans le compteur (aujourd'hui refusée) ». **Zones** : `conges`, `moteur`, `ui`.

## Contexte

Le serveur tient des compteurs et des demandes de congé (`paie-conges`, ADR-0017), mais un congé validé dans la période de paie **bloque** le calcul du salarié : le bulletin ne sait pas le reprendre (il lui manque les rémunérations de la période de référence). Aucune clôture ne déclenche l'acquisition mensuelle des congés (seule la démonstration les inscrit) et les salariés Syntec de 5 ans d'ancienneté et plus ont un compteur incomplet : `paie-conges` refuse leurs acquisitions faute d'attribuer les congés d'ancienneté. Le moteur sait pourtant calculer l'indemnité (bulletins de référence 07 et 08).

## Histoires

### H1 : un congé payé validé est payé par le bulletin (priorité haute)
En tant que gestionnaire, quand un congé payé validé touche la période de paie, le bulletin du salarié porte l'absence et l'indemnité de congés payés (la plus favorable du dixième et du maintien, règle Catala `IndemniteConges`) et la mention des dates du congé.

Critères :
1. Les jours pris du mois, les jours de droit (hors jours supplémentaires de fractionnement et d'ancienneté, L. 3141-24 I dernier alinéa) et l'indemnité viennent de `paie-conges` ; le maintien (L. 3141-24 II) de `paie_conges::maintien_au_prorata` ; la rémunération de référence des reprises et des clôtures du compte. Le serveur n'invente aucune règle.
2. Le congé de la démonstration reproduit **exactement** les entrées des bulletins de référence 07 et 08 (`regle_reprise_conges_reproduit_les_bulletins_de_reference_07_et_08`).
3. Hors du cas couvert, le calcul du salarié reste refusé à l'étape « congés », avec un motif qui dit lequel : congé sans solde, événement familial, deux demandes dans le mois, deux périodes de référence dans le mois, période de référence en cours, rémunérations de référence incomplètes ou comptées deux fois, temps partiel, forfait en jours atypique, autre absence, arrêt ou indemnité compensatrice dans le mois, congés déjà saisis dans les variables, jours ouvrables, calendrier des fériés absent.

### H2 : clôture mensuelle (priorité haute)
En tant que gestionnaire ou responsable du cabinet, je clos la période de paie calculée d'un dossier. La clôture fige le mois, acquiert les congés payés du mois (L. 3141-3 ; périodes assimilées, L. 3141-5 1°), attribue en mai les congés d'ancienneté Syntec, cumule le brut du bulletin dans les rémunérations de la période de référence, et écrit le tout dans le journal des congés.

Critères :
1. Action explicite (`POST /dossiers/{dossier}/cloture`), jeton CSRF exigé, réservée au gestionnaire et au responsable du cabinet (403 pour l'employeur, le salarié, le manager ; 404 pour un autre cabinet).
2. Refusée si la saisie n'est pas close ou si un bulletin du dossier est refusé : on ne fige pas une paie incomplète.
3. Atomique (clôture et comptes ensemble, comparaison de version), **non rejouable** (une seconde clôture est refusée et ne change rien), **non réversible** : une erreur se corrige par une régularisation motivée du compteur.
4. Après la clôture, un congé qui touche le mois clos ne peut plus être saisi, validé ni annulé.
5. Un mois qui n'est pas entier en travail effectif ou assimilé (entrée, sortie, absence, arrêt) n'est pas acquis : compteur incomplet, avec son motif (L. 3141-4 non formalisée). Un bulletin qui porte un élément autre que le salaire, l'absence et l'indemnité de congés payés n'est pas cumulé dans la rémunération de référence.
6. L'écran de contrôle montre l'état de la clôture, le compte rendu par salarié, et signale un bulletin recalculé différent de celui clos.

### H3 : congés d'ancienneté Syntec (priorité haute)
Le mois qui contient la date d'ouverture de la période de prise (le 1er mai, `conges-periode-prise-mois-debut`), l'acquisition d'un dossier Syntec attribue les jours d'ancienneté (CCN 5.1, 2. : 1 jour à 5 ans révolus, 2 à 10, 3 à 15, 4 à 20) selon l'ancienneté acquise à cette date, à la période de référence qui contient cette date, dans un mouvement distinct et sourcé.

Critères : seuils prouvés le jour même et la veille ; date d'ancienneté **déclarée** (aucune valeur par défaut), sinon refus ; dossier en jours ouvrables ou autre période de référence : refus si des jours sont dus ; pas de double attribution ; les jours d'ancienneté ne diluent pas le dixième.

### H4 : reprise d'un exercice d'un ancien logiciel
Une reprise sépare les jours de droit (assiette du dixième), les jours supplémentaires déjà accordés et les jours déjà pris (jamais payés par la paie), et porte les rémunérations de référence jusqu'à un mois donné.

## Hors périmètre
- Fractionnement (L. 3141-19 et suivants) dans la clôture : non nécessaire au cas couvert (la règle existe dans `paie-conges`, sans déclencheur dans l'interface) ; écart écrit.
- Parts de mois (entrée, sortie, arrêts), régularisation et formulaires de reprise et de date d'ancienneté dans l'interface : issue « Congés : acquisition d'un mois incomplet, régularisation et reprise d'exercice depuis l'interface ».
- Plusieurs lots de congés par mois (demande de contrat au moteur `docs/dev/demandes-de-contrat/paie-conges.md`).
- Dépôt PostgreSQL : la PR « Serveur branché sur paie-stockage » n'est pas fusionnée ; les nouvelles données vivent dans le dépôt en mémoire.
