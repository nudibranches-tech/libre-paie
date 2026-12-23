# Modèle de menaces : stockage PostgreSQL multi-tenant

Décisions de référence : [ADR-0015](../adr/ADR-0015-stockage-postgresql.md), [ADR-0024](../adr/ADR-0024-contexte-dossier-signe.md) (contexte signé). Code : `crates/paie-stockage`.

Convention : `sec_*` prouve une propriété de sécurité, `tenant_*` une propriété d'isolation. Chaque test de refus a son contrôle positif : le même cas sans la protection laisse passer l'attaque. Les tests PostgreSQL tournent par `just test-pg`, sur une base jetable, avec les rôles réels.

## Hypothèses

- L'application est le seul client de `lp_execution`. Elle n'émet que des requêtes paramétrées.
- L'utilisateur qui agit est authentifié en amont (fournisseur d'identité). Le stockage reçoit un `ContexteDossier` déjà authentifié. La base ne prouve pas l'authentification de l'utilisateur ; elle prouve que **l'application** a émis le contexte (jeton signé par la clé de contexte, ADR-0024).
- PostgreSQL, son superutilisateur et l'hébergeur de la base sont de confiance. Leur compromission est hors de ce document, sauf pour ce que le registre peut encore détecter.
- `lp_migrations` et `lp_administration` ne sont jamais donnés à l'application. Ils servent à la main, à un opérateur.

## Biens à protéger

| Bien | Pourquoi |
|---|---|
| Étanchéité entre dossiers | secret professionnel, RGPD |
| NIR, IBAN, nom, prénoms | données à régime renforcé ; un IBAN remplacé détourne un virement |
| Fiche de paie, données DSN, congés et absences | salaire, taux personnalisé du prélèvement à la source (donnée fiscale), absences qui peuvent révéler un état de santé (ADR-0018) |
| KEK et DEK | qui les tient lit tout |
| Clé de contexte | qui la tient choisit son contexte (sans rien déchiffrer : il lui faut encore la KEK) |
| Registre | preuve de ce qui a été calculé et émis |
| Disponibilité de l'application | la paie a des échéances légales |

## Frontières de confiance

```mermaid
flowchart LR
  U[Utilisateur authentifié] -->|ContexteDossier| APP[Application<br/>rôle lp_execution]
  APP -->|jeton signé par transaction<br/>requêtes paramétrées| PG[(PostgreSQL<br/>RLS forcée<br/>jeton vérifié)]
  OP[Opérateur] -->|lp_migrations| PG
  OP -->|lp_administration<br/>effacement| PG
  F[Fichiers de KEK et de clé de contexte montés] -->|lecture au démarrage| APP
  OP -->|stockage migrer : installe la clé de contexte| PG
```

La frontière qui compte est entre l'application et la base : la base fait respecter la RLS et les droits de `lp_execution`, et **elle n'accepte que le contexte signé par la clé de contexte**, qu'elle seule (par `contexte_verifie()`, `SECURITY DEFINER`) et l'application détiennent.

## Ce que la base garantit, et ce qu'elle ne garantit pas

- **Garanti** : pour un couple (utilisateur, dossier), seules les lignes de ce dossier sont visibles ou insérables, et seulement si cet utilisateur actif y a un rôle employeur actif ou un mandat de cabinet en cours. Sans contexte, ou avec un contexte non autorisé, rien n'est visible. `lp_execution` n'a ni `DELETE`, ni `TRUNCATE`, ni `UPDATE` sur une colonne chiffrée, ni aucun droit hors de sa liste blanche.
- **Garanti aussi** (ADR-0024) : le couple a été émis par l'application, dans cette session, il y a moins de 300 secondes. Une session `lp_execution` sans la clé de contexte (injection SQL, identifiants volés) ne pose aucun autre contexte ; un jeton capturé ne sert ni dans une autre session ni après son expiration.
- **Pas garanti** : que l'application ait posé le couple de l'utilisateur réellement authentifié (c'est l'affaire de l'authentification, ADR-0014) ; la compromission de l'hôte de l'application, qui détient la clé de contexte comme la KEK.

## Menaces, contrôles et preuves

| # | Menace | Contrôle | Preuve |
|---|---|---|---|
| S1 | Requête de l'application oubliée ou mal filtrée qui lit un autre dossier | RLS forcée sur toutes les tables, contexte par transaction | `tenant_dossier_a_ne_lit_pas_b`, `tenant_dossier_a_n_ecrit_pas_b`, `tenant_sans_contexte_rien`, `sec_rls_toutes_tables` |
| S2 | Transaction ouverte en SQL brut, contexte, rôle courant (`SET ROLE`), curseur `WITH HOLD`, abonnement, verrou ou objet temporaire qui survit au retour de la connexion dans le pool | remise à zéro complète de la session à chaque emprunt : `ROLLBACK` en tête (l'emprunteur suivant ne peut pas valider l'écriture d'un autre contexte), `RESET ROLE` ; connexion jetée s'il reste un `lp.*` | `sec_pool_contexte`, `sec_pool_objets_temporaires`, `tenant_pool_curseur_with_hold`, `sec_pool_role_residuel`, `sec_pool_transaction_ouverte` |
| S3 | Session `lp_execution` compromise qui choisit son contexte (anciens paramètres posés à la main, jeton forgé, jeton capturé rejoué) | contexte signé HMAC-SHA256 vérifié par `contexte_verifie()` (`SECURITY DEFINER`, chemin figé avec `pg_temp` en dernier) ; clé dans `cle_contexte`, sans aucun droit pour `lp_execution` ; jeton lié au pid de la session et expirant ; les anciens paramètres ne sont plus lus (ADR-0024). **Limite** : un attaquant qui tient l'hôte de l'application tient la clé | `tenant_contexte_pose_sans_signature_ignore`, `tenant_jeton_forge_refuse`, `tenant_jeton_rejoue_refuse`, `sec_cle_contexte_illisible`, `sec_cle_contexte_table_temporaire_ignoree`, `tenant_sans_contexte_rien` |
| S4 | Canal hors RLS entre tenants : grands objets | la liste blanche refuse tout grand objet présent et `lo_compat_privileges` activé. L'exécution des fonctions `lo_*` reste accordée (ADR-0016) : une session `lp_execution` compromise peut s'en servir jusqu'au prochain démarrage. Depuis le contexte signé (S3), elle n'y dépose que ce que son propre contexte lui montre | `sec_grand_objet_present_refuse`, `sec_lo_compat_privileges_refuse` |
| S5 | Droit en trop accordé au rôle (par une plateforme, une migration, un opérateur) | liste blanche fermée vérifiée au démarrage : attributs, appartenances, privilèges effectifs, ACL, propriété, paramètres par défaut, catalogue | `sec_role_execution`, `sec_role_execution_liste_blanche`, `sec_role_attaques_reelles`, `sec_parametres_par_defaut_du_role` |
| S6 | Le rôle pose ses propres valeurs par défaut (`ALTER ROLE … SET`) pour gêner ou persister | la liste blanche refuse tout paramètre par défaut hors des délais admis (ADR-0016). C'est un constat fait au prochain démarrage, pas une prévention : pendant l'exécution, `lp_execution` peut encore poser `ALTER ROLE … SET`, qui s'applique à ses nouvelles connexions jusqu'au redémarrage suivant | `sec_parametres_par_defaut_du_role`, `sec_liste_blanche_parametres_defaut_admis` |
| S7 | Le rôle change son propre mot de passe | **non couvert** : aucun droit PostgreSQL ne l'interdit. Effet : déni de service ou accès durable avec le même rôle, sans droit en plus | aucune |
| S8 | Rejeu d'un ancien chiffré sur la même cellule (IBAN remplacé par un ancien) | aucune colonne chiffrée modifiable ; versionner les données associées avant d'ouvrir ce droit | `sec_chiffres_non_modifiables` |
| S9 | Chiffré déplacé vers une autre ligne, colonne ou dossier | données associées : dossier, table, colonne, ligne | `sec_crypto_chiffre_deplace_refuse`, `sec_crypto_chiffre_deplace_en_base` |
| S10 | Fichier de KEK remplacé entre le contrôle et la lecture, démesuré, ou FIFO qui bloquerait le démarrage | ouverture unique et non bloquante (`O_NONBLOCK`), type et mode lus sur le descripteur, lecture bornée | `sec_kek_fichier_droits`, `sec_kek_fichier_lecture_bornee_et_descripteur`, `sec_kek_lecture_bornee`, `sec_kek_fifo_refuse_sans_blocage` |
| S11 | Modification ou suppression d'une entrée du registre par l'application | aucun `UPDATE` ni `DELETE`, déclencheurs d'ajout seul, chaînage recalculé par la base | `sec_registre_refuse_modification`, `sec_registre_chaine_detecte_alteration` |
| S12 | Entrée du registre antidatée, ou contenu hors format, insérée en SQL brut | **non couvert** (issue ouverte) | aucune |
| S13 | Réécriture complète ou troncature en queue du registre par le propriétaire ou un superutilisateur | **non couvert** : empreinte sans clé, tête non ancrée hors de la base (issues ouvertes) | `troncature_de_queue_non_detectee` (limite documentée) |
| S14 | Le propriétaire remplace une fonction de contexte, une politique ou la fonction d'un déclencheur sous le même nom | **non couvert** : la liste blanche ne compare pas encore l'empreinte du catalogue (issue ouverte) | aucune |
| S15 | Migrations lancées par un rôle qui contourne la RLS | le lanceur refuse un autre rôle que `lp_migrations`, ou ce rôle superutilisateur ou `BYPASSRLS` | `sec_migrations_refusent_un_role_qui_contourne_la_rls`, `sec_migrations_refusent_un_schema_usurpe` |
| S16 | Effacement RGPD incomplet | destruction de la DEK par `lp_administration` seul ; **toute** donnée personnelle est chiffrée par cette DEK : identité (`salarie`) et documents (`document_chiffre` : fiche de paie, DSN, congés, ADR-0018). En clair ne restent que les données de l'entreprise, le matricule et les dates techniques | `sec_effacement` (identité, registre et documents illisibles après destruction, aucun clair en base), `sec_dek_ecriture_reservee` ; limite : sauvegardes et WAL tant que la KEK ne tourne pas |
| S17 | Ancienne version d'un document chiffré remise à la place de la nouvelle, ou document déplacé vers un autre salarié ou dossier | données associées : dossier, nature, objet, **version** ; table en ajout seul (aucun `UPDATE`), version consécutive imposée par la base ; propriétaire et superutilisateur arrêtés par le déclencheur. **Limite** : le propriétaire peut désactiver `ajout_seul` et supprimer la dernière version, la précédente redevient lue sans détection (même classe que S13 et S14) | `sec_document_chiffre_lie_et_illisible_en_base`, `sec_document_chiffre_refuse_modification`, `tenant_parametres_isoles`, `domaines_des_donnees_associees_disjoints` |
| S18 | Oracle d'existence ou « squat » d'un SIREN entre cabinets | unicité du SIREN par cabinet créateur (`dossier_cabinet_siren`) ; le refus ne vaut qu'au sein du même cabinet | `tenant_siren_unique_par_cabinet`, `tenant_pg_un_cabinet_ne_voit_ni_ne_modifie_l_autre` |
| S19 | Connexion à PostgreSQL rétrogradée en clair, ou détournée vers un faux serveur | contrôle sur les options **effectives** de sqlx (URL lue une seule fois) : mode `verify-full` ou `verify-ca` seulement (`require` refusé : pas d'authentification du serveur), ni `hostaddr` ni socket ; exception nommée `LIBRE_PAIE_DB_TLS=desactive_boucle_locale` admise vers la boucle locale **effective** seulement | `tls_exige_sauf_boucle_locale_nommee` (dont `ssl-mode=disable` ajouté après `sslmode`, `host=` qui remplace la boucle locale, `hostaddr`, socket) |
| S21 | Clé de contexte absente de la base, différente de celle de l'application, ou lisible par un rôle applicatif | le pool refuse de s'ouvrir si la base ne reconnaît pas un jeton d'essai ; chaque ouverture de transaction échoue (`LPC01`) si la clé disparaît ; la liste blanche refuse tout droit de `lp_execution` sur `cle_contexte` ou `installer_cle_contexte`, et toute politique de `cle_contexte` ouverte à un autre rôle que le propriétaire | `sec_cle_contexte_absente_ou_differente` (dont la rotation), `sec_liste_blanche_cle_contexte`, `sec_liste_blanche_catalogue_de_paie`, `sec_pg_demarrage_verifie_le_role` |
| S20 | Verrous consultatifs tenus par une session compromise : ils ne sont pas soumis à la RLS | **non couvert** : une session `lp_execution` compromise peut prendre, par `pg_advisory_xact_lock` ou `pg_advisory_lock`, la clé d'un autre dossier (clé dérivée de l'identifiant du dossier et de la nature, et de l'objet pour les seuls verrous de document ; le verrou de nature, pris par le figement du paramétrage des congés, l'écriture d'un compte et la clôture, ne porte pas l'objet ; ADR-0022). Il lui faut connaître l'UUID du dossier visé, que la RLS ne montre pas aux autres cabinets : elle ne le devine pas, elle ne peut que le tenir d'un autre canal et faire attendre ses écritures de documents et de comptes de congés. Effet limité à un **ralentissement** ou un déni de service : aucune lecture ni écriture de données, et les clés de session sont libérées au retour de la connexion dans le pool (`pg_advisory_unlock_all`, S2). Atténuation possible : `lock_timeout` sur les transactions de l'application (l'écriture échoue au lieu d'attendre sans fin) ; une session compromise relève d'abord de S3, désormais couverte : elle ne choisit plus son contexte, mais un verrou consultatif ne passe pas par la RLS | `tenant_pg_figement_du_parametrage_sans_course` (le verrou sérialise bien les écritures légitimes, observé dans `pg_locks`) ; aucune preuve de l'attaque |

## Fuites connues, acceptées

- Entrepreneur individuel : la raison sociale et l'adresse du siège (`dossier`, `dossier_parametres`, en clair) sont alors le nom et souvent l'adresse personnelle d'une personne physique (question ouverte, voir `CONFORMITE.md`).

- `pg_stat_user_tables` révèle le nombre de lignes par table, tous dossiers confondus.
- `LISTEN`/`NOTIFY` ne sont pas cloisonnés entre sessions du même rôle ; l'application ne s'en sert pas, et le pool désabonne chaque connexion à l'emprunt.
- `lp_administration` voit l'identifiant de tous les dossiers, par conception.
- Une session `lp_execution` peut exécuter les fonctions de grand objet (ADR-0016) : elle peut déposer un grand objet hors de tout contexte, et une autre session du même rôle peut le relire. Il faut pour cela une session compromise ; depuis le contexte signé (S3), elle ne lit que le dossier de son propre contexte et n'y dépose rien d'autre. La liste blanche refuse la base au prochain démarrage tant qu'un grand objet y reste.
- Un journal du serveur PostgreSQL qui enregistre les paramètres liés des requêtes contiendrait des jetons de contexte : liés à leur session et valables 300 secondes au plus (ADR-0024).
