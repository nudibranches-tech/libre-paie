# Formulaires de saisie

- La validation est côté serveur, dans une fonction pure testée champ par champ : chaque champ obligatoire retiré du formulaire valide doit produire une erreur **sur ce champ** (jamais une valeur par défaut). Un champ inconnu ou en double refuse la requête.
- Aucun choix (liste, bouton radio) n'est présélectionné pour une donnée de paie ; l'absence d'un champ facultatif a un sens écrit dans son étiquette (« laisser vide s'il n'y en a pas »).
- Chaque formulaire `POST` porte le jeton CSRF ; un test le vérifie sur la page servie, et un autre refuse l'envoi sans jeton (contrôle positif avec le jeton).
- Une valeur que l'écran ne doit pas modifier (SIREN, SIRET, identité chiffrée) est imposée par le serveur, jamais lue dans le formulaire.
- Un test d'isolation en écriture accompagne toute nouvelle route d'écriture : l'autre cabinet reçoit 404 et rien ne change ; le cabinet propriétaire réussit par la même route.
