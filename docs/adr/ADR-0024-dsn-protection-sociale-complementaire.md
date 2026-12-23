# ADR-0024 : DSN de la protection sociale complémentaire et du forfait social

- Statut : proposée. Répond à l'issue « DSN : déclarer la protection sociale complémentaire et le forfait social » et à `specs/012-dsn-protection-sociale/`.
- Précise : [ADR-0010](ADR-0010-dsn-catalogue-et-correspondance.md), [ADR-0022](ADR-0022-saisie-declarative-et-dpae-dans-le-serveur.md).

## Contexte
La prévoyance, les frais de santé et le forfait social étaient calculés mais classés `non_declaree` : DSN d'essai seulement. Le cahier technique CT2027.1.3 (§ 2.2.4) décrit leur déclaration aux organismes complémentaires ; le tableau d'équivalence DI/DA de l'Urssaf décrit celle du forfait social.

## Décision
```mermaid
flowchart TB
  E[Établissement S21.G00.11] --> A1[S21.G00.15 adhésion prévoyance id 1]
  E --> A2[S21.G00.15 adhésion santé id 2]
  C[Contrat S21.G00.40] --> F1[S21.G00.70 affiliation id 1 → adhésion 1]
  C --> F2[S21.G00.70 affiliation id 2 → adhésion 2]
  V[Versement S21.G00.50] --> B1[S21.G00.78 base 31, 0.00, affiliation 1]
  B1 --> K1[S21.G00.79 composants 11 et 24 : assiettes T1, T2]
  B1 --> Z1[S21.G00.81 059 : total salarié + employeur]
  V --> B2[S21.G00.78 base 31, 0.00, affiliation 2]
  B2 --> K2[S21.G00.79 composant 20 : forfait]
  B2 --> Z2[S21.G00.81 059 : total]
  V --> B5[S21.G00.78 base 05 : assiette du forfait social]
  B5 --> Z5[S21.G00.81 071 : assiette, montant, taux, SIRET Urssaf]
  E --> D[S21.G00.22 bordereau Urssaf] --> T[S21.G00.23 CTP 479, 920, assiette]
```
- **Un contrat par nature** (prévoyance, frais de santé) et par établissement, saisi à l'écran de l'établissement : référence, code de l'organisme, délégataire facultatif. Une adhésion en double est refusée.
- **Affiliation explicite** dans l'entrée du générateur : une cotisation sans affiliation, une affiliation sans cotisation ou en double sont refusées. Le serveur affilie chaque salarié aux deux contrats, puisque le moteur refuse un bulletin sans eux ; option et population (`S21.G00.70.004`, `.005`) ne s'écrivent que si l'organisme les a fournies.
- **Montants** : base 31 toujours à zéro (définition de `S21.G00.78.004` pour un organisme complémentaire) ; cotisation `059` = total salarial et patronal des lignes du contrat, sans organisme, assiette, commune ni taux ; réconciliée avec le bulletin, salarié par salarié.
- **Composants** : `11` (tranche 1), `24` (tranche 2 du moteur, d'un à huit plafonds), `20` (forfait de santé). Le cahier ne donne que leurs libellés : choix `infere`, soumis à une question juridique.
- **Forfait social** : base `05`, code `071`, CTP `479` (qualifiant `920`, assiette seule), d'après la version 1.9 du tableau DI/DA. Le CTP fixe le taux (8 %) : la table porte `taux_exige = "8.00"`, et un autre taux du bulletin refuse la DSN.
- **Pas de versement** aux organismes complémentaires (`S21.G00.20`, `55`) : facultatif d'après le cahier (§ 2.2.4.4) ; le paiement se fait hors DSN.

## Conséquences
- La DSN d'essai déclare toutes les cotisations calculées par le moteur ; le réel reste refusé tant que la table et les bulletins ne sont pas validés.
- Un contrat commun à la prévoyance et à la santé, ou deux contrats d'une même nature, ne se déclarent pas encore (refus).
