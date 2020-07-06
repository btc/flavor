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
        image = "gcr.io/flavordb2/syncservice"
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
  name     = "flavordb"
  instance = google_sql_database_instance.db1.name
}

resource "google_sql_database_instance" "db1" {
  project          = google_project.flavordb.project_id
  database_version = "POSTGRES_12"
  name             = "db-1"
  region           = "us-central1"
  settings {
    tier = "db-f1-micro"
  }
}
