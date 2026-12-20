# Sources des règles Catala (`regles/`)

Textes des articles cités par les fichiers `regles/**/*.catala_fr`, capturés
pour la revue juridique et pour travailler hors ligne. Ce sont des extraits
des **données ouvertes de la DILA** (bases JORF, LEGI et KALI, et Bulletin
officiel des conventions collectives) : ce sont les données que publie
Légifrance, dont le site refuse les robots. L'ADR-0021 les
tient pour la source primaire ; une règle n'est dite « prouvée » qu'avec son
test, son recalcul indépendant et sa revue juridique (`CONFORMITE.md`).
Licence et attribution : [`LICENCE.md`](LICENCE.md).

| Fichier | Contenu | Version |
|---|---|---|
| `legi-articles.txt` | 67 articles des codes (CSS, C. trav., CGI, CCH, CGCT), avec leur identifiant LEGIARTI et leurs dates de vigueur ; les tableaux (D. 242-4 CSS, 204 H CGI) sont inclus ; 7 articles de protection sociale complémentaire (L. 911-7, L. 242-1, D. 242-1, L. 137-15, L. 137-16 CSS, deux versions antérieures de 83 CGI) ajoutés le 20/12/2026 ; les 3 derniers (versement santé : L. 911-7-1, D. 911-7, D. 911-8 CSS) ajoutés le 20/12/2026 | base LEGI, mises à jour jusqu'au 18/12/2026 ; jusqu'au 19/12/2026 pour les 3 derniers |
| `kali-syntec-articles.txt` | 12 articles de la CCN Syntec (IDCC 1486, KALICONT000005635173) et de ses accords, avec leur identifiant KALIARTI | base KALI via `@socialgouv/kali-data` 3.540.0 |
| `kali-psc-articles.txt` | 19 articles de la protection sociale complémentaire : convention Syntec (accord du 27/03/1997, son annexe I dans la version de 2013 et son avenant n° 8, du 07/10/2015, du 24/10/2023) et accord national interprofessionnel du 17/11/2017 relatif à la prévoyance des cadres (KALITEXT000036732007) ; le dernier (accord du 07/10/2015, art. 3.2, versement santé, état de l'article « en vigueur étendu », celui de sa section « en vigueur non étendu ») ajouté le 20/12/2026 | Syntec : `@socialgouv/kali-data` 3.540.0 ; ANI : archive KALI globale du 08/11/2026 |
| `jorf-textes.txt` | textes du Journal officiel des règles prouvées : arrêtés du 22/12/2025 et du 18/11/2026 (plafond de la sécurité sociale 2026 et 2027), décret n° 2025-1228, arrêté du 22/05/2026, décrets n° 2026-1082 et n° 2026-1196 (SMIC), décret n° 2026-509 (SMIC de référence de la RGDU), arrêté du 08/11/2024 (extension de l'accord Syntec du 26/06/2024), arrêté du 11/12/2026 (extension de l'accord Syntec du 27/05/2026 relatif à la complémentaire santé) ; notice et articles, sans visas ni signataires | base JORF, mises à jour jusqu'au 20/12/2026 |
| `legi-articles-regles-prouvees.txt` | articles relus pour les règles prouvées : CSS D. 241-3-1, L. 241-6-1 et L. 241-2-1 (abrogés au 01/01/2026), D. 241-2-4, D. 241-7 (versions du 01/01/2026 et du 15/06/2026 ; celle du 11/11/2026 est dans `legi-articles.txt`), D. 242-17, D. 242-18, L. 136-8 (version du 31/12/2025 au 26/06/2026) ; CGI 154 quinquies (version du 11/03/2023 au 26/06/2026) ; ordonnance n° 96-50, art. 14 et 19 ; C. trav. D. 2135-34 ; convention du 15/11/2024 relative à l'assurance chômage, art. 4 et art. 11, § 3 et 4 (extraits), et son règlement général, art. 49 et 50-1 | base LEGI, mises à jour jusqu'au 19/12/2026 |
| `kali-agirc-arrco-articles.txt` | 7 articles de l'accord national interprofessionnel du 17/11/2017 relatif au régime Agirc-Arrco (art. 32, 34 à 38, 44), dans leur version en vigueur | base KALI, archive globale du 08/11/2026 |
| `parametres-2027.txt` | textes lus pour les paramètres de 2027 (inventaire du 20/12/2026) : CSS D. 242-19, C. trav. L. 3121-41, CGI 81, 19° (extrait), arrêté du 18/11/2026 (plafond 2027, art. 1), décret n° 2026-1037 (art. 1er, II et art. 3), avis du Haut Conseil des finances publiques du 17/12/2026 (extrait) | base LEGI, mises à jour jusqu'au 19/12/2026 ; base JORF jusqu'au 20/12/2026 |
| `bocc-syntec-sante-2026.txt` | accord Syntec du 27/05/2026 relatif à la complémentaire santé (NOR ASET2650669M), qui remplace l'accord du 07/10/2015 au 01/01/2027 : préambule, articles 1er à 10, annexes II à IV ; l'annexe I (tableaux des garanties) n'est pas reprise. Le texte n'est pas dans la base KALI au 18/12/2026 | BOCC, fascicule n° 2026/27 du 23/09/2026 |
| `outils/` | scripts d'extraction (`extrait_legi.py`, `legi_vers_texte.py`, `extrait_kali.py`, `extrait_kali_xml.py`, `extrait_bocc.py` pour un PDF du BOCC, qui exige `pdftotext`) et liste des identifiants LEGI ; pour les trois fichiers des règles prouvées : `parcourt_archives.py` (recherche par motif dans une archive), ses motifs (`motifs-regles-prouvees.txt`) et `xml_vers_texte.py` | — |

Format : une ligne `# <code> (<LEGITEXT>)` par code, puis une section
`#### <article> | <identifiant> [état ; dates]` par article, suivie du texte,
un alinéa par ligne. L. 241-13 CSS porte l'état `ABROGE_DIFF` : la version
citée est en vigueur jusqu'au 01/01/2028, date à laquelle une rédaction déjà
publiée la remplacera.

Reproduire : télécharger l'archive globale et les mises à jour quotidiennes
(voir `LICENCE.md`), puis
`python3 -I outils/extrait_legi.py outils/legi-ids.txt articles/ <archives dans l'ordre>` et
`python3 -I outils/legi_vers_texte.py articles/ outils/legi-ids.txt`.

Les circulaires de l'Agirc-Arrco (2025-16-SG-DRJ du 30/10/2025, 2026-4-SG-DRJ du
19/11/2026) et la fiche « Taux de contribution » de l'Unédic ne sont pas sous
licence ouverte : elles sont citées dans les tests et le référentiel, jamais
copiées ici.
