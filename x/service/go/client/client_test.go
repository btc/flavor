package client

import (
	"context"
	"crypto/tls"
	"crypto/x509"
	"testing"

	apiv1 "github.com/btc/flavordb/idlcode/go/pb/spanda/flavordb/api/v1"
	"google.golang.org/grpc"
	"google.golang.org/grpc/credentials"
)

func TestHelloWorld(t *testing.T) {
	const local = true
	host := "listsync-t7oxmj3ydq-uc.a.run.app:443"
	roots, err := x509.SystemCertPool()
	if err != nil {
		t.Fatal(err)
	}
	creds := credentials.NewTLS(&tls.Config{
		RootCAs: roots,
	})
	opts := []grpc.DialOption{grpc.WithTransportCredentials(creds)}
	if local {
		host = ":8080"
		opts = []grpc.DialOption{grpc.WithInsecure()}
	}
	cc, err := grpc.Dial(host, opts...)
	if err != nil {
		t.Fatal(err)
	}
	client := apiv1.NewListSyncServiceClient(cc)
	req := apiv1.SyncListRequest{
		List: &apiv1.List{
			Entries: []*apiv1.List_Entry{
				{
					IngredientId: 1,
					ListId:       1,
					UserId:       1,
					EntryState:   apiv1.List_Entry_STATE_AVAILABLE,
					UpdatedAt:    nil,
				},
			},
		},
	}
	ctx := context.TODO()
	resp, err := client.SyncList(ctx, &req)
	if err != nil {
		t.Fatal(err)
	}
	if !resp.Ok {
		t.Fail()
	}
}
