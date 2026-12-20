# Spécification : DPAE, signalement DSN de nature 10 (essai)

**Statut** : implémentée en essai (crate `paie-dpae`), non branchée sur le serveur.
**Objet** : produire et valider la déclaration préalable à l'embauche à partir des données d'embauche, sans jamais la transmettre.

## Contexte

Toute embauche est déclarée à l'Urssaf avant de prendre effet (C. trav., L. 1221-10 et suivants,
R. 1221-1 et suivants ; textes capturés dans `fixtures/sources/dpae/`). Le format retenu est le
signalement DSN de nature 10 de la norme P27V01 (ADR-0019). Le service de dépôt en DSN n'ouvre qu'à
la fin du premier semestre 2027 : d'ici là, le fichier sert à vérifier les données, et la DPAE reste
faite à la main.

## Scénarios utilisateur et tests

### Histoire 1 : produire le signalement DPAE d'une embauche (P1)

Un gestionnaire saisit une embauche (employeur, établissement, salarié, contrat). libre-paie produit
le fichier d'essai et son rapport de validation.

**Test indépendant** : `dpae_generation_*` : trois cas de référence (CDI, CDD avec numéro technique
temporaire et naissance à l'étranger, médecine du travail interne) identiques octet pour octet aux
fichiers figés de `fixtures/dpae/generees/`, 0 anomalie au validateur natif et 0 anomalie à DSN-Val
2027.1.0.6 (relevé local).

**Scénarios d'acceptation** :
1. **Étant donné** une embauche complète et cohérente, **alors** le fichier est produit, toujours en
   essai (`S10.G00.00.005 = 01`), et deux générations donnent les mêmes octets.
2. **Étant donné** une donnée obligatoire absente, **alors** le code ne compile pas (types sans
   `Option`) ; une donnée vide, trop longue, hors format, hors énumération ou à clé fausse est
   **refusée** avec la liste des contrôles levés, sans aucune valeur personnelle.
3. **Étant donné** une incohérence documentée par le cahier (CDI sans période d'essai, CDD sans
   date de fin, CDD de plus de six mois sans période d'essai, nature de contrat ou dispositif
   interdits en DPAE, médecine interne sans contact 17…), **alors** refus.
4. **Étant donné** une déclaration constituée après la date prévisible d'embauche, plus tôt que le
   délai d'anticipation légal, ou le jour même à l'heure de l'embauche ou après, **alors** refus.

### Histoire 2 : valider un signalement DPAE (P1)

**Test indépendant** : `dpae_controles_cas_positifs_et_negatifs` (chaque contrôle évalué a un cas
levé et un cas non levé) ; `dpae_differentiel_dsn_val` (17 fixtures, codes relevés sur
DSN-Val, écarts assumés) ; `dpae_rapport_honnete` (contrôles non évalués listés) ; robustesse (proptest, fuzzing).

### Histoire 3 : ne rien divulguer (P1)

**Test indépendant** : `dpae_debug_masque_*` : chaque type qui contient une donnée personnelle, seul et
dans ses parents, ainsi que le rapport, l'erreur et le `Debug` du fichier produit, ne montrent aucune valeur
en clair ni en octets.

## Exigences

- **FR-001** Format : signalement DSN nature 10, norme P27V01 (catalogue `fixtures/dpae/P27V01/`).
- **FR-002** Essai seulement ; aucune transmission ni appel réseau.
- **FR-003** Échec fermé : aucune valeur par défaut ; le générateur relit son fichier.
- **FR-004** Délai légal lu dans le référentiel daté à la date prévisible d'embauche.
- **FR-005** Le rapport liste les contrôles non évalués et leur motif.
- **FR-006** `Debug` masqué pour toute donnée personnelle.
- **FR-007** Point d'entrée de fuzzing du validateur.

## Hors périmètre

Branchement sur le serveur et la ligne de commande (tâche suivante), format DPAE historique de
l'Urssaf (dessin d'enregistrement non obtenu), transmission et retours (CRM Bilan DPAE, CRM
informatif), régime agricole, travail temporaire, dates de naissance partiellement inconnues.
