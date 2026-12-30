.DEFAULT_GOAL := help

PORT ?= 8080
HOST ?= 127.0.0.1
WASM_TARGET := wasm32-unknown-unknown
WASM_OUT := target/$(WASM_TARGET)/release/mahjatro.wasm

.PHONY: help setup setup-zig check lint fmt fmt-check test test-all server wasm build dist deploy-pages serve clean

help: ## Affiche la liste des commandes disponibles
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z0-9_-]+:.*## / {printf "  %-12s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

setup: ## Installe ou verifie les prerequis de developpement (idempotent)
	./scripts/setup-dev.sh

setup-zig: ## Configure les prerequis avec Zig comme wrapper cc (sans root)
	./scripts/setup-dev.sh --zig-cc

check: ## Verification rapide de la compilation (cargo check)
	cargo check

lint: ## Analyse statique avec Clippy
	cargo clippy --all-targets

fmt: ## Formate le code Rust avec rustfmt
	cargo fmt

fmt-check: ## Verifie le formatage Rust sans modifier les fichiers
	cargo fmt --check

test: ## Execute les tests unitaires du client
	cargo test

test-all: ## Execute tous les tests du workspace (client + core + server)
	cargo test --workspace

server: ## Lance le backend local sur http://127.0.0.1:8081 (lit .env si present)
	cargo run -p mahjatro-server

wasm: ## Compile le binaire WebAssembly release
	cargo build --target $(WASM_TARGET) --release

build: wasm ## Alias de wasm

dist: wasm ## Prepare le dossier statique dist/ comme la CI GitHub Pages
	rm -rf dist
	mkdir -p dist/target/$(WASM_TARGET)/release
	cp index.html manifest.json sw.js icon.svg mq_js_bundle.js dist/
	cp $(WASM_OUT) dist/$(WASM_OUT)
	touch dist/.nojekyll

deploy-pages: dist ## Deploie dist/ manuellement sur la branche gh-pages (secours si CI indisponible)
	@REMOTE_URL=$$(git remote get-url origin) && \
	cd dist && \
	git init -b gh-pages && \
	git add -A && \
	git commit -m "Deploy Mahjatro to GitHub Pages (manual)" && \
	git push --force "$$REMOTE_URL" gh-pages && \
	rm -rf .git

serve: wasm ## Compile en WASM et lance un serveur local sur http://$(HOST):$(PORT)
	@echo "Serveur Mahjatro : http://$(HOST):$(PORT)"
	python3 -m http.server $(PORT) --bind $(HOST)

clean: ## Nettoie les artefacts de compilation et dist/
	cargo clean
	rm -rf dist
