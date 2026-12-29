terraform {
  required_version = ">= 1.9.0"

  required_providers {
    google = {
      source  = "hashicorp/google"
      version = "~> 6.0"
    }
  }
}

provider "google" {
  billing_project       = var.project_id
  project               = var.project_id
  region                = var.region
  user_project_override = true
}

data "google_project" "current" {
  project_id = var.project_id
}
