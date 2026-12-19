# CI interne et file de fusion

Aucun code de libre-paie ne tourne sur un runner hébergé par un tiers (pas de GitHub Actions). La CI tourne sur
une machine des mainteneurs, avec `scripts/internal-ci.sh`. La fusion passe par `scripts/merge-queue.sh`.
Cette page décrit la politique, le modèle de confiance, les risques résiduels et l'usage. Les choix propres à ce dépôt sont listés en fin de page.

## Politique

Une PR est « verte » quand le statut de commit `internal-ci` vaut `success` sur sa tête, et qu'une revue indépendante
approuve **ce même SHA** (voir la file de fusion). Le script exécute, dans l'ordre :

| Phase | Où | Réseau | `CARGO_HOME` | Commandes |
|---|---|---|---|---|
| barrière | hôte | lecture `gh` | — | auteur, fork, SHA, base ; rien de la PR n'est récupéré |
| contrôle des sources | hôte | non | — | `cargo_sources.py check` : analyse TOML de `Cargo.lock`, des `Cargo.toml` et de `.cargo/config*` (défense en profondeur) |
| fetch | **hôte, code de confiance** | oui, URL fixes | — | `cargo_sources.py fetch` : crates du `Cargo.lock` depuis `static.crates.io`, sha256 vérifiés, crates retirés contrôlés sur `index.crates.io` ; `cargo-deny fetch db` avec le `deny.toml` de main sur un manifeste synthétique |
| gates | bac à sable | **non**, `cargo --offline` | de confiance, **lecture seule** | `just ci` sur le vendor vérifié |
| règles | bac à sable | **non** | de confiance, **lecture seule** | `clerk test`, si `catala-rust/`, `regles/` ou un `.catala_fr` existe |

**Aucun manifeste de la PR n'est interprété pendant que le réseau est ouvert.** Le fetch ne lance pas `cargo` : il lit
`Cargo.lock` comme une donnée, en tire les triplets (nom, version, checksum) des seuls paquets crates.io, télécharge
chaque archive depuis `https://static.crates.io/crates/{nom}/{nom}-{version}.crate` (aucune redirection suivie),
vérifie son sha256 contre le verrou, puis l'extrait **dans un répertoire temporaire privé**, en flux. Chaque entrée
est contrôlée avant d'être écrite : chemin normalisé (ni `..`, ni `.`, ni composant vide, ni chemin absolu), préfixe
exact `{nom}-{version}/`, seuls les fichiers ordinaires et les répertoires (ni lien symbolique ou matériel, ni
périphérique, ni fichier creux), aucune entrée en double, 50 000 entrées et 512 Mio au plus. Tout autre cas est
refusé avec un motif lisible (archive tronquée ou invalide comprise). Le répertoire est ensuite renommé
atomiquement vers `vendor/<sha256>/` (adressé par contenu : un crate ne peut pas en écraser un autre), avec un
`.cargo-checksum.json` qui somme **chaque fichier** extrait, puis verrouillé en lecture seule. cargo revérifie
lui-même ces sommes : un fichier modifié après extraction est refusé (essai réel). Les crates de **tous** les
`Cargo.lock` de l'arbre (par exemple `catala-rust/Cargo.lock`) sont réunis, avec les mêmes contrôles ; un même
crate avec deux checksums différents est refusé. Un `path`, un
`workspace.members` ou un lien symbolique de la PR, même hors de l'arbre, n'a donc aucun effet sur le réseau. Pendant
les gates, ils ne peuvent lire que ce qui est monté dans le bac à sable, sans réseau.

Aucune suite de machines virtuelles. La CI nocturne (`--nightly`) rejoue les mêmes gates sur `origin/main` et ajoute
`cargo deny check advisories` sur une base d'avis fraîche : elle attrape un avis publié après la fusion.

**Catala.** La chaîne (`clerk`, compilateur, greffon) vient d'un `OPAMROOT` figé, fourni en **lecture seule** par la
variable d'environnement `CATALA_TOOLCHAIN` (chemin absolu ; `CATALA_SWITCH` nomme le switch, `default` par défaut).
S'il existe un fichier `*.catala_fr` et que la chaîne est absente ou invalide, la CI **échoue** : la ligne
`clerk test` du commentaire porte « ÉCHEC ». Sans fichier `.catala_fr` (répertoire `regles/` vide au démarrage), le
commentaire affiche « non lancé » : jamais un passage silencieux. Les fixtures volontairement fautives (`scripts/fixtures-taux/`, `scripts/fixtures-arrondis/`) portent le suffixe `.fixture` : ce ne sont pas des fichiers Catala pour `clerk` ni pour les contrôles. Les contrôles du dépôt (`controle_taux.py`, `controle_arrondis.py`) énumèrent les fichiers **suivis par git**, jamais le disque ; dans le bac à sable, `internal-ci.sh` monte la liste `git ls-tree -r -z <sha>` en lecture seule (`CI_FICHIERS_SUIVIS`), car le gitfile du worktree n'y pointe vers rien. Un fichier suivi sous `_build`, `_target` ou `_targets` fait échouer les deux contrôles.
La recette `just arrondis` (`scripts/controle_arrondis.py`, ADR-0008) appelle directement `catala dcalc` : elle lit `CATALA_TOOLCHAIN` et `CATALA_SWITCH` (même contrat que `clerk test`) ou, à défaut, `OPAMROOT` et `OPAMSWITCH` pour le développement local. `internal-ci.sh` monte la chaîne en lecture seule et passe ces variables à l'étape `just ci` comme à `clerk test` ; sans chaîne valide, la recette **échoue**, jamais un passage silencieux.

**Code engendré des règles.** `just regles-derive` (dans `just ci`) recompile `regles/` avec le backend de
`catala-rust/` dans un dossier temporaire et compare le résultat à `crates/paie-regles/src/gen/` ; sans chaîne Catala,
il **échoue**. `scripts/test_regles_rust.sh` prouve le refus sans chaîne, le refus d'un littéral ajouté à la main dans
`src/gen/` et l'acceptation de la copie intacte. Le contrôle « pas de taux en dur » exclut **uniquement**
`crates/paie-regles/src/gen/<module>.rs` : cette exclusion n'est acceptée que parce que `regles-derive` garantit que ce
code est exactement celui compilé à partir de `regles/`, que `controle_taux.py` contrôle à la source. Retirer
`regles-derive` de `just ci` impose de retirer l'exclusion.

La chaîne est acceptée par **liste blanche** : après `realpath`, elle doit être strictement sous
`${XDG_DATA_HOME:-~/.local/share}/libre-paie/catala/`. Ce préfixe ne doit passer par aucun lien symbolique (son
chemin résolu doit être son chemin écrit) et ne doit pas contenir `$HOME`. La chaîne ne doit être ni `$HOME`, ni un de ses ancêtres, ni
contenir ou être dans le dépôt ; tout son arbre doit appartenir à l'utilisateur ; elle ne doit contenir aucun fichier
d'identifiants reconnaissable (`.ssh`, `id_*`, `.netrc`, `credentials`, `hosts.yml`…). Un lien symbolique est résolu
avant la comparaison.

**Statut et commentaire.** Le statut `internal-ci` (`internal-ci/nightly` pour le nocturne) a pour description
`sha256=<SHA-256 du journal> hôte=<hôte> ; <couverture>` (140 caractères au plus ; le SHA-256 et l'hôte passent
en premier et ne sont jamais tronqués). Le journal est conservé sur l'hôte dans `.orch/ci-logs/`. Le commentaire de PR
donne le tableau des gates et, en cas d'échec, un extrait sans backticks (le texte vient de la PR).

**Codes de sortie.** 0 vert ; 1 échec des gates ; 2 erreur d'usage ou de configuration (par ex. `rust-toolchain.toml`
ou sources Cargo refusés, tête ou base mal formées) ; 3 erreur d'infrastructure (réseau coupé après réessais : statut
`error`, pas `failure`, et la file réessaie une fois) ; 4 (file de fusion) une autre file tourne ; **5 PR non autorisée**
(auteur ou fork, rien n'est récupéré, exécuté ni publié) ; **6 SHA divergent** (`--sha` différent de la tête, ou tête
absente d'origin).

## Modèle de confiance

### Barrière d'exécution (dépôt public)

`internal-ci.sh` lit la PR **une seule fois** (`gh api repos/<dépôt>/pulls/<n>`) : tête, base et auteur viennent du
même instantané. Il sort avec le code **5**, sans `git fetch`, sans bac à sable, sans statut ni commentaire, si :

- l'auteur de la PR n'est pas `OWNER`, `MEMBER` ou `COLLABORATOR` ; ou
- la tête vient d'un autre dépôt que le dépôt de base (fork, y compris un fork supprimé).

Seule exception : un commentaire d'un `OWNER` ou d'un `MEMBER` dont **une ligne vaut exactement**
`CI autorisée <sha40>`, avec `<sha40>` égal à la tête courante. L'autorisation ne vaut que pour ce commit : un nouveau
push en exige une nouvelle. Avant de la donner, relire **tout** le diff de ce SHA. La tête doit faire 40 caractères
hexadécimaux minuscules, la base doit être un nom de branche valide (`git check-ref-format --branch`) et la PR doit
viser ce dépôt.

`--sha <sha40>` : la CI refuse (code 6) si ce n'est pas la tête, puis extrait **ce commit exact** et publie le statut
dessus. Sans `--sha`, c'est la tête lue dans l'instantané, jamais relue ensuite.

### Bac à sable

Le code de la PR est **non fiable** : scripts de build cargo, proc-macros, tests, `just`, `clerk`. Il s'exécute dans
`bwrap` :

- environnement vidé (`--clearenv`), tous les espaces de noms séparés (`--unshare-all`), `--die-with-parent`,
  `--new-session` ;
- `/usr` et `/etc` en lecture seule ; ni `/sys`, ni `/boot`, ni `/dev/kvm` ; `/tmp`, `/home` et `/run` sont des
  `tmpfs` privés ;
- la chaîne Rust figée et `~/.cargo/bin` en lecture seule ; le worktree de la PR et un `target-ci/pr<N>/` dédié en
  écriture (vidé au **démarrage** et à la fin de chaque exécution, y compris le nocturne) ;
- un `CARGO_HOME` **de confiance, en lecture seule**, propre à l'exécution : il ne contient que le `config.toml` écrit
  par le script (source `crates-io` remplacée par le vendor `/vendor`, `net.offline = true`) et une copie jetable de
  la base d'avis (`advisory-dbs/`, inscriptible parce que `cargo-deny` y prend un verrou exclusif). Il n'y a **pas de
  `registry/`** : `/cargo-home/registry/src` n'existe pas dans le bac à sable (sonde). Le vendor est en lecture seule ;
  le cache partagé (`.orch/ci-cargo-home` : archives nommées par leur sha256, base d'avis) n'est jamais monté ;
- le `.cargo/` racine de la PR est masqué (`tmpfs`), et une cale `cargo` de confiance passe la source vendor par
  `--config`, qui l'emporte sur tout fichier de configuration, y compris un `sous-dossier/.cargo/config.toml` (sonde
  réelle). Les variables `CARGO_SOURCE_*` ne suffiraient pas : elles ne l'emportent pas sur une table `[source]`.
  Ce n'est **pas une frontière** : le code de la PR peut appeler un autre binaire `cargo` ou passer sa propre
  `--config`. Sans réseau, il ne lit alors que ce qui est monté ; seul le relecteur garantit que le vendor vérifié est
  bien celui qui sert (risque 4) ;
- aucun descripteur hérité : tous les descripteurs au-delà de 2 sont fermés avant `bwrap` ;
- **invisibles** : `~/.config` (donc le jeton `gh`), `~/.ssh`, `~/.cargo/credentials*`, le trousseau, D-Bus, tout agent
  SSH ;
- la chaîne Catala en lecture seule, au même chemin que sur l'hôte (un OPAMROOT n'est pas relocalisable) ;
- le fichier `.git` du worktree est en lecture seule : une PR qui le réécrirait (`gitdir:` vers un dépôt piégé,
  `core.fsmonitor`, hooks) ferait exécuter son code hors du bac à sable à la prochaine commande git ;
- avant le fetch, `cargo_sources.py check` (défense en profondeur ; la garantie vient du fetch qui n'interprète
  aucun manifeste) : analyse `tomllib`, hors du bac à sable, des fichiers de la PR lus comme données. Il refuse dans
  `Cargo.lock` toute source autre que `registry+https://github.com/rust-lang/crates.io-index` et toute clé inconnue ;
  dans chaque `Cargo.toml` et `.cargo/config*`, les clés `git`, `registry`, `registry-index` à toute profondeur, les
  tables `source`, `registries`, `registry`, `replace` et tout `patch` hors `crates-io` ; un lien symbolique, de
  l'UTF-8 ou du TOML invalide, un répertoire illisible (échec fermé) ;
- les **crates retirés** (yanked) sont contrôlés par le fetch de confiance, sur l'index fixe `index.crates.io`, selon
  `advisories.yanked` du `deny.toml` de main (`deny` refuse, `warn` avertit) : hors ligne, `cargo deny check` ne le
  peut plus et n'émet qu'un avertissement `index-failure` ;
- gates : réseau coupé, `cargo deny` forcé en `--offline` par une cale ;
- `rust-toolchain.toml` est contrôlé par la PR et rustup honore les toolchains `path = "/abs/dir"` : le fichier est
  validé strictement avant tout appel (seules les clés `channel`, `components`, `targets`, `profile` ; canal et
  composants à jeu de caractères sûr ; pas de lien symbolique), chaque appel rustup extérieur nomme le canal validé et
  part d'un répertoire neutre, et le bac à sable reçoit `RUSTUP_TOOLCHAIN` fixé à ce canal ;
- seul le script, hors du bac à sable, parle à GitHub (statut, commentaire, issue nocturne) ; les journaux passent par
  un tube, de sorte que le bac à sable ne peut ni tronquer ni réécrire le journal dont le SHA-256 est publié ;
- le worktree et le `target` de la PR sont supprimés en sortie ; un verrou par PR interdit deux exécutions
  simultanées sur la même PR ;
- la file de fusion lance la CI avec le script de **main** (elle se place sur `main`, le met à jour, puis l'exécute) :
  une PR ne peut pas modifier le script qui la juge. Elle peut en revanche modifier `justfile` et les tests (voir
  les risques).

### Barrière de revue et SHA unique

Seuls comptent les commentaires et revues dont l'auteur est `OWNER`, `MEMBER` ou `COLLABORATOR` (le dépôt est public)
et qui commencent par « Revue indépendante » ; le **dernier** fait foi. La description de la PR ne compte jamais.

- **Verdict** : la **dernière ligne non vide** du corps, comparée exactement (seuls les blancs en bord de ligne sont
  ignorés) à `APPROUVÉ` ou `CHANGEMENTS DEMANDÉS`. Tout le reste (gras, ponctuation, minuscules, forme Unicode
  décomposée, caractère de largeur nulle ou bidi, bloc de code, post-scriptum après le verdict, ancien vocabulaire
  `NON APPROUVÉ` / `MODIFICATIONS DEMANDÉES`) compte comme un refus. Un mot-clé cité plus haut dans le corps ne
  compte jamais.
- **SHA** : le corps porte exactement une ligne `SHA : <sha40>`, le commit relu.
- **Un seul SHA** : `merge-queue.sh` lit la tête une fois. Il exige SHA approuvé = tête, lance
  `internal-ci.sh <pr> --sha <tête>` (qui teste ce commit exact et publie le statut dessus), relit la PR après la CI
  (tête et revue inchangées), puis fusionne avec `--match-head-commit <tête>`. Toute divergence interdit la fusion.
  La file n'accepte qu'une PR qui vise `main`.
- **update-branch** : si la PR n'est pas à jour avec `main`, la file demande `gh pr update-branch` puis **s'arrête** :
  la tête a changé, personne n'a relu ce commit de fusion, l'approbation ne vaut plus. Une nouvelle revue sur le
  nouveau SHA est nécessaire. C'est le prix à payer : une PR peut demander plusieurs revues si `main` avance
  vite.

## Risques résiduels

1. **Le statut n'est pas une preuve.** `internal-ci` est un statut de commit ordinaire : tout détenteur d'un jeton
   `repo:status` (aujourd'hui, le `gh` d'un mainteneur) peut le poser sur n'importe quel commit. La protection de branche
   prouve « quelqu'un qui a un jeton a dit vert », pas « ce script a tourné ». Atténuation (action d'un mainteneur) :
   publier depuis un compte robot ou une GitHub App limitée à `statuses:write`, pour que le jeton personnel d'un mainteneur
   ne soit jamais sur l'hôte de CI, et exiger cette identité.
2. **Noyau partagé.** Une évasion de `bwrap` ou du noyau annule tout le bac à sable.
3. **Caches persistants.** Pendant les gates, aucun cache partagé n'est visible : le `CARGO_HOME` est propre à
   l'exécution et en lecture seule, le vendor est extrait à chaque exécution et en lecture seule, `target-ci/pr<N>/`
   est vidé au démarrage et à la fin. Le cache partagé ne contient que des archives nommées par leur sha256, revérifié
   à chaque usage, et la base d'avis, écrite par `cargo-deny` de confiance. Le vendor est neuf à chaque exécution,
   chaque crate dans son propre `vendor/<sha256>/`, et cargo revérifie la somme de chaque fichier.
4. **La PR définit ses propres gates.** `justfile`, tests et scripts viennent de la PR : « vert » veut dire « les
   gates de la PR passent ». Le relecteur doit examiner toute modification de `justfile`, `scripts/`, `deny.toml`,
   `.cargo/`, `rust-toolchain.toml`, `Cargo.toml` et des harnais de test.
5. **Exfiltration par le commentaire.** Ce que le bac à sable lit peut finir dans l'extrait publié sur la PR, et le
   dépôt est public : aucune donnée réelle ni secret ne doit être lisible par le bac à sable. L'extrait est limité à
   40 lignes de 300 caractères, sans backticks, sans caractères de contrôle ni de format Unicode (ANSI, bidi, largeur
   nulle) et sans UTF-8 invalide.
6. **Réseau pendant le fetch.** Seul du code de confiance a le réseau, et seulement vers des adresses fixes :
   `static.crates.io` et `index.crates.io` (aucune redirection suivie), et les `db-urls` du `deny.toml` de **main**
   pour la base d'avis. Aucun manifeste de la PR n'est interprété à ce moment : ni `cargo fetch`, ni `cargo metadata`.
   La PR ne choisit que les triplets (nom, version, checksum) de son `Cargo.lock`, validés par expression régulière
   et insérés dans l'URL fixe. Le fetch tourne sur le réseau de l'hôte, sans espace de noms dédié. Restent :
   - la confiance dans crates.io, dans TLS et dans le magasin de certificats de l'hôte ;
   - les `db-urls` de main sont relues en revue (risque 4) ; une modification malveillante de `deny.toml` fusionnée
     sur main ferait cloner un dépôt git choisi par son auteur, depuis l'hôte ;
   - `pasta` a été abandonné : avec `--no-map-gw`, il fermait le loopback de l'hôte mais laissait joignables le
     réseau local et l'adresse LAN de l'hôte. Il n'apporterait plus rien, puisque plus aucune entrée de la PR ne
     désigne d'adresse.
7. **Approbation liée au SHA, pas à une personne.** La revue porte `SHA : <sha40>` et la file exige que ce SHA soit
   celui qui est testé puis fusionné : un push après la revue la rend caduque. Restent : la revue peut ne pas avoir lu
   ce que le SHA contient vraiment (le relecteur doit relire le diff de ce commit exact) ; tout compte `MEMBER` ou
   `COLLABORATOR` peut poster une revue ; après un `update-branch`, une nouvelle revue est obligatoire.
8. **Compte partagé.** Tous les agents utilisent un seul compte GitHub : la barrière distingue des messages, pas des
   personnes. Un agent compromis peut écrire `CI autorisée <sha>` ou une revue approuvante.
9. **Chaîne Catala.** `CATALA_TOOLCHAIN` est fournie par l'opérateur, en liste blanche sous un préfixe dédié ; son
   contenu s'exécute dans le bac à sable. La recherche de fichiers d'identifiants n'est qu'un garde-fou : figer et
   vérifier l'empreinte de la chaîne reste une action d'un mainteneur.
10. **Barrière d'exécution manuelle.** Un opérateur qui lance la CI sur sa propre copie de travail, hors du script,
    contourne la barrière. Le script refuse un auteur extérieur, mais ne protège pas d'un `cargo test` lancé à la main
    sur une branche de fork.

## Usage

```
scripts/internal-ci.sh <pr> [--sha <sha40>] [--dry-run] [--no-post]   # CI d'une PR
scripts/internal-ci.sh --nightly [--no-post]          # CI de main
scripts/merge-queue.sh <pr>...                        # revue, mise à jour, CI, fusion en squash
```

- `--sha` fixe le commit testé (la file le passe toujours) ; code 6 s'il n'est pas la tête.
- `CI_CRATES_URL`, `CI_INDEX_URL` : réservées aux tests (miroir `file://`) ; toute autre URL que celle de crates.io
  est refusée.
- Prérequis du fetch sur l'hôte : `python3` 3.12 ou plus (`tomllib`, `tarfile` avec `filter="data"`).
- `--dry-run` affiche le plan (y compris la présence de la chaîne Catala) sans rien lancer ni publier.
- `--no-post` exécute tout mais ne publie ni statut ni commentaire.
- Prérequis sur l'hôte : `bwrap`, `rustup`, `just`, `cargo-deny`, `gh` connecté, `git`, `flock`, `jq`, `python3` (3.12 ou plus).
- La file ne tourne qu'une à la fois (`flock` global sur `$MERGE_QUEUE_LOCK`, par défaut
  `${XDG_RUNTIME_DIR:-/tmp}/libre-paie-merge-queue.lock`) ; une seconde sort avec le code 4. Elle fusionne avec
  `gh pr merge --squash --match-head-commit <sha>` : le SHA approuvé, testé et fusionné est le même.
- Le nocturne se lance depuis un timer systemd utilisateur (`ExecStart=<dépôt>/scripts/internal-ci.sh --nightly`,
  avec `CATALA_TOOLCHAIN` dans l'environnement de l'unité) ; en cas d'échec, il ouvre ou commente l'issue
  « Échec de la CI interne nocturne <date> ».

### Tests des scripts

```
scripts/test-merge-queue.sh           # file : verdict strict, corps piégés, SHA unique, update-branch, verrou
scripts/test-internal-ci-retry.sh     # CI : barrière d'exécution, --sha, sources, CARGO_HOME, fd, extrait, Catala
scripts/test-internal-ci-sandbox.sh   # essai RÉEL : vrai bwrap, sondes dans le bac à sable, PR factice locale
```

Le dernier saute (code 0, « SAUT ») si un outil ou le réseau manque. Aucun ne touche GitHub.

## Réglages du dépôt (à appliquer par un mainteneur)

Ces commandes ne sont PAS appliquées par la CI. `internal-ci` ne peut être exigé qu'une fois posé au moins une fois
(GitHub l'accepte quand même par son nom) ; à lancer dans cet ordre.

```sh
# 1. Fusion en squash uniquement, branches supprimées après fusion, message de squash = titre de la PR seul
gh api -X PATCH repos/nudibranches-tech/libre-paie \
  -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false \
  -F delete_branch_on_merge=true -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=BLANK

# 2. Protection de main : statut internal-ci requis et à jour, historique linéaire, pas de force-push,
#    pas de suppression, pas de contournement par les administrateurs
gh api -X PUT repos/nudibranches-tech/libre-paie/branches/main/protection --input - <<'JSON'
{
  "required_status_checks": { "strict": true, "contexts": ["internal-ci"] },
  "enforce_admins": true,
  "required_pull_request_reviews": null,
  "restrictions": null,
  "required_linear_history": true,
  "allow_force_pushes": false,
  "allow_deletions": false
}
JSON
```

`required_pull_request_reviews` reste à `null` : tous les agents partagent un compte, et GitHub interdit d'approuver
sa propre PR ; la revue est la barrière de `merge-queue.sh`. Annulation : `gh api -X DELETE
repos/nudibranches-tech/libre-paie/branches/main/protection`.

## Choix propres à ce dépôt

| Choix | Raison |
|---|---|
| Pas de suites VM, de cache k8s, de cache SoftHSM, de `/dev/kvm`, de `/boot` | libre-paie n'a ni image ni VM |
| `/usr` en lecture seule et pas de `/sys` | aucun test noyau ni VM |
| Pas de modes `--full`/`--fast` | une seule politique : `just ci` (+ `clerk test`) |
| `clerk test`, chaîne Catala en lecture seule via `CATALA_TOOLCHAIN`, absence = échec | ADR-0003 |
| Nocturne : `just ci` + `cargo deny check advisories` ; pas de qualification, de fuzz ni d'`audit` ; pas de `NIGHTLY_REF`, ni de déploiement de site | non applicables à ce stade ; `NIGHTLY_REF` réduit la surface |
| Barrière de revue en français : dernière ligne `APPROUVÉ` ou `CHANGEMENTS DEMANDÉS`, ligne `SHA : <sha40>` | tout est en français ; dépôt public |
| **Barrière de revue : filtre sur `authorAssociation`** (`OWNER`/`MEMBER`/`COLLABORATOR`) | le dépôt est public : n'importe qui peut commenter |
| **Barrière d'exécution** dans `internal-ci.sh` (auteur, fork, `CI autorisée <sha40>`), codes 5 et 6 | dépôt public : le code d'un tiers ne s'exécute pas sans autorisation |
| SHA unique approuvé = testé = fusionné ; arrêt après `update-branch` | dépôt public : une approbation non liée se contourne par un push |
| Fetch de confiance sans `cargo` (crates par URL fixe et sha256, vendor), `deny.toml` de main, gates sur un `CARGO_HOME` de confiance en lecture seule | dépôt public : aucun manifeste d'un tiers ne doit être interprété avec le réseau |
| Union des crates de tous les `Cargo.lock` de l'arbre (racine, `catala-rust/`…) | `catala-rust/` a son propre verrou ; sans l'union, son build hors ligne échouerait |
| Chaîne Catala en liste blanche sous `$XDG_DATA_HOME/libre-paie/catala/` | une liste noire laissait passer `$HOME` |
| `merge-queue.sh` valide que chaque argument est numérique | l'argument finit dans un `git`/`gh` |
| Dépôt `nudibranches-tech/libre-paie` (surchargeable par `CI_REPO` / `MQ_REPO` pour les tests) | |
| Labels de l'issue nocturne : `type:bug,priorite:haute,zone:outillage` | labels de ce dépôt |
| Statut : `sha256=… hôte=… ; couverture` | l'hôte doit y figurer |
