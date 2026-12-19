# Contrôle de push (hook `pre-push`)

- Un contrôle de push n'exclut que ce que le dépôt cible a publié, tel que l'annonce `git ls-remote <url>`, jamais les références de suivi locales (`--remotes`, `--all`) : un autre dépôt distant ou une référence périmée cacheraient un commit nouveau pour la cible.
- Les identifiants reçus du dépôt cible sont validés (hexadécimal de 40 ou 64 caractères) avant d'être passés à git ; un dépôt cible illisible fait refuser le push.
