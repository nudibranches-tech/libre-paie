# Arrondi dans les règles Catala

- Dans `regles/`, aucune multiplication `argent × décimal` : Catala arrondirait implicitement au centime (demi vers l'extérieur), ce qui contredit « chaque arrondi est explicite, nommé et sourcé ». Calculer en `décimal`, puis passer à l'argent par une fonction d'arrondi nommée (`arrondi_centime_plus_proche`…) qui cite sa source (ADR-0008). `just arrondis` le contrôle sur les types (`scripts/controle_arrondis.py`) ; la revue vérifie en plus que la fonction d'arrondi cite sa source et que la liste blanche (`LISTE_BLANCHE`) n'a pas grandi sans raison.
- Côté Rust, un `Montant` ne s'obtient que par `depuis_centimes_larges`, `depuis_rationnel_exact` ou `depuis_rationnel_arrondi` avec un `ModeArrondi` explicite ; jamais d'arrondi par défaut.
- Un résultat avec fraction de centime qui n'est pas arrondi par une règle nommée est une erreur, pas une troncature.
