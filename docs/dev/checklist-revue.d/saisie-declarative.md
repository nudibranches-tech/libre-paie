# Saisie des données déclaratives (DSN, DPAE)

- Un code saisi est contrôlé par la norme (catalogue embarqué : longueur, énumération, format) dans la validation pure ; l'erreur cite la rubrique, jamais le texte du cahier. Le contrôle de cohérence reste au validateur natif, qui relit le fichier : un test produit le fichier depuis l'écran et vérifie l'absence d'anomalie bloquante.
- Une valeur que le serveur connaît déjà (SIREN, NIC, IDCC, identité chiffrée) est imposée à l'assemblage ; le test d'assemblage utilise des valeurs **distinctes** pour ce qui est imposé et ce qui est saisi (émetteur ≠ entreprise), sinon une confusion des deux ne se voit pas.
- Un document que plusieurs formulaires modifient s'écrit à version attendue ; chaque formulaire relit puis remplace sa seule partie.
- Une date ou une heure « de la déclaration » est en heure légale du lieu, jamais en UTC ; un territoire dont l'heure n'est pas prise en charge est refusé.
