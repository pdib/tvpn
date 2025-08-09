# TVPN Server Deployment Tools

This directory contains the deployment artifacts for TVPN server installation on Linux.

## Files

- **`install.sh`** - Main installation script for Linux servers
- **`Cargo.toml`** - Cargo workspace configuration for server-only builds
- **`tvpn-server.service`** - systemd service configuration
- **`README.md`** - This documentation

## Usage

These files are automatically used by the deployment script:

```powershell
.\deploy-server.ps1 -ServerHost "your-server-ip" -ServerUser "root"
```

## Manual Deployment

If you need to deploy manually:

1. Copy these files along with the server source code to your Linux server
2. Run the installation script:
   ```bash
   chmod +x install.sh
   sudo ./install.sh
   ```

## Customization

### Port Configuration
Edit `tvpn-server.service` and change:
```ini
Environment=TVPN_PORT=8080
```

### Log Level
Edit `tvpn-server.service` and change:
```ini
Environment=RUST_LOG=info
```

### Dependencies
Edit `Cargo.toml` to add or modify dependencies for the server build.

### Installation Script
Edit `install.sh` to customize:
- Installation directory (default: `/opt/tvpn`)
- Package manager support
- Build configuration
- Service configuration

## File Structure

When deployed, the server files are organized as:
```
/opt/tvpn/
├── tvpn-server          # Main executable
├── Cargo.toml           # Build configuration (if source build)
├── src/                 # Source code (if source build)
│   ├── server/
│   └── common/
└── tvpn-server.service  # Service template
```

## Service Management

After installation, manage the service with:
```bash
sudo systemctl start tvpn-server     # Start
sudo systemctl stop tvpn-server      # Stop
sudo systemctl restart tvpn-server   # Restart
sudo systemctl status tvpn-server    # Status
sudo journalctl -u tvpn-server -f    # Logs
```
