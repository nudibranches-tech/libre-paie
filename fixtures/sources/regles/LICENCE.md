# Licence et attribution des sources capturées

Les fichiers de ce dossier reproduisent des **extraits** de bases de données
publiques, réutilisés sous la **Licence Ouverte / Open Licence 2.0** (Etalab),
qui autorise la réutilisation, y compris commerciale, sous réserve de
mentionner la paternité de l'information et la date de sa dernière mise à jour.

## Attribution

| Fichier | Attribution |
|---|---|
| `legi-articles.txt` | **Source : Direction de l'information légale et administrative (DILA), base LEGI, Licence Ouverte 2.0.** Archive `Freemium_legi_global_20261108-140000.tar.gz` et mises à jour quotidiennes `LEGI_20261108-210452` à `LEGI_20261218-213518`, téléchargées le 19/12/2026 sur https://echanges.dila.gouv.fr/OPENDATA/LEGI/. Dernière mise à jour des données : 18/12/2026. Les articles L. 911-7-1, D. 911-7 et D. 911-8 du code de la sécurité sociale, ajoutés le 20/12/2026, sont lus dans la même archive et les mises à jour jusqu'à `LEGI_20261219-212351`. |
| `kali-syntec-articles.txt` | **Source : Direction de l'information légale et administrative (DILA), base KALI, Licence Ouverte 2.0.** Données reprises par le paquet npm `@socialgouv/kali-data` 3.540.0 (licence Apache-2.0, ministère du Travail), publié le 15/12/2026, fichier `data/KALICONT000005635173.json`, téléchargé le 18/12/2026 sur https://unpkg.com/@socialgouv/kali-data. |
| `kali-psc-articles.txt` | **Source : Direction de l'information légale et administrative (DILA), base KALI, Licence Ouverte 2.0.** Convention Syntec : paquet npm `@socialgouv/kali-data` 3.540.0 (licence Apache-2.0, ministère du Travail), fichier `data/KALICONT000005635173.json`, téléchargé le 20/12/2026. Accord national interprofessionnel du 17/11/2017 : archive `Freemium_kali_global_20261108-140000.tar.gz`, téléchargée le 20/12/2026 sur https://echanges.dila.gouv.fr/OPENDATA/KALI/. |
| `jorf-textes.txt` | **Source : Direction de l'information légale et administrative (DILA), base JORF, Licence Ouverte 2.0.** Archive `Freemium_jorf_global_20261108-140000.tar.gz` et mises à jour quotidiennes `JORF_20261108-210452` à `JORF_20261220-003147`, téléchargées le 20/12/2026 sur https://echanges.dila.gouv.fr/OPENDATA/JORF/. Dernière mise à jour des données : 20/12/2026. |
| `legi-articles-regles-prouvees.txt` | **Source : DILA, base LEGI, Licence Ouverte 2.0.** Archive `Freemium_legi_global_20261108-140000.tar.gz` et mises à jour quotidiennes `LEGI_20261108-210452` à `LEGI_20261219-212351`, téléchargées le 20/12/2026 sur https://echanges.dila.gouv.fr/OPENDATA/LEGI/. Dernière mise à jour des données : 19/12/2026. |
| `kali-agirc-arrco-articles.txt` | **Source : DILA, base KALI, Licence Ouverte 2.0.** Archive `Freemium_kali_global_20261108-140000.tar.gz`, téléchargée le 20/12/2026 sur https://echanges.dila.gouv.fr/OPENDATA/KALI/ ; mises à jour quotidiennes jusqu'à `KALI_20261218-213518` parcourues sans changement de ces articles. |
| `bocc-syntec-sante-2026.txt` | **Source : Direction de l'information légale et administrative (DILA), Bulletin officiel des conventions collectives (BOCC), Licence Ouverte 2.0** (licence indiquée par la fiche du jeu de données sur data.gouv.fr, « BOCC - Bulletin officiel des conventions collectives », consultée le 20/12/2026). Fichier `boc_20260027_0000_0006.pdf` de l'archive `CCO20260027.complet.taz`, datée du 23/09/2026, téléchargée le 20/12/2026 sur https://echanges.dila.gouv.fr/OPENDATA/BOCC/FluxAnneeCourante/CCO20260027.complet.taz. Le BOCC est édité sous la responsabilité du ministère chargé du travail. |
| `parametres-2027.txt` | **Source : Direction de l'information légale et administrative (DILA), bases LEGI et JORF, Licence Ouverte 2.0.** Archive `Freemium_legi_global_20261108-140000.tar.gz` et mises à jour quotidiennes `LEGI_20261108-210452` à `LEGI_20261219-212351` ; mises à jour quotidiennes `JORF_20261108-210452` à `JORF_20261220-003147` ; téléchargées le 20/12/2026 sur https://echanges.dila.gouv.fr/OPENDATA/. Dernière mise à jour des données : 20/12/2026. |

## Modifications apportées

Les extraits ont été sélectionnés (seuls les articles cités par `regles/`)
et mis en texte brut (balises HTML retirées, une ligne par alinéa, cellules de
tableau séparées par « | »). Le texte du BOCC, publié en PDF, est mis en
texte par `pdftotext` : alinéas réunis sur une ligne, ligatures
typographiques décomposées, marque de fin de page. Le contenu juridique n'est
pas modifié. Les
outils de sélection et de mise en texte sont dans `outils/`, avec la liste
des identifiants (`outils/legi-ids.txt`).

## Ce qui n'est pas réutilisé

Aucun contenu de `codes.droit.org` (dont les conditions interdisent la
réutilisation commerciale), de Légifrance (site), de net-entreprises ni
d'éditeur privé n'est versé dans ce dossier.
