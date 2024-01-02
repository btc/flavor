include Makefile.service

json = ./build/generated/ingredients.protodata.json
sha_txt = ./app/codegen/output.shasum.txt
flame = ./build/perf.svg

compile_protos:
	sh compile_protos.sh

generate: compile_protos gen_json update_json_shasum gen_swift

gen_swift:
	cd app/codegen && ./swiftgen

gen_json: build/generated
	echo $(PATH)
	export PATH="$$(brew --prefix rust)/bin:$(PATH)"
	echo $(PATH)
	ls $$(brew --prefix rust)/bin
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

dev_ios:
	brew bundle
	gem install bundler
	bundle install
