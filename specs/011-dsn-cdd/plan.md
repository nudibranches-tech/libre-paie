# Plan : CDD dans la DSN mensuelle d'essai

**Spec** : `specs/011-dsn-cdd/spec.md` ; décision : ADR-0023.

## Conception
```mermaid
flowchart LR
  F[Écran : contrat au sens DSN<br/>nature, fin prévisionnelle, motif] --> V{{valider_salarie_dsn<br/>table : natures et motifs admis}}
  V --> D[(Données déclaratives<br/>document chiffré)]
  D --> A{{salarie_entree}}
  A --> G[paie-dsn : verifier_terme<br/>S21.G00.40.010 et .021]
  A --> P[paie-dpae : S21.G00.40.010]
```
- `paie-dsn` : `ContratEntree` reçoit `fin_previsionnelle` et `motif_recours` (facultatifs à la désérialisation, sans défaut : leur absence est un refus pour un CDD). La table `[contrat]` porte trois listes fermées vérifiées au chargement : natures à fin prévisionnelle (`CCH-12`), natures à terme admises (`02`), motifs admis (`01`, `02`, `12`, `13`). `verifier_terme` refuse avant toute écriture ; `Contrat::noeud` émet `.010` et `.021` à leur place.
- Serveur : `Regles` porte les règles du contrat de la table ; deux champs sur l'écran du salarié (date, liste des motifs admis sans présélection) ; stockés parmi les codes du contrat (pas de migration).
- DPAE : la fin prévisionnelle vient des données déclaratives, comme la DSN.

## Constitution
| Principe | Application |
|---|---|
| 1. Règle prouvée | Aucune règle de calcul. Format et place des rubriques : test à attendu écrit depuis le cahier (`regle_dsn_cdd_fin_previsionnelle_et_motif_de_recours`). |
| 2. Pas de seuil en dur | Listes de codes dans la table de correspondance (données sourcées, `non_validee`). |
| 3, 4. IA | Aucune. |
| 5. Multi-tenant | `tenant_cdd_d_un_autre_cabinet`, `tenant_pg_cdd_dsn_et_dpae`, avec contrôles positifs. |
| 6. Pas de donnée réelle | Données fictives des tests existants (identifiants déjà prouvés absents des registres). |
| 7. Honnêteté | `STATUS.md`, `CONFORMITE.md` : périmètre fermé et question ouverte. |
| 8. Échec fermé | Toute donnée manquante ou hors liste : refus ; avertissement qui interdit le réel pour tout CDD. |

## Sources
- Cahier technique DSN CT2027.1.3 (P27V01), bloc S21.G00.40 : définitions de `.010` et `.021`, contrôles `S21.G00.40.010/CCH-11`, `CCH-12`, `S21.G00.40.021/CCH-12`, `CCH-13`, `SIG-11` (consulté le 2026-12-23, données factuelles seulement).
- C. trav. art. L1242-2 (LEGIARTI000037312980), L1243-8 (LEGIARTI000006901219), L5422-12 (LEGIARTI000052437203) : DILA LEGI, dump du 2026-11-08 et incrémentaux, consultés le 2026-12-23.
