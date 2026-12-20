# Congés dans le bulletin et clôture

- Une donnée qui alimente le moteur depuis un autre module (journal de congés → `conges_pris`) est prouvée par un test qui reproduit **exactement** les entrées d'un bulletin de référence, pas seulement son net.
- Le cas couvert est une liste fermée de conditions vérifiées avant tout calcul ; chaque condition a un test de refus avec son motif, et un contrôle positif.
- Une action qui fige une période (clôture) écrit tout ou rien, refuse d'être rejouée et ne change rien en cas de refus : un test rejoue l'action et compare l'état avant et après.
- Une reprise d'historique sépare ce qui fonde un calcul (droit, assiette) de ce qui l'ajuste (jours supplémentaires, jours déjà pris) : un solde seul ne permet pas de calculer une indemnité.
