#! /bin/bash

SWPLUGREPO=./.dev/grpc-swift


for app in ./app/KitchenCommon/Sources/KitchenCommon ; do
    protoc --proto_path=protos \
        --swift_out=$app \
        --swift_opt=Visibility=Public \
        --plugin=protoc-gen-swift=$SWPLUGREPO/protoc-gen-swift \
        --plugin=protoc-gen-grpc-swift=$SWPLUGREPO/protoc-gen-grpc-swift \
        ./protos/ingredient.proto

    protoc --proto_path=protos \
        --swift_out=$app \
        --swift_opt=Visibility=Public \
        --grpc-swift_out=$app \
        --plugin=protoc-gen-swift=$SWPLUGREPO/protoc-gen-swift \
        --plugin=protoc-gen-grpc-swift=$SWPLUGREPO/protoc-gen-grpc-swift \
        --go_out=./idlcode/go \
        --go-grpc_out=./idlcode/go \
        ./protos/pb/spanda/flavordb/api/v2/service.proto
done
