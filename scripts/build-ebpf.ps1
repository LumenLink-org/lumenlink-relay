# Build eBPF program for LumenLink XDP relay (Windows/WSL)
# Note: eBPF requires Linux. This script is for WSL environments.

param(
    [string]$OutputDir = "target/bpfel-unknown-none/release"
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RelayDir = Split-Path -Parent $ScriptDir
$BpfDir = Join-Path $RelayDir "bpf"
$OutputPath = Join-Path $RelayDir $OutputDir

Write-Host "Building eBPF program for LumenLink XDP relay..." -ForegroundColor Cyan

# Create output directory
New-Item -ItemType Directory -Force -Path $OutputPath | Out-Null

# Check for clang (in WSL)
$clang = Get-Command clang -ErrorAction SilentlyContinue
if (-not $clang) {
    Write-Host "Error: clang not found. Please install clang 15+ in WSL" -ForegroundColor Red
    exit 1
}

# Find kernel headers (WSL)
$KernelVersion = (wsl uname -r).Trim()
$KernelHeaders = "/usr/src/linux-headers-$KernelVersion"

Write-Host "Using kernel headers: $KernelHeaders" -ForegroundColor Yellow

# Compile eBPF program via WSL
$SourceFile = Join-Path $BpfDir "lumenlink_xdp.c"
$OutputFile = Join-Path $OutputPath "lumenlink_xdp.o"

Write-Host "Compiling eBPF program via WSL..." -ForegroundColor Cyan

$wslPath = wsl wslpath -a $SourceFile
$wslOutput = wsl wslpath -a $OutputFile

wsl bash -c @"
clang -O2 -target bpf \
    -I /usr/src/linux-headers-$KernelVersion/arch/x86/include \
    -I /usr/src/linux-headers-$KernelVersion/include \
    -I /usr/src/linux-headers-$KernelVersion/include/uapi \
    -c $wslPath \
    -o $wslOutput
"@

if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ eBPF program compiled successfully: $OutputFile" -ForegroundColor Green
} else {
    Write-Host "✗ eBPF compilation failed" -ForegroundColor Red
    exit 1
}
