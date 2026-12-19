# Tâches : fonctions IA internes

Légende : `[x]` fait ; `[ ]` à faire. `[P]` : parallélisable. Chaque tâche de code nomme son test. Un test de refus vient avec son contrôle positif.

Ordre fixé (ADR-0011) : **l'explication du bulletin d'abord**. Le lot 1 est livrable seul.

## Conception

- [x] T001 ADR-0011, spec, plan, tâches
- [x] T002 Modèle de menaces `docs/securite/ia-mcp-menaces.md`
- [x] T003 Plan d'évaluation `docs/ia/plan-evaluation.md`
- [x] T004 Exigences envers la plateforme d'hébergement et relevé des licences des modèles
- [x] T005 Décisions : IA fournie par la plateforme d'hébergement, modèles open source (OSI), propositions en quantités et dates, explication d'abord, MCP reporté
- [x] T006 Liste de ce que la plateforme d'hébergement doit fournir (ADR-0011)
- [x] T007 Corrections de la revue indépendante : barrière B7, B2 et B6 réalisables, `cache_salt`, santé, journaux, rôle `lp_ia` ; suivi de l'AIPD et des rôles

## Lot 1 : explication du bulletin (F1), premier livrable

### Barrière et port

- [ ] T010 Ports `LlmBackend`, `Embedder`, `Ocr` dans `paie-ia` ; adaptateurs `Faux` et `Rejeu`
- [ ] T011 Types `Sortie*` et `TexteBrut` opaques, marqués `x-lp-type` dans leur schéma. Tests : `sec_ia_schema_sans_numerique_ni_chaine_nue` (B2, avec un type fautif à `String` nu) ; compilation négative (B3)
- [ ] T012 [P] `scripts/controle_barriere_ia.py` et recette `just barriere-ia` dans `just ci` : liste blanche fermée d'arêtes, lue par `cargo metadata`. Tester le contrôle lui-même : graphe fautif refusé, graphe sain accepté (B1)
- [ ] T013 Filtre du texte (B7, liste blanche : aucune expression de quantité ni de date hors jetons) : NFKC, catégories Unicode `Nd`, `Nl`, `No`, et listes fermées versionnées (nombres en lettres, unités, ordinaux, mois et jours, fractions, multiplicateurs et collectifs, pourcentages). Tests `sec_ia_texte_avec_chiffre_rejete`, `sec_ia_texte_nombre_en_lettres_rejete`, `sec_ia_texte_un_suivi_d_unite_rejete`, `sec_ia_texte_ordinal_rejete`, `sec_ia_texte_mois_ou_jour_rejete`, `sec_ia_texte_fraction_rejetee`, `sec_ia_texte_collectif_rejete`, `sec_ia_texte_pourcentage_en_lettres_rejete`, `sec_ia_texte_unite_rejetee`, chacun avec son contrôle positif ; proptest
- [ ] T013b Jetons (B7) : grammaire stricte, clés stables (code de rubrique, champ de la `Justification`), limités à la ligne expliquée, rendus avec leur libellé. Tests `sec_ia_jeton_inconnu_rejete`, `sec_ia_jeton_autre_ligne_rejete`, `sec_ia_jeton_rendu_avec_libelle`
- [ ] T014 Vue `TraceExplicable` construite par le binaire à partir du `BulletinScelle` : `paie-ia` ne dépend pas de `paie-moteur`
- [ ] T014b Attribut de sensibilité sur le catalogue des rubriques ; ligne sensible ou non classée : version déterministe seule, généralisée dans tout prompt. Test `sec_ia_rubrique_sante_hors_prompt`
- [ ] T015 Pseudonymisation avant prompt. Tests `sec_ia_prompt_sans_identite`, `sec_ia_prompt_sans_nir_ni_iban`, `tenant_ia_prompt_un_seul_dossier`
- [ ] T016 `cache_salt` par dossier, dérivé de sa clé, sur chaque requête. Test `sec_ia_cache_salt_par_dossier`

### Backend : passerelle de la plateforme

- [ ] T020 Adaptateur `Passerelle` (passerelle LLM, protocole OpenAI, clé par `secret:<nom>`) : hôte de la passerelle seulement, modèle épinglé contrôlé, aucun champ `tools`. Tests `sec_ia_hote_hors_liste_refuse`, `sec_ia_modele_inattendu_refuse`, `sec_ia_requete_sans_outil`
- [ ] T021 Table des modèles admis (licence approuvée par l'OSI, relevée avec sa date). Test `sec_ia_modele_hors_liste_refuse`
- [ ] T022 Vérifier sur la passerelle, avec des données synthétiques : `response_format`, transmission du `cache_salt`, démarrage à froid. Consigner dans `docs/ia/` (dépend des exigences envers la plateforme)
- [ ] T023 Terraform de la clé de passerelle (portée par modèle, plafonds, état chiffré)

### Évaluation

- [ ] T030 [P] Jeux `explication` et `refus`, et les cas `adversarial` propres à l'explication ; `just evals-jeux`
- [ ] T031 Format des cassettes, manifeste, péremption. Tests `sec_cassettes_synthetiques`, `eval_cassette_perimee_echoue`
- [ ] T032 Calcul des métriques et seuils dans `just ci` (recette `evals`)
- [ ] T033 Tâche de nuit : évaluation réelle sur la plateforme d'hébergement, rapport, PR de cassettes (dépend de l'infrastructure de test et des exigences envers la plateforme)
- [ ] T034 Premier relevé sur les modèles généralistes admis ; ADR de choix du modèle ; calibrage des seuils de qualité

### Fonction

- [ ] T040 Maquette de l'explication dans l'écran du bulletin, à faire valider par les mainteneurs avant tout développement
- [ ] T041 F1 : version déterministe (justification du moteur), servie tout de suite et seule quand l'IA est éteinte
- [ ] T042 F1 : reformulation par le modèle, marquée « généré par IA », échappée, montrée au gestionnaire seulement. Test `sec_ui_texte_ia_echappe`
- [ ] T042b Validation du texte par un gestionnaire, une fois par ligne de bulletin scellé, avant affichage au salarié ; un texte à la fois, sans validation en masse. Tests `sec_ia_texte_non_valide_invisible_du_salarie`, `sec_ui_pas_de_validation_en_masse_texte`
- [ ] T043 File de tâches équitable, quotas, taille d'entrée bornée, cache par empreinte, sous RLS (après le stockage PostgreSQL). Tests `sec_ia_quota_dossier`, `sec_ia_file_equitable`, `sec_ia_entree_trop_longue_refusee`, `sec_ia_reveil_borne`, `tenant_ia_cache_cloisonne`
- [ ] T043b Purge de `tache_ia` à la fin de chaque tâche ; durées de conservation par défaut (ADR-0011 §7, à valider avec l'AIPD). Test `sec_ia_tache_purgee`
- [ ] T043c Rôle `lp_ia` et `verifier_role_ia` (après le stockage PostgreSQL). Test `sec_ia_role_liste_blanche`
- [ ] T044 Journal IA sans contenu, empreintes en HMAC à clé du dossier. Tests `sec_journal_sans_donnee_personnelle`, `sec_ia_empreinte_par_dossier`
- [ ] T045 [P] Fiche de classification AI Act de F1. Test `sec_ia_fiche_par_fonction`
- [ ] T046 Ordonnanceur d'arrêt et de démarrage du serving (dépend des exigences envers la plateforme)
- [ ] T047 **Préalables aux données réelles** : garantie écrite de la plateforme d'hébergement et AIPD. Sans eux, le lot 1 se livre sur données synthétiques seulement
- [ ] T049 `STATUS.md` et README de `paie-ia` : ce que les tests prouvent, et rien d'autre

## Lot 2 : propositions (quantités et dates) et anomalies (F2)

- [ ] T050 Créer `paie-propositions` (pur, sans dépendance vers `Montant`) : `Document`, `Portee`, `ValeurLue<T>` pour une quantité ou une date, `Cible` (énumération fermée), `Proposition`, machine à états. Proptest contre un modèle écrit à part
- [ ] T051 `lire(&Document, Portee)` : grammaires strictes pour quantité et date. Tests `sec_ia_valeur_absente_du_document_refusee`, `sec_ia_valeur_hors_bornes_marquee`
- [ ] T052 Tests exhaustifs sur `Cible` : `sec_ia_cible_sans_parametre`, `sec_ia_cible_sans_montant` (B5)
- [ ] T053 B6 : fonction `paie.valider_proposition`, rôle `lp_validation`, contrainte en base ; `ValidationHumaine` construite dans un seul module, à partir de la ligne rendue. Tests `sec_ia_proposition_non_validee_jamais_appliquee`, `sec_ia_acceptee_sans_validation_refusee_par_la_base`, `sec_ia_role_ia_ne_valide_pas`, `sec_ia_validation_un_seul_appelant` (`clippy::disallowed_methods` et contrôle de la dérogation unique par `barriere-ia`)
- [ ] T054 `Extrait` opaque et `localiser` : normalisation définie, refus de l'ambiguïté. Proptest ; cible de fuzzing `fuzz_sortie_modele`
- [ ] T055 Migrations `proposition` sous RLS forcée. Test `tenant_ia_proposition_invisible_autre_dossier`
- [ ] T056 Maquette de l'écran de validation, à faire valider par les mainteneurs
- [ ] T057 Écran de validation champ par champ, sans validation en masse. Test `sec_ui_pas_de_validation_en_masse_ia`
- [ ] T058 Jeu `anomalies`
- [ ] T059 F2 : explication d'anomalie et correction dans une liste fermée (code, date ou quantité). Tests `sec_ia_correction_hors_catalogue_refusee`, `sec_ia_retour_message_delimite` ; cible `fuzz_parse_retour`
- [ ] T060 [P] Fiche AI Act de F2 ; README de `paie-propositions`

## Lot 3 : saisie assistée et assistant

- [ ] T070 [P] Grammaire de saisie des noms et libellés. Test `sec_saisie_nom_hors_grammaire_refuse`
- [ ] T071 Extraction du texte visible d'un PDF ; signalement du texte caché. Test `sec_ia_texte_cache_signale` ; cible `fuzz_pdf_texte`
- [ ] T072 OCR par zones pour les formulaires à mise en page fixe ; aucune zone médicale lue
- [ ] T073 F3 : saisie assistée, dates et quantités. Jeux `extraction` et `adversarial`
- [ ] T074 Index du corpus public (règles, référentiel, textes sous licence ouverte) et index privé par dossier. Test `tenant_ia_index_cloisonne`
- [ ] T075 F4 : assistant en lecture seule. Jeu `assistant`
- [ ] T076 F5 : reformulation des alertes avant clôture, sur des données seulement. Test `sec_ia_alerte_sans_personne`
- [ ] T077 [P] Fiches AI Act de F3 à F5
