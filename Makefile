json = ./build/generated/ingredients.protodata.json
sha_txt = ./codegen/output.shasum.txt

compile_protos: install_py_deps
	sh compile_protos.sh

generate: install_py_deps compile_protos gen_json update_json_shasum gen_swift

gen_swift:
	cd codegen && ./swiftgen

gen_json: build/generated
	poetry run python ./dataprep/scrape.py $(json)
	make print_json_size
	make update_json_shasum

update_shasum:
	du -h $(json) > $(sha_txt)
	shasum $(json) >> $(sha_txt)

print_json_size:
	@du -h $(json)

build/generated:
	mkdir -p $@

install_py_deps:
	poetry install

clean:
	rm -rf build
