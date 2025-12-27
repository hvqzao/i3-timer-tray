#!/bin/bash
# Installation script for timer-tray

set -e

echo "Building timer-tray..."
cargo build --release

echo ""
echo "Installation options:"
echo "1) Install to /usr/local/bin (requires sudo)"
echo "2) Install to ~/.local/bin (user only)"
echo "3) Skip installation"
read -p "Choose option [1-3]: " choice

case $choice in
    1)
        echo "Installing to /usr/local/bin..."
        sudo cp target/release/timer-tray /usr/local/bin/
        echo "✓ Installed to /usr/local/bin/timer-tray"
        ;;
    2)
        echo "Installing to ~/.local/bin..."
        mkdir -p ~/.local/bin
        cp target/release/timer-tray ~/.local/bin/
        echo "✓ Installed to ~/.local/bin/timer-tray"
        echo ""
        echo "Make sure ~/.local/bin is in your PATH!"
        echo "Add this to your ~/.bashrc or ~/.zshrc:"
        echo '  export PATH="$HOME/.local/bin:$PATH"'
        ;;
    3)
        echo "Skipping installation."
        echo "Binary is available at: target/release/timer-tray"
        ;;
    *)
        echo "Invalid option. Skipping installation."
        ;;
esac

echo ""
echo "To start timer-tray automatically with i3, add this to ~/.config/i3/config:"
echo "  exec --no-startup-id timer-tray"
echo ""
echo "See README.md for i3status integration instructions."
