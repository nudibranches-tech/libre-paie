# Spécification : versement santé, échec fermé

**Issue** : « Versement santé Syntec : contrats de trois mois au plus et temps très partiel non reconnus par le moteur ». **Question liée** : « Complémentaire santé Syntec : versement santé avant 2027, accord du 27/05/2026 absent de KALI, contrats de trois mois ». **Zones** : `moteur`, `regles`.

## Contexte

L'accord Syntec relatif à la complémentaire santé (07/10/2015, art. 3.2 ; 27/05/2026, art. 4.2) place hors du régime collectif, **exclusivement** sous le versement santé (CSS L. 911-7-1), le salarié dont le contrat dure trois mois au plus et celui dont la durée du travail prévue au contrat est de quinze heures par semaine au plus. Le moteur leur appliquait le forfait de frais de santé du contrat du dossier, comme à tout salarié : cotisation indue, versement omis, et aucun refus. C'est contraire à l'échec fermé.

## Histoires

### H1 : refus du salarié qui peut relever du versement santé (priorité haute)
En tant que gestionnaire de paie, je ne peux pas produire le bulletin d'un salarié qui peut relever du versement santé tant que le versement n'est pas calculé ; le motif cite les textes.

Critères :
1. CDD de trois mois au plus (bornes comprises) : refus.
2. Durée hebdomadaire prévue au contrat de quinze heures au plus (borne comprise) : refus.
3. Plafonds lus dans le référentiel (CSS D. 911-7), jamais écrits dans le code.
4. Contrôle positif : CDI à temps plein, CDD de plus de trois mois à temps plein, temps partiel de plus de quinze heures : bulletin calculé comme avant.

### H2 : échec fermé sur les données (priorité haute)
Le moteur connaît la nature du contrat (CDI ou CDD), son terme et la durée hebdomadaire d'un temps partiel. Si l'une manque, le calcul est refusé : nature absente, CDD sans terme précis, temps partiel sans durée hebdomadaire.

### H3 : saisie à l'écran (priorité moyenne)
La fiche de paie porte la nature du contrat (obligatoire) et la durée hebdomadaire (obligatoire pour un temps partiel, sans objet pour un forfait en jours). Une fiche enregistrée avant ce changement est refusée au calcul jusqu'à ce qu'on la complète.

## Hors périmètre
- **Calcul du versement santé** (CSS D. 911-8 : montant de référence, coefficients de 105 % et 125 %, montant plancher revalorisé chaque année ; plafond Syntec de la cotisation du salarié ; régime social et fiscal ; ligne de bulletin ; DSN). Bloqué par la question juridique liée (extension de l'article 3.2 avant 2027, articulation de l'article 1.3 et de l'article 4.2) et par l'absence du montant plancher revalorisé dans le référentiel.
- Dispenses d'adhésion (CSS L. 911-7 III, D. 911-2) et versement des salariés dispensés (L. 911-7-1 IV) : hypothèse du dossier, inchangée.
- Renouvellements et contrats successifs : le moteur juge le terme du contrat du mois.
