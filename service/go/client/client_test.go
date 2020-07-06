package client

import (
	"context"
	"testing"

	apiv1 "github.com/btc/flavordb/idlcode/go/pb/spanda/flavordb/api/v1"
	"google.golang.org/grpc"
)

const host = "https://listsync-t7oxmj3ydq-uc.a.run.app"

func TestHelloWorld(t *testing.T) {
	opts := []grpc.DialOption{grpc.WithInsecure()}
	cc, err := grpc.Dial(host, opts...)
	if err != nil {
		t.Fatal(err)
	}
	c := apiv1.NewListSyncServiceClient(cc)
	var req apiv1.SyncListRequest
	ctx := context.TODO()
	resp, err := c.SyncList(ctx, &req)
	if err != nil {
		t.Fatal(err)
	}
	if !resp.Ok {
		t.Fail()
	}
}
