# Texte généré par l'IA

- Un texte de modèle n'atteint l'écran qu'après le garde-fou de `paie-ia` (`garde::verifier_et_rendre`) : aucun chemin ne rend `TexteBrut` ou le contenu brut de la réponse. Vérifier qu'une nouvelle fonction d'IA passe par lui, et que toute faute rejette **toute** la réponse au profit de la version déterministe.
- Chaque barrière du garde-fou a son test de refus **et** son contrôle positif, et chacune arrête seule un nombre inventé (`sec_ia_chaque_barriere_arrete_seule_un_nombre_invente`, `sec_ia_seconde_barriere_seule_sur_le_chemin_complet`). Une mutation qui retire une barrière doit faire échouer un test.
- Une ligne n'entre dans un prompt que par la liste blanche fermée `donnees/lignes-non-sensibles.txt` : une rubrique ajoutée au moteur y entre seulement si elle ne révèle rien de la santé ou de la situation de la personne.
- Un texte généré n'est montré qu'aux rôles du cabinet, avec la mention « Texte généré par une IA locale, les montants font foi sur le bulletin. », tant que la validation humaine d'un texte n'existe pas.
