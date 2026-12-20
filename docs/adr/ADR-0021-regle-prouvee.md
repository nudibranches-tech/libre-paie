# ADR-0021 : ce qu'est une règle prouvée

- Statut : proposée.
- Complète la constitution (principe 1), l'ADR-0007 et l'ADR-0009.
- Contexte : `CONFORMITE.md` ne listait aucune règle prouvée. Un test interdisait toute ligne tant que le module `Arrondis` était non validé, parce que tout montant d'un bulletin passe par un arrondi au centime qu'aucun texte lu ne fixe. Cette garde protégeait d'une surdéclaration, mais elle empêchait aussi de prouver ce qui peut l'être : un taux, une assiette, un plafond, un seuil, une date d'effet.

## Décision

### 1. Une règle prouvée est un énoncé borné
Une ligne de la section « Règles prouvées » de `CONFORMITE.md` énonce **ce qui est prouvé** (taux, assiette, plafond, seuil, formule, dates d'effet) et **ce qui ne l'est pas**. Elle porte :
- la source primaire et sa date de consultation ;
- un ou plusieurs tests `regle_*` de `crates/paie-moteur/tests/regles_prouvees.rs` ou de `crates/paie-referentiel/tests/regles_prouvees.rs`, dont l'attendu est calculé à la main **à partir de la source**, jamais à partir du référentiel ni du moteur, avec au moins un cas limite ;
- un recalcul par un relecteur indépendant et une revue juridique `conforme`.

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
- le document de l'organisme qui **fixe** la valeur : circulaire de l'Agirc-Arrco, texte de l'Unédic.

Ne sont pas primaires : le BOSS (doctrine opposable, que l'on cite sans la copier et qui ne remplace pas le texte), les fiches de service-public.gouv.fr et d'urssaf.fr, les éditeurs. Une valeur lue seulement là reste à relire.

Les textes sous licence ouverte sont capturés dans `fixtures/sources/` avec leur identifiant et leur date ; les autres sont cités (titre, date, adresse), jamais copiés.

### 4. Validation d'une valeur du référentiel
L'ADR-0009 admet qu'un agent relecteur, distinct de l'auteur de la saisie, valide une valeur. Cette ADR précise :
- `primaire = true` exige une source primaire au sens du point 3, citée dans le commentaire qui précède le bloc `[[validation]]` (identifiant du texte, article, date du Journal officiel) ;
- un agent ne valide jamais une valeur qu'il a saisie, et l'auteur d'une PR ne fait pas valider ses saisies par un agent qu'il dirige sans que celui-ci relise lui-même la source ;
- la validation par un agent ne remplace pas la relecture humaine : avant la première paie réelle, un mainteneur relit les valeurs utilisées (issue `type:action-humaine` « Relecture humaine des valeurs du référentiel »).

### 5. Garde automatique
Le test `conformite_concorde_avec_le_statut_des_regles` vérifie que :
- chaque test cité par une ligne de « Règles prouvées » existe dans l'un des deux fichiers `regles_prouvees.rs`, et que chaque test `regle_*` de ces fichiers est cité par une ligne ;
- tant que `Arrondis` est NV, la section dit que l'arrondi au centime est hors de la preuve ;
- les lignes de « Règles vérifiées sur des cas » portent toujours le statut de `regles/README.md`.

## Conséquences
- `CONFORMITE.md` distingue trois niveaux : règle prouvée (énoncé borné), règle vérifiée sur des cas, écart connu.
- Prouver une règle ne dit rien du bulletin entier : les règles NV et les écarts connus restent listés.
- Le coût : chaque règle prouvée demande un cas dont les produits tombent juste, donc des contrats et des salaires de test choisis pour cela.
