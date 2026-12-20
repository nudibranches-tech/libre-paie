# ADR-0021 : ce qu'est une règle prouvée

- Statut : acceptée (décision du responsable technique, prise avec la PR qui l'applique).
- Complète la constitution (principe 1), l'ADR-0007 et l'ADR-0009.
- Contexte : `CONFORMITE.md` ne listait aucune règle prouvée. Un test interdisait toute ligne tant que le module `Arrondis` était non validé, parce que tout montant d'un bulletin passe par un arrondi au centime qu'aucun texte lu ne fixe. Cette garde protégeait d'une surdéclaration, mais elle empêchait aussi de prouver ce qui peut l'être : un taux, une assiette, un plafond, un seuil, une date d'effet.

## Décision

### 1. Une règle prouvée est un énoncé borné
Une ligne de la section « Règles prouvées » de `CONFORMITE.md` énonce **ce qui est prouvé** (taux, assiette, plafond, seuil, formule, dates d'effet) et **ce qui ne l'est pas**. Elle porte :
- la source primaire et sa date de consultation ;
- un ou plusieurs tests `regle_*` de `crates/paie-moteur/tests/regles_prouvees.rs` ou de `crates/paie-referentiel/tests/regles_prouvees.rs`, dont l'attendu est calculé à la main **à partir de la source**, jamais à partir du référentiel ni du moteur, avec au moins un cas limite ;
- les **paramètres du référentiel** dont l'énoncé dépend, nommés dans la ligne : chacun est `validee`, c'est-à-dire relu sur la source primaire (points 3 et 4). Une ligne dont un paramètre redevient `non_validee` quitte la section ;
- un recalcul par un relecteur indépendant et une revue juridique `conforme` ; la colonne « Recalcul et revue » ne cite que des revues rendues, avec leur date.

Une règle sortie de la preuve (divergence, source devenue inaccessible, question ouverte) quitte la section.

### 2. L'arrondi au centime reste hors de toute preuve
Tant qu'aucune source ne fixe l'arrondi d'une ligne (question juridique « Arrondi au centime des lignes du bulletin : aucun texte ne fixe la règle »), le module `Arrondis` reste NV et :
- un test de règle prouvée n'attend un **montant** que si le produit de l'assiette par le taux tombe juste au centime ; sinon il vérifie l'assiette et le taux ;
- les tests des règles prouvées doivent rester verts quand on remplace l'arrondi au centime par un autre (troncature) : cette mutation est rejouée à chaque ajout de règle, et son résultat va dans la PR ;
- un arrondi qu'un texte fixe est une règle comme une autre (coefficient de la RGDU au dix-millième, CSS D. 241-7 II).

**Aucun bulletin ne devient émissible par cette décision** : l'émissibilité dépend toujours du tableau « État des règles » de `regles/README.md` et du statut des valeurs du référentiel (ADR-0007).

### 3. Source primaire
Sont primaires :
- le Journal officiel et les textes consolidés, lus dans les **données ouvertes de la DILA** (bases JORF, LEGI et KALI), qui sont les données publiées par Légifrance ; le site Légifrance refuse les robots, la DILA publie les mêmes textes sous Licence Ouverte 2.0 ;
- le **Bulletin officiel des conventions collectives** (BOCC), diffusé par la DILA sous Licence Ouverte 2.0, pour un texte conventionnel que la base KALI ne porte pas encore : c'est la publication à laquelle renvoie l'arrêté d'extension. Le texte est relu dans KALI dès qu'il y est consolidé, avec les réserves et exclusions de l'arrêté ;
- le document de l'organisme qui **fixe** la valeur : circulaire de l'Agirc-Arrco pour les taux du régime, convention d'assurance chômage agréée.

Ne sont pas primaires : le BOSS et le BOFiP (doctrine opposable, que l'on cite sans la copier et qui ne remplace pas le texte), les fiches de service-public.gouv.fr et d'urssaf.fr, les éditeurs, et le document d'un organisme qui **recouvre** une cotisation sans la fixer (l'Agirc-Arrco pour l'Apec, l'Unédic pour l'AGS). Une valeur lue seulement là reste à relire, et **elle n'est pas `validee`** : sa relecture porte `primaire = false`.

Les textes sous licence ouverte sont capturés dans `fixtures/sources/` avec leur identifiant et leur date ; les autres sont cités (titre, date, adresse), jamais copiés.

### 4. Validation d'une valeur du référentiel
L'ADR-0009 admet qu'un agent relecteur, distinct de l'auteur de la saisie, valide une valeur. Cette ADR précise :
- `primaire = true` exige une source primaire au sens du point 3, citée dans le commentaire qui précède le bloc `[[validation]]` (identifiant du texte, article, date du Journal officiel) ;
- un agent ne valide jamais une valeur qu'il a saisie ; le relecteur ouvre lui-même la source, il ne valide pas sur la foi de l'auteur ;
- les relectures antérieures à cette ADR qui portaient `primaire = true` sur la foi d'une source non primaire sont requalifiées par un nouveau bloc `primaire = false` (une entrée n'est jamais modifiée) : la valeur redevient `non_validee` jusqu'à sa relecture sur le texte ;
- la validation par un agent ne remplace pas la relecture humaine : avant la première paie réelle, un mainteneur relit les valeurs utilisées (issue `type:action-humaine` « Relecture humaine des valeurs du référentiel »).

### 5. Garde automatique
La vérification est une fonction pure (`crates/paie-moteur/tests/conformite.rs`), rejouée sur les fichiers du dépôt et sur des textes mutés (un refus par règle). Elle refuse :
- une ligne de « Règles prouvées » sans énoncé, sans source primaire, sans date de consultation au format `AAAA-MM-JJ`, sans « hors de la preuve » ou sans recalcul et revue (cellule vide ou « (aucune) ») ;
- une ligne sans test, qui cite un test absent, ou dont tous les tests portent déjà une autre ligne (aucun test propre) ; un test `regle_*` des fichiers `regles_prouvees.rs` qu'aucune ligne ne cite ;
- un test qui ne s'exécute pas : `#[ignore]`, `#[cfg]`, fonction `regle_*` sans `#[test]` ;
- une ligne qui ne nomme aucun paramètre du référentiel, ou dont un paramètre est inconnu ou a une valeur `non_validee` ;
- une ligne qui porte NV sans que son champ d'application le soit dans `regles/README.md`, ou l'inverse ; un champ d'application inconnu ;
- tant que `Arrondis` est NV, une section qui ne dit pas que l'arrondi au centime est hors de la preuve.

Elle ne juge pas le fond : qu'un test prouve bien l'énoncé de sa ligne reste à la charge du relecteur.

## Conséquences
- `CONFORMITE.md` distingue trois niveaux : règle prouvée (énoncé borné), règle vérifiée sur des cas, écart connu.
- Prouver une règle ne dit rien du bulletin entier : les règles NV et les écarts connus restent listés.
- Le coût : chaque règle prouvée demande un cas dont les produits tombent juste, donc des contrats et des salaires de test choisis pour cela.
