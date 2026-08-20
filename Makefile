PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin
BIN    := aaa2png
TARGET := target/release/$(BIN)

.PHONY: all build release install uninstall test lint fmt check clean

all: release

build:
	cargo build

release:
	cargo build --release

install: release
	mkdir -p $(BINDIR)
	install -m 755 $(TARGET) $(BINDIR)/$(BIN)

uninstall:
	rm -f $(BINDIR)/$(BIN)

test:
	cargo test

lint:
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt

check: test lint

clean:
	cargo clean