# Plan d'implémentation : serveur branché sur le stockage, et saisie

**Spec** : `specs/004-serveur-stockage-saisie/spec.md`

## Résumé
Étendre le trait `Depot` du serveur aux écritures, l'implémenter sur `paie-stockage` (nouvelle migration 0004 et API de transaction), ajouter les formulaires de saisie validés côté serveur, la configuration du dépôt par l'environnement, les commandes `stockage migrer` et `stockage verifier-role`, et les recettes `just demo` et `just demo-pg`.

## Contexte technique
- Rust, `forbid(unsafe_code)`, `async fn` natives (pas d'`async_trait`), snafu, sans `unwrap` hors tests.
- Dépendances : `paie-stockage` et `sqlx` (même version et mêmes fonctions que `paie-stockage`) dans le binaire ; aucune nouvelle crate tierce.
- Tests : unitaires purs (validation, configuration), bout en bout sur le routeur (`oneshot`, sans réseau), `tenant_*` et `sec_*` sur PostgreSQL jetable (`just test-pg`).

## ADR et sources
| Référence | Usage |
|---|---|
| ADR-0018 | toutes les décisions de ce plan |
| ADR-0015, ADR-0016 | rôles, RLS, chiffrement, liste blanche vérifiée au démarrage |
| ADR-0014 | autorisations : actions `CreerDossier` et `SaisirDossier` réservées aux rôles du cabinet |
| ADR-0007, ADR-0009 | instant de connaissance de la saisie, référentiel lu tel quel |
| `paie-moteur` (`EntreesBulletin`) | contrat des entrées du moteur, inchangé |

Aucune règle de paie, aucun paramètre, aucun format de déclaration n'est modifié : pas de source juridique nouvelle. Les clés de contrôle SIREN et SIRET (Luhn, cas de La Poste) et NIR (97 − n mod 97) sont des règles de format.

## Vérification de la constitution
| Principe | Résultat | Justification |
|---|---|---|
| Conformité prouvée | Conforme | Aucune règle nouvelle ; le calcul reste celui du moteur. Le test de bout en bout prouve que la saisie reproduit exactement les entrées du bulletin de référence 02. |
| Aucun taux en dur | Conforme | Aucun taux ni seuil : le taux AT/MP et le taux PAS sont saisis, les territoires viennent du référentiel. |
| IA | Sans objet | Aucune IA. |
| Multi-tenant | Conforme | RLS forcée sur les trois tables nouvelles, création de dossier réservée au cabinet en base, double contrôle du cabinet dans le dépôt, tests `tenant_*` avec contrôle positif en mémoire et sur PostgreSQL. |
| Aucune donnée réelle | Conforme | SIREN et SIRET déjà prouvés absents (`crates/libre-paie/demo/README.md`) ; NIR fictif de département 99. |
| Honnêteté | Conforme | STATUS et CONFORMITE disent ce qui est prouvé et ce qui ne l'est pas. |
| Échec fermé | Conforme | Configuration incomplète, champ manquant, document illisible : refus. |

## Complexité (écarts justifiés)
| Écart | Pourquoi | Alternative écartée |
|---|---|---|
| Données de paie en documents JSON chiffrés (`document_chiffre`) | La crate de stockage ne dépend ni du moteur ni des congés ; le serveur relit le document avec `deny_unknown_fields` ; chiffrement par la DEK avec la version dans les données associées, en ajout seul (revue de sécurité, ADR-0018). | Une colonne par champ du moteur : couplage du schéma au contrat du moteur, migration à chaque révision. |
| Politique d'insertion de `dossier` pour le propriétaire | La RLS forcée empêche la fonction de création d'insérer un dossier avant son mandat. | Désactiver la RLS dans la fonction : interdit (ADR-0015). |
