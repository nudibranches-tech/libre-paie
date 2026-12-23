# Tâches : explication du bulletin

- [x] T1. ADR-0024 et cette spécification.
- [x] T2. `paie-bulletin` : `lignes_explicables()` ; tests `tests/explicable.rs` (valeurs imprimées telles quelles, sources, clés stables, aucune identité).
- [x] T3. `paie-ia` : entrée pseudonymisée (`sec_ia_nir_refuse_et_controle_positif`, `sec_ia_iban_refuse`, `sec_ia_nom_refuse_sans_casse_ni_accents`).
- [x] T4. `paie-ia` : lignes sensibles (`sec_ia_rubrique_sante_hors_prompt`).
- [x] T5. `paie-ia` : garde-fou, une famille de tests `sec_ia_texte_*` par catégorie avec contrôle positif, jetons, seconde barrière, indépendance des deux barrières, propriété (proptest).
- [x] T6. `paie-ia` : gabarit déterministe et repli.
- [x] T7. `paie-ia` : passerelle (configuration, https, clé masquée, sel de cache) et tests contre une passerelle simulée en processus (nominal, nombre inventé, sujet interdit, clés invalides, hors schéma, modèle inattendu, statut, taille, délai, transport, entrée refusée).
- [x] T8. Serveur : route, vue, action `ExpliquerBulletinIa`, événement d'audit ; tests `tests/explication.rs` (sans IA par défaut, IA pour le gestionnaire, repli, hors cabinet sans IA, `tenant_*`, absence de faux refus sur les bulletins de référence).
- [x] T9. Plan d'évaluation F1 dans `docs/ia/plan-evaluation.md`.
- [x] T10. Mutations manuelles du garde-fou et de la bordure, journal dans la PR.
- [ ] T11. Validation humaine d'un texte avant lecture par le salarié ; file asynchrone ; cache et empreinte HMAC par dossier.
- [ ] T12. Contrôle de CI `barriere-ia` (B1, graphe de dépendances).
- [ ] T13. Capture d'écran et maquette de la zone d'explication.
