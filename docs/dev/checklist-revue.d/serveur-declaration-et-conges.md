# Serveur : déclarations et congés

- Le mode réel d'une déclaration ne se pilote jamais depuis l'interface : le serveur force l'essai dans le code, le type des données saisies n'a pas de champ qui le porte, et un résultat réel est refusé. Un test essaie de le demander (formulaire, paramètre d'URL) et vérifie le code d'envoi du fichier.
- Un fichier téléchargé est l'octet près celui que la crate a produit : son empreinte est affichée et le test la recalcule sur les octets reçus ; `Cache-Control: no-store` dès qu'il contient un NIR.
- Une donnée validée qui touche la paie (congé, absence) et que le moteur ne sait pas reprendre **bloque** le calcul du salarié, avec son motif ; jamais un bulletin qui l'ignore. Un test valide la donnée et vérifie le refus du bulletin et de la déclaration (contrôle positif : bulletin calculé avant).
- Un workflow à plusieurs rôles : chaque décision a son `Action`, et un test par rôle prouve qu'il ne peut pas décider à la place d'un autre (403) ni hors de son périmètre (404). Le rôle tenu dans le workflow (« en tant que ») est déduit des habilitations, jamais d'un champ du formulaire.
- Une écriture qui lit puis réécrit un état (compte, journal) passe par une comparaison de version : un test rejoue une écriture périmée et vérifie qu'elle est refusée et ne change rien.
- Chaque nouvelle méthode du trait `Depot` a son test `tenant_*` **au niveau du dépôt** (le handler qui charge le dossier d'abord masque l'absence de contrôle dans la méthode).
