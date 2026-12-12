#!/usr/bin/env bash
# Re-translate cpp/extracted/wsproto (REDALERT/WSPROTO.CPP,
# WinsockInterfaceClass).
#
# Measured: 156 own live lines, class set ['IPXAddressClass',
# 'WinsockInterfaceClass']. The class is de-virtualized, its
# DynamicVectorClass<WinsockBufferType *> members are the concrete PacketList,
# and the Winsock calls are mapped onto the cnc_wsproto_* stub ABI.
#
#   1. `tools/prepare_wsproto.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, class de-virtualized, stub carried,
#      0 compile errors.
#   2. `tools/patch_wsproto_output.py` re-emits the stripped constructor and
#      destructor, unwraps the extern globals, pins the Win32 option words,
#      frees the Init buffer through the C heap, and appends the shared
#      Winsock stub.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wsproto.py" cpp/extracted/wsproto
find "$root/cpp/extracted/wsproto" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/wsproto
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/wsproto", "file": "wsproto.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","wsproto.cpp","-o","wsproto.o"]}]
JSON2
rm -f wsproto.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wsproto.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wsproto/wsproto.raw.rs /tmp/cnc_wsproto.1.rs
python3 tools/patch_wsproto_output.py /tmp/cnc_wsproto.1.rs /tmp/cnc_wsproto.2.rs
mkdir -p rust/cnc_wsproto/src rust/cnc_wsproto/generated
cp /tmp/cnc_wsproto.2.rs rust/cnc_wsproto/src/generated.rs
cp cpp/extracted/wsproto/wsproto.raw.rs rust/cnc_wsproto/generated/wsproto.raw.rs
rm -f cpp/extracted/wsproto/compile_commands.json cpp/extracted/wsproto/wsproto.raw.rs cpp/extracted/wsproto/wsproto.o
echo "done"
