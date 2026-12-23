# Point d'entrée des développeurs et de la CI interne. La CI exécute exactement ces recettes.
set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --list

# Tout ce qu'une PR doit passer.
ci: fmt-check lint test test-pg-si-moteur deny taux-en-dur arrondis correspondance referentiel regles-derive deploiement-garde-fous confidentialite-test

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy -p paie-stockage --all-targets --features test-pg -- -D warnings
    cargo clippy -p libre-paie --all-targets --features test-pg -- -D warnings

test:
    cargo test --workspace

# Les crates de fuzzing (paie-dsn, paie-dpae) sont hors du workspace (chaîne nightly pour `cargo fuzz`) : ses dépendances et
# les exceptions de `deny.toml` qui la visent sont éprouvées ici, sur son `Cargo.lock` versionné,
# et elle compile sur la chaîne stable (`cargo check --locked`).
deny:
    cargo deny check
    cargo deny --manifest-path crates/paie-dsn/fuzz/Cargo.toml check
    cargo check --locked --manifest-path crates/paie-dsn/fuzz/Cargo.toml
    cargo deny --manifest-path crates/paie-dpae/fuzz/Cargo.toml check
    cargo check --locked --manifest-path crates/paie-dpae/fuzz/Cargo.toml

# Démonstration locale en mémoire : données fictives du binaire (six dossiers de démonstration),
# serveur sur http://127.0.0.1:8080/ (boucle locale seulement, sans connexion). Ctrl-C pour arrêter.
demo:
    env -u LIBRE_PAIE_DEPOT -u LIBRE_PAIE_DATABASE_URL -u LIBRE_PAIE_DATABASE_URL_FILE -u LIBRE_PAIE_KEK_FILE -u LIBRE_PAIE_CLE_CONTEXTE_FILE -u OIDC_ISSUER_URL cargo run --quiet -p libre-paie -- serveur --referentiel referentiel

# Démonstration locale sur PostgreSQL : conteneur jetable (supprimé à l'arrêt), migrations, cabinet
# fictif amorcé, serveur branché sur paie-stockage (RLS, chiffrement) sur http://127.0.0.1:8080/.
# Exige docker (ou podman avec LP_DEMO_PG_MOTEUR=podman).
demo-pg:
    scripts/demo-pg.sh

# Tests PostgreSQL de paie-stockage et du serveur (`tenant_*`, `sec_*`) contre un conteneur PostgreSQL jetable,
# créé et détruit par le harnais, connectés avec les rôles réels. Exige un moteur de conteneurs
# (docker, ou podman avec LP_TEST_PG_MOTEUR=podman) ; sans lui, la recette ÉCHOUE. Échoue aussi
# si un conteneur de l'exécution reste après les tests.
test-pg *ARGS:
    scripts/test-pg.sh {{ARGS}}

# Les mêmes tests dans `ci` : lancés si un moteur de conteneurs est utilisable, sinon IGNORÉS avec
# un message explicite (le bac à sable de la CI interne n'a ni réseau ni moteur).
test-pg-si-moteur:
    scripts/test-pg.sh --si-moteur

# Aucun taux, plafond, seuil ou barème en dur dans crates/*/src hors tests.
# Teste d'abord le contrôle lui-même (fixture positive refusée, négative acceptée).
taux-en-dur:
    python3 -I -B scripts/test_controle_taux.py
    python3 -I -B scripts/controle_taux.py

# Valide `referentiel/` selon l'ADR-0009 (schéma, décimaux, dimensions, barèmes, chevauchements,
# sources, annulations, statuts). Le validateur Python `scripts/verifie-referentiel.py` reste
# l'oracle différentiel : `just test` compare ses verdicts à ceux de cette commande.
referentiel:
    cargo run --quiet -p libre-paie -- referentiel verifier referentiel

# Aucun arrondi implicite de Catala (argent × décimal, argent / décimal ou entier, `argent de` décimal)
# dans regles/ hors du module Arrondis (ADR-0008). Typage demandé au compilateur : exige la chaîne
# Catala (CATALA_TOOLCHAIN en CI, OPAMROOT en développement) ; sans elle, la recette ÉCHOUE.
# Teste d'abord le contrôle lui-même (fixtures positives refusées, négatives acceptées, mutation).
arrondis:
    python3 -I -B scripts/test_controle_arrondis.py
    python3 -I -B scripts/controle_arrondis.py

# Chaque entrée des règles Catala qui reçoit un paramètre est reliée à un fichier du référentiel
# par la table de regles/README.md ; la table, les champs Catala et les fichiers doivent concorder.
correspondance:
    python3 -I -B scripts/test_correspondance_regles.py
    python3 -I -B scripts/correspondance_regles.py

# Recompile regles/ en Rust (backend catala-rust/) vers crates/paie-regles/src/gen/ (code commité).
# Exige la chaîne Catala (CATALA_TOOLCHAIN en CI, OPAMROOT en développement).
regles-gen:
    scripts/regles-rust.sh generer

# Contrôle de dérive : régénère dans un dossier temporaire et compare au code commité. Sans chaîne
# Catala, la recette ÉCHOUE (jamais un passage silencieux).
regles-derive:
    scripts/test_regles_rust.sh
    scripts/regles-rust.sh derive

# Pas d'application sans authentification OIDC : le module Terraform ne déploie aucune
# application par défaut, refuse `deploy_app` sans `oidc`, n'expose rien par défaut ; les
# environnements du dépôt gardent `deploy_app` faux et `oidc` nul, et aucun fichier de `deploy/`
# ne lance l'ancien mode de démonstration sans authentification.
# Teste d'abord le contrôle lui-même (mutations refusées).
deploiement-garde-fous:
    python3 -I -B scripts/test_garde_fous_deploiement.py
    python3 -I -B scripts/garde_fous_deploiement.py

# Contrôle de confidentialité : la liste des motifs vit hors du dépôt (LP_MOTIFS_CONFIDENTIALITE).
# La CI ne teste que le contrôle lui-même ; le hook `scripts/hooks/pre-push` l'applique avant tout push
# (`git config core.hooksPath scripts/hooks`). Sans liste, la recette `confidentialite` ÉCHOUE.
confidentialite-test:
    python3 -I -B scripts/test_controle_confidentialite.py

confidentialite:
    python3 -I -B scripts/controle_confidentialite.py --arbre HEAD
