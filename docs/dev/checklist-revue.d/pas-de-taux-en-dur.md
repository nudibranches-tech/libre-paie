# Pas de taux en dur : le contrôle automatique ne suffit pas

- `just taux-en-dur` ne voit ni un paramètre calculé (`69 / 1000`), ni un petit entier de moins de 3 chiffres, ni un littéral construit à l'exécution. Le relecteur lit le diff à la recherche de tout nombre qui ressemble à un taux, un plafond, un seuil ou un barème.
- Toute entrée de `scripts/taux-exceptions.txt` est justifiée et relue : jamais d'exception pour un paramètre réglementaire.
