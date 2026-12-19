# État de session PostgreSQL

- Une connexion rendue au pool ne garde rien d'un emprunt à l'autre : transaction ouverte en SQL brut (`ROLLBACK` en tête de la remise à zéro), rôle courant (`RESET ROLE` : `RESET ALL` ne le touche pas), curseurs `WITH HOLD`, abonnements `LISTEN`, verrous consultatifs, paramètres, objets temporaires. `RESET ALL` seul ne suffit pas. Le test réemprunte la connexion et cherche chaque résidu, avec un contrôle positif sur un pool sans remise à zéro.
- Un canal qui échappe à la RLS (grands objets, `LISTEN`/`NOTIFY`, statistiques) est soit fermé et vérifié par la liste blanche, soit écrit dans le modèle de menaces comme fuite acceptée.
- Un droit `UPDATE` sur une colonne chiffrée n'est accordé qu'avec une version dans les données associées.
