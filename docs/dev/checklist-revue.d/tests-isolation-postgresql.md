# Tests d'isolation PostgreSQL

- Un test `tenant_*` ou `sec_*` ne prouve rien tant qu'il ne tourne pas. Il tourne par `just test-pg`, contre un PostgreSQL jetable lancé par le harnais, connecté avec les rôles réels (`lp_execution`, `lp_administration`, `lp_migrations`), jamais en superutilisateur. Sans moteur de conteneurs, la recette ÉCHOUE ; un test marqué `#[ignore]` ou sauté en silence est refusé en revue.
- Le superutilisateur du conteneur ne fait que préparer (amorcer, altérer hors application, poser une attaque). Préparer un test ne désactive jamais la RLS forcée.
- Une garantie de sécurité a son contrôle positif (le même test, garantie retirée, voit la fuite) et une mutation tuée.
