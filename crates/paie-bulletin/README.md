# paie-bulletin

Bulletin de paie **clarifié** : projection de la sortie de `paie-moteur` vers le modèle de
l'article 1er de l'arrêté du 25/02/2016 modifié, rendue en HTML et en PDF. Elle ne recalcule rien :
les montants du moteur sont regroupés (sommes exactes) et **recoupés** (brut, retenues, parts
patronales, total versé, nets, cumuls) ; un écart est une erreur (`Incoherence`).

## Décisions d'architecture
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : place dans le workspace, couche en bordure du moteur.
- [ADR-0007](../../docs/adr/ADR-0007-referentiel-bitemporel.md) : non émissible = calculé, jamais remis.
- [ADR-0008](../../docs/adr/ADR-0008-montant-et-types-geles.md) : `Montant` exact ; aucun flottant ne porte un montant.

## Interface
```rust
let moteur = paie_moteur::calculer(&entrees, &instantane)?;
let bulletin = paie_bulletin::produire(&entrees, &moteur, &mentions)?; // mentions hors moteur
let html = bulletin.html()?;   // sans JavaScript, justification dépliable
let pdf  = bulletin.pdf()?;    // déterministe
```
`Mentions` (identité, SIRET, NAF, convention, emploi, classification, date de paiement, heures au
taux normal, dates de congé) vient du dossier ; **aucune valeur par défaut** : une mention manquante
est `MentionManquante`, une mention qui contredit le calcul (IDCC, congé sans congé pris) est
`MentionInvalide`. Une rubrique du moteur sans place dans le modèle est `RubriqueInconnue`.

## Sources
Chaque mention est rattachée à son article (identifiant LEGI, date de lecture) dans `Mention::source`
et vérifiée par un test `regle_*` contre `fixtures/sources/bulletin/legi-articles.txt` (base LEGI de
la DILA, Licence Ouverte 2.0, lue le 19/12/2026) : R. 3243-1, R. 3243-2, R. 3243-5, L. 3243-2,
arrêté du 25/02/2016 art. 1er, 3, 4 et art. 2 de l'arrêté du 31/01/2023 (dérogation « jusqu'au
1er janvier 2027 », non utilisée : le modèle de l'art. 1er s'applique seul). Ni codes.droit.org ni
texte du BOSS copié (licence de réutilisation non vérifiée).

## Échec fermé : sortie scellée
`produire(&BulletinScelle, &Mentions)` ne prend que la sortie **scellée** de `paie-moteur`
(`calculer_scelle`, révision 1 du contrat : `docs/dev/demandes-de-contrat/paie-bulletin.md`). Le
sceau lie les entrées et la sortie, recalcule l'émissibilité (aucun motif, aucune valeur
`non_validee`, empreinte des entrées concordante) et n'a ni constructeur public, ni setter, ni
`Deserialize`. Tous les champs de `BulletinClarifie` sont privés (accesseurs en lecture). Ne
compilent pas (`compile_fail` dans `paie-moteur/src/scelle.rs` et `modele.rs`) : construire un
sceau ou un bulletin, écrire `emissible`, `net_a_payer` ou `emissibilite`, passer un `Bulletin`
modifiable à `produire`.

Un bulletin non émissible porte, dans ses deux rendus, le filigrane « NON ÉMISSIBLE — pour
contrôle » (chaque page du PDF ; bandeau `role="alert"` et filigrane en HTML) et la liste des motifs.
Motifs propres au bulletin, **indépendants du moteur** : une ligne du modèle que la sortie du moteur
ne produit pas (complémentaire santé, prévoyance, cotisations statutaires, formation
professionnelle, taxe d'apprentissage), la répartition CET T1/T2 (question juridique ouverte), la
CSG/CRDS sur les revenus non imposables quand les entrées ont des heures supplémentaires, un
remboursement ou une retenue diverse sans nature (question juridique ouverte : libellés du modèle).

**Limite** : le sceau protège contre l'API publique, pas contre du code qui contrôle le processus
(`unsafe`, mémoire). `BulletinClarifie` se clone, la copie garde son statut.

### Recoupements
Somme des lignes affichées = total salarié et employeur ; brut, retenues, parts patronales, total
versé, net avant impôt, net à payer, cumuls du net imposable et du PAS ; rubrique en double ou
inconnue refusée ; brut, net social, net à payer et net des heures exonérées du mois jamais
négatifs ; base du PAS ≤ net imposable. **Non recoupés** (le moteur seul les justifie) : le montant
net social, le taux du PAS, les bases et taux de chaque ligne, la répartition +1 c / −1 c entre deux
lignes.
Mutations du code éprouvées (chacune fait échouer au moins un test de `src/tests/mod.rs`) :
CET comptée en entier en T2, motif CET supprimé, recoupement du net à payer, du cumul du PAS,
de la base du PAS supprimés, unicité des rubriques supprimée, motifs des lignes non calculées
supprimés. Le net social remplacé par le net avant impôt est désormais tué : les cas de référence
portent des contributions patronales de prévoyance et de santé, qui séparent les deux montants.

## Choix du PDF
Critères : licence compatible `cargo deny`, pur Rust sans dépendance native, **octets identiques**
pour des entrées identiques, maturité, taille de l'arbre de dépendances. Versions lues dans l'index
crates.io le 19/12/2026.

| Crate | Licence | Verdict |
|---|---|---|
| `pdf-writer` 0.16 | MIT OR Apache-2.0 | **Retenue.** Écrivain bas niveau : aucune date, aucun identifiant aléatoire, aucune compression imposée ; une seule dépendance. Il faut écrire la mise en page soi-même (coupure des lignes, tableaux, pagination, filigrane : `src/pdf/`), ce qui donne la maîtrise totale des octets. |
| `printpdf` 0.13 | MIT AND BSD-3-Clause | Écartée : arbre de dépendances large (images, polices) et métadonnées horodatées à neutraliser ; déterminisme à prouver sur chaque dépendance. Non éprouvée ici. |
| `genpdf` 0.2 | Apache-2.0 OR MIT | Écartée : mise en page haut niveau, mais exige des fichiers de polices et s'appuie sur `printpdf`/`rusttype` (maintenance faible). Non éprouvée ici. |
| `krilla` 0.8 | MIT OR Apache-2.0 | Candidate sérieuse (haut niveau, sous-ensemble de polices, PDF/A) ; arbre plus lourd et exige une police embarquée. À réévaluer si l'accessibilité du PDF (PDF/UA, balisage) devient une exigence. |

Seule `pdf-writer` a été construite et testée ; la ligne des autres est un jugement sur leurs
métadonnées, pas une mesure.
Polices : Helvetica et Helvetica-Bold, **polices standard du PDF**, non embarquées (le lecteur les
fournit). Largeurs lues dans les métriques AFM d'Adobe, converties par
`outils/genere_metriques.py` vers `src/pdf/metriques.rs` (coder en dur 448 entiers n'est pas un
paramètre réglementaire). Encodage WinAnsi : un caractère hors jeu est refusé
(`CaractereNonPrisEnCharge`), jamais remplacé.

## HTML
Maud 0.28 (MIT OR Apache-2.0, `cargo deny` vert). Rendu côté serveur, sans JavaScript ni ressource
externe ; `lang="fr"`, lien d'évitement, `main`, légende et `scope` sur chaque tableau, focus visible,
contraste élevé, rien n'est porté par la seule couleur, feuille d'impression sans justification.
Structure reprise des maquettes 05 et 06 (non encore validées) ; style non repris.
La justification se déplie ligne → règle Catala (fichier:ligne) → article → paramètres → arrondi.

## Fait
- Modèle, regroupements de l'art. 1er I (santé, AT/MP, retraite, famille, chômage + AGS, Apec,
  « autres charges dues par l'employeur » agrégées sans taux, CSG déductible, CSG/CRDS non
  déductible agrégées), totaux, exonérations et allègements, net social, net à payer avant impôt,
  net imposable et heures exonérées (mois et cumul), PAS, net à payer, total versé par l'employeur,
  somme sans retenue, congé, mentions de conservation, service-public.fr (la mention du CPA est retirée : aucun texte ne l'impose).
- Tests : `golden.rs` (tous les cas de `tests/golden/cas/` par le bulletin, nets recoupés avec
  l'attendu calculé à la main), `mentions.rs` (`regle_*` par alinéa, avec le texte de la source),
  `echec_ferme.rs`, `src/tests/mod.rs` (sorties altérées : recoupements, motifs propres, contrôle positif), `pdf.rs` (déterminisme octet pour octet), `html.rs`, `instantanes.rs`.

## Pas fait
- **Aucun bulletin n'est émissible aujourd'hui** (périmètre du moteur incomplet, règles NV) :
  les 10 bulletins des cas de référence portent le filigrane. Le chemin « émissible » n'est testé
  que sur un bulletin dont le drapeau du moteur est forcé (contrôle positif), pas sur un vrai.
- Complémentaire santé et prévoyance : une ligne chacune, sans base ni taux communs (forfait de
  santé ; tranches de prévoyance de bases différentes, détaillées dans les composants) ; forfait
  social dans « Autres charges dues par l'employeur ».
- Lignes absentes parce que le moteur ne les calcule pas :
  retraite supplémentaire, cotisations statutaires ou conventionnelles, remboursements de frais de
  transport, titres-restaurant, chèques vacances (le modèle les prévoit) ; CSG/CRDS sur revenus non
  imposables ; CET par tranche (voir `docs/dev/demandes-de-contrat/paie-bulletin.md`).
- Instantanés HTML : **non relus par un humain** (`tests/instantanes/RELECTURE.md`).
- `tests/golden/cas/` contient 11 cas, dont le 11 est un échec fermé du moteur (pas de bulletin) ;
  la consigne parlait de 12 cas.
- Heures au taux normal : fournies par l'appelant (`Mentions`), pas déduites des absences.
- Activité partielle (R. 3243-1 16°), accessoires non soumis, cotisations facultatives : non gérés.
- Libellé et adresse de la mention service-public.fr (15°) : non vérifiés sur une source officielle (question juridique ouverte) ; R. 3243-4 (interdiction de mentionner la grève ou la représentation) non gardé.
- PDF non balisé (pas de PDF/UA) : l'accessibilité RGAA porte sur le HTML.
- Accessibilité HTML : contrôlée par des assertions de structure, pas par un audit RGAA outillé.

## Risques
Les libellés du modèle sont ceux de l'art. 1er (version en vigueur depuis le 30/06/2024) ; le choix
du modèle « adapté » de la maquette 06 est sans objet : seul l'art. 1er s'applique dès 2027.
