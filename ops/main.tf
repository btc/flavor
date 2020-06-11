variable "project" {
  type    = string
  default = "flavordb-33"
}

provider "google" {
  project = var.project
}

resource "google_sql_database_instance" "master" {
  name             = "master"
  database_version = "POSTGRES_11"
  region           = "us-central1"

  settings {
    tier = "db-f1-micro"
  }
}

resource "google_project_service" "run" {
  service = "run.googleapis.com"
}

resource "google_cloud_run_service" "api" {
  name     = "api"
  location = google_sql_database_instance.master.region

  template {
    spec {
      containers {
        image = "gcr.io/cloudrun/hello"
      }
    }
  }

  metadata {
    annotations = {
      "run.googleapis.com/cloudsql-instances" = "${var.project}:${google_sql_database_instance.master.region}:${google_sql_database_instance.master.name}"
    }
  }

  traffic {
    percent         = 100
    latest_revision = true
  }

  depends_on = [google_project_service.run]
}

resource "google_cloud_run_service_iam_member" "allUsers" {
  service  = google_cloud_run_service.api.name
  location = google_cloud_run_service.api.location
  role     = "roles/run.invoker"
  member   = "allUsers"
}

output "url" {
  value = "${google_cloud_run_service.api.status[0].url}"
}
