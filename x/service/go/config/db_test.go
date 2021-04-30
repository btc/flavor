package config

import (
	"context"
	"log"
	"os"
	"testing"

	"github.com/ory/dockertest/v3"

	apiv1 "github.com/btc/flavordb/idlcode/go/pb/spanda/flavordb/api/v1"
)

var db *DB

func TestMain(m *testing.M) {
	// uses a sensible default on windows (tcp/http) and linux/osx (socket)
	pool, err := dockertest.NewPool("")
	if err != nil {
		log.Fatalf("Could not connect to docker: %s", err)
	}

	// pulls an image, creates a container based on it and runs it
	resource, err := pool.Run("postgres", "12.3",
		[]string{
			"POSTGRES_USER=postgres",
			"POSTGRES_PASSWORD=postgres",
			"POSTGRES_DB=flavordb",
		})
	if err != nil {
		log.Fatalf("Could not start resource: %s", err)
	}

	if err := pool.Retry(func() error {
		var err error
		cfg, err := New("test")
		if err != nil {
			return err
		}
		db = cfg.DB()
		return db.SQL.Ping()
	}); err != nil {
		log.Fatalf("Could not connect to docker: %s", err)
	}

	code := m.Run()

	// You can't defer this because os.Exit doesn't care for defer
	if err := pool.Purge(resource); err != nil {
		log.Fatalf("Could not purge resource: %s", err)
	}

	os.Exit(code)
}

func TestApplyEntries(t *testing.T) {

	os.Setenv("DB_MIGRATIONS", "../migrate")

	es := []*apiv1.List_Entry{
		{
			IngredientId: 1,
			ListId:       1,
			UserId:       1,
			EntryState:   apiv1.List_Entry_STATE_AVAILABLE,
			UpdatedAt:    nil,
		},
	}

	if err := db.ApplyEntries(context.TODO(), es); err != nil {
		t.Fatal(err)
	}
}
