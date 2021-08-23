#! /bin/bash

for app in ./app/KitchenCommon/Sources/KitchenCommon ; do
    protoc --proto_path=protos \
        --swift_out=$app \
        --swift_opt=Visibility=Public \
        ./protos/ingredient.proto

    protoc --proto_path=protos \
        --swift_out=$app \
        --go_out=./idlcode/go \
        --go-grpc_out=./idlcode/go \
        --swift_opt=Visibility=Public \
        ./protos/pb/spanda/flavordb/api/v2/service.proto
done
