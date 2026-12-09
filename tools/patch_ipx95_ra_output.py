#!/usr/bin/env python3
"""Assert and publish the `ipx95` Red Alert copy's translation.

`REDALERT/IPX95.CPP` is the Red Alert twin of the unit the repository already
migrated as ``cnc_ipx95`` (from ``TIBERIANDAWN/IPX95.CPP``). The two are not the
same file, and the constants are the difference: the RA copy carries
``Load_IPX_Dll``/``Unload_IPX_Dll`` and the global ``bool WindowsNT = false;`` on
top of the same seventeen-function shape, and its whole body sits inside
``#ifdef WIN32``, which the shipped build defines (plan todo 1).

Every one of the module's functions is a constant, so the constants *are* the
behaviour. They are asserted here, function by function, before anything is
written -- read off the shipped source, not copied from the TD crate. In
particular the two halves disagree in a way a caller branches on: the ten
``*95`` stubs answer ``0``/``false``, and the five ``IPX_*`` wrappers answer
``-1`` on open and connection, ``0`` on close, broadcast and local target.

Each function is checked for its exact arity and return spelling, so a
translation that changed one constant to another still fails, naming it. This
tool performs no rewrite: the normalised translation is complete, and the
crate's `lib.rs` supplies the safe wrapper and the C ABI.

Usage: patch_ipx95_ra_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# name -> (return type as cpp2rust spells it, param count, shipped value).
# `None` means the function returns nothing.
SHIPPED = {
    # The ten `extern "C"` stubs that stand in for the Win95 IPX API.
    "IPX_Initialise":               ("i32", 0, 0),
    "IPX_Get_Outstanding_Buffer95": ("i32", 1, 0),
    "IPX_Shut_Down95":              ("void", 0, None),
    "IPX_Send_Packet95":            ("i32", 5, 0),
    "IPX_Broadcast_Packet95":       ("i32", 2, 0),
    "IPX_Start_Listening95":        ("i32", 0, 0),
    "IPX_Open_Socket95":            ("i32", 1, 0),
    "IPX_Close_Socket95":           ("void", 1, None),
    "IPX_Get_Connection_Number95":  ("i32", 0, 0),
    "IPX_Get_Local_Target95":       ("i32", 4, 0),
    # The DLL lifetime pair, which only the Red Alert copy defines live.
    "Load_IPX_Dll":                 ("bool", 0, False),
    "Unload_IPX_Dll":               ("void", 0, None),
    # The five `IPX_*` wrappers, whose real IPX calls are commented out.
    "IPX_Open_Socket":              ("i32", 1, -1),
    "IPX_Close_Socket":             ("i32", 1, 0),
    "IPX_Get_Connection_Number":    ("i32", 0, -1),
    "IPX_Broadcast_Packet":         ("i32", 2, 0),
    "IPX_Get_Local_Target":         ("i32", 4, 0),
}

# The global the RA copy defines and the TD twin does not.
GLOBAL = "WindowsNT"
GLOBAL_VALUE = False


def _block(text: str, open_brace: int) -> str:
    """The `{...}` body, brace-matched (the bodies here carry no strings)."""
    depth = 0
    for pos in range(open_brace, len(text)):
        if text[pos] == "{":
            depth += 1
        elif text[pos] == "}":
            depth -= 1
            if depth == 0:
                return text[open_brace + 1:pos]
    raise SystemExit("patch_ipx95_ra_output: an unbalanced function body")


def functions(text: str):
    """name -> (param count, return spelling, body) for every translation."""
    found = {}
    pattern = re.compile(
        r"pub unsafe fn ([A-Za-z_][A-Za-z0-9_]*)_(\d+)\s*\(([^)]*)\)")
    for m in pattern.finditer(text):
        name, number, params = m.group(1), int(m.group(2)), m.group(3)
        brace = text.find("{", m.end())
        if brace < 0:
            raise SystemExit(
                "patch_ipx95_ra_output: `%s` has no body" % name)
        tail = text[m.end():brace].strip()
        ret = tail[2:].strip() if tail.startswith("->") else "void"
        params = params.strip()
        count = len([p for p in params.split(",") if p.strip()])
        if name in found:
            raise SystemExit(
                "patch_ipx95_ra_output: `%s` is defined more than once; the "
                "shipped unit defines each function exactly once" % name)
        found[name] = (count, ret, _block(text, brace))
    return found


def _value(body: str, name: str):
    """The constant a body returns, or raise naming the function."""
    returns = re.findall(r"\breturn\b\s*(.*?);", body, flags=re.S)
    if not returns:
        return None
    if len(returns) != 1:
        raise SystemExit(
            "patch_ipx95_ra_output: `%s` returns more than once -- every "
            "function in this unit answers with one constant" % name)
    expr = returns[0].strip()
    expr = re.sub(r"(_i32|i32)$", "", expr).strip()
    while expr.startswith("(") and expr.endswith(")"):
        expr = expr[1:-1].strip()
        expr = re.sub(r"(_i32|i32)$", "", expr).strip()
    if expr == "false":
        return False
    if expr == "true":
        return True
    try:
        return int(expr, 0)
    except ValueError:
        raise SystemExit(
            "patch_ipx95_ra_output: `%s` returns `%s`, which is not the shipped "
            "constant" % (name, returns[0].strip()))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    found = functions(text)

    missing = [n for n in SHIPPED if n not in found]
    if missing:
        raise SystemExit(
            "patch_ipx95_ra_output: %d of the 17 shipped functions are missing "
            "(%s); the unit is the \"IPX unavailable\" stub path and a missing "
            "one changes what a caller concludes"
            % (len(missing), ", ".join(missing[:4])))

    for name, (want_ret, want_params, want_value) in SHIPPED.items():
        params, ret, body = found[name]
        if params != want_params:
            raise SystemExit(
                "patch_ipx95_ra_output: `%s` takes %d parameters, but the "
                "shipped function takes %d" % (name, params, want_params))
        if ret != want_ret:
            raise SystemExit(
                "patch_ipx95_ra_output: `%s` returns `%s`, but the shipped "
                "function returns `%s`" % (name, ret, want_ret))
        value = _value(body, name)
        if want_value is None:
            if value is not None:
                raise SystemExit(
                    "patch_ipx95_ra_output: `%s` returns %r, but the shipped "
                    "function returns nothing" % (name, value))
            continue
        if value is None:
            raise SystemExit(
                "patch_ipx95_ra_output: `%s` returns nothing, but the shipped "
                "function returns %r" % (name, want_value))
        if value != want_value:
            raise SystemExit(
                "patch_ipx95_ra_output: `%s` returns %r, but the shipped "
                "function returns %r -- every one of these is the module's "
                "whole behaviour" % (name, value, want_value))

    # The global the RA copy defines. cpp2rust lowers a C++ static through a
    # `LazyCell`, and `tools/normalize_cpp2rust.py` turns that into a
    # `OnceLock` pair; what must survive here is the shipped initialiser.
    statics = re.findall(r"pub static %s_(\d+):[^;]+;" % GLOBAL, text)
    if not statics:
        raise SystemExit(
            "patch_ipx95_ra_output: the `%s` global is gone; the Red Alert copy "
            "defines it and the TD twin does not" % GLOBAL)
    for number in statics:
        init = re.search(
            r"fn __static_init_%s_%s\(\).*?\n\}\n" % (GLOBAL, number),
            text, flags=re.S)
        if init is None:
            raise SystemExit(
                "patch_ipx95_ra_output: the `%s` initialiser is gone" % GLOBAL)
        body = init.group(0)
        spelled = "false" if GLOBAL_VALUE is False else "true"
        other = "true" if GLOBAL_VALUE is False else "false"
        if spelled not in body or other in body:
            raise SystemExit(
                "patch_ipx95_ra_output: `%s` is not initialised to %s any more; "
                "the shipped source defines it as `bool WindowsNT = false;`"
                % (GLOBAL, spelled))

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_ipx95_ra_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ipx95_ra_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_ipx95_ra_output: %d bytes written to %s (all 17 functions, "
          "every shipped return value, %s=%s)"
          % (len(text), dest, GLOBAL, "false" if GLOBAL_VALUE is False else "true"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
