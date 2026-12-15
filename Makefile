# ARA 615 — Relatórios Programados
.PHONY: build test demo agenda boletim serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara615 demo

agenda: build
	./bin/ara615 agenda

boletim: build
	./bin/ara615 boletim

serve: build
	./bin/ara615 serve

grafico: build
	./bin/ara615 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara615 grafico /tmp/grafico-615.svg
	diff assets/grafico.svg /tmp/grafico-615.svg

clean:
	cargo clean
