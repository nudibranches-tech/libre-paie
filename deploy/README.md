# Déploiement de libre-paie

Ce dossier contient le module OpenTofu/Terraform `terraform/modules/libre-paie`, qui décrit un étage complet de libre-paie sur la plateforme Hyperfluid. Le dépôt ne contient **aucun environnement réel** : chaque opérateur appelle le module depuis sa propre configuration, privée, qui porte les noms de son instance, son état distant et ses secrets.

```
deploy/terraform/
  modules/libre-paie/   le module : environnement, buckets, sauvegarde, PostgreSQL, secrets, application
```

## Ce que le module crée

| Ressource | Rôle |
|---|---|
| `hyperfluid_environment` | Un environnement par étage, nommé par `environment_name`, `deletion_protection = true`. |
| `hyperfluid_container_app` `libre-paie` | Le binaire unique, **seulement si `deploy_app`** (voir « Garde-fous »). **Minimum 1 réplica** : les tâches planifiées (DSN, échéances) ne survivent pas au scale-to-zero. KEK montée en fichier `0400`, sonde `/sante`, métriques `/metrics`. Il ne reçoit **que** l'URL de `lp_execution` ; pas de conteneur d'init. |
| `hyperfluid_managed_postgresql` `paie` | PostgreSQL 17, privé, sauvegarde quotidienne, PITR (WAL toutes les 300 s), extensions `pgaudit`, `citext`, `vector`. |
| `hyperfluid_managed_postgresql_user` | `lp_migrations` et `lp_execution` (mots de passe écrits par la plateforme dans le gestionnaire de secrets, jamais par Terraform). |
| `hyperfluid_bucket` | `documents` (pièces vivantes), `archives` (pièces figées), `sauvegardes`. |
| `hyperfluid_backup_target` `pitr` | Vers le bucket `sauvegardes`. |
| `hyperfluid_s3_access_key` + `hyperfluid_service_account_access` | Clé S3 de l'application, limitée à `documents` et `archives` : `list_objects`, `read_objects`, `create_objects`, `write_objects`. **Aucun droit de suppression ni de rétention**, par choix : la conservation légale interdit à l'application d'effacer, et l'effacement RGPD passe par la destruction de la clé du dossier (ADR-0005). |
| `hyperfluid_secret` (2) | Identifiant et secret de la clé S3, en écriture seule, sous `secret_prefix`. |
| `data.hyperfluid_secret` | KEK et secrets externes : **référencés, jamais créés ni lus** ; le plan échoue s'ils manquent. |
| `hyperfluid_service_link` | Application vers PostgreSQL, seul chemin réseau ouvert. |

Les buckets et la base portent `prevent_destroy`. Aucune valeur sensible n'est écrite dans le code : tout secret est un nom.

## Variables obligatoires

Aucune n'a de valeur par défaut : le module ne nomme aucune instance.

| Variable | Rôle |
|---|---|
| `stage` | Étage (`recette`, `production`…), transmis à l'application. |
| `environment_name` | Nom et slug de l'environnement de la plateforme. |
| `secret_prefix` | Préfixe des secrets créés par le module. |
| `service_account_client_id` | Compte de service dédié à l'étage. Le module y fixe `grants`, `roles` et `attributes` : tout droit déjà attaché au compte est retiré à l'apply. Un compte par étage, sans autre usage. |
| `kek_secret_name` | Secret de la clé maîtresse, créé hors Terraform. |
| `image_repository`, `image_tag` | Image OCI au **tag immuable** (jamais `latest`). |

## Garde-fous

- **Pas d'application sans authentification.** `deploy_app` est faux et `oidc` nul par défaut ; `deploy_app = true` est refusé au plan tant que `oidc` est nul. `just deploiement-garde-fous` vérifie ces propriétés en CI.
- **Pas d'exposition par défaut** : `expose_to_internet` est faux.
- **État chiffré obligatoire** : l'état contient la clé S3 de l'application. Chiffrer l'état (chiffrement natif d'OpenTofu) avant tout plan.
- **Migrations à la main.** L'URL de `lp_migrations` n'est jamais donnée à l'application ; l'opérateur lance `libre-paie migrate` hors du conteneur, à chaque version, avant de changer `image_tag`.

## Appeler le module

Depuis une configuration privée, en figeant la version du module sur un tag ou un SHA :

```hcl
module "libre_paie" {
  source = "git::https://github.com/nudibranches-tech/libre-paie.git//deploy/terraform/modules/libre-paie?ref=<tag ou SHA>"

  stage                     = "recette"
  environment_name          = "<nom de l'environnement>"
  secret_prefix             = "<préfixe des secrets>"
  service_account_client_id = "<client_id>"
  kek_secret_name           = "<nom du secret de la KEK>"
  image_repository          = "<dépôt de l'image>"
  image_tag                 = "<tag immuable>"
}
```

## Exigences envers la plateforme d'hébergement

Pour héberger des données de paie réelles, la plateforme doit fournir :

- un **archivage immuable** des pièces (object lock ou équivalent, rétention longue : 50 ans pour le bulletin, D. 3243-8) ;
- une **clé maîtresse protégée** (KMS ou équivalent), plutôt qu'un secret lu en clair par le processus ;
- des **sauvegardes et une copie hors site** compatibles avec les durées légales de conservation ;
- un **PostgreSQL** dont le rôle d'exécution peut être privé de `BYPASSRLS` et de toute propriété de table, pour que la RLS forcée soit démontrable (test `tenant_*`).

Tant que ces exigences ne sont pas couvertes, **ne pas déclarer une production conforme** pour des données réelles.

## Autres limites connues

- Sans haute disponibilité (`db_topology = "standalone"`), une panne de la base arrête la paie jusqu'à la restauration. Perte de données maximale visée : 300 s (PITR).
- Les migrations sont manuelles : un oubli avant un déploiement fait échouer l'application au démarrage, ce qui est voulu (échec fermé).
- Le fournisseur d'identité OIDC n'est pas déployé par ce module.
- Les alertes (échec de sauvegarde, disque de la base, erreurs de l'application) ne sont pas incluses.
- Un exercice de restauration est requis avant toute donnée réelle, puis chaque trimestre.

## Authentification OIDC

Le fournisseur d'identité n'est pas déployé par ce module. Le conteneur reçoit l'émetteur, l'identifiant, les portées et le secret du client (`OIDC_ISSUER_URL`, `OIDC_CLIENT_ID`, `OIDC_SCOPES`, `OIDC_CLIENT_SECRET`) de la plateforme ou d'`external_secrets` ; le module ne porte que `oidc` (URL publique, politique MFA, nom du secret de l'annuaire). L'URL de redirection à enregistrer pour le client est `<URL publique>/auth/retour`.
