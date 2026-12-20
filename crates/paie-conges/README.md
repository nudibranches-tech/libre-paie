# paie-conges

Congés : compteurs de congés payés, demandes, absences pour la DSN. **Pur** : ni E/S, ni horloge ; la persistance viendra avec `paie-stockage`.

## Décisions d'architecture
- [ADR-0003](../../docs/adr/ADR-0003-regles-catala.md) : acquisition, report et indemnité appellent `paie-regles` (`regles/conges/conges_payes.catala_fr`), rien n'est recodé.
- [ADR-0005](../../docs/adr/ADR-0005-architecture.md) : place dans le workspace.

## Fait
- `Journal` : compteur = journal de mouvements datés et sourcés (acquisition, prise, report, perte, régularisation). Un solde se déduit, jamais saisi ; rejouable et revérifié.
- Acquisition mensuelle, arrêts maladie compris (L. 3141-5-1, CCN 5.5) : l'arrondi et le plafond portent sur le total de la période, d'où un delta par mois.
- Report de 15 mois (`ReportMaladie`), prise « N-1 puis N », pertes à l'échéance, annulation par contre-passation, fractionnement (règle Catala).
- Jours ouvrables ou ouvrés : choix du dossier (`ConfigConges`), conversion par le rapport du dossier.
- Machine à états de la demande (`demande`), solde insuffisant signalé ou bloquant au choix du dossier, chevauchement refusé ; proptest contre un modèle écrit à part.
- Sorties : `variables_du_mois` (`CongesPris` du moteur, indemnité dixième/maintien par Catala), `absences_dsn` (blocs 60 et 65, type local à aligner avec le générateur DSN).
- `Journal::pris_exercice` : jours pris d'un exercice, annulations déduites (affichage des compteurs).
- Tests : `tests/regles.rs` et `tests/revue.rs` (`regle_*` calculés à la main, mutations tuées), `tests/proprietes.rs`, `tests/sorties.rs`.

## Pas fait / écarts
- Fractionnement : règle en Catala (`PeriodePrise`, `Fractionnement`), avec l'exception de la convention Syntec 5.1, 3. (jours ouvrés) ; période de prise appréciée par exercice ; le dixième n'est pas dilué par le supplément (`IndemniteConges`). NV (questions juridiques ouvertes sur le fractionnement et la règle du dixième) : lecture des jours principaux au-delà de 24 ; valeurs `non_validee` ; accord d'entreprise refusé ; fraction continue de douze jours non traitée.
- Équivalence ouvrés / ouvrables : règle `EquivalenceOuvres` (plancher), Syntec 5/6 du référentiel, hors Syntec choix du dossier (`ConfigConges::ratio_ouvres`), NV (question juridique ouverte).
- Report : une perte constatée avant le report est restituée (lecture non sourcée, question juridique ouverte).
- Congés d'ancienneté Syntec : **refusés à l'exécution** quand le salarié y a droit (`MoisAcquisition::annees_anciennete`), non attribués.
- `paie-moteur` ne lit qu'un lot de congés par mois : voir `docs/dev/demandes-de-contrat/paie-conges.md`.
- Codage des rubriques DSN 60 et 65 : à faire dans `paie-dsn` (générateur DSN).
- Les jours fériés sont fournis par l'appelant. Pas de persistance dans ce crate. Branché sur le serveur `libre-paie` (`src/serveur/conges.rs`, ADR-0017) : compteurs, demandes, décisions ; pas sur le bulletin.
- Maquettes 08 et 09 non validées : le workflow suit leur parcours (manager puis gestionnaire), à confirmer.
