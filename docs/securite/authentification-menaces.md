# Modèle de menaces : authentification OIDC et sessions

Décision de référence : [ADR-0014](../adr/ADR-0014-authentification-oidc.md). Code :
`crates/libre-paie/src/serveur/auth/` et `crates/libre-paie/src/serveur/garde.rs`. Tests :
`crates/libre-paie/src/serveur/auth/tests/` (validation de l'ID token), `src/serveur/tests/oidc.rs`
(bout en bout avec un fournisseur simulé en processus, sans réseau), tests unitaires des modules
`sessions`, `audit` et `config`, et `scripts/test_garde_fous_deploiement.py`.

Ce document est générique : il ne décrit aucune instance, aucun fournisseur ni aucun déploiement
réel. Chaque contrôle cite le test qui le prouve. Un contrôle sans test n'est pas un contrôle.

## Hypothèses

- Le fournisseur d'identité est de confiance pour **authentifier** : il vérifie le mot de passe et
  le second facteur, et signe des ID tokens honnêtes. Sa compromission est hors de ce document.
- L'opérateur configure l'émetteur, le client et l'URL publique ; une configuration fausse est
  refusée au démarrage, pas corrigée.
- Tout le reste du réseau est hostile : un anonyme envoie n'importe quelle requête, en masse, et
  un utilisateur authentifié peut viser un autre cabinet, un autre dossier ou un autre salarié.
- TLS se termine devant l'application ; l'URL publique est en https.

## Biens à protéger

| Bien | Pourquoi |
|---|---|
| Étanchéité entre cabinets, dossiers et salariés | secret professionnel, RGPD |
| Session d'un utilisateur | elle donne accès aux bulletins et aux actions de paie |
| Disponibilité de la connexion | un cabinet qui ne peut pas se connecter ne paie pas ses salariés |
| Journal d'audit | preuve de qui a fait quoi ; il ne doit ni fuir de secret, ni être noyé |
| Secret du client | il permet d'échanger un code volé |

## Frontières de confiance

```mermaid
flowchart LR
    A[Navigateur<br/>non fiable] -- cookies __Host-, formulaires --> L[libre-paie]
    L -- découverte, JWKS, point de jeton<br/>https, rustls + ring --> F[Fournisseur OIDC<br/>de confiance pour authentifier]
    A -- redirections --> F
    L -- lecture (iss, sub) --> R[Annuaire de libre-paie<br/>rôles et rattachements]
    L -- une ligne JSON par événement --> J[Journal d'audit<br/>ajout seul]
```

## Menaces, contrôles et preuves

### T1. Usurpation par un jeton forgé ou détourné

| Menace | Contrôle | Preuve |
|---|---|---|
| Jeton non signé (`alg: none`) ou HMAC signé avec la clé publique | liste fermée RS256, PS256, ES256 | `hmac_refuse`, `jetons_forges_refuses`, `jeton_refuse_signature_iss_aud_expire` |
| Signature d'une autre clé, charge altérée | clé cherchée par `kid` et algorithme, signature vérifiée par ring | `signature_refusee` |
| Jeton d'un autre émetteur ou d'un autre client | `iss` comparé à l'octet près ; `aud` contient le client ; `azp` exigé s'il y a plusieurs audiences | `emetteur_refuse`, `audience_refusee` |
| Jeton expiré, trop ancien, émis dans le futur, ou pas encore valide | `exp`, `iat` (âge 10 min au plus) et `nbf`, tolérance d'horloge 60 s | `expiration_et_emission`, `nbf_futur_refuse` |
| Rejeu d'un ID token d'un autre flux | `nonce` lié au flux, comparé en temps constant | `nonce_et_sujet_refuses`, `nonce_et_retour_rejoues_refuses` |
| Rotation des clés ou clé retirée | JWKS en cache 1 h, relu de force à expiration ; clé inconnue : une relecture par minute au plus | `jwks_relu_une_fois_par_minute_au_plus` |

### T2. Détournement du flux de connexion

| Menace | Contrôle | Preuve |
|---|---|---|
| Interception du code d'autorisation | PKCE `S256`, vérificateur de 256 bits | `defi_pkce_vecteur_rfc7636`, fournisseur simulé qui vérifie le défi |
| Login CSRF (connecter la victime au compte de l'attaquant) | `state` lié au navigateur : il doit être celui du cookie de flux `__Host-lp_flux` | `flux_lie_au_navigateur_et_borne_dans_le_temps` |
| Rejeu d'un retour (`code`, `state`) | flux à usage unique (table des flux consommés) ; le code est aussi à usage unique chez le fournisseur | `nonce_et_retour_rejoues_refuses`, `flux_consomme_une_seule_fois_et_borne_dans_le_temps` |
| Cookie de flux forgé ou modifié | flux chiffré et authentifié (ChaCha20-Poly1305), clé tirée au démarrage du processus, longueur bornée | `cookie_de_flux_authentifie` |
| Redirection ouverte après la connexion | retour conservé dans le flux chiffré ; seul un chemin local en ASCII imprimable est admis, sinon `/` ; toute redirection porte un `Location` | `retour_local_seulement`, `retour_local_refuse_les_chemins_douteux`, `retour_non_ascii_ramene_a_la_racine`, `redirection_toujours_avec_location` |
| Découverte détournée vers un autre hôte | points en https, sur l'hôte de l'émetteur ou sur un hôte admis explicitement (`OIDC_HOTES_ADMIS`) ; échec au démarrage sinon | `decouverte_refusee_http_ou_sans_s256`, `decouverte_refusee_hors_de_l_hote_de_l_emetteur` |
| Secret du client envoyé par une méthode que le fournisseur n'attend pas | méthode choisie parmi `token_endpoint_auth_methods_supported` (`client_secret_basic` d'abord) ; aucune compatible : échec au démarrage | `methode_d_authentification_du_client_annoncee`, `echange_avec_la_methode_retenue` |

### T3. Vol ou fixation de session

| Menace | Contrôle | Preuve |
|---|---|---|
| Jeton lu par un script ou un intermédiaire | aucun jeton dans le navigateur ; cookie `__Host-`, `Secure`, `HttpOnly`, `SameSite=Lax`, identifiant opaque de 256 bits | `connexion_complete_cookie_de_session_sans_jeton` |
| Fixation de session | identifiant régénéré à la connexion, ancienne session fermée | `session_regeneree_expiree_et_fermee` |
| Session volée utilisée longtemps | 8 h au plus, 30 min d'inactivité ; déconnexion par `POST` qui ferme la session côté serveur | `session_expire_et_se_ferme`, `session_regeneree_expiree_et_fermee` |
| Déconnexion servie par un autre réplica, qui laisse la session ouverte ailleurs | un seul réplica avec OIDC (précondition Terraform `var.oidc == null \|\| var.max_replicas == 1`) | `scripts/test_garde_fous_deploiement.py` |
| Cookie présent en double | refus | `cookie_en_double_refuse` |

### T4. Requêtes intersites

| Menace | Contrôle | Preuve |
|---|---|---|
| CSRF sur une action de paie | `Sec-Fetch-Site`/`Origin` de l'hôte servi, **puis** jeton CSRF de session en temps constant ; champ en double refusé | `csrf_exige_sur_les_formulaires`, `post_d_une_autre_origine_refuse` |
| Origine `http://` admise derrière l'OIDC | en mode OIDC, seule l'origine `https://` est admise | `origine_http_refusee_en_mode_oidc` |
| Rebinding DNS | `Host` en liste blanche (421 sinon) | `hote_hors_liste_blanche_refuse` |

### T5. Élévation de privilèges et sortie du tenant

| Menace | Contrôle | Preuve |
|---|---|---|
| Rôle injecté dans le jeton (`roles`, `groups`…) | les revendications identifient seulement ; rôles et rattachements viennent de l'annuaire, relu à chaque requête | `les_revendications_ne_donnent_aucun_role`, `changement_de_role_journalise_et_applique` |
| Accès à un autre cabinet, dossier ou salarié | le `Tenant` ne sort que de `Session::autoriser` ; hors périmètre : 404 | `matrice_des_roles`, `tenant_autre_cabinet_par_oidc`, `salarie_ne_lit_que_ses_bulletins`, `employeur_lit_son_dossier_sans_agir` |
| Rôle sensible sans second facteur | MFA prouvée par `acr`/`amr` configurés ; sinon refus, et fermeture de session si le rôle change | `mfa_exigee_pour_gestionnaire_et_responsable` |
| Utilisateur désactivé qui garde sa session | annuaire relu à chaque requête, session fermée | `utilisateur_inconnu_ou_desactive_refuse` |

### T6. Déni de service de la connexion

| Menace | Contrôle | Preuve |
|---|---|---|
| Un anonyme ouvre des flux en masse pour remplir une table et bloquer toutes les connexions | **aucun état serveur par flux ouvert** : le flux voyage chiffré dans le cookie de flux ; seule la table des flux **consommés** existe, bornée, et elle évince le plus ancien au lieu de refuser | `flux_d_un_tiers_n_empechent_pas_la_connexion`, `flux_sans_plafond_et_table_des_consommes_bornee` |
| Un anonyme remplit la table des flux consommés pour rouvrir un rejeu | l'éviction ne rouvre qu'un flux dont l'attaquant n'a ni le cookie ni le code ; le code reste à usage unique chez le fournisseur | raisonnement ; usage unique du code vérifié par le fournisseur simulé |
| Table des sessions pleine | seul un utilisateur authentifié par le fournisseur crée une session ; table plafonnée à 100 000, purge des expirées | `session_expire_et_se_ferme` |

### T7. Journal d'audit

| Menace | Contrôle | Preuve |
|---|---|---|
| Fuite d'un secret dans le journal | événements typés et fermés : ni jeton, ni code, ni `state`, ni cookie, ni secret ; sujet inconnu en empreinte courte | `journal_sans_secret` |
| Valeur du client démesurée ou forgée (chemin, codes) | `ChampBorne` : ASCII restreint, 128 caractères au plus, 8 valeurs `amr` au plus | `journal_borne_les_valeurs_du_client`, `champ_borne_normalise_et_coupe` |
| Inondation du journal par des retours invalides anonymes | limiteur : 20 lignes par minute au plus pour les refus qu'un anonyme provoque ; le surplus est compté en une ligne `refus_anonymes_ecartes` | `retours_invalides_anonymes_limites_dans_le_journal`, `limiteur_par_fenetre` |
| Panne du fournisseur impossible à diagnostiquer | cause d'échec dans une liste fermée (`fournisseur_injoignable`, code d'erreur OAuth reconnu, classe du statut…) ; jamais de contenu reçu | `cause_d_echec_du_fournisseur_journalisee` |
| Action sensible non tracée | journal écrit **avant** l'action ; journal indisponible : refus | `tenant_porte_l_utilisateur_et_audit_des_actions` |

## Choix pour le déni de service des flux (T6)

Trois options ont été pesées :

1. Évincer le flux le plus ancien quand la table est pleine : simple, mais un attaquant à quelques
   centaines de requêtes par seconde écourte encore les connexions des autres.
2. Limiter le débit par client : l'adresse du client n'est pas fiable derrière un mandataire, et
   le réglage dépend du déploiement.
3. **Retenu** : aucun état serveur par flux ouvert. Le flux voyage dans le cookie `__Host-lp_flux`,
   chiffré et authentifié par une clé de processus. Ouvrir un flux ne coûte rien au serveur ;
   l'usage unique est gardé par une petite table des flux consommés, bornée, qui évince au lieu
   de refuser.

Conséquences : un redémarrage invalide les flux en cours (l'utilisateur recommence la connexion) ;
deux réplicas ne partagent pas la clé (un seul réplica, comme pour les sessions). Le nonce de
chiffrement est tiré au hasard (96 bits) pour chaque flux ; la clé change à chaque démarrage.

## Limites connues

- **Un seul réplica** : sessions, clé des flux et flux consommés vivent en mémoire du processus.
  Un redémarrage déconnecte tout le monde. À lever quand les sessions iront en base.
- **Pas de déconnexion par canal arrière** (back-channel logout) : une session libre-paie survit à
  la déconnexion chez le fournisseur, jusqu'à son expiration (8 h au plus, 30 min d'inactivité).
- **Pas de reconnexion forcée** (`max_age`, `auth_time`) ni d'élévation du niveau
  d'authentification pour une action sensible.
- **Clé retirée du JWKS** : acceptée jusqu'à une heure (durée du cache).
- **Pas de limitation de débit** des requêtes elles-mêmes : le limiteur borne le journal, pas la
  charge. Elle relève du mandataire placé devant l'application.
- **Éviction de la table des flux consommés** : au-delà de 10 000 retours en 10 minutes, l'usage
  unique d'un flux ne repose plus que sur l'usage unique du code chez le fournisseur.
- **MFA** : elle dépend de ce que le fournisseur émet (`acr`, `amr`).
