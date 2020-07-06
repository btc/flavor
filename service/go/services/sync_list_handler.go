package services

import (
	"context"

	apiv1 "github.com/btc/flavordb/idlcode/go/pb/spanda/flavordb/api/v1"
	"github.com/btc/flavordb/service/go/config"
	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/status"
)

func SyncListHandler(cfg *config.Config) SyncListFunc {
	return func(ctx context.Context, req *apiv1.SyncListRequest) (*apiv1.SyncListResponse, error) {

		entries := req.GetList().GetEntries()

		if err := cfg.DB().ApplyEntries(ctx, entries); err != nil {
			return nil, status.Error(codes.Internal, err.Error())
		}
		// for now, return Ok if there are no entries in the request!

		return &apiv1.SyncListResponse{
			Ok: len(entries) == 0,
		}, nil
	}
}
