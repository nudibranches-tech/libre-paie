# Plan : protection sociale complémentaire

**Spec** : `specs/006-protection-sociale-complementaire/spec.md`

## Architecture

- **Règle Catala** `regles/legal/protection_sociale.catala_fr`, champ d'application
  `ProtectionSocialeComplementaire` : lignes de prévoyance (tranches 1 et 2, assiettes des cumuls
  de la retraite complémentaire), forfait de santé, forfait social, contrôles des planchers et des
  limites (booléens). Aucune valeur chiffrée : tout est entrée (ADR-0009), arrondi par
  `Arrondis.montant_au_taux` via `Cotisations.ligne` (ADR-0008).
- **Paramètres** : contrats du dossier de portée `tenant`, sans valeur nationale
  (`referentiel/prevoyance-sante/psc-*`, même modèle que `at-mp-taux`) ; planchers et limites
  nationaux et conventionnels datés et sourcés (LEGI, KALI). Le type `paie_moteur::ContratsPsc`
  décrit un contrat et le fournit comme surcharges (tests, démonstration) ; le stockage fournit les
  mêmes entrées pour un dossier réel.
- **Moteur** (`calcul.rs`, étape 10 bis) : premier passage de `CotisationsLegales` pour les
  tranches, appel de la règle, refus typé (`NonPrisEnCharge`) si un contrôle échoue, second passage
  avec les contributions patronales dans `elements_csg_sans_reduction`, puis `Nets` avec les
  cotisations salariales, la part patronale de santé et les sommes hors rémunération. La CSG
  proratisée au titre des heures supplémentaires reste celle du salaire (premier passage).
- **Entrées** : `Dossier.assujetti_forfait_social` (effectif d'au moins onze salariés, calculé hors
  du moteur) et `Contrat.categorie_prevoyance` (cadre ou assimilé, non-cadre), obligatoires.
- **Bulletin** : lignes « Complémentaire garanties frais de santé obligatoire » et « Prévoyance,
  Incapacité, Invalidité, Décès, Autres » sous « Santé », forfait social dans « Autres charges dues
  par l'employeur ».
- **DSN** : nouvelle nature de ligne `non_declaree` dans la table de correspondance (avertissement,
  essai seulement) ; terme `-frais_sante.patronal` dans le montant net versé.

## Vérification de la constitution (`CLAUDE.md`)

| Principe | Résultat |
|---|---|
| 1. Règle prouvée | Tests `regle_*` sourcés, attendus recalculés hors du moteur ; règle marquée NV : elle n'entre pas dans « Règles prouvées » |
| 2. Aucun taux en dur | Taux des contrats en paramètres du dossier ; planchers et limites dans `referentiel/` |
| 3. IA | Non concernée |
| 5. Multi-tenant | Les contrats sont des surcharges de portée tenant, résolues dans le contexte du dossier ; aucune donnée nouvelle en base dans ce lot |
| 6. Données réelles | Contrats fictifs, aucun organisme réel |
| 7. Honnêteté | `CONFORMITE.md` : règle NV, contrôles plus stricts que le texte, blocs DSN manquants |
| 8. Échec fermé | Contrat absent, plancher non respecté, limite dépassée : refus |

## Sources

CSS L. 911-7, L. 242-1, D. 242-1, L. 137-15, L. 137-16, L. 136-1-1, L. 136-2 ; CGI 83 (LEGI,
`fixtures/sources/regles/legi-articles.txt`) ; ANI du 17/11/2017 (KALI) ; Syntec : accord du
27/03/1997 et avenant n° 8 du 16/12/2025, accord du 07/10/2015, accord du 24/10/2023 (KALI,
`fixtures/sources/regles/kali-psc-articles.txt`) ; accord du 27/05/2026 relatif à la complémentaire
santé, qui remplace celui du 07/10/2015 au 01/01/2027 (BOCC n° 2026/27,
`fixtures/sources/regles/bocc-syntec-sante-2026.txt`) et son arrêté d'extension du 11/12/2026 (JORF,
`fixtures/sources/regles/jorf-textes.txt`). BOSS « Protection sociale complémentaire » cité,
non copié. ADR : 0003, 0005, 0007, 0008, 0009, 0010.
