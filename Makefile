compile:
	protoc --proto_path=protos \
		--python_out=./dataprep \
		--mypy_out=./dataprep \
		--swift_out=./macapp/flavordb \
		./protos/ingredient.proto
