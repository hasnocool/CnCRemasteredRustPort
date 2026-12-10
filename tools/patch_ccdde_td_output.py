#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_ccdde_td. Usage: IN.rs OUT.rs

Asserts the shipped shape, then:

1. **Publishes the fields** cpp2rust left private on `TimerClass`
   (`Started`/`Accumulated`/`TickType`) and `DDEServerClass`
   (`MPlayerGameInfo`/`MPlayerGameInfoLength`/`IsEnabled`/
   `LastHeartbeat`), in shipped layout order, for the lib.rs ABI.
2. **Restores `Instance_Class::destruct`** the normaliser dropped
   with cpp2rust's runtime trait (`~Instance_Class` at DDE.CPP:146-149:
   `DdeUninitialize(id_inst);`).
3. **Restores `DDEServerClass::construct`/`destruct`** the normaliser
   dropped the same way, transcribed from the raw default-constructor
   and destroy bodies: the constructor nulls `MPlayerGameInfo`,
   allocates `DDE_Class` as `new Instance_Class("CONQUER", "WCHAT")`,
   enables its callback, sets `IsEnabled`, and sets
   `CC95AlreadyRunning` when `Test_Server_Running(local_name)`
   succeeds (CCDDE.CPP:108-122); the destructor deletes the game
   info and `DDE_Class` (CCDDE.CPP:179-183). The generated global
   `DDEServer_10` initialises to zeroed storage without running the
   constructor, so the lib.rs global-init entry point runs this
   `construct` explicitly -- the shipped static runs it at startup.
4. Drops the leftover `register_static_destructor` registrations,
   spells `__builtin_bswap32` as `u32::swap_bytes`, and stops
   `__cpp2rust_init_globals` moving out of the non-`Copy` globals.
"""
import re
import sys
from pathlib import Path

TIMER_OLD = """pub struct TimerClass {
    Started: i64,
    Accumulated: i64,
    TickType: BaseTimerEnum,
}"""
TIMER_NEW = """pub struct TimerClass {
    pub Started: i64,
    pub Accumulated: i64,
    pub TickType: BaseTimerEnum,
}"""

SERVER_OLD = """pub struct DDEServerClass {
    MPlayerGameInfo: *mut c_char,
    MPlayerGameInfoLength: i32,
    IsEnabled: i32,
    LastHeartbeat: i32,
}"""
SERVER_NEW = """pub struct DDEServerClass {
    pub MPlayerGameInfo: *mut c_char,
    pub MPlayerGameInfoLength: i32,
    pub IsEnabled: i32,
    pub LastHeartbeat: i32,
}"""

INSTANCE_DESTRUCT = """pub unsafe fn destruct(this: *mut Self) {
        (unsafe {
            DdeUninitialize_23((*id_inst_5_get_mut()))
        });
    }
"""

SERVER_CONSTRUCT = """pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).MPlayerGameInfo).write(std::ptr::null_mut());
        (&raw mut (*this).MPlayerGameInfoLength).write(0_i32);
        (&raw mut (*this).IsEnabled).write(0_i32);
        (&raw mut (*this).LastHeartbeat).write(0_i32);
        (*this).MPlayerGameInfo = std::ptr::null_mut();
        (*DDE_Class_27_get_mut()) = {
            let mut __boxed: Box<Instance_Class> = Box::new(std::mem::zeroed());
            let __p: *mut Instance_Class = Box::into_raw(__boxed);
            Instance_Class::construct(
                __p,
                (c"CONQUER".as_ptr()).cast_mut(),
                (c"WCHAT".as_ptr()).cast_mut(),
            );
            __p
        };
        (unsafe {
            Instance_Class::Enable_Callback(
                &raw mut (*(*DDE_Class_27_get_mut())),
                1,
            )
        });
        (*this).IsEnabled = 1;
        if ((unsafe {
            let _arg0: *mut c_void =
                (*(*DDE_Class_27_get_mut())).local_name;
            Instance_Class::Test_Server_Running(
                &raw mut (*(*DDE_Class_27_get_mut())),
                _arg0,
            )
        }) != 0)
        {
            (*CC95AlreadyRunning_28_get_mut()) = 1;
        } else {
        }
    }
pub unsafe fn destruct(this: *mut Self) {
        (unsafe { DDEServerClass::Delete_MPlayer_Game_Info(this) });
        {
            let __p = (*DDE_Class_27_get_mut());
            if !__p.is_null() {
                (unsafe { Instance_Class::destruct(__p) });
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
"""


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub unsafe fn destruct(" in text:
        raise SystemExit("patch_ccdde_td: a destruct already present")
    for old, new, what in (
        (TIMER_OLD, TIMER_NEW, "TimerClass fields"),
        (SERVER_OLD, SERVER_NEW, "DDEServerClass fields"),
    ):
        if text.count(old) != 1:
            raise SystemExit(f"patch_ccdde_td: {what} shape not found once")
        text = text.replace(old, new, 1)

    if text.count("pub unsafe fn DdeUninitialize_23(") != 1:
        raise SystemExit("patch_ccdde_td: DdeUninitialize_23 not found once")
    if text.count("pub unsafe fn Enable_Callback(") != 1:
        raise SystemExit("patch_ccdde_td: Enable_Callback not found once")
    anchor = "pub unsafe fn Enable_Callback("
    text = text.replace(anchor, INSTANCE_DESTRUCT + anchor, 1)

    if text.count("pub unsafe fn Get_MPlayer_Game_Info_Length(") != 1:
        raise SystemExit("patch_ccdde_td: Get_MPlayer_Game_Info_Length not found once")
    anchor = "pub unsafe fn Get_MPlayer_Game_Info_Length("
    text = text.replace(anchor, SERVER_CONSTRUCT + anchor, 1)

    # 4. Drop the two `register_static_destructor(|| {});` registrations
    #    cpp2rust left in the global initialisers (their destroy bodies
    #    were trait impls the normaliser dropped; statics here are
    #    reclaimed by the harness, never destroyed at exit).
    text, n = re.subn(r"register_static_destructor\(\|\| \{\s*\}\);\n", "", text)
    if n != 2:
        raise SystemExit(f"patch_ccdde_td: register_static_destructor found {n}, want 2")

    # 5. `__builtin_bswap32` (the stub's ntohl/htonl) has no Rust
    #    counterpart symbol; spell it with `u32::swap_bytes`.
    if text.count("__builtin_bswap32_21(value)") != 2:
        raise SystemExit("patch_ccdde_td: __builtin_bswap32_21 not found twice")
    text = text.replace("__builtin_bswap32_21(value)", "value.swap_bytes()")

    # 6. `__cpp2rust_init_globals` moves out of the two non-Copy
    #    globals; taking the shared reference is the initialisation.
    for name in ("GameTimer_2", "DDEServer_10"):
        old = f"    *{name}_get();\n"
        if text.count(old) != 1:
            raise SystemExit(f"patch_ccdde_td: init-globals move for {name} not found once")
        text = text.replace(old, f"    let _ = {name}_get();\n", 1)

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
