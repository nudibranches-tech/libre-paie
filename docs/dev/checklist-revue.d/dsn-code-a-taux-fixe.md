# DSN : code dont le libellé fixe un taux

- Un code DSN qui porte un taux dans son libellé (CTP « forfait social 8 % », etc.) a un `taux_exige` dans la table de correspondance : si le taux du bulletin change, la DSN est refusée au lieu d'être déclarée sous l'ancien code. Le relecteur vérifie qu'un test change le taux du référentiel et constate le refus.
- Une base `31` d'organisme complémentaire est toujours nulle ; le montant est dans la seule cotisation `059`, réconciliée avec les lignes du contrat salarié par salarié. Un montant déclaré qui ne retombe sur aucune ligne du bulletin est une erreur de la table.
