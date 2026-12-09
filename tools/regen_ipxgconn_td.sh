#!/usr/bin/env bash
# Re-translate cpp/extracted/ipxgconn_td (`IPXGlobalConnClass` from
# TIBERIANDAWN/IPXGCONN.CPP). Closure: ipxgconn.cpp, its ipxgconn.h, and the
# base `IPXConnClass` (`ipxconn.cpp`/`ipxconn.h`) -- `IPXAddressClass`, the
# flattened `CommBufferClass`/`ConnectionClass`/`NonSequencedConnClass` chain,
# the two `TcpipManagerClass` members, and the IPX runtime, all de-virtualised
# and inline. `ipxgconnstub.cpp` is the C++ harness's second TU (the `Winsock`
# object) and is not translated.
#
# `tools/prepare_ipxgconn_td.py` runs first and asserts the extraction is still
# prepared: the umbrella and IPX headers routed at the stub, the classes
# de-virtualised, `long` pinned to 32 bits, and 0 errors on all three TUs.
#
# `tools/patch_ipxgconn_td_output.py` is the second post-step and asserts the
# shape: it flattens the three base-class prefixes and chains their
# constructors, restores the shipped default `IPXAddressClass` constructor,
# casts the base `Init` receiver, forms the empty `Winsock` static, routes the
# stub calls at the crate's `#[no_mangle]` symbols, and publishes `Send` and
# `Service_Receive_Queue` for the harness.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ipxgconn_td.py" cpp/extracted/ipxgconn_td

cd cpp/extracted/ipxgconn_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipxgconn_td", "file": "ipxconn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","ipxconn.cpp","-o","ipxconn.o"]},
 {"directory": "$root/cpp/extracted/ipxgconn_td", "file": "ipxgconn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","ipxgconn.cpp","-o","ipxgconn.o"]}]
JSON2
rm -f ipxgconn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipxgconn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipxgconn_td/ipxgconn.raw.rs /tmp/cnc_ipxgconn_td.1.rs
python3 tools/patch_ipxgconn_td_output.py /tmp/cnc_ipxgconn_td.1.rs /tmp/cnc_ipxgconn_td.2.rs
cp /tmp/cnc_ipxgconn_td.2.rs rust/cnc_ipxgconn_td/src/generated.rs
cp cpp/extracted/ipxgconn_td/ipxgconn.raw.rs rust/cnc_ipxgconn_td/generated/ipxgconn.raw.rs
rm -f cpp/extracted/ipxgconn_td/compile_commands.json cpp/extracted/ipxgconn_td/ipxgconn.raw.rs cpp/extracted/ipxgconn_td/ipxconn.o cpp/extracted/ipxgconn_td/ipxgconn.o
echo "done"
