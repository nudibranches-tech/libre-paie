# Fiche de classification : explication du bulletin (F1)

Analyse de conception, **pas un avis juridique** (voir `docs/securite/ia-mcp-menaces.md`, « AI Act »). Décisions : [ADR-0024](../../adr/ADR-0024-explication-bulletin-ia.md).

| Question | Réponse | Pourquoi |
|---|---|---|
| Évalue-t-elle une personne ? | Non | Elle reformule les lignes d'un bulletin déjà calculé. Les mots d'évaluation (performance, comportement, compétence, mérite…) rejettent la réponse (`sec_ia_sujet_interdit_rejete`). |
| Profile-t-elle ? | Non | Une seule paie à la fois, sans historique ni comparaison avec d'autres salariés ; aucun identifiant de personne dans l'entrée. |
| Déduit-elle une donnée sensible ? | Non | Les lignes qui révèlent un état de santé n'entrent jamais dans un prompt (`sec_ia_rubrique_sante_hors_prompt`) ; les mots de santé rejettent la réponse, sauf ceux du libellé d'une cotisation expliquée (« maladie » pour la cotisation maladie). |
| Décide-t-elle ou calcule-t-elle ? | Non | Le modèle n'écrit aucun nombre ; les valeurs sont insérées par le code depuis le bulletin, et chaque nombre affiché est vérifié présent sur la ligne. |
| Transparence (art. 50) | Oui | Mention visible « Texte généré par une IA locale, les montants font foi sur le bulletin. » et pastille « IA » sur chaque ligne générée. |
| Supervision humaine | Oui | Texte réservé aux rôles du cabinet ; le salarié, l'employeur et le manager lisent l'explication du logiciel. Journal d'audit de chaque appel. |

**Classement retenu** : risque limité (aide à la compréhension, sans décision sur une personne).
