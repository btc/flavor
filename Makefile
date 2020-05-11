compile_protos: install_py_deps
	poetry run \
	protoc --proto_path=protos \
		--python_out=./dataprep \
		--mypy_out=./dataprep \
		--swift_out=./macapp/flavordb \
		./protos/ingredient.proto

generate_food_dataset: install_py_deps
	poetry run python ./dataprep/scrape.py
	du -h ./ingredients.protodata > ingredients.shasum.txt
	shasum ingredients.protodata >> ingredients.shasum.txt

install_py_deps:
	poetry install

print_food_dataset_size:
	@du -h ./ingredients.protodata
