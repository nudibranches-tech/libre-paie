# Grammaires strictes : l'ancre `$` ne suffit pas

- Un validateur Python qui utilise `re.match` avec `^…$` accepte un saut de ligne final (`"1\n"`). Utiliser `re.fullmatch` sans ancres, et ajouter un test négatif avec `\n`.
- Une valeur numérique du référentiel est un rationnel exact sans limite de taille : pas de type à mantisse bornée.
- Quand deux implémentations valident le même format, un test différentiel compare leurs verdicts sur les mêmes fixtures.
