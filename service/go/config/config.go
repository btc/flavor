package config

import (
	"github.com/btc/flavordb/service/go/stats"
	"github.com/btc/sahaja/config"
)

type Config struct {
	*config.Config
	tree *stats.Tree
}

func New(cfg *config.Config) *Config {
	return &Config{
		Config: cfg,
		tree:   stats.New(cfg.Stats()),
	}
}
