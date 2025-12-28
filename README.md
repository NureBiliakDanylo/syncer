# Syncer

A fast command-line tool for synchronizing files and directories.

## Installation

To install `syncer` as a command-line tool, you first need to have the Rust toolchain installed on your system. If you don't have it, you can install it from the official Rust website: [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install).

Once Rust and Cargo are set up, you can install `syncer` by running the following command from the root of this project directory:

```bash
cargo install --path .
```

This command will compile the application in release mode and place the `syncer` executable in your Cargo binary directory (usually `~/.cargo/bin/`). This directory should be in your system's `PATH` environment variable, allowing you to run the command from anywhere.

## Usage

Once installed, you can use the `syncer` command from your terminal.

To get a list of all available commands and options, run:

```bash
syncer --help
```

## Building from Source

If you prefer to compile the project without installing it globally, you can build it directly from the source code.

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/NureBiliakDanylo/syncer.git
    cd syncer
    ```

2.  **Build the project:**
    ```bash
    cargo build --release
    ```

The final executable will be located at `target/release/syncer`.
