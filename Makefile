# ARA 1017 — Urban Climate Atlas
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1017 demo

serve: build
	./bin/ara1017 serve

grafico: build
	./bin/ara1017 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara1017 grafico /tmp/grafico-1017.svg
	diff assets/grafico.svg /tmp/grafico-1017.svg
	./bin/ara1017 demo
	./bin/ara1017 map exemplo/consulta.json

clean:
	cargo clean
