# TVPN Testing Guide

This document provides comprehensive testing procedures for TVPN custom UDP tunnel implementation to ensure functionality, security, and performance.

## Test Environment Setup

### Prerequisites

Before running tests, ensure you have:

1. **Functional TVPN installation:**
   - Server compiled and running
   - Client compiled and configured
   - Pre-shared key configured on both client and server
   - Npcap driver installed on Windows client

2. **Testing tools:**
   ```powershell
   # Install testing dependencies on Windows
   winget install Git.Git
   winget install Microsoft.PowerShell
   winget install Wireshark.Wireshark  # For packet analysis
   ```

   ```bash
   # Install testing tools on Linux server
   sudo apt-get update
   sudo apt-get install tcpdump wireshark-common netcat-openbsd
   ```

3. **Network access:**
   - Server with public IP address
   - Windows client with internet connection
   - Access to both environments for testing

### Test Data Preparation

Create test configurations:

```bash
# On server - create test configuration
sudo cp /etc/tvpn/server.toml /etc/tvpn/server-test.toml
sudo sed -i 's/51820/51821/' /etc/tvpn/server-test.toml  # Use different port for testing
```

```powershell
# On client - create test configuration
Copy-Item "C:\TVPN\client.toml" "C:\TVPN\client-test.toml"
# Edit to point to test server port 51821
```

## Unit Tests

### Configuration Tests

#### Test Configuration Loading
```powershell
# Test valid configuration
$result = .\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-config
if ($result -like "*Configuration valid*") {
    Write-Host "✓ Configuration loading successful"
} else {
    Write-Host "✗ Configuration loading failed"
}

# Test invalid configuration
Copy-Item "C:\TVPN\client.toml" "C:\TVPN\invalid.toml"
# Corrupt the file
Add-Content "C:\TVPN\invalid.toml" "invalid_line"
$result = .\target\release\tvpn-client.exe --config C:\TVPN\invalid.toml --test-config
if ($result -like "*Configuration error*") {
    Write-Host "✓ Invalid configuration properly detected"
}
Remove-Item "C:\TVPN\invalid.toml"
```

#### Test Pre-shared Key Validation
```powershell
# Test key format validation
$validKey = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"
$invalidKey = "invalid-key"

# This would be part of the unit tests in the Rust code
# cargo test test_preshared_key_validation
} else {
    Write-Host "✗ Certificate installation failed"
}
```

#### Test Certificate Validation
```powershell
# Test certificate validity check
$certValid = .\target\release\tvpn-client.exe validate-certs
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ Certificate validation passed"
} else {
    Write-Host "✗ Certificate validation failed"
}
```

#### Test Certificate Removal
```powershell
# Test certificate removal
.\target\release\tvpn-client.exe remove-certs --name "test-client"

# Verify removal
$result = .\target\release\tvpn-client.exe list-certs
if ($result -notlike "*test-client*") {
    Write-Host "✓ Certificate removal successful"
} else {
    Write-Host "✗ Certificate removal failed"
}
```

### VPN Configuration Tests

#### Test VPN Profile Creation
```powershell
# Test VPN profile configuration
.\target\release\tvpn-client.exe configure --server-ip TEST_SERVER_IP --connection-name "TVPN-Test"

# Verify VPN profile exists
$vpnProfiles = Get-VpnConnection
if ($vpnProfiles.Name -contains "TVPN-Test") {
    Write-Host "✓ VPN profile creation successful"
} else {
    Write-Host "✗ VPN profile creation failed"
}
```

#### Test VPN Profile Removal
```powershell
# Test VPN profile removal
.\target\release\tvpn-client.exe remove-connection --name "TVPN-Test"

# Verify removal
$vpnProfiles = Get-VpnConnection
if ($vpnProfiles.Name -notcontains "TVPN-Test") {
    Write-Host "✓ VPN profile removal successful"
} else {
    Write-Host "✗ VPN profile removal failed"
}
```

## Integration Tests

### Connection Tests

#### Basic Connection Test
```powershell
function Test-VPNConnection {
    param(
        [string]$ConnectionName = "TVPN",
        [string]$ServerIP
    )
    
    Write-Host "Testing VPN connection to $ServerIP..."
    
    # Get baseline IP
    $originalIP = (Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing).Content.Trim()
    Write-Host "Original IP: $originalIP"
    
    # Connect to VPN
    .\target\release\tvpn-client.exe connect --connection $ConnectionName
    Start-Sleep 10
    
    # Check connection status
    $status = .\target\release\tvpn-client.exe status
    if ($status -like "*Connected*") {
        Write-Host "✓ VPN connection established"
        
        # Check IP change
        $vpnIP = (Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing).Content.Trim()
        Write-Host "VPN IP: $vpnIP"
        
        if ($vpnIP -eq $ServerIP) {
            Write-Host "✓ IP address correctly changed to server IP"
            $result = $true
        } else {
            Write-Host "✗ IP address did not change to server IP"
            $result = $false
        }
    } else {
        Write-Host "✗ VPN connection failed"
        $result = $false
    }
    
    # Disconnect
    .\target\release\tvpn-client.exe disconnect
    Start-Sleep 5
    
    # Verify disconnection
    $finalIP = (Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing).Content.Trim()
    if ($finalIP -eq $originalIP) {
        Write-Host "✓ Successfully disconnected from VPN"
    } else {
        Write-Host "✗ Failed to disconnect from VPN properly"
        $result = $false
    }
    
    return $result
}

# Run the test
$connectionTest = Test-VPNConnection -ServerIP "YOUR_SERVER_IP"
```

#### Reconnection Test
```powershell
function Test-VPNReconnection {
    Write-Host "Testing VPN reconnection..."
    
    # Connect
    .\target\release\tvpn-client.exe connect
    Start-Sleep 10
    
    # Simulate network interruption
    Write-Host "Simulating network interruption..."
    netsh interface set interface "Wi-Fi" admin=disable
    Start-Sleep 5
    netsh interface set interface "Wi-Fi" admin=enable
    Start-Sleep 20
    
    # Check if VPN reconnected
    $status = .\target\release\tvpn-client.exe status
    if ($status -like "*Connected*") {
        Write-Host "✓ VPN successfully reconnected"
        return $true
    } else {
        Write-Host "✗ VPN failed to reconnect"
        return $false
    }
}
```

### Traffic Routing Tests

#### DNS Leak Test
```powershell
function Test-DNSLeak {
    Write-Host "Testing DNS leak protection..."
    
    # Connect to VPN
    .\target\release\tvpn-client.exe connect
    Start-Sleep 10
    
    # Test DNS resolution
    $dnsResult = nslookup google.com
    $dnsServers = $dnsResult | Select-String "Server:"
    
    Write-Host "DNS servers in use:"
    $dnsServers | ForEach-Object { Write-Host $_.Line }
    
    # Check if using VPN DNS servers
    if ($dnsServers -like "*1.1.1.1*" -or $dnsServers -like "*8.8.8.8*") {
        Write-Host "✓ Using VPN DNS servers"
        $result = $true
    } else {
        Write-Host "✗ DNS leak detected - using local DNS servers"
        $result = $false
    }
    
    .\target\release\tvpn-client.exe disconnect
    return $result
}
```

#### Route Table Test
```powershell
function Test-RouteTable {
    Write-Host "Testing route table configuration..."
    
    # Get routes before VPN
    $routesBefore = route print | findstr "0.0.0.0"
    Write-Host "Routes before VPN:"
    $routesBefore
    
    # Connect to VPN
    .\target\release\tvpn-client.exe connect
    Start-Sleep 10
    
    # Get routes after VPN
    $routesAfter = route print | findstr "0.0.0.0"
    Write-Host "Routes after VPN:"
    $routesAfter
    
    # Check if default route goes through VPN
    if ($routesAfter -like "*10.8.0.1*") {
        Write-Host "✓ Default route correctly configured through VPN"
        $result = $true
    } else {
        Write-Host "✗ Default route not configured properly"
        $result = $false
    }
    
    .\target\release\tvpn-client.exe disconnect
    return $result
}
```

## Security Tests

### Encryption Tests

#### Certificate Validation Test
```powershell
function Test-CertificateValidation {
    Write-Host "Testing certificate validation..."
    
    # Test with valid certificate
    $validTest = .\target\release\tvpn-client.exe validate-certs
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ Valid certificate correctly accepted"
    } else {
        Write-Host "✗ Valid certificate incorrectly rejected"
        return $false
    }
    
    # Test with expired certificate (if available)
    # This would require a pre-generated expired certificate
    
    return $true
}
```

#### Traffic Encryption Test
```powershell
function Test-TrafficEncryption {
    Write-Host "Testing traffic encryption..."
    
    # This test requires Wireshark or similar packet capture
    # Start packet capture on VPN interface
    
    # Connect to VPN
    .\target\release\tvpn-client.exe connect
    Start-Sleep 10
    
    # Generate test traffic
    Invoke-WebRequest -Uri "http://httpbin.org/get" -UseBasicParsing
    
    # Stop packet capture and analyze
    # Look for ESP (protocol 50) packets or UDP 4500 encrypted packets
    
    Write-Host "✓ Manual verification required - check packet capture for encrypted traffic"
    
    .\target\release\tvpn-client.exe disconnect
    return $true
}
```

### Authentication Tests

#### Invalid Certificate Test
```bash
# On server - create invalid certificate
openssl req -new -x509 -key /etc/tvpn/certs/ca.key -out /tmp/fake-ca.crt -days 1 -subj "/CN=Fake CA"
openssl req -new -key /etc/tvpn/certs/client.key -out /tmp/fake-client.csr -subj "/CN=fake.client"
openssl x509 -req -in /tmp/fake-client.csr -CA /tmp/fake-ca.crt -CAkey /etc/tvpn/certs/ca.key -out /tmp/fake-client.crt -days 1
```

```powershell
# Test connection with invalid certificate
# This should fail authentication
Write-Host "Testing authentication with invalid certificate..."
# Install fake certificate and attempt connection
# Connection should fail with authentication error
```

## Performance Tests

### Speed Test
```powershell
function Test-VPNSpeed {
    Write-Host "Testing VPN performance..."
    
    # Function to measure download speed
    function Measure-DownloadSpeed {
        param([string]$TestFile = "http://speedtest.ftp.otenet.gr/files/test100k.db")
        
        $start = Get-Date
        Invoke-WebRequest -Uri $TestFile -OutFile "speedtest.tmp" -UseBasicParsing
        $end = Get-Date
        $duration = ($end - $start).TotalSeconds
        $fileSize = (Get-Item "speedtest.tmp").Length
        Remove-Item "speedtest.tmp" -ErrorAction SilentlyContinue
        
        return $fileSize / $duration / 1024 / 1024  # MB/s
    }
    
    # Test without VPN
    Write-Host "Testing speed without VPN..."
    $speedWithoutVPN = Measure-DownloadSpeed
    Write-Host "Speed without VPN: $([math]::Round($speedWithoutVPN, 2)) MB/s"
    
    # Test with VPN
    .\target\release\tvpn-client.exe connect
    Start-Sleep 10
    
    Write-Host "Testing speed with VPN..."
    $speedWithVPN = Measure-DownloadSpeed
    Write-Host "Speed with VPN: $([math]::Round($speedWithVPN, 2)) MB/s"
    
    # Calculate overhead
    $overhead = (1 - ($speedWithVPN / $speedWithoutVPN)) * 100
    Write-Host "Speed reduction: $([math]::Round($overhead, 1))%"
    
    if ($overhead -lt 50) {
        Write-Host "✓ Performance acceptable"
        $result = $true
    } else {
        Write-Host "✗ Performance degradation too high"
        $result = $false
    }
    
    .\target\release\tvpn-client.exe disconnect
    return $result
}
```

### Latency Test
```powershell
function Test-VPNLatency {
    Write-Host "Testing VPN latency..."
    
    # Test latency without VPN
    $latencyWithoutVPN = (Test-NetConnection -ComputerName "8.8.8.8" -InformationLevel Quiet).PingReplyDetails.RoundtripTime
    Write-Host "Latency without VPN: $latencyWithoutVPN ms"
    
    # Test with VPN
    .\target\release\tvpn-client.exe connect
    Start-Sleep 10
    
    $latencyWithVPN = (Test-NetConnection -ComputerName "8.8.8.8" -InformationLevel Quiet).PingReplyDetails.RoundtripTime
    Write-Host "Latency with VPN: $latencyWithVPN ms"
    
    $latencyIncrease = $latencyWithVPN - $latencyWithoutVPN
    Write-Host "Latency increase: $latencyIncrease ms"
    
    if ($latencyIncrease -lt 100) {
        Write-Host "✓ Latency increase acceptable"
        $result = $true
    } else {
        Write-Host "✗ Latency increase too high"
        $result = $false
    }
    
    .\target\release\tvpn-client.exe disconnect
    return $result
}
```

## Stress Tests

### Multiple Connection Test
```powershell
function Test-MultipleConnections {
    Write-Host "Testing multiple rapid connections..."
    
    $successCount = 0
    $totalTests = 10
    
    for ($i = 1; $i -le $totalTests; $i++) {
        Write-Host "Connection test $i of $totalTests"
        
        # Connect
        .\target\release\tvpn-client.exe connect
        Start-Sleep 5
        
        # Check status
        $status = .\target\release\tvpn-client.exe status
        if ($status -like "*Connected*") {
            $successCount++
        }
        
        # Disconnect
        .\target\release\tvpn-client.exe disconnect
        Start-Sleep 3
    }
    
    $successRate = ($successCount / $totalTests) * 100
    Write-Host "Connection success rate: $successRate%"
    
    if ($successRate -ge 90) {
        Write-Host "✓ Multiple connection test passed"
        return $true
    } else {
        Write-Host "✗ Multiple connection test failed"
        return $false
    }
}
```

### Long Duration Test
```powershell
function Test-LongDuration {
    param([int]$DurationMinutes = 60)
    
    Write-Host "Testing long duration connection ($DurationMinutes minutes)..."
    
    # Connect
    .\target\release\tvpn-client.exe connect
    Start-Sleep 10
    
    $startTime = Get-Date
    $endTime = $startTime.AddMinutes($DurationMinutes)
    $disconnections = 0
    
    while ((Get-Date) -lt $endTime) {
        # Check connection every 5 minutes
        Start-Sleep 300
        
        $status = .\target\release\tvpn-client.exe status
        if ($status -notlike "*Connected*") {
            $disconnections++
            Write-Host "Disconnection detected at $(Get-Date)"
            
            # Attempt reconnection
            .\target\release\tvpn-client.exe connect
            Start-Sleep 10
        }
    }
    
    .\target\release\tvpn-client.exe disconnect
    
    Write-Host "Test completed. Disconnections: $disconnections"
    
    if ($disconnections -le 2) {
        Write-Host "✓ Long duration test passed"
        return $true
    } else {
        Write-Host "✗ Long duration test failed - too many disconnections"
        return $false
    }
}
```

## Automated Test Suite

### Complete Test Runner
```powershell
function Start-TVPNTestSuite {
    param(
        [string]$ServerIP,
        [switch]$FullSuite,
        [switch]$SkipPerformance
    )
    
    Write-Host "=== TVPN Test Suite ===" -ForegroundColor Green
    Write-Host "Starting automated tests..."
    
    $testResults = @{}
    
    # Basic functionality tests
    Write-Host "`n--- Basic Functionality Tests ---" -ForegroundColor Yellow
    $testResults["Connection"] = Test-VPNConnection -ServerIP $ServerIP
    $testResults["DNS"] = Test-DNSLeak
    $testResults["Routing"] = Test-RouteTable
    
    # Security tests
    Write-Host "`n--- Security Tests ---" -ForegroundColor Yellow
    $testResults["Certificates"] = Test-CertificateValidation
    $testResults["Encryption"] = Test-TrafficEncryption
    
    # Performance tests (optional)
    if (-not $SkipPerformance) {
        Write-Host "`n--- Performance Tests ---" -ForegroundColor Yellow
        $testResults["Speed"] = Test-VPNSpeed
        $testResults["Latency"] = Test-VPNLatency
    }
    
    # Stress tests (only in full suite)
    if ($FullSuite) {
        Write-Host "`n--- Stress Tests ---" -ForegroundColor Yellow
        $testResults["MultipleConnections"] = Test-MultipleConnections
        # Long duration test commented out for regular testing
        # $testResults["LongDuration"] = Test-LongDuration -DurationMinutes 30
    }
    
    # Generate report
    Write-Host "`n=== Test Results Summary ===" -ForegroundColor Green
    $passedTests = 0
    $totalTests = $testResults.Count
    
    foreach ($test in $testResults.GetEnumerator()) {
        $status = if ($test.Value) { "PASS" } else { "FAIL" }
        $color = if ($test.Value) { "Green" } else { "Red" }
        Write-Host "$($test.Name): $status" -ForegroundColor $color
        
        if ($test.Value) { $passedTests++ }
    }
    
    $successRate = ($passedTests / $totalTests) * 100
    Write-Host "`nOverall Success Rate: $successRate% ($passedTests/$totalTests)" -ForegroundColor Cyan
    
    # Save results to file
    $testResults | ConvertTo-Json | Out-File "tvpn-test-results-$(Get-Date -Format 'yyyyMMdd-HHmmss').json"
    
    return $testResults
}

# Run the test suite
# Start-TVPNTestSuite -ServerIP "YOUR_SERVER_IP"
```

## Continuous Integration Testing

### GitHub Actions Workflow Example
```yaml
# .github/workflows/test.yml
name: TVPN Tests

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  test:
    runs-on: windows-latest
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
        
    - name: Build TVPN Client
      run: cargo build --release --bin tvpn-client
      
    - name: Run Unit Tests
      run: |
        # Run Rust unit tests
        cargo test
        
    - name: Run Integration Tests
      run: |
        # Run PowerShell integration tests
        powershell -File tests/integration-tests.ps1
      env:
        TEST_SERVER_IP: ${{ secrets.TEST_SERVER_IP }}
```

## Manual Testing Procedures

### Pre-Release Testing Checklist

#### Installation Testing
- [ ] Fresh Windows 10 installation
- [ ] Fresh Windows 11 installation
- [ ] Installation with existing VPN software
- [ ] Installation without admin privileges (should fail gracefully)
- [ ] Installation with antivirus software enabled

#### Functionality Testing
- [ ] Certificate installation
- [ ] VPN profile creation
- [ ] Connection establishment
- [ ] Traffic routing verification
- [ ] DNS leak testing
- [ ] Disconnection and cleanup
- [ ] Reconnection testing

#### Security Testing
- [ ] Certificate validation
- [ ] Encryption verification
- [ ] Authentication testing
- [ ] Kill switch functionality
- [ ] DNS leak protection

#### Performance Testing
- [ ] Speed testing on different connections
- [ ] Latency measurement
- [ ] Multiple connection testing
- [ ] Long duration stability

#### Environment Testing
- [ ] Home network testing
- [ ] Public Wi-Fi testing
- [ ] Corporate network testing (where allowed)
- [ ] Mobile hotspot testing
- [ ] Different ISP testing

### Test Documentation Template

```markdown
# Test Report: TVPN v1.0

**Date:** 2025-07-13
**Tester:** [Name]
**Environment:** Windows 11, Home Network
**Server:** DigitalOcean VPS, Ubuntu 22.04

## Test Results

### Functionality Tests
- [x] Installation: Success
- [x] Certificate Management: Success
- [x] Connection: Success
- [x] Traffic Routing: Success
- [x] DNS: Success

### Performance Tests
- Speed without VPN: 95 Mbps
- Speed with VPN: 78 Mbps
- Speed reduction: 18%
- Latency increase: 45ms

### Issues Found
1. **Minor:** Initial connection takes 15 seconds (expected: <10s)
2. **None:** No critical issues found

### Recommendations
- Optimize connection establishment time
- Add progress indicator for connection process

**Overall Status:** PASS
```

This testing guide provides comprehensive procedures to ensure TVPN functionality, security, and performance. Regular testing helps maintain reliability and catch issues early in the development process.
