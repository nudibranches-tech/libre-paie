# Demandes de contrat : `paie-bulletin` → `paie-moteur`

Aucune modification des types gelés (`paie-types`) n'est demandée. Ce que `paie-bulletin` ne peut
pas produire depuis la sortie actuelle de `paie-moteur`, et le contournement local :

1. **CSG/CRDS afférente aux heures exonérées** (ligne « CSG/CRDS sur les revenus non imposables »,
   arrêté du 25/02/2016, art. 1er I ; BOSS Q17) : non exposée. Contournement : la ligne est omise et,
   dès que le mois contient des heures exonérées, le bulletin est **non émissible** avec ce motif.
2. **CET par tranche** : le moteur calcule une seule ligne `cet` ; le modèle a « Retraite
   complémentaire, CEG et CET » T1 et T2. Contournement : répartition au prorata des bases de
   tranche (reste au centime en T2), motif de non-émissibilité « règle de répartition non sourcée ».
   Demande : exposer la CET par tranche, ou instruire la question juridique.
3. **Montant net des heures exonérées du mois** : déduit des cumuls (après − avant). Demande : le
   champ explicite dans `Bulletin`. L'écart de définition (art. 1er IV : seule la CSG déductible
   est retranchée) reste à corriger dans `ExonerationImpot` (question juridique ouverte).
4. **Net à payer avant impôt au sens du modèle** : recalculé par la crate (net du moteur +
   versements non soumis − autres retenues), recoupé avec `net_a_payer` ; le champ
   `net_a_payer_avant_impot` du moteur ignore ces deux montants.
5. **Lignes non calculées par le moteur** : complémentaire santé, prévoyance, retraite
   supplémentaire, cotisations statutaires ou conventionnelles, formation, taxe d'apprentissage,
   forfait social. Le modèle n'a pas de ligne pour elles tant que le moteur ne les produit pas ;
   le moteur marque déjà le bulletin non émissible (`PERIMETRE_INCOMPLET`).
6. **Mentions hors moteur** (identité, SIRET, NAF, convention, emploi, classification, date de
   paiement, heures au taux normal, dates de congé) : portées par `Mentions`, fournies par
   l'appelant, jamais par défaut.

## Révision 1 du contrat de `paie-moteur` : sortie scellée (revue du bulletin, point C1)

Ajout **sans rupture** : `paie_moteur::BulletinScelle` et `paie_moteur::calculer_scelle`.
- `calculer` et `Bulletin` sont inchangés : `paie-dsn` (générateur DSN, en cours) consomme `Bulletin`,
  `EntreesBulletin` et `empreinte_entrees` ; il compile et se comporte comme avant.
- `BulletinScelle` : champs privés, construit seulement par `calculer_scelle` ; accès en lecture
  `entrees()`, `bulletin()`, `emissible()`, `motifs()`, `empreinte()`, `verifier()` ; ni setter, ni
  `Default`, ni `Deserialize`. L'émissibilité est **recalculée** (aucun motif, aucune valeur
  `non_validee`, empreinte des entrées concordante) ; l'empreinte couvre entrées, bulletin, statut
  et motifs.
- `paie-bulletin::produire` ne prend que ce type. Un consommateur qui veut la même garantie (DSN)
  doit l'adopter : `paie-dsn` ne l'a pas encore fait, rien ne l'y force.
- Les contournements de la revue ne compilent plus : tests `compile_fail` dans
  `paie-moteur/src/scelle.rs` et `paie-bulletin/src/modele.rs`.
