# ADR-0016 : liste blanche du rôle d'exécution compatible avec un PostgreSQL géré

- Statut : acceptée
- Précise : [ADR-0015](ADR-0015-stockage-postgresql.md)

## Contexte
La liste blanche de `lp_execution` (ADR-0015) exigeait deux réglages qu'un PostgreSQL géré ne permet pas d'appliquer.
- **Fonctions de grand objet.** Retirer `EXECUTE` à `PUBLIC` sur `pg_catalog.lo_*` exige d'être propriétaire de ces fonctions, c'est-à-dire le superutilisateur d'amorçage. L'administrateur d'une offre gérée est en général `CREATEROLE` sans être superutilisateur. PostgreSQL lui répond par un avertissement (« no privileges could be revoked ») et le droit reste. La vérification échouait alors de façon fermée, et l'application ne démarrait jamais.
- **Paramètres par défaut.** Refuser tout paramètre par défaut (`pg_db_role_setting`) interdisait aussi les délais recommandés sur le rôle de l'application, et tout `ALTER DATABASE … SET` posé par l'hébergeur.

Appeler une fonction `lo_*` demande une session `lp_execution` compromise. Or une telle session peut déjà poser le contexte de n'importe quel couple autorisé (menace S3 du modèle de menaces), et lire le dossier visé. Le canal des grands objets n'ajoute rien à cette menace.

## Décision
- **On garde**, comme exigences dures de la liste blanche :
  - aucun grand objet présent dans la base ;
  - `lo_compat_privileges` désactivé, quelle que soit la façon dont il est posé (instance, base, rôle).
- **On retire** l'exigence de révoquer `EXECUTE` sur les fonctions `lo_*`. La liste blanche ne l'examine plus, et le harnais de test ne fait plus cette révocation : il ne fait rien qu'un administrateur non superutilisateur ne puisse faire.
- **Risque résiduel accepté** : une session `lp_execution` compromise peut déposer un grand objet hors de tout contexte, et une autre session du même rôle peut le relire. Ce canal est rattaché à S3 et sera traité avec la question « Stockage : contexte de dossier signé, vérifié en base ». Au prochain démarrage, la liste blanche refuse la base tant qu'un grand objet y reste.
- **Paramètres par défaut** : une liste fermée de noms admis, `PARAMETRES_DEFAUT_ADMIS` dans `crates/paie-stockage/src/roles.rs` :
  - `statement_timeout` ;
  - `idle_in_transaction_session_timeout` ;
  - `lock_timeout`.

  Tout autre nom est refusé, quelle que soit sa valeur et qu'il soit posé sur le rôle, sur la base ou pour tous les rôles. Le nom est comparé à l'identique. Ces trois délais bornent une session sans rien ouvrir. Une valeur trop courte gêne l'application, ce que S6 couvre déjà.

## Conséquences
- La liste blanche passe sur un PostgreSQL géré où l'administrateur n'est pas superutilisateur, à condition que l'hébergeur ne pose ni grand objet, ni `lo_compat_privileges`, ni paramètre par défaut hors de la liste.
- Preuves :
  - `sec_grand_objet_present_refuse` : un grand objet présent est refusé ;
  - `sec_lo_compat_privileges_refuse` : `lo_compat_privileges` activé pour l'instance ou pour le rôle est refusé ;
  - `sec_parametres_par_defaut_du_role` et `sec_liste_blanche_parametres_defaut_admis` : un paramètre admis passe, un paramètre non admis est refusé.
- Ajouter un nom à la liste admise demande une nouvelle ADR.
