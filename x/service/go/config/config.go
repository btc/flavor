package config

import (
	"github.com/btc/flavordb/service/go/stats"
	"github.com/btc/sahaja"
	"github.com/btc/sahaja/config"
	"github.com/kelseyhightower/envconfig"
)

type Env struct {
	DBMigrationsPath string `envconfig:"DB_MIGRATIONS"`
	DSN              string `envconfig:"DB_DSN" default:"user=postgres password=postgres host=localhost port=5432 database=postgres sslmode=disable"`
}

type Config struct {
	*config.Config

	tree *stats.Tree
	db   *DB
	env  Env
}

func New(namespace string) (*Config, error) {
	scfg, err := sahaja.NewConfig(namespace)
	if err != nil {
		return nil, err
	}

	var env Env
	if err := envconfig.Process(namespace, &env); err != nil {
		return nil, err
	}

	cfg := &Config{
		Config: scfg,
		tree:   stats.New(scfg.Stats()),
		env:    env,
	}

	db, err := NewDB(cfg)
	if err != nil {
		return nil, err
	}
	cfg.db = db

	return cfg, nil
}

func (cfg *Config) DSN() string {
	return cfg.env.DSN
}

func (cfg *Config) DBMigrationsPath() string {
	return cfg.env.DBMigrationsPath
}

func (cfg *Config) DB() *DB {
	return cfg.db
}
