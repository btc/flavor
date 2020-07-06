#! /bin/bash

for app in ./app/KitchenCommon/Sources/KitchenCommon ; do
    poetry run \
        protoc --proto_path=protos \
        --python_out=./dataprep \
        --mypy_out=./dataprep \
        --swift_out=$app \
        --swift_opt=Visibility=Public \
        ./protos/ingredient.proto
done

protoc --proto_path=protos \
    --go_out=./idlcode/go \
    --go-grpc_out=./idlcode/go \
    ./protos/pb/spanda/flavordb/api/v1/service.proto
