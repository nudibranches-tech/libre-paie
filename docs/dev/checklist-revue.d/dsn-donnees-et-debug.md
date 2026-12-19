# DSN : données de correspondance, rattachements et `Debug`

- Un taux, un plafond ou une répartition écrits dans une table de données hors de `referentiel/` (TOML de `crates/*/donnees/`, fixtures de production) sont des taux en dur : ils vont dans `referentiel/`, datés et sourcés, et la table ne garde que leur identifiant. `just taux-en-dur` ne lit pas ces tables.
- Un contrôle de somme ne suffit pas à détecter une répartition modifiée : chaque part est un paramètre daté, et un test fait varier une part seule (refus) puis les deux (suivi).
- Un bloc enfant se rattache au parent que le cahier désigne (par son type ou son code), jamais au premier de la liste : un test lit le fichier produit et vérifie le parent.
- Tout type qui porte des octets de fichier DSN, un NIR, un nom, des coordonnées, un IBAN ou un BIC a un `Debug` écrit à la main et masqué ; le test vérifie l'absence de la valeur en clair **et** sous forme d'octets.
