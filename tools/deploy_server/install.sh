#!/bin/bash
# TVPN Server Installation Script

set -e

echo "🚀 Installing TVPN Server on Linux"
echo "=================================="

# Check if running as root
if [[ $EUID -ne 0 ]]; then
   echo "❌ This script must be run as root (sudo)"
   exit 1
fi

INSTALL_DIR="/opt/tvpn"
SERVICE_FILE="/etc/systemd/system/tvpn-server.service"
TMP_DIR="/tmp/deploy-tvpn-server"

# Create installation directory
echo "📁 Creating installation directory..."
mkdir -p $INSTALL_DIR
cd $INSTALL_DIR

# Install dependencies if needed
# echo "📦 Installing system dependencies..."
# if command -v apt-get >/dev/null 2>&1; then
#     # Ubuntu/Debian
#     apt-get update
#     apt-get install -y libpcap-dev build-essential pkg-config
    
#     # Install Rust if not present
#     if ! command -v cargo >/dev/null 2>&1; then
#         echo "🦀 Installing Rust..."
#         curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source ~/.cargo/env
#     fi
# elif command -v yum >/dev/null 2>&1; then
#     # RHEL/CentOS/Rocky Linux
#     yum install -y libpcap-devel gcc pkgconfig
    
#     # Install Rust if not present
#     if ! command -v cargo >/dev/null 2>&1; then
#         echo "🦀 Installing Rust..."
#         curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
#         source ~/.cargo/env
#     fi
# elif command -v dnf >/dev/null 2>&1; then
#     # Fedora
#     dnf install -y libpcap-devel gcc pkgconf
    
#     # Install Rust if not present
#     if ! command -v cargo >/dev/null 2>&1; then
#         echo "🦀 Installing Rust..."
#         curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
#         source ~/.cargo/env
#     fi
# elif command -v pacman >/dev/null 2>&1; then
#     # Arch Linux
#     pacman -Sy --noconfirm libpcap gcc pkgconf
# elif command -v apk >/dev/null 2>&1; then
#     # Alpine Linux
#     apk add --no-cache libpcap-dev gcc musl-dev pkgconfig
# else
#     echo "⚠️ Unknown package manager. Please install libpcap development packages manually:"
#     echo "   - libpcap-dev (Ubuntu/Debian)"
#     echo "   - libpcap-devel (RHEL/CentOS/Fedora)"
#     echo "   - libpcap (Arch Linux)"
# fi

# Build server if source provided, or copy binary
# if [ -f "tvpn-server" ]; then
#     echo "✅ Using pre-compiled binary"
#     chmod +x tvpn-server
# else
    echo "🔨 Compiling TVPN server from source..."
    if [ -f "$TMP_DIR/Cargo.toml" ]; then
        pushd $TMP_DIR/
        cargo build --release --bin tvpn-server
        popd
        cp $TMP_DIR/target/release/tvpn-server .
        chmod +x tvpn-server
    else
        echo "❌ No binary or source found!"
        exit 1
    fi
# fi

# Create systemd service from template
echo "⚙️  Creating systemd service..."
if [ -f "$TMP_DIR/tvpn-server.service" ]; then
    cp $TMP_DIR/tvpn-server.service $SERVICE_FILE
else
    echo "❌ Service file template not found!"
    exit 1
fi

# Enable and start service
echo "🚀 Enabling TVPN service..."
systemctl daemon-reload
systemctl enable tvpn-server.service

echo ""
echo "✅ TVPN Server installed successfully!"
echo ""
echo "📋 Management commands:"
echo "   Start:   sudo systemctl start tvpn-server"
echo "   Stop:    sudo systemctl stop tvpn-server" 
echo "   Status:  sudo systemctl status tvpn-server"
echo "   Logs:    sudo journalctl -u tvpn-server -f"
echo ""
echo "🔧 Configuration:"
echo "   Port: 8080 (change in /etc/systemd/system/tvpn-server.service)"
echo "   Location: /opt/tvpn"
echo ""
