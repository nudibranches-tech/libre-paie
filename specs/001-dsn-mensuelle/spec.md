# Spécification : DSN mensuelle P27V01 (modèle, générateur, validateur natif)

**Statut** : brouillon (phase 1 : spécification, catalogue de la norme et fixtures ; le code Rust est en phase 2)
**Objet** : DSN P27V01 : modèle, générateur et validateur natif (jalon : première DSN mensuelle déposée le 5 février 2027).

## Contexte

La DSN 2027 est la norme **P27V01** (cahier technique NEODeS CT2027.1.3, 06/11/2026), obligatoire pour les périodes d'activité à partir du 1er janvier 2027. Le premier dépôt réel est celui de janvier 2027, à faire avant le 5 ou le 15 février 2027 selon l'effectif.
La norme est publiée sous forme de PDF et de tableurs ; le catalogue qui en est tiré se trouve dans `fixtures/dsn/P27V01/` (voir son `README.md`). DSN-Val, l'outil officiel de pré-contrôle, **n'est pas redistribuable** : le dépôt public doit donc porter son propre validateur natif (recherche préalable).

## Scénarios utilisateur et tests

### Histoire 1 : générer une DSN mensuelle conforme à partir de données de paie (priorité P1)

Un gestionnaire de paie a calculé la paie de janvier 2027 d'un dossier employeur Syntec. libre-paie produit le fichier DSN de la période, sans intervention manuelle sur les rubriques.

**Pourquoi P1** : sans fichier, pas de M3.

**Test indépendant** : `dsn_generation_*` : à partir d'une entrée canonique synthétique, le fichier généré est identique octet pour octet à la fixture `fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.dsn` et passe le validateur natif sans anomalie bloquante.

**Scénarios d'acceptation** :
1. **Étant donné** l'entrée canonique correspondant à la fixture (2 salariés, un cadre au forfait jours et un ETAM), **quand** on génère, **alors** le fichier est celui de la fixture (golden), avec le total de rubriques `S90.G00.90.001` exact.
2. **Étant donné** la même entrée deux fois, **alors** les deux fichiers sont identiques (fonction pure, la date de constitution est un paramètre).
3. **Étant donné** une entrée où un paramètre obligatoire manque (par exemple le code IDCC), **alors** la génération **échoue** avec une erreur qui nomme la rubrique ; aucun fichier partiel n'est produit (échec fermé, principe 8).
4. **Étant donné** une valeur hors énumération ou hors format (NIR sur 12 chiffres, date impossible), **alors** la génération échoue en nommant la rubrique et la règle du catalogue.

### Histoire 2 : valider un fichier DSN nativement, comme le ferait DSN-Val (priorité P1)

Un fichier DSN (généré par libre-paie ou importé) est contrôlé hors ligne par un validateur Rust livré avec le dépôt.

**Pourquoi P1** : c'est la seule barrière avant le dépôt manuel de M3, et DSN-Val ne peut ni être livré ni tourner en CI publique.

**Test indépendant** : `dsn_validation_*` : pour chaque fichier de `fixtures/dsn/synthetique/attendus.toml`, le validateur lève au moins les contrôles **bloquants** attendus et aucun contrôle bloquant sur le fichier valide.

**Scénarios d'acceptation** :
1. **Étant donné** la fixture valide, **alors** zéro anomalie bloquante.
2. **Étant donné** chacune des cinq fixtures `invalide_*`, **alors** les codes de contrôle de `attendus.toml` sont levés (identifiants du cahier, par exemple `S10.G00.01.001/CSL-11`).
3. **Étant donné** un fichier dont l'ordre des blocs ou la cardinalité viole la norme, **alors** un contrôle de structure est levé (équivalent de `CST-03`).
4. **Étant donné** un contrôle du catalogue classé `table_externe`, `historique` ou `non_automatisable`, **alors** le validateur ne prétend pas l'avoir fait : le rapport liste explicitement les contrôles **non évalués** (honnêteté, principe 7).

### Histoire 3 : un fichier non fiable ne fait jamais paniquer le parseur (priorité P1)

La DSN est une entrée non fiable (import, retour, fichier d'un client). Le parseur a un point d'entrée de fuzzing.

**Test indépendant** : cible `cargo fuzz` `fuzz_parse_dsn` (CI : exécution courte d'amorçage) et propriétés `proptest` : aucune entrée n'entraîne `panic`, boucle infinie ou allocation non bornée.

**Scénarios d'acceptation** :
1. Latin-1 invalide, lignes sans guillemets, lignes de plus de 256 caractères, rubriques inconnues, valeur vide, fichier vide : erreur typée, jamais de panique.
2. Un fichier de 100 Mo est refusé par une limite de taille avant analyse.

### Histoire 4 : le modèle de rubriques est piloté par les données et versionné par millésime (priorité P2)

Le générateur et le validateur lisent `fixtures/dsn/P27V01/*.toml` ; changer de millésime (P28V01) revient à fournir un nouveau catalogue, pas à réécrire du code.

**Test indépendant** : `dsn_catalogue_*` : le catalogue se charge, ses références croisées sont cohérentes (chaque rubrique a un bloc et un type connus, chaque contrôle une rubrique connue), toutes les expressions régulières compilent avec le moteur Rust, et un catalogue volontairement incohérent est refusé.

### Histoire 5 : exporter le fichier et sa preuve pour un dépôt manuel (priorité P2)

Le gestionnaire télécharge le fichier `.dsn` (Latin-1, CRLF ou LF), accompagné de son empreinte et de la version de la norme et du moteur, pour le déposer à la main (`docs/dsn/depot.md`, canal A). Les retours (AEE/ARE, CCO, BAN) sont rattachés au dépôt dans une phase ultérieure.

## Exigences

- **FR-001** Le modèle de rubriques (blocs, rubriques, types, énumérations, cardinalités) est **chargé du catalogue** `fixtures/dsn/P27V01/`, pas écrit à la main rubrique par rubrique.
- **FR-002** Le générateur est une **fonction pure** : même entrée, même fichier. Aucune E/S, aucune horloge : la date de constitution et le mois principal sont des paramètres. Les montants sont des décimaux exacts, jamais des flottants.
- **FR-003** Le générateur **ne calcule aucun montant** : il reçoit des montants déjà calculés par le moteur et les formate. Il ne contient aucun taux, plafond ou seuil (principe 2). Aucune valeur de repli : un paramètre manquant est une erreur (principe 8).
- **FR-004** Le validateur natif applique : la structure (ordre, cardinalités), le format et la longueur de chaque rubrique, l'appartenance aux énumérations, et les contrôles `deterministe` du catalogue. Il identifie chaque anomalie par son code du cahier (`bloc.rubrique/TYPE-nn`) et sa catégorie bloquante ou non.
- **FR-005** Le validateur **liste les contrôles non évalués** (`table_externe`, `historique`, `non_automatisable`) ; il ne dit jamais « conforme » sans cette liste. Le certificat de conformité ne peut venir que du service officiel (cahier §4.2).
- **FR-006** Le parseur lit le format physique du cahier §3.4 (Latin-1, `RUBRIQUE,'valeur'`, 256 caractères au plus, CR-LF ou LF) et possède un point d'entrée de fuzzing.
- **FR-007** Toute règle ou valeur du validateur cite le contrôle du cahier (`regle_*`) ; une règle sans source reste `non_validee` et ouvre une `type:question-juridique`.
- **FR-008** Le tout est **multi-tenant par conception** : le générateur et le validateur ne gardent aucun état global ; le contexte du dossier employeur est un paramètre. Les fichiers générés sont rattachés à un dossier par la couche de stockage (hors périmètre de cette spécification).
- **FR-009** Aucune donnée réelle dans les fixtures ni les journaux ; le validateur ne journalise jamais de valeur (NIR, nom) mais seulement la rubrique et le code de contrôle.

## Critères de réussite

- **SC-001** Fixture valide : 0 anomalie bloquante ; elle donne 0 anomalie avec DSN-Val 2027.1.0.6 (déjà établi en phase 1, relevé le 2026-12-18).
- **SC-002** Les cinq fixtures invalides lèvent les codes de `attendus.toml` (les bloquants, au minimum).
- **SC-003** Au moins 80 % des contrôles `deterministe` + `p1` du catalogue (253 au 2026-12-18) ont un test sourcé `regle_*`, ou figurent dans une liste `non_implemente` explicite et datée. Le chiffre est un objectif de M3, pas un acquis.
- **SC-004** Les contrôles bloquants de `attendus.toml` et ceux de DSN-Val concordent sur les fixtures ; tout écart est expliqué dans `CONFORMITE.md`.
- **SC-005** Le fuzzing d'amorçage n'établit aucune panique ; la couverture est mesurée et publiée dans `STATUS.md`.

## Hors périmètre et hypothèses

- **Hors périmètre** : DSN événementielles (arrêt, reprise, fin de contrat), DPAE, ingestion des retours (AEE/ARE/CCO/BAN/CRM), client API de dépôt, calcul des échéances 5/15, FPOC, tables de référence (communes, IDCC, organismes…).
- **Dépendances** : workspace cargo (crate `paie-dsn`), référentiel (taux et codes de cotisation datés), règles (les montants à déclarer). La DSN n'invente aucun montant : tant que le moteur ne fournit rien, les fixtures sont des entrées synthétiques.
- **Hypothèse** : le dépôt de M3 est un téléversement manuel (`docs/dsn/depot.md`).
- **Questions ouvertes** : démarches de dépôt (charte éditeurs, environnement de test), licence de réutilisation du catalogue (`non_validee`), DSN du forfait jours (`non_validee`).
- Les 6 fixtures synthétiques ne prouvent **aucune règle de paie** : leurs montants sont arbitraires. Elles prouvent le format.
