# ADR-0001 : licence AGPL-3.0 et licence commerciale

- Statut : remplacée par [ADR-0013](ADR-0013-licence-busl.md)

## Décision
- Le dépôt est sous **AGPL-3.0-only**. Nudibranches Technologies vend une **licence commerciale** à la demande : une vraie double licence, AGPL **ou** commerciale.
- Il n'y a **pas de BSL**. La BSL n'est pas une licence libre, et elle contredit le projet.
- Toute contribution externe passe par une **CLA** légère : licence non exclusive avec droit de relicencier, sans cession de droits. Un simple DCO ne suffit pas pour relicencier.
- Exception : `catala-rust/` (le backend Catala → Rust et son runtime) est sous **Apache-2.0**, la licence de Catala, pour pouvoir le proposer à l'Inria. Le code Apache-2.0 peut être inclus dans un projet AGPL.
- `cargo deny` n'accepte que des licences compatibles avec l'AGPL et avec la licence commerciale. Code interdit, faute de quoi la double licence devient impossible : code AGPL ou GPL de tiers (OpenFisca par exemple), et code sans licence explicite.

## Conséquences
- Un SaaS concurrent est permis, à condition de publier ses modifications. Notre protection, c'est la maintenance réglementaire, la marque et le service opéré.
- À faire par les mainteneurs : recherche d'antériorité et dépôt de la marque à l'INPI, et un avis juridique sur le droit d'auteur du code écrit par des IA.
