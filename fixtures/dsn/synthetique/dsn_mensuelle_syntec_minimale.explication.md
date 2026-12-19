# DSN mensuelle synthétique minimale : explication ligne à ligne

> **FICTIF : AUCUNE DONNÉE RÉELLE.** L'entreprise, son SIREN/SIRET, les deux salariés, leurs NIR, adresses, dates et montants sont inventés.
> Le fichier `dsn_mensuelle_syntec_minimale.dsn` est un envoi **d'essai** (`S10.G00.00.005 = 01`). Un fichier DSN n'admet aucune ligne de commentaire :
> le marquage « fictif » est donc porté par les valeurs (raison sociale, noms, version du logiciel `0.0.0-FICT`) et par ce document.
> **Ne jamais déposer ce fichier sur net-entreprises.fr, même en test** : l'environnement de test exige des SIRET et NIR réels.

## Ce que le fichier est, et n'est pas

- **Structurellement valide** : validé le 2026-12-18 par DSN-Val 2027.1.0.6 (outil officiel du GIP-MDS, exécuté en local, non redistribuable) : **0 anomalie** (après changement de SIREN et de NIR).
  La sortie complète de DSN-Val n'est pas versionnée (licence) ; elle se rejoue localement (`docs/dsn/depot.md`, §« DSN-Val comme oracle »).
- **Pas un bulletin** : les montants (salaires, bases, cotisations, PAS, net) sont **arbitraires** et ne sont pas calculés selon le droit. Les totaux agrégés des blocs
  `S21.G00.20`, `S21.G00.22`, `S21.G00.23` ne sont **pas** cohérents avec les cotisations individuelles. Ce fichier ne prouve **aucune règle de paie** (principe 1 de `CLAUDE.md`) ;
  il sert à tester le **format** : génération, analyse et contrôles de structure et de cohérence.
- **Syntec (IDCC 1486)** : le code convention est déclaré, mais aucun minimum conventionnel ni aucune règle Syntec n'est testé ici.

## Identifiants fictifs mais structurellement valides

| Élément | Valeur | Propriété vérifiée |
|---|---|---|
| SIREN | `999999980` | clé de Luhn correcte (CSL-11 de `S10.G00.01.001`) ; **absent de l'annuaire public** (voir preuve) |
| SIRET de l'établissement | `99999998000017` (NIC `00017`) | clé de Luhn correcte sur les 14 chiffres (CCH-11 de `S10.G00.01.002`) ; absent de l'annuaire public |
| NIR salariée (cadre) | `1900375999001` + clé `64` (soit `190037599900164`) | clé = 97 − (NIR13 mod 97) ; sexe 1, né en 1990, mois 03 ; département `75`, commune `999`, ordre `001` |
| NIR salarié (ETAM) | `2921175999002` + clé `43` (soit `292117599900243`) | idem ; sexe 2, né en 1992, mois 11 ; département `75`, commune `999`, ordre `002` |

**Preuve d'absence dans l'annuaire des entreprises** (API publique `recherche-entreprises.api.gouv.fr`, consultée le 2026-12-18) :
`GET /search?q=999999980` → `total_results: 0` ; `GET /search?q=99999998000017` → `total_results: 0`.
(L'ancien SIREN `999999998`, retenu à tort en première version, **existe** dans cet annuaire, rattaché à une personne physique : il a été abandonné ; `999999972` existe aussi.)
Une absence à une date donnée ne garantit pas qu'un tel SIREN ne sera jamais attribué : les fixtures ne sont jamais déposées.

**NIR structurellement valides mais impossibles** : le NIR respecte la forme du cahier (CSL de `S21.G00.30.001`, CCH-11, 13, 16) et sa clé est exacte, mais la **commune `999` du département `75` n'existe pas** (voir la preuve ci-dessous). Aucun NIR réel ne peut donc coïncider. Le cahier ne contrôle pas l'existence de la commune : le fichier passe DSN-Val.

**Preuve que le code commune `75999` n'a jamais existé** : Code officiel géographique de l'INSEE, millésime au 1er janvier 2026, page https://www.insee.fr/fr/information/8740222, archive `https://www.insee.fr/fr/statistiques/fichier/8740222/cog_ensemble_2026_csv.zip` (sha256 `5c037e2977c9d476cfe2e7b7f923bbe09a87cbe448c59e492a71ef6a917aa53f`), consultée le 2026-12-19. Le fichier `v_commune_depuis_1943.csv` (communes et arrondissements de **1943 à aujourd'hui**) contient pour le département `75` exactement 101 codes : `75001` à `75081` (80 communes de l'ancien département de la Seine, par exemple `75001` Alfortville et `75081` Vitry-sur-Seine, valables du 1943-01-01 au 1968-01-01), `75056` (Paris) et `75101` à `75120` (arrondissements de Paris). `75999` n'y figure pas, ni dans aucun autre fichier de l'archive (`grep 75999` : 0 occurrence). Le COG ne couvre que les communes ; un code `999` pour les naissances à l'étranger (département `99`) est une autre convention du NIR, sans rapport avec le département `75`.
Le département `96`, lui, n'existe plus après 1968 : le cahier l'établit (CCH-11 de `S21.G00.30.001`, qui interdit `96` pour une naissance en 1968 ou après, et CCH-11 de `S21.G00.30.014` pour le code département déclaré). Un NIR en `96` pour une naissance en 1990 est donc **rejeté par le cahier**, ce qui ne permet pas d'en faire une fixture valide : il sert de fixture invalide `invalide_departement_inexistant.dsn`. Les naissances antérieures à 1968 avec `96` (version précédente) étaient plausibles : abandonné.
La clé du NIR ne se déclare pas en DSN (13 chiffres seulement).

## Les deux salariés

- **Cadre au forfait jours** (Alice EXEMPLE, née en 1990, 36 ans en janvier 2027) : statut conventionnel `04` (autres cadres), catégorie retraite complémentaire `01` (cadre), PCS-ESE `388a`,
  unité de mesure de la quotité `20` (forfait jour), quotité `18.17` (jours par mois, plafonnée à 31 par CCH-12 de `S21.G00.40.011`).
- **ETAM** (Bastien MODELE, né en 1992, 35 ans en janvier 2027) : statut `05` (profession intermédiaire), catégorie `04` (non cadre), PCS-ESE `478a`, unité `10` (heure), quotité `151.67`,
  avec un bloc `S21.G00.53` (activité) exigé par CCH-15 de `S21.G00.40.011` quand l'unité est l'heure.

## Choix à relire (marqués « à confirmer »)

- Cadre au forfait jours : la quotité mensuelle `18.17` est acceptée par DSN-Val, mais la règle de déclaration du forfait jours (quotité, maintien d'assiette `S21.G00.40.085`, proratisation `S21.G00.40.084`) n'est **pas** tranchée : `non_validee`, à relire sur le cahier (§ `S21.G00.40.011`–`013`, `084`, `085`) avant tout usage de production.
- Code risque AT/MP `723ZAB` et taux `1.00` : valeurs présentes dans la table des codes risque, choisies pour passer le contrôle CRE. Elles ne disent rien du vrai classement d'une entreprise Syntec.
- Organisme de prévoyance `P0002` et destinataire Urssaf `78861779300013` (Urssaf Île-de-France) : identifiants d'organismes publics présents dans les tables de référence P27V01, sans lien avec une adhésion réelle.

## Le fichier, ligne par ligne


| Ligne | Rubrique | Valeur | Explication |
|---|---|---|---|
| | **S10.G00.00** | | |
| 1 | `S10.G00.00.001` | `LIBRE-PAIE` | Nom du logiciel émetteur. |
| 2 | `S10.G00.00.002` | `NUDIBRANCHES TECH` | Nom de l'éditeur (Nudibranches Technologies, abrégé à 20 caractères). |
| 3 | `S10.G00.00.003` | `0.0.0-FICT` | Version du logiciel, limitée à 10 caractères ; `FICT` signale le caractère fictif. |
| 4 | `S10.G00.00.005` | `01` | `01` = fichier d'essai (jamais `02` pour une fixture). |
| 5 | `S10.G00.00.006` | `P27V01` | Version de la norme : `P27V01`. |
| 6 | `S10.G00.00.007` | `01` | Point de dépôt `01` = net-entreprises. |
| 7 | `S10.G00.00.008` | `01` | Type d'envoi `01` = envoi normal. |
| | **S10.G00.01** | | |
| 8 | `S10.G00.01.001` | `999999980` | SIREN fictif de l'émetteur (clé de Luhn correcte). |
| 9 | `S10.G00.01.002` | `00017` | NIC fictif de l'émetteur (SIRET complet valide). |
| 10 | `S10.G00.01.003` | `ENTREPRISE FICTIVE SYNTEC SAS` | Raison sociale, marquée « FICTIVE ». |
| 11 | `S10.G00.01.004` | `1 RUE DE L EXEMPLE` | Adresse de l'émetteur : exigée avec le code postal (CCH-12). |
| 12 | `S10.G00.01.005` | `75001` | Code postal. |
| 13 | `S10.G00.01.006` | `PARIS` | Localité (obligatoire dès que le code postal est présent). |
| | **S10.G00.02** | | |
| 14 | `S10.G00.02.002` | `CONTACT FICTIF` | Contact fictif chez l'émetteur. |
| 15 | `S10.G00.02.004` | `contact@exemple.invalid` | Adresse mél sur le domaine réservé `.invalid`. |
| 16 | `S10.G00.02.005` | `0100000000` | Téléphone fictif. |
| | **S20.G00.05** | | |
| 17 | `S20.G00.05.001` | `01` | Nature `01` = DSN mensuelle. |
| 18 | `S20.G00.05.002` | `01` | Type `01` = déclaration normale. |
| 19 | `S20.G00.05.003` | `11` | Fraction `11` : pas de fractionnement. |
| 20 | `S20.G00.05.004` | `0` | Numéro d'ordre `0`. |
| 21 | `S20.G00.05.005` | `01012027` | Mois principal déclaré : janvier 2027 (le 1er du mois). |
| 22 | `S20.G00.05.007` | `03022027` | Date de constitution du fichier (fictive : 3 février 2027). |
| 23 | `S20.G00.05.008` | `01` | Champ `01` = déclaration totale. |
| 24 | `S20.G00.05.010` | `01` | Devise `01` = euro. |
| | **S21.G00.06** | | |
| 25 | `S21.G00.06.001` | `999999980` | SIREN de l'entreprise (fictif). |
| 26 | `S21.G00.06.002` | `00017` | NIC du siège. |
| 27 | `S21.G00.06.004` | `1 RUE DE L EXEMPLE` | Adresse de l'entreprise (CCH : adresse complète exigée). |
| 28 | `S21.G00.06.005` | `75001` | Code postal. |
| 29 | `S21.G00.06.006` | `PARIS` | Localité. |
| 30 | `S21.G00.06.015` | `1486` | IDCC `1486` : convention collective Syntec (table IDCC). |
| | **S21.G00.11** | | |
| 31 | `S21.G00.11.001` | `00017` | NIC de l'établissement (SIRET = SIREN + NIC). |
| 32 | `S21.G00.11.003` | `1 RUE DE L EXEMPLE` | Adresse de l'établissement. |
| 33 | `S21.G00.11.004` | `75001` | Code postal. |
| 34 | `S21.G00.11.005` | `PARIS` | Localité. |
| 35 | `S21.G00.11.022` | `1486` | IDCC principal de l'établissement : `1486` (Syntec). |
| | **S21.G00.15** | | |
| 36 | `S21.G00.15.001` | `PREV-FICTIF-01` | Référence fictive du contrat de prévoyance (bloc d'adhésion, cité par `S21.G00.70.013`). |
| 37 | `S21.G00.15.002` | `P0002` | Code d'un organisme de prévoyance présent dans la table de référence ; sans lien avec une adhésion réelle. |
| 38 | `S21.G00.15.004` | `01` | Personnel couvert `01`. |
| 39 | `S21.G00.15.005` | `1` | Identifiant technique d'adhésion `1`, référencé par les affiliations. |
| | **S21.G00.20** | | |
| 40 | `S21.G00.20.001` | `78861779300013` | SIRET de l'Urssaf destinataire (table des organismes). |
| 41 | `S21.G00.20.005` | `3000.00` | Montant du versement : **arbitraire**, non cohérent avec les cotisations. |
| 42 | `S21.G00.20.006` | `01012027` | Début de période de rattachement. |
| 43 | `S21.G00.20.007` | `31012027` | Fin de période de rattachement. |
| 44 | `S21.G00.20.010` | `02` | Mode de paiement `02` = virement (le prélèvement SEPA exigerait IBAN et BIC : CCH-12). |
| | **S21.G00.22** | | |
| 45 | `S21.G00.22.001` | `78861779300013` | Bordereau de cotisation due : SIRET de l'Urssaf. |
| 46 | `S21.G00.22.003` | `01012027` | Début de période de rattachement. |
| 47 | `S21.G00.22.004` | `31012027` | Fin de période de rattachement. |
| 48 | `S21.G00.22.005` | `3000.00` | Total de cotisations : arbitraire. |
| | **S21.G00.23** | | |
| 49 | `S21.G00.23.001` | `100` | Code de cotisation agrégée (CTP) : valeur de test. |
| 50 | `S21.G00.23.002` | `920` | Qualifiant d'assiette `920` = autre assiette. |
| 51 | `S21.G00.23.004` | `7400.00` | Assiette agrégée : arbitraire. |
| 52 | `S21.G00.23.005` | `3000.00` | Cotisation agrégée : arbitraire. |
| | **S21.G00.30** | | |
| 53 | `S21.G00.30.001` | `1900375999001` | NIR fictif sur 13 chiffres (voir le tableau d'identifiants). |
| 54 | `S21.G00.30.002` | `EXEMPLE` | Nom de famille fictif. |
| 55 | `S21.G00.30.004` | `ALICE` | Prénom fictif. |
| 56 | `S21.G00.30.006` | `15031990` | Date de naissance : l'année et le mois doivent concorder avec le NIR (CCH-11 de `S21.G00.30.006`). |
| 57 | `S21.G00.30.007` | `PARIS` | Lieu de naissance : nom de la localité en toutes lettres (`PARIS`), jamais un code commune (définition de la rubrique, cahier CT2027.1.3). |
| 58 | `S21.G00.30.008` | `2 RUE DU MODELE` | Adresse fictive (obligatoire avec le code postal). |
| 59 | `S21.G00.30.009` | `69001` | Code postal. |
| 60 | `S21.G00.30.010` | `LYON` | Localité. |
| 61 | `S21.G00.30.013` | `01` | Codification UE `01` = France. |
| 62 | `S21.G00.30.014` | `75` | Département de naissance `75` ; sans `99`, `S21.G00.30.007` est exigé (CCH-11). Le `96` est refusé pour une naissance en 1990 (voir `invalide_departement_inexistant.dsn`). |
| 63 | `S21.G00.30.015` | `FR` | Code pays de naissance (ISO 3166-1 alpha-2) : `FR`. |
| | **S21.G00.40** | | |
| 64 | `S21.G00.40.001` | `02092019` | Date de début du contrat. |
| 65 | `S21.G00.40.002` | `04` | Statut conventionnel : `04` autres cadres (cadre), `05` profession intermédiaire (ETAM). |
| 66 | `S21.G00.40.003` | `01` | Catégorie retraite complémentaire : `01` cadre, `04` non cadre (CCH-11/16/17 de `S21.G00.40.003`). |
| 67 | `S21.G00.40.004` | `388a` | PCS-ESE : `388a` ingénieurs et cadres d'étude en informatique ; `478a` techniciens d'étude en informatique. |
| 68 | `S21.G00.40.006` | `INGENIEUR ETUDE ET DEVELOPPEMENT` | Libellé de l'emploi (pas de caractère répété plus de deux fois : CSL-11). |
| 69 | `S21.G00.40.007` | `01` | Nature du contrat `01` = CDI de droit privé. |
| 70 | `S21.G00.40.008` | `99` | Dispositif de politique publique `99` = sans dispositif. |
| 71 | `S21.G00.40.009` | `C2019-0001` | Numéro de contrat : repris tel quel dans `S21.G00.51.010`, `S21.G00.86.005`. |
| 72 | `S21.G00.40.011` | `20` | Unité de mesure de la quotité : `20` forfait jour (cadre), `10` heure (ETAM). |
| 73 | `S21.G00.40.012` | `18.17` | Quotité de référence de l'entreprise pour la catégorie. En forfait jour, plafonnée à 31 (CCH-12). **À confirmer** (voir plus haut). |
| 74 | `S21.G00.40.013` | `18.17` | Quotité du contrat (identique à la référence : temps plein). |
| 75 | `S21.G00.40.014` | `10` | Modalité `10` = temps plein. |
| 76 | `S21.G00.40.016` | `99` | Complément de base `99` = non applicable (hors Alsace-Moselle). |
| 77 | `S21.G00.40.017` | `1486` | Convention collective applicable : `1486`. |
| 78 | `S21.G00.40.018` | `200` | Régime de base maladie `200` = régime général. |
| 79 | `S21.G00.40.019` | `99999998000017` | Lieu de travail : SIRET complet de l'établissement (sinon un bloc `S21.G00.85` est exigé). |
| 80 | `S21.G00.40.020` | `200` | Régime de base vieillesse `200` = régime général. |
| 81 | `S21.G00.40.024` | `99` | Travailleur à l'étranger `99` = non concerné. |
| 82 | `S21.G00.40.026` | `99` | Statut d'emploi `99` = non concerné. |
| 83 | `S21.G00.40.036` | `01` | Emplois multiples `01` = emploi unique. |
| 84 | `S21.G00.40.037` | `01` | Employeurs multiples `01` = employeur unique. |
| 85 | `S21.G00.40.039` | `200` | Régime AT/MP `200` = régime général. |
| 86 | `S21.G00.40.040` | `723ZAB` | Code risque AT/MP (table des codes risque) : valeur de test, voir « choix à relire ». |
| 87 | `S21.G00.40.043` | `1.00` | Taux AT/MP : exigé si le code risque n'est pas `999ZZ` (SIG-11). Valeur de test. |
| | **S21.G00.70** | | |
| 88 | `S21.G00.70.012` | `1` | Identifiant technique d'affiliation à la prévoyance. |
| 89 | `S21.G00.70.013` | `1` | Renvoie à l'adhésion `S21.G00.15.005`. |
| | **S21.G00.71** | | |
| 90 | `S21.G00.71.002` | `RUAA` | Régime de retraite complémentaire `RUAA` (unifié Agirc-Arrco). |
| | **S21.G00.50** | | |
| 91 | `S21.G00.50.001` | `31012027` | Date de versement : 31 janvier 2027. |
| 92 | `S21.G00.50.002` | `3700.00` | Rémunération nette fiscale : arbitraire. |
| 93 | `S21.G00.50.004` | `3422.50` | Montant net versé : arbitraire. |
| 94 | `S21.G00.50.006` | `7.50` | Taux de prélèvement à la source : arbitraire. |
| 95 | `S21.G00.50.007` | `17` | Type de taux `17` = barème mathématique métropole. |
| 96 | `S21.G00.50.009` | `277.50` | Montant du PAS : arbitraire. |
| 97 | `S21.G00.50.013` | `3700.00` | Montant soumis au PAS. |
| | **S21.G00.51** | | |
| 98 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 99 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 100 | `S21.G00.51.010` | `C2019-0001` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 101 | `S21.G00.51.011` | `001` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 102 | `S21.G00.51.013` | `4800.00` | Montant : arbitraire. |
| 103 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 104 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 105 | `S21.G00.51.010` | `C2019-0001` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 106 | `S21.G00.51.011` | `002` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 107 | `S21.G00.51.013` | `4800.00` | Montant : arbitraire. |
| 108 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 109 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 110 | `S21.G00.51.010` | `C2019-0001` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 111 | `S21.G00.51.011` | `010` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 112 | `S21.G00.51.013` | `4800.00` | Montant : arbitraire. |
| 113 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 114 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 115 | `S21.G00.51.010` | `C2019-0001` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 116 | `S21.G00.51.011` | `003` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 117 | `S21.G00.51.013` | `4800.00` | Montant : arbitraire. |
| | **S21.G00.58** | | |
| 118 | `S21.G00.58.003` | `03` | Élément calculé en net `03` = montant net social (obligatoire pour un versement du mois principal : CCH-14 de `S21.G00.50.001`). |
| 119 | `S21.G00.58.004` | `3700.00` | Montant net social : arbitraire. |
| | **S21.G00.78** | | |
| 120 | `S21.G00.78.001` | `02` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 121 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 122 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 123 | `S21.G00.78.004` | `4000.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| | **S21.G00.81** | | |
| 124 | `S21.G00.81.001` | `076` | Code de cotisation individuelle : `076` vieillesse ; `059` prévoyance. |
| 125 | `S21.G00.81.003` | `4000.00` | Assiette de la cotisation (interdite pour le code `059`, CCH-12). |
| 126 | `S21.G00.81.004` | `276.00` | Montant de cotisation : arbitraire. |
| | **S21.G00.78** | | |
| 127 | `S21.G00.78.001` | `03` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 128 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 129 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 130 | `S21.G00.78.004` | `4800.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| 131 | `S21.G00.78.001` | `04` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 132 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 133 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 134 | `S21.G00.78.004` | `4800.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| 135 | `S21.G00.78.001` | `31` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 136 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 137 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 138 | `S21.G00.78.004` | `0.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| 139 | `S21.G00.78.005` | `1` | Identifiant d'affiliation prévoyance de la base `31` (CCH-12). |
| | **S21.G00.79** | | |
| 140 | `S21.G00.79.001` | `10` | Composant de base `10` = salaire brut prévoyance. |
| 141 | `S21.G00.79.004` | `4800.00` | Montant du composant : arbitraire. |
| | **S21.G00.81** | | |
| 142 | `S21.G00.81.001` | `059` | Code de cotisation individuelle : `076` vieillesse ; `059` prévoyance. |
| 143 | `S21.G00.81.004` | `30.00` | Montant de cotisation : arbitraire. |
| | **S21.G00.86** | | |
| 144 | `S21.G00.86.001` | `07` | Ancienneté `07` = dans l'entreprise (exigée pour un CDI : CCH-12 et CCH-14). |
| 145 | `S21.G00.86.002` | `02` | Unité `02` = mois. |
| 146 | `S21.G00.86.003` | `88` | Valeur de l'ancienneté en mois : arbitraire, pas calculée à partir de la date d'entrée. |
| 147 | `S21.G00.86.005` | `C2019-0001` | Numéro du contrat concerné. |
| | **S21.G00.30** | | |
| 148 | `S21.G00.30.001` | `2921175999002` | NIR fictif sur 13 chiffres (voir le tableau d'identifiants). |
| 149 | `S21.G00.30.002` | `MODELE` | Nom de famille fictif. |
| 150 | `S21.G00.30.004` | `BASTIEN` | Prénom fictif. |
| 151 | `S21.G00.30.006` | `22111992` | Date de naissance : l'année et le mois doivent concorder avec le NIR (CCH-11 de `S21.G00.30.006`). |
| 152 | `S21.G00.30.007` | `PARIS` | Lieu de naissance : nom de la localité en toutes lettres (`PARIS`), jamais un code commune (définition de la rubrique, cahier CT2027.1.3). |
| 153 | `S21.G00.30.008` | `3 RUE DE LA FIXTURE` | Adresse fictive (obligatoire avec le code postal). |
| 154 | `S21.G00.30.009` | `33000` | Code postal. |
| 155 | `S21.G00.30.010` | `BORDEAUX` | Localité. |
| 156 | `S21.G00.30.013` | `01` | Codification UE `01` = France. |
| 157 | `S21.G00.30.014` | `75` | Département de naissance `75` ; sans `99`, `S21.G00.30.007` est exigé (CCH-11). Le `96` est refusé pour une naissance en 1990 (voir `invalide_departement_inexistant.dsn`). |
| 158 | `S21.G00.30.015` | `FR` | Code pays de naissance (ISO 3166-1 alpha-2) : `FR`. |
| | **S21.G00.40** | | |
| 159 | `S21.G00.40.001` | `13032023` | Date de début du contrat. |
| 160 | `S21.G00.40.002` | `05` | Statut conventionnel : `04` autres cadres (cadre), `05` profession intermédiaire (ETAM). |
| 161 | `S21.G00.40.003` | `04` | Catégorie retraite complémentaire : `01` cadre, `04` non cadre (CCH-11/16/17 de `S21.G00.40.003`). |
| 162 | `S21.G00.40.004` | `478a` | PCS-ESE : `388a` ingénieurs et cadres d'étude en informatique ; `478a` techniciens d'étude en informatique. |
| 163 | `S21.G00.40.006` | `TECHNICIEN SUPPORT INFORMATIQUE` | Libellé de l'emploi (pas de caractère répété plus de deux fois : CSL-11). |
| 164 | `S21.G00.40.007` | `01` | Nature du contrat `01` = CDI de droit privé. |
| 165 | `S21.G00.40.008` | `99` | Dispositif de politique publique `99` = sans dispositif. |
| 166 | `S21.G00.40.009` | `C2023-0002` | Numéro de contrat : repris tel quel dans `S21.G00.51.010`, `S21.G00.86.005`. |
| 167 | `S21.G00.40.011` | `10` | Unité de mesure de la quotité : `20` forfait jour (cadre), `10` heure (ETAM). |
| 168 | `S21.G00.40.012` | `151.67` | Quotité de référence de l'entreprise pour la catégorie. En forfait jour, plafonnée à 31 (CCH-12). **À confirmer** (voir plus haut). |
| 169 | `S21.G00.40.013` | `151.67` | Quotité du contrat (identique à la référence : temps plein). |
| 170 | `S21.G00.40.014` | `10` | Modalité `10` = temps plein. |
| 171 | `S21.G00.40.016` | `99` | Complément de base `99` = non applicable (hors Alsace-Moselle). |
| 172 | `S21.G00.40.017` | `1486` | Convention collective applicable : `1486`. |
| 173 | `S21.G00.40.018` | `200` | Régime de base maladie `200` = régime général. |
| 174 | `S21.G00.40.019` | `99999998000017` | Lieu de travail : SIRET complet de l'établissement (sinon un bloc `S21.G00.85` est exigé). |
| 175 | `S21.G00.40.020` | `200` | Régime de base vieillesse `200` = régime général. |
| 176 | `S21.G00.40.024` | `99` | Travailleur à l'étranger `99` = non concerné. |
| 177 | `S21.G00.40.026` | `99` | Statut d'emploi `99` = non concerné. |
| 178 | `S21.G00.40.036` | `01` | Emplois multiples `01` = emploi unique. |
| 179 | `S21.G00.40.037` | `01` | Employeurs multiples `01` = employeur unique. |
| 180 | `S21.G00.40.039` | `200` | Régime AT/MP `200` = régime général. |
| 181 | `S21.G00.40.040` | `723ZAB` | Code risque AT/MP (table des codes risque) : valeur de test, voir « choix à relire ». |
| 182 | `S21.G00.40.043` | `1.00` | Taux AT/MP : exigé si le code risque n'est pas `999ZZ` (SIG-11). Valeur de test. |
| | **S21.G00.70** | | |
| 183 | `S21.G00.70.012` | `2` | Identifiant technique d'affiliation à la prévoyance. |
| 184 | `S21.G00.70.013` | `1` | Renvoie à l'adhésion `S21.G00.15.005`. |
| | **S21.G00.71** | | |
| 185 | `S21.G00.71.002` | `RUAA` | Régime de retraite complémentaire `RUAA` (unifié Agirc-Arrco). |
| | **S21.G00.50** | | |
| 186 | `S21.G00.50.001` | `31012027` | Date de versement : 31 janvier 2027. |
| 187 | `S21.G00.50.002` | `2050.00` | Rémunération nette fiscale : arbitraire. |
| 188 | `S21.G00.50.004` | `2050.00` | Montant net versé : arbitraire. |
| 189 | `S21.G00.50.006` | `0.00` | Taux de prélèvement à la source : arbitraire. |
| 190 | `S21.G00.50.007` | `17` | Type de taux `17` = barème mathématique métropole. |
| 191 | `S21.G00.50.009` | `0.00` | Montant du PAS : arbitraire. |
| 192 | `S21.G00.50.013` | `2050.00` | Montant soumis au PAS. |
| | **S21.G00.51** | | |
| 193 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 194 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 195 | `S21.G00.51.010` | `C2023-0002` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 196 | `S21.G00.51.011` | `001` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 197 | `S21.G00.51.013` | `2600.00` | Montant : arbitraire. |
| 198 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 199 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 200 | `S21.G00.51.010` | `C2023-0002` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 201 | `S21.G00.51.011` | `002` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 202 | `S21.G00.51.013` | `2600.00` | Montant : arbitraire. |
| | **S21.G00.53** | | |
| 203 | `S21.G00.53.001` | `01` | Activité `01` = travail rémunéré (ETAM, unité heure), rattachée à la rémunération de type `002` (définition du bloc S21.G00.53 ; S21.G00.53.001/CCH-11). |
| 204 | `S21.G00.53.002` | `151.67` | Mesure d'activité en heures. |
| | **S21.G00.51** | | |
| 205 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 206 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 207 | `S21.G00.51.010` | `C2023-0002` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 208 | `S21.G00.51.011` | `010` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 209 | `S21.G00.51.013` | `2600.00` | Montant : arbitraire. |
| 210 | `S21.G00.51.001` | `01012027` | Début de période de paie. |
| 211 | `S21.G00.51.002` | `31012027` | Fin de période de paie. |
| 212 | `S21.G00.51.010` | `C2023-0002` | Numéro du contrat : doit exister parmi les contrats du salarié (CCH-11). |
| 213 | `S21.G00.51.011` | `003` | Type de rémunération : `001` brute non plafonnée, `002` assiette chômage, `010` salaire de base, `003` salaire rétabli ; les quatre sont exigés (CCH-11). |
| 214 | `S21.G00.51.013` | `2600.00` | Montant : arbitraire. |
| | **S21.G00.58** | | |
| 215 | `S21.G00.58.003` | `03` | Élément calculé en net `03` = montant net social (obligatoire pour un versement du mois principal : CCH-14 de `S21.G00.50.001`). |
| 216 | `S21.G00.58.004` | `2050.00` | Montant net social : arbitraire. |
| | **S21.G00.78** | | |
| 217 | `S21.G00.78.001` | `02` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 218 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 219 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 220 | `S21.G00.78.004` | `2600.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| | **S21.G00.81** | | |
| 221 | `S21.G00.81.001` | `076` | Code de cotisation individuelle : `076` vieillesse ; `059` prévoyance. |
| 222 | `S21.G00.81.003` | `2600.00` | Assiette de la cotisation (interdite pour le code `059`, CCH-12). |
| 223 | `S21.G00.81.004` | `179.40` | Montant de cotisation : arbitraire. |
| | **S21.G00.78** | | |
| 224 | `S21.G00.78.001` | `03` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 225 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 226 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 227 | `S21.G00.78.004` | `2600.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| 228 | `S21.G00.78.001` | `04` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 229 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 230 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 231 | `S21.G00.78.004` | `2600.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| 232 | `S21.G00.78.001` | `31` | Code de base assujettie : `02` plafonnée, `03` déplafonnée, `04` CSG, `31` prévoyance. |
| 233 | `S21.G00.78.002` | `01012027` | Début de période de rattachement. |
| 234 | `S21.G00.78.003` | `31012027` | Fin de période de rattachement. |
| 235 | `S21.G00.78.004` | `0.00` | Montant de la base : arbitraire ; `0.00` obligatoire pour la base `31` (CCH-11), le détail passe par `S21.G00.79`. |
| 236 | `S21.G00.78.005` | `2` | Identifiant d'affiliation prévoyance de la base `31` (CCH-12). |
| | **S21.G00.79** | | |
| 237 | `S21.G00.79.001` | `10` | Composant de base `10` = salaire brut prévoyance. |
| 238 | `S21.G00.79.004` | `2600.00` | Montant du composant : arbitraire. |
| | **S21.G00.81** | | |
| 239 | `S21.G00.81.001` | `059` | Code de cotisation individuelle : `076` vieillesse ; `059` prévoyance. |
| 240 | `S21.G00.81.004` | `30.00` | Montant de cotisation : arbitraire. |
| | **S21.G00.86** | | |
| 241 | `S21.G00.86.001` | `07` | Ancienneté `07` = dans l'entreprise (exigée pour un CDI : CCH-12 et CCH-14). |
| 242 | `S21.G00.86.002` | `02` | Unité `02` = mois. |
| 243 | `S21.G00.86.003` | `46` | Valeur de l'ancienneté en mois : arbitraire, pas calculée à partir de la date d'entrée. |
| 244 | `S21.G00.86.005` | `C2023-0002` | Numéro du contrat concerné. |
| | **S90.G00.90** | | |
| 245 | `S90.G00.90.001` | `246` | Nombre total de rubriques du fichier, ligne S90 comprise (CST-11) : égal au nombre de lignes. |
| 246 | `S90.G00.90.002` | `1` | Nombre de déclarations (S20) de l'envoi : `1`. |
