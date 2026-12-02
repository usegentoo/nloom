BINARY := nloom
INSTALL_DIR := $(HOME)/.local/bin

.PHONY: all build run list test lint install uninstall clean

all: build

build:
	cargo build --release

run:
	cargo run --release -- $(if $(TYPE),--type $(TYPE),) $(NAME)

list:
	cargo run --release -- --list

test:
	cargo test

lint:
	cargo clippy --all-targets -- -D warnings

install: build
	mkdir -p $(INSTALL_DIR)
	cp target/release/$(BINARY) $(INSTALL_DIR)/$(BINARY)
	chmod +x $(INSTALL_DIR)/$(BINARY)
	@echo "Installed $(BINARY) to $(INSTALL_DIR)/$(BINARY)"

uninstall:
	rm -f $(INSTALL_DIR)/$(BINARY)
	@echo "Removed $(BINARY) from $(INSTALL_DIR)/$(BINARY)"

clean:
	cargo clean
