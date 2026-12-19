# Plan d'implémentation : serveur MCP

> **Reportée : pas de serveur MCP pour l'instant.** Ce document reste une référence de conception. Rien n'en est planifié ni livré.

**Spec** : `specs/003-serveur-mcp/spec.md`

## Résumé

Un crate pur `paie-mcp` (protocole, catalogue, minimisation) et son câblage dans le binaire (`/mcp`, OAuth, rôle `lp_mcp`, journal). Implémentation native : le SDK officiel `rmcp` est refusé par `cargo deny` à cause d'`async-trait` (ADR-0012 §10). Cette étape ne contient que des documents.

## Prérequis

| Prérequis | État |
|---|---|
| Stockage, RLS, rôles | en cours |
| Authentification OIDC de l'interface | non commencée ; le fournisseur n'est pas choisi |
| Rôles sur le PostgreSQL de la plateforme d'hébergement | à obtenir ; conditionne `lp_mcp` |
| Propositions (`specs/002-ia-assistant`, lot 2) | conception |
| Bulletins scellés dans le registre, justification du moteur | moteur livré ; persistance à venir |

## Contexte technique

- **Langage** : Rust, `forbid(unsafe_code)`, `async fn` natives.
- **Dépendances prévues**, à passer par `cargo deny` : `serde`, `serde_json`, `schemars`, `axum` (déjà dans le binaire). Validation des JWT : crate à choisir avec l'authentification OIDC, sur ring. Aucun SDK MCP.
- **Tests** : unitaires du répartiteur, `sec_mcp_*`, `tenant_mcp_*` sur une vraie base (infrastructure de test), conformité au schéma de la révision (fixture datée, licence à vérifier avant copie), cible `fuzz_mcp_requete`. Le client de test est un script JSON-RPC : **aucune IA en test**.

## ADR et sources

| Référence | Usage |
|---|---|
| ADR-0012 | toutes les décisions de ce plan |
| ADR-0011 | `Proposition`, origine `client_mcp`, validation humaine |
| ADR-0005 et stockage | RLS forcée, contexte par transaction, rôles à liste blanche, registre |
| ADR-0007 | statut `validee` ou `non_validee` renvoyé tel quel |
| ADR-0002 | noms et descriptions d'outils en français |
| Spécification MCP 2026-07-28 | transport, autorisation, outils, ressources, prompts, sécurité |
| RFC 9728, 8707, 9068, 9207 ; OAuth 2.1 (brouillon 13) | métadonnées de ressource, audience, jeton JWT, émetteur |
| Règlement (UE) 2016/679, art. 5, 9, 28, 32 | minimisation, santé, sous-traitance, sécurité |

## Vérification de la constitution

| Principe | Résultat | Justification |
|---|---|---|
| I. Conformité prouvée | Conforme | Aucune règle de paie. Les outils renvoient la justification déjà sourcée par le moteur, avec le statut des paramètres. |
| II. Honnêteté | Conforme, à tenir | Un bulletin non émissible est renvoyé comme tel. Le risque résiduel (ce que fait le client IA) est écrit dans l'ADR. |
| III. L'IA propose, l'humain dispose | Conforme par construction | Catalogue fermé, `paie-mcp` sans dépendance vers le moteur, rôle `lp_mcp` sans droit d'écriture métier, propositions validées dans l'interface. |
| IV. Multi-tenant et vie privée | Conforme, preuve à l'implémentation | RLS, activation par dossier, tests `tenant_mcp_*` avec contrôle positif, minimisation par défaut. |
| V. Souverain et local | **À confirmer avant toute réouverture** | libre-paie n'appelle aucun service d'IA : le principe est tenu à la lettre. Mais MCP permet à un utilisateur d'envoyer des données de paie à une IA externe de son choix. C'est un export décidé par le responsable de traitement, désactivé par défaut, avec avertissement et un mode restreint aux clients hébergés sur la plateforme. **Décision : pas de MCP pour l'instant.** |
| VI. Traçabilité | Conforme | ADR-0012, spec, PR, revue indépendante. Revue juridique : les outils ne touchent ni règle, ni paramètre, ni calcul, ni format ; le texte d'avertissement RGPD et la fiche AI Act sont à faire relire. |
| VII. Contrats gelés et paramètres datés | Conforme | `paie-types` inchangé. Les limites de débit sont de la configuration, pas des paramètres réglementaires. |
| VIII. Simplicité et exploitabilité | Conforme, avec deux écarts justifiés | Sans état, sans flux, sans modèle, dans le binaire existant. Échec fermé partout : désactivé par défaut, rubrique non classée masquée. |

## Complexité (écarts justifiés)

| Écart | Pourquoi | Alternative écartée |
|---|---|---|
| Nouveau crate `paie-mcp` | Protocole pur, fuzzable, et dont l'absence de dépendance vers le moteur est contrôlée par la CI. | Un module du binaire : pas de frontière vérifiable. |
| Implémentation native du protocole | `rmcp` est refusé par `cargo deny` ; les autres SDK aussi. La révision sans état tient en huit méthodes. | Une exception dans `deny.toml` : contraire à la règle du projet ; à la main du CTO. |
| Rôle PostgreSQL `lp_mcp` | La base refuse ce que le code ne doit pas faire, même en cas de défaut. | Réutiliser `lp_execution` : un défaut d'outil pourrait écrire partout où l'application écrit. |

## Architecture

```mermaid
flowchart LR
  C[Client IA] -->|POST /mcp + jeton| A[axum : Origin, tailles, débit]
  A --> J[Validation du jeton<br/>signature, aud, exp, portées]
  J --> R[paie-mcp : répartiteur<br/>catalogue fermé]
  R --> O[Port LectureMcp / PropositionsMcp]
  O -->|rôle lp_mcp, RLS, mcp_actif| DB[(PostgreSQL)]
  O --> MIN[Minimisation]
  MIN --> C
  R --> JN[Journal d'appel]
  JN --> DB
```

`paie-mcp` ne connaît que deux ports étroits : lecture et création de proposition. Il ne peut pas nommer une fonction du moteur, de la DSN ou du référentiel en écriture.

## Lots

- **Lot 1** : `paie-mcp` (protocole, `server/discover`, catalogue vide), parseur fuzzé, conformité au schéma.
- **Lot 2** : OAuth (après l'authentification OIDC), métadonnées de ressource, connexion et activation MCP, rôle `lp_mcp`, journal, limites. Maquettes des écrans d'activation et de journal.
- **Lot 3** : outils de lecture, minimisation, ressources, prompts.
- **Lot 4** : outils de proposition (après le lot 2 de `specs/002-ia-assistant`).
- **Lot 5** : essai avec de vrais clients sur l'environnement de recette, données synthétiques seulement.

## Points ouverts techniques

- Le fournisseur d'identité retenu sait-il émettre un jeton à audience restreinte portant le dossier choisi au consentement, et accepter les documents de métadonnées d'identifiant client ? Sinon : liaison côté serveur par la connexion MCP, et clients pré-enregistrés.
- Les agents de la plateforme d'hébergement peuvent-ils appeler un serveur MCP tiers ?
- Les clients visés par le pilote parlent-ils la révision 2026-07-28 ? Sinon, servir aussi 2025-11-25 rouvre la question des sessions.
- Lier le jeton à une clé du client (DPoP) : à étudier avec l'authentification OIDC.
