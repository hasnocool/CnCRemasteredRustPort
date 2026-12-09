#!/usr/bin/env bash
# Re-translate cpp/extracted/ipxaddr (REDALERT/IPXADDR.CPP, IPXAddressClass).
#
# Measured: 136 own live lines, class set ['IPXAddressClass']. The closure is
# IPX.H's address vocabulary (NetNumType, NetNodeType, IPXHeaderType) and the C
# library's memcpy/memset/memcmp; the WINSOCK_IPX branch is compiled out by the
# shipped define set and is kept in the source as the shipped shape.
#
#   1. `tools/prepare_ipxaddr.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, dead branch preserved, class and stub
#      carried, 0 compile errors.
#   2. `tools/patch_ipxaddr_output.py` restores the default constructor
#      (cpp2rust drops it with the DefaultConstructible trait) and rewires
#      `Default` to the shipped broadcast address.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ipxaddr.py" cpp/extracted/ipxaddr

cd cpp/extracted/ipxaddr
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipxaddr", "file": "ipxaddr.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","ipxaddr.cpp","-o","ipxaddr.o"]}]
JSON2
rm -f ipxaddr.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipxaddr.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipxaddr/ipxaddr.raw.rs /tmp/cnc_ipxaddr.1.rs
python3 tools/patch_ipxaddr_output.py /tmp/cnc_ipxaddr.1.rs /tmp/cnc_ipxaddr.2.rs
mkdir -p rust/cnc_ipxaddr/src rust/cnc_ipxaddr/generated
cp /tmp/cnc_ipxaddr.2.rs rust/cnc_ipxaddr/src/generated.rs
cp cpp/extracted/ipxaddr/ipxaddr.raw.rs rust/cnc_ipxaddr/generated/ipxaddr.raw.rs
rm -f cpp/extracted/ipxaddr/compile_commands.json cpp/extracted/ipxaddr/ipxaddr.raw.rs cpp/extracted/ipxaddr/ipxaddr.o
echo "done"
