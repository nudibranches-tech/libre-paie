# Spécification : paramètres de 2027

**Issues** : « Paramètres 2027 : inventaire, saisie des valeurs publiées et échec fermé du reste » ; question liée « RGDU 2027 : SMIC de référence et dérogation de branche » ; suivi « Paramètres 2027 à saisir à parution ». **Zone** : `referentiel`.

## Contexte

Le premier client paie en janvier 2027. Le bulletin de référence 11 (janvier 2027) échoue fermé : un paramètre du pipeline n'a pas de valeur au 31/01/2027. Personne ne sait s'il est le seul, ni quels autres paramètres du référentiel s'arrêtent au 31/12/2026.

## Histoires

### H1 : inventaire (priorité haute)
En tant que mainteneur, je sais quels paramètres n'ont pas de valeur au 01/01/2027, pourquoi, et quel texte les fixera.

Critères :
1. La liste des paramètres nationaux et conventionnels sans valeur au 01/01/2027 ou au 31/01/2027 est figée par un test ; elle change seulement avec une saisie.
2. Pour chaque absence : le texte attendu et sa date probable de parution (issue `type:action-humaine`).

### H2 : saisie de ce qui est publié (priorité haute)
Chaque valeur 2027 dont le texte est publié au 20/12/2026 est saisie : effet au 01/01/2027, `publie_le` à la date de publication du texte, `saisi_le` à l'instant de la saisie, source primaire citée, `non_validee` (la validation revient à un relecteur indépendant). Une valeur déduite d'un texte (produit, quotient, arrondi écrit par le texte) le dit dans sa source.

Critères :
1. Test `regle_*` à attendu tiré de la source, sur janvier 2027.
2. Aucune valeur de 2026 reconduite par défaut ; aucune valeur sans texte publié.

### H3 : état honnête de janvier 2027 (priorité haute)
Une paie de janvier 2027 lue après la saisie échoue fermé, et le test dit exactement sur quels paramètres ; un contrôle positif prouve qu'il n'en manque pas d'autre.

## Hors périmètre
- Trancher le SMIC de référence 2027 de la RGDU : lecture ambiguë (décret n° 2026-1037, art. 1er, II, 1° et art. 3, II ; décret n° 2026-509, art. 2), décision du mainteneur ; échec fermé d'ici là.
- Dérogation de branche de CSS D. 241-7, II bis (minimum Syntec à la place du SMIC) : pas de paramètre ni de règle, arrêté de D. 241-6 non publié.
- Validation des valeurs (relecture indépendante, puis humaine).
