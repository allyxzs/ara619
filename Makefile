# ARA 619 — Ponte Social
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara619 demo

grafico: build
	./bin/ara619 grafico assets/grafico.svg

serve: build
	./bin/ara619 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara619 grafico /tmp/grafico-619.svg
	diff assets/grafico.svg /tmp/grafico-619.svg

clean:
	cargo clean
