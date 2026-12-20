# Guide du design system de l'interface

Une seule feuille de style, `crates/libre-paie/statique/app.css`, sans framework ni étape de build.
Le gabarit commun est `page()` dans `crates/libre-paie/src/serveur/vues/mod.rs`. Ne crée pas de
second fichier CSS, n'écris jamais d'attribut `style=` ni de script en ligne : la CSP du serveur
(`default-src 'self'` avec `style-src 'self'` et `script-src 'self'`) les bloque, et un test la fige.

## Principes
- **Une couleur ne porte jamais seule l'état.** Chaque état a un pictogramme et un texte (`pastille`, `alerte`).
- **Échec fermé visible.** Un calcul refusé ou un bulletin « non émissible » se montre avec `alerte--bloquante` ou la pastille `non-emissible` (hachurée), jamais avec une simple note.
- **Montants** : classe `num` sur chaque cellule de chiffres (alignée à droite, chiffres tabulaires). Les montants viennent du moteur ; la vue n'en calcule aucun.
- **Aucune ressource externe** : polices auto-hébergées (`statique/polices/`), icônes en SVG en ligne, aucune image distante.
- **Clair et sombre** : n'écris jamais une couleur en dur. Utilise les variables (`--surface`, `--encre`, `--bleu`, `--rouge`, `--bord-*`…) ; le mode sombre les redéfinit (`prefers-color-scheme`), et le contraste WCAG AA a été calculé à la main sur les paires texte/fond principales des deux jeux (sans test automatisé : recalcule les paires que tu ajoutes).
- **Impression** : l'en-tête, les boutons et les filtres disparaissent ; le bulletin (`.feuille`) ne se coupe pas.

## Gabarit d'une page
```rust
page("Titre de l'onglet", &ctx, &Bandeau { fil, titre, sous_titre, actions, cycle }, &contenu)
```
Le bandeau fournit le fil d'Ariane (`.fil`), le seul `h1`, les actions (`.titre__actions`) et, pour un écran de dossier, le cycle du mois. Le contenu va dans `main`. `erreur(ctx, titre, message)` rend une page d'erreur.

## Classes sémantiques

| Besoin | Classes | Exemple |
|---|---|---|
| Section | `.section` + `h2` | `div.section { h2 {"Salariés"} … }` |
| Cadre | `.panneau` > `.panneau__tete` / `.panneau__corps` ; `.colonnes` (grille responsive de panneaux) | |
| Fiche clé/valeur | `dl.fiche` > `dt`, `dd` | identité, contrat |
| Tableau | `.tableau-cadre` > `table.grille` avec `caption`, `th scope` ; `.num` sur les chiffres ; `.secondaire` (sous-texte) ; `tr.total`, `tfoot` ; `.grille--compacte` ; `tr.ligne-bloquee` | |
| Valeur négative | `.negatif` sur la cellule | |
| État de la paie | `pastille_etat(EtatPaie)`, `pastille_non_emissible()` | à préférer aux classes brutes |
| Étiquette d'info | `.pastille` + `.pastille--info`, `--ok`, `--attention`, `--erreur` (toujours avec un pictogramme ou un mot explicite) | |
| Alerte | `.alerte` + `--bloquante` (rouge, échec fermé), `--emission` (non émissible), `--avertissement`, `--succes`, `--info` ; titre en `.alerte__titre` ; `role="alert"` pour une erreur | |
| Bouton | `a.bouton` ou `button.bouton` ; `--second`, `--petit`, `--danger` ; désactivé : `aria-disabled="true"` plus une `.raison` qui dit pourquoi | |
| Formulaire | `form.formulaire` (colonne) ou `.formulaire--large` (grille) ; `fieldset.groupe` + `legend` ; `.formulaire__ligne` (champs côte à côte) ; `.actions` (rangée de boutons) | |
| Champ | `.champ` > `label` + `input`/`select`/`textarea` ; `.aide` (indication) ; `.erreur-champ` (message, relié par `aria-describedby`) ; `.champ--erreur` et `aria-invalid="true"` ; `.obligatoire` sur le `label` ; `.champ--case` (case à cocher) ; `input.num` (nombre à droite) | |
| Filtres | `.filtres` (rangée de `.champ`) ; `.barre-outils` (titre à gauche, actions à droite) | |
| Vide | `.etat-vide` : dis quoi faire (« Aucun salarié. Ajoutez le premier. ») | |
| Mise en page | `.pile` (empilement espacé) ; `.sr-only` (texte pour lecteur d'écran) ; `.ecran-seulement` (absent à l'impression) | |
| Preuve, bulletin | `.preuves`, `.preuve`, `.chaine`, `.maillon`, `.citation`, `.feuille`, `.bulletin`, `.nets`, `.net-a-payer` | réservées aux écrans de contrôle et de bulletin |

## Écrire un message
- Une erreur dit ce qui s'est passé et comment le corriger, sans s'excuser. Un refus de calcul cite le paramètre manquant.
- Un bouton dit l'action (« Enregistrer le salarié »), et garde le même nom dans la confirmation.
- Phrases en minuscules sauf initiale ; vocabulaire de l'utilisateur, pas celui du code.

## Accessibilité (visée RGAA, aucun audit réalisé)
Un `h1` par page, tableaux avec légende et `scope`, champs étiquetés, focus visible (`:focus-visible`), lien d'évitement, `prefers-reduced-motion` respecté, aucun état porté par la seule couleur. Les tests du serveur contrôlent plusieurs de ces points ; ajoute le tien quand tu ajoutes un écran.

## Logo et icônes
Source unique : `docs/assets/logo/`. L'en-tête inclut la marque en SVG en ligne (`logo()` dans `vues/mod.rs`, colorée par les variables `--logo-*`). `statique/favicon.svg`, `favicon-32.png` et `apple-touch-icon.png` sont des copies de `docs/assets/logo/`.
