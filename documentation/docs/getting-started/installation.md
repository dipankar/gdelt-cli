# Installation

This guide covers all the ways to install GDELT CLI on your system.

## Requirements

- **Operating Systems**: Linux, macOS, Windows (via WSL)
- **Architecture**: x86_64, aarch64 (ARM64)
- **Optional**: Rust 1.75+ (for building from source)

---

## Quick Install

The fastest way to get started is our install script, which automatically downloads a pre-built binary or compiles from source:

```bash
curl -fsSL https://raw.githubusercontent.com/dipankar/gdelt-cli/main/install.sh | bash
```

The script will:

1. Detect your OS and architecture
2. Download the latest release binary (if available; v0.1.0 ships Linux x86_64 only)
3. Fall back to building from source if no binary exists
4. Install to `~/.local/bin` or `/usr/local/bin`
5. Add to your PATH if needed

### Environment Variables

Customize the installation:

| Variable | Description | Default |
|----------|-------------|---------|
| `GDELT_INSTALL_DIR` | Installation directory | `~/.local/bin` |
| `GDELT_VERSION` | Specific version to install | `latest` |
| `GDELT_NO_MODIFY_PATH` | Skip PATH modification | `0` |

```bash
# Install to a custom directory
GDELT_INSTALL_DIR=/opt/bin curl -fsSL .../install.sh | bash

# Install a specific version
GDELT_VERSION=v0.2.0 curl -fsSL .../install.sh | bash
```

---

## Install with Cargo

If you have Rust installed, use Cargo:

```bash
cargo install --git https://github.com/dipankar/gdelt-cli
```

This builds from the latest commit on the main branch.

### Install from crates.io

The crate is published as `gdelt` (not `gdelt-cli`, which is an unrelated crate):

```bash
cargo install gdelt

# With the MCP server
cargo install gdelt --features mcp
```

!!! note
    The crates.io version may lag behind the main branch.

---

## Build from Source

Clone and build manually for the most control:

```bash
# Clone the repository
git clone https://github.com/dipankar/gdelt-cli
cd gdelt-cli

# Build release binary
cargo build --release

# Binary is at target/release/gdelt
./target/release/gdelt --version

# Optionally install to your PATH
cp target/release/gdelt ~/.local/bin/
```

### Build with MCP Support

MCP server support requires an optional feature:

```bash
cargo build --release --features mcp
```

---

## Verify Installation

After installation, verify it's working:

```bash
# Check version
gdelt --version

# View help
gdelt --help

# Run a test search
gdelt doc search "test" --max-records 1
```

Expected output:

```
gdelt 0.1.0
```

---

## Shell Completions

Generate shell completions for tab-completion support:

=== "Bash"

    ```bash
    # Add to ~/.bashrc
    eval "$(gdelt completions bash)"

    # Or generate a file
    gdelt completions bash > ~/.local/share/bash-completion/completions/gdelt
    ```

=== "Zsh"

    ```bash
    # Add to ~/.zshrc
    eval "$(gdelt completions zsh)"

    # Or generate a file
    gdelt completions zsh > ~/.zfunc/_gdelt
    ```

=== "Fish"

    ```bash
    gdelt completions fish > ~/.config/fish/completions/gdelt.fish
    ```

=== "PowerShell"

    ```powershell
    gdelt completions powershell | Out-String | Invoke-Expression
    ```

---

## Uninstall

To remove GDELT CLI:

```bash
# Run the uninstall script
curl -fsSL https://raw.githubusercontent.com/dipankar/gdelt-cli/main/uninstall.sh | bash
```

Or manually:

```bash
# Remove binary
rm ~/.local/bin/gdelt
# or
rm /usr/local/bin/gdelt

# Optionally remove data (cache, config, database)
rm -rf ~/.local/share/gdelt
rm -rf ~/.cache/gdelt
rm -rf ~/.config/gdelt
```

---

## Troubleshooting

### Binary not found after installation

If `gdelt` command is not found, add the install directory to your PATH:

```bash
# Add to ~/.bashrc or ~/.zshrc
export PATH="$PATH:$HOME/.local/bin"
```

Then restart your shell or run `source ~/.bashrc`.

### Permission denied

If you get permission errors, the binary may not be executable:

```bash
chmod +x ~/.local/bin/gdelt
```

### Build fails with Cargo

Ensure you have Rust 1.75 or later:

```bash
rustup update stable
rustc --version  # Should be 1.75.0 or higher
```

### Missing system dependencies

On some Linux systems, you may need development libraries:

```bash
# Ubuntu/Debian
sudo apt install build-essential pkg-config libssl-dev

# Fedora
sudo dnf install gcc openssl-devel

# Arch
sudo pacman -S base-devel openssl
```

---

## Next Steps

- [Quick Start Guide](quickstart.md) — Your first GDELT queries
- [Configuration](configuration.md) — Customize GDELT CLI behavior
