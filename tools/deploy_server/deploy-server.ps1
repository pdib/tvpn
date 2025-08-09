#!/usr/bin/env pwsh
# TVPN Linux Server Deployment Script
# 
# This script handles cross-compilation and deployment to your Linux server

param(
    [Parameter(Mandatory = $true)]
    [string]$ServerHost,
    
    [Parameter(Mandatory = $false)]
    [string]$ServerUser = "root",
    
    [Parameter(Mandatory = $false)]
    [int]$ServerPort = 22,
    
    [Parameter(Mandatory = $false)]
    [switch]$InstallDeps,
    
    [Parameter(Mandatory = $false)]
    [switch]$JustBuild,
    
    [Parameter(Mandatory = $false)]
    [switch]$RestartOnly,
    
    [Parameter(Mandatory = $false)]
    [switch]$Help,

    # Build using Windows instead of WSL (ie. cross-compile on Windows for Linux)
    [Parameter(Mandatory = $false)]
    [switch]$NoWSL,

    # Optional specific WSL distro (default if not provided)
    [Parameter(Mandatory = $false)]
    [string]$WSLDistro,
    
    # Force full source deployment instead of binary-only
    [Parameter(Mandatory = $false)]
    [switch]$FullDeploy
)

Write-Host "🚀 TVPN Linux Server Deployment" -ForegroundColor Green
Write-Host "================================" -ForegroundColor Green

# Show help for speed optimization flags
if ($Help) {
    Write-Host ""
    Write-Host "Options:" -ForegroundColor Yellow
    Write-Host "  -JustBuild        Build binary locally, don't deploy" -ForegroundColor Gray
    Write-Host "  -RestartOnly      Just restart the service on server" -ForegroundColor Gray
    Write-Host "  -FullDeploy       Upload source code for server compilation" -ForegroundColor Gray
    Write-Host "  -NoWSL            Disable WSL build (use Windows cross-compile)" -ForegroundColor Gray
    Write-Host "  -WSLDistro <n>    Optional WSL distro name (e.g. Ubuntu-22.04)" -ForegroundColor Gray
    Write-Host ""
    Write-Host "Usage Examples:" -ForegroundColor Green
    Write-Host "  Default (WSL build + binary deploy): .\deploy-server.ps1 -ServerHost 1.2.3.4" -ForegroundColor Gray
    Write-Host "  Just restart service:                .\deploy-server.ps1 -ServerHost 1.2.3.4 -RestartOnly" -ForegroundColor Gray
    Write-Host "  Full source deployment:              .\deploy-server.ps1 -ServerHost 1.2.3.4 -FullDeploy" -ForegroundColor Gray
    Write-Host ""
    exit 0
}

# Colors for better output
$Success = "Green"
$Info = "Cyan" 
$Warning = "Yellow"
$ErrorColor = "Red"

function Write-Step {
    param([string]$Message)
    Write-Host "📋 $Message" -ForegroundColor $Info
}

function Write-Success {
    param([string]$Message)
    Write-Host "✅ $Message" -ForegroundColor $Success
}

function Write-Warning {
    param([string]$Message)
    Write-Host "⚠️  $Message" -ForegroundColor $Warning
}

function Write-Error {
    param([string]$Message)
    Write-Host "❌ $Message" -ForegroundColor $ErrorColor
}

function Write-UnixFile {
    param([string]$Path, [string]$Content)
    # Write file with Unix line endings (LF only)
    $Content = $Content -replace "`r`n", "`n"
    [System.IO.File]::WriteAllText($Path, $Content, [System.Text.Encoding]::ASCII)
}

# Resolve repo root (two levels up from this script)
$ScriptDir = if ($PSScriptRoot) { $PSScriptRoot } else { Split-Path -Parent $MyInvocation.MyCommand.Path }
$RepoRoot = Resolve-Path (Join-Path $ScriptDir "..\..")

Set-Location $RepoRoot.Path

function Get-WSLPath {
    param([string]$WindowsPath)
    $escaped = $WindowsPath.Replace('"', '\"')
    if ($WSLDistro) {   
        $out = & wsl.exe -d $WSLDistro -- bash -lc "wslpath -a -u \"$escaped\"" 2>$null
    }
    else {
        $out = & wsl.exe -- bash -lc "wslpath -a -u $escaped" 2>$null
    }
    return ($out | Out-String).Trim()
}

function Invoke-WSL {
    param([string]$Command)
    if ($WSLDistro) {
        & wsl.exe -d $WSLDistro -- bash -lc $Command
    }
    else {
        & wsl.exe -- bash -lc $Command
    }
    return $LASTEXITCODE
}

# RestartOnly mode - just restart the service (fastest option)
if ($RestartOnly) {
    Write-Step "Restarting TVPN service on server..."
    
    try {
        ssh -p $ServerPort "${ServerUser}@${ServerHost}" "sudo systemctl restart tvpn-server"
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Failed to restart service"
            exit 1
        }
        
        Write-Success "Service restarted successfully!"
        Write-Host "📋 Check status: ssh $ServerUser@$ServerHost 'sudo systemctl status tvpn-server'" -ForegroundColor $Info
        Write-Host "📋 View logs: ssh $ServerUser@$ServerHost 'sudo journalctl -u tvpn-server -f'" -ForegroundColor $Info
        exit 0
    }
    catch {
        Write-Error "Failed to restart service: $_"
        exit 1
    }
}

function Convert-ToUnixLineEndings {
    param([string]$FilePath)
    if (Test-Path $FilePath) {
        $content = Get-Content $FilePath -Raw
        $content = $content -replace "`r`n", "`n"  
        [System.IO.File]::WriteAllText($FilePath, $content, [System.Text.Encoding]::ASCII)
    }
}

# Step 1: Environment checks
if (-not $NoWSL) {
    Write-Step "Using WSL for native Linux build"
    if (-not (Get-Command wsl.exe -ErrorAction SilentlyContinue)) {
        Write-Error "WSL is not available on this system. Install WSL."
        exit 1
    }
}
else {
    Write-Error "Cross-Compiling is not supported."
    exit 1
}

# Step 3: Build the server
Write-Step "Building TVPN server..."

if (-not $NoWSL) {
    $repoWSL = Get-WSLPath $RepoRoot.Path
    $cmd = "cd '$repoWSL' && cargo build --release --bin tvpn-server"
    $code = Invoke-WSL $cmd
    if ($code -ne 0) {
        Write-Error "WSL build failed ($code)"
        exit 1
    }
    # Linux binary produced under Windows-visible target folder
    $BinaryPath = "target/release/tvpn-server"
}

if ($JustBuild) {
    Write-Success "Build completed successfully!"
    Write-Host "Binary location: $BinaryPath" -ForegroundColor $Info
    exit 0
}

# QuickDeploy mode - just upload binary and restart (fast for code changes)
if ($QuickDeploy) {
    if (-not (Test-Path $BinaryPath)) {
        Write-Error "Binary not found at $BinaryPath. Build first."
        exit 1
    }
    
    Write-Step "Quick deploy: uploading binary and restarting service..."
    
    try {
        # Stop service first
        Write-Host "📋 Stopping service..." -ForegroundColor $Info
        ssh -p $ServerPort "${ServerUser}@${ServerHost}" "sudo systemctl stop tvpn-server" 2>$null
        
        # Upload just the binary
        Write-Host "📤 Uploading binary..." -ForegroundColor $Info
        scp -P $ServerPort "$BinaryPath" "${ServerUser}@${ServerHost}:/opt/tvpn/tvpn-server"
        
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Failed to upload binary"
            exit 1
        }
        
        # Make executable and restart
        Write-Host "🔧 Restarting service..." -ForegroundColor $Info
        ssh -p $ServerPort "${ServerUser}@${ServerHost}" "sudo chmod +x /opt/tvpn/tvpn-server && sudo systemctl start tvpn-server"
        
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Failed to restart service"
            exit 1
        }
        
        Write-Success "Quick deploy completed!"
        Write-Host "📋 Check status: ssh $ServerUser@$ServerHost 'sudo systemctl status tvpn-server'" -ForegroundColor $Info
        Write-Host "📋 View logs: ssh $ServerUser@$ServerHost 'sudo journalctl -u tvpn-server -f'" -ForegroundColor $Info
        exit 0
        
    }
    catch {
        Write-Error "Quick deploy failed: $_"
        exit 1
    }
}

# Step 4: Deploy to server
Write-Step "Deploying to Linux server: $ServerUser@$ServerHost"

try {
    if ($FullDeploy) {
        # Create deployment package for source compilation
        Write-Step "Creating deployment package for source compilation..."
        $DeployDir = "deploy-tvpn-server"

        if (Test-Path $DeployDir) {
            Remove-Item -Recurse -Force $DeployDir
        }
        New-Item -ItemType Directory -Path $DeployDir | Out-Null

        # Check if deployment templates exist
        if (-not (Test-Path "tools\deploy_server")) {
            Write-Error "Deployment templates not found in tools\deploy_server"
            exit 1
        }

        # Copy deployment files and source code
        Copy-Item "tools\deploy_server\install.sh" "$DeployDir\install.sh"
        Copy-Item "tools\deploy_server\Cargo.toml" "$DeployDir\Cargo.toml"
        Copy-Item "tools\deploy_server\tvpn-server.service" "$DeployDir\tvpn-server.service"
        Copy-Item "tools\deploy_server\README.md" "$DeployDir\README.md"
        
        New-Item -ItemType Directory -Path "$DeployDir/src" | Out-Null
        New-Item -ItemType Directory -Path "$DeployDir/src/server" | Out-Null  
        New-Item -ItemType Directory -Path "$DeployDir/src/common" | Out-Null
        
        Copy-Item "src/server/*" "$DeployDir/src/server/" -Recurse
        Copy-Item "src/common/*" "$DeployDir/src/common/" -Recurse

        # Convert files to Unix line endings
        Get-ChildItem "$DeployDir" -Recurse -Include "*.rs", "*.toml", "*.sh", "*.service", "*.md" | ForEach-Object {
            Convert-ToUnixLineEndings -FilePath $_.FullName
        }

        # Upload full deployment package
        Write-Host "📤 Uploading full deployment package..." -ForegroundColor $Info
        scp -r -P $ServerPort "deploy-tvpn-server" "${ServerUser}@${ServerHost}:/tmp/"
        
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Failed to upload files"    
            exit 1
        }
        
        Write-Host "🔧 Running full installation..." -ForegroundColor $Info
        $remoteCommand = "cd /tmp/deploy-tvpn-server && chmod +x install.sh && sudo ./install.sh"
        ssh -p $ServerPort "${ServerUser}@${ServerHost}" $remoteCommand
    }
    else {
        # Default: Binary-only deployment (fast)
        if (-not (Test-Path $BinaryPath)) {
            Write-Error "Binary not found at $BinaryPath. Something went wrong with the build."
            exit 1
        }
        
        Write-Host "📤 Uploading binary only..." -ForegroundColor $Info
        
        # Stop service, upload binary directly, make executable, and restart
        ssh -p $ServerPort "${ServerUser}@${ServerHost}" "sudo systemctl stop tvpn-server" 2>$null
        scp -P $ServerPort "$BinaryPath" "${ServerUser}@${ServerHost}:/tmp/tvpn-server.new"
        
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Failed to upload binary"
            exit 1
        }
        
        Write-Host "🔧 Installing binary and restarting service..." -ForegroundColor $Info
        $remoteCommand = "sudo mv /tmp/tvpn-server.new /opt/tvpn/tvpn-server && sudo chmod +x /opt/tvpn/tvpn-server && sudo systemctl start tvpn-server"
        ssh -p $ServerPort "${ServerUser}@${ServerHost}" $remoteCommand
    }
    
    if ($LASTEXITCODE -ne 0) {
        Write-Error "Deployment failed"
        exit 1
    }
    
    Write-Success "TVPN server deployed successfully!"
    Write-Host ""
    Write-Host "📋 Next steps:" -ForegroundColor $Info
    Write-Host "   Check status: ssh $ServerUser@$ServerHost 'sudo systemctl status tvpn-server'" -ForegroundColor Gray
    Write-Host "   View logs:    ssh $ServerUser@$ServerHost 'sudo journalctl -u tvpn-server -f'" -ForegroundColor Gray
    Write-Host ""
    Write-Host "🌐 Server will be available on port 8080" -ForegroundColor $Success
    
}
catch {
    Write-Error "Deployment failed: $_"
    exit 1
}
