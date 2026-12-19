# Contrôles DSN du validateur natif

- Un contrôle DSN a un cas **positif non vide** : s'il porte sur un bloc absent de la fixture, le cas positif insère ce bloc ; sinon le test « non levé » ne prouve rien.
- Une rubrique absente n'est pas une valeur conforme : vérifier ce que fait DSN-Val quand la rubrique de référence manque (`S21.G00.40.009` absent lève `S21.G00.40.009/CCH-13` et `S21.G00.86.001/CCH-12/14`).
- Aucun texte du cahier technique dans le code ou les tests : la doc d'un contrôle est une reformulation courte, l'identifiant suffit à retrouver la règle.
- Un fichier généré passe toujours le validateur natif avant d'être écrit ; un nouveau bloc émis par le générateur demande un relevé DSN-Val local joint à la PR.
