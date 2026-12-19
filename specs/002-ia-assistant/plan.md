# Plan d'implémentation : fonctions IA internes

**Spec** : `specs/002-ia-assistant/spec.md`

## Résumé

Trois lots, dans l'ordre décidé (ADR-0011). **Le lot 1 livre l'explication du bulletin (F1)** : le port, l'adaptateur de la passerelle, l'adaptateur de rejeu, les barrières B1 à B3, les jetons et l'évaluation. Il ne crée aucune proposition. Le lot 2 livre les propositions (quantités et dates seulement) et l'explication des anomalies (F2). Le lot 3 livre la saisie assistée et l'assistant. Cette étape ne contient que des documents.

## Contexte technique

- **Langage** : Rust, édition du workspace, `forbid(unsafe_code)`, `async fn` natives dans les traits.
- **Crates** : `paie-ia` (existant, vide), `paie-propositions` (nouveau, pur). Le binaire porte les effets.
- **Backend** : la passerelle LLM de la plateforme d'hébergement, et elle seule. Protocole OpenAI, clé d'API dédiée. Aucun serveur d'inférence à nous, aucun fournisseur externe.
- **Dépendances prévues**, chacune à passer par `cargo deny` avant ajout : `schemars` (MIT, déjà résolu en 1.2.3), un client HTTP sur `rustls` + ring (à choisir : un client minimal suffit pour `chat/completions` et `embeddings`), `trybuild` en développement. Aucun SDK de fournisseur.
- **Stockage** : tables `proposition`, `validation_proposition`, `tache_ia`, `journal_ia` sous RLS (dépend du stockage PostgreSQL). Rôles `lp_ia` et `lp_validation`, fonction `paie.valider_proposition`. Décisions de validation dans le registre chaîné.
- **Source des jetons** : le `BulletinScelle` de `paie-moteur` (celui du bulletin clarifié), lu par le binaire ; `paie-ia` n'en voit qu'une vue.
- **Tests** : unitaires, `sec_ia_*`, `tenant_ia_*` avec contrôles positifs, rejeu de cassettes, cible de fuzzing pour le parseur de sortie de modèle et pour l'extraction de texte des PDF.
- **Hors ligne** : aucun réseau en CI ; l'adaptateur `Passerelle` n'est jamais construit en test, c'est `Rejeu` qui répond.

## ADR et sources

| Référence | Usage |
|---|---|
| ADR-0006 | principes : l'IA propose, l'humain valide, le moteur applique |
| ADR-0011 | barrières B1 à B7, port, backend de la plateforme, modèles admis (OSI), pseudonymisation, coût, évaluation |
| ADR-0005 | RLS, registre, clé par dossier ; écart assumé : un crate de plus (voir « Complexité ») |
| ADR-0007 | un paramètre ne change que par PR ; aucune cible de proposition ne le touche |
| ADR-0008 | `Montant` : jamais dans un type de sortie de modèle, ni dans une proposition |
| Règlement (UE) 2016/679, art. 9, 22, 28 | santé, décision automatisée, sous-traitance |
| Règlement (UE) 2024/1689, art. 5, 6, 50, annexe III point 4 | fiche de classification ; calendrier à vérifier sur EUR-Lex |
| ADR-0011, « Exigences envers la plateforme d'hébergement » | point d'accès OpenAI, arrêt et démarrage, plafonds de clé |

## Vérification de la constitution

| Principe | Résultat | Justification |
|---|---|---|
| I. Conformité prouvée | Conforme | Aucune règle de paie n'est écrite ici. Une explication reprend la justification du moteur, qui cite déjà sa source. Rien de ce lot n'entre dans `CONFORMITE.md`. |
| II. Honnêteté | Conforme, à tenir | `STATUS.md` ne citera une fonction IA qu'avec ses tests et son relevé d'évaluation. Les seuils de qualité sont dits « proposés » tant qu'ils ne sont pas calibrés. |
| III. Le moteur est déterministe ; l'IA propose | **Conforme par construction, avec un risque résiduel déclaré** | Barrières B1 à B7, contrôlées par la CI. Un texte sans nombre peut rester faux : il n'est montré au salarié qu'après validation par un humain. |
| IV. Multi-tenant et vie privée | Conforme, preuve aux lots 1 et 2 ; **données réelles sous deux préalables** | Propositions, file, cache et index sous RLS ; rôle `lp_ia` ; `cache_salt` par dossier ; lignes de santé hors prompt ; empreintes en HMAC par dossier ; `tache_ia` purgée ; aucun entraînement. Préalables aux données réelles : la garantie écrite de la plateforme et l'AIPD. |
| V. Souverain et local | Conforme, **sous réserve** | L'IA est celle de la plateforme qui héberge libre-paie : aucun service externe, rien en CI. Réserve : la garantie qu'aucune donnée ne sort et l'usage des modèles **partagés** avec des données réelles restent à obtenir de la plateforme d'hébergement. D'ici là, seules des données synthétiques sont envoyées. |
| VI. Traçabilité | Conforme | ADR-0011, cette spec, PR, revue indépendante. Pas de revue juridique : ni règle, ni paramètre, ni calcul, ni format de déclaration. La fiche AI Act est à faire relire. |
| VII. Contrats gelés et paramètres datés | Conforme | `paie-types` n'est pas modifié. Aucun taux en dur : les seuils d'évaluation sont des données de test, pas des paramètres réglementaires. |
| VIII. Simplicité et exploitabilité | Conforme, avec un écart justifié | Déterministe d'abord, un seul backend, un seul modèle, arrêt à zéro piloté. Écart : un crate de plus, au lot 2. |

## Complexité (écarts justifiés)

| Écart | Pourquoi | Alternative écartée |
|---|---|---|
| Nouveau crate `paie-propositions`, au-delà de la liste de l'ADR-0005 | La barrière B1 est une propriété du graphe de dépendances : la lecture des valeurs doit vivre dans un crate qui ne dépend pas de `paie-ia`. | Un module de `paie-ia` : la séparation ne serait qu'une convention, invérifiable par la CI. |
| Ordonnanceur d'arrêt et de démarrage hors du binaire | Le binaire métier ne doit détenir aucun droit sur la plateforme. | Laisser le GPU allumé : coût permanent. Donner au binaire un compte de service : surface d'attaque. |

## Architecture

```mermaid
sequenceDiagram
    participant U as Gestionnaire
    participant B as libre-paie (binaire)
    participant P as paie-propositions
    participant I as paie-ia
    participant S as Passerelle LLM (plateforme)
    participant M as Moteur
    Note over U,M: Lot 2 et 3 (propositions). Le lot 1 (explication) s'arrête au texte à jetons.
    U->>B: dépose un document
    B->>I: pseudonymise, construit le prompt (gabarit versionné)
    I->>S: chat/completions + schéma
    S-->>I: sortie brute (non fiable)
    I->>I: serde strict, localise chaque extrait
    I-->>B: Localisation[] (aucune valeur)
    B->>P: lire(document, portée) pour chaque champ
    P-->>B: Proposition (ValeurLue, citations, origine)
    B-->>U: écran de validation, extrait en regard
    U->>B: accepte, modifie ou refuse, champ par champ
    B->>P: PropositionAcceptee (avec ValidationHumaine)
    B->>M: entrée du moteur
```

## Lots

- **Lot 1, explication du bulletin (F1), premier livrable** : ports et adaptateurs (`Passerelle`, `Rejeu`, `Faux`), types de sortie sans numérique ni chaîne nue, texte à jetons (B7), validation du texte avant affichage au salarié, pseudonymisation, lignes de santé hors prompt, `cache_salt`, rôle `lp_ia`, contrôle `barriere-ia` (B1 à B3), jeu `explication`, cassettes, évaluation de nuit, relevé des modèles et ADR de choix. Maquette de l'explication dans l'écran du bulletin.
- **Lot 2, propositions et anomalies (F2)** : `paie-propositions` (quantités et dates), barrières B4 à B6, fonction de validation et rôle `lp_validation`, tables sous RLS, écran de validation (maquette d'abord), explication d'anomalie et correction dans une liste fermée.
- **Lot 3, saisie assistée et assistant (F3 à F5)** : extraction de texte des PDF, OCR, index, assistant.

## Points ouverts

Côté plateforme d'hébergement : les exigences de l'ADR-0011 (modèles dédiés, modèles partagés et données réelles, garantie qu'aucune donnée ne sort, `response_format`, démarrage à froid, compte de service limité, tarifs). Le lot 1 se développe et se teste sans attendre (adaptateur `Rejeu`, données synthétiques) ; sa mise en service sur des données réelles attend cette garantie. Côté mainteneurs : budget ; AIPD, information des salariés, relecture juridique et validation des durées de conservation. Côté stockage : rôles `lp_ia` et `lp_validation`.
