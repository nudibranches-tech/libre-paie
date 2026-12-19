# ADR-0012 : serveur MCP de libre-paie

- Statut : **reportée**. Pas de serveur MCP pour l'instant. La conception est gardée comme référence ; le serveur MCP est retiré du plan de livraison. Aucun code n'existe.
- Motif : avec MCP, les données d'un dossier partent vers l'IA du client, ce qui s'accorde mal avec « IA locale uniquement ». Rouvrir cette ADR demande une nouvelle décision.
- Spécification : `specs/003-serveur-mcp/`. Menaces : `docs/securite/ia-mcp-menaces.md`.
- Dépend de : [ADR-0005](ADR-0005-architecture.md) (RLS, mandats), [ADR-0011](ADR-0011-fonctions-ia-internes.md) (propositions), l'authentification OIDC de l'interface (fournisseur d'identité, à venir) et le stockage PostgreSQL (à venir).

## Contexte

Des cabinets et des employeurs utilisent déjà des clients IA : Claude, des agents internes, des agents de leur plateforme d'hébergement, des modèles locaux. Le Model Context Protocol (MCP) est le protocole par lequel ces clients lisent des données et appellent des outils. Exposer libre-paie par MCP permet à l'IA **du client** d'expliquer un bulletin ou de préparer des variables, sans que libre-paie n'appelle lui-même un service d'IA.

Deux faits cadrent la décision :

1. **Le client IA appartient au client.** Ce qu'un outil renvoie part chez ce client et chez son fournisseur de modèle, que libre-paie ne maîtrise pas. C'est une sortie de données décidée par le responsable de traitement.
2. **Tout texte renvoyé à un modèle peut porter une instruction.** Un nom de salarié, un libellé libre ou un message d'organisme sont des vecteurs d'injection.

La révision de MCP visée est **2026-07-28** (la dernière publiée au 2026-12-19). Elle est sans état : plus de poignée de main `initialize`, plus de session `Mcp-Session-Id`, plus de flux GET. Chaque requête porte sa version et ses capacités, et le serveur expose `server/discover`.

## Décision

### 1. Place dans l'architecture

- Le serveur MCP vit dans le binaire `libre-paie` (ADR-0005), sur le chemin `/mcp`, derrière la même terminaison TLS. Ce n'est pas un service séparé.
- Un crate **`paie-mcp`** (pur, sans E/S) porte le protocole (JSON-RPC, types, répartiteur), le catalogue fermé des outils, des ressources et des prompts, et les fonctions de minimisation. Il a un point d'entrée de fuzzing : c'est un parseur d'entrées non fiables. Le binaire lui branche axum, l'authentification et le stockage.
- **Les outils MCP n'appellent aucun modèle.** Leurs réponses sont déterministes : la justification du moteur, le référentiel, les compteurs. La rédaction est l'affaire du modèle du client. On évite ainsi le coût, la chaîne de deux modèles et un relais d'injection.

### 2. Transport

- **HTTP « streamable », révision 2026-07-28, sans état, et rien d'autre.** Un seul point d'accès, en `POST`. `GET` et `DELETE` répondent 405. Un en-tête `Mcp-Session-Id` est ignoré. Les révisions à session (2025-11-25 et antérieures) et l'ancien transport HTTP+SSE ne sont pas servis : une version non prise en charge reçoit `UnsupportedProtocolVersionError`.
- Les en-têtes `MCP-Protocol-Version`, `Mcp-Method` et `Mcp-Name` sont exigés et comparés au corps. Un écart donne 400 et l'erreur `-32020`.
- L'en-tête `Origin` est validé sur chaque requête (liste fermée) ; une origine invalide donne 403. Aucune authentification par cookie sur `/mcp` : un navigateur ne peut pas y rejouer la session de l'interface.
- Réponses en JSON simple. Pas de flux SSE, pas de `subscriptions/listen`, pas de tâches, pas d'élicitation, pas d'extension dans la première version.
- **Pas de transport stdio.** Il prendrait ses identifiants dans l'environnement et contournerait OAuth.
- TLS obligatoire (`rustls` + ring). Tailles bornées : corps de requête, profondeur JSON, taille de réponse, pagination.

### 3. Authentification et autorisation

```mermaid
sequenceDiagram
    participant C as Client IA
    participant M as libre-paie /mcp
    participant I as Fournisseur d'identité (celui de l'interface)
    participant B as PostgreSQL (RLS)
    C->>M: POST sans jeton
    M-->>C: 401, WWW-Authenticate (resource_metadata, scope)
    C->>I: code + PKCE, resource = URI de /mcp
    Note over I: l'utilisateur s'authentifie et consent
    I-->>C: jeton d'accès (aud = /mcp, portées, cabinet, dossier, rôle)
    C->>M: tools/call + jeton
    M->>M: signature, émetteur, audience, expiration, portée, connexion MCP
    M->>B: transaction : lp.utilisateur_id, lp.dossier_id, rôle lp_mcp
    B-->>M: lignes visibles selon mandat ET activation MCP du dossier
    M-->>C: résultat minimisé
    M->>B: journal de l'appel
```

- Le serveur MCP est un **serveur de ressources OAuth 2.1**. Il publie ses métadonnées de ressource protégée (RFC 9728). Le serveur d'autorisation est **le fournisseur d'identité de l'interface** (authentification OIDC, à venir) : libre-paie n'émet aucun jeton.
- Le jeton d'accès est un JWT signé par ce fournisseur. Il porte :
  - `aud` : l'URI canonique du serveur MCP (RFC 8707). Un jeton émis pour l'interface, ou pour tout autre service, est refusé. Réciproquement, l'interface refuse un jeton MCP ;
  - `sub`, `client_id`, `exp` (durée courte) ;
  - `scope` : `paie:lecture`, `conges:lecture`, `referentiel:lecture`, `paie:proposer`, `conges:proposer` ;
  - le **cabinet**, le **dossier** (un seul par jeton) et le **rôle**.
- **Les revendications ne font que restreindre.** Le droit effectif est l'intersection de quatre conditions, évaluées à chaque appel : le jeton ; l'appartenance et le mandat en base (`paie.dossier_courant()`, heure de la base) ; l'activation MCP du dossier ; la connexion MCP enregistrée pour cet utilisateur et ce client. Un mandat révoqué coupe l'accès même si le jeton est encore valide.
- **La portée par dossier est appliquée par la RLS**, pas par le serveur MCP seul. Le contexte de transaction vient du jeton vérifié, jamais d'un argument d'outil. Un argument `dossier` différent du dossier du jeton est refusé, journalisé, et la réponse est la même que pour un dossier inexistant.
- **Rôle PostgreSQL dédié `lp_mcp`**, distinct de `lp_execution`, à liste blanche fermée et vérifiée au démarrage, comme `verifier_role_execution` :
  - `SELECT` sur les vues de lecture ; `INSERT` sur `proposition` et sur le journal MCP ; rien d'autre ;
  - aucun droit sur les colonnes NIR et IBAN, sur les clés, sur les surcharges de paramètres, sur l'écriture du registre ;
  - ses politiques RLS ajoutent la condition `paie.mcp_actif(dossier)`.

  Un défaut dans un gestionnaire d'outil ne peut donc ni calculer, ni émettre, ni modifier un paramètre : la base le refuse. Ce point exige que le PostgreSQL de la plateforme d'hébergement permette de créer ces rôles sans privilège superflu.
- **Pas de transfert de jeton.** Le jeton du client n'est transmis à aucun service aval : ni à la base, ni à la passerelle LLM, ni à la plateforme d'hébergement. Le serveur n'accepte aucun autre jeton que ceux émis pour lui.
- **Enregistrement des clients** : document de métadonnées d'identifiant client (CIMD) ou pré-enregistrement. L'enregistrement dynamique (RFC 7591), déprécié par la révision, est **désactivé**. Chaque cabinet tient une liste blanche des clients admis (par domaine). Seul le flux à code d'autorisation avec PKCE est admis : pas de `client_credentials`, donc chaque appel se rattache à une personne.
- Rôles admis dans la première version : gestionnaires du cabinet et de l'employeur. Le rôle `salarie` n'ouvre aucun accès (comme dans le stockage) : un accès du salarié à ses propres données demande une politique RLS par salarié, hors périmètre.
- Si le fournisseur d'identité retenu ne sait pas placer le dossier dans le jeton, le dossier est lié côté serveur par la connexion MCP (`sub`, `client_id`, dossier, portées, échéance). La connexion MCP existe dans les deux cas : elle porte le consentement, la révocation et l'audit.

### 4. Outils

Les noms et les descriptions sont en français (ADR-0002). Les descriptions sont des **constantes de compilation** : elles ne contiennent jamais de donnée d'un tenant, et `tools/list` est identique pour tous, dans un ordre fixe. Chaque outil a un `inputSchema` strict (`additionalProperties: false`) et un `outputSchema`.

**Lecture** (`readOnlyHint: true`, `openWorldHint: false`) :

| Outil | Portée | Renvoie |
|---|---|---|
| `bulletin_lister` | `paie:lecture` | les bulletins scellés d'une période : identifiant, référence du salarié, émissibilité |
| `bulletin_expliquer_ligne` | `paie:lecture` | une ligne d'un bulletin scellé : libellé, base, taux, montants **du moteur**, règle Catala (fichier, ligne, article), paramètres utilisés (identifiant de valeur, source, statut), arrondi nommé |
| `anomalies_lister` | `paie:lecture` | les anomalies des contrôles déterministes : validateur DSN natif, retours CRM et BAN, alertes avant clôture. Ce sont des anomalies de **données**, jamais de personnes |
| `referentiel_interroger` | `referentiel:lecture` | un paramètre à une date d'effet et de connaissance : valeur, source, statut `validee` ou `non_validee` |
| `conges_compteur` | `conges:lecture` | les soldes et le journal des mouvements d'un salarié |
| `regle_citer` | `referentiel:lecture` | le texte d'une règle Catala et de l'article cité |
| `proposition_consulter` | `paie:proposer` ou `conges:proposer` | l'état d'une proposition créée par cette connexion |

**Proposition** (`readOnlyHint: false`, `destructiveHint: false`, clé d'idempotence obligatoire) : ces outils créent une `Proposition` d'origine `client_mcp` (ADR-0011) à valider dans l'interface. Ils ne l'appliquent **jamais**. Ils renvoient l'identifiant, l'état `proposee` et l'adresse de l'écran de validation.

| Outil | Portée | Crée |
|---|---|---|
| `variables_proposer` | `paie:proposer` | des variables du mois choisies dans une liste fermée : absences, heures supplémentaires, congés pris. **Quantités et dates seulement, jamais de montant** (ADR-0011) |
| `retour_crm_proposer_reponse` | `paie:proposer` | une correction en réponse à une anomalie CRM : rubrique, valeur (code, date ou quantité, jamais un montant), motif. La déclaration rectificative reste produite par le code et émise par un humain |
| `conges_proposer_demande` | `conges:proposer` | un brouillon de demande de congés, placé **avant** la première étape du circuit (manager, puis gestionnaire) et à confirmer dans l'interface |

Une proposition venue d'un client MCP est une **saisie non fiable** : validation par le code, puis par un humain, champ par champ, sans validation en masse, avec l'origine (« proposé par le client IA … ») affichée.

**Interdits** : aucun outil ne calcule ni ne recalcule un bulletin, n'émet un bulletin, ne produit, ne dépose ni ne transmet une DSN, ne modifie un paramètre ou une surcharge, ne valide une proposition, n'exporte en masse, ne classe ni ne compare des salariés. Trois garanties :

1. le catalogue est une énumération fermée, et un test compare `tools/list` à la liste attendue ;
2. `paie-mcp` ne dépend ni de `paie-moteur`, ni de `paie-dsn`, ni de `paie-regles` (contrôle `barriere-ia`) ;
3. le rôle `lp_mcp` n'a pas les droits.

### 5. Ressources

| URI | Contenu | Cache |
|---|---|---|
| `libre-paie://dossier/{dossier}/bulletin/{id}` | le bulletin scellé, en JSON minimisé. Jamais le PDF, qui porte le NIR | `private` |
| `libre-paie://dossier/{dossier}/bulletin/{id}/justification` | la justification ligne par ligne | `private` |
| `libre-paie://regles/{fichier}` | la source Catala (publique, source disponible) | `public` |
| `libre-paie://sources/{id}` | un texte de loi capturé sous licence ouverte vérifiée (DILA : LEGI, KALI). Ni le BOSS (licence de réutilisation non vérifiée), ni le cahier technique DSN (licence non établie) | `public` |
| `libre-paie://referentiel/{parametre}` | l'historique bitemporel d'un paramètre | `public` |

Les ressources d'un dossier suivent les mêmes contrôles que les outils. Pas d'abonnement.

### 6. Prompts

Des gabarits statiques et versionnés, choisis par l'utilisateur : `expliquer_un_bulletin`, `preparer_les_variables_du_mois`, `traiter_un_retour_dsn`, `verifier_avant_cloture`. Chacun rappelle au modèle du client : citer la source renvoyée par l'outil, ne rien calculer, ne rien tenir pour appliqué tant que l'interface n'a pas validé. Aucune donnée de tenant n'y est insérée.

### 7. Minimisation

- **NIR et IBAN : jamais**, sans option. Aucun outil, aucune ressource ne les renvoie, et le rôle `lp_mcp` ne peut pas les lire.
- **Identité** : par défaut, une référence opaque et stable par connexion, avec le matricule interne. Les noms et prénoms sont une option de l'activation.
- **Données de santé et motifs d'absence sensibles** (maladie, accident du travail, maladie professionnelle, maternité, temps partiel thérapeutique, invalidité) : masqués par défaut. La ligne est renvoyée avec un libellé générique et sans article. La classification « sensible » est un attribut du catalogue des rubriques ; **une rubrique non classée est masquée**. Les montants restent visibles : la présence d'une ligne masquée est en soi une information (risque résiduel M8).
- **Texte libre** d'un tenant (libellés, commentaires, messages d'organismes) : exclu par défaut. Quand il est utile, il est renvoyé dans un champ typé `texte_non_fiable`, nettoyé (caractères de contrôle, bidirectionnels et de largeur nulle, liens et images, longueur) et jamais mêlé à un champ de structure.
- Les réponses ne contiennent aucune adresse, sauf celle de l'écran de validation, d'origine fixe.

### 8. Activation dossier par dossier

- MCP est **désactivé par défaut**, à trois niveaux : l'instance, le cabinet, le dossier. Chaque dossier s'active séparément.
- L'activation est un acte tracé dans le registre : qui, quand, quelles options (noms visibles, santé visible, portées de proposition), quelle version du texte d'avertissement.
- L'avertissement affiché dit, en substance : *le client IA que vous connectez est le vôtre. Les données renvoyées quittent libre-paie pour ce client et pour son fournisseur de modèle, éventuellement hors de l'Union européenne. Vous en êtes responsable au titre du RGPD : registre des traitements, contrat avec ce fournisseur, information des salariés. La garantie « IA locale » de libre-paie ne couvre pas ce client.* Le texte définitif serait à relire par un juriste.
- Un mode restreint, au niveau du cabinet, n'admet que des clients hébergés sur la plateforme (agents de la plateforme d'hébergement sur un modèle qu'elle sert, modèle local).
- La désactivation prend effet à l'appel suivant, puisque la RLS porte la condition.

### 9. Journal d'audit et limites

- **Chaque appel** est journalisé, refus compris, dans un journal append-only sous RLS : heure de la base, utilisateur, client (identifiant vérifié, nom déclaré), connexion, dossier, méthode, outil ou ressource, empreinte des arguments, classes de données renvoyées, nombre d'enregistrements, issue, durée, identifiant de corrélation. **Jamais le contenu.**
- La création d'une proposition entre en plus dans le registre chaîné.
- Le responsable du dossier consulte ce journal dans l'interface.
- La durée de conservation du journal n'est pas tranchée.
- **Limites de débit** par connexion, par dossier, par cabinet et par classe d'outil ; plafond de propositions en attente par dossier ; plafond de volume lu par jour. Dépassement : 429 avec `Retry-After`. Les valeurs sont de la configuration, à calibrer.

### 10. Implémentation Rust : état des crates (relevé du 2026-12-19, `cargo deny` avec le `deny.toml` du dépôt)

| Crate | Version | Licence | Résultat |
|---|---|---|---|
| `rmcp` (SDK officiel) | 3.16.0 | Apache-2.0 | Sert la révision 2026-07-28 sans état, s'intègre à axum (service Tower). Licences et avis : conformes. **Refusé par `bans` : dépend d'`async-trait`**, interdit par `deny.toml`. Sans les fonctions clientes, ni OpenSSL ni aws-lc. |
| `rust-mcp-sdk` | 2.1.2 | MIT | Refusé : `async-trait`, `aws-lc-sys`, et une licence hors liste (fonctions par défaut). |
| `pmcp` | 2.27.0 | MIT | Refusé : `async-trait`, et un avis sur `chrono`. |
| `turbomcp` | 3.7.3 | MIT | Refusé : avis sur `chrono` (fonctions par défaut). |
| `rust-mcp-schema` | 2.0.0 | MIT | Types seuls, 13 paquets : licences et avis conformes, aucune interdiction. Prise en charge de 2026-07-28 **non vérifiée**. |

**Décision : implémentation native dans `paie-mcp`**, sur axum, `serde` et `schemars`.

- La règle du projet est claire : une interdiction de `cargo deny` fait choisir une autre dépendance, on ne modifie pas `deny.toml`.
- La révision sans état réduit le protocole à un `POST` JSON-RPC et à huit méthodes : `server/discover`, `tools/list`, `tools/call`, `resources/list`, `resources/templates/list`, `resources/read`, `prompts/list`, `prompts/get`.
- Nous gardons la main sur toute la surface d'attaque.

La conformité se prouve contre le schéma JSON officiel de la révision, capturé en fixture datée (licence à vérifier avant copie), et par des échanges enregistrés. Le choix se rouvre si le SDK abandonne `async-trait`, ou si le CTO accorde une exception nommée.

La validation des JWT et le client OIDC relèvent de l'authentification OIDC, à venir. Le crate retenu devra passer `cargo deny` (ring, pas d'aws-lc).

## Conséquences

- libre-paie devient utilisable par les agents des clients sans appeler lui-même un service d'IA.
- Le serveur ne sert pas les clients restés aux révisions à session : c'est un choix de surface réduite, à revoir selon les clients réels du pilote.
- La valeur dépend de la qualité des justifications du moteur : un outil ne renvoie que ce que le moteur a scellé.
- Nouveau rôle de base, nouvelles tables (`connexion_mcp`, `activation_mcp`, journal), nouveaux écrans (activation, validation, journal), qui passent par des maquettes validées.

## Questions à reprendre si l'ADR est rouverte

- Compatibilité avec le principe V de la constitution, ou restriction aux clients hébergés sur la plateforme.
- Qui peut activer MCP sur un dossier : l'employeur seul, ou le cabinet sous mandat ?
- Implémentation native ou exception pour `rmcp`.
- Accès des salariés à leurs propres données.
- Clients visés, et donc révisions du protocole à servir.
- Durée de conservation du journal d'appels.

## Risque résiduel assumé

libre-paie ne maîtrise pas ce que le client IA fait des données reçues, ni ses autres outils. Un client qui combine nos données, un contenu piégé et un outil d'envoi peut exfiltrer. Nos parades : l'activation explicite, la minimisation, l'absence d'outil à effet, le journal. Elles réduisent ce risque et ne le suppriment pas.

## Sources

- Spécification MCP, révision 2026-07-28 (modelcontextprotocol.io, lue le 2026-12-19) : changements clés, autorisation, transport HTTP « streamable », outils, bonnes pratiques de sécurité (confused deputy, token passthrough, détournement de poignée d'état, minimisation des portées).
- RFC 9728, RFC 8707, RFC 9068, RFC 9207 ; brouillon OAuth 2.1 (`draft-ietf-oauth-v2-1-13`).
- crates.io et `cargo deny check`, relevés le 2026-12-19.
