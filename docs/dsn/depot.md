# Dépôt de la DSN et usage de DSN-Val

Date de rédaction : 2026-12-18. Norme visée : P27V01 (cahier CT2027.1.3). Confiance : **[H]** source primaire lue ; **[M]** source secondaire ou lecture partielle ; **[B]** connaissance générale à valider.
Règle de l'équipe : aucune déclaration n'est envoyée à un organisme par un agent (`CLAUDE.md`). Chaque canal ci-dessous se termine donc par une action humaine : charte éditeurs, protocole de la brique de contrôle, environnement de test.

## 1. Les trois possibilités de dépôt

| | A. Téléversement manuel | B. API DSN machine to machine | C. Tiers déclarant |
|---|---|---|---|
| Principe | libre-paie produit le fichier `.dsn` ; une personne habilitée le dépose sur net-entreprises.fr | libre-paie dépose elle-même le fichier par l'API REST du GIP-MDS | un cabinet ou prestataire dépose pour le compte de plusieurs employeurs, avec mandat |
| Statut pour M3 (5 février 2027) | **Retenu** | Hors M3 : guide non obtenu | Concerne les cabinets : cible, pas M3 |
| Ce que libre-paie doit faire | générer, valider en natif, exposer le fichier et le bilan attendu, conserver la preuve | client d'API, authentification, file d'envoi, idempotence, retours AEE/ARE/CCO/BAN | gérer le mandat, un coffre de secrets **par dossier employeur**, journal d'audit |
| Prérequis côté exploitant | un compte net-entreprises avec le droit « déclarant » pour chaque SIRET, ou le client qui dépose lui-même | charte éditeurs signée, guide API DSN 6.x, authentification (certificat ou jeton : **non établi**) | charte d'utilisation de la DSN signée par le tiers, mandat du client |
| Source | cahier §1.4.1 ; recherche préalable [M] | https://www.net-entreprises.fr/declaration/api-dsn/ [H pour l'existence, détails non lus] | charte éditeurs, articles « Accès des déclarants au SI DSN » [H] ; recherche préalable |

### A. Téléversement manuel (retenu pour M3)

1. libre-paie génère le fichier (`paie-dsn`), le valide en natif et enregistre dans le registre append-only : version de la norme, version du moteur, empreinte du fichier.
2. Un humain habilité dépose le fichier sur net-entreprises.fr. L'équipe ne le fait pas (`CLAUDE.md`).
3. Le service renvoie un bilan : **AEE** (accusé d'enregistrement) ou **ARE** (rejet), **CCO** (certificat de conformité), **BAN** (bilan d'anomalies, bloquantes ou non) [H, https://www.net-entreprises.fr/declaration/retours-suite-au-depot-dsn-ou-signalement]. Un humain habilité les téléverse dans libre-paie (ou les saisit) pour que la preuve soit conservée.
4. **Échéance** : le 5 du mois suivant (50 salariés et plus) ou le 15 ; report au jour ouvré suivant [H, https://entreprendre.service-public.gouv.fr/vosdroits/F34059]. À calculer, pas à copier.
5. **Envoi d'essai** : `S10.G00.00.005 = 01` marque un envoi de test, dont le bilan est rendu quel que soit le résultat, sans conservation par les organismes et sans limite de nombre (cahier §1.4.3.1) [H]. Ne pas déposer nos fixtures synthétiques même en essai : le service contrôle l'existence du SIREN/SIRET dans SIRENE (contrôles `CME`), et nos identifiants sont fictifs.

Repli à garder aussi pour les auto-hébergeurs : « le client dépose lui-même » reste possible dans tous les cas.

### B. API DSN machine to machine

- Fournie en continu par le GIP-MDS ; sert au dépôt en volume des envois, aux AEE, certificats de conformité, comptes rendus et fiches de paramétrage des organismes complémentaires (FPOC) [H, https://www.net-entreprises.fr/declaration/api-dsn/]. Le guide d'implémentation est versionné (6.9 du 04/09/2026 cité par la page ; 6.7 de mai 2026 cité ailleurs : numérotation à revérifier).
- **Authentification, certificats, hôtes : non établis.** Ils sont dans le guide (zip réservé aux éditeurs et concentrateurs). Aucune conception du client de dépôt avant de l'avoir lu.
- Multi-tenant : chaque dossier employeur a ses propres habilitations ; coffre de secrets par tenant, jamais de secret dans le dépôt ni dans les journaux (principes 5 et 6).

### C. Tiers déclarant

- Le déclarant tiers s'engage en signant la charte d'utilisation de la DSN ; un éditeur signe en plus la charte éditeurs ; un concentrateur n'est **pas** déclarant tiers et le client reste responsable du dépôt [M].
- Il faut un **mandat** du client pour déposer à sa place ; sinon l'éditeur informe le client qu'il doit déposer lui-même [H, charte éditeurs].
- Cible des cabinets (ADR-0005 : un cabinet agit sur un dossier par mandat). Hors périmètre de la phase 1.

## 2. Prérequis humains (récapitulatif)

| Prérequis | Pourquoi | Obtention |
|---|---|---|
| **Charte éditeurs** signée, mention sur net-entreprises.fr | Accès à l'environnement de test éditeurs ; engagements de conformité, bascule de millésime fin janvier. Ce n'est **pas** une homologation. | https://www.net-entreprises.fr/media/documentation/charte-editeurs-revue-forme.pdf |
| **Environnement de test** (service DSNEDITEUR, test.net-entreprises.fr) | Chaîne identique à la production, sans transmission aux organismes. **Exige de vrais SIRET et NIR** (guide de 2016, à revérifier) : donnée sensible, hors dépôt. | Inscription après signature de la charte |
| **Vrais SIRET et NIR de test** | Voir ci-dessus. Décider qui les fournit (client pilote consentant ou Nudibranches) et où ils vivent (coffre du tenant, jamais le dépôt, jamais un journal). | Décision des mainteneurs |
| **Protocole brique de contrôle** | Moteur de contrôle officiel intégrable au service hébergé. Gratuit, ~5 jours ouvrés. **Ne se redistribue pas, ne se transmet pas à un tiers**, pas de certificat de conformité délivré. Un auto-hébergeur ne l'aura que s'il signe lui-même. | https://www.net-entreprises.fr/media/documentation/protocole-utilisation-brique-de-controle.pdf |
| **Guide API DSN 6.x** | Authentification et format de l'API de dépôt. | Zone éditeur de net-entreprises.fr |
| **Compte net-entreprises « déclarant »** par SIRET | Dépôt manuel (canal A). | « Gestion de votre compte » |

Sans la charte, il n'y a **ni** environnement de test **ni** API : M3 repose alors sur le validateur natif, DSN-Val en local, et un dépôt manuel réel.

## 3. DSN-Val comme oracle local (sans l'embarquer)

DSN-Val est l'outil de pré-contrôle du GIP-MDS (Java, Windows et Linux 64 bits) : https://www.net-entreprises.fr/declaration/outils-de-controle-dsn-val/ [H]. La page n'affiche **aucune licence** ; la brique de contrôle, elle, est explicitement non redistribuable. Par prudence (licence de réutilisation non vérifiée) :

- **ne jamais** versionner DSN-Val, ni son zip, ni ses plugins, ni les tables de référence qu'il embarque (`NEODESP27-*.csv`) ;
- **ne jamais** l'appeler depuis la CI publique : la CI interne n'a pas besoin de lui, elle s'appuie sur le validateur natif et sur `fixtures/dsn/synthetique/attendus.toml` ;
- l'utiliser **à la main**, en local, comme oracle de recoupement du validateur natif et des fixtures.

Procédure (testée le 2026-12-18 sous Linux avec OpenJDK 21 ; la version 2027.1.0.6 est celle de la norme P27V01) :

```sh
# 1. Dossier de travail hors dépôt (le contenu téléchargé n'est pas fiable : un répertoire neuf par archive).
mkdir -p "$HOME/outils/dsn-val" && cd "$HOME/outils/dsn-val"
curl -fL -o dsn-val.zip \
  https://dsn-val.net-entreprises.fr/2027.1/autocontrole-dsn-val_linux_2027.1.0.6_64.zip   # ~115 Mo
unzip -q dsn-val.zip -d dsn-val && chmod +x dsn-val/*.sh dsn-val/Autocontrol-Validateur

# 2. Valider un fichier en ligne de commande (pas de serveur graphique requis).
#    -nc : ne pas vérifier la mise à jour en ligne ; -o : dossier du rapport XML.
mkdir -p rapports
dsn-val/Autocontrol-ValidateurModeBatchLinux64.sh -nc -o rapports /chemin/vers/fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.dsn
# Attendu : « Validation effectuée / Nombre d'anomalies : 0 », rapport rapports/<fichier>.dsn.xml
```

- Le rapport XML (`profil="DSN" type="BAN"`) liste chaque anomalie avec son code de contrôle (`S21.G00.30.001/CCH-13`…), sa catégorie `bloquant` ou `non-bloquant` et son message : c'est exactement le format des identifiants de `controles.toml`.
- Le script lance `java` ; une variable `DSNVAL_JAVA` permet d'en choisir un autre. Il faut un JDK 8 minimum.
- DSN-Val ne remplace pas le service : il n'effectue pas les contrôles `CME` (existence dans SIRENE) ni les contrôles inter-déclarations, et ne délivre **pas** de certificat de conformité.
- Comparaison avec le validateur natif (phase 2) : pour chaque fixture, l'ensemble des contrôles **bloquants** levés par le natif doit contenir ceux de `attendus.toml` ; tout écart est examiné un par un et consigné.
- Résultat de référence : `dsn_mensuelle_syntec_minimale.dsn` → 0 anomalie ; les cinq `invalide_*.dsn` → les codes de `attendus.toml`.

## 4. Preuves à conserver (tous canaux)

L'envoi (empreinte du fichier), la version de la norme et du moteur, l'AEE ou l'ARE, le CCO, le BAN, les CRM reçus, l'identifiant du dépôt. Durée de conservation : à valider avec un juriste (la recherche préalable avance 10 ans pour les pièces comptables et de paie, **[B]**, non validé). Les plateformes de test conservent 13 mois : libre-paie conserve davantage. NIR et données de santé (arrêts) : chiffrement par dossier employeur, jamais dans un journal.
