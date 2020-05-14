compile_protos: install_py_deps
	sh compile_protos.sh

generate_food_dataset: install_py_deps
	poetry run python ./dataprep/scrape.py
	du -h ./ingredients.protodata.json > ingredients.shasum.txt
	shasum ingredients.protodata.json >> ingredients.shasum.txt

install_py_deps:
	poetry install

print_food_dataset_size:
	@du -h ./ingredients.protodata
