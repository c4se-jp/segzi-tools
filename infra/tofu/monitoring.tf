locals {
  cloud_run_resource_filter = join(" AND ", [
    "resource.type=\"cloud_run_revision\"",
    "resource.label.service_name=\"${var.service_name}\"",
    "resource.label.location=\"${var.region}\"",
  ])
  request_count_filter = "metric.type=\"run.googleapis.com/request_count\" AND ${local.cloud_run_resource_filter}"
}

resource "google_monitoring_custom_service" "segzify" {
  project      = var.project_id
  service_id   = "segzify"
  display_name = "segzify"

  telemetry {
    resource_name = "//run.googleapis.com/projects/${var.project_id}/locations/${var.region}/services/${var.service_name}"
  }
}

resource "google_monitoring_slo" "availability" {
  project             = var.project_id
  service             = google_monitoring_custom_service.segzify.service_id
  slo_id              = "availability-28d"
  display_name        = "99% of valid HTTP requests succeed over 28 days"
  goal                = 0.99
  rolling_period_days = 28

  request_based_sli {
    good_total_ratio {
      good_service_filter  = "${local.request_count_filter} AND metric.label.response_code_class=\"2xx\""
      total_service_filter = "${local.request_count_filter} AND metric.label.response_code_class!=\"4xx\""
    }
  }
}

resource "google_monitoring_slo" "latency" {
  project             = var.project_id
  service             = google_monitoring_custom_service.segzify.service_id
  slo_id              = "request-latency-28d"
  display_name        = "95% of HTTP requests complete within 3 seconds over 28 days"
  goal                = 0.95
  rolling_period_days = 28

  request_based_sli {
    distribution_cut {
      distribution_filter = "metric.type=\"run.googleapis.com/request_latencies\" AND ${local.cloud_run_resource_filter}"

      range {
        min = 0
        max = 3000
      }
    }
  }
}

resource "google_monitoring_alert_policy" "persistent_5xx" {
  project      = var.project_id
  display_name = "segzify repeated HTTP 5xx responses"
  combiner     = "OR"
  severity     = "ERROR"

  conditions {
    display_name = "More than two 5xx responses over 15 minutes"

    condition_threshold {
      filter          = "${local.request_count_filter} AND metric.label.response_code_class=\"5xx\""
      comparison      = "COMPARISON_GT"
      threshold_value = 2
      duration        = "900s"

      aggregations {
        alignment_period     = "300s"
        per_series_aligner   = "ALIGN_SUM"
        cross_series_reducer = "REDUCE_SUM"
      }

      trigger {
        count = 1
      }
      evaluation_missing_data = "EVALUATION_MISSING_DATA_INACTIVE"
    }
  }

  depends_on = [google_monitoring_notification_channel.email]

  notification_channels = var.alert_email == "" ? [] : [google_monitoring_notification_channel.email[0].name]
  alert_strategy {
    auto_close = "1800s"
  }
}

resource "google_monitoring_dashboard" "segzify" {
  project = var.project_id
  dashboard_json = jsonencode({
    displayName = "segzify"
    gridLayout = {
      columns = 2
      widgets = [
        {
          title = "Cloud Run requests per minute (sample count)"
          xyChart = {
            dataSets = [{
              timeSeriesQuery = {
                timeSeriesFilter = {
                  filter = local.request_count_filter
                  aggregation = {
                    alignmentPeriod    = "60s"
                    perSeriesAligner   = "ALIGN_SUM"
                    crossSeriesReducer = "REDUCE_SUM"
                  }
                }
              }
            }]
          }
        },
        {
          title = "Cloud Run request latency (p95, milliseconds)"
          xyChart = {
            dataSets = [{
              timeSeriesQuery = {
                timeSeriesFilter = {
                  filter = "metric.type=\"run.googleapis.com/request_latencies\" AND ${local.cloud_run_resource_filter}"
                  aggregation = {
                    alignmentPeriod    = "60s"
                    perSeriesAligner   = "ALIGN_PERCENTILE_95"
                    crossSeriesReducer = "REDUCE_MAX"
                  }
                }
              }
            }]
          }
        },
      ]
    }
  })
}
