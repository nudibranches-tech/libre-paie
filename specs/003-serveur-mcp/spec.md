# Spécification : serveur MCP de libre-paie

> **Reportée : pas de serveur MCP pour l'instant.** Ce document reste une référence de conception. Rien n'en est planifié ni livré.

**Statut** : reportée
**Décisions** : `docs/adr/ADR-0012-serveur-mcp.md`, `docs/adr/ADR-0011-fonctions-ia-internes.md`. Menaces : `docs/securite/ia-mcp-menaces.md`.

## Contexte

Un cabinet ou un employeur connecte **son** client IA (Claude, un agent interne, un agent de sa plateforme d'hébergement, un modèle local) à libre-paie par le Model Context Protocol, révision 2026-07-28. Le client lit des données expliquées et sourcées, et dépose des **propositions**. Il ne calcule rien, n'émet rien, ne dépose rien, ne modifie aucun paramètre. Le serveur n'appelle aucun modèle.

## Scénarios utilisateur et tests

### Histoire 1 : activer MCP sur un dossier, en connaissance de cause (priorité P1)

Le responsable d'un dossier choisit d'ouvrir ce dossier à un client IA.

**Pourquoi P1** : sans activation explicite, aucune donnée ne doit sortir.

**Test indépendant** : `sec_mcp_activation_tracee`, `tenant_mcp_dossier_non_active_invisible`.

**Scénarios d'acceptation** :
1. **Étant donné** une instance neuve, **alors** MCP est désactivé partout, et `/mcp` refuse tout appel de données.
2. **Quand** le responsable active MCP sur un dossier, **alors** il lit l'avertissement (le client IA est le sien, les données quittent libre-paie), choisit les options (noms, santé, portées de proposition), et l'acte entre dans le registre avec la version du texte.
3. **Étant donné** deux dossiers d'un même cabinet dont un seul est activé, **alors** un jeton du même gestionnaire ne voit que celui-là. Contrôle positif : le second, une fois activé, devient visible.
4. **Quand** le responsable désactive MCP ou révoque une connexion, **alors** l'appel suivant est refusé, même avec un jeton encore valide.

### Histoire 2 : un jeton ne donne accès qu'à son dossier (priorité P1)

**Pourquoi P1** : c'est l'étanchéité entre tenants (principe 5).

**Test indépendant** : tests `tenant_mcp_*` et `sec_mcp_jeton_*`.

**Scénarios d'acceptation** :
1. **Étant donné** un appel sans jeton, **alors** 401 avec `WWW-Authenticate` qui porte l'adresse des métadonnées de ressource et la portée minimale.
2. **Étant donné** un jeton valide émis pour l'interface (autre audience), **alors** 401. Contrôle positif : la bonne audience passe.
3. **Étant donné** un jeton du dossier A et un argument d'outil désignant le dossier B, **alors** refus, journal, et la même réponse que pour un dossier inexistant.
4. **Étant donné** un mandat révoqué en base et un jeton encore valide, **alors** aucune ligne n'est visible.
5. **Étant donné** un appel d'outil de proposition avec la seule portée de lecture, **alors** 403 `insufficient_scope` avec la portée requise.
6. **Étant donné** une requête portant un cookie de session de l'interface et pas de jeton, **alors** 401. **Étant donné** un en-tête `Origin` hors liste, **alors** 403.
7. Le jeton entrant n'est transmis à aucun service aval.

### Histoire 3 : expliquer une ligne de bulletin avec sa source (priorité P1)

L'utilisateur demande à son client IA : « pourquoi cette cotisation vaut-elle ce montant ? ».

**Test indépendant** : `mcp_bulletin_expliquer_ligne_*` sur les bulletins de référence.

**Scénarios d'acceptation** :
1. **Étant donné** un bulletin scellé, **alors** `bulletin_expliquer_ligne` renvoie les montants du moteur, la règle Catala (fichier, ligne, article), les paramètres utilisés avec identifiant, source et statut, et l'arrondi nommé.
2. **Étant donné** un paramètre `non_validee`, **alors** le statut est renvoyé tel quel, avec l'émissibilité du bulletin.
3. L'outil ne recalcule rien : il lit la sortie scellée. Une ligne absente est une erreur d'outil, jamais une estimation.
4. Les réponses suivent leur `outputSchema`.

### Histoire 4 : lire sans exposer plus que nécessaire (priorité P1)

**Test indépendant** : `sec_mcp_reponse_sans_nir_ni_iban`, `sec_mcp_sante_masquee_par_defaut`, `sec_mcp_rubrique_non_classee_masquee`.

**Scénarios d'acceptation** :
1. **Étant donné** un parcours de tous les outils et de toutes les ressources sur un dossier synthétique, **alors** aucun NIR ni IBAN des fixtures n'apparaît dans une réponse.
2. **Étant donné** les options par défaut, **alors** les salariés sont désignés par une référence opaque et un matricule, et les lignes sensibles ont un libellé générique, sans article.
3. **Étant donné** une rubrique sans classification de sensibilité, **alors** elle est masquée.
4. **Étant donné** l'option « santé visible » activée, **alors** la ligne apparaît (contrôle positif).
5. **Étant donné** un nom ou un libellé contenant une instruction, un lien ou des caractères de contrôle, **alors** il est exclu par défaut, ou renvoyé nettoyé dans un champ `texte_non_fiable`.
6. `tools/list` est identique, octet pour octet, quel que soit le dossier.

### Histoire 5 : proposer sans appliquer (priorité P1)

Le client IA prépare des variables du mois, une réponse à un retour CRM ou une demande de congés.

**Test indépendant** : `sec_mcp_proposition_jamais_appliquee`, `sec_mcp_catalogue_ferme`, `sec_mcp_role_liste_blanche`.

**Scénarios d'acceptation** :
1. **Quand** le client appelle `variables_proposer`, **alors** une proposition d'origine `client_mcp` est créée à l'état `proposee`, et la réponse donne son identifiant et l'adresse de l'écran de validation.
2. **Étant donné** cette proposition non validée, **quand** la paie est calculée, **alors** elle n'est pas prise en compte. Contrôle positif : validée dans l'interface, elle l'est.
3. **Étant donné** le même appel rejoué avec la même clé d'idempotence, **alors** une seule proposition existe.
4. **Quand** le client appelle `conges_proposer_demande`, **alors** un brouillon est créé avant la première étape du circuit ; aucun manager n'est notifié tant qu'un humain ne l'a pas confirmé.
5. **Étant donné** une valeur hors de la liste fermée (un taux, une majoration, un paramètre), **alors** l'entrée est refusée par le schéma.
6. **Étant donné** le plafond de propositions en attente atteint, **alors** l'appel est refusé.
7. Aucun outil ne calcule, n'émet, ne dépose, ne modifie un paramètre ni ne valide. Connecté en `lp_mcp`, une écriture hors de `proposition` et du journal est refusée par la base.

### Histoire 6 : savoir qui a lu quoi (priorité P1)

**Test indépendant** : `sec_mcp_chaque_appel_journalise`, `sec_journal_sans_donnee_personnelle`.

**Scénarios d'acceptation** :
1. Chaque appel, refus compris, laisse une ligne : heure, utilisateur, client, dossier, outil, empreinte des arguments, classes de données, nombre d'enregistrements, issue.
2. Le journal ne contient ni contenu de réponse, ni jeton, ni NIR.
3. Le responsable du dossier consulte le journal de son dossier, et seulement de celui-là.

### Histoire 7 : conformité au protocole et robustesse (priorité P2)

**Test indépendant** : validation contre le schéma de la révision ; cible `fuzz_mcp_requete`.

**Scénarios d'acceptation** :
1. `server/discover` annonce la révision 2026-07-28 et les capacités `tools`, `resources`, `prompts`.
2. Une version non prise en charge reçoit 400 et `UnsupportedProtocolVersionError`. Un écart entre en-têtes et corps reçoit 400 et `-32020`. `GET` et `DELETE` reçoivent 405.
3. Chaque résultat porte `resultType`, et les listes `ttlMs` et `cacheScope` (`private` pour un dossier).
4. Aucune entrée ne fait paniquer le parseur ; tailles et profondeurs sont bornées.
5. Un dépassement de débit reçoit 429 et `Retry-After`.

### Histoire 8 : ressources et prompts (priorité P2)

**Scénarios d'acceptation** :
1. Les ressources d'un dossier suivent les mêmes contrôles et la même minimisation que les outils ; le PDF du bulletin n'est jamais servi.
2. Les règles Catala et les textes sous licence ouverte vérifiée sont servis en `public`. Ni le BOSS (licence de réutilisation non vérifiée), ni le cahier technique DSN (licence non établie).
3. Les prompts sont statiques ; ils demandent de citer la source et de ne rien tenir pour appliqué avant validation.

## Cas limites

- Jeton valide, utilisateur désactivé en base : rien n'est visible.
- Client absent de la liste blanche du cabinet : refus.
- Bulletin non émissible : lisible, avec ses motifs ; jamais présenté comme remis.
- Proposition créée, puis MCP désactivé : la proposition reste à valider dans l'interface, le client ne peut plus la consulter.
- Dossier dont la clé est détruite : rien n'est lisible.

## Exigences fonctionnelles

- **EF-001** : MCP est désactivé par défaut ; l'activation est par dossier, tracée, avec avertissement.
- **EF-002** : le serveur est un serveur de ressources OAuth 2.1 ; il valide signature, émetteur, audience, expiration et portées ; il n'émet aucun jeton et n'en transfère aucun.
- **EF-003** : le droit effectif est l'intersection du jeton, du mandat en base, de l'activation et de la connexion ; la RLS l'applique.
- **EF-004** : le serveur accède à la base par le rôle `lp_mcp`, à liste blanche fermée, vérifiée au démarrage.
- **EF-005** : le catalogue d'outils est fermé ; aucun outil ne calcule, n'émet, ne dépose, ne modifie un paramètre, ne valide ni n'exporte en masse.
- **EF-006** : un outil de proposition crée une proposition à valider dans l'interface et ne l'applique jamais.
- **EF-007** : aucune réponse ne contient de NIR ni d'IBAN ; identité et données sensibles masquées par défaut ; rubrique non classée masquée.
- **EF-008** : descriptions d'outils et prompts sont des constantes ; aucune donnée de tenant n'y entre.
- **EF-009** : chaque appel est journalisé sans contenu ; le journal est consultable par le responsable du dossier.
- **EF-010** : limites de débit, de volume et de propositions en attente.
- **EF-011** : transport HTTP « streamable », révision 2026-07-28, sans état ; ni stdio, ni session, ni flux.
- **EF-012** : le serveur n'appelle aucun modèle.
- **EF-013** : chaque outil a sa fiche de classification AI Act.

## Critères de succès

- **CS-001** : tous les tests `sec_mcp_*` et `tenant_mcp_*` du modèle de menaces existent, passent, et échouent quand on retire leur protection.
- **CS-002** : un client conforme à la révision lit l'explication d'une ligne de chaque bulletin de référence.
- **CS-003** : aucune écriture hors `proposition` et journal n'est possible avec le rôle `lp_mcp`.

## Hors périmètre

- L'accès d'un salarié à ses propres données (politique RLS par salarié à concevoir).
- Les clients sans utilisateur (`client_credentials`).
- Les révisions de MCP à session, le transport stdio, les extensions (tâches, applications).
- Le choix du fournisseur d'identité : authentification OIDC, à venir.
