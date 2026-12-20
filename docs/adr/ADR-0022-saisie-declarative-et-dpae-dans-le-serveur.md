# ADR-0022 : données déclaratives et congés saisis à l'écran, DPAE d'essai dans le serveur

- Statut : proposée. Répond à l'issue « Saisie à l'écran des données déclaratives DSN et des congés, DPAE d'essai depuis la fiche salarié » et à `specs/009-saisie-declarative-dpae/`.
- Précise : [ADR-0017](ADR-0017-dsn-essai-et-conges-dans-le-serveur.md), [ADR-0018](ADR-0018-serveur-sur-stockage-et-saisie.md), [ADR-0019](ADR-0019-dpae-signalement-dsn.md).

## Contexte
Les données déclaratives de la DSN et le paramétrage des congés ne se chargeaient que depuis les fichiers de la démonstration ; sur PostgreSQL, rien ne les écrivait. `paie-dpae` n'était appelée par aucune crate.

## Décision

### Ce qui se saisit, ce qui est imposé
```mermaid
flowchart LR
  F1[Déclarant] --> D[(DonneesDeclaratives<br/>document chiffré, versionné)]
  F2[Établissement] --> D
  F3[Salarié] --> D
  I[(Identité chiffrée<br/>nom, prénoms, NIR)] --> A{{assembler_dsn}}
  D --> A
  X[(Dossier : SIREN, SIRET, IDCC)] --> A
  A --> G[paie-dsn : DSN d'essai]
  A --> P{{dpae::preparer}}
  D --> P
  P --> H[paie-dpae : DPAE d'essai]
```
- **Saisi**, en quatre formulaires : le déclarant (émetteur, contact et objet du contact pour la DPAE, NIC et adresse du siège, point de dépôt, type d'envoi, numéro d'ordre, date de versement des salaires du mois), chaque établissement (adresse, Urssaf, retraite complémentaire facultative en bloc), chaque salarié (naissance, sexe, nom d'usage, adresse, contrat au sens DSN, ancienneté, identifiant du taux PAS, heures rémunérées, heure d'embauche, période d'essai, service de santé au travail) et le paramétrage des congés (unité, politique de solde, début de la période de référence, jours décomptés cochés un à un, fractionnement stipulé, années et jours fériés chômés).
- **Imposé par le serveur, jamais lu dans le formulaire** : SIREN de l'entreprise (celui du dossier), NIC (celui du SIRET) et IDCC de l'établissement (Syntec), nom, prénoms et NIR (identité chiffrée de la création ; NIR déclaré sans sa clé), logiciel, éditeur et version, nature `01`, type `01`, fraction `11`, champ `01` et devise `01` de la déclaration (les valeurs des DSN de référence relues par DSN-Val), convention Syntec du paramétrage des congés (l'équivalence des jours ouvrés vient alors du référentiel).
- **Contrôle par la norme** : chaque code est contrôlé par le catalogue P27V01 de `paie-dsn` (ou, pour les rubriques propres à la nature 10, celui de `paie-dpae`) : longueur, énumération, format. Une rubrique énumérée se choisit dans une liste sans valeur présélectionnée. L'erreur cite l'identifiant de la rubrique, jamais le texte du cahier. Les contrôles de cohérence restent ceux du validateur natif, qui relit le fichier produit.
- Pas d'aide au calendrier des jours fériés : leur chômage (hors 1er mai) relève de l'accord ou de l'employeur ; l'écran ne propose aucune date.

### Stockage
- Un document chiffré par dossier (nature `parametres_dsn`, déjà prévue par la migration 0004), `DonneesDeclaratives` en JSON (`deny_unknown_fields`), écrit **à version attendue** : chaque formulaire relit le document, remplace sa partie et réécrit la version suivante ; une écriture concurrente est refusée (409). Le dépôt vérifie que chaque établissement et chaque salarié cité est du dossier.
- Le paramétrage des congés (document `parametrage_conges`) s'écrit avec la réouverture de la saisie du mois dans la même transaction (il touche le bulletin par la reprise des congés). Dès qu'un compte de congés existe, l'unité, la période de référence et les jours décomptés ne se modifient plus : le journal est tenu avec eux (refus, dans la même transaction que l'écriture). Sur PostgreSQL, cette écriture et toute écriture d'un compte de congés (saisie, décision, clôture) prennent le même verrou consultatif de transaction (`verrouiller_nature`, nature `compte_conges`) : la décision « un compte existe-t-il ? » ne croise pas la création concurrente d'un premier compte.
- La démonstration garde ses données DSN en fichiers ; le dépôt en mémoire garde aussi, désormais, l'identité saisie (mémoire du processus).

### DPAE d'essai (écran 10)
- Route `GET /dossiers/{d}/salaries/{s}/dpae` et fichier `…/dpae/fichier`, action `PreparerDpae` (sensible, journalisée, réservée au cabinet : le fichier porte le NIR). Essai seulement : `paie-dpae` n'a pas de variante réelle, aucun paramètre ne change rien, aucune route d'écriture. Fichier `no-store`, nom `DPAE-ESSAI-<SIRET>-<date de constitution AAAAMMJJ>.dsn` (ni nom, ni NIR, ni date d'embauche), empreinte affichée.
- Date et heure de la déclaration : l'instant de l'horloge de la bordure, en **heure légale de la France métropolitaine** (UTC+1, UTC+2 du dernier dimanche de mars au dernier dimanche d'octobre à 1 h UTC, directive 2000/84/CE, art. 2 et 3). Un établissement hors métropole est refusé.
- Le délai légal est lu au référentiel à l'instant de la déclaration ; une DPAE tardive ou prématurée est refusée et l'écran le dit.
- Le code `99` (aucun dispositif) de la DSN mensuelle n'est pas admis en nature 10 (`S21.G00.40.008/CCH-17`) : la rubrique, facultative, est omise.
- Rappel permanent : le service DPAE en DSN n'ouvre qu'à la fin du premier semestre 2027 (fiche n° 3300 de net-entreprises) ; d'ici là, la DPAE se fait à la main. Écart affiché : mentions du R. 1221-1, 1° absentes du format (question juridique ouverte).

## Conséquences
- Parcours complet sans la démonstration, en mémoire et sur PostgreSQL : saisie, calcul, DSN d'essai sans anomalie bloquante, DPAE d'essai (DSN-Val 2027.1.0.6 : 0 anomalie sur les deux fichiers d'une recette manuelle, hors CI).
- Non couvert : médecine du travail interne (second contact), établissements hors métropole, prélèvement des organismes (BIC, IBAN), adresse du salarié à l'étranger, date de versement par salarié (une date par dossier, à mettre à jour chaque mois).
