# Checklist de revue (savoir de l'équipe)

Le relecteur vérifie chaque point applicable ; l'auteur les relit avant d'ouvrir la PR. Chaque nouvelle classe de défaut trouvée en revue ajoute **un nouveau fichier** à `checklist-revue.d/` dans la PR qui la corrige.

## Forme de la revue
- La revue indépendante est un **commentaire de PR qui commence par « Revue indépendante »**. Elle porte exactement une ligne `SHA : <sha40>` (le commit relu, en entier) et sa **dernière ligne non vide** est le verdict, seul et exact : `APPROUVÉ` ou `CHANGEMENTS DEMANDÉS` (ni gras, ni ponctuation). Toute autre forme compte comme un refus. Un nouveau push, y compris un `update-branch`, appelle une nouvelle revue sur le nouveau SHA.
- Le relecteur n'est pas l'auteur du code.
- Une PR qui touche une règle, un paramètre, un calcul ou un format de déclaration reçoit aussi une **revue juridique** (voir `checklist-revue.d/juridique.md`), avec la conclusion `conforme`, `ambigu` ou `non conforme`.

## Échec fermé et validation
- Une entrée illisible est refusée, jamais ignorée en silence.
- Un paramètre manquant est une erreur, jamais une valeur par défaut.
- Un verdict de conformité ne se déduit jamais d'une donnée non couverte par un test sourcé.

## Montants et arrondis
- Aucun flottant. Aucun `as` qui tronque. Toute opération est vérifiée.
- Chaque arrondi est nommé, sourcé et placé à l'endroit que le texte impose (par ligne, par total, par cotisation).

## Isolation des tenants
- Toute requête passe par un contexte tenant ; la RLS est forcée.
- Une PR qui touche aux données apporte un test `tenant_*` **et** son contrôle positif (le test échoue si la protection est retirée).

## Vie privée
- Aucune donnée réelle dans le dépôt, les journaux ou les jeux d'évaluation. Aucun NIR, IBAN ou nom dans un message d'erreur ou un `Debug`.

## IA
- L'IA ne calcule ni n'arrondit, ne choisit pas de taux, ne note personne, n'infère pas de santé et ne transmet rien. Ses sorties sont des propositions typées, validées par du code puis par un humain.
- Aucun service d'IA externe, ni en production, ni en CI, ni en test.

## Tests et processus
- Un test doit échouer sans le correctif : retire-le une fois pour le prouver.
- Les tests sont hermétiques et hors ligne.
- Les points de `checklist-revue.d/` s'appliquent aussi.
