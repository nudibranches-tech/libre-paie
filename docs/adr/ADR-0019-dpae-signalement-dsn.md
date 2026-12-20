# ADR-0019 : DPAE produite comme signalement DSN de nature 10, en essai seulement

- Statut : proposée. Répond à l'issue « DPAE : génération et validation de la déclaration préalable à l'embauche (essai) » et à `specs/007-dpae/`.
- Contexte : ADR-0005 (monolithe modulaire), ADR-0007 et ADR-0009 (référentiel daté), ADR-0010 (catalogue de la norme DSN en données).

## Contexte

La déclaration préalable à l'embauche (C. trav., L. 1221-10 et suivants, R. 1221-1 et suivants) se
transmet aujourd'hui à l'Urssaf par trois canaux : formulaire en ligne, fichier (EDI) ou API. Deux
formats de fichier coexistent :

1. le **format DPAE historique** de l'Urssaf (« format 120 », à plat ou XML), décrit par un
   « dessin d'enregistrement » auquel renvoie le guide d'implémentation de l'API DPAE (Urssaf,
   v1.1 du 30/03/2017). Ce dessin n'est **pas publié** sur une page que nous avons pu lire : les
   sites de l'Urssaf refusent les connexions de l'environnement de travail, et seules des copies
   anciennes et non officielles circulent ;
2. le **signalement DPAE de la DSN** : nature de déclaration `10` (`S20.G00.05.001`), créé avec la
   norme P26V01 et présent dans la norme **P27V01** (cahier technique CT2027.1.3 du 06/11/2026,
   §5.7 et arborescence page 125), entièrement décrit par les tableurs officiels que le dépôt
   exploite déjà pour la DSN mensuelle. La fiche n° 3300 de la base de connaissances net-entreprises « Déclaration préalable à l'embauche (DPAE) en DSN », modifiée le 15/10/2026
   (consultée le 2026-12-20), annonce l'ouverture du service à la fin du premier
   semestre 2027 ; le signalement est **facultatif** : les canaux historiques restent ouverts.

L'outil officiel DSN-Val 2027.1.0.6 contrôle les fichiers de nature 10 et tourne en local : c'est un
oracle gratuit, comme pour la DSN mensuelle (ADR-0010).

## Décision

1. **Format** : libre-paie produit la DPAE sous la forme du **signalement DSN de nature 10, norme
   P27V01**. C'est le seul format officiel en vigueur dont la documentation complète est lisible et
   dont un oracle local existe. Le format historique est écarté tant que son dessin
   d'enregistrement n'est pas obtenu de source officielle (issue d'action humaine).
2. **Crate séparée `paie-dpae`**, qui ne dépend de `paie-dsn` que pour la lecture du format
   physique et la compilation des expressions du cahier. Son catalogue est séparé
   (`fixtures/dpae/P27V01/`, extrait par `extraire_catalogue_dpae.py` avec la colonne « 10 » du
   tableau des usages et l'arborescence DPAE du cahier) : le validateur de la DSN mensuelle et
   celui de la DPAE évoluent sans se gêner.
3. **Essai seulement** : le générateur écrit toujours `S10.G00.00.005 = 01` ; l'API n'a pas de
   variante « réel ». Aucune transmission, aucun appel réseau dans la crate. L'envoi réel exigera
   une nouvelle ADR, la revue juridique des règles et une action humaine.
4. **Validateur natif en échec fermé** : format physique, structure du modèle DPAE (un seul
   salarié, un seul contrat, au moins un contact), usages de la nature 10, contrôles génériques,
   62 contrôles explicites du cahier, et règle de délai du Code du travail. Chaque contrôle du
   cahier porté par une rubrique admise a un traitement écrit (`evalue` ou un motif) ; le
   chargement refuse un catalogue où la liste `evalue` diffère du code. Le générateur relit son
   propre fichier et refuse la moindre anomalie bloquante.
5. **Délai légal en paramètre daté** : le nombre maximal de jours d'anticipation est lu dans
   `referentiel/divers/dpae-delai-anticipation-max-jours.toml` à la date prévisible d'embauche
   (`non_validee` tant qu'il n'est pas relu sur la source primaire). Une déclaration tardive ou
   prématurée est refusée ; le jour même, le générateur exige qu'elle précède l'heure prévisible
   d'embauche (l'heure de constitution est une entrée, non écrite dans le fichier).
6. **Vie privée** : tout type qui porte une donnée personnelle a un `Debug` écrit à la main et
   masqué ; les rapports et erreurs ne citent que des identifiants de rubrique et de contrôle.

## Conséquences

- Tant que le service DPAE en DSN n'est pas ouvert (annoncé pour la fin du premier semestre 2027),
  le fichier produit ne peut être déposé nulle part : la DPAE reste **manuelle** (formulaire Urssaf)
  pour un premier client. Le fichier d'essai sert à préparer et vérifier les données.
- Le format historique (format 120) reste à couvrir si le service en DSN tarde : il faut d'abord
  obtenir son dessin d'enregistrement officiel.
- Les contrôles du cahier non évalués (tables externes, rubriques non émises) sont listés dans le
  rapport et dans `CONFORMITE.md`.
