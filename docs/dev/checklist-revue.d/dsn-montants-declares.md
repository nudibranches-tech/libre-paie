# Montants déclarés en DSN

- Un montant déclaré en DSN a un test à attendu **indépendant**, recalculé à la main depuis la définition de la rubrique dans le cahier technique (rubrique, version du cahier, date de consultation) : un instantané du générateur (`fixtures/dsn/generees/`) n'est pas une preuve, et DSN-Val ne contrôle pas la plupart des montants.
- Le cas du test fait varier ce qui distingue la définition d'un montant voisin du bulletin (prélèvement à la source non nul, par exemple) : sur un cas où les deux coïncident, l'erreur ne se voit pas.
- Un élément du bulletin que la définition ne place pas refuse la DSN ; le générateur ne recopie jamais un net du bulletin par défaut.
