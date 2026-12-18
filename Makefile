.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1443 demo
grafico: build
	./bin/ara1443 grafico assets/grafico.svg
serve: build
	./bin/ara1443 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1443 grafico /tmp/ara1443-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1443-grafico-check.svg
	./bin/ara1443 demo > /dev/null
	./bin/ara1443 analyze exemplo/galaxia.json > /dev/null
clean:
	cargo clean
