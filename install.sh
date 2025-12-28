#!/bin/bash

# This script automates the cloning, building, and installation of the 'syncer' tool.
# It ensures that any failure during the process will stop the script immediately.
set -e

# --- Configuration ---
REPO_URL="https://github.com/NureBiliakDanylo/syncer.git"

# The name of the project directory, derived from the URL.
PROJECT_NAME=$(basename "$REPO_URL" .git)


# --- Execution ---

echo "--- Starting installation for $PROJECT_NAME ---"

# 1. Clean up and Clone
# Remove the project directory if it already exists to ensure a fresh start.
if [ -d "$PROJECT_NAME" ]; then
    echo "--- Found existing directory. Removing for a clean clone. ---"
    rm -rf "$PROJECT_NAME"
fi

echo "--- Cloning repository from $REPO_URL ---"
git clone "$REPO_URL"

# 2. Navigate into the new directory
cd "$PROJECT_NAME"

echo "--- Building and installing with 'cargo install' ---"
# This single command compiles the project in release mode and places the binary
# into the standard Cargo binary path (~/.cargo/bin), which should be in your PATH.
cargo install --path .

# 3. Final Success Message
echo ""
echo "Installation complete!"
echo ""
echo "The 'syncer' command is now installed. You can run it from anywhere in your terminal."
echo "If you get a 'command not found' error, make sure that your Cargo bin directory (~/.cargo/bin) is included in your system's PATH."
