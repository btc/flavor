package config

import (
	"github.com/btc/flavordb/service/go/stats"
	"github.com/btc/sahaja/config"
	"github.com/kelseyhightower/envconfig"
)

type Env struct {
	DSN string `envconfig:"DSN" default:"TODO"`
}

type Config struct {
	*config.Config

	tree *stats.Tree
	db   *DB
	env  Env
}

func New(cfg *config.Config) *Config {
	var env Env
	envconfig.MustProcess(cfg.Namespace(), &env)
	return &Config{
		Config: cfg,
		tree:   stats.New(cfg.Stats()),
		env:    env,
	}
}

func (cfg *Config) DSN() string {
	return cfg.env.DSN
}

func (cfg *Config) DB() *DB {
	return cfg.db
}
