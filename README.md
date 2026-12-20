<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo/logo-sombre.svg">
    <img src="docs/assets/logo/logo.svg" alt="libre-paie" height="72">
  </picture>
</p>

<h3 align="center">La paie française dont chaque montant se justifie jusqu'au texte de loi.</h3>

<p align="center">
  Source disponible (BUSL 1.1) · Rust · règles de droit en Catala · multi-tenant · IA locale qui ne calcule jamais un montant
</p>

---

> **État : en construction. Ne pas utiliser pour une vraie paie.** Aucun bulletin n'est encore émissible et aucune règle n'est encore prouvée au sens du projet. Ce fichier ne promet rien que [`STATUS.md`](STATUS.md) et [`CONFORMITE.md`](CONFORMITE.md) ne confirment pas.

libre-paie est un logiciel de paie pour les cabinets d'expertise comptable et les PME, d'abord pour la convention collective **Syntec (IDCC 1486)**. Son parti pris : ce qui compte, c'est la **conformité prouvée**, pas le nombre de fonctions. Une règle de paie n'existe ici que si un test qui cite sa source (article du Code, de la convention, rubrique du BOSS, version du cahier technique DSN) la prouve, avec un résultat attendu calculé indépendamment du moteur. Dans le doute, le logiciel **refuse de calculer** plutôt que de deviner.

<p align="center">
  <img src="docs/captures/01-cabinet.png" alt="Écran des dossiers du cabinet : état de la paie de chaque dossier, alertes bloquantes, bulletins non émissibles" width="880">
</p>

## Ce que le logiciel fait aujourd'hui

| Domaine | État | Crate |
|---|---|---|
| Calcul du bulletin | Calcul déterministe de bulletins scellés, rejoué sur 11 bulletins de référence ; **règles vérifiées sur cas, aucune validée** | `paie-moteur` |
| Protection sociale complémentaire | Prévoyance et frais de santé du contrat du dossier, forfait social, CSG et CRDS sur les contributions patronales ; planchers et limites contrôlés, refus au-delà ; sans contrats saisis, le calcul est refusé ; calculée mais **pas déclarée** en DSN | `paie-moteur` |
| Bulletin clarifié | HTML et PDF déterministe, filigrane « non émissible » tant que la paie ne l'est pas | `paie-bulletin` |
| Chaîne de preuve | Pour chaque montant : calcul, paramètres datés, texte applicable, règle, test | `libre-paie` (écran de contrôle) |
| Référentiel daté | Taux, plafonds et barèmes versionnés, bitemporels (date d'effet, date de connaissance, source) | `paie-referentiel` |
| DSN mensuelle | Validateur natif (307 contrôles du cahier), générateur de DSN **d'essai** et écran de DSN d'essai dans le serveur (essai uniquement, rien n'est transmis) ; aucune DSN réelle | `paie-dsn`, `libre-paie` |
| DPAE | Signalement DPAE **d'essai** (DSN de nature 10) : générateur, validateur natif (62 contrôles évalués), délai légal lu dans le référentiel ; **branché sur rien** (ni serveur, ni ligne de commande), rien n'est transmis | `paie-dpae` |
| Congés | Appelés par le serveur : compteurs, demandes, transitions de la machine à états, reprise d'une période et date d'ancienneté, clôture mensuelle (acquisition, congés d'ancienneté Syntec, rémunérations de référence) ; un congé payé validé est **repris dans le bulletin** dans un cas couvert, sinon le calcul est refusé ; aucun congé ne s'acquiert hors du contrat ; aucune règle validée | `paie-conges`, `libre-paie` |
| Saisie | Dossiers, établissements, salariés et contrats Syntec, variables du mois, cumuls, contrats de prévoyance et de santé ; validée côté serveur, sans valeur par défaut ; calcul du bulletin depuis ces données | `libre-paie` |
| Multi-tenant | Isolation par RLS PostgreSQL forcée, chiffrement par dossier (données personnelles et de paie, congés, DSN), registre append-only ; **branché au serveur** (`LIBRE_PAIE_DEPOT=postgresql`), éprouvé sur des conteneurs PostgreSQL jetables seulement | `paie-stockage`, `libre-paie` |
| Authentification | OIDC (code d'autorisation avec PKCE), sessions, rôles, jeton CSRF, journal d'audit ; éprouvée avec un fournisseur simulé | `libre-paie` |

## Ce que le logiciel ne fait pas encore

- **Il ne produit aucun bulletin émissible ni aucune DSN réelle.** La table de correspondance des cotisations est entièrement non validée ; un dossier qui demande le réel est refusé.
- **Aucune règle n'est prouvée** (`CONFORMITE.md` liste les règles, le périmètre et les écarts connus). La formation professionnelle et la taxe d'apprentissage ne sont pas calculées.
- Les arrêts, heures supplémentaires, primes, fins de contrat et CDD ne sont pas déclarables en DSN ; la prévoyance, les frais de santé et le forfait social sont calculés mais pas déclarés.
- **DPAE : essai seulement.** Le signalement n'est appelé ni par le serveur ni par la ligne de commande, et le service DPAE en DSN n'ouvre qu'à la fin du premier semestre 2027 : la DPAE reste à faire à la main.
- L'authentification n'a jamais tourné contre un vrai fournisseur d'identité. Le stockage et le serveur sur PostgreSQL n'ont tourné que contre des conteneurs jetables, jamais contre une base gérée ; sessions et annuaire restent en mémoire ou en fichier (un seul réplica). En démonstration en mémoire (`just demo`), rien ne survit à un redémarrage.
- Congés : le bulletin ne reprend que les congés payés du cas couvert (ni congé sans solde, ni événement familial, ni temps partiel) ; la clôture n'acquiert pas un mois incomplet (entrée, sortie, absence, arrêt) et un compteur incomplet l'est définitivement : aucune régularisation de compteur n'existe dans l'interface ; ni report, ni perte, ni fractionnement depuis l'interface ; aucune notification.
- L'IA locale (`paie-ia`) est un squelette vide.
- Aucun déploiement n'a été réalisé.

## Le serveur en démonstration

Les données sont **fictives** (cabinet, sociétés, salariés, SIREN : voir [`crates/libre-paie/demo/`](crates/libre-paie/demo/README.md)). Deux dossiers montrent volontairement l'échec fermé : un taux d'accident du travail manquant et un paramètre 2027 absent bloquent le calcul au lieu de le deviner.

| Contrôle de la paie : chaîne de preuve de chaque montant | Bulletin clarifié, non émissible |
|---|---|
| ![Écran de contrôle avec la chaîne de preuve dépliée](docs/captures/05-controle.png) | ![Bulletin clarifié avec filigrane non émissible](docs/captures/06-bulletin.png) |

| DSN mensuelle d'essai : rien n'est transmis | Congés d'un salarié : compteurs, demandes, saisie |
|---|---|
| ![Écran de la DSN d'essai : fichier produit, validateur natif, raisons pour lesquelles elle ne peut pas partir](docs/captures/07-dsn-essai.png) | ![Congés d'un salarié : compteurs par période, demandes avec état, formulaire](docs/captures/09-conges-salarie.png) |

Toutes les captures, dont le mode sombre et la vue mobile, sont dans [`docs/captures/`](docs/captures/README.md). L'interface est du HTML rendu côté serveur et une feuille de style, sans framework JavaScript, sans police ni ressource externe ; elle vise le RGAA : contrastes AA calculés à la main sur les couleurs principales des deux thèmes, focus visible, navigation au clavier. **Aucun audit RGAA, aucun test de lecteur d'écran ni contrôle de contraste automatisé n'a été réalisé.** Elle suit le thème clair ou sombre du système.

## Démarrage rapide

Prérequis : [rustup](https://rustup.rs) (la version de Rust est figée par `rust-toolchain.toml`). Pour `just ci` : [just](https://just.systems) et, pour les tests PostgreSQL, un moteur de conteneurs.

```sh
git clone https://github.com/nudibranches-tech/libre-paie
cd libre-paie
just demo      # démonstration en mémoire, données fictives
just demo-pg   # la même, sur un PostgreSQL jetable (docker, ou podman avec LP_DEMO_PG_MOTEUR=podman)
# puis http://127.0.0.1:8080 ; Ctrl-C pour arrêter
```

Sans configuration OIDC, le serveur est une démonstration **locale** : il n'écoute que la boucle locale et refuse de démarrer ailleurs. `just demo-pg` crée un conteneur PostgreSQL jetable, applique les migrations, amorce le cabinet fictif et branche le serveur sur `paie-stockage` (RLS, chiffrement par dossier) ; le conteneur est supprimé à l'arrêt. Sans `just`, `cargo run -p libre-paie -- serveur --referentiel referentiel` lance la démonstration en mémoire. Contrôle complet du dépôt : `just ci` ; tests PostgreSQL seuls : `just test-pg`.

## Architecture

```mermaid
flowchart LR
    subgraph Droit["Sources de droit"]
        L["Légifrance, convention, BOSS<br/>cahier technique DSN"]
    end
    L -->|"capturé, daté, sourcé"| REF[("referentiel/<br/>paramètres bitemporels")]
    L -->|"transcrit"| CAT["regles/<br/>règles Catala"]
    CAT -->|"backend Catala vers Rust"| REG["paie-regles"]
    REF --> MOT["paie-moteur<br/>calcul pur, déterministe,<br/>montants en centimes"]
    REG --> MOT
    MOT -->|"bulletin scellé"| BUL["paie-bulletin<br/>HTML et PDF"]
    MOT -->|"bulletin scellé"| DSN["paie-dsn<br/>générateur et validateur"]
    BUL --> SRV["libre-paie<br/>serveur axum, OIDC"]
    SRV --- STO[("paie-stockage<br/>PostgreSQL, RLS forcée,<br/>chiffrement par dossier")]
    CON["paie-conges"] -->|"compteurs, demandes, clôture<br/>congés validés repris au bulletin"| SRV
    DPAE["paie-dpae<br/>DPAE d'essai"] -.->|"non branché"| SRV
    IA["paie-ia<br/>IA locale, propositions seulement"] -.->|"squelette"| SRV
```

Le noyau de calcul est une fonction pure : ni entrée-sortie, ni horloge (la date de calcul est un paramètre), aucun taux en dur. Les effets sont isolés en bordure. Les décisions d'architecture sont dans [`docs/adr/`](docs/adr/README.md).

## Principes

1. **Conformité prouvée.** Pas de règle sans test `regle_*` sourcé ; `CONFORMITE.md` ne liste que ce qui est prouvé, avec les écarts connus.
2. **Référentiel daté.** Taux, plafonds, seuils et barèmes vivent dans `referentiel/`, versionnés et bitemporels ; la CI refuse tout littéral réglementaire dans le code.
3. **Règles de droit en Catala**, compilées en Rust par notre backend (`catala-rust/`). Aucun code non sûr (`forbid(unsafe_code)`).
4. **Échec fermé.** Un paramètre manquant est une erreur, jamais une valeur par défaut ; un bulletin non prouvé est « non émissible ».
5. **IA locale, jamais décisionnaire.** Aucun service d'IA externe ; l'IA ne calcule ni n'arrondit aucun montant, ne choisit aucun taux, n'évalue aucun salarié. Elle produit des propositions que du code puis un humain valident.
6. **Multi-tenant par conception.** Isolation par RLS PostgreSQL forcée et clé de chiffrement par dossier ; toute modification touchant aux données prouve l'étanchéité par un test `tenant_*` et son contrôle positif.
7. **Honnêteté.** `STATUS.md` ne contient que ce que les tests prouvent. « Implémenté mais jamais exécuté » s'écrit avec ces mots.

## Licence et marque

Code sous **Business Source License 1.1** : source disponible, usage interne gratuit (votre propre paie et celle des entités que vous contrôlez), **licence commerciale** pour fournir la paie ou l'accès au logiciel à des tiers (cabinets compris), bascule en **AGPL-3.0** au plus tard quatre ans après la publication de chaque version. Ce n'est **pas** un logiciel libre au sens de la FSF ou de l'OSI avant cette bascule. Détails : [`LICENCES.md`](LICENCES.md).

Le nom et le logo « libre-paie » sont une marque de Nudibranches Technologies, régie par la charte de [`MARQUE.md`](MARQUE.md) ; elle ne restreint pas la licence du code.

## Contribuer

Lis d'abord [`CONTRIBUTING.md`](CONTRIBUTING.md), [`CLAUDE.md`](CLAUDE.md) (règles de travail) et [`docs/dev/brief-agent.md`](docs/dev/brief-agent.md). Tout est en français ; chaque travail part d'une issue, passe par une PR avec ses preuves et une revue indépendante. Toute contribution externe exigera la signature du contrat de contributeur ([`docs/CLA.md`](docs/CLA.md)), qui n'est pas encore ouvert : une PR externe n'est pas fusionnée tant que le texte n'a pas été relu par un juriste. Les écrans suivent le [guide du design system](docs/dev/design.md).
