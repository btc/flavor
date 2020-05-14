json = ./build/generated/ingredients.protodata.json
sha_txt = ./codegen/output.shasum.txt

compile_protos: install_py_deps
	sh compile_protos.sh

generate: install_py_deps compile_protos generate_food_dataset update_shasum generate_swift

generate_swift:
	cd codegen && ./swiftgen

update_shasum:
	du -h $(json) > $(sha_txt)
	shasum $(json) >> $(sha_txt)

generate_food_dataset: install_py_deps
	poetry run python ./dataprep/scrape.py

install_py_deps:
	poetry install

print_food_dataset_size:
	@du -h ./ingredients.protodata
