# Revue juridique (obligatoire si la PR touche une règle, un paramètre, un calcul ou un format de déclaration)

Le relecteur (Opus ou Fable) **relit la source**, ne se fie pas à la PR, et conclut `conforme`, `ambigu` ou `non conforme`. Un `ambigu` ouvre une issue `type:question-juridique`.

- **Source citée** : article du Code, de la CCN ou de l'avenant, rubrique BOSS, version du cahier technique DSN. Le relecteur l'a ouverte lui-même, sur la source primaire. Une valeur lue sur une source secondaire reste `non_validee`.
- **Date de consultation** de la source, indiquée dans le test et dans le référentiel.
- **Date d'effet** : la règle est appliquée à la date du fait générateur, pas à la date de calcul ; début et fin de validité vérifiés, y compris le changement d'année.
- **Arrondi** : mode, étape, unité (par ligne, par total, par cotisation) conformes au texte, et nommés dans le code.
- **Cas calculé à la main** : le relecteur refait au moins un cas de bout en bout, sans le moteur, et compare au résultat attendu du test. Il écrit les chiffres dans sa revue.
- **Cas limites** : plafond atteint pile, un euro de part et d'autre d'un seuil, temps partiel, entrée et sortie en cours de mois.
- **Paramètres** : aucun taux, plafond, seuil ou barème en dur ; chaque valeur vient du référentiel avec sa source, sa date d'effet et sa date de connaissance.
- **Périmètre honnête** : ce que la règle ne couvre pas est écrit dans `CONFORMITE.md` comme écart connu.
