# Tâches : DSN de la protection sociale complémentaire et du forfait social

- [x] T1 Lire le cahier (§ 2.2.4, blocs 15, 70, 78, 79, 81) et le tableau DI/DA (CTP 479).
- [x] T2 Table : nature `complementaire`, `[adhesion]`, `[[complementaire]]`, forfait social (base 05, 071, 479, `taux_exige`) ; contrôles au chargement et leurs cas négatifs.
- [x] T3 Modèle : blocs 15 et 70, rubrique 78.005, cardinalités vérifiées contre le catalogue.
- [x] T4 Générateur : adhésions, affiliations, bases 31, réconciliation par salarié et globale, échec fermé.
- [x] T5 Tests : `regle_dsn_protection_sociale_complementaire_et_forfait_social` (attendus recalculés par un relecteur indépendant), `regle_dsn_forfait_social_taux_du_code_exige`, `dsn_protection_sociale_adhesions_et_affiliations`, `dsn_protection_sociale_donnee_manquante_refusee`, invariants du fichier, proptest étendue à la complémentaire.
- [x] T6 Fixtures régénérées ; DSN-Val 2027.1.0.6 : 0 anomalie sur les huit fichiers, sur la DSN de la démonstration Gamma et sur celle du parcours de saisie (local) ; témoins positifs (organisme inconnu, base 31 non nulle, affiliation inexistante) levés par DSN-Val.
- [x] T7 Serveur : saisie des contrats (établissement) et des codes d'affiliation (salarié), démonstration, tests du parcours et du refus.
- [x] T8 Mutations ciblées.
- [x] T9 Question juridique sur les types de composants ; `STATUS.md`, `CONFORMITE.md`, README.
