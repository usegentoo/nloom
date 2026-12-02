BINARY := nloom
INSTALL_DIR := $(HOME)/.local/bin

.PHONY: all build run list install clean

all: build

build:
	cargo build --release

run:
	cargo run --release -- $(if $(TYPE),--type $(TYPE),) $(NAME)

list:
	cargo run --release -- --list

install: build
	mkdir -p $(INSTALL_DIR)
	cp target/release/$(BINARY) $(INSTALL_DIR)/$(BINARY)
	chmod +x $(INSTALL_DIR)/$(BINARY)
	@echo "Installed $(BINARY) to $(INSTALL_DIR)/$(BINARY)"

clean:
	cargo clean
