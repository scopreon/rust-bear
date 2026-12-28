export CARGO_TARGET_DIR:=./target

ifeq ($(shell uname -s),Darwin)
LIB_EXT:=dylib
else
LIB_EXT:=so
endif
export BEAR_HOOK_LIB:=$(abspath $(CARGO_TARGET_DIR))/debug/librust_bear_lib.$(LIB_EXT)

build:
	ln -sf Cargo1.toml Cargo.toml
	cargo build
	ln -sf Cargo2.toml Cargo.toml
	cargo build
	rm Cargo.toml

release:
	ln -sf Cargo1.toml Cargo.toml
	cargo build --release
	ln -sf Cargo2.toml Cargo.toml
	cargo build --release
	rm Cargo.toml

clean:
	ln -sf Cargo1.toml Cargo.toml
	cargo clean
	ln -sf Cargo2.toml Cargo.toml
	cargo clean
	rm Cargo.toml
