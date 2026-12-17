.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1371 demo
serve: build
	./bin/ara1371 serve
grafico: build
	./bin/ara1371 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1371 grafico /tmp/ara1371-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1371-grafico-check.svg
	./bin/ara1371 demo > /dev/null
	./bin/ara1371 plan exemplo/roteiro.json > /dev/null
clean:
	cargo clean
