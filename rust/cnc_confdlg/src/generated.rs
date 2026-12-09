pub type ConfirmationClass_ConfirmationClassEnum = u32;
pub const ConfirmationClass_ConfirmationClassEnum_BUTTON_YES:
    ConfirmationClass_ConfirmationClassEnum = 1;
pub const ConfirmationClass_ConfirmationClassEnum_BUTTON_NO:
    ConfirmationClass_ConfirmationClassEnum = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConfirmationClass {}
impl Default for ConfirmationClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConfirmationClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl ConfirmationClass {
    pub unsafe fn Process_3(this: *mut Self, mut text: i32) -> bool {
        let _ = text;
        return true;
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
