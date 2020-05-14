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

