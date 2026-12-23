# ADR-0024 : explication du bulletin, première fonction d'IA (F1)

- Statut : proposée.
- Précise l'[ADR-0011](ADR-0011-fonctions-ia-internes.md) pour la fonction F1, sans la remplacer ; respecte l'[ADR-0006](ADR-0006-ia-locale.md).
- Spécification : `specs/012-explication-bulletin/`. Évaluation : [`docs/ia/plan-evaluation.md`](../ia/plan-evaluation.md), section « F1 ».

## Contexte

L'ADR-0011 annonce l'explication du bulletin comme premier livrable d'IA et fixe ses barrières (B1 à B3, B7). Il faut maintenant trancher ce qu'elle ne dit pas : la forme exacte de l'entrée, le garde-fou réellement codé, la version sans IA, la configuration, les droits par rôle et l'écran.

## Décisions

### 1. L'entrée : les lignes imprimées, pseudonymisées par construction

```mermaid
flowchart LR
  B[BulletinClarifie<br/>paie-bulletin] -- "lignes_explicables()<br/>cellules imprimées + sources" --> S[libre-paie<br/>bordure]
  S -- "Ligne × n, noms à refuser" --> P[BulletinPseudonymise<br/>paie-ia]
  P -- "lignes non sensibles<br/>sans sources" --> M[(Passerelle<br/>compatible OpenAI)]
  M -- "texte à jetons" --> G[Garde-fou<br/>paie-ia]
  G -- "accepté : jetons rendus" --> E[Écran 06]
  G -- "refusé" --> D[Gabarit déterministe] --> E
  P --> D
```

- `paie-bulletin` expose `BulletinClarifie::lignes_explicables()` : chaque ligne (rémunération, cotisations, totaux, nets, impôt, net à payer) avec ses **cellules imprimées telles quelles** (le document commun aux rendus HTML et PDF), sa note de calcul, ses sources (mention de l'article R. 3243-1 ou de l'arrêté du 25/02/2016 avec son identifiant LEGI, règle Catala ou étape du moteur, paramètres du référentiel, arrondi) et ses rubriques. Les encarts d'identité ne sont jamais lus.
- `paie-ia` ne dépend que de bibliothèques génériques : ni moteur, ni bulletin, ni référentiel, ni stockage (B1). Le binaire copie les lignes dans `paie_ia::Ligne`.
- `BulletinPseudonymise::nouveau` refuse (échec fermé) un texte destiné au prompt qui ressemble à un NIR (treize chiffres ou plus) ou à un IBAN, ou qui contient un nom passé par l'appelant (salarié, employeur, raison sociale), sans casse ni accents.
- Les **sources ne sont pas transmises** au modèle : le code les affiche lui-même sous chaque explication. Le modèle reçoit le libellé, la section, les champs (jeton, intitulé, valeur imprimée) et la note.
- Les valeurs imprimées sont transmises, comme le demande la conception : le modèle explique mieux une ligne dont il voit le montant. Il ne peut pas les recopier (§2).

### 2. Le garde-fou : deux barrières indépendantes

1. **Barrière B7 (prose).** Le modèle cite une valeur par un jeton `{{champ}}` d'un champ de **la ligne expliquée** (ou `{{libelle}}`), remplacé par le code par « valeur imprimée (intitulé) ». Hors jetons, après NFKC, minuscules et retrait des accents, sont refusés : tout caractère `N*` (dont pleine chasse, exposants, chiffres romains et arabes-indiens), les nombres en lettres, « un »/« une » suivi d'une unité, les ordinaux (et tout mot en « -ième »), les noms de mois et de jours, fractions et collectifs, monnaies et pourcentages (mots et symboles), et les **sujets interdits** (santé, évaluation de la personne). Un mot qui figure dans le libellé de la ligne est admis : « maladie » pour la cotisation maladie, « T1 » pour la tranche 1 de retraite. Les listes sont des données versionnées (`crates/paie-ia/donnees/garde-texte.txt`).
2. **Barrière des nombres (texte final).** Une fois les jetons rendus, chaque nombre du texte doit être imprimé tel quel sur la ligne (valeurs, libellé, intitulés), séparateurs de milliers retirés. Elle est indépendante de la première : chacune arrête seule un nombre inventé (test `sec_ia_chaque_barriere_arrete_seule_un_nombre_invente`).

Une seule faute (texte, jeton, clé inconnue, en double ou sensible, sortie hors schéma, modèle annoncé différent, réponse tronquée) **rejette toute la réponse**, qui est remplacée par l'explication déterministe. Le motif, pris dans une liste fermée, est journalisé.

Les jetons portent le nom du champ seul (`{{base}}`), pas `{{<rubrique>.<champ>}}` comme l'esquisse l'ADR-0011 : la portée est la ligne expliquée, donnée par la clé de l'entrée. La propriété est la même (seuls les jetons de la ligne expliquée sont admis), l'écriture est plus simple pour le modèle.

### 3. Les lignes sensibles n'entrent jamais dans un prompt

Liste blanche **fermée** (`crates/paie-ia/donnees/lignes-non-sensibles.txt`) : une ligne n'est transmise que si toutes ses rubriques du moteur y figurent (ou, sans rubrique, sa clé). L'absence maladie, le maintien de salaire, et toute rubrique inconnue n'y sont pas : ces lignes n'ont que l'explication déterministe. Les cotisations « maladie » et « accidents du travail » y sont : ce sont des contributions dues pour tous, pas une donnée sur la personne.

### 4. L'explication déterministe existe toujours

`paie_ia::sans_ia` : pour chaque ligne, un gabarit (« La ligne « … » (section) indique : intitulé valeur ; … Calcul : note. ») et la liste de ses sources. Elle sert quand l'IA est désactivée, quand le lecteur n'a pas droit à l'IA, et comme repli de toute réponse refusée. Le produit fonctionne IA éteinte.

### 5. Configuration, client et journal

- Variables `LIBRE_PAIE_IA` (`desactivee` par défaut, ou `passerelle`), `LIBRE_PAIE_IA_URL` (point `chat/completions` complet), `LIBRE_PAIE_IA_MODELE` (nom réel épinglé), `LIBRE_PAIE_IA_CLE_FILE` (fichier de la clé, jamais la clé), `LIBRE_PAIE_IA_DELAI` (1 à 120 s, 20 par défaut). Une variable posée sans `LIBRE_PAIE_IA=passerelle` arrête le démarrage.
- `https` exigé, sauf `http` vers `127.0.0.1` ou `[::1]` en adresse littérale (passerelle simulée des tests, relais local). Pas d'identifiants dans l'URL.
- Client hyper + rustls + ring, racines du système (même pile que l'OIDC, aucune dépendance nouvelle dans le graphe). Réponse bornée à 256 Kio, délai borné, un seul essai.
- Requête : température nulle, graine fixe, sortie bornée, `response_format` en JSON Schema strict (clés en énumération fermée, texte marqué `x-lp-type`), aucun outil, `cache_salt` propre au dossier (HMAC-SHA256 de l'identifiant du cabinet et du dossier sous la clé d'API, donc impossible à deviner par un autre client de la passerelle).
- Journal d'audit : l'action `expliquer_bulletin_ia` est journalisée **avant** l'appel (action sensible), puis l'événement `explication_bulletin` : issue, motif du repli, modèle, version du gabarit, durée, jetons. Jamais de prompt, de texte, de nom ni de montant.

L'empreinte HMAC de l'entrée prévue par l'ADR-0011 §7 n'est pas journalisée dans ce lot : elle ne sert qu'au cache des explications, qui n'existe pas encore, et sa clé doit dériver de la clé du dossier (stockage). Elle viendra avec le cache.

### 6. Droits et écran

- Bouton « Expliquer ce bulletin » sur l'écran 06, pour tout lecteur du bulletin (`LireBulletin`). Formulaire `POST` avec jeton CSRF, amélioré par htmx (seule la zone `#explication` est remplacée) ; sans JavaScript, la page entière revient avec l'explication.
- Nouvelle action `ExpliquerBulletinIa`, accordée aux seuls **responsable et gestionnaire du cabinet**. L'employeur, le salarié et le manager reçoivent l'explication déterministe, et la passerelle n'est pas appelée. C'est l'application stricte de l'ADR-0011 §2 : un texte généré n'est montré qu'au gestionnaire tant que la validation humaine d'un texte n'existe pas.
- Un texte généré porte la mention visible « Texte généré par une IA locale, les montants font foi sur le bulletin. », et chaque ligne générée une pastille « IA ».

### 7. Synchrone, borné, sans cache dans ce lot

L'appel est fait pendant la requête, borné par le délai. L'ADR-0011 §8 prévoit une file asynchrone par dossier et un cache par empreinte : ils viendront avec le stockage des explications. Sans eux, chaque clic refait un appel ; les plafonds de la clé de la passerelle restent le coupe-circuit.

## Conséquences

- La fonction marche sans IA ; avec IA, aucun nombre n'est écrit par le modèle et chaque nombre affiché est prouvé présent sur la ligne.
- Le garde-fou refuse des textes corrects (« neuf » au sens de nouveau, « mars »…) : c'est voulu, le repli est l'explication déterministe.
- Un texte **sans nombre mais faux** n'est arrêté par aucune barrière mécanique (menace M11 de l'ADR-0011) : c'est pourquoi il reste réservé au gestionnaire et marqué « IA ».

## Points ouverts

- Validation humaine d'un texte avant lecture par le salarié, file asynchrone, cache et empreinte HMAC par dossier : suites, après le stockage des explications.
- Contrôle de CI `barriere-ia` (graphe de dépendances, B1) : non écrit dans ce lot ; `paie-ia` ne dépend aujourd'hui d'aucune crate du workspace.
- Côté mainteneurs : garanties écrites de la plateforme (ADR-0011, « Exigences »), choix du modèle par l'évaluation, AIPD avant toute donnée réelle. Rien n'est activé par défaut.
