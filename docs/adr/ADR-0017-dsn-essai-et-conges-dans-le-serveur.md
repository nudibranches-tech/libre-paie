# ADR-0017 : DSN d'essai et congés dans le serveur

- Statut : proposée (2026-12-20) ; « Bulletin, échec fermé » remplacé pour les congés payés du cas couvert par l'ADR-0020.
- Contexte : `paie-dsn` génère et valide une DSN mensuelle, `paie-conges` tient des compteurs et
  une machine à états de demande, mais aucun écran ne les montre. Il faut les rendre utilisables
  pour un test de bout en bout, sans ouvrir de voie vers un envoi réel ni vers une règle de droit
  devinée. Spécification : `specs/005-dsn-essai-et-conges/`.

## Décision

### DSN : essai seulement, rien n'est transmis
- Le serveur assemble l'entrée du générateur (`serveur/dsn.rs`) : données déclaratives saisies du
  dossier (`Depot::parametres_dsn` : émetteur, organismes, NIR, contrat au sens DSN) et bulletins
  **scellés** du calculateur. Il ajoute seulement le mois, la date de constitution et l'instant de
  connaissance (horloge de la bordure).
- `demande_envoi_reel` est **forcé à faux** dans le code ; le type des données déclaratives n'a
  pas de champ qui le porte ; aucune route ni aucun formulaire ne le demande ; un résultat qui ne
  serait pas un essai est refusé (défense en profondeur, branche aujourd'hui inatteignable).
- Aucun client de dépôt : le dépôt reste une action humaine (`docs/dsn/depot.md`).
- La DSN est **régénérée à chaque consultation** (le générateur est pur), et le téléchargement
  renvoie les octets exacts produits, avec leur empreinte affichée. Rien n'est conservé : le
  registre des fichiers déposés viendra avec le dépôt réel (hors de ce lot).
- Une DSN par établissement : le générateur refuse les établissements mêlés.
- Le générateur ne nomme jamais un salarié (seulement son rang) ; le serveur, qui connaît l'ordre
  des paies, affiche le nom.
- Rôles : responsable et gestionnaire du cabinet seulement (le fichier contient les NIR) ; action
  journalisée.

### Congés : la bordure appelle `paie-conges`, rien n'est recodé
- `serveur/conges.rs` est le seul module du serveur qui appelle `paie-conges` : décompte, solde,
  transitions, prises, annulations et acquisitions viennent de la crate ; le serveur ne fait que
  lire, appeler, enregistrer et afficher.
- **Correspondance des rôles** avec la machine à états (salarié, manager, gestionnaire) :
  l'**employeur** du dossier et le **manager** de l'équipe décident au premier niveau (rôle
  `Manager` de la machine) ; le **gestionnaire** au second ; le salarié, ou le gestionnaire pour
  son compte, saisit ; le salarié ou le gestionnaire annule. L'employeur fixe les congés
  (C. trav. L. 3141-16) : il est le premier décideur naturel quand il n'y a pas de manager.
- **Compte versionné** : journal et demandes d'un salarié forment un compte, écrit par
  comparaison de version ; une écriture concurrente est refusée et ne change rien.
- **Calendrier des jours fériés chômés** : une donnée du dossier, déclarée par année civile. Une
  demande qui touche une année sans calendrier est refusée (un férié inconnu fausserait le
  décompte).
- **Compteur incomplet** : une acquisition refusée par `paie-conges` (congés d'ancienneté Syntec
  dus, paramètre absent) est consignée sur le compte ; aucun congé payé ne peut alors être
  demandé ni validé.
- **Bulletin, échec fermé** : un congé validé dont la période touche la période de paie n'est pas
  repris par le bulletin (le moteur ne lit qu'un lot et le serveur ne tient pas les rémunérations
  de la période de référence). Le calcul du salarié est **refusé** à l'étape « congés » ; la DSN de
  l'établissement aussi.
- **Démonstration** : l'utilisateur local est aussi employeur fictif de chaque dossier, pour
  parcourir seul les deux niveaux de décision. Un annuaire réel sépare ces rôles.

## Conséquences
- `paie-conges` est exercé par le serveur (tests `conges_*`), mais pas par le bulletin.
- L'implémentation PostgreSQL du trait `Depot` doit porter quatre méthodes de plus
  (`parametres_dsn`, `parametrage_conges`, `compte_conges`, `enregistrer_compte_conges`), avec leurs
  tests `tenant_*` ; jusque-là, ces données ne vivent qu'en mémoire (démonstration).
- Les acquisitions mensuelles ne sont déclenchées par aucun écran : la démonstration les inscrit au
  chargement. La clôture mensuelle des congés reste à faire.
