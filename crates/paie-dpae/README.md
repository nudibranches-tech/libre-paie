# paie-dpae

Déclaration préalable à l'embauche (DPAE) sous la forme du **signalement DPAE de la DSN** (nature
de déclaration `10`, norme P27V01, cahier technique CT2027.1.3), en **essai seulement**.
Spécification : `specs/007-dpae/`. Décision : [ADR-0019](../../docs/adr/ADR-0019-dpae-signalement-dsn.md).

**Aucune transmission, aucun appel réseau.** Le fichier produit porte toujours le code d'envoi
d'essai (`S10.G00.00.005 = 01`) ; l'API n'a pas de variante « réel ». Le dépôt réel est une action
humaine future (le service DPAE en DSN de net-entreprises n'ouvre qu'à la fin du premier semestre
2027, selon la fiche n° 3300 de net-entreprises modifiée le 15/10/2026 ; d'ici là, la DPAE se fait à la main auprès de l'Urssaf).

## Décisions d'architecture
- [ADR-0019](../../docs/adr/ADR-0019-dpae-signalement-dsn.md) : format, essai seulement, crate séparée.
- [ADR-0010](../../docs/adr/ADR-0010-dsn-catalogue-et-correspondance.md) : catalogue de la norme en données embarquées ; DSN-Val oracle local.
- [ADR-0007](../../docs/adr/ADR-0007-referentiel-bitemporel.md), [ADR-0009](../../docs/adr/ADR-0009-format-referentiel.md) : délai légal en paramètre daté.

## Interface

```rust
use paie_dpae::{Catalogue, ParametresDpae, generer, valider};

let catalogue = Catalogue::p27v01()?;                        // embarqué, vérifié au chargement
let parametres = ParametresDpae::depuis_referentiel(          // délai légal, à la date
    &referentiel, embauche.contrat.date_embauche, connu_a)?;  // prévisible d'embauche
let dpae = generer(&catalogue, &embauche, &parametres)?;      // pur ; refus = ErreurGeneration
dpae.octets();         // fichier ISO 8859-1, une rubrique par ligne
dpae.empreinte_hex();  // SHA-256, pour le registre
dpae.rapport();        // validation native : 0 anomalie bloquante, contrôles non évalués listés

let rapport = valider(&catalogue, &octets, Some(&parametres)); // fichier quelconque (non fiable)
```

| Élément | Rôle |
|---|---|
| `entree::Embauche` | Données d'embauche : logiciel, déclaration (date et heure de constitution, lues par l'appelant), émetteur, entreprise, établissement, contacts (au moins un), salarié, contrat. Aucun champ obligatoire n'est une `Option`. |
| `entree::DonneePersonnelle`, `DateNaissance`, `Coordonnees`, `LieuNaissance`, `AdresseSalarie`, `Sexe`, `Salarie` | `Debug` écrit à la main, masqué. |
| `generer` | Écrit le fichier dans l'ordre de la norme, le relit avec `valider`, refuse la moindre anomalie bloquante (`ErreurGeneration::Refusee`, avec les contrôles levés et sans valeur) ou une valeur impossible à écrire (`ErreurGeneration::Ecriture`). Vérifie aussi qu'une déclaration du jour même précède l'heure prévisible d'embauche. |
| `DpaeEssai` | Seul résultat possible de `generer` (non constructible ailleurs). `Debug` : taille et empreinte seulement. |
| `valider`, `valider_lignes` | Validateur natif pur. Entrée non fiable : la lecture du format physique est celle de `paie-dsn` (bornée, fuzzée), la cible `fuzz/fuzz_targets/fuzz_valider_dpae.rs` couvre la chaîne complète. |
| `Rapport` | Anomalies (identifiant du contrôle, rubrique, ligne, bloquant, origine, explication sans valeur) ; contrôles évalués ; contrôles non évalués avec motif. |
| `ParametresDpae`, `delai`, `Delai` | Délai d'anticipation lu dans `referentiel/divers/` ; classement d'une déclaration (dans le délai, même jour, tardive, prématurée). |
| `Catalogue` | `fixtures/dpae/P27V01/*.toml` + `donnees/*.toml`, vérifiés : références croisées, expressions, traitement de chaque contrôle, liste `evalue` = code. |

Branchement (ADR-0021) : le serveur (`crates/libre-paie/src/serveur/dpae.rs`, écran 10) construit
`Embauche` depuis les données saisies, lit la date et l'heure (heure légale de métropole), résout
`ParametresDpae`, appelle `generer` et affiche `empreinte_hex()` ; il ne journalise jamais les
octets. L'empreinte n'est pas encore inscrite au registre.

## Validateur natif

- Format physique (`paie_dsn::physique::lire`) ; structure du modèle DPAE : ordre des blocs,
  cardinalités (un salarié, un contrat, au moins un contact), bloc hors modèle, rubrique inconnue ;
  nature de déclaration `10` imposée ; usages de la nature 10 (obligatoire absente, interdite
  présente) ; longueur, blancs, format, énumération, date ; totaux du pied.
- **62 contrôles explicites** du cahier évalués, chacun avec un cas levé et un cas non levé
  (`tests/cas-controles.toml`) ; 79 non évalués, avec leur motif
  (`donnees/traitement-controles-P27V01.toml`) : 45 portent sur des rubriques que libre-paie
  n'émet pas, 15 exigent une table externe ou SIRENE, 14 sont sans objet dans le modèle DPAE,
  4 renvoient à un paragraphe éditorial, 1 exige l'historique.
- Règles du Code du travail : `DPAE-DELAI-TARDIVE`, `DPAE-DELAI-PREMATUREE` (bloquants),
  `DPAE-DELAI-MEME-JOUR` (signalement), `DPAE-DELAI-PARAMETRE` (paramètre non fourni : bloquant) ;
  au générateur, `DPAE-DELAI-HEURE`.

## Fait
- Trois cas de référence figés (`fixtures/dpae/generees/`) : CDI ; CDD avec numéro technique
  temporaire et naissance à l'étranger ; médecine du travail interne. **0 anomalie avec DSN-Val
  2027.1.0.6** (relevé local, voir `fixtures/dpae/README.md`).
- Dix-sept fixtures différentielles (`fixtures/dpae/synthetique/`, quatorze refusées, trois à la
  limite des six mois) : le validateur natif lève chaque code relevé par DSN-Val et ne bloque pas
  ce que DSN-Val accepte, sauf un CDD du 11/01 au 11/07/2027 sans période d'essai, refusé par la
  borne d'attente plus stricte (voir plus bas), et deux contrôles propres au contrat de mission (déjà refusé), déclarés
  non évalués (`dpae_differentiel_dsn_val`).
- Règles du Code du travail (textes de la base LEGI de la DILA, `fixtures/sources/dpae/`) :
  `regle_dpae_delai_huit_jours_r1221_4`, `regle_dpae_declaration_prealable_l1221_10`,
  `regle_dpae_meme_jour_avant_l_heure_l1221_10`, `regle_dpae_delai_lu_dans_le_referentiel_r1221_4`,
  `regle_dpae_periode_essai_r1221_1`, `regle_dpae_delai_sans_parametre_refuse`. Attendus calculés
  au calendrier ; **aucune revue juridique**, paramètre `non_validee`.
- Échec fermé, déterminisme, isolation de deux dossiers (`tenant_dpae_deux_dossiers_en_parallele`),
  `Debug` masqué type par type (`dpae_debug_masque_*`), robustesse (proptest), cible de fuzzing.

## Pas fait
- **Aucun envoi réel**, ni client de dépôt, ni lecture des retours (CRM Bilan DPAE, CRM
  informatif, CRM identité).
- Branchement sur la ligne de commande ; inscription de l'empreinte au registre.
- Délai vérifié à la date de constitution du fichier, pas à la date d'envoi. Une DPAE tardive est
  refusée : elle reste due et se fait à la main.
- Mentions du R. 1221-1, 1° absentes du format (code APE, dénomination, voie de l'adresse de
  l'entreprise) : question juridique ouverte.
- Format DPAE historique de l'Urssaf (« format 120 ») : dessin d'enregistrement officiel non obtenu.
- Tables de référence (codes postaux, pays, identifiants des services de santé au travail, PCS-ESE,
  conventions collectives) et existence dans SIRENE : non vérifiées.
- Date de naissance partiellement inconnue (jour ou mois `00`/`99`) : le validateur l'accepte, le
  générateur ne sait pas l'écrire.
- Rubriques facultatives non émises (statut conventionnel, PCS-ESE, convention collective,
  quotités…) : leurs contrôles ne sont pas tous évalués.
- `S21.G00.40.082/CCH-12` (période d'essai d'un CDD de plus de six mois) : décompte ambigu
  (date de fin comprise ou non) et DSN-Val 2027.1.0.6 suit un autre seuil (il accepte la fin au
  11, 12 ou 13/07 pour un début au 11/01, refuse le 01/09 pour un début au 01/03). Borne d'attente,
  en échec fermé : période d'essai exigée dès que la fin atteint le début augmenté de six mois,
  ce qui refuse tout ce que DSN-Val refuse sur les séries relevées et quelques cas qu'il accepte
  (question « DPAE : décompte des six mois du R. 1221-1, 4° et du contrôle S21.G00.40.082/CCH-12
  (date de fin comprise ou non, écart avec DSN-Val) »).
- Contrôle `S20.G00.07.004/CCH-11` (contact 17 si et seulement si médecine interne) : appliqué
  selon le cahier ; DSN-Val 2027.1.0.6 ne le lève pas en nature 10 (lecture plus stricte, assumée).
