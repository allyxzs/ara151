# ARA 151 — Música do Zero
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara151 demo

serve: build
	./bin/ara151 serve

grafico: build
	./bin/ara151 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara151 grafico /tmp/ara151-grafico-check.svg
	diff assets/grafico.svg /tmp/ara151-grafico-check.svg
	./bin/ara151 demo > /dev/null
	./bin/ara151 treino exemplo/pedido.json > /dev/null

clean:
	cargo clean
