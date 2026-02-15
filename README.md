# Rust Linux Kernel Module

A simple "Hello World" kernel module written in Rust for learning purposes.

## Prerequisites

Your kernel needs Rust support (Linux 6.1+):

```bash
# Check if your kernel has Rust support
zcat /proc/config.gz | grep RUST
# or
cat /boot/config-$(uname -r) | grep RUST
```

You need:
- `CONFIG_RUST=y`
- Rust toolchain (rustc, bindgen, etc.)

## Current System

```bash
$ uname -r
6.8.0-100-generic  # Your kernel version
```

**Note:** Ubuntu 22.04/24.04 kernels may not have Rust enabled by default. You might need to:
1. Build a custom kernel with Rust support, OR
2. Use a newer kernel that includes Rust

## Install Rust for Kernel Development

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install kernel-specific Rust tools
rustup component add rust-src
cargo install --locked --version $(scripts/min-tool-version.sh bindgen) bindgen-cli
```

## Building

```bash
# Build the module
make

# This creates: hello_rust.ko
```

## Loading the Module

```bash
# Load the module
make install

# Check if it loaded successfully
lsmod | grep hello_rust

# View kernel logs
make logs
```

Expected output in kernel log:
```
[12345.678] hello_rust: Hello from Rust! 🦀
[12345.679] hello_rust: Kernel module loaded successfully
```

## Unloading

```bash
# Unload the module
make uninstall

# Check logs again
make logs
```

Expected output:
```
[12346.123] hello_rust: Goodbye from Rust! Module unloading...
```

## What This Module Does

- **Initialization**: Prints a greeting message when loaded
- **Cleanup**: Prints goodbye message when unloaded
- **Demonstrates**: Basic Rust kernel module structure
  - Module metadata (name, author, license)
  - Init and drop implementations
  - Kernel logging (`pr_info!` macro)

## Next Steps for Learning

1. **Add module parameters**:
   ```rust
   module_param!(name, charp, 0644);
   ```

2. **Create a character device**:
   ```rust
   use kernel::file;
   use kernel::miscdev;
   ```

3. **Proc filesystem entry**:
   ```rust
   use kernel::proc_fs;
   ```

4. **Hardware interaction**:
   ```rust
   use kernel::gpio;
   ```

## Troubleshooting

**Error: "Rust support not enabled"**
- Your kernel doesn't have `CONFIG_RUST=y`
- Need to compile a custom kernel or use a distro with Rust-enabled kernel

**Error: "bindgen not found"**
```bash
cargo install bindgen-cli
```

**Error: "rust-src component not found"**
```bash
rustup component add rust-src
```

## Resources

- [Rust for Linux Documentation](https://rust-for-linux.com/)
- [Kernel Rust Guidelines](https://www.kernel.org/doc/html/latest/rust/index.html)
- [Rust Kernel Module Examples](https://github.com/Rust-for-Linux/linux/tree/rust/samples/rust)

## License

GPL-2.0 (as required for kernel modules)
