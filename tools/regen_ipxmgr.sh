#!/usr/bin/env bash
# Re-translate cpp/extracted/ipxmgr (REDALERT/IPXMGR.CPP, IPXManagerClass).
# Closure: ipxmgr.cpp, its ipxmgr.h, and ipxmgrstub.h -- ConnManClass,
# IPXAddressClass, CommBufferClass/ConnectionClass, the reduced
# IPXConnClass/IPXGlobalConnClass, TcpipManagerClass, Session/Special,
# and mono output, all de-virtualised and inline over the stub ABI.
# `ipxmgrstub.cpp` is the C++ harness's second TU (Winsock object and
# variadic Mono_Printf) and is not translated.
#
# `tools/prepare_ipxmgr.py` runs first and asserts the extraction is
# still prepared: umbrella routed at the stub, class de-virtualised,
# bitfields widened, `long` pinned, 0 errors on both TUs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_ipxmgr.py" cpp/extracted/ipxmgr
find "$root/cpp/extracted/ipxmgr" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/ipxmgr
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ipxmgr", "file": "ipxmgr.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","ipxmgr.cpp","-o","ipxmgr.o"]}]
JSON2
rm -f ipxmgr.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ipxmgr.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ipxmgr/ipxmgr.raw.rs /tmp/cnc_ipxmgr.1.rs
if [ -f tools/patch_ipxmgr_output.py ]; then
  python3 tools/patch_ipxmgr_output.py /tmp/cnc_ipxmgr.1.rs /tmp/cnc_ipxmgr.2.rs
  cp /tmp/cnc_ipxmgr.2.rs rust/cnc_ipxmgr/src/generated.rs
else
  cp /tmp/cnc_ipxmgr.1.rs rust/cnc_ipxmgr/src/generated.rs
fi
mkdir -p rust/cnc_ipxmgr/src rust/cnc_ipxmgr/generated
cp cpp/extracted/ipxmgr/ipxmgr.raw.rs rust/cnc_ipxmgr/generated/ipxmgr.raw.rs
rm -f cpp/extracted/ipxmgr/compile_commands.json cpp/extracted/ipxmgr/ipxmgr.raw.rs cpp/extracted/ipxmgr/ipxmgr.o
echo "done"
