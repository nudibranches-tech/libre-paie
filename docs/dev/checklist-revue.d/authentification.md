# Authentification et autorisations

- Un handler n'obtient un `Tenant` que par `Session::autoriser(Action)` : toute nouvelle route
  déclare son `Action`, et la matrice `matrice_des_roles` gagne sa colonne.
- Les rôles ne viennent jamais du jeton : une revendication (`roles`, `groups`, `realm_access`…)
  utilisée pour autoriser est un défaut.
- Un formulaire `POST` porte `_csrf` ; un test prouve le refus sans jeton et l'acceptation avec.
- Un nouvel événement d'audit est un type fermé : aucun champ libre qui pourrait recevoir un
  jeton, un code, un `state`, un `nonce`, un cookie ou un secret. `journal_sans_secret` le
  couvre.
- Aucun nom réel dans le code, les tests ou la
  documentation : l'OIDC reste générique, configuré par l'environnement.
