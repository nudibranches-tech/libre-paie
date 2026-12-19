# Catalogue DSN P27V01 (données machine)

Catalogue des blocs, rubriques, types et contrôles de la norme DSN **P27V01** (millésime 2027), pour le périmètre « DSN mensuelle Syntec de base ».
Le générateur et le validateur natif de `paie-dsn` sont construits **à partir de ces fichiers**, jamais avec des rubriques écrites à la main (rapport `02-declaratif-dsn-dpae`, §7.1).

## Source et référence

| Document | Référence | Capturé le | sha256 |
|---|---|---|---|
| Cahier technique NEODeS (PDF, 370 p.) | **CT2027.1.3**, publié le 06/11/2026 (page de garde datée 2026-10-28) | 2026-12-18 | `29ece64483b0ffd5b5b88803d64230c65cef9fbaa2270c2a832adb850551865e` |
| Tableur « datatypes, catégories, contrôles » | `dsn-datatypes-CT2027.xlsx`, norme `P27V01`, révision `20261203`, description `2027.1.0.5` (en-tête HTTP `Last-Modified` : 08/12/2026) | 2026-12-18 | `c3a25368ecfec05295c64501d15d7797c0f8b8f8d324bfd390be124e12d5ab2a` |
| Tableau des usages | `dsn-tableau-des-usages-CT2027.1.xlsx` | 2026-12-18 | `311d42b780f46fb46cb7fc19acb93db0163a8929918c78bd6c72703f067b0c3a` |
| Note différentielle CT2026.1.2 → CT2027.1.3 | `dsn-P27V01-note-differentielle-CT2026.1-CT2027.1.pdf` | 2026-12-18 | `5f969383f662a094cd13907c91afde563fed291d6edf9291b824012690637f70` |

URL : `https://www.net-entreprises.fr/media/documentation/<fichier>`, listés sur `https://www.net-entreprises.fr/declaration/norme-et-documentation-dsn/`.
Ces documents **ne sont pas versionnés** dans le dépôt. Leurs mentions légales (§8) indiquent « tous droits réservés » : seules des **données factuelles** sont donc reprises (codes, identifiants, types, longueurs, formats, cardinalités, codes d'énumération, usages O/C/I, classement des contrôles). **Aucun texte du cahier n'est recopié** : ni règle ni message de contrôle, ni libellé de rubrique ou de code ; les libellés courts des blocs sont de notre rédaction. Position : `non_validee`, licence de réutilisation à vérifier (question juridique ouverte).
Les scripts `outils/extraire_*.py` lisent les tableurs depuis un **dossier local non versionné** que l'on remplit à la main avec les URL ci-dessus.

**Écart à noter** : la page officielle annonce « CT2027.1.3 du 6 novembre 2026 » et rattache le tableur à ce cahier, mais le tableur porte la description `2027.1.0.5` et une révision du 03/12/2026, postérieure au PDF. Les deux ont été lus ensemble ; le seul recoupement fait est celui des rubriques et contrôles cités en exemple. Un recoupement exhaustif PDF ↔ tableur reste à faire (voir `specs/001-dsn-mensuelle/tasks.md`).

## Fichiers

| Fichier | Contenu |
|---|---|
| `blocs.toml` | 29 blocs : identifiant, libellé court reformulé par nous, parent, cardinalité `min`/`max` (`*` = non borné), périmètre `demande` ou `ajout` (avec justification). |
| `rubriques.toml` | 314 rubriques : identifiant, bloc, type, nature, longueurs min/max, usage en DSN mensuelle (`O` obligatoire, `C` conditionnel, `I` interdit, `F` facultatif, `N` bloc absent : légende du cahier, tableau des usages) ; aucun libellé du cahier. |
| `types.toml` | 199 types référencés : nature, longueurs, **expression régulière** du cahier (`format`), **codes autorisés** des énumérations (`valeurs = ["01", …]`, sans leurs libellés). Les types `ExternalReferential` renvoient à une table publiée à part (communes, PCS-ESE, IDCC, organismes…), non capturée. |
| `controles.toml` | 415 contrôles CCH/CSL/CRE/CME/CID/CST/SIG du périmètre, avec identifiant du cahier, rubrique, type, caractère bloquant, **classement** et priorité. |
| `outils/extraire_catalogue.py`, `outils/extraire_controles.py` | Régénèrent les quatre fichiers depuis les tableurs officiels (`python3 -I`, dépendance `openpyxl`, outil de développement hors chaîne de build). Sortie déterministe. |
| `outils/expliquer_dsn.py` | Génère l'explication ligne à ligne d'une fixture. |

### Périmètre

Blocs demandés : S10.G00.00/01/02, S20.G00.05, S21.G00.06/11/30/40/50/51/54/58/60/65/70/71/78/79/81/85/86, S90.G00.90.
**Blocs ajoutés** parce qu'une DSN mensuelle valide ne passe pas sans eux : `S21.G00.15` (adhésion prévoyance, cité par `S21.G00.70.013`), `S21.G00.20/22/23/55` (versement et cotisations agrégées Urssaf), `S21.G00.52/53` (primes, activité ; `S21.G00.53` est exigé pour l'unité « heure »).
Les autres blocs de la norme (fin de contrat `62`, changements `31`/`41`, DSN événementielles, etc.) sont dans le tableur mais **pas** dans le catalogue ; pour les ajouter, étendre `PORTEE` dans `extraire_catalogue.py`.

**Cardinalité de `S20.G00.05`** : le tableur ne la fournit pas (bloc d'en-tête). Posée à `1..*` par lecture de l'arborescence du cahier (§8). À vérifier.

### Contrôles : ce que contient `controles.toml`

| Classement | Sens | Nombre (p1 + p2) |
|---|---|---|
| `deterministe` | Décidable à partir du seul fichier : **implémentable dans le validateur natif** | 253 + 92 |
| `table_externe` | Exige une table de référence publiée ou le répertoire SIRENE (CRE, CME) : implémentable avec une table capturée et datée, sinon non | 41 + 3 |
| `historique` | Exige les déclarations antérieures (CID, annule et remplace) : hors validateur de fichier | 1 + 3 |
| `non_automatisable` | Renvoie à un paragraphe éditorial : à lire et trancher à la main (datation, numéros de contrat, adresse mél) | 22 |

`priorite = p1` : s'applique au socle DSN mensuelle Syntec ; `p2` : autres natures de déclaration (signalements, substitution) ou régimes spéciaux. 370 contrôles sont bloquants, 45 (`SIG`) ne le sont pas mais le cahier demande de les implémenter (§4.4.6).

**Le classement est une première passe par mots-clés** (`classement_relu = false`). Il n'a pas été relu contrôle par contrôle : un relecteur doit le valider avant d'en tirer le périmètre d'implémentation. Les contrôles bloquants testés par `attendus.toml` (fixtures) servent de premier recoupement.

**Contrôles génériques non listés** (cahier §4.3) : structure du message (ordre des blocs, cardinalités : par exemple `CST-03 Category … missing` levé par DSN-Val), longueur et format de chaque rubrique (`types.toml`), appartenance aux énumérations. Ils se déduisent de `blocs.toml`, `rubriques.toml` et `types.toml`, et ne sont donc pas dupliqués.

## Ce qui manque

- **Tables de référence P27V01** (IBC/OES organismes, IDCC, PCS-ESE, NAF, risques AT/MP, communes, OC…) : publiées par le GIP-MDS le 24/09/2026 sur dsn-info.fr, **injoignable** depuis l'environnement de travail (connexion refusée le 2026-12-18). Non capturées ; la licence de redistribution n'est de toute façon pas établie.
- **Guide API DSN 6.x** et **protocole « brique de contrôle »** : réservés aux éditeurs signataires (voir `docs/dsn/depot.md`).
- **Recoupement exhaustif** PDF ↔ tableur et relecture du classement des contrôles.
- **Journal de maintenance 2027.1.3** (non lu) : à consulter avant chaque régénération.

Points ouverts : démarches hors dépôt (charte éditeurs, protocole, environnement de test), licence de réutilisation (`non_validee`), DSN du forfait jours (`non_validee`).
