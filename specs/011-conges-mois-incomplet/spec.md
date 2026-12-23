# Spec : mois incomplets des congés, régularisation et reprise bornée par l'entrée

**Issues** : « Congés : acquisition d'un mois incomplet, régularisation et reprise d'exercice depuis l'interface » ; « Congés : reprise d'une période de référence antérieure à l'entrée du contrat ». **ADR** : ADR-0023.

## Problème
Un compteur incomplet l'est définitivement : la clôture n'acquiert pas un mois d'entrée, de sortie, d'absence ou d'arrêt ; déclarer la date d'ancienneté après le refus de mai ne relance rien ; le refus bloque tout le compte, même un congé pris sur une période antérieure complète. Une reprise de période peut compter des mois antérieurs à l'entrée.

## Récits
1. **Gestionnaire, entrée en cours de mois** : à la clôture, le mois d'entrée s'acquiert pour sa part de présence (L. 3141-4), sans saisie.
2. **Gestionnaire, mois avec absence ou arrêt** : la clôture refuse le mois ; à l'écran 09, je déclare les parts du mois (travail effectif, arrêt non professionnel, dont maintien conventionnel) avec un motif ; libre-paie calcule les jours ; le refus et sa régularisation restent visibles.
3. **Gestionnaire, date d'ancienneté déclarée tard** : en la déclarant, l'acquisition de mai refusée est relancée.
4. **Gestionnaire, période suivante incomplète** : un congé pris sur une période antérieure complète est demandé, validé et payé ; un congé imputé sur la période incomplète est refusé avec son motif.
5. **Gestionnaire, reprise** : une reprise qui finit avant l'entrée du salarié, ou qui compte plus de mois que le contrat n'en couvre, est refusée.

## Exigences
- E1 : règle Catala `EquivalenceMois`, paramètres au référentiel, test Catala et tests `regle_*` à attendu calculé à la main.
- E2 : un refus par mois, rattaché à sa période de référence, jamais effacé ; les autres mois s'acquièrent.
- E3 : régularisation réservée au gestionnaire et au responsable, CSRF, motif obligatoire, auteur de la session, mouvement signé au journal ; isolation `tenant_*` (mémoire) et `tenant_pg_*` (PostgreSQL, document chiffré).
- E4 : relance automatique à la déclaration de la date d'ancienneté.
- E5 : congé payé refusé seulement s'il touche une période incomplète (saisie, validation, bulletin).
- E6 : reprise bornée par la date de début du contrat (L. 3141-3).
- E7 : aucune modification de l'assiette de l'indemnité (question ouverte).

## Hors périmètre
Correction libre du compteur en jours ; correction d'une rémunération de référence ; parts d'un mois avec absence établies par libre-paie ; exception déclarative pour un transfert du contrat ou un CDD suivi d'un CDI.
