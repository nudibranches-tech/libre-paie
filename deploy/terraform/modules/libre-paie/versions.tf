terraform {
  # Les arguments en écriture seule (hyperfluid_secret.value) exigent 1.11.
  required_version = ">= 1.11.0"

  required_providers {
    hyperfluid = {
      source  = "registry.terraform.io/nudibranches-tech/hyperfluid"
      version = ">= 0.14.0, < 0.15.0"
    }
  }
}
