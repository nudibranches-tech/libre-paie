# Sources des règles Catala (`regles/`)

Textes des articles cités par les fichiers `regles/**/*.catala_fr`, capturés
pour la revue juridique et pour travailler hors ligne. Ce sont des extraits
des **données ouvertes de la DILA** (bases LEGI et KALI), pas une lecture sur
Légifrance (qui refuse les robots) : toute règle qui s'appuie sur ces textes
reste à relire sur la source officielle avant d'être dite « conforme ».
Licence et attribution : [`LICENCE.md`](LICENCE.md).

| Fichier | Contenu | Version |
|---|---|---|
| `legi-articles.txt` | 64 articles des codes (CSS, C. trav., CGI, CCH, CGCT), avec leur identifiant LEGIARTI et leurs dates de vigueur ; les tableaux (D. 242-4 CSS, 204 H CGI) sont inclus ; les 7 derniers (protection sociale complémentaire : L. 911-7, L. 242-1, D. 242-1, L. 137-15, L. 137-16 CSS, deux versions antérieures de 83 CGI) ajoutés le 20/12/2026 | base LEGI, mises à jour jusqu'au 18/12/2026 |
| `kali-syntec-articles.txt` | 12 articles de la CCN Syntec (IDCC 1486, KALICONT000005635173) et de ses accords, avec leur identifiant KALIARTI | base KALI via `@socialgouv/kali-data` 3.540.0 |
| `kali-psc-articles.txt` | 18 articles de la protection sociale complémentaire : convention Syntec (accord du 27/03/1997, son annexe I dans la version de 2013 et son avenant n° 8, du 07/10/2015, du 24/10/2023) et accord national interprofessionnel du 17/11/2017 relatif à la prévoyance des cadres (KALITEXT000036732007) | Syntec : `@socialgouv/kali-data` 3.540.0 ; ANI : archive KALI globale du 08/11/2026 |
| `parametres-2027.txt` | textes lus pour les paramètres de 2027 (inventaire du 20/12/2026) : CSS D. 242-19, C. trav. L. 3121-41, CGI 81, 19° (extrait), arrêté du 18/11/2026 (plafond 2027, art. 1), décret n° 2026-1037 (art. 1er, II et art. 3), avis du Haut Conseil des finances publiques du 17/12/2026 (extrait) | base LEGI, mises à jour jusqu'au 19/12/2026 ; base JORF jusqu'au 20/12/2026 |
| `outils/` | scripts d'extraction (`extrait_legi.py`, `legi_vers_texte.py`, `extrait_kali.py`, `extrait_kali_xml.py`) et liste des identifiants LEGI | — |

Format : une ligne `# <code> (<LEGITEXT>)` par code, puis une section
`#### <article> | <identifiant> [état ; dates]` par article, suivie du texte,
un alinéa par ligne. L. 241-13 CSS porte l'état `ABROGE_DIFF` : la version
citée est en vigueur jusqu'au 01/01/2028, date à laquelle une rédaction déjà
publiée la remplacera.

Reproduire : télécharger l'archive globale et les mises à jour quotidiennes
(voir `LICENCE.md`), puis
`python3 -I outils/extrait_legi.py outils/legi-ids.txt articles/ <archives dans l'ordre>` et
`python3 -I outils/legi_vers_texte.py articles/ outils/legi-ids.txt`.
