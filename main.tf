resource "google_project" "flavordb" {
  name            = "flavordb2"
  project_id      = "flavordb2"
  billing_account = "016B17-95222E-06F920"
}

resource "google_cloud_run_service" "default" {
  project  = google_project.flavordb.project_id
  name     = "listsync"
  location = "us-central1"

  template {
    spec {
      containers {
        image = "gcr.io/cloudrun/hello"
      }
    }
  }

  traffic {
    percent         = 100
    latest_revision = true
  }
}

resource "google_sql_database" "database" {
  project  = google_project.flavordb.project_id
  name     = "my-database"
  instance = google_sql_database_instance.spandaleader.name
}

resource "google_sql_database_instance" "spandaleader" {
  project = google_project.flavordb.project_id
  name    = "spandaleader"
  region  = "us-central1"
  settings {
    tier = "db-f1-micro"
  }
}

resource "google_sql_user" "users" {
  project  = google_project.flavordb.project_id
  instance = google_sql_database_instance.spandaleader.name
  name     = "test"
  password = "changeme"
  // https://console.cloud.google.com/security/secret-manager/secret/api-db-password?project=flavordb2
}
