#!/usr/bin/env bash
# Re-translate cpp/extracted/_wsproto (REDALERT/_WSPROTO.CPP, 1 live line:
# WinsockInterfaceClass *PacketTransport = 0;).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare__wsproto.py" cpp/extracted/_wsproto
cd cpp/extracted/_wsproto
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/_wsproto", "file": "_wsproto.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","_wsproto.cpp","-o","_wsproto.o"]}]
JSON2
rm -f _wsproto.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o _wsproto.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/_wsproto/_wsproto.raw.rs /tmp/cnc__wsproto.1.rs
python3 tools/patch__wsproto_output.py /tmp/cnc__wsproto.1.rs /tmp/cnc__wsproto.2.rs
mkdir -p rust/cnc__wsproto/src rust/cnc__wsproto/generated
cp /tmp/cnc__wsproto.2.rs rust/cnc__wsproto/src/generated.rs
cp cpp/extracted/_wsproto/_wsproto.raw.rs rust/cnc__wsproto/generated/_wsproto.raw.rs
rm -f cpp/extracted/_wsproto/compile_commands.json cpp/extracted/_wsproto/_wsproto.raw.rs cpp/extracted/_wsproto/_wsproto.o
echo "done"
