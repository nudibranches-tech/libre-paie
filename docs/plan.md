# Plan, vagues et matrice d'écarts

Jalons :
- **M1, 1er janvier 2027** : logiciel complet pour **la paie mensuelle Syntec**. Il couvre le calcul, le bulletin, les congés, le multi-tenant, l'interface et le déploiement. La **génération de la DSN mensuelle** et son contrôle par le validateur natif n'en font **pas** partie : ils relèvent de M3, avec le dépôt.
- **M2** : première paie réelle (paie de janvier, client pilote).
- **M3** : première DSN mensuelle déposée. Échéance le **5 février** si l'effectif est d'au moins 50 salariés, sinon le **15 février** (à confirmer pour le client pilote).
- **M4** : production multi-clients.

Pendant M1 et M2, la **DPAE se fait à la main** sur urssaf.fr, et les **DSN événementielles** (arrêt de travail, fin de contrat) se déposent à la main sur net-entreprises. Elles seront automatisées en vague 3. « Complet » au 1er janvier ne couvre donc pas ces flux automatisés. Le dire autrement serait mentir.

## Vague 1, lancée le 18/12/2026 (sans dépendance au squelette)
| Chantier | Modèle |
|---|---|
| Backend Catala → Rust (`catala-rust/`) | Opus |
| Squelette du workspace, documents d'équipe, templates | Sonnet |
| CI interne isolée et file de fusion | Sonnet, revue Opus |
| Ce plan, ADR-0009 | CTO, revue indépendante et revue juridique du format |
| Référentiel 2027 | Sonnet, revue juridique Opus |
| Règles Catala (légal, puis Syntec) | Opus, revue juridique Fable |
| DSN P27V01 : modèle, générateur, validateur | Sonnet, revue Opus |
| Module Terraform de déploiement | Sonnet |
| Maquettes de l'interface (validation par un mainteneur) | Sonnet |

## Vague 2 (une fois le squelette fusionné, sur les contrats gelés)
- `paie-referentiel` : chargement et résolution bitemporelle (ADR-0009).
- `paie-moteur` : le pipeline en 14 étapes, appelant les règles Catala compilées en Rust.
- `paie-stockage` : PostgreSQL, RLS, registre append-only, tests `tenant_*`.
- `paie-bulletin` : bulletin clarifié en PDF.
- `paie-conges` : compteurs CP (loi du 22/04/2024), workflow des demandes, absences.
- `libre-paie` : serveur axum, OIDC, écrans validés sur maquette.

## Vague 3
- Les DSN événementielles (arrêt de travail, fin de contrat), la DPAE, l'ingestion des retours CRM/BAN.
- L'IA locale : veille réglementaire, explication du bulletin, anomalies DSN.
- La revue « inconnues inconnues » avant M2.

## Matrice d'écarts (à mettre à jour après chaque vague)
| Exigence | Source | État | Bloqué par une source 2027 non publiée |
|---|---|---|---|
| Bulletin clarifié et ses mentions obligatoires | Arrêté du 25/02/2016 | absent | non |
| Cotisations légales 2027 | BOSS, LFSS 2027 | absent | LFSS 2027 |
| RGDU 2027 | CSS L241-13, décret 2026-1037 | absent | SMIC de référence 2027 |
| PAS (taux CRM et grille 2027) | CGI 204 H | absent | grille PAS 2027 (LF 2027) |
| Minima Syntec et modalités 1, 2, 3 | IDCC 1486 | absent | minima 2027 : à confirmer (source secondaire) |
| Maintien de salaire, IJSS, subrogation | CCN Syntec, CSS | absent | non |
| Congés payés (dixième ou maintien, acquisition pendant la maladie) | C. trav. L3141-*, loi du 22/04/2024 | absent | non |
| DSN mensuelle P27V01 | Cahier technique 2027 | absent | non |
| Rappels et rétroactivité (régularisation des plafonds et de la RGDU) | BOSS | absent | non |
| Entrées et sorties en cours de mois, proratisation, temps partiel | CSS R242-2 | absent | non |
| Heures supplémentaires (réduction salariale, exonération fiscale) et forfait jours | CSS L241-17, CGI 81 quater, Syntec | absent | non |
| Prévoyance et mutuelle Syntec (part patronale réintégrée) | Accords Syntec 2026 : à confirmer sur Légifrance | absent | non |
| Solde de tout compte, indemnités de rupture (légale ou Syntec), certificat de travail | C. trav. L1234-9, Syntec | absent | non |
| Saisies sur salaire (barème de la quotité saisissable) | C. trav. R3252-2 | absent | barème 2027 |
| Activité partielle, temps partiel thérapeutique | C. trav., CSS | exclu de M1 | non |
| Apprentis, stagiaires, mandataires sociaux | divers | exclu de M1 sauf besoin du client pilote | non |
| DPAE | C. trav. L1221-10 | à la main pour M1 et M2 | non |
| DSN événementielles | Cahier technique 2027 | absent | non |
| Arrondis nommés et sourcés | BOSS, CCN | absent | non |
| Alsace-Moselle (régime local), DOM, Mayotte | CSS, BOSS | exclu de M1 sauf besoin du client pilote | non |
| RGPD : NIR, données de santé, AIPD, registre des traitements | RGPD, décret NIR, CNIL | absent | non |
| Multi-tenant étanche | ADR-0005 | absent | non |
| Archivage légal (5 à 50 ans) | C. trav. L3243-4, D3243-8 | bloqué : la plateforme d'hébergement doit fournir un stockage immuable (object lock) et un KMS | non |
| Parité fonctionnelle avec Silae (cabinets : multi-dossiers, import comptable, DSN groupée) | marché | absent | non |
