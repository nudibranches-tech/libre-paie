# Spécification : serveur branché sur le stockage, et saisie

**Statut** : en cours (issue « Serveur branché sur paie-stockage, saisie des dossiers, salariés et contrats »)
**Décisions** : `docs/adr/ADR-0017-serveur-sur-stockage-et-saisie.md` ; ADR-0005, ADR-0014, ADR-0015, ADR-0016.

## Contexte

Le serveur affichait des données de démonstration en mémoire ; rien ne se saisissait et `paie-stockage` n'était branché nulle part. Un gestionnaire de paie doit pouvoir créer un dossier Syntec, ses établissements et ses salariés, saisir le contrat et les variables du mois, puis obtenir le bulletin calculé par le moteur, avec des données gardées dans PostgreSQL.

## Scénarios utilisateur et tests

### Histoire 1 : saisir un dossier jusqu'au bulletin (priorité P1)

**Test indépendant** : `saisie_de_bout_en_bout_jusqu_au_bulletin` (mémoire), `tenant_pg_saisie_de_bout_en_bout` (PostgreSQL).

**Scénarios d'acceptation** :
1. **Étant donné** un cabinet vide, **quand** le gestionnaire crée un dossier (raison sociale, SIREN, adresse, période, catégories d'effectif, régularisation RGDU), **alors** il est redirigé vers l'écran du dossier.
2. **Quand** il ajoute un établissement (SIRET du dossier, NAF, commune et code INSEE, territoire, versement mobilité, taux AT/MP notifié et sa référence) puis un salarié (identité, NIR, emploi, statut, position, coefficient, modalité, date d'entrée, salaire de base, temps de travail ou forfait, prélèvement à la source, variables du mois, cumuls), **alors** la fiche du salarié affiche ces données.
3. **Quand** il confirme la saisie du mois puis lance le calcul, **alors** le bulletin et son PDF sont produits par le moteur, non émissibles tant que le référentiel n'est pas validé.
4. Les entrées assemblées depuis les formulaires d'un salarié ETAM 35 h au SMIC de décembre 2026 sont **exactement** celles du bulletin de référence 02 (même empreinte).

### Histoire 2 : jamais de valeur par défaut (priorité P1)

**Test indépendant** : `saisie_refusee_sans_valeur_par_defaut`, `fiche_valide_et_refus`, `dossier_valide_et_refus`, `etablissement_valide_et_refus`.

1. **Étant donné** un formulaire où manque un champ obligatoire ou un choix, **alors** la saisie est refusée (422), chaque erreur est placée sous son champ et récapitulée, les valeurs saisies sont gardées, et rien n'est écrit.
2. Un champ inconnu ou en double refuse la requête (400).
3. SIREN, SIRET et NIR à clé fausse sont refusés ; un SIRET d'un autre SIREN aussi.
4. Des cumuls « nuls » sont refusés pour un salarié sous contrat avant le mois, dans la même année.
5. Un établissement sans taux AT/MP est accepté, et le calcul de ses salariés est refusé (échec fermé existant).

### Histoire 3 : étanchéité (priorité P1)

**Test indépendant** : `tenant_saisie_d_un_autre_cabinet_refusee` (mémoire), `tenant_pg_*` (PostgreSQL), tests `tenant_*` de `paie-stockage`.

1. **Étant donné** deux cabinets, **alors** le cabinet B ne voit, ne modifie, ni n'ajoute rien dans un dossier de A (404, comme une donnée inexistante). Contrôle positif : A le fait par les mêmes routes.
2. Sur PostgreSQL, la RLS revérifie en base utilisateur et mandat ; un utilisateur sans appartenance au cabinet ne crée aucun dossier.

### Histoire 4 : configuration et démonstration (priorité P1)

**Test indépendant** : `memoire_par_defaut_seulement_sans_rien`, `postgresql_complet_ou_refuse`, `url_jamais_affichee` ; `just demo`, `just demo-pg`.

1. Sans configuration, le serveur sert la démonstration en mémoire, en boucle locale seulement.
2. `LIBRE_PAIE_DEPOT=postgresql` exige l'URL et la KEK ; une configuration incomplète ou contradictoire arrête le démarrage ; le rôle d'exécution est vérifié par sa liste blanche avant l'écoute.
3. `just demo-pg` lance un PostgreSQL jetable, le prépare, lance le serveur dessus et supprime tout à l'arrêt.

### Histoire 5 : sécurité web (priorité P1)

**Test indépendant** : `saisie_exige_le_jeton_csrf`, `saisie_echappee_a_l_affichage`, `formulaires_accessibles`.

1. Tout formulaire `POST` exige le jeton CSRF de la session (403 sinon).
2. Une saisie contenant du HTML est affichée échappée.
3. Chaque champ est étiqueté ; un seul `h1` ; aucun choix présélectionné.

## Hors périmètre
Clôture du mois et passage au mois suivant ; historique daté du contrat ; heures supplémentaires, congés, arrêts et indemnités à la saisie ; IBAN ; gestion des utilisateurs, annuaire et sessions en base.
