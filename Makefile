include Makefile.service

book = ./book/OEBPS
json = ./build/generated/ingredients.protodata.json
sha_txt = ./codegen/output.shasum.txt
flame = ./build/perf.svg

compile_protos: install_py_deps
	sh compile_protos.sh

generate: install_py_deps compile_protos gen_json update_json_shasum gen_swift

gen_swift:
	cd codegen && ./swiftgen

gen_json: build/generated
	time poetry run python -m dataprep.scrape $(book) $(json)
	make print_json_size

update_json_shasum:
	du -h $(json) > $(sha_txt)
	shasum $(json) >> $(sha_txt)

print_json_size:
	@du -h $(json)

build/generated:
	mkdir -p $@

install_py_deps:
	poetry install

export_macos:
	cd app && xcodebuild -scheme flavordb archive

clean:
	rm -rf build

graph:
	./vendor/FlameGraph/flamegraph.pl ./build/perf.log > $(flame)
	open -a Safari $(flame)

uniques:
	@git log --date=short --pretty=format:"%ad" | uniq | sort | wc -l
