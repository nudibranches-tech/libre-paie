# ADR-0014 : authentification OIDC, sessions côté serveur, autorisations par l'annuaire

- Statut : proposée (2026-12-19)
- Contexte : le serveur de l'interface refusait de s'exposer sans authentification. Le
  déploiement exige une authentification forte, multi-tenant, sans jeton dans le navigateur.

## Décision
- **Fournisseur générique** : n'importe quel fournisseur OpenID Connect, décrit par son
  émetteur. Le binaire ne connaît aucune instance : émetteur, client, portées, secret et URL
  publique viennent de l'environnement du processus.
- **Flux** : Authorization Code + PKCE `S256`, avec `state` et `nonce` à usage unique, liés au
  navigateur par le cookie de flux. Le flux n'occupe aucune place côté serveur avant son retour :
  il voyage dans ce cookie, chiffré et authentifié par une clé de processus, pour qu'un anonyme
  ne puisse pas remplir une table et bloquer les connexions des autres. Client confidentiel si un
  secret est fourni (`client_secret_basic`, sinon `client_secret_post`, selon ce que le
  fournisseur annonce), public sinon. Les points du fournisseur doivent être sur l'hôte de
  l'émetteur, sauf hôtes admis explicitement.
- **Sessions côté serveur** : le navigateur ne reçoit qu'un identifiant opaque dans un cookie
  `__Host-`, `HttpOnly`, `Secure`, `SameSite=Lax`, régénéré à chaque connexion. `Lax` et non
  `Strict` : le retour du fournisseur est une navigation intersite ; une session `Strict`
  manquerait à la première page. Les requêtes non sûres sont protégées par le contrôle d'origine
  et un jeton CSRF par session.
- **ID token validé entièrement** (signature par JWKS en cache, `iss`, `aud`, `azp`, `exp`,
  `iat`, `nbf`, `nonce`). Le jeton d'accès est ignoré, rien n'est conservé du jeton hormis `acr` et `amr`
  au moment de la connexion.
- **Les revendications identifient, l'annuaire autorise** : (`iss`, `sub`) désigne un utilisateur
  de libre-paie ; rôles et rattachements (cabinet, dossier, mandat) viennent de la base de
  libre-paie, relue à chaque requête. Les rôles ou groupes du jeton sont ignorés.
- **MFA** exigée pour responsable, gestionnaire et employeur, prouvée par une valeur `acr` ou
  `amr` déclarée dans la configuration ; sans preuve, refus.
- **Exposition** : le serveur n'écoute hors boucle locale que si l'OIDC est configuré et validé
  au démarrage (découverte, émetteur, JWKS). Le drapeau de démonstration exposée sans
  authentification est supprimé. Terraform : `deploy_app` exige `oidc` non nul.
- **Audit** : journal en ajout seul, sans secret, de toutes les connexions, échecs, déconnexions,
  refus, changements d'habilitations et actions sensibles. Journal indisponible : refus. Les
  valeurs venues du client sont bornées ; les refus qu'un anonyme provoque à volonté sont limités
  en nombre de lignes, et le surplus est compté.
- **Dépendances** : `jsonwebtoken` 9 (ring) pour les signatures, `hyper-rustls` (ring) pour le
  transport. `openidconnect` et `jsonwebtoken` ≥ 10 sont refusés par `cargo deny` (`rsa`,
  `aws-lc-sys`) ; détails dans le README de `crates/libre-paie`.

## Conséquences
- Tant que le stockage n'est pas branché : annuaire en fichier, sessions et clé des flux en
  mémoire (un seul réplica, imposé par une précondition du module Terraform), audit sur la sortie
  d'erreur.
- Menaces, contrôles, tests et limites : [modèle de menaces](../securite/authentification-menaces.md).
- La MFA dépend de ce que le fournisseur émet. S'il n'émet aucun `acr` ni `amr` qui distingue
  un second facteur, les rôles concernés ne peuvent pas se connecter ; c'est voulu.
- La déconnexion chez le fournisseur est un lien proposé après la déconnexion locale, sans
  `id_token_hint` : le fournisseur demande confirmation. Elle n'est pas automatique, car la CSP
  (`form-action 'self'`) interdit à un formulaire de rediriger hors de l'application.
