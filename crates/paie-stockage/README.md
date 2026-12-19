# paie-stockage

Accès aux données : PostgreSQL, isolation par tenant, registre chaîné.

## Décisions d'architecture
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : PostgreSQL, RLS forcée, registre append-only, clé par dossier.

## Fait
Rien : squelette.

## Pas fait
Tout : migrations, RLS, chiffrement par dossier, registre, tests `tenant_*`.
