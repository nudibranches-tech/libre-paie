# libre-paie

Logiciel de paie français **libre**, écrit en Rust, avec des règles de droit écrites en [Catala](https://catala-lang.org) (Inria).

- Calcul de la paie et bulletin clarifié
- DSN mensuelle et événementielle, DPAE
- Congés : demandes, compteurs, absences déclarées en DSN
- Convention collective Syntec (IDCC 1486) en premier
- Multi-tenant (cabinets, employeurs, établissements), IA locale uniquement

> **État : en construction.** Rien n'est encore conforme. Ce qui est prouvé est listé dans `STATUS.md` et `CONFORMITE.md`, et rien d'autre.

## Principes

- Une règle de paie n'existe que si un test qui cite sa source juridique la prouve.
- Aucun taux en dur : les paramètres sont datés et sourcés (`referentiel/`).
- L'IA ne calcule jamais un montant.

## Licence

Business Source License 1.1 : code source disponible, usage interne gratuit, licence commerciale pour fournir la paie ou un SaaS à des tiers, bascule en AGPL-3.0 après 4 ans. Ce n'est pas un logiciel libre au sens de la FSF et de l'OSI avant cette bascule. Voir [`LICENCES.md`](LICENCES.md) et [`MARQUE.md`](MARQUE.md).
