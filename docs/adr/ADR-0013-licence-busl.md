# ADR-0013 : licence BUSL 1.1

- Statut : acceptée
- Remplace : [ADR-0001](ADR-0001-licence.md)

## Contexte
Une paie fournie à des tiers (cabinets, SaaS) est le cas d'usage qui finance la maintenance réglementaire. L'AGPL l'autorisait gratuitement, du moment que les modifications étaient publiées. Le projet veut garder le code lisible et l'usage interne gratuit, tout en réservant l'exploitation commerciale auprès de tiers.

## Décision
- Le dépôt est sous **Business Source License 1.1**, texte officiel non modifié ; seul le bloc de paramètres change.
- **Additional Use Grant** : usage en production gratuit pour traiter la paie de soi-même et des entités que l'on contrôle, pour ses besoins internes. Fournir à un tiers un service de paie, d'externalisation ou l'accès au logiciel (hébergé, managé, SaaS), cabinets comptables compris, exige une licence commerciale.
- **Change Date** : quatre ans après la première publication de chaque version (2030-12-19 pour la première). Elle est mise à jour à chaque version publiée.
- **Change License** : **AGPL-3.0**. Elle respecte les engagements de la BUSL : compatible avec la GPL v2 ou ultérieure (via la GPLv3 et l'article 13 de l'AGPLv3) ; le texte est joint dans `LICENSES/AGPL-3.0.txt`.
- Le projet est « source disponible », pas « logiciel libre » au sens de la FSF et de l'OSI, jusqu'à la bascule.
- `catala-rust/` reste sous **Apache-2.0**.
- Toute contribution externe passe par une **CLA** : licence non exclusive avec droit de distribuer sous BUSL, sous licence commerciale et sous la Change License.
- `cargo deny` n'accepte, pour les dépendances, que des licences permissives. Seuls nos propres crates ont une exception pour `BUSL-1.1`.
- L'usage du nom et du logo relève d'une charte d'hébergement ([`MARQUE.md`](../../MARQUE.md)), distincte de la licence du code.

## Conséquences
- Un SaaS concurrent n'est plus permis sans licence commerciale avant la bascule.
- Le texte de la licence, la CLA et la charte de marque sont à faire relire par un juriste.
