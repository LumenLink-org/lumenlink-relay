#!/bin/bash
# Build eBPF program for LumenLink XDP relay
# Requires: clang, llvm, Linux kernel headers

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RELAY_DIR="$(dirname "$SCRIPT_DIR")"
BPF_DIR="$RELAY_DIR/bpf"
OUTPUT_DIR="$RELAY_DIR/target/bpfel-unknown-none/release"

echo "Building eBPF program for LumenLink XDP relay..."

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Check for clang
if ! command -v clang &> /dev/null; then
    echo "Error: clang not found. Please install clang 15+"
    exit 1
fi

# Check for LLVM
if ! command -v llc &> /dev/null; then
    echo "Error: llc (LLVM) not found. Please install LLVM"
    exit 1
fi

# Find kernel headers
KERNEL_HEADERS="/usr/src/linux-headers-$(uname -r)"
if [ ! -d "$KERNEL_HEADERS" ]; then
    echo "Warning: Kernel headers not found at $KERNEL_HEADERS"
    echo "Trying alternative locations..."
    KERNEL_HEADERS="/lib/modules/$(uname -r)/build"
    if [ ! -d "$KERNEL_HEADERS" ]; then
        echo "Error: Kernel headers not found. Please install linux-headers-$(uname -r)"
        exit 1
    fi
fi

echo "Using kernel headers: $KERNEL_HEADERS"

# Detect architecture for include paths
ARCH=$(uname -m)
case "$ARCH" in
    x86_64)
        ARCH_INCLUDES="-I $KERNEL_HEADERS/arch/x86/include -I $KERNEL_HEADERS/arch/x86/include/uapi -I $KERNEL_HEADERS/arch/x86/include/generated -I $KERNEL_HEADERS/arch/x86/include/generated/uapi"
        ;;
    aarch64|arm64)
        ARCH_INCLUDES="-I $KERNEL_HEADERS/arch/arm64/include -I $KERNEL_HEADERS/arch/arm64/include/uapi -I $KERNEL_HEADERS/arch/arm64/include/generated -I $KERNEL_HEADERS/arch/arm64/include/generated/uapi"
        ;;
    *)
        echo "Warning: Unsupported arch $ARCH, using generic includes"
        ARCH_INCLUDES=""
        ;;
esac

echo "Building for architecture: $ARCH"

# Compile eBPF program
echo "Compiling eBPF program..."
clang -O2 -target bpf \
    $ARCH_INCLUDES \
    -I "$KERNEL_HEADERS/include" \
    -I "$KERNEL_HEADERS/include/uapi" \
    -I "$KERNEL_HEADERS/include/generated" \
    -I "$KERNEL_HEADERS/include/generated/uapi" \
    -c "$BPF_DIR/lumenlink_xdp.c" \
    -o "$OUTPUT_DIR/lumenlink_xdp.o"

if [ $? -eq 0 ]; then
    echo "✓ eBPF program compiled successfully: $OUTPUT_DIR/lumenlink_xdp.o"
    echo ""
    echo "To use this program:"
    echo "  export EBPF_PROGRAM_PATH=\"$OUTPUT_DIR/lumenlink_xdp.o\""
    echo "  sudo ./target/release/lumenlink-relay"
else
    echo "✗ eBPF compilation failed"
    exit 1
fi
