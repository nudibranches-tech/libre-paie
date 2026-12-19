# Authentification : ce qu'un anonyme peut provoquer

- Aucune ressource partagée (table, file, compteur global) qu'une requête **anonyme** peut
  remplir au point de refuser le service aux autres. Un état par requête anonyme voyage chez le
  client (chiffré et authentifié) ou vit dans une table bornée qui **évince** au lieu de refuser.
  Un test prouve qu'une table pleine d'un tiers n'empêche pas un utilisateur légitime d'aboutir.
- Une ligne de journal qu'un anonyme peut provoquer à volonté passe par un limiteur, et le
  surplus est compté.
- Toute valeur venue du client ou du fournisseur entre au journal bornée (`ChampBorne`), jamais
  comme `String` libre.
- Un champ `detail` d'audit vient d'une liste fermée : une valeur reçue (code d'erreur OAuth…)
  est reconnue dans la liste, sinon remplacée par `autre`.
- Un état en mémoire du processus (sessions, clés) va de pair avec une précondition Terraform
  `max_replicas == 1`, testée par `just deploiement-garde-fous`.
- Une redirection porte toujours un `Location` valide ; une destination refusée ramène à `/`.
