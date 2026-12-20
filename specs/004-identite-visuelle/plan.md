# Plan

## Vérification de la constitution
- Aucun calcul, taux ni règle touchés (principes 1, 2, 3). Aucune IA externe (4). Aucune donnée tenant touchée, pas de test `tenant_*` requis (5). Captures sur données de démonstration fictives (6). README aligné sur `STATUS.md` (7).

## Décisions
- Marque : colonne de chiffres alignés, trait de total, coche de contrôle ; bleu d'action existant. Logotype en Spectral 600 converti en tracés (pas de dépendance de police dans le SVG).
- La marque est incluse en SVG en ligne dans l'en-tête, colorée par variables CSS, pour suivre le thème sans second fichier ; la CSP reste inchangée (`img-src 'self'`, pas de style en ligne).
- Mode sombre par `prefers-color-scheme` ; les couleurs en dur de la feuille deviennent des variables ; contraste AA mesuré sur les couples texte et fond des deux jeux.
- Sources : ADR-0005 (architecture), CSP du serveur (`src/serveur/mod.rs`), WCAG 2.1 critère 1.4.3.
