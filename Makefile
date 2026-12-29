.ONESHELL:

MIN_MAKE_VERSION := 3.82
ifneq ($(MIN_MAKE_VERSION),$(firstword $(sort $(MAKE_VERSION) $(MIN_MAKE_VERSION))))
  $(error GNU Make $(MIN_MAKE_VERSION) or higher is required (detected: $(MAKE_VERSION)))
endif

export CARGO_TARGET_DIR:=./target

ifeq ($(shell uname -s),Darwin)
LIB_EXT:=dylib
else
LIB_EXT:=so
endif
export BEAR_HOOK_LIB:=$(abspath $(CARGO_TARGET_DIR))/debug/librust_bear_lib.$(LIB_EXT)

build:
	trap 'echo "Cleaning up..."; rm -f Cargo.toml' EXIT
	ln -sf _Cargo1.toml Cargo.toml
	cargo build
	ln -sf _Cargo2.toml Cargo.toml
	cargo build

release:
	trap 'echo "Cleaning up..."; rm -f Cargo.toml' EXIT
	ln -sf _Cargo1.toml Cargo.toml
	cargo build --release
	ln -sf _Cargo2.toml Cargo.toml
	cargo build --release

clean:
	trap 'echo "Cleaning up..."; rm -f Cargo.toml' EXIT
	ln -sf _Cargo1.toml Cargo.toml
	cargo clean
	ln -sf _Cargo2.toml Cargo.toml
	cargo clean
