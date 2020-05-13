#! /bin/bash

for app in ./macapp/flavordb ./cook/cook ; do
    poetry run \
        protoc --proto_path=protos \
        --python_out=./dataprep \
        --mypy_out=./dataprep \
        --swift_out=$app \
        ./protos/ingredient.proto
done

