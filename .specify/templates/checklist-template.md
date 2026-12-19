# [TYPE DE LISTE] Liste de contrôle : [NOM DE LA FONCTIONNALITÉ]

**Objectif** : [description brève de ce que couvre cette liste]
**Créée le** : [DATE]
**Fonctionnalité** : [lien vers spec.md ou la documentation concernée]

**Note** : cette liste personnalisée est générée par la commande `/speckit-checklist` à partir du contexte et des exigences de la fonctionnalité.
**Propriété de la revue** : cette liste est un artefact de revue de la qualité des exigences, tenu par le relecteur. Coche un point `[x]` uniquement quand le relecteur juge le critère de qualité satisfait.
**Sens des marqueurs** : `[x]` signifie que le critère a été relu et satisfait pour la qualité des exigences. Cela ne signifie pas que l'implémentation est terminée.

<!--
  ============================================================================
  IMPORTANT : les points ci-dessous sont des EXEMPLES, donnés à titre d'illustration.

  La commande /speckit-checklist DOIT les remplacer par de vrais points fondés sur :
  - la demande précise de l'utilisateur
  - les exigences de spec.md
  - le contexte technique de plan.md
  - les détails d'implémentation de tasks.md

  NE CONSERVE PAS ces exemples dans le fichier généré.
  Pour toute règle de paie : vérifier la présence de la source juridique
  (article, date de consultation), l'absence de taux en dur et la revue
  juridique indépendante.
  ============================================================================
-->

## [Catégorie 1]

- [ ] CHK001 Premier point, avec une action claire
- [ ] CHK002 Deuxième point
- [ ] CHK003 Troisième point

## [Catégorie 2]

- [ ] CHK004 Autre point de catégorie
- [ ] CHK005 Point avec critères précis
- [ ] CHK006 Dernier point de cette catégorie

## Notes

- Coche un point `[x]` seulement après que la revue a confirmé que le critère de qualité est satisfait
- Laisse les points non cochés tant qu'ils demandent une clarification, une correction ou l'évaluation du relecteur
- `/speckit-implement` lit l'état des cases comme une porte et ne doit pas modifier les marqueurs
- `checklists/requirements.md` a son propre cycle de vie, tenu par `/speckit-specify` et `/speckit-clarify`
- Ajoute des commentaires ou des constats en ligne
- Ajoute des liens vers les ressources ou la documentation utiles
- Les points sont numérotés séquentiellement pour s'y référer facilement
