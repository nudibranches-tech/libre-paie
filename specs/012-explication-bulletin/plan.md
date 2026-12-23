# Plan : explication du bulletin

## Vérification de la constitution
| Principe | Comment il est tenu |
|---|---|
| I. Règle prouvée | Aucune règle de paie : la fonction n'affiche que des valeurs déjà calculées et imprimées. |
| II. Aucun taux en dur | Aucun paramètre réglementaire ; les bornes techniques (délai, taille) sont nommées. `just taux-en-dur` passe. |
| III. L'IA ne calcule rien | Le modèle n'écrit aucun nombre (barrière B7) ; chaque nombre affiché est prouvé présent sur la ligne (seconde barrière). Aucun outil, aucune décision. |
| IV. IA locale | Seule la passerelle de la plateforme d'hébergement, désactivée par défaut ; CI et tests sur une passerelle simulée en processus (HTTP sur `127.0.0.1`). |
| V. Multi-tenant | Route sous `LireBulletin` puis `ExpliquerBulletinIa` ; `tenant_explication_*` avec contrôle positif ; sel de cache par dossier. |
| VI. Aucune donnée réelle | Bulletins de référence et données synthétiques ; nom de modèle et clé de test fictifs. |
| VII. Honnêteté | `STATUS.md` : ce qui est prouvé par les tests ; aucun modèle réel n'a été appelé. |
| VIII. Échec fermé | Configuration incomplète : refus de démarrer. Réponse douteuse : explication déterministe. Entrée suspecte : rien n'est transmis. |

## Architecture
- `paie-bulletin` : `BulletinClarifie::lignes_explicables()` lit le document commun aux rendus HTML et PDF (cellules imprimées, notes, composants) ; aucune donnée d'identité.
- `paie-ia` (sans dépendance du workspace) : `entree` (pseudonymisation), `sensibilite` (liste blanche fermée), `garde` (deux barrières), `explication` (gabarit déterministe), `modele` (gabarit de prompt versionné, schéma, port `LlmBackend`, `expliquer`), `passerelle` (configuration et client HTTP), `normaliser`.
- `libre-paie` : `serveur/explication.rs` (bordure, journal), route `POST …/bulletin/explication`, vue de l'écran 06, action `ExpliquerBulletinIa`, événement d'audit `explication_bulletin`.

## Dépendances
Aucune nouvelle crate dans le graphe : `paie-ia` reprend `hyper`, `hyper-util`, `hyper-rustls` (ring), `rustls`, `http-body-util`, `tokio`, `ring`, `serde_json` et `unicode-normalization`, déjà présents. `cargo deny` passe.

## Sources
- ADR-0006, ADR-0011 (barrières B1 à B3, B7, §7 données, §8 coût) ; ADR-0014 (rôles, audit).
- Code du travail, R. 3243-1 et arrêté du 25/02/2016 : mentions citées comme sources de chaque ligne (identifiants LEGI déjà relevés par `paie-bulletin`).
- Protocole `chat/completions` compatible OpenAI (`response_format`, `cache_salt`), documentation publique des passerelles.

## Écran
Le bouton s'ajoute aux actions existantes de l'écran 06 et la zone d'explication reprend les composants du système de conception (panneau, alerte d'information, pastille, note) : aucune maquette nouvelle n'a été produite ; la capture `docs/captures/06-bulletin.png` n'est pas mise à jour (point ouvert).
