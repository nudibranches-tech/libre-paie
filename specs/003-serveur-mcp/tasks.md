# Tâches : serveur MCP

> **Reportée : pas de serveur MCP pour l'instant.** Ce document reste une référence de conception. Rien n'en est planifié ni livré.

Légende : `[x]` fait lors de la conception ; `[ ]` à faire. `[P]` : parallélisable. Chaque tâche de code nomme son test. Un test de refus vient avec son contrôle positif.

## Conception

- [x] T001 ADR-0012, spec, plan, tâches
- [x] T002 Lecture de la spécification MCP 2026-07-28 (transport, autorisation, outils, sécurité)
- [x] T003 Relevé des crates MCP en Rust avec le `deny.toml` du dépôt (licences, interdictions, avis)
- [x] T004 Décision : pas de MCP pour l'instant. **Toutes les tâches ci-dessous sont gelées** tant que l'ADR-0012 n'est pas rouverte

## Lot 1 : protocole

- [ ] T010 Créer `paie-mcp` (pur) : types JSON-RPC et MCP de la révision, `resultType`, erreurs (`-32020`, version non prise en charge)
- [ ] T011 Parseur de requête borné (taille, profondeur). Proptest ; cible `fuzz_mcp_requete`
- [ ] T012 Capturer le schéma JSON de la révision en fixture datée, **après vérification de sa licence** ; test de conformité des résultats
- [ ] T013 `server/discover`, `tools/list`, `resources/list`, `resources/templates/list`, `prompts/list` : ordre fixe, `ttlMs`, `cacheScope`
- [ ] T014 Route `/mcp` dans le binaire : `POST` seul, 405 sinon, en-têtes comparés au corps. Tests `mcp_get_405`, `mcp_entete_divergent_400`, `mcp_version_inconnue_400`
- [ ] T015 [P] Étendre `just barriere-ia` : `paie-mcp` ne dépend ni du moteur, ni des règles, ni de la DSN

## Lot 2 : autorisation, activation, audit (après le stockage PostgreSQL et l'authentification OIDC)

- [ ] T020 Métadonnées de ressource protégée (RFC 9728) ; 401 avec `WWW-Authenticate`. Test `sec_mcp_sans_jeton_401`
- [ ] T021 Validation du jeton : signature, émetteur, audience, expiration, portées. Tests `sec_mcp_jeton_autre_audience_refuse`, `sec_mcp_jeton_expire_401`, `sec_mcp_portee_insuffisante_403`
- [ ] T022 `Origin` validé, aucun cookie accepté. Tests `sec_mcp_origin_invalide_403`, `sec_mcp_cookie_seul_401`
- [ ] T023 Migrations `activation_mcp`, `connexion_mcp`, `journal_mcp`, fonction `paie.mcp_actif` ; rôle `lp_mcp` et ses politiques (dépend des droits accordés par le PostgreSQL de la plateforme)
- [ ] T024 `verifier_role_mcp` : liste blanche fermée. Test `sec_mcp_role_liste_blanche`
- [ ] T025 Tests d'isolation : `tenant_mcp_dossier_non_active_invisible`, `tenant_mcp_argument_dossier_etranger_refuse`, `tenant_mcp_mandat_revoque_coupe_acces`, `tenant_mcp_erreur_indistincte`
- [ ] T026 Maquettes : activation avec avertissement, connexions, journal. À faire valider par les mainteneurs
- [ ] T027 Texte d'avertissement RGPD : rédaction, relecture juridique, version figée et empreinte
- [ ] T028 Écrans d'activation, de révocation et de journal. Tests `sec_mcp_activation_tracee`, `sec_mcp_connexion_revoquee`
- [ ] T029 Liste blanche de clients par cabinet ; mode restreint aux clients de la plateforme. Test `sec_mcp_client_hors_liste_refuse`
- [ ] T030 Journal de chaque appel, refus compris, sans contenu. Tests `sec_mcp_chaque_appel_journalise`, `sec_journal_sans_jeton`, `sec_journal_sans_donnee_personnelle`
- [ ] T031 Limites de débit, de volume et de propositions. Tests `sec_mcp_limite_debit_429`, `sec_mcp_plafond_volume`, `sec_mcp_plafond_propositions`
- [ ] T032 `sec_mcp_aucun_jeton_sortant` : faux service aval, aucune requête ne porte le jeton entrant

## Lot 3 : lecture, minimisation, ressources, prompts

- [ ] T040 Attribut de sensibilité sur le catalogue des rubriques ; non classée, donc masquée. Test `sec_mcp_rubrique_non_classee_masquee`
- [ ] T041 Fonctions de minimisation pures : identité, santé, texte non fiable. Tests `sec_mcp_sante_masquee_par_defaut`, `sec_mcp_texte_non_fiable_nettoye` ; proptest du nettoyage
- [ ] T042 [P] `bulletin_lister`, `bulletin_expliquer_ligne`. Tests `mcp_bulletin_expliquer_ligne_*` sur les bulletins de référence, `sec_mcp_parametre_avec_source`
- [ ] T043 [P] `referentiel_interroger`, `regle_citer`. Test `sec_mcp_parametre_absent_erreur`
- [ ] T044 [P] `anomalies_lister`. Test `sec_mcp_anomalie_sans_personne`
- [ ] T045 [P] `conges_compteur`
- [ ] T046 Ressources et gabarits d'URI ; jamais le PDF. Test `sec_mcp_ressource_memes_controles`
- [ ] T047 Prompts statiques. Test `sec_mcp_descriptions_statiques`
- [ ] T048 Parcours complet : `sec_mcp_reponse_sans_nir_ni_iban`, `sec_mcp_reponse_sans_url_externe`
- [ ] T049 `sec_mcp_catalogue_ferme` : `tools/list` égal à la liste attendue ; outils interdits inconnus
- [ ] T050 [P] Fiches de classification AI Act par outil (test `sec_ia_fiche_par_fonction` étendu)

## Lot 4 : propositions (après le lot 2 de `specs/002-ia-assistant`)

- [ ] T060 `variables_proposer` : liste fermée, quantités et dates, jamais de montant, clé d'idempotence. Tests `sec_mcp_proposition_jamais_appliquee`, `mcp_idempotence`
- [ ] T061 `retour_crm_proposer_reponse` : rubrique et valeur du catalogue DSN
- [ ] T062 `conges_proposer_demande` : brouillon avant le circuit, aucune notification. Test `mcp_conges_brouillon_sans_notification`
- [ ] T063 `proposition_consulter`. Test `tenant_mcp_proposition_autre_connexion_invisible`
- [ ] T064 Origine « proposé par le client IA … » sur l'écran de validation

## Lot 5 : recette

- [ ] T070 Essai sur un environnement de recette avec de vrais clients, **données synthétiques seulement** ; relevé de compatibilité par client
- [ ] T071 Évaluation de nuit des prompts avec le modèle local comme client (plan d'évaluation)

## Clôture

- [ ] T090 `STATUS.md` : ce que les tests prouvent, et rien d'autre
- [ ] T091 README de `paie-mcp` ; documentation d'activation pour les cabinets
