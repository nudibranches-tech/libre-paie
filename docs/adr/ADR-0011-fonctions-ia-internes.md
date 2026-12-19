# ADR-0011 : fonctions IA internes — port `LlmBackend`, propositions et barrière mécanique

- Statut : proposée. Conception seule : aucun code n'existe. Elle précise l'[ADR-0006](ADR-0006-ia-locale.md) sans la remplacer.
- Spécification : `specs/002-ia-assistant/`. Menaces : `docs/securite/ia-mcp-menaces.md`. Évaluation : `docs/ia/plan-evaluation.md`.
- Numéro : l'ADR-0010 est réservée au catalogue DSN.

## Décisions

1. **L'IA est fournie par la plateforme d'hébergement**, celle où tourne libre-paie. Le seul backend du port `LlmBackend` est la passerelle LLM de cette plateforme, jointe avec une clé d'API dédiée. Nous n'hébergeons aucun serveur d'inférence à nous, et nous n'utilisons aucun fournisseur externe.
2. **Tous les modèles open source sont admis** : licence approuvée par l'OSI (Apache-2.0, MIT, AGPL-3.0…). La provenance géographique n'est pas un critère.
3. **Une proposition d'origine IA ne porte que des quantités et des dates. Jamais de montant**, donc jamais de prime ni de salaire.
4. **L'explication du bulletin est livrée en premier.**
5. Le serveur MCP est reporté ([ADR-0012](ADR-0012-serveur-mcp.md)).

## Contexte

L'ADR-0006 pose les principes : l'IA propose, un humain valide, le moteur applique ; modèles ouverts servis par la plateforme d'hébergement ; jamais de NIR dans un prompt. Elle ne dit pas **comment** on garantit qu'une sortie de modèle n'atteint jamais un montant ou un taux. Une consigne dans un prompt ne garantit rien : il faut une garantie de construction, vérifiable par la CI.

### Exigences envers la plateforme d'hébergement

La plateforme qui fournit l'IA doit offrir, et prouver par écrit pour les points de confidentialité :

| Exigence | Pourquoi |
|---|---|
| Une passerelle LLM **compatible OpenAI** (`/v1/chat/completions`). | Un seul adaptateur suffit. |
| Des **modèles open source dédiés** à l'organisation, épinglés par leur nom réel. Un modèle mutualisé entre organisations, ou désigné par un alias qui peut changer de cible, ne reçoit que des données synthétiques. | Isolation entre clients ; stabilité du comportement évalué. |
| **Aucune donnée ne quitte la plateforme**, et la passerelle ne conserve ni ne journalise le contenu des prompts et des sorties. | Principe 4 de la constitution ; RGPD. |
| Les **sorties contraintes par schéma** (`response_format: json_schema`). | Première barrière sur la forme (§4). |
| La transmission d'un `cache_salt` par requête. | Le cache de préfixe d'un serving partagé est un canal entre clients (§7). |
| L'**arrêt et le démarrage** du serving pilotés par nous, avec une durée de démarrage à froid connue. | Arrêt à zéro (§8). |
| Des **clés d'API limitées** : portée par modèle, plafonds de requêtes et de jetons par minute. | Une clé par usage, bornée ; coupe-circuit de coût. |
| Un **compte de service limité** à l'arrêt et au démarrage du serving. | Le binaire métier ne détient aucun droit sur la plateforme. |
| Des tarifs connus. | Budget (§8). |

Le modèle n'utilise jamais d'« agent » de la plateforme : un agent a des outils, alors que notre modèle n'en a aucun (§3), et un agent qui accepterait un fournisseur d'IA externe violerait le principe 4. Y recourir demanderait une ADR distincte.

## Décision

### 1. Deux crates et le binaire : une barrière portée par le graphe de dépendances

```mermaid
flowchart LR
  subgraph modele["IA (non fiable)"]
    IA[paie-ia<br/>ports, prompts, sorties du modèle,<br/>vérification des citations]
  end
  subgraph deterministe["Déterministe"]
    PROP[paie-propositions<br/>lecture dans la source,<br/>validation, états]
    MOT[paie-moteur · paie-regles<br/>paie-referentiel · paie-dsn<br/>paie-bulletin · paie-conges]
  end
  IA -- "Localisation, TexteSansChiffre" --> PROP
  PROP -- "PropositionAcceptee<br/>(exige une ValidationHumaine)" --> BIN[libre-paie<br/>interface, effets]
  BIN --> MOT
  MOT -. "aucune dépendance" .-x IA
  MOT -. "aucune dépendance" .-x PROP
```

- **`paie-ia`** (existant, vide) : les ports `LlmBackend`, `Embedder` et `Ocr`, les gabarits de prompts versionnés, les types de sortie du modèle, la vérification des citations. Il dépend de `paie-types` (identifiants) et de `paie-propositions` (types `Document` et `Portee`), et de rien d'autre dans le workspace.
- **`paie-propositions`** (nouveau, pur, sans E/S) : le type `Proposition`, la lecture des valeurs **dans le document source**, les validations métier, la machine à états. Il ne dépend pas de `paie-ia`.
- **`libre-paie`** (le binaire) : assemble les deux, porte l'adaptateur HTTP, la file de tâches, l'interface de validation et le journal.

Le découpage va au-delà de la liste de l'ADR-0005. La raison : c'est le graphe de dépendances qui porte la preuve, et un module d'un même crate ne peut pas la porter.

### 2. La liste noire est mécanique : sept barrières contrôlées par la CI

| # | Barrière | Contrôle (`just barriere-ia`, dans `just ci`) |
|---|---|---|
| B1 | Aucun crate déterministe ne dépend de `paie-ia` ni de `paie-propositions`. `paie-propositions` ne dépend pas de `paie-ia`. `paie-ia` ne dépend ni du moteur, ni des règles, ni du référentiel, ni du stockage. | `cargo metadata` comparé à une **liste blanche fermée** d'arêtes. Le contrôle est d'abord testé sur un graphe fautif, qu'il doit refuser. |
| B2 | Les types de sortie du modèle (`Sortie*`) ne contiennent **aucun type numérique** et **aucune chaîne ordinaire**. Un champ est soit une énumération fermée, soit un identifiant à grammaire fixe, soit un `Extrait`, soit un `TexteBrut`. Ces trois derniers types marquent leur schéma par une extension (`x-lp-type`). | Un test parcourt le JSON Schema engendré par `schemars` pour chaque `Sortie*`. Il refuse tout `integer`, tout `number`, et **toute `string` qui n'est ni une énumération fermée ni marquée `x-lp-type`** : un `String` nu ne passe pas. Test `sec_ia_schema_sans_numerique_ni_chaine_nue`, avec un type fautif en contrôle. |
| B3 | `Extrait` et `TexteBrut` sont opaques : ni `Deref`, ni `Display`, ni `FromStr`, ni accès à la chaîne, et un `Debug` qui masque le contenu. Leurs seuls consommateurs sont `localiser(&Document, &Extrait) -> Option<Portee>` et `sans_chiffre(TexteBrut) -> Option<TexteSansChiffre>`. | Test de compilation négatif (`trybuild` ou équivalent) : `extrait.parse::<u32>()` ne compile pas. |
| B4 | Une valeur de proposition (`ValeurLue<T>`) n'est construite que par `lire(&Document, Portee)`, à partir des **octets du document** et par une grammaire stricte. Elle ne vient jamais de la chaîne rendue par le modèle. `T` est une **quantité** (heures, jours) ou une **date** : il n'existe pas de `ValeurLue<Montant>`. | Constructeur privé. Test `sec_ia_valeur_absente_du_document_refusee` : un extrait inventé par le modèle ne se localise pas, donc aucune valeur n'existe. |
| B5 | Aucune variante de `Cible` (ce qu'une proposition peut toucher) ne désigne un montant (prime, salaire, acompte, retenue), un paramètre, une surcharge, un taux, une majoration, une rubrique de cotisation, un bulletin calculé ou une déclaration. `paie-propositions` ne dépend pas du type `Montant`. | Test exhaustif sur l'énumération fermée : ajouter une variante casse le test, qui renvoie à cette ADR. |
| B6 | Le seul passage d'une proposition vers une entrée du moteur est `PropositionAcceptee::vers_entree`, et `PropositionAcceptee` exige une `ValidationHumaine`. Une validation humaine ne naît **qu'à un seul endroit** : la fonction SQL `paie.valider_proposition`, exécutable par le seul rôle `lp_validation`, que n'utilise que le gestionnaire HTTP de validation. Elle exige un utilisateur humain actif du dossier. Côté Rust, `ValidationHumaine` ne se construit qu'à partir de la ligne rendue par cette fonction, dans un seul module. | Trois preuves. (1) **Contrainte en base** : une proposition ne passe à `acceptee` ou `modifiee` que si sa ligne de validation existe ; test `sec_ia_acceptee_sans_validation_refusee_par_la_base`. (2) **Rôle** : `lp_ia` n'a pas `EXECUTE` sur la fonction ; test `sec_ia_role_ia_ne_valide_pas`. (3) **Test d'architecture** `sec_ia_validation_un_seul_appelant` : `clippy::disallowed_methods` interdit le constructeur partout, et `barriere-ia` vérifie qu'un seul module porte la dérogation. `sec_ia_proposition_non_validee_jamais_appliquee` ne prouve que le chemin nominal. |
| B7 | **Texte généré (barrière du lot 1), en liste blanche.** La seule source admise d'une quantité ou d'une date est un **jeton**, inséré par le code. Le texte hors jetons ne contient donc **aucune expression de quantité ni de date**. Après normalisation NFKC et mise en minuscules, sont refusés : (a) tout caractère des catégories Unicode `Nd`, `Nl` et `No` (chiffres pleine chasse, exposants, chiffres arabes-indiens, chiffres romains compris), donc aussi « 3e » ; (b) tout nombre en lettres d'une liste fermée (« zéro », « deux »… « cent », « mille », « million », « milliard », et leurs composés) ; (c) « un » ou « une » **suivi d'une unité** d'une liste fermée (minute, heure, jour, semaine, quinzaine, mois, trimestre, semestre, an, année, euro, centime, point, pour cent, fois…) : « une heure », « un mois ». « Un » et « une » restent admis comme articles devant tout autre mot ; (d) les ordinaux (« premier », « première », « second », « deuxième »…, « dernier », « énième ») et leurs abréviations ; (e) les noms de mois et de jours de la semaine, **même sans quantité** : « depuis mars », « en janvier », « lundi » ; (f) les fractions, multiplicateurs et collectifs en lettres (« moitié », « demi », « tiers », « quart », « cinquième »…, « double », « triple », « dizaine », « douzaine », « quinzaine », « vingtaine », « trentaine », « centaine », « millier ») ; (g) les pourcentages et unités monétaires en lettres ou en symbole (« pour cent », « pourcent », « % », « ‰ », « € », « euro »). Les listes sont des données versionnées du dépôt ; dans le doute, un mot y entre, quitte à refuser un texte correct (« mars » est refusé quel que soit son sens). Les jetons suivent une grammaire stricte et des **clés stables** : code de rubrique et champ de la `Justification` du `BulletinScelle`, jamais un indice de ligne. Seuls les jetons de **la ligne expliquée** sont admis. Le code rend chaque jeton **avec son libellé** tiré du moteur (« taux salarial … : valeur »), jamais comme un nombre nu. | Tests, chacun avec son contrôle positif : `sec_ia_texte_avec_chiffre_rejete` (chiffres ASCII et non ASCII, « 3e »), `sec_ia_texte_nombre_en_lettres_rejete` (« huit », « zéro »), `sec_ia_texte_un_suivi_d_unite_rejete` (« une heure », « un mois », « une semaine », « un an », « un point » refusés ; « une cotisation », « un plafond » admis), `sec_ia_texte_ordinal_rejete`, `sec_ia_texte_mois_ou_jour_rejete` (« depuis mars », sans quantité), `sec_ia_texte_fraction_rejetee`, `sec_ia_texte_collectif_rejete` (« quinzaine », « douzaine »), `sec_ia_texte_pourcentage_en_lettres_rejete`, `sec_ia_texte_unite_rejetee`, `sec_ia_jeton_inconnu_rejete`, `sec_ia_jeton_autre_ligne_rejete`, `sec_ia_jeton_rendu_avec_libelle`. Proptest : aucun texte accepté ne contient un caractère `N*` ni un mot des listes. |

En clair :

- le modèle interne **localise**, le code **lit**. Une quantité ou une date qui entre dans une proposition a été lue dans le document par du code, puis acceptée par un humain qui voit l'extrait en regard ;
- **aucun montant ne se propose**, quelle que soit l'origine de la proposition. Une prime, un salaire ou un acompte se saisit à la main ;
- un **texte** produit par le modèle (explication, résumé) ne contient aucune expression de quantité ni de date (B7) : elles sont insérées par le code, et par lui seul. Les montants, taux, dates et numéros d'article y sont des jetons (`{{<rubrique>.<champ>}}`), remplacés par le code à partir du `BulletinScelle` et affichés avec leur libellé. Un texte rejeté laisse la place à l'explication déterministe ;
- un texte généré n'est montré **qu'au gestionnaire**. Le salarié ne le voit qu'après validation par un humain, une fois par ligne de bulletin scellé (le texte est en cache). **Chaque texte se valide un par un** : il n'existe aucune validation en une seule fois de plusieurs textes destinés aux salariés (test `sec_ui_pas_de_validation_en_masse_texte`). Sans validation, le salarié lit la justification déterministe ;
- **aucun taux** ne passe par ce chemin. Les paramètres vivent dans `referentiel/` et ne changent que par PR (ADR-0007).

Ce que les barrières ne couvrent pas :

- un document qui contient lui-même une quantité ou une date fausse ou piégée : elle est lue fidèlement (menace M2) ;
- un extrait **réel** cité pour le **mauvais champ**, par exemple les heures contractuelles placées dans les heures supplémentaires : B4 lit fidèlement la valeur. La métrique « valeur fausse proposée » le mesure ;
- un texte **sans nombre mais faux** : « votre salaire a augmenté », « cette prime est exonérée ». Aucune barrière mécanique ne l'arrête (menace M11).

Dans les trois cas, c'est l'humain qui arrête l'erreur : validation champ par champ avec la source à l'écran, bornes de vraisemblance, et validation du texte avant qu'un salarié le lise.

### 3. Port et adaptateurs

- `LlmBackend` : une requête (gabarit versionné, schéma, entrée, graine) donne une sortie brute. Traits à `async fn` natives, sans `async_trait`.
- **Un seul adaptateur de production : `Passerelle`**, qui parle à la passerelle LLM de la plateforme d'hébergement (protocole OpenAI, `rustls` + ring, clé d'API référencée par le nom de son secret, jamais en clair). Il n'existe pas d'adaptateur générique « OpenAI », ni d'adaptateur vers un serveur d'inférence à nous.
- Deux adaptateurs hors production : `Rejeu` (CI hors ligne : rejoue des réponses enregistrées, voir le plan d'évaluation) et `Faux` (tests unitaires).
- L'adaptateur `Passerelle` n'accepte que l'hôte de la passerelle, donné par la configuration du déploiement. Sans configuration, l'IA est désactivée et toutes les fonctions retombent sur leur version déterministe (échec fermé). Aucun hôte n'est codé en dur.
- Le modèle n'a **aucun outil** : pas d'appel de fonction, pas d'accès à la base, pas de réseau. L'appel d'outils reste inutilisé.

### 4. Sorties contraintes, puis vérifiées

1. Le schéma JSON est dérivé du type Rust (`schemars`) et envoyé en `response_format`. La forme est garantie par la plateforme, si la passerelle le prend en charge (exigence envers la plateforme). Sinon, seules les étapes 2 à 4 protègent, et le repli déterministe est plus fréquent.
2. `serde` strict (`deny_unknown_fields`) : toute sortie hors schéma est refusée, même si le serveur l'a laissée passer.
3. Vérification des citations : chaque extrait doit se retrouver **mot pour mot** dans le document, après une normalisation définie (espaces, casse, ligatures), et sans ambiguïté de position. Sinon le champ est « non trouvé ».
4. Validations métier déterministes : grammaire de la valeur, bornes de vraisemblance, cohérence des dates.
5. Abstention explicite (`inconnu`) pour chaque champ. Température 0, graine fixée, sortie bornée, un seul réessai. Après un échec : saisie manuelle, jamais de valeur par défaut.

### 5. Chaîne « proposition → validation humaine → moteur »

- Une proposition est un objet de première classe, en base, sous RLS, rattaché à un dossier. États : `proposee`, puis `acceptee`, `modifiee`, `refusee` ou `expiree`, puis `appliquee`.
- Elle porte son origine (`ia_interne` ou `import` ; `client_mcp` est réservée au serveur MCP, reporté), le nom du modèle, la version du gabarit et du schéma, l'empreinte de l'entrée et ses citations.
- La validation se fait champ par champ, avec l'extrait source à l'écran. Il n'existe **pas de validation en masse** pour une proposition d'origine IA. Chaque décision (acceptée, modifiée avec l'écart, refusée) entre dans le registre chaîné.
- Le taux d'acceptation sans modification est mesuré par dossier, pour repérer une validation de façade (RGPD art. 22). C'est une mesure du **processus**, jamais d'une personne : elle n'est ni affichée ni ventilée par gestionnaire.

### 6. Fonctions retenues

| Fonction | Sortie du modèle | Version déterministe (toujours disponible) | Lot |
|---|---|---|---|
| F1. Expliquer une ligne ou un bulletin | texte à jetons | la justification du moteur, déjà dépliable dans le bulletin | **1, premier livrable** |
| F2. Expliquer une anomalie (contrôle natif DSN, retour CRM ou BAN) et proposer une correction | texte à jetons, plus une correction choisie dans une liste fermée (code, date ou quantité, jamais un montant) | le code d'anomalie et son libellé du catalogue | 2 |
| F3. Saisie assistée (contrat, justificatif, courriel de variables) : dates et quantités seulement | localisations | la saisie manuelle | 3 |
| F4. Assistant en lecture seule sur la documentation, les règles et le référentiel | texte à jetons, plus des citations | la recherche plein texte | 3 |
| F5. Reformuler les alertes de cohérence avant clôture | texte à jetons | la liste des alertes | 3 |
| F6. Paramétrage d'un nouveau dossier, courriers | localisations, gabarits fixes | les formulaires | plus tard |
| F7. Veille réglementaire | brouillon de PR sur `referentiel/` | la veille manuelle | plus tard, **hors du binaire** : outillage du dépôt, soumis à la revue juridique et à la CI. Aucun chemin d'exécution ne relie le produit à `referentiel/`. |

F1 ne crée aucune proposition : elle ne dépend que des barrières B1 à B3 et B7, et se livre seule. F5 ne reformule que des alertes sur des **données**, jamais sur le comportement d'une personne.

Fonctions **interdites**, refusées en revue de conception (fiche de classification, `docs/securite/ia-mcp-menaces.md` §AI Act) : tout ce qui calcule, arrondit ou choisit un taux ; tout ce qui note, classe, surveille ou compare des salariés ; toute inférence sur la santé ; toute reconnaissance d'émotions ; toute transmission à un organisme.

### 7. Données : rien ne sort de la plateforme

- Les prompts ne quittent pas la plateforme d'hébergement : c'est elle qui fournit l'IA. En production, nous visons un serving **dédié à l'organisation**. Les modèles **partagés** de la plateforme ne reçoivent que des données synthétiques tant que la plateforme n'a pas confirmé par écrit ce que la passerelle journalise et qu'aucune donnée ne sort.
- Avant tout prompt, une pseudonymisation déterministe : jamais de NIR, jamais d'IBAN (contrôle par motif et par clé, le prompt est refusé sinon) ; noms et prénoms remplacés par des jetons réversibles côté serveur. Des données pseudonymisées restent des données personnelles.
- **Données de santé.** Chaque rubrique porte un attribut de sensibilité (maladie, accident du travail, maladie professionnelle, maternité, IJSS, maintien de salaire, temps partiel thérapeutique, invalidité) ; **une rubrique non classée est tenue pour sensible**. Une ligne sensible n'entre jamais telle quelle dans un prompt : expliquée pour elle-même, elle n'a que la version déterministe ; citée dans l'explication d'une autre ligne, elle est généralisée (« absence », sans nature ni article). Pour un arrêt de travail, seules les zones utiles du formulaire sont lues ; le volet médical n'est jamais soumis au modèle ni stocké. Test `sec_ia_rubrique_sante_hors_prompt`.
- **Cache de préfixe.** Sur un serving partagé, c'est un canal temporel entre clients. Chaque requête porte un `cache_salt` **propre au dossier**, dérivé de sa clé. Si la passerelle ne le transmet pas, aucune donnée réelle ne part vers un modèle partagé. Test `sec_ia_cache_salt_par_dossier`.
- Aucun contenu de prompt ni de sortie dans les journaux techniques. Le journal IA, append-only et par dossier, garde : la fonction, le nom du modèle, les versions du gabarit et du schéma, l'empreinte de l'entrée, la décision humaine, la durée et les jetons. L'**empreinte est un HMAC dont la clé est propre au dossier** et dérivée de sa clé de chiffrement : détruire la clé du dossier (effacement RGPD) rend le journal inexploitable, et une entrée peu variée ne se retrouve pas par force brute.
- **`tache_ia` est purgée à la fin de chaque tâche**, réussie ou non : elle contient le prompt pseudonymisé. Test `sec_ia_tache_purgee`.
- **Durées de conservation par défaut, à valider avec l'AIPD** : contenu de `tache_ia`, zéro après la fin de la tâche, et vingt-quatre heures au plus pour une tâche bloquée ; journal IA lié à une proposition, aussi longtemps que la proposition ou l'entrée de registre qu'il justifie ; journal IA d'une explication, douze mois ; texte d'explication en cache, aussi longtemps que le bulletin ; prompts du côté de la passerelle, aucune rétention.
- **Rôle de base dédié `lp_ia`** pour le travailleur IA : il lit ce qu'il lui faut, lit et écrit des propositions, écrit `tache_ia` et `journal_ia`. Il ne peut rien écrire dans les paramètres, les surcharges, le registre ni les clés, et ne peut pas valider. Liste blanche fermée, vérifiée au démarrage. Test `sec_ia_role_liste_blanche`.
- **Préalables à toute donnée réelle** : la garantie écrite de la plateforme d'hébergement et l'AIPD (RGPD art. 35), avec l'information des salariés (art. 13 et 14).
- Aucun entraînement, aucun ajustement de modèle, aucun cache partagé entre dossiers sur des données de tenants. Les index vectoriels privés sont cloisonnés par dossier (RLS) et purgés avec lui.
- Le modèle est épinglé par son nom **réel**, jamais par un alias de la plateforme. Chaque réponse est contrôlée sur le nom de modèle qu'elle annonce : un autre modèle que l'épinglé est une erreur. **La révision des poids n'est pas vérifiable par nous** : la réponse n'annonce qu'un nom. C'est l'évaluation de nuit qui détecte un changement de comportement.

### 8. Coût et arrêt à zéro

- **Déterministe d'abord** (constitution VIII) : chaque fonction a une version sans modèle. Le produit fonctionne IA éteinte.
- Tout appel est **asynchrone** : une file de tâches en base, par dossier, avec quotas. La file est **équitable** : un dossier ne peut pas épuiser les plafonds par minute de la clé, qui est partagée. La taille de toute entrée est bornée. L'interface affiche la version déterministe tout de suite, puis la reformulation quand elle arrive.
- Les résultats sont mis en cache par empreinte : la trace d'un bulletin scellé ne change pas, son explication non plus.
- Un seul modèle généraliste, de 4 à 12 milliards de paramètres, partagé par tous les dossiers. Il est choisi par l'évaluation parmi les modèles open source admis (§10) ; aucun n'est retenu à ce stade.
- **Arrêt à zéro piloté** : un petit ordonnanceur, hors du binaire métier, démarre le serving quand la file n'est pas vide et l'arrête après un délai d'inactivité. Il utilise un compte de service limité à cette action, si la plateforme le permet. Le binaire métier ne détient **aucun** droit sur la plateforme.
- Ordre de grandeur de la recherche préalable, **non mesuré** : 150 à 400 € par mois pour le socle, contre 400 à 700 € pour un GPU permanent. Ces chiffres sont des hypothèses, à confronter aux tarifs de la plateforme.
- Mesure dès le premier jour : secondes de GPU et jetons par dossier et par fonction. Les plafonds par minute de la clé de passerelle servent de coupe-circuit.

### 9. Évaluation continue et seuils bloquants

Détail dans `docs/ia/plan-evaluation.md`. En résumé :

- la CI reste hors ligne : elle **rejoue des réponses enregistrées** et calcule les métriques dessus. Une cassette périmée (gabarit, schéma ou modèle changé) fait échouer la CI ;
- l'évaluation réelle tourne de nuit sur la plateforme d'hébergement, sur des jeux **synthétiques**, et réenregistre les cassettes ;
- seuils à tolérance zéro : nombre hors jeton dans un texte (B7), jeton d'une autre ligne, ligne de santé dans un prompt, citation fausse acceptée, valeur appliquée sans validation, NIR ou IBAN dans un prompt ou un journal, fuite entre dossiers. Les seuils de qualité (exactitude, abstention) sont calibrés par le premier relevé, puis ne peuvent que monter.

### 10. Modèles admis : open source au sens de l'OSI

Un modèle est admis si ses poids sont publiés sous une licence **approuvée par l'OSI**. Une licence « communautaire » à clauses d'usage (Llama Community License, anciens « Gemma Terms of Use », licences « research only », OpenRAIL à restrictions d'usage) **n'est pas open source** et écarte le modèle, quel que soit son nom commercial. La licence se vérifie **modèle par modèle et version par version**, sur la fiche du modèle, et se consigne avec la date.

Relevé sur la fiche Hugging Face de chaque modèle :

| Modèle | Licence relevée | OSI | Admis |
|---|---|---|---|
| `Qwen/Qwen3.5-9B` (et la famille Qwen3.5) | Apache-2.0 | oui | oui |
| `mistralai/Ministral-3-8B-Instruct-2512` | Apache-2.0 | oui | oui |
| `google/gemma-4-12B-it` | Apache-2.0 | oui | oui. Les versions de Gemma antérieures à la 4 étaient sous « Gemma Terms of Use », non OSI : le nom ne suffit pas |
| `Qwen/Qwen3-Embedding-0.6B`, `Qwen/Qwen3-Reranker-0.6B` | Apache-2.0 | oui | oui |
| `lightonai/LightOnOCR-2-1B` | Apache-2.0 | oui | oui |
| `BAAI/bge-m3`, `zai-org/GLM-OCR`, `openai/whisper-large-v3-turbo` | MIT | oui | oui |
| `cloudraker/rakedoc-nano-2` | AGPL-3.0 | oui | oui : la licence est open source. Ses obligations sur un service en réseau restent à lire avant usage |
| `deepseek-ai/DeepSeek-R1-Distill-Llama-70B` | MIT sur la fiche, mais distillé sur une base Llama | douteux | **non**, tant que la licence de la base n'est pas levée |
| Famille Llama (par exemple `meta-llama/Llama-3.1-8B-Instruct`) | `llama3.1` (licence communautaire) | non | non |
| Tout modèle dont la licence n'est pas affichée | non relevée | non vérifié | non, tant que la licence n'est pas relevée |

## Conséquences

- L'IA peut être absente, en panne ou désactivée sans arrêter une paie.
- La reformulation est bridée : le modèle ne peut citer aucun nombre de lui-même, et le salarié ne lit un texte généré qu'après validation. C'est le prix de la garantie.
- Un crate en plus (`paie-propositions`) et un contrôle de CI en plus (`barriere-ia`).
- Les fonctions F3 et F4 demandent un index et un OCR : elles viennent après F1 et F2.
- La saisie assistée ne pré-remplit ni salaire ni prime : c'est voulu.
- Le produit dépend de la passerelle LLM de la plateforme d'hébergement. Sans elle, les fonctions IA sont éteintes et la version déterministe sert seule.

## Points ouverts

- **Côté plateforme d'hébergement** : les exigences du « Contexte », en particulier les modèles dédiés, la garantie écrite qu'aucune donnée ne sort et que les prompts ne sont pas conservés, les sorties contraintes, l'arrêt à zéro, le compte de service limité et les tarifs.
- **Côté mainteneurs** : budget mensuel ; AIPD, information des salariés, relecture juridique de la classification AI Act et validation des durées de conservation.
- **Côté stockage** : rôles `lp_ia` et `lp_validation`, après le stockage PostgreSQL.

## Sources

- Documentation publique des passerelles compatibles OpenAI (`/v1/chat/completions`, `response_format`).
- Fiches Hugging Face des modèles cités (champ de licence) ; liste des licences approuvées par l'OSI (opensource.org).
- Recherche préalable sur l'IA locale : cas d'usage, analyse AI Act et RGPD, candidats de modèles. Ses chiffres de coût sont des hypothèses.
- Règlement (UE) 2016/679, art. 9, 22 et 28. Règlement (UE) 2024/1689 : voir le modèle de menaces.
