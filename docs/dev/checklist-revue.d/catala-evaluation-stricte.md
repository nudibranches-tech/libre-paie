# Catala évalue toutes les variables d'un champ d'application

- Une variable `interne` est calculée même quand une exception rend son résultat inutile : une division par une entrée qui peut être nulle (rémunération d'un mois sans paie) fait échouer tout le champ d'application. La garder dans un `si … alors … sinon`, et tester la valeur limite (zéro) en Catala et dans le moteur.
