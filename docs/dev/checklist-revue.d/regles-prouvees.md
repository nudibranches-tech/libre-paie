# Règle prouvée (ADR-0021)

- **Énoncé borné** : la ligne de `CONFORMITE.md` dit ce qui est prouvé (taux, assiette, plafond, seuil, formule, dates d'effet) et ce qui ne l'est pas. Un comportement qui repose sur une lecture (cumuls, prorata, arrondi) n'est pas dans l'énoncé tant que sa source n'est pas lue.
- **Attendu tiré de la source** : le chiffre du test est celui du texte cité, pas celui du référentiel ni une sortie du moteur. Le relecteur rouvre la source et refait un cas.
- **Aucun arrondi non sourcé** : le test n'attend un montant que si le produit de l'assiette par le taux tombe juste au centime ; sinon il vérifie l'assiette et le taux. Vérifie-le en rejouant le fichier `regles_prouvees.rs` avec l'arrondi au centime remplacé par une troncature : il doit rester vert.
- **Cas limite** : le seuil ou le plafond pile, un centime de part et d'autre, le premier et le dernier jour d'effet.
- **Mutations** : un taux, un seuil et un arrondi sourcé changés (dans le référentiel et dans la règle) font échouer le test `regle_*` de la ligne. Le journal est joint à la PR.
- **Validation d'une valeur** : le commentaire du bloc `[[validation]]` cite le texte lu (identifiant, article, date du Journal officiel) ; le relecteur n'est pas l'auteur de la saisie ; `primaire = true` n'est jamais posé sur la foi du BOSS, du BOFiP, d'urssaf.fr, d'un éditeur ou d'un organisme qui recouvre la cotisation sans la fixer.
- **Garde** : toute nouvelle règle de la garde de `CONFORMITE.md` a son refus dans `crates/paie-moteur/tests/conformite.rs` ; la colonne « Recalcul et revue » ne cite que des revues rendues.
