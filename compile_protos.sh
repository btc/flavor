#! /bin/bash

for app in ./app/KitchenCommon/Sources/KitchenCommon ; do
    protoc --proto_path=protos \
        --swift_out=$app \
        --swift_opt=Visibility=Public \
        ./protos/ingredient.proto
done
