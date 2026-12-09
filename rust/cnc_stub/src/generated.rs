pub unsafe fn stub_main() -> i32 {
    (unsafe { cnc_printf(c"Run C&C.COM.\n".as_ptr()) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
