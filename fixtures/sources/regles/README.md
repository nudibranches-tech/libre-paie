# Sources des règles Catala (`regles/`)

Textes des articles cités par les fichiers `regles/**/*.catala_fr`, capturés
pour la revue juridique et pour travailler hors ligne. Ce sont des extraits
des **données ouvertes de la DILA** (bases LEGI et KALI), pas une lecture sur
Légifrance (qui refuse les robots) : toute règle qui s'appuie sur ces textes
reste à relire sur la source officielle avant d'être dite « conforme ».
Licence et attribution : [`LICENCE.md`](LICENCE.md).

| Fichier | Contenu | Version |
|---|---|---|
| `legi-articles.txt` | 57 articles des codes (CSS, C. trav., CGI, CCH, CGCT), avec leur identifiant LEGIARTI et leurs dates de vigueur ; les tableaux (D. 242-4 CSS, 204 H CGI) sont inclus | base LEGI, mises à jour jusqu'au 18/12/2026 |
| `kali-syntec-articles.txt` | 12 articles de la CCN Syntec (IDCC 1486, KALICONT000005635173) et de ses accords, avec leur identifiant KALIARTI | base KALI via `@socialgouv/kali-data` 3.540.0 |
| `outils/` | scripts d'extraction (`extrait_legi.py`, `legi_vers_texte.py`, `extrait_kali.py`) et liste des identifiants LEGI | — |

Format : une ligne `# <code> (<LEGITEXT>)` par code, puis une section
`#### <article> | <identifiant> [état ; dates]` par article, suivie du texte,
un alinéa par ligne. L. 241-13 CSS porte l'état `ABROGE_DIFF` : la version
citée est en vigueur jusqu'au 01/01/2028, date à laquelle une rédaction déjà
publiée la remplacera.

Reproduire : télécharger l'archive globale et les mises à jour quotidiennes
(voir `LICENCE.md`), puis
`python3 -I outils/extrait_legi.py outils/legi-ids.txt articles/ <archives dans l'ordre>` et
`python3 -I outils/legi_vers_texte.py articles/ outils/legi-ids.txt`.
