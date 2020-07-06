package config

import (
	"fmt"

	"github.com/btc/sahaja/log"
	"github.com/btc/sahaja/stats"
	"github.com/kelseyhightower/envconfig"
)

type Env struct {
	GrpcPort int `envconfig:"GRPC_PORT" default:"8080"`
}

type Config struct {
	stats     stats.Scope
	logger    *log.Logger
	env       Env
	namespace string
}

func New(namespace string) (*Config, error) {
	var env Env
	if err := envconfig.Process(namespace, &env); err != nil {
		return nil, err
	}
	l, err := log.New()
	if err != nil {
		return nil, err
	}
	return &Config{
		logger:    l,
		env:       env,
		namespace: namespace,
	}, nil
}

func (c *Config) Namespace() string {
	return c.namespace
}

func (c *Config) Log() *log.Logger {
	return c.logger
}

func (c *Config) Stats() stats.Scope {
	return nil // TODO: implement
}

func (c *Config) GrpcHost() string {
	return fmt.Sprintf(":%d", c.env.GrpcPort)
}
