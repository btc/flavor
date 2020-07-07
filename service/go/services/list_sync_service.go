package services

import (
	"context"

	apiv1 "github.com/btc/flavordb/idlcode/go/pb/spanda/flavordb/api/v1"
	"github.com/btc/flavordb/service/go/config"
)

type SyncListFunc func(context.Context, *apiv1.SyncListRequest) (*apiv1.SyncListResponse, error)

type ListSyncService struct {
	syncList SyncListFunc
	apiv1.UnimplementedListSyncServiceServer
}

func NewListSyncService(cfg *config.Config) *ListSyncService {
	return &ListSyncService{
		syncList: SyncListHandler(cfg),
	}
}

func (s *ListSyncService) SyncList(
	ctx context.Context, req *apiv1.SyncListRequest) (*apiv1.SyncListResponse, error) {
	return s.syncList(ctx, req)
}
