locals {
  env_slug      = hyperfluid_environment.this.slug
  app_slug      = "libre-paie"
  kek_path      = "/run/secrets/libre-paie/kek"
  contexte_path = "/run/secrets/libre-paie/cle-contexte"
  annuaire_path = "/run/secrets/libre-paie/annuaire.toml"

  oidc_env = var.oidc == null ? {} : {
    LIBRE_PAIE_URL_PUBLIQUE  = var.oidc.url_publique
    LIBRE_PAIE_MFA_ACR       = join(",", var.oidc.mfa_acr)
    LIBRE_PAIE_MFA_AMR       = join(",", var.oidc.mfa_amr)
    LIBRE_PAIE_ANNUAIRE_FILE = local.annuaire_path
  }

  # Les identifiants des deux rôles PostgreSQL sont écrits par la plateforme dans
  # le gestionnaire de secrets, sous un chemin déterministe. Le mot de passe ne
  # passe jamais par Terraform.
  db_secret_prefix = "${local.env_slug}/dbaas/postgres/${hyperfluid_managed_postgresql.paie.slug}/user"

  plain_env = merge(
    {
      LIBRE_PAIE_STAGE               = var.stage
      LIBRE_PAIE_DEPOT               = "postgresql"
      LIBRE_PAIE_HTTP_PORT           = "8080"
      LIBRE_PAIE_METRICS_PORT        = "9090"
      LIBRE_PAIE_KEK_FILE            = local.kek_path
      LIBRE_PAIE_CLE_CONTEXTE_FILE   = local.contexte_path
      LIBRE_PAIE_S3_ENDPOINT         = hyperfluid_s3_access_key.app.endpoint
      LIBRE_PAIE_S3_REGION           = hyperfluid_s3_access_key.app.region
      LIBRE_PAIE_S3_BUCKET_DOCUMENTS = hyperfluid_bucket.documents.name
      LIBRE_PAIE_S3_BUCKET_ARCHIVES  = hyperfluid_bucket.archives.name
    },
    local.oidc_env,
    var.extra_env_vars,
  )

  secret_env = merge(
    {
      LIBRE_PAIE_DATABASE_URL         = "${local.db_secret_prefix}/${hyperfluid_managed_postgresql_user.execution.username}/internal-database-url"
      LIBRE_PAIE_S3_ACCESS_KEY_ID     = hyperfluid_secret.s3_access_key_id.name
      LIBRE_PAIE_S3_SECRET_ACCESS_KEY = hyperfluid_secret.s3_secret_access_key.name
    },
    var.external_secrets,
  )
}

# --- Environnement ------------------------------------------------------------

resource "hyperfluid_environment" "this" {
  name                = var.environment_name
  slug                = var.environment_name
  deletion_protection = true
}

# --- Stockage objet -----------------------------------------------------------
# Le module ne configure ni versioning, ni object lock, ni cycle de vie : voir
# deploy/README.md, « Exigences envers la plateforme ». L'immuabilité est assurée
# par le journal chaîné de l'application, pas par le bucket.

resource "hyperfluid_bucket" "documents" {
  env  = hyperfluid_environment.this.id
  name = "documents"

  lifecycle {
    prevent_destroy = true
  }
}

resource "hyperfluid_bucket" "archives" {
  env             = hyperfluid_environment.this.id
  name            = "archives"
  storage_zone_id = var.archives_storage_zone_id

  lifecycle {
    prevent_destroy = true
  }
}

resource "hyperfluid_bucket" "backups" {
  env  = hyperfluid_environment.this.id
  name = "sauvegardes"

  lifecycle {
    prevent_destroy = true
  }
}

# --- Sauvegardes --------------------------------------------------------------

resource "hyperfluid_backup_target" "pitr" {
  env            = hyperfluid_environment.this.id
  name           = "pitr"
  description    = "WAL et sauvegardes de la base libre-paie."
  bucket_name    = hyperfluid_bucket.backups.name
  retention_days = var.backup_retention_days

  lifecycle {
    prevent_destroy = true
  }
}

# --- PostgreSQL ---------------------------------------------------------------

resource "hyperfluid_managed_postgresql" "paie" {
  env           = hyperfluid_environment.this.id
  name          = "paie"
  database_name = "libre_paie"
  description   = "État, journal chaîné et file de tâches de libre-paie. RLS forcée."
  engine        = "postgresql"
  version       = "17"
  node_tier     = var.db_tier
  configuration = var.db_topology

  storage_capacity   = var.db_storage_gb
  expose_to_internet = false

  backup_target_id = hyperfluid_backup_target.pitr.id
  backup_policy    = "automated"

  pitr = {
    enabled                  = true
    archive_interval_seconds = var.pitr_archive_interval_seconds
  }

  extensions = [
    { name = "pgaudit" },
    { name = "citext" },
    { name = "vector" },
  ]

  lifecycle {
    prevent_destroy = true
  }
}

# Deux rôles, pour séparer les migrations de l'exécution. Seul `lp_execution` est
# fourni à l'application. L'URL de `lp_migrations` n'est jamais injectée dans le
# conteneur d'exécution : les migrations sont une étape manuelle de l'opérateur (le
# conteneur d'init ne peut pas recevoir de variables distinctes de celles de
# l'application). Le provider n'offre que `editor` et `viewer` : il ne garantit pas
# qu'`editor` soit sans BYPASSRLS ni non propriétaire (voir deploy/README.md).
resource "hyperfluid_managed_postgresql_user" "migrations" {
  managed_postgresql = hyperfluid_managed_postgresql.paie.id
  username           = "lp_migrations"
  permission_level   = "editor"
  description        = "Migrations de schéma uniquement."
}

resource "hyperfluid_managed_postgresql_user" "execution" {
  managed_postgresql = hyperfluid_managed_postgresql.paie.id
  username           = "lp_execution"
  permission_level   = "editor"
  description        = "Rôle d'exécution de l'application."
}

# --- Accès objet --------------------------------------------------------------

data "hyperfluid_service_account" "app" {
  client_id = var.service_account_client_id
}

# Droits, rôles et attributs sont tous trois renseignés, donc tous trois
# autoritatifs : tout rôle ou attribut déjà attaché au compte de service est
# retiré. Un compte dédié par étage.
#
# Lecture, liste, création et écriture seulement. Aucun droit de suppression
# (`delete_objects`, `delete_object_versions`) ni de rétention : la conservation
# légale interdit à l'application d'effacer ; l'effacement RGPD passe par la
# destruction de la clé du dossier (ADR-0005).
locals {
  object_permissions = ["bucket:list_objects", "bucket:read_objects", "bucket:create_objects", "bucket:write_objects"]
  granted_buckets    = [hyperfluid_bucket.documents.name, hyperfluid_bucket.archives.name]
}

resource "hyperfluid_service_account_access" "app" {
  service_account_id = data.hyperfluid_service_account.app.id

  roles      = []
  attributes = []
  grants = flatten([
    for bucket in local.granted_buckets : [
      for permission in local.object_permissions : {
        permission = permission
        scope_path = "${local.env_slug}/${bucket}"
      }
    ]
  ])
}

resource "hyperfluid_s3_access_key" "app" {
  env                = hyperfluid_environment.this.id
  service_account_id = data.hyperfluid_service_account.app.id
  label              = var.environment_name

  depends_on = [hyperfluid_service_account_access.app]
}

# --- Secrets ------------------------------------------------------------------
# La clé S3 est émise par la plateforme et renvoyée par le provider : elle est
# donc dans l'état, qui doit être chiffré. Le secret Hyperfluid, lui, est écrit
# en écriture seule. La KEK, la clé de contexte et les secrets externes sont seulement référencés.

resource "hyperfluid_secret" "s3_access_key_id" {
  name             = "${var.secret_prefix}/s3-access-key-id"
  secret_type      = "plaintext"
  description      = "Identifiant de la clé S3 de l'application."
  value            = hyperfluid_s3_access_key.app.access_key_id
  value_wo_version = hyperfluid_s3_access_key.app.id
}

resource "hyperfluid_secret" "s3_secret_access_key" {
  name             = "${var.secret_prefix}/s3-secret-access-key"
  secret_type      = "plaintext"
  description      = "Secret de la clé S3 de l'application."
  value            = hyperfluid_s3_access_key.app.secret_access_key
  value_wo_version = hyperfluid_s3_access_key.app.id
}

# Échoue au plan si l'opérateur n'a pas créé le secret : échec fermé.
data "hyperfluid_secret" "kek" {
  name = var.kek_secret_name
}

# Clé de contexte (ADR-0024), distincte de la KEK, créée par l'opérateur : échec fermé.
data "hyperfluid_secret" "cle_contexte" {
  name = var.cle_contexte_secret_name
}

# Annuaire des utilisateurs (identités OIDC et habilitations), créé par l'opérateur.
data "hyperfluid_secret" "annuaire" {
  count = var.oidc == null ? 0 : 1
  name  = var.oidc.annuaire_secret
}

data "hyperfluid_secret" "external" {
  for_each = var.external_secrets
  name     = each.value
}

# --- Application --------------------------------------------------------------

resource "hyperfluid_container_app" "app" {
  # Échec fermé : pas de conteneur sans authentification OIDC.
  count = var.deploy_app ? 1 : 0

  env          = hyperfluid_environment.this.id
  slug         = local.app_slug
  display_name = "libre-paie (${var.stage})"
  description  = "Binaire unique : interface, API, tâches planifiées."
  tags         = ["libre-paie", var.stage]

  image_repository   = var.image_repository
  image_tag          = var.image_tag
  image_pull_secrets = var.image_pull_secrets

  ports = [
    { name = "http", port = 8080, protocol = "HTTP", primary = true },
    { name = "metrics", port = 9090, protocol = "TCP" },
  ]
  metrics           = { port = "metrics", path = "/metrics" }
  health_check_path = "/sante"

  resource_tier = var.app_tier

  autoscaling = {
    min_replicas           = var.min_replicas
    max_replicas           = var.max_replicas
    target_cpu_utilization = 70
  }

  expose_to_internet = var.expose_to_internet
  custom_domains     = [for fqdn in var.custom_domains : { fqdn = fqdn, tls_mode = "acme" }]

  env_vars = concat(
    [for name, value in local.plain_env : { name = name, value = value }],
    [for name, secret in local.secret_env : { name = name, secret = secret }],
  )

  file_mounts = concat(
    [
      {
        mount_path  = local.kek_path
        secret_name = data.hyperfluid_secret.kek.name
        mode        = "0400"
      },
      {
        mount_path  = local.contexte_path
        secret_name = data.hyperfluid_secret.cle_contexte.name
        mode        = "0400"
      },
    ],
    [for a in data.hyperfluid_secret.annuaire : {
      mount_path  = local.annuaire_path
      secret_name = a.name
      mode        = "0400"
    }],
  )

  lifecycle {
    precondition {
      condition     = var.oidc != null
      error_message = "deploy_app exige oidc : le serveur libre-paie refuse de s'exposer sans authentification OIDC."
    }
    precondition {
      condition     = var.oidc == null || var.max_replicas == 1
      error_message = "Avec oidc, max_replicas doit valoir 1 : les sessions et la clé des flux de connexion vivent en mémoire du processus. Sur un autre réplica, un retour de connexion échoue et une déconnexion ne ferme pas la session."
    }
    precondition {
      condition     = var.min_replicas <= var.max_replicas
      error_message = "min_replicas ne peut pas dépasser max_replicas."
    }
    precondition {
      condition     = var.min_replicas > 0 || var.expose_to_internet
      error_message = "Le scale-to-zero exige expose_to_internet : sans lui l'application ne se réveille jamais."
    }
    precondition {
      condition     = length(var.custom_domains) == 0 || var.expose_to_internet
      error_message = "Les domaines personnalisés exigent expose_to_internet."
    }
  }

  depends_on = [
    hyperfluid_managed_postgresql_user.migrations,
    hyperfluid_managed_postgresql_user.execution,
    data.hyperfluid_secret.external,
  ]
}

# Réseau fermé par défaut : seul chemin ouvert, application vers base.
resource "hyperfluid_service_link" "app_to_db" {
  count = var.deploy_app ? 1 : 0
  env   = hyperfluid_environment.this.id

  consumer = {
    kind = "ContainerApp"
    name = hyperfluid_container_app.app[0].slug
  }
  target = {
    kind = "ManagedPostgreSQL"
    name = hyperfluid_managed_postgresql.paie.slug
  }
}

# Le conteneur et son lien vers la base sont conditionnels (`deploy_app`) : un état existant les
# retrouve à l'index 0. Avec `deploy_app = false`, le plan les détruit : le plan se relit avant
# tout `apply`.
moved {
  from = hyperfluid_container_app.app
  to   = hyperfluid_container_app.app[0]
}

moved {
  from = hyperfluid_service_link.app_to_db
  to   = hyperfluid_service_link.app_to_db[0]
}
