# Sources de la DPAE (Code du travail)

Articles du Code du travail sur la déclaration préalable à l'embauche, version en vigueur au
20/12/2026, capturés depuis les **données ouvertes de la DILA** (base LEGI), pas depuis Légifrance
(qui refuse les robots) : toute règle qui s'appuie sur ces textes reste à relire sur la source
officielle avant d'être dite « conforme ». Licence et attribution : [`LICENCE.md`](LICENCE.md).

| Fichier | Contenu |
|---|---|
| `legi-articles.txt` | L. 1221-10 (déclaration avant l'embauche), L. 1221-11 (pénalité), L. 1221-12, L. 1221-12-1 (voie électronique), R. 1221-1 (mentions), R. 1221-2 (formalités), R. 1221-3 (destinataire), R. 1221-4 (au plus tôt huit jours avant), R. 1221-5 à R. 1221-9 et R. 1221-12, avec leur identifiant LEGIARTI et leurs dates de vigueur |
| `outils/legi-ids.txt` | Identifiants LEGIARTI retenus, dans l'ordre du fichier |

Reproduire : télécharger l'archive globale et les mises à jour quotidiennes (voir `LICENCE.md`),
extraire les articles listés avec `fixtures/sources/regles/outils/extrait_legi.py`, puis
`python3 -I fixtures/sources/regles/outils/legi_vers_texte.py <articles> outils/legi-ids.txt`.
Les identifiants ont été trouvés en filtrant les articles du Code du travail
(`LEGITEXT000006072050`) par leur numéro (`<NUM>`), version en vigueur.
