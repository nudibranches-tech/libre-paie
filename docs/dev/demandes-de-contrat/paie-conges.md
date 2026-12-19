# Demande de contrat : `paie-moteur`, congés sur deux exercices dans un mois

`Variables.conges_pris` n'accepte qu'un seul lot. Un mois où des jours sont pris sur l'exercice N-1 puis N (ordre « N-1 puis N ») produit deux lots, chacun avec ses jours de droit et ses rémunérations de référence. `paie-conges` refuse ce cas (`conges_pris_unique`) en attendant.

Changement demandé : `conges_pris: Vec<CongesPris>` (une ligne d'indemnité par lot). Contournement local : refus explicite.
