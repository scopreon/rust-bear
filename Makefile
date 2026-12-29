ifeq ($(shell uname -s),Darwin)
LIB_EXT := dylib
else
LIB_EXT := so
endif

export CARGO_TARGET_DIR := $(CURDIR)/target
hook_lib = $(CARGO_TARGET_DIR)/$(1)/librust_bear_lib.$(LIB_EXT)

.PHONY: build release clean

build:
	cargo build -p rust-bear-lib
	BEAR_HOOK_LIB=$(call hook_lib,debug) cargo build -p rust-bear

release:
	cargo build --release -p rust-bear-lib
	BEAR_HOOK_LIB=$(call hook_lib,release) cargo build --release -p rust-bear

clean:
	cargo clean
