variable "project_id" {
  description = "Google Cloud project ID."
  type        = string
  default     = "c4se-197915"
}

variable "region" {
  description = "Region for Cloud Run and Artifact Registry."
  type        = string
  default     = "asia-northeast1"
}

variable "service_name" {
  description = "Cloud Run service name."
  type        = string
  default     = "segzify"
}

variable "github_repository" {
  description = "GitHub repository allowed to use Workload Identity Federation."
  type        = string
  default     = "c4se-jp/segzi-tools"
}

variable "container_image" {
  description = "Initial container image; application releases are deployed as tagged Cloud Run revisions by GitHub Actions."
  type        = string
  default     = "us-docker.pkg.dev/cloudrun/container/hello"
}

variable "alert_email" {
  description = "Optional email notification channel for Cloud Monitoring alerts."
  type        = string
  default     = ""
}

variable "billing_account_id" {
  description = "Optional billing account ID for a project cost budget."
  type        = string
  default     = ""
}

variable "billing_currency_code" {
  description = "Currency code of the billing account budget."
  type        = string
  default     = "USD"
}

variable "monthly_budget_units" {
  description = "Monthly spend alert threshold in whole billing currency units."
  type        = number
  default     = 5
}
