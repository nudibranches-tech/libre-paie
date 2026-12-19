# ADR-0005 : monolithe modulaire, un binaire, PostgreSQL et RLS

- Statut : acceptée

## Décision
- Un seul binaire `libre-paie` (serveur axum, CLI, worker de calcul) et un seul PostgreSQL. Interface rendue côté serveur (axum, Maud, htmx vendoré).
- Hiérarchie des tenants : cabinet → dossier employeur (SIREN) → établissement (SIRET) → salarié. La frontière d'isolation est le **dossier employeur**. Un cabinet agit sur un dossier par mandat.
- RLS forcée sur toutes les tables métier. Une clé de chiffrement par dossier, en enveloppe. L'effacement RGPD se fait en détruisant la clé.
- Un registre append-only, chaîné par empreintes, conserve les bulletins calculés et les déclarations émises. Chaque bulletin enregistre la version du moteur, la version du référentiel et l'empreinte de ses entrées, ce qui permet de le rejouer.
- Workspace cargo de départ, qu'on ne découpe pas davantage sans raison :
  - `paie-types` : contrat gelé ;
  - `paie-referentiel` ;
  - `paie-regles` (avec `paie-regles-sys` en mode C) ;
  - `paie-moteur` : pipeline pur ;
  - `paie-bulletin` ;
  - `paie-dsn` : génération et validateur natif ;
  - `paie-conges` ;
  - `paie-stockage` ;
  - `paie-ia` ;
  - `libre-paie` : le binaire.

  `catala-rust/` est à part.

## Exigences envers la plateforme d'hébergement
L'archivage légal (5 ans pour les déclarations, 50 ans pour les bulletins) exige de la plateforme d'hébergement un stockage objet **immuable** : versioning, object lock avec rétention par défaut, rétention longue des sauvegardes, et un KMS pour la clé maîtresse. Tant que ces garanties ne sont pas fournies et prouvées, l'archivage légal n'est **pas** couvert, et l'immuabilité repose sur le seul registre chaîné de l'application.
