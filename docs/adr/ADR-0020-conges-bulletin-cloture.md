# ADR-0020 : congés dans le bulletin, clôture mensuelle et congés d'ancienneté Syntec

- Statut : proposée (2026-12-20)
- Remplace la décision « Bulletin, échec fermé » de l'ADR-0017 pour les congés payés du cas couvert.
- Contexte : un congé validé dans la période de paie bloquait le calcul du salarié, aucune clôture
  ne déclenchait l'acquisition des congés et les congés d'ancienneté Syntec étaient refusés.
  Spécification : `specs/008-conges-bulletin-cloture/`.

## Décision

### Reprise des congés payés dans le bulletin
- `serveur/reprise_conges.rs` (fonction pure) transforme le compte de congés en variables du
  moteur. Les jours viennent du journal, l'indemnité de la règle Catala `IndemniteConges` (par
  `paie-conges`), le maintien de `paie_conges::maintien_au_prorata` (méthode des unités réelles du
  moteur, arrondi `Arrondis.arrondi_centime_plus_proche`).
- **Cas couvert fermé** : une seule demande de congés payés dans le mois, aucun autre congé validé,
  un seul lot, période de référence close avant le mois et rémunérations de référence complètes,
  jours ouvrés et calendrier des fériés déclaré, temps plein ou forfait en jours aux unités égales
  aux jours ouvrés du mois, aucune autre absence, arrêt, indemnité compensatrice ni congé déjà
  saisi. Tout le reste refuse le calcul du salarié à l'étape « congés », avec un motif précis.
- **Rémunérations de référence** : un compte porte des lignes par exercice, reprises d'un ancien
  logiciel (jusqu'à un mois) ou cumulées par les clôtures. Chaque mois de l'exercice depuis l'entrée
  doit être couvert une fois et une seule ; un mois clos non cumulé refuse l'indemnité.
- **Jours supplémentaires** (fractionnement, ancienneté, jours supplémentaires repris) : retirés des
  jours de droit du dixième (L. 3141-24 I, dernier alinéa : « proportionnellement à la durée du
  congé effectivement dû »).
- Paramètres de l'indemnité résolus au même instant de connaissance que le bulletin
  (`ParametresIndemnite`) : seuls les deux paramètres que lit aussi le moteur.

### Clôture mensuelle
- `POST /dossiers/{dossier}/cloture`, action `CloturerPeriode` (gestionnaire, responsable),
  jeton CSRF. Préparation pure (`serveur/cloture.rs`), écriture **atomique** par
  `Depot::cloturer` (clôture et comptes, comparaison de version).
- Refusée si la saisie n'est pas close ou si un bulletin est refusé. **Non rejouable** (une période
  close l'est une fois) et **sans réversion** : une erreur se corrige par une régularisation
  motivée du compteur, jamais en rouvrant le mois. Le droit n'impose pas de réouverture et une
  réouverture changerait des bulletins déjà remis : l'option la plus sûre est de ne pas en offrir.
- Effets : acquisition du mois si le mois est entier en travail effectif ou assimilé (congés payés
  compris, L. 3141-5 1°) ; sinon compteur incomplet avec motif. Cumul du brut si le bulletin ne
  porte que salaire, absence et indemnité de congés payés ; sinon mois marqué non cumulé. Empreinte
  de chaque bulletin scellé conservée : l'écran signale un bulletin recalculé différent.
- Une période close fige les congés : une demande qui touche un mois clos ne peut plus être saisie,
  validée ni annulée.
- Instant de connaissance des acquisitions : celui de la clôture (horloge de la bordure).

### Congés d'ancienneté Syntec (CCN 5.1, 2.)
- Attribués par `paie-conges` avec l'acquisition du mois qui contient la date d'ouverture de la
  période de prise (`conges-periode-prise-mois-debut`, 1er mai), selon les années révolues à cette
  date depuis une **date d'ancienneté déclarée** (aucune valeur par défaut), à la période de
  référence qui contient cette date. Mouvement distinct, `Source::AncienneteSyntec`.
- Refus si des jours sont dus et que le dossier est en jours ouvrables ou a une autre période de
  référence, et si l'exercice a déjà des jours supplémentaires (pas de double attribution).
- `MoisAcquisition::annees_anciennete` est remplacé par `date_anciennete` : l'ancienneté n'a de
  sens qu'à la date d'ouverture, pas chaque mois.
- L'ancienneté est définie par l'art. 3.7 de la CCN (KALIARTI000047513829 : contrats antérieurs
  déduits selon leur fin, arrêts de plus de six mois ininterrompus non comptés). libre-paie ne
  modélise pas ces périodes : la date déclarée par le gestionnaire (formulaire de l'écran 09, aide
  qui rappelle l'article) doit en être déjà corrigée ; le module compte des années révolues.
- Deux lectures de texte restent écrites en Rust, faute de pouvoir les porter en Catala sans
  toucher aux contrats des règles engendrées dans cette PR : le retrait des jours supplémentaires
  du dénominateur du dixième (`paie_conges::variables_du_mois_indemnite`) et le choix de
  l'exercice de rattachement des jours d'ancienneté (`anciennete_du_mois`). Écart écrit dans
  `CONFORMITE.md`.

### Saisie dans l'interface (écran 09)
- Action `GererCompteConges` (gestionnaire, responsable ; jeton CSRF) : date d'ancienneté
  (refusée une fois des congés d'ancienneté attribués) et reprise d'une période de référence
  (jours de droit, jours supplémentaires, jours pris, rémunérations jusqu'à un mois ; refusée sur
  une période qui a déjà des mouvements ou des rémunérations).
- Un compteur incomplet (acquisition refusée) refuse la reprise du congé dans le bulletin : les
  jours de droit, dénominateur du dixième, ne sont pas sûrs.
- Une clôture d'un mois déjà couvert par une reprise n'inscrit aucune rémunération (ni doublon, ni
  refus qui rendrait l'exercice non indemnisable à jamais).
- `Depot::cloturer` refuse une période qui n'est pas la période en cours du dossier.

### Reprise d'un exercice
`Journal::reprendre_exercice` sépare le droit (assiette du dixième), les jours supplémentaires et
les jours déjà pris (`Source::Reprise`) ; les jours pris repris ne sont jamais payés par la paie.
La reprise porte sa **couverture** (dernier mois repris, cumul des mois de la période) : chaque
acquisition suivante inscrit ce qui manque pour atteindre le droit du cumul total (arrondi de
L. 3141-7 et plafond de L. 3141-3 appliqués une fois à toute la période), refuse un droit déjà
inscrit au-delà, et refuse un mois couvert. Le serveur refuse une reprise dont le dernier mois
n'est pas antérieur à la paie en cours, un droit au-delà de celui du cumul, un montant négatif.

## Conséquences
- Un salarié avec un congé payé validé produit un bulletin dans le cas couvert ; la démonstration
  reproduit exactement les bulletins de référence 07 et 08 depuis le journal.
- Le dépôt PostgreSQL devra porter `clotures`, `cloturer`, les rémunérations de référence et la
  date d'ancienneté, avec leurs tests `tenant_*`.
- Questions juridiques ouvertes : « Congés d'ancienneté Syntec (CCN 5.1, 2.) : ancienneté dans
  l'entreprise, rattachement et unité » ; « Congés payés : assiette de la rémunération de
  référence, maintien pendant le congé et mois incomplets (L. 3141-24) ».
