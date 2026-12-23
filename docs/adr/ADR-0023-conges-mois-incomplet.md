# ADR-0023 : mois incomplets des congés, régularisation et reprise bornée par l'entrée

- Statut : proposée (2026-12-23)
- Complète l'ADR-0020 (clôture mensuelle, compteur incomplet).
- Contexte : un compteur incomplet l'était définitivement. La clôture n'acquérait aucun mois
  d'entrée, de sortie, d'absence ou d'arrêt ; déclarer la date d'ancienneté après le refus de mai
  ne relançait rien ; le refus bloquait tout le compte, même un congé pris sur une période
  antérieure complète ; une reprise pouvait compter des mois antérieurs à l'entrée du contrat.
  Spécification : `specs/011-conges-mois-incomplet/`.

## Décision

### Équivalence de L. 3141-4 pour un mois d'entrée ou de sortie
- Règle Catala `Conges_payes.EquivalenceMois` : part du mois = `min(1, max(jours calendaires de
  présence ÷ 7 ÷ semaines par mois, jours du lundi au samedi de présence ÷ jours par mois))`.
  Paramètres `conges-equivalence-semaines-par-mois` (4) et `conges-equivalence-jours-par-mois`
  (24), saisis le 23/12/2026 d'après L. 3141-4 (LEGIARTI000033020822), `non_validee`. Ils ne sont
  pas dans `besoins_conges` : `besoins_equivalence` les résout seulement pour un mois partiel,
  à l'instant de la clôture.
- Lecture retenue : la plus favorable des deux équivalences, chacune comptée sur la présence au
  contrat (jamais moins que ce que donne l'une ou l'autre lecture du texte, pour un salarié qui ne
  travaille ni le dimanche ni un jour férié chômé). Appliquée mois par mois ; un mois entier vaut
  un mois. Les points non tranchés (proportionnalité, mois ou période, jours de travail) sont dans
  la question « Congés payés : équivalence de L. 3141-4 pour un mois incomplet (proportionnalité,
  mois ou période, jours de travail) ».
- La clôture l'applique à un mois sans absence ni arrêt (l'absence « hors contrat » du bulletin,
  retenue des jours d'avant l'entrée ou d'après la sortie, est admise si le contrat commence ou
  finit dans le mois). Absence, arrêt, indemnité compensatrice : refus, les parts sont déclarées
  par le gestionnaire.

### Refus par période de référence
- `CompteConges::acquisitions_refusees` remplace `acquisition_refusee` : un refus par mois, avec sa
  période de référence, son motif, les dates du contrat et, si la clôture les a établies, les parts
  du mois. Un refus n'est jamais effacé ; sa régularisation s'y ajoute.
- Les autres mois continuent de s'acquérir : le cumul de la période les porte, l'arrondi de
  L. 3141-7 et le plafond de L. 3141-3 s'appliquent au total, et le mois régularisé s'y ajoute
  (`Journal::acquerir_mois_declare`, même règle `AcquisitionConges`).
- Un congé payé n'est refusé (saisie, validation, bulletin) que s'il serait imputé sur une
  période incomplète : la prise est simulée sur une copie du journal, et seuls ses mouvements
  comptent.
- Échec fermé de la lecture : un compte stocké sous l'ancienne forme (refus non rattaché à un
  mois) est illisible. Aucun compte réel n'existe encore.

### Régularisation et relance
- `POST /dossiers/{d}/salaries/{s}/conges/regularisation`, action `GererCompteConges`
  (gestionnaire, responsable ; CSRF), journalisée comme action sensible. Mode `declarer` (parts
  saisies, de 0 à 1) ou `relancer` (parts établies par la clôture). Motif obligatoire ; l'auteur
  est l'utilisateur de la session. Le mouvement d'acquisition porte la déclaration (motif,
  auteur), le refus porte la régularisation (date, auteur, motif, parts, jours). Des parts toutes
  nulles n'inscrivent aucun jour.
- La déclaration de la date d'ancienneté relance les mois refusés dont la clôture avait établi les
  parts ; un mois qui reste refusé reste ouvert, sans faire échouer la déclaration.

### Reprise d'une période antérieure à l'entrée
- Refusée : le dernier mois repris ne peut précéder le mois d'entrée, et les mois repris ne
  dépassent pas ceux que le contrat couvre dans la période (mois d'entrée compté entier, borne
  haute). C. trav. L. 3141-3 : « chez le même employeur ».
- Aucune exception déclarative : un transfert du contrat (L. 1224-1) ou un CDD suivi d'un CDI
  (L. 1243-11) se saisissent avec la date de début du premier contrat. Une exception sur
  déclaration motivée exigerait une relecture juridique ; l'option la plus sûre est de ne pas
  l'offrir.

## Conséquences
- Un salarié entré en cours de mois acquiert ses congés dès la clôture ; un mois avec absence se
  régularise à l'écran 09 au lieu de bloquer le compte.
- Le brut d'un mois d'entrée ou de sortie (ligne « hors contrat ») n'est toujours pas cumulé dans
  la rémunération de référence : l'indemnité de sa période reste refusée (assiette, question
  « Congés payés : assiette de la rémunération de référence, maintien pendant le congé et mois
  incomplets (L. 3141-24) »).
- Aucune correction libre du compteur en jours n'est offerte : `Journal::regulariser` reste sans
  écran.
