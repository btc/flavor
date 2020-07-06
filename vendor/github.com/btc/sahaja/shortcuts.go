package sahaja

import (
	"github.com/btc/sahaja/config"
	"github.com/btc/sahaja/server"
)

func NewConfig(namespace string) (*config.Config, error) {
	return config.New(namespace)
}

func NewServer(cfg server.Config) *server.Server {
	return server.New(cfg)
}
