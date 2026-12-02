PREFIX  ?= $(HOME)/.local
BINDIR  := $(PREFIX)/bin
APPDIR  := $(PREFIX)/share/applications
ICONDIR := $(PREFIX)/share/icons/hicolor
SVG     := assets/dev.calcula.Calcula.svg
DESKTOP := data/dev.calcula.Calcula.desktop
# Respeita CARGO_TARGET_DIR se estiver definido no ambiente.
TARGET_DIR := $(or $(CARGO_TARGET_DIR),target)
BIN     := $(TARGET_DIR)/release/calcula

.PHONY: all release test run install uninstall icons

all: release

release:
	cargo build --release

test:
	cargo test

run:
	cargo run

# Gera árvore hicolor a partir do SVG (precisa de rsvg-convert).
icons:
	@command -v rsvg-convert >/dev/null || { echo "Instale librsvg (rsvg-convert)"; exit 1; }
	@mkdir -p assets/icons/hicolor/scalable/apps
	@cp "$(SVG)" assets/icons/hicolor/scalable/apps/dev.calcula.Calcula.svg
	@for s in 16 24 32 48 64 128 256 512; do \
		mkdir -p "assets/icons/hicolor/$${s}x$${s}/apps"; \
		rsvg-convert -w $$s -h $$s "$(SVG)" -o "assets/icons/hicolor/$${s}x$${s}/apps/dev.calcula.Calcula.png"; \
	done
	@echo "Ícones em assets/icons/hicolor/"

install: release
	@test -x "$(BIN)" || { echo "Binário não encontrado: $(BIN)"; exit 1; }
	install -Dm755 "$(BIN)" "$(BINDIR)/calcula"
	install -Dm644 "$(DESKTOP)" "$(APPDIR)/dev.calcula.Calcula.desktop"
	install -Dm644 "$(SVG)" "$(ICONDIR)/scalable/apps/dev.calcula.Calcula.svg"
	@if command -v rsvg-convert >/dev/null; then \
		for s in 16 24 32 48 64 128 256 512; do \
			mkdir -p "$(ICONDIR)/$${s}x$${s}/apps"; \
			rsvg-convert -w $$s -h $$s "$(SVG)" -o "$(ICONDIR)/$${s}x$${s}/apps/dev.calcula.Calcula.png"; \
		done; \
	fi
	@command -v update-desktop-database >/dev/null && update-desktop-database "$(APPDIR)" || true
	@command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -f -t "$(ICONDIR)" 2>/dev/null || true
	@echo "Instalado em $(PREFIX) — rode: calcula"

uninstall:
	rm -f "$(BINDIR)/calcula"
	rm -f "$(APPDIR)/dev.calcula.Calcula.desktop"
	rm -f "$(ICONDIR)/scalable/apps/dev.calcula.Calcula.svg"
	@for s in 16 24 32 48 64 128 256 512; do \
		rm -f "$(ICONDIR)/$${s}x$${s}/apps/dev.calcula.Calcula.png"; \
	done
	@command -v update-desktop-database >/dev/null && update-desktop-database "$(APPDIR)" || true
	@echo "Removido de $(PREFIX)"
