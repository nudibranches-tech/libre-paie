# Spécification : saisie à l'écran des données déclaratives et des congés, DPAE d'essai

**Issue** : « Saisie à l'écran des données déclaratives DSN et des congés, DPAE d'essai depuis la fiche salarié ». Tâche T026 de `specs/004-serveur-stockage-saisie/`.

## Problème
Un utilisateur réel ne peut pas aller de la création d'un dossier jusqu'à la DSN d'essai sans la démonstration : les données que la DSN exige en plus du bulletin et le paramétrage des congés ne se chargent que depuis des fichiers de démonstration ; sur PostgreSQL, rien ne les écrit. La crate `paie-dpae` n'est appelée par aucune autre.

## Parcours utilisateur (le gestionnaire du cabinet)
1. Il crée le dossier, l'établissement, les contrats de prévoyance et le salarié (déjà possible).
2. L'écran du dossier lui dit ce qui reste à saisir pour la DSN, la DPAE et les congés, avec un lien vers chaque formulaire.
3. Il saisit le **déclarant** (émetteur, contact, siège, envoi, date de versement), les **déclarations de l'établissement** (adresse, Urssaf, retraite complémentaire), celles du **salarié** (naissance, adresse, contrat au sens DSN, ancienneté, données d'embauche) et le **paramétrage des congés**.
4. Il confirme, calcule, ouvre la DSN d'essai : le fichier est produit sans anomalie bloquante.
5. Depuis la fiche du salarié, il ouvre la **DPAE d'essai** : délai légal, rapport du validateur natif, téléchargement. Un rappel lui dit que la DPAE en DSN n'ouvre qu'à la fin du premier semestre 2027 et que, d'ici là, elle se fait à la main.

## Exigences
- E1. Aucune valeur par défaut : un champ obligatoire vide est une erreur sur ce champ ; aucun choix présélectionné ; un champ inconnu ou en double refuse la requête.
- E2. Chaque code est contrôlé par la norme (longueur, format, énumération) ; l'erreur cite la rubrique, jamais le texte du cahier.
- E3. Imposé par le serveur, jamais lu dans le formulaire : SIREN de l'entreprise, NIC et IDCC de l'établissement, nom, prénoms et NIR, logiciel, forme de la déclaration.
- E4. Stockage chiffré par la clé du dossier, à version attendue, sur PostgreSQL ; même contrat en mémoire.
- E5. Isolation : l'autre cabinet reçoit 404 et n'écrit rien, par les routes comme par le dépôt ; contrôle positif.
- E6. CSRF sur chaque formulaire ; rôles vérifiés route par route ; la DPAE (NIR) est une action sensible journalisée, réservée au cabinet.
- E7. DPAE : essai seulement, aucun envoi, aucun paramètre ne change le mode ; fichier `no-store`, nom sans donnée personnelle, empreinte affichée.
- E8. Le paramétrage des congés rouvre la saisie du mois ; il ne change plus la tenue du compteur (unité, période, jours) dès qu'un compte de congés existe.
- E9. Écarts affichés : mentions du R. 1221-1, 1° absentes du format (question juridique ouverte), médecine du travail interne, établissement hors métropole.
