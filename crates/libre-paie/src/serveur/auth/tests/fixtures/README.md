# Clés de test du fournisseur d'identité simulé

- `cle-rsa-test.der` : clé RSA 2048 bits (PKCS#1, DER), **générée pour les tests et publique par
  construction**. Elle ne protège rien : elle signe les ID tokens du fournisseur simulé
  (`../idp_simule.rs`), qui ne tourne qu'en processus, dans `cargo test`.
- `jwk-rsa-test.json` : sa partie publique au format JWK (`kid = rsa-1`), servie par le JWKS
  simulé.

ring ne sait pas générer de clé RSA ; les clés ECDSA P-256 des tests sont, elles, tirées à chaque
exécution.
