output "service_url" {
  description = "Public Cloud Run URL for the web page and MCP endpoint."
  value       = google_cloud_run_v2_service.segzify.uri
}

output "domain_mapping_dns_records" {
  description = "DNS records to configure for the Cloud Run custom domain."
  value       = google_cloud_run_domain_mapping.segzify.status[0].resource_records
}

output "artifact_repository" {
  description = "Docker repository used by GitHub Actions."
  value       = "${var.region}-docker.pkg.dev/${var.project_id}/${google_artifact_registry_repository.containers.repository_id}"
}

output "workload_identity_provider" {
  description = "Set as the GCP_WIF_PROVIDER GitHub repository variable."
  value       = google_iam_workload_identity_pool_provider.github.name
}

output "deploy_service_account" {
  description = "Set as the GCP_DEPLOY_SERVICE_ACCOUNT GitHub repository variable."
  value       = google_service_account.deploy.email
}
