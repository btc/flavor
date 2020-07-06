package main

import (
	"log"

	apiv1 "github.com/btc/flavordb/idlcode/go/pb/spanda/flavordb/api/v1"
	"github.com/btc/flavordb/service/go/config"
	"github.com/btc/flavordb/service/go/services"
	"github.com/btc/sahaja"
)

const namespace = "flavordb"

func main() {
	cfg, err := sahaja.NewConfig(namespace)
	if err != nil {
		log.Fatal(err)
	}
	if err := run(config.New(cfg)); err != nil {
		cfg.Log().Fatal(err.Error())
	}
}

type ListSyncService struct {
	apiv1.UnimplementedListSyncServiceServer
}

func NewListSyncService(cfg *config.Config) *ListSyncService {
	return &ListSyncService{}
}

func run(cfg *config.Config) error {
	srv := sahaja.NewServer(cfg)
	service := services.NewListSyncService(cfg)
	apiv1.RegisterListSyncServiceServer(srv.Grpc(), service)
	if err := srv.Serve(); err != nil {
		return err
	}
	return nil
}
