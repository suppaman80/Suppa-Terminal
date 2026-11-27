# SPDX-License-Identifier: GPL-3.0-or-later
#
# Common tasks for Suppa-Terminal. Everything is delegated to Cargo; install
# targets place the binary, icon, and desktop launcher under $(PREFIX).

PREFIX  ?= $(HOME)/.local
BINDIR  ?= $(PREFIX)/bin
APPDIR  ?= $(PREFIX)/share/applications
ICONDIR ?= $(PREFIX)/share/icons/hicolor/512x512/apps
CARGO   ?= cargo

BIN     := suppa-terminal
RELEASE := target/release/$(BIN)

.DEFAULT_GOAL := build

.PHONY: build release run test check fmt install uninstall clean

build:
	$(CARGO) build

release:
	$(CARGO) build --release

run:
	$(CARGO) run

test:
	$(CARGO) test

check:
	$(CARGO) fmt --check
	$(CARGO) check --all-targets

fmt:
	$(CARGO) fmt

install: release
	install -Dm755 $(RELEASE) "$(BINDIR)/$(BIN)"
	install -Dm644 assets/$(BIN).png "$(ICONDIR)/$(BIN).png"
	install -Dm644 $(BIN).desktop "$(APPDIR)/$(BIN).desktop"
	@echo "Installed $(BIN) to $(BINDIR); ensure $(BINDIR) is on your PATH."

uninstall:
	rm -f "$(BINDIR)/$(BIN)"
	rm -f "$(ICONDIR)/$(BIN).png"
	rm -f "$(APPDIR)/$(BIN).desktop"

clean:
	$(CARGO) clean
