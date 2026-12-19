# Fixtures DSN synthétiques

> **FICTIF : aucune donnée réelle.** SIREN, SIRET, NIR, noms, adresses, dates et montants sont inventés.
> Les identifiants sont structurellement valides (clés de contrôle correctes) mais n'appartiennent à personne.
> Ne jamais déposer ces fichiers sur net-entreprises.fr, même sur l'environnement de test.

| Fichier | Rôle |
|---|---|
| `dsn_mensuelle_syntec_minimale.dsn` | DSN mensuelle P27V01 de janvier 2027 : 2 salariés Syntec (1 cadre au forfait jours, 1 ETAM). 246 lignes, **0 anomalie** avec DSN-Val 2027.1.0.6. |
| `dsn_mensuelle_syntec_minimale.explication.md` | Explication de chaque ligne (généré par `../P27V01/outils/expliquer_dsn.py` depuis `commentaires.toml`). |
| `commentaires.toml` | Source des explications (à modifier ici, pas dans le `.md`). |
| `invalide_*.dsn` | Six mutations de la fixture valide, pour tester le validateur natif. |
| `attendus.toml` | Anomalies attendues par fichier (relevées sur DSN-Val). |

Un fichier DSN est en Latin-1 (ISO 8859-1), une rubrique par ligne : `S21.G00.30.002,'EXEMPLE'` (cahier §3.4). Ces fixtures sont en ASCII pur.
Aucune ligne de commentaire n'est admise dans un fichier DSN : voir l'explication pour le marquage « fictif ».

## Rejouer le contrôle

DSN-Val n'est pas livré avec le dépôt (licence). Procédure dans `docs/dsn/depot.md`, §« DSN-Val comme oracle ».
