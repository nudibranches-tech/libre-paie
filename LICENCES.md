# Licences de libre-paie

Copyright © 2026 Nudibranches Technologies.

libre-paie est distribué selon les termes de la **Business Source License 1.1** (BUSL 1.1). Le texte complet, avec ses paramètres, se trouve dans le fichier [`LICENSE`](LICENSE).

> **Source disponible, pas logiciel libre.** Jusqu'à la bascule décrite plus bas, libre-paie n'est pas un « logiciel libre » au sens de la FSF ni un logiciel « open source » au sens de l'OSI. Le code est lisible, modifiable et redistribuable, mais l'usage en production est encadré.

## Usage interne gratuit

L'usage en production est gratuit pour traiter **votre propre paie et celle des entités que vous contrôlez**, pour vos besoins internes. L'usage hors production (essais, développement, évaluation) est toujours permis.

## Licence commerciale : paie fournie à des tiers

Une **licence commerciale** est obligatoire pour fournir à un tiers un service de paie, d'externalisation de la paie ou l'accès au logiciel, y compris en hébergé, en service managé ou en SaaS. Cela vaut aussi pour un **cabinet comptable** qui établit la paie de ses clients. Contact : Nudibranches Technologies.

## Bascule en AGPL-3.0 après 4 ans

Chaque version passe sous la **GNU Affero General Public License v3.0** (AGPL-3.0) à sa *Change Date*, au plus tard quatre ans après sa première publication. La *Change Date* de la première version est le 2030-12-19. Le texte de l'AGPL-3.0 est joint dans [`LICENSES/AGPL-3.0.txt`](LICENSES/AGPL-3.0.txt).

La BUSL impose que la Change License soit compatible avec la GPL v2 ou ultérieure. C'est le cas : l'AGPL-3.0 permet, par son article 13, de combiner l'œuvre avec une œuvre sous GPL v3, et la GPL v3 est elle-même la version « ultérieure » de la GPL v2. Le texte de la BUSL n'est pas modifié.

## Exceptions

| Chemin | Licence | Raison |
|---|---|---|
| `catala-rust/` | Apache-2.0 | Le backend Catala → Rust et son runtime sont publiés sous la licence du projet Catala (Inria), pour pouvoir être reversés en amont. |

## Composants tiers distribués avec l'interface

Fichiers servis par le binaire `libre-paie` (inclus à la compilation, jamais chargés depuis Internet). Leurs licences autorisent la redistribution, y compris sous la BUSL et la licence commerciale, à condition de joindre le texte de la licence.

| Chemin | Composant | Licence | Texte joint |
|---|---|---|---|
| `crates/libre-paie/statique/js/htmx-2.0.11.min.js` | htmx 2.0.11 (paquet npm `htmx.org`) | 0BSD | [`LICENCE-htmx.txt`](crates/libre-paie/statique/js/LICENCE-htmx.txt) |
| `crates/libre-paie/statique/polices/source-sans-3-*.woff2` | Source Sans 3 (Adobe), via `@fontsource-variable/source-sans-3` 5.3.2 | SIL Open Font License 1.1 | [`OFL-source-sans-3.txt`](crates/libre-paie/statique/polices/OFL-source-sans-3.txt) |
| `crates/libre-paie/statique/polices/spectral-*.woff2` | Spectral (Production Type), via `@fontsource/spectral` 5.3.1 | SIL Open Font License 1.1 | [`OFL-spectral.txt`](crates/libre-paie/statique/polices/OFL-spectral.txt) |

L'OFL interdit seulement de vendre les polices seules et de réutiliser leurs noms réservés pour une version modifiée : les fichiers sont redistribués tels quels.

## Contributions

Toute contribution externe doit être accompagnée de la signature d'un accord de contributeur (CLA). Il s'agit d'une licence non exclusive : vous restez titulaire de vos droits. Cet accord permet à Nudibranches Technologies de distribuer votre contribution sous la BUSL 1.1, sous licence commerciale et sous la Change License (AGPL-3.0).

## Marque

Le nom et le logo « libre-paie » ne sont pas concédés par la licence du code. Leur usage est régi par la charte d'hébergement décrite dans [`MARQUE.md`](MARQUE.md).

## Absence de garantie

Comme le prévoit la BUSL 1.1, le logiciel est fourni **sans aucune garantie**. L'employeur reste seul responsable de ses paies et de ses déclarations auprès des organismes sociaux.
