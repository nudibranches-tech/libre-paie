# Congés : refus et régularisation

- Un refus qui bloque un compteur est rattaché à la plus petite unité qu'il fausse (la période de référence, pas le compte) ; un test prouve qu'une autre période n'est pas bloquée, et un autre qu'un congé qui déborde sur la période incomplète l'est.
- Un refus se lève par une action motivée, attribuée et journalisée, qui laisse le refus visible ; jamais par un effacement.
- Un paramètre ajouté au référentiel est connu à sa date de saisie : un test qui le lit fixe un instant de connaissance postérieur, et l'appelant qui le résout avant cette date refuse (échec fermé), sans valeur par défaut.
