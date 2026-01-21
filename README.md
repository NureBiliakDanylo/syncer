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

### ADB Synchronization

`syncer` supports synchronizing files to and from Android devices via ADB.

**Prerequisites:**
*   `adb` command-line tool must be installed and available in your system's PATH.
*   Your Android device must be connected with USB debugging enabled.

**Syncing to an ADB device (Local to ADB):**

To push files from your local machine to an ADB device, specify the destination path with the `adb:` prefix.

```bash
syncer /path/to/local/source adb:/path/on/device
```

Example:
```bash
syncer ./my-local-files adb:/sdcard/MySyncedFolder
```

**Syncing from an ADB device (ADB to Local):**

To pull files from an ADB device to your local machine, specify the source path with the `adb:` prefix.

```bash
syncer adb:/path/on/device /path/to/local/destination
```

Example:
```bash
syncer adb:/sdcard/DCIM/Camera ./MyPhonePhotos
```

**Specifying a Device:**

If you have multiple ADB devices connected, you must specify the device's serial number using the `--device` flag:

```bash
syncer <source> <destination> --device <serial_number>
```

Example (Local to ADB):
```bash
syncer ./app/build adb:/data/local/tmp/app --device R11111111Z
```

Example (ADB to Local):
```bash
syncer adb:/sdcard/logs ./device-logs --device R11111111Z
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
