# Plan : DSN mensuelle d'essai et congés dans le serveur

**Spec** : `specs/005-dsn-essai-et-conges/spec.md`. **ADR** : ADR-0005 (monolithe), ADR-0007 (non émissible), ADR-0010 (essai et réel), ADR-0014 (autorisations), ADR-0017 (cette fonctionnalité).

## Architecture

```mermaid
flowchart LR
  subgraph Serveur["libre-paie (bordure)"]
    H[handlers axum] --> A[Session::autoriser(Action)]
    A --> T[Tenant]
    H --> D[(Depot : parametres_dsn,\nparametrage_conges, compte_conges,\nenregistrer_compte_conges)]
    H --> C[Calculateur : bulletins scellés]
    H --> DE[Declarant : Norme, Correspondance, horloge]
    H --> CO[module conges : demandes + journal]
  end
  C --> M[paie-moteur]
  DE --> G[paie-dsn::generer\n(essai forcé)]
  CO --> PC[paie-conges : demande::transition,\ndecompter, Journal]
```

- `serveur/dsn.rs` : construit `DsnMensuelleEntree` à partir des paramètres DSN du dossier (données déclaratives) et des bulletins scellés du `Calculateur`, force `demande_envoi_reel = false`, appelle `generer`, refuse un résultat non essai. Explications françaises des refus et des avertissements.
- `serveur/conges.rs` : bordure des congés. Seul endroit qui appelle `paie_conges` ; date du jour fournie par l'horloge injectée ; écriture par comparaison de version.
- `serveur/vues/dsn.rs`, `serveur/vues/conges.rs` : affichage seul (aucune arithmétique).
- Autorisations : `PreparerDsn`, `LireConges`, `DemanderConge`, `GererCongesEquipe` (décision de l'employeur ou du manager), `DeciderCongeGestionnaire`, `AnnulerConge`.

## Vérification des principes

| Principe | Résultat |
|---|---|
| 1. Règle prouvée | Aucune règle nouvelle : le serveur appelle `paie-dsn` et `paie-conges`. Les tests du serveur prouvent le branchement, pas une règle. |
| 2. Pas de taux en dur | Aucun paramètre : les paramètres de congés viennent du référentiel (instantané résolu à la fin de chaque mois acquis). |
| 3 et 4. IA | Sans objet. |
| 5. Multi-tenant | Toute lecture passe par le `Tenant` ; tests `tenant_*` avec contrôle positif pour chaque nouvelle route. |
| 6. Aucune donnée réelle | Démonstration fictive : NIR de la commune 999 de Paris (inexistante), SIREN fictifs déjà prouvés absents. |
| 7. Honnêteté | `STATUS.md` : congés branchés au serveur, pas au bulletin ; DSN d'essai seulement. |
| 8. Échec fermé | Calendrier des fériés absent, congé validé dans la période, bulletin refusé, réel : refus. |
