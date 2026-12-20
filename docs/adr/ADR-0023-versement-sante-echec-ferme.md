# ADR-0023 : versement santé, échec fermé et données du contrat

- Statut : proposée (2026-12-20)
- Contexte : un salarié en contrat de trois mois au plus, ou dont la durée du travail prévue au
  contrat est de quinze heures par semaine au plus, peut relever du versement santé (CSS
  L. 911-7-1 III, D. 911-7) ; pour la convention Syntec, il en relève **exclusivement** (accord du
  07/10/2015, art. 3.2 ; accord du 27/05/2026, art. 4.2). Le moteur lui appliquait la cotisation du
  régime collectif. Spécification : `specs/011-versement-sante-echec-ferme/`.

## Décision

1. **Refus, pas de calcul.** Le moteur refuse (`NonPrisEnCharge`) le bulletin de tout salarié qui
   peut relever du versement santé. Le versement (D. 911-8) n'est pas calculé : une question
   juridique ouverte porte sur son régime avant 2027 et sur l'articulation des dispenses ; son
   montant plancher revalorisé n'est pas au référentiel.
2. **Règle en Catala** (`regles/legal/versement_sante.catala_fr`, champ d'application
   `ChampVersementSante`), plafonds lus dans le référentiel (`prevoyance-sante/versement-sante-*`,
   CSS D. 911-7, nationaux, non surchargeables : un accord ne peut que les abaisser).
3. **Tous les dossiers.** Hors Syntec, un accord d'entreprise ou une décision unilatérale peut aussi
   placer ces salariés sous le versement (L. 911-7-1 III) ; le moteur ne connaît pas ces actes et
   refuse aux plafonds du décret, quel que soit l'IDCC. Écart connu : un dossier hors Syntec qui
   couvre ces salariés par son régime collectif est refusé à tort.
4. **Deux données nouvelles du contrat**, dans les entrées du moteur (pas dans `paie-types`) :
   - `nature` (`cdi` ou `cdd`), facultative en lecture pour relire les entrées déjà scellées ou
     enregistrées, **absente : refus** ; un CDD sans `date_fin` est sans terme précis : refus ;
   - `heures_hebdomadaires`, durée hebdomadaire prévue au contrat, en heures : **exigée pour un temps
     partiel** (sinon refus), contrôlée si elle est saisie pour un temps plein, refusée pour un
     forfait en jours. Le moteur ne la déduit pas des heures mensuelles : la conversion n'est pas
     écrite dans les textes lus.
   Les deux champs sont omis de la sérialisation quand ils sont vides : l'empreinte des entrées
   antérieures ne change pas.
5. **Lectures prudentes** (le refus s'élargit, jamais un montant) :
   - un CDI n'a pas de durée, même s'il finit dans le mois : hors du cas ;
   - trois mois : le contrat dont le dernier jour tombe au plus tard le jour du même quantième trois
     mois après le début (premier jour du mois suivant quand ce quantième n'existe pas) dure trois
     mois au plus ; les décomptes « premier jour compris » et « de date à date » sont tous deux
     couverts ;
   - forfait annuel en jours de moins de jours que le forfait de référence (D. 241-7 IV) : refus,
     faute de règle de comparaison au seuil horaire (question juridique) ;
   - renouvellements et contrats successifs non cumulés : le terme du contrat du mois fait foi.

## Conséquences
- Les bulletins de référence portent `nature = "cdi"` ; le cas 04 porte 24 h par semaine ; leur
  instant de connaissance passe à 11 h UTC le 20/12/2026, après la saisie des plafonds.
- Une fiche de paie enregistrée avant ce changement est refusée au calcul tant qu'on n'y a pas
  saisi la nature du contrat (et la durée hebdomadaire d'un temps partiel).
- Le rejeu d'un bulletin scellé avant ce changement est refusé (nature absente) : c'est voulu, ce
  bulletin a pu appliquer à tort le régime collectif.
- La DSN déclare sa propre nature de contrat (S21.G00.40.007), saisie à part : aucun contrôle de
  cohérence avec la nature du moteur n'est fait (écart connu).
