# Tests : un état, jamais une durée

- Un test n'attend pas qu'un effet asynchrone « ait eu le temps » de se produire. Il provoque l'effet de façon synchrone, ou il observe l'état attendu avec une borne de temps explicite.
- PostgreSQL : fermer une connexion ne supprime pas ses objets temporaires ni ses verrous de session tout de suite. Le processus serveur les libère pendant sa sortie, après la fermeture vue du client. Un test qui vérifie ensuite la base (propriétaires, verrous, `pg_class`) fait d'abord jeter ces objets par la session elle-même (`DISCARD TEMP`, `DROP`), ou attend la disparition du processus dans `pg_stat_activity`.
- Un test de pool qui affirme « l'état a disparu au réemprunt » prouve que c'est la même session (`pg_backend_pid()`) : une connexion neuve passerait sans rien prouver. Il compte dans la session (`pg_my_temp_schema()`), pas dans toute la base.
