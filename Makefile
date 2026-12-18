.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1807 demo
serve: build
	./bin/ara1807 serve
grafico: build
	./bin/ara1807 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1807 grafico /tmp/ara1807-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1807-grafico-check.svg
	./bin/ara1807 demo > /dev/null
	./bin/ara1807 calc exemplo/trip.json > /dev/null
clean:
	cargo clean
