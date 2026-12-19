# Conteneurs de test

- Un conteneur lancé par un test est détruit par le processus de test lui-même, y compris en cas d'échec, de `Ctrl-C` ou de `SIGKILL`. La recette vérifie ensuite qu'aucun conteneur de l'exécution ne reste, et échoue sinon. Un nettoyage confié au seul script appelant ne suffit pas.
- Un fichier de test compilé derrière une fonctionnalité (`required-features`) passe aussi par clippy, avec cette fonctionnalité activée.
