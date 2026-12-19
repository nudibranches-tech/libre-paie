# CI interne et file de fusion (dépôt public)

- Toute modification de `scripts/internal-ci.sh`, `scripts/merge-queue.sh`, `scripts/lib/`, `justfile`, `deny.toml` (en particulier `db-urls`), `.cargo/`, `rust-toolchain.toml`, `Cargo.toml` ou des harnais de test est relue comme du code sécurité : la PR définit ses propres gates.
- Avant d'autoriser la CI d'un fork ou d'un auteur extérieur (`CI autorisée <sha40>`), relire **tout** le diff de ce SHA : la CI exécute le code de la PR sur une machine des mainteneurs, même en bac à sable.
- Un nouveau garde-fou de la CI vient avec un test qui prouve le refus et un contrôle positif qui prouve que le cas légitime passe.
