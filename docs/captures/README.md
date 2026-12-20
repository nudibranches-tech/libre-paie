# Captures de l'interface

Captures du serveur de démonstration (`libre-paie serveur`, données fictives de
`crates/libre-paie/demo/`), prises le 2026-12-20 avec Chromium sans interface, à 1440 px de large
(390 px pour la vue mobile), mouvements réduits, thème clair (le thème sombre suit `prefers-color-scheme`). Elles servent à juger la direction visuelle ; elles
ne prouvent aucune règle de paie.

| Fichier | Écran | URL |
|---|---|---|
| [`01-cabinet.png`](01-cabinet.png) | 01 Dossiers du cabinet | `/` |
| [`02-dossier.png`](02-dossier.png) | 02 Dossier employeur (établissement sans taux AT/MP) | `/dossiers/alpha` |
| [`03-fiche-salarie.png`](03-fiche-salarie.png) | 03 Fiche salarié | `/dossiers/alpha/salaries/a-0007` |
| [`04-variables.png`](04-variables.png) | 04 Variables du mois (saisie non confirmée) | `/dossiers/gamma/variables` |
| [`05-controle.png`](05-controle.png) | 05 Contrôle, chaîne de preuve dépliée | `/dossiers/alpha/controle?salarie=a-0007&deplier=vieillesse_plafonnee` |
| [`05-controle-mobile.png`](05-controle-mobile.png) | 05 à 390 px | `/dossiers/delta/controle?salarie=d-0004&deplier=heures_supplementaires_1` |
| [`06-bulletin.png`](06-bulletin.png) | 06 Bulletin clarifié, non émissible | `/dossiers/alpha/salaries/a-0007/bulletin` |
| [`07-cabinet-sombre.png`](07-cabinet-sombre.png) | 01 en mode sombre | `/` |

Pour les refaire : `cargo run -p libre-paie -- serveur`, puis
`chromium --headless=new --force-prefers-reduced-motion --window-size=1440,2000 --screenshot=<fichier> <url>`.
