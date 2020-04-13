watch:
	watchman-make -p **/*.py -t do

do: test

print_dbsize:
	@du -h ../ingredients.protodata

test:
	poetry run nose2

lint:
	poetry run python -m black scrape.py test_scrape.py
scrape_spices:
	cat ./spices.fql | ferret > spices_raw.json

etl:
	poetry run python scrape.py

serve:
	echo http://127.0.0.1:8000
	python -m http.server

deps:
	poetry install
