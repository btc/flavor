include Makefile.service

SWPLUGREPO=./.dev/grpc-swift
json = ./build/generated/ingredients.protodata.json
sha_txt = ./app/codegen/output.shasum.txt
flame = ./build/perf.svg

compile_protos: $(SWPLUGREPO)/protoc-gen-swift $(SWPLUGREPO)/protoc-gen-grpc-swift
	sh compile_protos.sh

generate: compile_protos gen_json update_json_shasum gen_swift

gen_swift:
	cd app/codegen && ./swiftgen

gen_json: build/generated
	cd pkg/etl && RUST_LOG=info cargo run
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

install_fastlane_macos:
	brew install fastlane

fmt:
	cargo fmt
	cargo fix


$(SWPLUGREPO)/protoc-gen-swift: $(SWPLUGREPO)
		cd .dev/grpc-swift && make plugins

$(SWPLUGREPO)/protoc-gen-grpc-swift: $(SWPLUGREPO)
		cd .dev/grpc-swift && make plugins

$(SWPLUGREPO):
		git clone https://github.com/grpc/grpc-swift $@
