#!/usr/bin/env python3
"""Post-cpp2rust assertions for ``_wsproto``.

The unit is one global: ``WinsockInterfaceClass *PacketTransport = 0;``.
The translation must carry the ``PacketTransport_0`` static initialised to
null, the opaque ``WinsockInterfaceClass`` type, and an init-globals that
forces the cell. No rewriting is needed beyond ``normalize_cpp2rust.py``.

Usage: patch__wsproto_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def main():
    if len(sys.argv) != 3:
        print(__doc__); return 2
    text = Path(sys.argv[1]).read_text()
    for pat, what in [(r"PacketTransport_0", "PacketTransport_0 static"),
                      (r"struct WinsockInterfaceClass", "WinsockInterfaceClass type"),
                      (r"null_mut\(\)", "null_mut initialiser"),
                      (r"__cpp2rust_init_globals", "init globals")]:
        if not re.search(pat, text):
            raise SystemExit("patch__wsproto_output: %s missing" % what)
    if text.count("{") != text.count("}"):
        raise SystemExit("patch__wsproto_output: braces unbalanced")
    Path(sys.argv[2]).write_text(text)
    print("patch__wsproto_output: %d bytes written (PacketTransport_0 = null asserted)" % len(text))
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
