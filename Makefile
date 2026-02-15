# Rust Kernel Module - Hello World

obj-m := hello_rust.o

KDIR := /lib/modules/$(shell uname -r)/build
PWD := $(shell pwd)

# Rust-specific settings
RUST_FLAGS := --edition=2021

all:
	$(MAKE) -C $(KDIR) M=$(PWD) modules

clean:
	$(MAKE) -C $(KDIR) M=$(PWD) clean

install:
	sudo insmod hello_rust.ko

uninstall:
	sudo rmmod hello_rust

logs:
	sudo dmesg | tail -20

help:
	@echo "Available targets:"
	@echo "  make         - Build the kernel module"
	@echo "  make install - Load the module"
	@echo "  make uninstall - Unload the module"
	@echo "  make logs    - View kernel logs"
	@echo "  make clean   - Clean build artifacts"
