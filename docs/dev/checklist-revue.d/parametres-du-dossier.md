# Paramètres du dossier (contrats de l'employeur)

- Un taux ou un montant fixé par un contrat de l'employeur (prévoyance, frais de santé…) est un paramètre de portée `tenant` du référentiel, sans valeur nationale ni défaut de branche : son absence fait échouer le calcul. Les planchers légaux et conventionnels qu'il doit respecter sont des paramètres datés distincts, contrôlés par une règle qui refuse, avec un test au centime de chaque côté de la limite (la limite pile passe).
- Une ligne que le moteur calcule mais que la DSN ne sait pas encore déclarer est classée `non_declaree` dans la table de correspondance : avertissement, essai seulement, réel refusé ; jamais une omission silencieuse.
