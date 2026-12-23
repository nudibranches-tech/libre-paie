# Décisions d'architecture (ADR)

| N° | Titre | Statut |
|---|---|---|
| [0001](ADR-0001-licence.md) | Licence AGPL-3.0 et licence commerciale, avec une CLA | Remplacée par [ADR-0013](ADR-0013-licence-busl.md) |
| [0002](ADR-0002-langue.md) | Tout le projet en français | Acceptée |
| [0003](ADR-0003-regles-catala.md) | Règles en Catala, compilées par notre backend Catala → Rust | Acceptée |
| [0004](ADR-0004-perimetre-janvier-2027.md) | Périmètre et calendrier de janvier 2027 | Proposée : attend les informations sur le client pilote |
| [0005](ADR-0005-architecture.md) | Monolithe modulaire : un binaire, PostgreSQL, RLS | Acceptée |
| [0006](ADR-0006-ia-locale.md) | IA locale, jamais dans le calcul | Acceptée |
| [0007](ADR-0007-referentiel-bitemporel.md) | Paramètres réglementaires bitemporels et sourcés | Acceptée |
| [0008](ADR-0008-montant-et-types-geles.md) | `Montant` en centimes entiers et types de base gelés | Acceptée |
| [0009](ADR-0009-format-referentiel.md) | Format du référentiel de paramètres (contrat gelé, révision 2) | Acceptée |
| [0010](ADR-0010-dsn-catalogue-et-correspondance.md) | DSN : catalogue de la norme et table de correspondance en données | Proposée |
| [0011](ADR-0011-fonctions-ia-internes.md) | Fonctions IA internes : port `LlmBackend`, propositions, barrière mécanique | Proposée ; modèles, propositions et ordre de livraison tranchés |
| [0012](ADR-0012-serveur-mcp.md) | Serveur MCP de libre-paie | Reportée |
| [0013](ADR-0013-licence-busl.md) | Licence BUSL 1.1, bascule en AGPL-3.0, CLA | Acceptée |
| [0014](ADR-0014-authentification-oidc.md) | Authentification OIDC, sessions côté serveur, autorisations par l'annuaire | Proposée |
| [0015](ADR-0015-stockage-postgresql.md) | Stockage PostgreSQL multi-tenant : rôles, contexte, enveloppe, registre, tests jetables | Acceptée |
| [0016](ADR-0016-liste-blanche-postgresql-gere.md) | Liste blanche du rôle d'exécution compatible avec un PostgreSQL géré | Acceptée |
| [0017](ADR-0017-dsn-essai-et-conges-dans-le-serveur.md) | DSN d'essai et congés dans le serveur : essai forcé, rôles du workflow, échec fermé du bulletin | Proposée |
| [0018](ADR-0018-serveur-sur-stockage-et-saisie.md) | Serveur branché sur le stockage PostgreSQL, saisie et chiffrement des données de paie | Acceptée |
| [0019](ADR-0019-dpae-signalement-dsn.md) | DPAE produite comme signalement DSN de nature 10, en essai seulement | Proposée |
| [0020](ADR-0020-conges-bulletin-cloture.md) | Congés dans le bulletin, clôture mensuelle et congés d'ancienneté Syntec | Proposée |
| [0021](ADR-0021-regle-prouvee.md) | Ce qu'est une règle prouvée : énoncé borné, source primaire, arrondi hors preuve, validation du référentiel | Acceptée |
| [0022](ADR-0022-saisie-declarative-et-dpae-dans-le-serveur.md) | Données déclaratives et congés saisis à l'écran, DPAE d'essai dans le serveur | Proposée |
| [0024](ADR-0024-dsn-protection-sociale-complementaire.md) | DSN de la protection sociale complémentaire (adhésion, affiliation, base 31, cotisation 059) et du forfait social (CTP 479) | Proposée |
