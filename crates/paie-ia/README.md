# paie-ia

Explication du bulletin par une IA locale, sous garde-fou déterministe, avec repli sans IA. L'IA ne calcule jamais un montant et ne décide de rien.

## Décisions d'architecture
- [ADR-0006](../../docs/adr/ADR-0006-ia-locale.md) : IA locale, jamais dans le calcul.
- [ADR-0011](../../docs/adr/ADR-0011-fonctions-ia-internes.md) : port `LlmBackend`, barrières mécaniques.
- [ADR-0024](../../docs/adr/ADR-0024-explication-bulletin-ia.md) : explication du bulletin (F1).

Aucune dépendance vers le moteur, les règles, le référentiel, le bulletin ni le stockage : l'entrée est une copie des lignes imprimées, construite par le binaire.

## Fait
- `BulletinPseudonymise` : lignes imprimées seulement ; refus de transmettre un motif de NIR, d'IBAN ou un nom (l'explication du logiciel reste).
- `est_sensible` : liste blanche fermée des lignes transmissibles (`donnees/lignes-non-sensibles.txt`) ; santé et rubriques inconnues exclues.
- `garde` : jetons `{{champ}}` de la ligne expliquée, prose sans quantité ni date ni sujet interdit (`donnees/garde-texte.txt`), puis chaque nombre du texte final présent sur la ligne.
- `sans_ia` et `gabarit` : explication déterministe, toujours disponible.
- `expliquer` et `LlmBackend` : gabarit de prompt versionné (`VERSION_GABARIT`), schéma strict, une faute rejette toute la réponse.
- `Passerelle` et `lire_config` : passerelle compatible OpenAI, désactivée par défaut, `https` hors boucle locale, rustls + ring, délai et taille bornés, modèle vérifié, sel de cache par dossier, clé jamais affichée.
- Tests : `cargo test -p paie-ia` (garde-fou par catégorie avec contrôles positifs, proptest, passerelle simulée en processus).

## Pas fait
- Validation humaine d'un texte avant lecture par le salarié ; file asynchrone ; cache et empreinte HMAC par dossier.
- Propositions (F2 à F7), `paie-propositions`, contrôle de CI `barriere-ia`.
- Aucun vrai modèle n'a été appelé : aucun relevé de qualité.
