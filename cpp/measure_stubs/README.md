# measure_stubs — the measurement protocol's stub headers

Empty stand-ins for the headers the vendor tree `#include`s but does not ship,
plus one deliberate shadow. They serve `tools/measure_units.py` (GAP-9, plan
todo 2), which passes this directory **first** on the include path:

    clang++ -x c++ -std=gnu++14 -E <defines> -UBIG_ENDIAN -P
            -I. -isystem win32lib -isystem <repo>/cpp/win32shim
            -I<repo>/cpp/measure_stubs <unit>

They are measurement scaffolding only: they make the preprocessor able to see
every unit, they declare nothing, and they are not part of any build.

## The 14 absent headers (derived by iterating clang, not trusted from a number)

The set was derived by running the protocol over all 629 REDALERT + 411
TIBERIANDAWN shadow-tree units and stubbing each `file not found` error until
the sweep converged (3 rounds: 7 + 5 + 2). Each is a genuinely-absent
Windows/DOS/SDK header:

| stub header | demanded by (e.g.) | why it is absent |
|---|---|---|
| `conio.h` | DOS/Win32 console I/O (`_kbhit`, `getch`) | Borland/DOS header; MSVC ships one, this tree never did |
| `mgenord.h` | `REDALERT/MGENORD` (modem generic order) | Westwood's own header for a vendor-library module (`mplib` cluster), not shipped |
| `mplib.h` | `MPLIB` multiplayer library | Westwood vendor library header, not shipped |
| `mplpc.h` | `MPLIB` PC driver layer | Westwood vendor library header, not shipped |
| `nspapi.h` | Winsock service advertising (`WSA`/NSP) | Win32 SDK header; the win32shim's `winsock.h` does not carry it |
| `objbase.h` | `REDALERT/WIN32LIB/DDRAW.H:29` (COM base) | Win32 SDK header; the shim has no COM |
| `process.h` | `_beginthread`/`_dos_gettime` family | MSVC runtime header; MinGW spells it differently |
| `rtq.h` | real-time queue (Westwood `RTQ` module) | Westwood header for a compiled-out module, not shipped |
| `services.h` | Winsock `WSAEnumServiceClasses` family | Win32 SDK header; absent from the shim |
| `svcguid.h` | Winsock service GUIDs | Win32 SDK header; absent from the shim |
| `sys\timeb.h` | `REDALERT/CONNECT.CPP`, `INIT.CPP`, `MENUS.CPP` (`ftime`) | MSVC spelling with a **literal backslash** — on Linux clang looks for a file of exactly that name, so the stub's filename carries it |
| `windowsx.h` | `GET_X_LPARAM`/`HANDLE_MSG` macros | Win32 SDK header; absent from the shim |
| `wsipx.h` | IPX address family constants (`AF_IPX`) | Winsock SDK header; absent from the shim |
| `..\wwflat32\include\keyboard.h` | `REDALERT/KEY.H` | the Flat32 SDK include, spelled with a **literal backslash** and a relative path the tree does not contain |

The last two filenames contain literal backslashes on purpose, because that is
the spelling the `#include` demands and clang on Linux treats the backslash as
an ordinary filename character when searching include directories.

## `endian.h` — the contested-point fix, not a stub

This one is **not empty** and is the operative half of the protocol's flag
arrangement (settled by measurement, 2026-12):

    #include_next <endian.h>
    #undef BIG_ENDIAN
    #undef LITTLE_ENDIAN
    #undef PDP_ENDIAN

The round-2 evidence audit reported that `-UBIG_ENDIAN` alone cannot preprocess
any Red Alert umbrella unit: glibc's `<endian.h>` defines `BIG_ENDIAN`, flipping
`REDALERT/DEFINES.H:562`'s `#ifdef BIG_ENDIAN` true and making `#if SLUFF_BITS`
(`sizeof` inside a preprocessor expression) fatal at `defines.h:563`. On the
protocol host this is **worse than the audit stated**: clang ships its own
builtin `endian.h` wrapper (`/usr/lib/clang/<v>/include/endian.h`) which
`#include_next`s glibc's, so `BIG_ENDIAN` is re-defined *after* the command-line
`-U` and the `SLUFF_BITS` error fires **both** without `-UBIG_ENDIAN` and with
`-UBIG_ENDIAN` alone (measured on `REDALERT/CREW.CPP`). Placing this shadowing
`endian.h` first on the include path — this directory is the first `-I` —
undefines the three endianness macros again after the real headers load, and the
umbrella unit preprocesses cleanly. `tools/measure_units.py` bakes in both
halves (`-UBIG_ENDIAN` plus this shadow) and `--validate` proves the
arrangement by reproducing the five published counts exactly.

## Measurement definitions (pinned)

* **own live lines** — non-blank lines attributed to the unit's own `.cpp` by
  clang's line markers in the preprocessed output (`clang -E` *without* `-P`).
  The raw `clang -E -P | grep -c .` non-blank count is the **expansion** figure
  and is never reported as own live lines.
* **the `*Class` set** — identifiers matching `/[A-Z][A-Za-z0-9_]*Class\b/`
  reaching the unit in its own live lines (umbrella stripped).
