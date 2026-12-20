# Tâches : DPAE (signalement DSN de nature 10, essai)

Légende : `[x]` fait et prouvé dans la PR ; `[ ]` à faire.

## Fait
- [x] T001 Choix du format et ADR-0019 (signalement DSN nature 10, essai seulement).
- [x] T002 Catalogue `fixtures/dpae/P27V01/` extrait des tableurs officiels (sortie déterministe).
- [x] T003 Traitement de chaque contrôle (`donnees/traitement-controles-P27V01.toml`), vérifié au chargement contre le code.
- [x] T004 Types d'entrée, `Debug` masqué (`dpae_debug_masque_*`).
- [x] T005 Générateur pur, essai seulement, relu par le validateur (`dpae_generation_*`, `dpae_refus_*`).
- [x] T006 Validateur natif : structure, usages, génériques, 62 contrôles explicites (`dpae_controles_cas_positifs_et_negatifs`).
- [x] T007 Oracle DSN-Val local : 3 cas de référence à 0 anomalie, 17 fixtures différentielles relevées (`dpae_differentiel_dsn_val`).
- [x] T008 Délai légal : paramètre daté `referentiel/divers/`, tests `regle_dpae_*` sourcés sur les textes de la DILA.
- [x] T009 Robustesse : proptest, cible de fuzzing `fuzz_valider_dpae` (compilée par `just deny`).
- [x] T010 Isolation de deux dossiers (`tenant_dpae_deux_dossiers_en_parallele`).
- [x] T011 `README.md` de la crate, `STATUS.md`, `CONFORMITE.md`.

## À faire
- [ ] T012 Brancher la crate sur le serveur et la ligne de commande (registre : empreinte, jamais les octets).
- [ ] T013 Revue juridique du délai et relecture du paramètre sur la source primaire (Légifrance).
- [ ] T014 Relecture indépendante du traitement des 141 contrôles.
- [ ] T015 Format DPAE historique de l'Urssaf, si son dessin d'enregistrement officiel est obtenu.
- [ ] T016 Tables de référence (codes postaux, pays, services de santé au travail) capturées et datées.
- [ ] T017 Dates de naissance partiellement inconnues au générateur.
- [ ] T018 Envoi réel : nouvelle ADR, client de dépôt, retours CRM ; action humaine.
