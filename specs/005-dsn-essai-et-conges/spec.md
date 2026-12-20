# Spécification : DSN mensuelle d'essai et congés dans le serveur

**Issue** : « Serveur : DSN mensuelle d'essai et congés (compteurs, demandes) ». **Zones** : `dsn`, `conges`, `ui`.

## Contexte

`paie-dsn` génère et valide une DSN mensuelle à partir de bulletins scellés, et `paie-conges` tient des compteurs de congés et une machine à états de demande. Aucun des deux n'est visible dans le serveur : un gestionnaire ne peut ni produire la DSN d'un dossier calculé, ni consulter un compteur, ni traiter une demande de congé.

## Histoires

### H1 : DSN d'essai d'un dossier (priorité haute)
En tant que gestionnaire, depuis l'écran d'un dossier dont la paie est calculée, j'ouvre l'écran « DSN du mois » : pour chaque établissement, libre-paie génère la DSN mensuelle **d'essai** avec `paie-dsn`, affiche le résultat du validateur natif (anomalies bloquantes ou non, contrôles non évalués), explique en français pourquoi la déclaration n'est pas émissible (bulletins non émissibles, dont le périmètre de calcul incomplet ; correspondance ou paramètres non validés), et me laisse télécharger le fichier.

Critères d'acceptation :
1. Le fichier est toujours un essai : l'interface n'offre aucun mode réel, et le serveur force `demande_envoi_reel = false` quelles que soient les données du dossier ; un fichier qui ne serait pas un essai est refusé (défense en profondeur).
2. Rien n'est transmis à un organisme : le serveur n'a aucun client de dépôt. Le bandeau de l'écran le dit.
3. Si un bulletin de l'établissement n'est pas calculé (calcul refusé) ou si la saisie n'est pas close, la DSN n'est pas générée et l'écran dit pourquoi, salarié par salarié.
4. Si le générateur refuse (salarié non déclarable, réconciliation, validation native), l'écran donne le motif du générateur et nomme le salarié en cause (le générateur ne donne que son rang).
5. Le téléchargement renvoie les octets exacts produits par `generer`, en `application/octet-stream`, `Cache-Control: no-store`, avec un nom de fichier qui porte « essai ».
6. Un autre cabinet reçoit 404 sur l'écran et sur le fichier (test `tenant_*` et contrôle positif).

### H2 : compteurs de congés payés (priorité haute)
En tant que gestionnaire ou employeur, je vois pour chaque salarié du dossier ses compteurs par période de référence : acquis, pris, solde, échéance, et le détail des mouvements du journal (acquisitions mensuelles calculées par la règle Catala, reprise, prises, annulations).

Critères : les nombres affichés sont ceux de `paie-conges` (`Journal`) ; la vue n'additionne rien. Les valeurs du référentiel non validées utilisées sont signalées. Une acquisition impossible (congés d'ancienneté Syntec dus, paramètre absent) est un refus explicite à l'écran, pas un compteur faux.

### H3 : demandes de congé (priorité haute)
En tant que gestionnaire (pour le compte du salarié) ou salarié, je saisis une demande (type, du, au, demi-journées) ; l'employeur (ou le manager de l'équipe) la valide ou la refuse avec un motif ; le gestionnaire la valide (la prise est inscrite au journal) ou la refuse ; le salarié ou le gestionnaire l'annule tant que le congé n'a pas commencé. Chaque transition est historisée (date, rôle, utilisateur).

Critères : toute transition est décidée par `paie_conges::demande` ; une transition interdite (mauvais rôle, état final, refus sans motif, annulation après le début) répond 409 sans rien changer. Le décompte des jours vient de `paie_conges::decompter` avec le calendrier des jours fériés chômés du dossier ; une demande sur une année sans calendrier déclaré est refusée (échec fermé). Les écritures concurrentes sont détectées (version du compte).

### H4 : congés et bulletin (priorité haute)
Un congé validé dont la période touche la période de paie en cours n'est **pas** repris par le bulletin : `paie-moteur` ne lit qu'un lot `conges_pris` et le serveur ne connaît pas les rémunérations de la période de référence (L. 3141-24) nécessaires à `variables_du_mois`. Le calcul du salarié est alors **refusé** à l'étape « congés », avec ce motif ; jamais un bulletin qui ignore le congé.

## Hors périmètre
- Envoi d'une DSN, dépôt sur net-entreprises, DSN réelle, DSN événementielle, blocs 60/65 des absences.
- Report pour maladie, constat des pertes, fractionnement depuis l'interface.
- Persistance PostgreSQL de ces données : faite par l'implémentation PostgreSQL du trait, si elle est fusionnée avant (sinon issue de suivi).
