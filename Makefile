# ARA 730 — Chaos Testing
.PHONY: build test demo plano simular serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara730 demo

plano: build
	./bin/ara730 plano exemplo/plano.txt

simular: build
	./bin/ara730 simular exemplo/plano.txt

serve: build
	./bin/ara730 serve

grafico: build
	./bin/ara730 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara730 grafico /tmp/grafico-730.svg
	diff assets/grafico.svg /tmp/grafico-730.svg

clean:
	cargo clean
