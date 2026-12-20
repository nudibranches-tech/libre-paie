# Spécification : identité visuelle, design system et README

## Besoin
Le produit doit avoir une identité visuelle sobre et crédible (confiance, précision, souveraineté européenne), une interface cohérente en clair et en sombre, et une page d'accueil de dépôt qui dit honnêtement ce qui existe.

## Exigences
1. Logo original en SVG (marque, logotype, version claire et sombre, favicon SVG et PNG), lisible de 16 px à grand format, dans `docs/assets/logo/` et servi par le serveur.
2. Design system en CSS seul, sans ressource externe, compatible avec la CSP existante : typographie, palette au contraste WCAG AA, chiffres tabulaires, formulaires, boutons, alertes (échec fermé, « non émissible »), navigation, mode sombre, impression.
3. Guide `docs/dev/design.md` des classes sémantiques pour les écrans ajoutés en parallèle.
4. `README.md` : logo, périmètre honnête aligné sur `STATUS.md` et `CONFORMITE.md`, captures réelles du mode démonstration, démarrage, architecture, principes, licence (source disponible), contribution.
5. Aucune logique de vue modifiée ; aucune donnée réelle dans les captures.

## Hors périmètre
Nouveaux écrans, refonte des gabarits, logique des vues.
