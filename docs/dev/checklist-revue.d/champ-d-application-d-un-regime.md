# Champ d'application d'un régime

- Avant d'appliquer un régime (cotisation, garantie), vérifier que le salarié est dans son champ : un texte qui en exclut une population (contrat court, temps très partiel, dispense) a sa règle, et tant que le régime de remplacement n'est pas calculé, le moteur refuse. Une donnée nécessaire pour trancher (nature du contrat, terme, durée hebdomadaire) absente refuse aussi ; une lecture incertaine du texte élargit le refus, jamais le calcul.
- Une donnée nouvelle des entrées du moteur se propage partout dans la même PR : bulletins de référence, démonstration, fiche de saisie du serveur, tests de propriétés ; facultative en lecture (entrées déjà scellées ou enregistrées) et refusée au calcul quand elle manque.
