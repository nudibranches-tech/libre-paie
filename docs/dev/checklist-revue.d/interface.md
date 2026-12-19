# Interface (serveur, vues Maud)

- Une vue n'additionne, ne soustrait, ne multiplie ni n'arrondit aucun montant : elle affiche ce que `paie-moteur` et `paie-bulletin` produisent. Un écart, un total ou un cumul calculé dans `src/serveur/vues/` est un défaut.
- Aucune ressource externe : pas de police, script, feuille ou image chargés depuis Internet ; la CSP reste `'self'` et le test `aucune_url_externe` couvre chaque nouvel écran (ajouter sa route à `ECRANS`).
- Toute lecture du dépôt passe par le `Tenant` de la session ; une donnée d'un autre cabinet répond 404 comme une donnée inexistante (test `tenant_*` avec contrôle positif).
- Un bouton désactivé dit pourquoi (`aria-describedby`), et le serveur refuse aussi l'action : l'interface n'est jamais le seul garde-fou.
