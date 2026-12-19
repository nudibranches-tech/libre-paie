# Constitution de libre-paie

libre-paie est un logiciel de paie français libre, multi-tenant, en Rust, avec des règles de droit en Catala. Toute spécification, tout plan, toute tâche et toute PR DOIT respecter cette constitution. En cas de conflit, la constitution l'emporte ; la modifier exige une ADR et l'accord des mainteneurs.

## Principes

### I. Conformité prouvée (NON NÉGOCIABLE)
- Une règle de paie n'existe que si un test `regle_*` la prouve en citant sa source (article, CCN, rubrique BOSS, version DSN, date de consultation), avec un résultat attendu calculé indépendamment du moteur.
- « Conforme » est un mot réservé : une règle sans test sourcé n'entre pas dans `CONFORMITE.md`.
- Ne jamais deviner le droit : ambiguïté, sources divergentes ou absence de source ouvrent une `type:question-juridique`.

### II. Honnêteté
- `STATUS.md` ne contient que ce que les tests prouvent ; `CONFORMITE.md` liste les règles prouvées, le périmètre et les écarts connus.
- « Implémenté mais jamais exécuté » se dit avec ces mots. Un bouchon présenté comme terminé est un défaut.

### III. Le moteur est déterministe ; l'IA propose, l'humain dispose
- L'IA ne calcule ni n'arrondit un montant, ne choisit pas un taux, n'évalue ni ne note un salarié, n'infère aucun état de santé et ne transmet rien à un organisme.
- Ses sorties sont des propositions typées et sourcées, validées par du code puis par un humain.

### IV. Multi-tenant et vie privée par conception
- Aucune donnée hors d'un contexte tenant : RLS forcée, clé par dossier employeur.
- Tout changement touchant aux données prouve l'étanchéité (`tenant_*` avec contrôle positif).
- Données synthétiques uniquement dans le dépôt ; minimisation ; aucun entraînement sur les données d'un tenant.

### V. Souverain et local
- Aucun service d'IA externe, ni en production, ni en CI, ni en test. CI interne, build reproductible, `cargo deny` limité aux licences permissives, compatibles avec la BUSL 1.1 et la licence commerciale.
- `forbid(unsafe_code)` ; `rustls` + ring, jamais OpenSSL.

### VI. Traçabilité
- Issue, spec, plan, PR, revue indépendante, et revue juridique indépendante dès qu'une règle, un paramètre, un calcul ou un format de déclaration est touché. Rien n'entre dans `main` hors d'une PR.
- Les décisions non triviales ont une ADR.

### VII. Contrats gelés et paramètres datés
- Les types du domaine (`paie-types`) et les traits du moteur ne changent que par révision numérotée.
- Jamais de taux, plafond, seuil ou barème en dur : tout vit dans le référentiel bitemporel (date d'effet, date de connaissance, source, auteur). La CI le contrôle.

### VIII. Simplicité et exploitabilité
- Coût d'exploitation minimal : déterministe d'abord, scale-to-zero, modèles petits. Le plus simple qui prouve la conformité.
- Échec fermé : dans le doute, ne pas calculer et ne pas émettre.

## Gouvernance
Un plan vérifie ces principes et cite les ADR et les sources juridiques. Une violation justifiée est consignée dans la section « complexité » du plan.

**Version** : 1.0.0 | **Adoptée** : 2026-12-18
