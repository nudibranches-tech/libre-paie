variable "stage" {
  description = "Étage déployé : exposé à l'application (`LIBRE_PAIE_STAGE`), et dans ses libellés."
  type        = string

  validation {
    condition     = can(regex("^[a-z][a-z0-9-]{1,30}$", var.stage))
    error_message = "stage : minuscules, chiffres et tirets, 2 à 31 caractères."
  }
}

variable "environment_name" {
  description = "Nom (et slug) de l'environnement de la plateforme pour cet étage. Obligatoire, sans valeur par défaut : le nom de l'instance vit dans la configuration privée de l'opérateur."
  type        = string

  validation {
    condition     = can(regex("^[a-z][a-z0-9-]{1,62}$", var.environment_name))
    error_message = "environment_name : minuscules, chiffres et tirets, 2 à 63 caractères."
  }
}

variable "secret_prefix" {
  description = "Préfixe des secrets créés par le module (`<secret_prefix>/s3-access-key-id`…). Obligatoire, sans valeur par défaut."
  type        = string

  validation {
    condition     = can(regex("^[a-z0-9][a-z0-9/_-]{0,126}[a-z0-9]$", var.secret_prefix))
    error_message = "secret_prefix : minuscules, chiffres, `/`, `_` et `-`, sans `/` final."
  }
}

variable "image_repository" {
  description = "Dépôt de l'image OCI du binaire libre-paie."
  type        = string
}

variable "image_tag" {
  description = "Tag immuable de l'image (jamais `latest` ni un tag flottant : un push ne doit pas valoir déploiement)."
  type        = string

  validation {
    condition     = var.image_tag != "latest" && var.image_tag != ""
    error_message = "image_tag doit être un tag immuable, pas `latest`."
  }
}

variable "image_pull_secrets" {
  description = "Noms des secrets Hyperfluid qui portent les identifiants du registre d'images."
  type        = list(string)
  default     = []
}

variable "service_account_client_id" {
  description = "client_id du compte de service dédié à cet étage (créé hors Terraform par l'opérateur). Ses droits sur les buckets sont gérés ici de façon exclusive."
  type        = string
}

variable "kek_secret_name" {
  description = "Nom du secret Hyperfluid qui porte la clé maîtresse (KEK). Créé hors Terraform ; il n'entre jamais dans l'état."
  type        = string
}

variable "cle_contexte_secret_name" {
  description = "Nom du secret Hyperfluid qui porte la clé de contexte (ADR-0024 : 64 chiffres hexadécimaux, distincte de la KEK). Créé hors Terraform ; il n'entre jamais dans l'état. La même clé est installée en base par `libre-paie stockage migrer`."
  type        = string
}

variable "external_secrets" {
  description = "Secrets créés hors Terraform, montés en variable d'environnement : nom de la variable => nom du secret Hyperfluid."
  type        = map(string)
  default     = {}
}

variable "extra_env_vars" {
  description = "Variables d'environnement supplémentaires, non sensibles (elles sont stockées en clair dans l'état)."
  type        = map(string)
  default     = {}
}

variable "app_tier" {
  description = "Taille de chaque réplica de l'application."
  type        = string
  default     = "small"

  validation {
    condition     = contains(["nano", "micro", "small", "medium", "large", "xlarge"], var.app_tier)
    error_message = "app_tier : nano, micro, small, medium, large ou xlarge."
  }
}

variable "min_replicas" {
  description = "Réplicas minimum. 1 en production : les tâches planifiées (DSN, échéances) ne survivent pas au scale-to-zero. 0 n'est admis qu'en recette."
  type        = number
  default     = 1

  validation {
    condition     = var.min_replicas >= 0 && var.min_replicas <= 5
    error_message = "min_replicas entre 0 et 5."
  }
}

variable "max_replicas" {
  description = "Réplicas maximum (1 à 5). Exactement 1 avec `oidc` (précondition) : les sessions et la clé des flux de connexion vivent en mémoire du processus, tant qu'elles ne sont pas en base."
  type        = number
  default     = 1

  validation {
    condition     = var.max_replicas >= 1 && var.max_replicas <= 5
    error_message = "max_replicas entre 1 et 5."
  }
}

variable "deploy_app" {
  description = "Déployer le conteneur de l'application. Refusé (précondition) tant que `oidc` est nul : le binaire refuse de s'exposer sans authentification OIDC validée au démarrage."
  type        = bool
  default     = false
}

variable "oidc" {
  description = <<-EOT
    Authentification OIDC de l'application. Nul par défaut : le conteneur n'est pas déployé.
    Le module ne porte que l'URL publique (base de la redirection `/auth/retour`), la politique MFA
    (valeurs `acr` ou `amr` qui prouvent un second facteur) et le nom du secret qui contient
    l'annuaire des utilisateurs (monté en fichier). L'émetteur, l'identifiant, les portées et le
    secret du client (`OIDC_ISSUER_URL`, `OIDC_CLIENT_ID`, `OIDC_SCOPES`, `OIDC_CLIENT_SECRET`)
    sont fournis au conteneur par la plateforme ou par `external_secrets`, jamais écrits ici.
  EOT
  type = object({
    url_publique    = string
    mfa_acr         = list(string)
    mfa_amr         = list(string)
    annuaire_secret = string
  })
  default = null

  validation {
    condition = var.oidc == null || (
      startswith(var.oidc.url_publique, "https://")
      && length(var.oidc.mfa_acr) + length(var.oidc.mfa_amr) > 0
      && length(var.oidc.annuaire_secret) > 0
    )
    error_message = "oidc : URL publique en https, au moins une valeur MFA (acr ou amr), secret d'annuaire nommé."
  }
}

variable "expose_to_internet" {
  description = "Route publique vers l'application. Obligatoire pour les domaines personnalisés et pour le scale-to-zero. Faux par défaut : aucune exposition sans décision explicite."
  type        = bool
  default     = false
}

variable "custom_domains" {
  description = "Domaines personnalisés (vérifiés au préalable par l'organisation), avec certificat ACME."
  type        = list(string)
  default     = []
}

variable "db_tier" {
  description = "Taille de PostgreSQL."
  type        = string
  default     = "micro"

  validation {
    condition     = contains(["nano", "micro", "small", "medium", "large", "xlarge"], var.db_tier)
    error_message = "db_tier : nano, micro, small, medium, large ou xlarge."
  }
}

variable "db_storage_gb" {
  description = "Stockage PostgreSQL en Go. Plafond du provider : 30."
  type        = number
  default     = 10

  validation {
    condition     = var.db_storage_gb >= 1 && var.db_storage_gb <= 30
    error_message = "db_storage_gb entre 1 et 30 (limite du provider)."
  }
}

variable "db_topology" {
  description = "`standalone` ou `high-availability`."
  type        = string
  default     = "standalone"

  validation {
    condition     = contains(["standalone", "high-availability"], var.db_topology)
    error_message = "db_topology : standalone ou high-availability."
  }
}

variable "pitr_archive_interval_seconds" {
  description = "Intervalle de bascule WAL, donc perte de données maximale en cas de restauration (60 à 86400 s)."
  type        = number
  default     = 300

  validation {
    condition     = var.pitr_archive_interval_seconds >= 60 && var.pitr_archive_interval_seconds <= 86400
    error_message = "pitr_archive_interval_seconds entre 60 et 86400."
  }
}

variable "backup_retention_days" {
  description = "Rétention des sauvegardes. Plafond du provider : 35 jours."
  type        = number
  default     = 35

  validation {
    condition     = var.backup_retention_days >= 1 && var.backup_retention_days <= 35
    error_message = "backup_retention_days entre 1 et 35 (limite du provider)."
  }
}

variable "archives_storage_zone_id" {
  description = "Zone de stockage du bucket `archives`. null : zone principale."
  type        = string
  default     = null
}
