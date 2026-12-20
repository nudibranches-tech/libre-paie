# ADR-0018 : serveur branché sur le stockage PostgreSQL, et saisie

- Statut : acceptée
- Précise : [ADR-0005](ADR-0005-architecture.md), [ADR-0014](ADR-0014-authentification-oidc.md), [ADR-0015](ADR-0015-stockage-postgresql.md)

## Contexte
Le serveur lisait un dépôt en mémoire, rempli au démarrage par les données de démonstration ; `paie-stockage` (RLS forcée, chiffrement par dossier) n'était appelé par aucune crate. Rien ne se saisissait à l'écran : ni dossier, ni établissement, ni salarié, ni contrat. Pour un premier usage réel, il faut saisir les données, les garder dans PostgreSQL et calculer le bulletin à partir d'elles.

## Décision

### Un seul trait de dépôt, deux implémentations, choisies par l'environnement
- Le trait `Depot` du serveur gagne six écritures : créer et modifier un dossier, un établissement, un salarié. Le dépôt en mémoire (démonstration, tests) et le dépôt PostgreSQL (`serveur/postgres.rs`, sur `paie-stockage`) l'implémentent.
- `LIBRE_PAIE_DEPOT=postgresql` choisit PostgreSQL ; il exige l'URL du rôle `lp_execution` (`LIBRE_PAIE_DATABASE_URL`, secret injecté par la plateforme, ou `LIBRE_PAIE_DATABASE_URL_FILE`) et `LIBRE_PAIE_KEK_FILE`. **Échec fermé** : une variable du stockage posée sans ce choix, deux sources d'URL, une KEK absente ou non conforme, un rôle d'exécution hors de sa liste blanche (vérifié au démarrage, ADR-0016) arrêtent le démarrage. Le mode mémoire est refusé avec l'OIDC : les données de démonstration ne sont servies qu'en boucle locale. L'URL n'est jamais écrite (type masqué par `Debug`, messages sans valeur).
- Le module Terraform pose `LIBRE_PAIE_DEPOT=postgresql`.

### Correspondance entre le serveur et la base
- **Codes d'URL = identifiants techniques** (UUID) du dossier, de l'établissement et du salarié. Un code mal formé est « introuvable », comme un dossier d'un autre cabinet.
- **Utilisateur** : l'identifiant de l'annuaire doit être l'UUID de `paie.utilisateur`. Le dépôt ne devine aucune correspondance : un identifiant non conforme est refusé. L'utilisateur de la démonstration locale a donc un UUID fixe, que `just demo-pg` amorce.
- **Double contrôle du cabinet** : avant d'ouvrir la transaction d'un dossier, le dépôt vérifie que ce dossier fait partie des mandats actifs **du cabinet du tenant**. La RLS revérifie ensuite, en base, l'utilisateur et le mandat.

### Schéma : migration 0004
- Trois tables sous RLS forcée, politique `dossier_courant` comme les autres tables métier : `dossier_parametres` (adresse, IDCC, catégories d'effectif, régularisation de la RGDU, période en cours, état de la saisie), `etablissement_parametres` (nom, NAF, commune et code INSEE, territoire, versement mobilité, horaire collectif, taux AT/MP notifié et sa référence), `salarie_paie` (emploi, position, coefficient, entrées de paie, instant de connaissance, confirmation).
- Les **entrées de paie** du salarié (salarié du moteur, contrat, variables du mois, cumuls) sont un document JSON (`salarie_paie.entrees`) : la crate de stockage ne dépend pas du moteur, et le serveur relit ce document avec `deny_unknown_fields` (un document illisible est un refus, jamais une valeur par défaut). Les entrées du moteur sont assemblées à la lecture avec celles du dossier et de l'établissement.
- **Création d'un dossier** par l'application : fonction `creer_dossier`, `SECURITY DEFINER`, qui exige un membre actif du cabinet (`cabinet_admin` ou `cabinet_gestionnaire`) et crée dossier et mandat dans la même transaction. Une politique d'insertion réservée au propriétaire, la plus étroite possible, rend cette création compatible avec la RLS forcée. `lp_execution` n'a toujours aucun droit d'écriture sur `dossier` ni `mandat`.
- La création des cabinets, des utilisateurs et des rôles reste une opération d'administration, hors de l'application (`just demo-pg` l'amorce en superutilisateur, pour la démonstration seulement).

### Saisie
- Formulaires Maud, validés **côté serveur** par des fonctions pures (`serveur/saisie.rs`) : aucun choix présélectionné, un champ obligatoire vide est une erreur, un champ inconnu ou en double refuse la requête. Les clés de contrôle (SIREN, SIRET, NIR) sont vérifiées ; le SIRET commence par le SIREN. Les nombres sont lus exactement (décimaux, jamais de flottant) ; un taux saisi en pourcentage est divisé exactement par cent.
- **Convention Syntec seule** (IDCC 1486), fixée par le formulaire. Les territoires du prélèvement à la source proposés sont ceux du référentiel.
- **Date du fait générateur** d'une paie saisie : le dernier jour de la période (comme les bulletins de référence). **Instant de connaissance** : l'instant de la saisie de la fiche, à la seconde.
- **Cumuls de l'année** : « nuls » doit être choisi explicitement, et il est refusé si le salarié était sous contrat avant ce mois dans la même année ; sinon les quatorze cumuls se saisissent.
- **Identité chiffrée non modifiable** : nom, prénoms et NIR se saisissent à la création seulement (ADR-0015 : aucune colonne chiffrée n'est modifiable).
- **Toute écriture rouvre la saisie du mois** : le calcul déjà lancé est annulé (aucun bulletin n'est émis ni validé à ce stade), et la modification d'une fiche la remet « à confirmer ». Changer la période d'un dossier remet toutes les fiches « à confirmer ».
- Les dossiers de démonstration (entrées des bulletins de référence) sont en lecture seule.
- Chaque formulaire porte le jeton CSRF de la session et est envoyé sans htmx : un refus (422) réaffiche le formulaire avec ses erreurs.

## Conséquences
- Le serveur est utilisable de bout en bout : `just demo` (mémoire) et `just demo-pg` (PostgreSQL jetable).
- Risques résiduels :
  - les **entrées de paie** (salaire, contrat, variables, cumuls) sont en clair en base, protégées par la RLS seulement : une session `lp_execution` compromise les lit (ADR-0015). Les chiffrer demanderait une version dans les données associées, puisqu'elles se modifient ;
  - le **SIREN est unique dans toute la base** : un cabinet qui crée un dossier dont le SIREN existe chez un autre cabinet l'apprend (refus « SIREN déjà enregistré »). Le SIREN est public ; le lien avec un autre cabinet ne l'est pas ;
  - le dépôt PostgreSQL ouvre une transaction par dossier pour l'écran du cabinet : coût linéaire en nombre de dossiers.
- Non fait : clôture du mois et passage au mois suivant, historique daté du contrat (avenants), heures supplémentaires, congés et arrêts à la saisie, IBAN, annuaire et sessions en base, gestion des utilisateurs dans l'application.
