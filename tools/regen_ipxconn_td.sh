#!/usr/bin/env bash
# Re-translate cpp/extracted/ipxconn_td (`IPXConnClass` from
# TIBERIANDAWN/IPXCONN.CPP). Closure: ipxconn.cpp, its ipxconn.h, and
# ipxconnstub.h -- `IPXAddressClass`, the flattened `NonSequencedConnClass`
# base, the two `TcpipManagerClass` members, and the IPX runtime, all
# de-virtualised and inline. `ipxconnstub.cpp` is the C++ harness's second TU
# (the `Winsock` object) and is not translated.
#
# `tools/prepare_ipxconn_td.py` runs first and asserts the extraction is still
# prepared: the umbrella and IPX headers routed at the stub, the class
# de-virtualised, `long` pinned to 32 bits, and 0 errors on both TUs.
#
# `tools/patch_ipxconn_td_output.py` is the second post-step and asserts the
# shape: it restores the shipped default `IPXAddressClass` constructor, casts
# the base `Init` receiver, forms the empty `Winsock` static, routes the stub
# calls at the crate's `#[no_mangle]` symbols, and publishes `Send` and
# `Broadcast` for the harness.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ipxconn_td.py" cpp/extracted/ipxconn_td

cd cpp/extracted/ipxconn_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipxconn_td", "file": "ipxconn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","ipxconn.cpp","-o","ipxconn.o"]}]
JSON2
rm -f ipxconn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipxconn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipxconn_td/ipxconn.raw.rs /tmp/cnc_ipxconn_td.1.rs
python3 tools/patch_ipxconn_td_output.py /tmp/cnc_ipxconn_td.1.rs /tmp/cnc_ipxconn_td.2.rs
cp /tmp/cnc_ipxconn_td.2.rs rust/cnc_ipxconn_td/src/generated.rs
cp cpp/extracted/ipxconn_td/ipxconn.raw.rs rust/cnc_ipxconn_td/generated/ipxconn.raw.rs
rm -f cpp/extracted/ipxconn_td/compile_commands.json cpp/extracted/ipxconn_td/ipxconn.raw.rs cpp/extracted/ipxconn_td/ipxconn.o
echo "done"
