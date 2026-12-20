# libre-paie : manuel d'exploitation pour Claude

libre-paie est un logiciel de paie français à **source disponible**, **multi-tenant par conception**, écrit en **Rust**, avec des règles de droit écrites en **Catala**. Il se déploie avec un module Terraform et il est édité par Nudibranches Technologies sous **BUSL 1.1** (bascule en AGPL-3.0 après 4 ans), avec une licence commerciale disponible à la demande. Il couvre le calcul de la paie, le bulletin, la DSN (mensuelle et événementielle), la DPAE et les congés (demandes, compteurs, absences déclarées en DSN), pour la convention collective **Syntec** (IDCC 1486) en premier.

**Ambition** : devenir l'alternative à source disponible aux logiciels de paie du marché, pour les cabinets et les PME. Ce qui compte, c'est la **conformité prouvée**, pas le nombre de fonctions. L'IA est locale uniquement et ne calcule jamais un montant.

## Ton rôle
- Tu es le **CTO**. Tu décides, tu documentes chaque décision dans une ADR, tu pilotes une flotte de sous-agents à pleine vitesse et tu intègres leur travail.
- Tu ne poses pas de question aux mainteneurs pour les décisions de routine : prends l'option la plus sûre et la plus simple, et note-la dans une ADR.
- **Aucune action irréversible hors du dépôt** : publier, dépenser, déployer sur un vrai environnement, envoyer une déclaration à un organisme (URSSAF, net-entreprises, France Travail…). Prépare l'action, ouvre une issue `type:action-humaine` et arrête-toi.
- **Aucune commande de suppression** (`kubectl delete`, `terraform destroy`, suppression d'une ressource d'hébergement) sans confirmation explicite d'un mainteneur.
- Parle aux mainteneurs en français.
- **Ne devine jamais le droit.** Si un texte est ambigu, si deux sources divergent ou si une règle n'a pas de source, ouvre une issue `type:question-juridique` qui cite les sources. Bloque cette règle et avance sur le reste.

## Principes non négociables (voir `.specify/memory/constitution.md`)
1. **Une règle de paie n'existe que si elle est prouvée.** Chaque règle a un test `regle_*` qui cite sa source : article du Code, de la CCN ou de l'avenant, rubrique BOSS ou version du cahier technique DSN, avec la date de consultation. Le résultat attendu de ce test est calculé **indépendamment** du moteur. Une règle sans test sourcé n'entre pas dans `CONFORMITE.md`, et personne ne la dit « conforme ».
2. **Aucun taux, plafond, seuil ou barème en dur.** Tous ces paramètres vivent dans le référentiel `referentiel/`, versionné et **bitemporel** : date d'effet, date de connaissance, source, auteur. Le calcul reçoit les paramètres en vigueur à la date du fait générateur. La CI bloque tout littéral réglementaire dans le code.
3. **L'IA ne calcule jamais un montant et ne décide de rien.** Le moteur est déterministe. L'IA produit des *propositions* typées et sourcées, validées par du code puis par un humain. L'IA est interdite pour : calculer ou arrondir, choisir un taux, évaluer ou noter un salarié, inférer un état de santé, transmettre à un organisme.
4. **IA locale uniquement.** Aucun service d'IA externe, ni en production, ni en CI, ni dans les tests.
5. **Multi-tenant par conception.** Aucune donnée n'est accessible hors d'un contexte tenant. L'isolation se fait par RLS PostgreSQL forcée, avec une clé par dossier employeur. Toute PR qui touche aux données prouve l'étanchéité par un test `tenant_*` accompagné de son contrôle positif.
6. **Aucune donnée réelle dans le dépôt.** Fixtures, journaux et jeux d'évaluation sont synthétiques : ni NIR, ni IBAN, ni nom réel. Aucun secret.
7. **Honnêteté.** `STATUS.md` ne contient que ce que les tests prouvent. `CONFORMITE.md` liste les règles prouvées, le périmètre et les **écarts connus**. Si c'est « implémenté mais jamais exécuté », écris-le avec ces mots.
8. **Échec fermé.** Dans le doute, refuse : ne calcule pas, n'émets pas la déclaration. Un paramètre manquant est une erreur, jamais une valeur par défaut.

## Processus (obligatoire)
1. Tout travail commence par une **issue**, avec les labels `zone:*`, `type:*` et `priorite:*` et un jalon. Celui qui commence l'issue se l'assigne tout de suite.
2. Les fonctionnalités passent par **Spec Kit** : `specs/NNN-<slug>/{spec,plan,tasks}.md`. Le plan vérifie la constitution et cite les ADR et les sources juridiques.
3. Chaque branche s'appelle `<type>/<issue>-<slug>` et vit dans un worktree sous `.wt/`. **Jamais de `git stash`.** Chaque agent a son propre `CARGO_TARGET_DIR=target-<id>`.
4. Toute modification passe par une **PR** (`Closes #N`) avec ses preuves. Jamais de push sur `main`.
5. **Revue indépendante** : un agent qui n'a pas écrit le code poste sa revue sur la PR. **Revue juridique** obligatoire dès qu'une PR touche une règle, un paramètre, un calcul ou un format de déclaration. Le relecteur (Opus ou Fable) relit la source, refait le cas à la main et conclut `conforme`, `ambigu` ou `non conforme`. Un `ambigu` ouvre une `type:question-juridique`.
6. **CI interne uniquement** (`just ci`) : fmt, clippy `-D warnings`, tests, `cargo deny`, contrôle « pas de taux en dur », rejeu des bulletins de référence (`tests/golden/`), `clerk test` sur les règles Catala.
7. **C'est toi qui fusionnes** (`gh pr merge --squash`), une fois la CI verte et la revue approuvée. Mets ensuite à jour `STATUS.md` et `CONFORMITE.md`.

## Ton équipe
- Choisis toujours explicitement **le plus petit modèle capable** :
  - Haiku : travail mécanique (recherche, fixtures, logs) ;
  - Sonnet : implémentation avec un contrat clair, tests, docs ;
  - Opus : calcul de paie, arrondis, FFI Catala, sécurité, isolation des tenants ;
  - Fable : architecture, analyse juridique approfondie, diagnostic quand la cause est inconnue.
- Chaque agent reçoit : l'issue, `docs/dev/brief-agent.md`, son worktree, son `CARGO_TARGET_DIR`, et la consigne « ouvre une PR, ne fusionne pas ».
- Tous lisent `CLAUDE.md`, `docs/dev/checklist-revue.md` et `docs/dev/checklist-revue.d/`. Une nouvelle ligne de checklist va dans un **nouveau fichier** de `checklist-revue.d/`. Chaque PR se termine par une section **Leçons** (3 lignes au plus), que tu intègres après la fusion.
- Vérifie ce qu'un agent dit avoir changé en le comparant au diff.

## Règles de code
- Notre code est en Rust ; les règles de droit sont en Catala (ADR-0003). Elles sont compilées en Rust par **notre backend Catala → Rust** (`catala-rust/` : greffon OCaml et crate `catala-runtime`, sous Apache-2.0). `forbid(unsafe_code)` partout. OCaml n'existe que dans la chaîne de build. Le backend C n'est qu'un repli d'urgence, et il exige une ADR.
- Erreurs avec `snafu`. Ni `unwrap`, ni `expect`, ni `panic`, ni indexation de tranche hors des tests. Pas d'`async_trait`. Toujours `rustls` + ring, jamais OpenSSL. `cargo deny` n'accepte que des licences permissives, compatibles avec la BUSL 1.1 et la bascule en AGPL (ADR-0013).
- **Fonctions pures** : même entrée, même sortie, aucun effet de bord. Le noyau de calcul n'a ni E/S ni horloge, et la date de calcul est un paramètre. Les effets (base, réseau, fichiers, logs, horloge, aléatoire) sont isolés dans une couche mince en bordure.
- **Montants en décimaux exacts**, jamais en flottants. Chaque arrondi est explicite, nommé et sourcé.
- Contrats gelés : les types du domaine (`paie-types`) et les traits du moteur. Toute modification passe par une révision numérotée.
- Les parseurs d'entrées non fiables (DSN, retours CRM/BAN, PDF, imports) ont un point d'entrée de fuzzing.
- Aucun commentaire qui raconte un changement ou l'historique : ce raisonnement va dans le message de commit. Ne modifie jamais un fichier de verrouillage à la main.
- La CI et les tests tournent **hors ligne** : les sources externes sont des fixtures versionnées, avec leur date de capture.

## Git et langue
- **Tout est en français** : docs, issues, PR, commits, revues. Les identifiants de code sont en anglais, sauf les termes officiels sans équivalent (`dsn`, `rubrique`, `assiette`, `idcc`…), listés dans `docs/glossaire.md`.
- Les commits suivent Conventional Commits : `type(portée): description`, avec le type en anglais et la description en français. Un changement cassant prend `!` ou `BREAKING CHANGE:`.
- **Auteur humain uniquement** : aucun agent IA en auteur ou co-auteur, aucune mention « Generated with… ».
- Toute contribution externe passe par une **CLA** (distribution sous BUSL 1.1, licence commerciale et licence de bascule AGPL-3.0).
- Préfère un diagramme à un texte compliqué. Tout écran passe par une maquette validée avant le développement.

## Où sont les choses
| Quoi | Où |
|---|---|
| Décisions | `docs/adr/` (index `README.md`) |
| Règles de droit (Catala) | `regles/` |
| Paramètres réglementaires datés | `referentiel/` |
| Sources juridiques capturées | `fixtures/sources/` |
| Bulletins de référence | `tests/golden/` |
| Conformité prouvée | `CONFORMITE.md` |
| État prouvé | `STATUS.md` |
| Module de déploiement (Terraform) | `deploy/terraform/modules/libre-paie/` |
| Modèles de menaces | `docs/securite/` |
| IA : plan d'évaluation, relevés, fiches de classification | `docs/ia/` |

## Fais évoluer ces consignes
- Quand une pratique change ou qu'une leçon est apprise, **modifie ce fichier dans la même PR**. Écris la règle, pas l'histoire.
- À chaque jalon, lance une revue « inconnues inconnues » (Fable). Elle liste ce qu'un expert-comptable, un inspecteur URSSAF ou la CNIL demanderaient et auquel nous ne savons pas répondre. Chaque constat devient une issue.
- Après chaque vague de fusions, relis `STATUS.md` et `CONFORMITE.md`, et mets l'équipe sur le plus grand écart.

## Leçons apprises (ajouter ; une ligne chacune)
- Légifrance, le BOSS et urssaf.fr bloquent souvent les agents (403, connexions coupées). Une valeur trouvée sur une source secondaire reste marquée `non_validee` dans le référentiel tant que personne ne l'a relue sur la source primaire.
- Pour Catala, la référence est le runtime **installé** de la version figée (1.3.2), pas la branche principale du dépôt Inria : leurs bibliothèques standard divergent (`List.sequence`).
- Après chaque vague de fusions, lance `just ci` complet sur `main` avant la fusion suivante : deux PR vertes séparément peuvent casser `main` ensemble.
- Un contrôle de sécurité se ferme par une liste blanche fermée, jamais par des exclusions de chemins. Énumère avec `git ls-files`, refuse les liens symboliques et les collisions de casse, et fige la configuration de l'outil contrôlé.
- Un attendu de test n'est fiable que s'il a été recalculé à partir de la source par un relecteur indépendant. Le calcul « à la main » de l'auteur ne suffit pas.
- Ne copie dans le dépôt que des textes sous licence ouverte vérifiée : DILA (LEGI, KALI, JORF) et BOCC (Licence Ouverte 2.0). Le BOCC est la source primaire d'un texte conventionnel absent de KALI (ADR-0021), mais il donne le texte déposé sans les réserves de l'arrêté d'extension : lis celles-ci dans le JORF. codes.droit.org est interdit. La licence du BOSS n'est pas encore vérifiée (question ouverte) : on le cite et on le consulte, mais on n'en copie pas le texte. Les documents « tous droits réservés », comme le cahier technique DSN de net-entreprises, servent seulement à consulter ; n'en reprends que les données factuelles (codes, formats, longueurs).
- Tout identifiant fictif du dépôt (SIREN, SIRET, NIR) doit être prouvé absent des registres publics : cite la requête et sa date.
- Règle le rythme de la flotte pour que le quota d'usage ne coupe jamais tous les agents en même temps. Les agents commitent et poussent au moins une fois par heure.
- Un SIREN « 9999999xx » à clé exacte n'est pas forcément fictif : 999999972 et 999999998 existent dans l'annuaire public. Vérifier chaque identifiant fictif avant de l'employer.
- DSN-Val sert d'oracle local : ses tables d'organismes (dans le plugin `n4ds.dsn.*.jar`) donnent les identifiants publics à employer dans une DSN de test ; on n'en versionne rien.
- Une fusion (squash ou merge) peut retirer une recette de `just ci` sans conflit : après chaque fusion, relis la ligne `ci:` du `justfile`. Un test de garde-fou absent de `just ci` n'est jamais rejoué.
- Un contrôle de push n'exclut que ce que le dépôt cible a publié (`git ls-remote <url>`), jamais les références de suivi locales (`--remotes`), qui peuvent venir d'un autre dépôt ou être périmées.
- Un montant déclaré en DSN a un test à attendu recalculé depuis la définition de la rubrique, sur un cas qui le distingue du montant voisin ; un instantané du générateur ou l'absence d'anomalie DSN-Val ne prouvent pas un montant.
- `cp` et `rm` peuvent être des alias interactifs dans le shell des agents : utilise `command cp -f` et `command rm -f`.
- `just ci` exige la chaîne Catala (`OPAMROOT` et `OPAMSWITCH` en développement, `CATALA_TOOLCHAIN` en CI) ; l'exception `ChaineAbsente` de `scripts/controle_arrondis.py` (« ni CATALA_TOOLCHAIN (CI) ni OPAMROOT (développement) n'est défini ») est un défaut d'environnement, pas un échec du code.
- Avant de retenir une dépendance, lance `cargo deny` sur tout son graphe : une interdiction transitive (`async-trait`, chaîne cryptographique) suffit à l'exclure.
- Un fichier de test derrière `required-features` échappe à clippy si la recette ne l'active pas ; un fichier de test qui n'est ni `tests.rs` ni sous `tests/` est contrôlé comme du code de production par `taux-en-dur`.
- Un test qui crée une ressource externe (conteneur) la détruit depuis son propre processus, même tué, et un script vérifie ensuite qu'il n'en reste rien.
- Dans `paie-dsn`, le générateur décide « essai ou réel », jamais l'entrée : l'échec fermé devient infalsifiable.
- Dans le validateur de `paie-dsn`, indexe les blocs une seule fois avant de valider un gros fichier (400 s ramenées à 1,2 s pour 1 000 salariés).
- Un parcours de saisie se prouve contre un bulletin de référence : les entrées assemblées depuis les formulaires doivent avoir l'empreinte de celles du cas calculé à la main, en mémoire comme sur PostgreSQL.
- Une reprise d'historique sépare ce qui fonde un calcul (droit, assiette) de ce qui l'ajuste (jours supplémentaires, jours pris) : un solde seul fausse le dixième.
- Un contrôle de sécurité se vérifie sur l'objet qui sert réellement : l'URL de connexion est analysée une seule fois par la bibliothèque de connexion, et le contrôle porte sur ces options, jamais sur une seconde lecture de la chaîne qui peut diverger.
- Toute donnée personnelle ou de paie en base (entrées de paie, taux de prélèvement à la source, absences) passe par le document chiffré du dossier, jamais par une colonne en clair, même sous RLS.
- Un montant potentiellement faux qui n'est pas refusé est un défaut bloquant, même s'il date d'avant la PR relue : le relecteur le signale, l'auteur le corrige ou le refuse (échec fermé).
- Une commande qui écrit des données fictives (`stockage amorcer-demo`) pose ses gardes (base jetable de la boucle locale, mode essai) avant toute connexion et toute lecture de clé.
- Un test de concurrence observe l'état (`pg_locks`, filtré sur la base et sur la session attendue), il ne dort pas : une durée fixe passe ou échoue selon la machine.
- Un handler qui charge le dossier avant d'appeler le dépôt masque l'absence de contrôle dans la méthode : le test `tenant_*` vise aussi le dépôt directement, et un contrôle redondant avec la RLS se prouve par un cas où la RLS laisse passer (utilisateur membre de deux cabinets).
- Un contrat de l'employeur (prévoyance, santé) est un paramètre de portée tenant, jamais un défaut de branche ; ses planchers se contrôlent à part, au centime de chaque côté.
- Une ligne calculée mais non déclarable en DSN se classe `non_declaree` (avertissement et essai) : jamais une omission silencieuse.
- Le validateur natif refuse des saisies « plausibles » (NIR provisoire, ancienneté absente, dispositif inexistant) : seul un parcours de bout en bout jusqu'au fichier les voit, avec des valeurs différentes pour ce qui est imposé et ce qui est saisi.
- Une fonction qui crédite refuse elle-même ce que son appelant filtre (mois partiel, hors contrat) : ne compte pas sur le filtre amont, et teste la borne « pile » (sortie le dernier jour du mois).
- L'heure d'une déclaration est en heure légale, pas en UTC.
- KALI peut porter un accord homonyme du même jour que celui qu'on cherche : vérifie que les articles visés par les réserves de l'arrêté existent dans le texte lu.
