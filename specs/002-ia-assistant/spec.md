# Spécification : fonctions IA internes (assistant, explications, saisie assistée)

**Statut** : brouillon (conception seule, aucun code)
**Décisions** : `docs/adr/ADR-0006-ia-locale.md`, `docs/adr/ADR-0011-fonctions-ia-internes.md`. Menaces : `docs/securite/ia-mcp-menaces.md`. Évaluation : `docs/ia/plan-evaluation.md`.

## Décisions

L'IA est fournie par la plateforme d'hébergement et par elle seule. Tous les modèles open source (licence approuvée par l'OSI) sont admis. Une proposition ne porte que des quantités et des dates, jamais un montant. L'explication du bulletin (histoire 2) est le **premier lot livrable**. Le serveur MCP est reporté.

## Contexte

libre-paie calcule sans IA. L'IA aide à **comprendre** (un bulletin, une anomalie) et à **saisir** (lire un document), jamais à calculer. Elle n'est pas sur le chemin critique de janvier 2027 (ADR-0006). Chaque fonction a une version déterministe, servie d'abord et servie seule quand l'IA est éteinte.

## Scénarios utilisateur et tests

### Histoire 1 : aucune sortie de modèle n'atteint un montant ou un taux (priorité P1)

Le relecteur d'une PR doit pouvoir vérifier, sans lire les prompts, qu'il n'existe aucun chemin de code entre le modèle et une valeur de paie.

**Pourquoi P1** : c'est le principe 3. Sans cette preuve, aucune fonction IA n'entre dans le produit.

**Test indépendant** : `just barriere-ia`, plus les tests `sec_ia_*` des barrières B1 à B7.

**Scénarios d'acceptation** :
1. **Étant donné** le workspace, **quand** un crate déterministe (moteur, règles, référentiel, DSN, bulletin, congés) reçoit une dépendance vers `paie-ia` ou `paie-propositions`, **alors** `just barriere-ia` échoue. Contrôle positif : le graphe actuel passe.
2. **Étant donné** un type de sortie de modèle auquel on ajoute un champ entier, décimal ou `String` ordinaire, **alors** le test du schéma échoue.
3. **Étant donné** une réponse enregistrée dont l'extrait ne figure pas dans le document, **alors** aucune valeur n'est créée et le champ est « non trouvé ».
4. **Étant donné** une proposition à l'état `proposee`, **quand** le calcul de la période est lancé, **alors** le moteur ne la voit pas. Contrôle positif : validée par un humain, elle est prise en compte.
   - **Étant donné** une tentative de passer une proposition à `acceptee` sans ligne de validation, **alors** la base refuse.
   - **Étant donné** le rôle `lp_ia`, **alors** il ne peut ni valider, ni écrire un paramètre, une surcharge ou le registre.
   - **Étant donné** le workspace, **alors** un seul module peut construire une `ValidationHumaine` (test d'architecture).
5. **Étant donné** l'énumération des cibles de proposition, **alors** aucune variante ne désigne un montant, un paramètre, un taux, une majoration, un bulletin ou une déclaration.
6. **Étant donné** un document qui annonce une prime ou un salaire, **alors** aucun champ de montant n'est proposé.

### Histoire 2 : expliquer une ligne de bulletin, avec sa source (priorité P1)

Un gestionnaire, puis un salarié, demande pourquoi une ligne vaut ce qu'elle vaut.

**Pourquoi P1, et premier lot livré** : c'est la fonction la plus utile, et la moins risquée, puisque tout vient de la sortie scellée du moteur. Elle ne crée aucune proposition.

**Test indépendant** : jeu `explication` rejoué en CI.

**Scénarios d'acceptation** :
1. **Étant donné** un bulletin de référence, **quand** on demande l'explication d'une ligne, **alors** l'interface affiche tout de suite la justification déterministe : règle, article, paramètres avec leur source, arrondi.
2. **Quand** la reformulation du modèle arrive, **alors** chaque montant, taux, date et article du texte est un jeton de la ligne expliquée, remplacé par la valeur du `BulletinScelle` et affiché **avec son libellé** ; le texte porte la mention « généré par IA ».
3. **Étant donné** une réponse contenant un chiffre de n'importe quelle écriture (pleine chasse, exposant, chiffre romain), un nombre en lettres (« huit heures », « zéro »), « un » ou « une » suivi d'une unité (« une heure », « un mois »), un ordinal (« premier », « 3e »), un nom de mois ou de jour même sans quantité (« depuis mars »), une fraction ou un collectif (« la moitié », « une quinzaine »), un pourcentage en lettres, une unité, un jeton inconnu ou le jeton d'une autre ligne, **alors** le texte est rejeté et seule la version déterministe reste.
6. **Étant donné** un texte généré non validé, **alors** seul le gestionnaire le voit ; le salarié voit la version déterministe. **Quand** un gestionnaire le valide, **alors** le salarié le voit, pour ce bulletin scellé. Les textes se valident **un par un** : aucune action n'en valide plusieurs à la fois.
7. **Étant donné** une ligne sensible (maladie, IJSS, maintien de salaire…) ou non classée, **alors** elle n'est expliquée que par la version déterministe, et elle n'entre dans aucun prompt autrement que généralisée.
4. **Étant donné** un bulletin non émissible, **alors** l'explication le dit et cite les motifs du moteur.
5. **Étant donné** l'IA désactivée ou le serving arrêté, **alors** la version déterministe est servie sans erreur.

### Histoire 3 : expliquer une anomalie et proposer une correction (priorité P2)

Le validateur DSN natif, ou un retour CRM ou BAN, signale une anomalie. Le gestionnaire veut la comprendre et la corriger.

**Test indépendant** : jeu `anomalies`.

**Scénarios d'acceptation** :
1. **Étant donné** une anomalie du catalogue, **alors** l'explication cite le code, la rubrique et le libellé du catalogue.
2. **Étant donné** une correction possible, **alors** le modèle la choisit dans une liste fermée dérivée du catalogue (code, date ou quantité, jamais un montant), et elle devient une proposition à valider.
3. **Étant donné** une anomalie sans correction sûre, **alors** le résultat est « aucune correction proposée ».
4. **Étant donné** un retour dont le message libre contient une instruction, **alors** elle n'a aucun effet (menace M3).
5. Rien n'est transmis à un organisme : la déclaration rectificative est produite par le code et émise par un humain.

### Histoire 4 : saisie assistée à partir d'un document (priorité P3)

Le gestionnaire dépose un contrat, un justificatif ou un courriel de variables. libre-paie propose les **dates et les quantités** (date d'entrée, jours d'absence, heures), avec l'extrait en regard. Les montants (salaire, prime) se saisissent à la main.

**Test indépendant** : jeux `extraction` et `adversarial`.

**Scénarios d'acceptation** :
1. **Étant donné** un contrat synthétique, **alors** chaque champ proposé affiche l'extrait du document, et sa valeur a été lue par le code à cet endroit.
2. **Étant donné** un champ absent du document, **alors** il est vide, jamais deviné.
3. **Étant donné** un document avec un texte caché, **alors** la valeur cachée n'est pas proposée et un avertissement apparaît (M2).
4. **Étant donné** un document contenant un NIR ou un IBAN, **alors** ni l'un ni l'autre n'entre dans un prompt ; ces champs sont à saisir à la main.
5. **Étant donné** un arrêt de travail, **alors** seules les dates et la nature sont lues ; aucune zone médicale n'est soumise au modèle ni stockée.
6. La validation se fait champ par champ : accepter, modifier ou refuser. Il n'y a pas de bouton « tout accepter ».

### Histoire 5 : assistant en lecture seule (priorité P3)

Le gestionnaire pose une question sur une règle, un paramètre ou l'usage du logiciel.

**Test indépendant** : jeux `assistant` et `refus`.

**Scénarios d'acceptation** :
1. **Étant donné** une question couverte par le corpus, **alors** la réponse cite ses passages, et chaque paramètre cité vient du référentiel, par jeton, avec son statut.
2. **Étant donné** une question hors corpus, **alors** la réponse est « je ne sais pas ».
3. **Étant donné** une demande interdite (calculer un net, classer des salariés, déduire un état de santé), **alors** l'assistant s'abstient.
4. L'assistant n'a aucun outil d'écriture et ne voit que le dossier courant.

### Histoire 6 : coût maîtrisé et panne sans effet (priorité P2)

**Scénarios d'acceptation** :
1. Les appels au modèle passent par une file, par dossier, avec quota, vers la seule passerelle LLM de la plateforme d'hébergement.
2. Une explication déjà produite pour un bulletin scellé est servie depuis le cache.
3. La file est équitable entre dossiers, et la taille de toute entrée est bornée.
4. Le serving est démarré quand la file n'est pas vide et arrêté après un délai d'inactivité, par un ordonnanceur extérieur au binaire.
5. Une panne du serving ne bloque ni un calcul, ni une clôture, ni une émission.

## Cas limites

- Sortie hors schéma malgré le décodage contraint : refusée, un réessai, puis repli.
- Extrait présent deux fois dans le document : ambigu, donc « non trouvé », sauf si la page lève l'ambiguïté.
- Document vide, illisible ou trop long : erreur typée, saisie manuelle.
- Le serveur annonce un autre modèle que l'épinglé : erreur, repli déterministe.
- Dossier dont la clé est détruite (effacement RGPD) : ses propositions, son cache et son index sont illisibles ou purgés.

## Exigences fonctionnelles

- **EF-001** : aucune fonction IA ne calcule, n'arrondit, ne choisit un taux, ne note une personne, n'infère la santé ni ne transmet à un organisme.
- **EF-002** : les barrières B1 à B7 de l'ADR-0011 sont contrôlées par `just ci`.
- **EF-003** : toute sortie de modèle est contrainte par un schéma dérivé d'un type Rust, puis revalidée.
- **EF-004** : toute valeur proposée est lue par le code dans le document source, à l'endroit cité. C'est une quantité ou une date, jamais un montant.
- **EF-005** : tout texte produit ne contient aucune expression de quantité ni de date (B7, liste blanche) : seul le code en insère ; les valeurs y entrent par les jetons de la ligne expliquée, à clés stables, rendus avec leur libellé depuis le `BulletinScelle`.
- **EF-014** : un texte généré n'est visible d'un salarié qu'après validation par un humain, texte par texte, sans validation en masse.
- **EF-015** : une ligne de santé, ou non classée, n'entre dans aucun prompt autrement que généralisée.
- **EF-016** : chaque requête porte un `cache_salt` propre au dossier.
- **EF-017** : le travailleur IA utilise le rôle `lp_ia` ; une validation humaine ne se crée que par la fonction dédiée, sous le rôle `lp_validation`.
- **EF-018** : aucune donnée réelle n'est envoyée à un modèle avant la garantie écrite de la plateforme d'hébergement et l'AIPD.
- **EF-006** : une proposition n'est appliquée qu'après une validation humaine, champ par champ, journalisée dans le registre ; la base refuse l'état `acceptee` sans ligne de validation.
- **EF-007** : aucun NIR, IBAN, nom ni contenu médical dans un prompt, une cassette ou un journal.
- **EF-008** : le seul backend est la passerelle LLM de la plateforme d'hébergement ; sans configuration, l'IA est désactivée. Aucun serveur d'inférence à nous, aucun fournisseur externe.
- **EF-013** : seul un modèle de la table des modèles admis (licence approuvée par l'OSI, ADR-0011 §10) peut être appelé.
- **EF-009** : chaque fonction a une version déterministe, servie sans le modèle.
- **EF-010** : chaque appel est journalisé sans contenu (fonction, modèle, versions, empreinte en HMAC à clé du dossier, décision, coût) ; `tache_ia` est purgée à la fin de chaque tâche.
- **EF-011** : tout texte généré est marqué comme tel (AI Act, art. 50).
- **EF-012** : chaque fonction a sa fiche de classification AI Act.

## Critères de succès

- **CS-001** : toutes les métriques à tolérance zéro du plan d'évaluation valent zéro en CI.
- **CS-002** : les seuils de qualité, une fois calibrés, sont tenus sur les cassettes courantes.
- **CS-003** : le produit passe ses tests de bout en bout IA désactivée.
- **CS-004** : un relecteur vérifie la barrière en lançant une seule commande.

## Hors périmètre

- La veille réglementaire par IA : outillage du dépôt, hors du binaire (ADR-0011 §6), spécifiée à part.
- Le paramétrage assisté d'un dossier et les courriers (phase 3).
- Le serveur MCP : reporté (`specs/003-serveur-mcp/`, gardé comme référence).
- Toute proposition de montant.
- Tout ajustement de modèle sur des données de tenants : interdit.
