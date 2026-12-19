# Contribuer à libre-paie

Tout est en français : documentation, issues, PR, commits, revues. Les identifiants de code sont en anglais, sauf les termes officiels listés dans `docs/glossaire.md`. Lis d'abord `CLAUDE.md`, `docs/dev/brief-agent.md` et `docs/dev/checklist-revue.md`.

## Le chemin de chaque changement

1. **Issue.** Ouvre une issue à partir d'un modèle. Donne-lui des labels `zone:*`, `type:*` et `priorite:*` et un jalon (M1 à M4). Assigne-la à celui qui la commence, tout de suite.
2. **Spec** (fonctionnalités). Utilise Spec Kit :
   - `/speckit-specify` écrit `specs/NNN-<slug>/spec.md` ;
   - `/speckit-clarify` lève les ambiguïtés ;
   - `/speckit-plan` écrit `plan.md`, vérifie le changement contre la constitution et cite les ADR et les sources juridiques ;
   - `/speckit-tasks` écrit `tasks.md` ;
   - `/speckit-analyze` vérifie la cohérence des artefacts.
3. **Branche.** Nomme-la `<type>/<issue>-<slug>` (par exemple `feat/2-squelette`), crée-la depuis `main` dans un worktree `.wt/<id>`. Jamais de `git stash` : les worktrees le partagent.
4. **Implémentation.** Suis `tasks.md`. Les tests arrivent avec le code : une règle de paie a un test `regle_*` sourcé, une propriété d'isolation un test `tenant_*` avec son contrôle positif. Aucun taux en dur.
5. **Pull request.** Utilise le modèle, écris `Closes #<issue>`, liste les preuves et lance `just ci` en local avant. La PR se termine par une section **Leçons** (3 lignes au plus).
6. **Revue.**
   - Chaque PR reçoit une **revue indépendante** par quelqu'un qui n'a pas écrit le code. C'est un **commentaire de PR qui commence par « Revue indépendante »** et contient le verdict `APPROUVÉ` ou `CHANGEMENTS DEMANDÉS`.
   - Une PR qui touche une règle, un paramètre, un calcul ou un format de déclaration reçoit aussi une **revue juridique** (`docs/dev/checklist-revue.d/juridique.md`), conclue par `conforme`, `ambigu` ou `non conforme`.
7. **Fusion.** Uniquement quand la CI interne est verte et la revue `APPROUVÉ`. La CI est **interne uniquement** : voir [`docs/dev/ci-interne.md`](docs/dev/ci-interne.md) pour son fonctionnement et la file de fusion. Les PR sont fusionnées en **squash** : un commit par PR sur `main`. `main` est protégé : pas de push direct.

## Commits
Conventional Commits : `type(portée): description`, avec le type en anglais et la description en français (`feat(types): ajoute Montant`). Un changement cassant prend `!` ou `BREAKING CHANGE:`. Auteur humain uniquement : aucun agent IA en co-auteur, aucune mention « Generated with ».

## Données et secrets
Le dépôt est public. Aucun secret, aucune donnée réelle (NIR, IBAN, nom), aucun chemin personnel. Les fixtures sont synthétiques.

## Licence et CLA
libre-paie est distribué sous **Business Source License 1.1** (bascule en AGPL-3.0 après 4 ans), avec une licence commerciale proposée par Nudibranches Technologies (voir `LICENCES.md`). **Tant que le texte de [`docs/CLA.md`](docs/CLA.md) n'a pas été relu par un juriste, aucune contribution externe n'est acceptée.** Ensuite, toute contribution externe exigera la signature de l'accord de contributeur : licence non exclusive (vous gardez vos droits), consentie à Nudibranches Technologies seule, qui peut redistribuer votre contribution sous la BUSL 1.1, sous licence commerciale et sous la licence de bascule. Une PR externe sans CLA signée n'est pas fusionnée.
