package config

import (
	"context"
	"database/sql"
	"fmt"

	"github.com/golang-migrate/migrate/v4"
	"github.com/golang-migrate/migrate/v4/database/postgres"
	_ "github.com/golang-migrate/migrate/v4/source/file"

	apiv1 "github.com/btc/flavordb/idlcode/go/pb/spanda/flavordb/api/v1"
	_ "github.com/jackc/pgx/v4/stdlib"
)

const (
	driver = "pgx"
)

type DB struct {
	SQL    *sql.DB
	config DBConfig
}

type DBConfig interface {
	DSN() string
	DBMigrationsPath() string
}

func NewDB(c DBConfig) (*DB, error) {
	sql, err := sql.Open(driver, c.DSN())
	if err != nil {
		return nil, err
	}
	db := &DB{
		SQL:    sql,
		config: c,
	}
	if err := db.doMigration(false); err != nil {
		return nil, fmt.Errorf("%w: %s", err, c.DBMigrationsPath())
	}
	return db, nil
}

func (db *DB) ApplyEntries(_ context.Context, es []*apiv1.List_Entry) error {
	for _, e := range es {

		// TODO test only update if input timestamp is more recent

		// TODO use named index/constraint

		const query = `
INSERT INTO entries(user_id, ingredient_id, list_id, entry_state, updated_at) 
	VALUES($1, $2, $3, $4, $5)
ON CONFLICT (user_id, ingredient_id, list_id) DO UPDATE 
	SET entry_state = $4, updated_at = $5
	WHERE entries.updated_at < EXCLUDED.updated_at;
	`

		_, err := db.SQL.Exec(query,
			e.GetUserId(),
			e.GetIngredientId(),
			e.GetListId(),
			db.dbEntryState(e.GetEntryState()),
			e.GetUpdatedAt().AsTime(), // TODO to postgres time unit
		)
		return err
	}
	return nil
}

/*
	const query = `
	SELECT bucket, bucket_key
	FROM extractions
	WHERE doc_hash = $1 AND strategy = $2
	ORDER BY updated_at DESC
	LIMIT 1
	`
	err := db.SQL.QueryRowContext(ctx, query,
		docHash,
	).Scan(
		&bucket, &key,
	)
	if err != nil {
		if err == sql.ErrNoRows {
			return "", "", false, nil
		}
		return "", "", false, err
	}
	return bucket, key, true, nil
}
*/

func (db *DB) EntriesCount(ctx context.Context) (int, error) {
	return db.count(ctx, "entries")
}

func (db *DB) count(_ context.Context, table string) (int, error) {
	var count int
	row := db.SQL.QueryRow("SELECT COUNT(*) FROM " + table)
	if err := row.Scan(&count); err != nil {
		return 0, err
	}
	return count, nil
}

func (db *DB) dbEntryState(state apiv1.List_Entry_State) int {
	switch state {
	case apiv1.List_Entry_STATE_AVAILABLE:
		return 0
	case apiv1.List_Entry_STATE_OUT_OF_STOCK:
		return 1
	case apiv1.List_Entry_STATE_REMOVED:
		return 2
	}
	return -1
}

func (db *DB) doMigration(down bool) error {
	instance, err := postgres.WithInstance(db.SQL, &postgres.Config{})
	if err != nil {
		return err
	}
	migrations := fmt.Sprintf("file://%s", db.config.DBMigrationsPath())
	m, err := migrate.NewWithDatabaseInstance(
		migrations, "postgres", instance)
	if err != nil {
		return err
	}
	if down {
		return m.Down()
	}
	return m.Up()
}
