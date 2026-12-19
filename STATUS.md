# État du projet

*Mis à jour le 2026-12-19 (après la vague authentification, stockage et DSN). Ce fichier ne contient que ce que les tests prouvent.*

## Ce qui est prouvé
- Le workspace compile ; `just ci` (fmt, clippy `-D warnings`, tests, tests PostgreSQL si un moteur de conteneurs est présent, `cargo deny`, contrôle « pas de taux en dur », arrondis, correspondance, référentiel, dérive des règles, garde-fous de déploiement, test du contrôle de confidentialité) est vert.
- `paie-types` : `Montant` (centimes entiers, opérations vérifiées), `CabinetId`, `DossierId`, `EtablissementId`, `Periode`, avec tests unitaires et proptests (33 tests unitaires).
- `paie-referentiel` : chargement, validation et résolution bitemporelle du référentiel `referentiel/` (131 tests, dont 76 de validation et 21 de résolution). Les valeurs du référentiel restent en grande partie `non_validee` (voir `CONFORMITE.md`).
- `paie-moteur` et `paie-bulletin` : calcul déterministe de bulletins scellés, rejoué sur 11 bulletins de référence (`tests/golden/cas/`, dont un cas d'échec fermé en janvier 2027) ; bulletin clarifié en HTML et PDF déterministe. Rien de cela n'est une règle prouvée au sens de la constitution (voir `CONFORMITE.md`).
- `paie-conges` : règles de congés implémentées et testées sur cas (38 tests d'intégration) ; toutes `non_validee` (voir `CONFORMITE.md`).
- `paie-dsn` (tests `cargo test -p paie-dsn`) : catalogue P27V01 chargé et vérifié ; parseur DSN fuzzé ; validateur natif avec 307 contrôles du cahier (cas positif et négatif chacun) et la liste des 108 contrôles non évalués ; générateur pur, alimenté seulement par des bulletins scellés, qui réconcilie ses montants avant d'écrire et produit des DSN mensuelles d'**essai** figées dans `fixtures/dsn/generees/` (le réel exige un dossier configuré, des paies émissibles et une correspondance validée). Ces huit fichiers donnent 0 anomalie avec DSN-Val 2027.1.0.6 (relevé local du 2026-12-19, hors CI). Le montant net versé (`S21.G00.50.004`) a un test à attendu indépendant, `regle_dsn_montant_net_verse_avant_pas` ; les autres montants déclarés ne sont prouvés que par la réconciliation du générateur avec le bulletin, pas par un attendu recalculé depuis la définition de leur rubrique.
- Authentification OIDC du serveur (`libre-paie`, `src/serveur/auth/`, ADR-0014) : flux Authorization Code avec PKCE, validation de l'ID token à algorithmes fermés, session côté serveur, rôles lus dans l'annuaire à chaque requête, jeton CSRF, journal d'audit, refus de démarrer hors boucle locale sans OIDC validé. Prouvé par 89 tests unitaires et de bout en bout du serveur et 9 tests de ligne de commande, avec un fournisseur d'identité **simulé en processus**, sans réseau. Les tests `tenant_*` du serveur (`tenant_un_cabinet_ne_voit_pas_les_dossiers_d_un_autre` et son contrôle positif `tenant_controle_positif`, `tenant_autre_cabinet_par_oidc`) prouvent l'étanchéité entre cabinets sur le dépôt **en mémoire**.
- Stockage PostgreSQL (`paie-stockage`, ADR-0015) : RLS forcée, trois rôles à liste blanche fermée, contexte de dossier posé dans la transaction, chiffrement d'enveloppe par dossier (KEK, DEK AES-256-GCM, données associées), registre append-only chaîné par SHA-256 (calculé à l'identique en Rust et en SQL), surcharges de paramètres de portée tenant et établissement. Prouvé par 35 tests unitaires et 37 tests PostgreSQL (10 `tenant_*`, 27 `sec_*`, `just test-pg`, 37 réussis le 2026-12-19) sur un conteneur PostgreSQL jetable créé et détruit par le harnais `tests/pg.rs`.
- Hook `pre-push` de confidentialité : n'exclut que ce que le dépôt cible a publié (`git ls-remote`), jamais les références de suivi locales ; testé avec ses contrôles positifs et négatifs par `scripts/test_controle_confidentialite.py`, rejoué en dernier par `just ci` (recette `confidentialite-test`).

## Implémenté mais jamais exécuté
- L'authentification OIDC n'a **jamais** été exécutée contre un vrai fournisseur d'identité : seul un fournisseur simulé en processus l'exerce. La preuve de la MFA dépend d'un fournisseur qui émet un `acr` ou `amr` distinctif (issue « Preuve de la MFA dans l'ID token du fournisseur d'identité »).
- Le stockage PostgreSQL n'a **jamais** été exécuté contre une base PostgreSQL gérée : ses tests tournent sur un conteneur jetable où le harnais prépare tout en superutilisateur. Sans moteur de conteneurs, `just ci` saute ces tests et le dit ; `just test-pg` échoue alors. Le déploiement a besoin d'une préparation par un mainteneur (issue « Préparer la base PostgreSQL gérée pour la liste blanche du rôle d'exécution »).
- `paie-conges` est **branché sur aucune autre crate** : ni le serveur ni la ligne de commande ne l'appellent ; ses règles ne sont exercées que par ses propres tests.
- `paie-stockage` n'est **branché sur aucune autre crate** : le serveur lit un dépôt en mémoire (sessions et annuaire en mémoire ou en fichier, un seul réplica). L'étanchéité par RLS est prouvée dans la crate de stockage seulement.

## Ce qui n'est pas fait
- **Aucune DSN réelle ne peut être produite aujourd'hui** : aucun bulletin n'est émissible et la table de correspondance des cotisations est entièrement `non_validee` ; un dossier qui demande le réel est refusé. Arrêts, heures supplémentaires, primes, fin de contrat et prévoyance ne sont pas déclarables (refus explicite), ni aucun CDD.
- **Aucune règle de paie n'est prouvée** : les règles implémentées sont vérifiées sur cas, toutes non validées. Aucune DPAE. Congés : calcul implémenté, ni congé d'ancienneté Syntec ni information au retour d'arrêt complets.
- Le contexte de dossier posé en base n'est pas signé : une session du rôle d'exécution compromise peut lire un autre dossier (issue « Stockage : contexte de dossier signé, vérifié en base »).
- L'IA locale (`paie-ia`) est un squelette vide : aucun test.
- La limitation de débit de `/auth/connexion` et les écrans adaptés aux rôles employeur et salarié manquent.
- Aucun déploiement réalisé.

## Verdict
**Ne pas utiliser pour une vraie paie.**
