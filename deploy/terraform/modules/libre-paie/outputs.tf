output "environment_slug" {
  description = "Slug de l'environnement de la plateforme."
  value       = hyperfluid_environment.this.slug
}

output "app_endpoint" {
  description = "URL publique de l'application, une fois exposée (null tant que deploy_app est faux)."
  value       = one(hyperfluid_container_app.app[*].endpoint)
}

output "custom_domain_statuses" {
  description = "État de chaque domaine personnalisé."
  value       = one(hyperfluid_container_app.app[*].custom_domain_statuses)
}

output "buckets" {
  description = "Noms des buckets."
  value = {
    documents = hyperfluid_bucket.documents.name
    archives  = hyperfluid_bucket.archives.name
    backups   = hyperfluid_bucket.backups.name
  }
}

output "database_write_endpoint" {
  description = "Point d'accès en écriture de PostgreSQL (interne à l'environnement)."
  value       = hyperfluid_managed_postgresql.paie.write_endpoint
}

output "recovery_window" {
  description = "Fenêtre de restauration PITR : à vérifier à chaque exercice de restauration."
  value = {
    first_recoverability_point  = hyperfluid_managed_postgresql.paie.first_recoverability_point
    last_successful_backup_time = hyperfluid_managed_postgresql.paie.last_successful_backup_time
    archive_interval_seconds    = hyperfluid_managed_postgresql.paie.archive_interval_seconds
  }
}

output "secrets_expected_by_hand" {
  description = "Secrets que l'opérateur crée hors Terraform avant le premier plan."
  value       = concat([var.kek_secret_name, var.cle_contexte_secret_name], values(var.external_secrets))
}
