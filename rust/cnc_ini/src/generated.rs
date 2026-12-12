use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct GenericNode {
    NextNode: *mut GenericNode,
    PrevNode: *mut GenericNode,
}
impl GenericNode {
    pub unsafe fn copy_from(this: *mut Self, mut node: *mut GenericNode) {
        (&raw mut (*this).NextNode).write(std::ptr::null_mut());
        (&raw mut (*this).PrevNode).write(std::ptr::null_mut());
        (unsafe { GenericNode::Link(&raw mut (*node), this) });
    }
    pub unsafe fn copy_assign(this: *mut Self, mut node: *mut GenericNode) -> *mut GenericNode {
        if ((node) != (this)) {
            (unsafe { GenericNode::Link(&raw mut (*node), this) });
        }
        return &mut (*this);
    }
    pub unsafe fn Unlink(this: *mut Self) {
        if (unsafe { GenericNode::Is_Valid((this).cast_const()) }) {
            (*(*this).PrevNode).NextNode = (*this).NextNode;
            (*(*this).NextNode).PrevNode = (*this).PrevNode;
            (*this).PrevNode = std::ptr::null_mut();
            (*this).NextNode = std::ptr::null_mut();
        }
    }
    pub unsafe fn Main_List(this: *const Self) -> *mut GenericList {
        let mut node: *const GenericNode = this;
        'loop_: while !((*node).PrevNode).is_null() {
            node = ((*this).PrevNode).cast_const();
        }
        return (this as *mut GenericList);
    }
    pub unsafe fn Link(this: *mut Self, mut node: *mut GenericNode) {
        assert!(!((node).is_null()));
        (unsafe { GenericNode::Unlink(&raw mut (*node)) });
        (*node).NextNode = (*this).NextNode;
        (*node).PrevNode = this;
        if !((*this).NextNode).is_null() {
            (*(*this).NextNode).PrevNode = node;
        }
        (*this).NextNode = node;
    }
    pub unsafe fn Next(this: *const Self) -> *mut GenericNode {
        return ((*this).NextNode);
    }
    pub unsafe fn Prev(this: *const Self) -> *mut GenericNode {
        return ((*this).PrevNode);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (((!((this).is_null())) && (!(((*this).NextNode).is_null())))
            && (!(((*this).PrevNode).is_null())));
    }
}
#[repr(C)]

pub struct GenericList {
    FirstNode: GenericNode,
    LastNode: GenericNode,
}
impl GenericList {
    pub unsafe fn First(this: *const Self) -> *mut GenericNode {
        return (unsafe { GenericNode::Next(&raw const (*this).FirstNode) });
    }
    pub unsafe fn Last(this: *const Self) -> *mut GenericNode {
        return (unsafe { GenericNode::Prev(&raw const (*this).LastNode) });
    }
    pub unsafe fn Is_Empty(this: *const Self) -> bool {
        return (!(unsafe {
            GenericNode::Is_Valid(
                &raw const (*(unsafe { GenericNode::Next(&raw const (*this).FirstNode) })
                    .cast_const()),
            )
        }));
    }
    pub unsafe fn Add_Head(this: *mut Self, mut node: *mut GenericNode) {
        (unsafe { GenericNode::Link(&raw mut (*this).FirstNode, node) });
    }
    pub unsafe fn Add_Tail(this: *mut Self, mut node: *mut GenericNode) {
        (unsafe {
            GenericNode::Link(
                &raw mut (*(unsafe { GenericNode::Prev(&raw const (*this).LastNode) })),
                node,
            )
        });
    }

}
#[repr(C)]
pub struct List_INIClass_INIEntry_ {
    FirstNode: GenericNode,
    LastNode: GenericNode,
}
impl List_INIClass_INIEntry_ {
    pub unsafe fn First(this: *const Self) -> *mut INIClass_INIEntry {
        return ((unsafe { GenericList::First((this as *const List_INIClass_INIEntry_ as *const GenericList)) }) as *mut INIClass_INIEntry);
    }
}
#[repr(C)]
pub struct List_INIClass_INISection_ {
    FirstNode: GenericNode,
    LastNode: GenericNode,
}
impl List_INIClass_INISection_ {
    pub unsafe fn First(this: *const Self) -> *mut INIClass_INISection {
        return ((unsafe { GenericList::First((this as *const List_INIClass_INISection_ as *const GenericList)) }) as *mut INIClass_INISection);
    }
}
#[repr(C)]
#[derive(Default)]
pub struct Node_INIClass_INIEntry_ {
    NextNode: *mut GenericNode,
    PrevNode: *mut GenericNode,
}
impl Node_INIClass_INIEntry_ {
    pub unsafe fn Next(this: *const Self) -> *mut INIClass_INIEntry {
        return ((unsafe { GenericNode::Next((this as *const Node_INIClass_INIEntry_ as *const GenericNode)) }) as *mut INIClass_INIEntry);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (unsafe { GenericNode::Is_Valid((this as *const Node_INIClass_INIEntry_ as *const GenericNode)) });
    }
}
#[repr(C)]
#[derive(Default)]
pub struct Node_INIClass_INISection_ {
    NextNode: *mut GenericNode,
    PrevNode: *mut GenericNode,
}
impl Node_INIClass_INISection_ {
    pub unsafe fn Next(this: *const Self) -> *mut INIClass_INISection {
        return ((unsafe { GenericNode::Next((this as *const Node_INIClass_INISection_ as *const GenericNode)) }) as *mut INIClass_INISection);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (unsafe { GenericNode::Is_Valid((this as *const Node_INIClass_INISection_ as *const GenericNode)) });
    }
}
#[repr(C)]

pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
        /// Dispatch tag: which implementation actually backs this segment.
    pub Kind: PipeKind,

    /// A sink segment's buffer state; null for every other segment.
    pub Sink: *mut c_void,
}
impl Pipe {
pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
unsafe fn Put_To_5(&mut self, pipe: *mut Pipe) {
        if ((self.ChainTo) != (pipe)) {
            if (!((pipe).is_null())) && (!(((*pipe).ChainFrom).is_null())) {
                (unsafe { (*(*pipe).ChainFrom).Put_To_5(std::ptr::null_mut()) });
                (*pipe).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
                (unsafe { (*self.ChainTo).Flush() });
            }
            self.ChainTo = pipe;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Pipe);
            }
        }
    }
unsafe fn Put(&mut self, mut source: *const c_void, mut length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { pipe_dispatch_Put((self.ChainTo), source, length) });
        }
        return (length);
    }
unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
        /// Dispatch tag: which implementation actually backs this segment.
    pub Kind: StrawKind,

    /// A source segment's buffer state; null for every other segment.
    pub Source: *mut c_void,
}
impl Straw {
pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
unsafe fn Get_From_3(&mut self, straw: *mut Straw) {
        if ((self.ChainTo) != (straw)) {
            if (!((straw).is_null())) && (!(((*straw).ChainFrom).is_null())) {
                (unsafe { (*(*straw).ChainFrom).Get_From_3(std::ptr::null_mut()) });
                (*straw).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
            }
            self.ChainTo = straw;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Straw);
            }
        }
    }
unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { straw_dispatch_Get((self.ChainTo), source, slen) });
        }
        return (0);
    }
}
pub unsafe fn XMP_Digits_To_Bits_1(mut digits: i32) -> i32 {
    return ((digits) << (5));
}
pub unsafe fn XMP_Bits_To_Digits_2(mut bits: i32) -> i32 {
    return (((bits) + ((32) - (1))) / (32));
}
pub unsafe fn XMP_Bits_To_Mask_3(mut bits: i32) -> u32 {
    if !(bits != 0) {
        return ((0) as u32);
    }
    return (((1) << (((bits) - (1)) % (32))) as u32);
}
pub unsafe fn XMP_Is_Negative_4(mut r: *const u32, mut precision: i32) -> bool {
    return (((*(r.offset(((precision) - (1)) as isize))) as i32) < (0));
}
pub unsafe fn XMP_Test_Eq_Int_5(mut r: *const u32, mut i: i32, mut p: i32) -> bool {
    return (((*r) == (i as u32)) && ((unsafe { XMP_Significance_6(r, p) }) <= (1)));
}
pub unsafe fn XMP_Set_Bit_7(mut r: *mut u32, mut bit: u32) {
    (*r.offset(((bit) >> (5)) as isize)) |= ((1_u32) << ((bit) & (((32) - (1)) as u32)));
}
pub unsafe fn XMP_Test_Bit_8(mut r: *const u32, mut bit: u32) -> bool {
    return (((*r.offset(((bit) >> (5)) as isize)) & ((1_u32) << ((bit) & (((32) - (1)) as u32))))
        != 0);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Int_64_ {
    reg: [u32; 64],
}
impl Int_64_ {
pub unsafe fn construct_1(this: *mut Self, mut value: u32) {
        (&raw mut (*this).reg).write([0_u32; 64]);
        (unsafe { XMP_Init_13((&mut (*this).reg[(0) as usize] as *mut u32), value, 64) });
    }
pub unsafe fn DEREncode(this: *const Self, mut output: *mut u8) -> i32 {
        return (unsafe {
            XMP_DER_Encode_14((&(*this).reg[(0) as usize] as *const u32), output, 64)
        });
    }
pub unsafe fn to_pmutu32(this: *mut Self) -> *mut u32 {
        return (&mut (*this).reg[(0) as usize] as *mut u32);
    }
pub unsafe fn to_pconstu32(this: *const Self) -> *const u32 {
        return (&(*this).reg[(0) as usize] as *const u32);
    }
pub unsafe fn BitCount(this: *const Self) -> i32 {
        return ((unsafe { XMP_Count_Bits_66((&(*this).reg[(0) as usize] as *const u32), 64) })
            as i32);
    }
pub unsafe fn exp_b_mod_c(this: *const Self, e: *const Int_64_, m: *const Int_64_) -> Int_64_ {
        let mut result: Int_64_ = std::mem::zeroed();
        (*Error_9_get_mut()) = (unsafe {
            let _exponent_ptr: *const u32 = (unsafe { Int_64_::to_pconstu32(&raw const (*e)) });
            let _modulus: *const u32 = (unsafe { Int_64_::to_pconstu32(&raw const (*m)) });
            xmp_exponent_mod_67(
                (unsafe { Int_64_::to_pmutu32(&raw mut result) }),
                (&(*this).reg[(0) as usize] as *const u32),
                _exponent_ptr,
                _modulus,
                64,
            )
        });
        return result;
    }
pub unsafe fn DERDecode(this: *mut Self, mut input: *const u8) {
        (unsafe { XMP_DER_Decode_68((&mut (*this).reg[(0) as usize] as *mut u32), input, 64) });
    }
}
impl Default for Int_64_ {
    fn default() -> Self {
        unsafe { Int_64_ { reg: [0_u32; 64] } }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PKey {
    Modulus: Int_64_,
    Exponent: Int_64_,
    BitPrecision: i32,
}
impl PKey {
pub unsafe fn Plain_Block_Size(this: *const Self) -> i32 {
        return ((((*this).BitPrecision) - (1)) / (8));
    }
pub unsafe fn Crypt_Block_Size(this: *const Self) -> i32 {
        return ((unsafe { PKey::Plain_Block_Size(this) }) + (1));
    }
pub unsafe fn Block_Count(this: *const Self, mut plaintext_length: i32) -> i32 {
        return ((((plaintext_length) - (1)) / (unsafe { PKey::Plain_Block_Size(this) })) + (1));
    }
pub unsafe fn Fast_Exponent() -> u32 {
        return (65537_u32);
    }
pub unsafe fn construct_1(
        this: *mut Self,
        mut exponent: *const c_void,
        mut modulus: *const c_void,
    ) {


        (&raw mut (*this).BitPrecision).write(0_i32);
        (unsafe {
            Int_64_::DERDecode(&raw mut (*this).Modulus, (modulus as *mut u8).cast_const())
        });
        (unsafe {
            Int_64_::DERDecode(
                &raw mut (*this).Exponent,
                (exponent as *mut u8).cast_const(),
            )
        });
        (*this).BitPrecision = ((unsafe { Int_64_::BitCount(&raw const (*this).Modulus) }) - (1));
    }
pub unsafe fn Encode_Modulus(this: *const Self, mut buffer: *mut c_void) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        return (unsafe { Int_64_::DEREncode(&raw const (*this).Modulus, (buffer as *mut u8)) });
    }
pub unsafe fn Encode_Exponent(this: *const Self, mut buffer: *mut c_void) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        return (unsafe { Int_64_::DEREncode(&raw const (*this).Exponent, (buffer as *mut u8)) });
    }
pub unsafe fn Decode_Modulus(this: *mut Self, mut buffer: *mut c_void) {
        (unsafe { Int_64_::DERDecode(&raw mut (*this).Modulus, (buffer as *mut u8).cast_const()) });
        (*this).BitPrecision = ((unsafe { Int_64_::BitCount(&raw const (*this).Modulus) }) - (1));
    }
pub unsafe fn Decode_Exponent(this: *mut Self, mut buffer: *mut c_void) {
        (unsafe {
            Int_64_::DERDecode(&raw mut (*this).Exponent, (buffer as *mut u8).cast_const())
        });
    }
pub unsafe fn Generate(
        random: *mut Straw,
        mut bits: i32,
        fastkey: *mut PKey,
        slowkey: *mut PKey,
    ) {
        (*fastkey);
        (*slowkey);
    }
pub unsafe fn Encrypt(
        this: *const Self,
        mut source: *const c_void,
        mut slen: i32,
        mut dest: *mut c_void,
    ) -> i32 {
        let mut total: i32 = 0;
        'loop_: while ((slen) >= (unsafe { PKey::Plain_Block_Size(this) })) {
            let mut temp: Int_64_ = {
                let mut __v: Int_64_ = std::mem::zeroed();
                Int_64_::construct_1(&raw mut __v, 0_u32);
                __v
            };
            {
                let mut __tmp_0 = { ((&mut temp as *mut Int_64_) as *mut c_void) };
                let mut __tmp_1 = { ((unsafe { PKey::Plain_Block_Size(this) }) as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                }
                __tmp_0
            };
            temp = (unsafe {
                let _e: *const Int_64_ = &(*this).Exponent;
                let _m: *const Int_64_ = &(*this).Modulus;
                Int_64_::exp_b_mod_c(&raw const temp, _e, _m)
            });
            {
                let mut __tmp_2 = { ((&mut temp as *mut Int_64_) as *const c_void) };
                let mut __tmp_3 = { ((unsafe { PKey::Crypt_Block_Size(this) }) as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_2, dest, __tmp_3)
                }
                dest
            };
            slen -= (unsafe { PKey::Plain_Block_Size(this) });
            source = ((source as *mut c_char)
                .offset((unsafe { PKey::Plain_Block_Size(this) }) as isize)
                as *const c_void);
            dest = ((dest as *mut c_char)
                .offset((unsafe { PKey::Crypt_Block_Size(this) }) as isize)
                as *mut c_void);
            total += (unsafe { PKey::Crypt_Block_Size(this) });
        }
        return (total);
    }
pub unsafe fn Decrypt(
        this: *const Self,
        mut source: *const c_void,
        mut slen: i32,
        mut dest: *mut c_void,
    ) -> i32 {
        let mut total: i32 = 0;
        let mut temp: Int_64_ = std::mem::zeroed();
        'loop_: while ((slen) >= (unsafe { PKey::Crypt_Block_Size(this) })) {
            temp = {
                let mut __v: Int_64_ = std::mem::zeroed();
                Int_64_::construct_1(&raw mut __v, 0_u32);
                __v
            };
            {
                let mut __tmp_4 = { ((&mut temp as *mut Int_64_) as *mut c_void) };
                let mut __tmp_5 = { ((unsafe { PKey::Crypt_Block_Size(this) }) as usize) };
                if __tmp_5 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_4, __tmp_5)
                }
                __tmp_4
            };
            temp = (unsafe {
                let _e: *const Int_64_ = &(*this).Exponent;
                let _m: *const Int_64_ = &(*this).Modulus;
                Int_64_::exp_b_mod_c(&raw const temp, _e, _m)
            });
            {
                let mut __tmp_6 = { ((&mut temp as *mut Int_64_) as *const c_void) };
                let mut __tmp_7 = { ((unsafe { PKey::Plain_Block_Size(this) }) as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_6, dest, __tmp_7)
                }
                dest
            };
            slen -= (unsafe { PKey::Crypt_Block_Size(this) });
            source = ((source as *mut c_char)
                .offset((unsafe { PKey::Crypt_Block_Size(this) }) as isize)
                as *const c_void);
            dest = ((dest as *mut c_char)
                .offset((unsafe { PKey::Plain_Block_Size(this) }) as isize)
                as *mut c_void);
            total += (unsafe { PKey::Plain_Block_Size(this) });
        }
        return (total);
    }
}
impl Default for PKey {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PKey = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_15_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_15_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_15_SyncCell<T> {}

unsafe fn __static_init_PRECISION_15() -> PRECISION_15_SyncCell<u32> {
    PRECISION_15_SyncCell(unsafe {  (((1) << (16)) as u32)
    })
}

/// The static, initialised exactly once.
pub static PRECISION_15: std::sync::OnceLock<PRECISION_15_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_15_get() -> &'static u32 {
    &PRECISION_15.get_or_init(|| unsafe { __static_init_PRECISION_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_15_get_mut() -> &'static mut u32 {
    let cell = PRECISION_15.get_or_init(|| unsafe { __static_init_PRECISION_15() });
    &mut (*(cell as *const PRECISION_15_SyncCell<u32> as *mut PRECISION_15_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_16(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = std::mem::zeroed();
        let mut __tmp_0: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_mul_15(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_1, lvalue);
                                &mut __tmp_1
                            }),
                            &raw mut __tmp_0,
                            rvalue,
                        )
                    });
                    &mut __tmp_0
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_div_17(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_3: fixed = std::mem::zeroed();
        let mut __tmp_2: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_div_17(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_3, lvalue);
                                &mut __tmp_3
                            }),
                            &raw mut __tmp_2,
                            rvalue,
                        )
                    });
                    &mut __tmp_2
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_add_18(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_5: fixed = std::mem::zeroed();
        let mut __tmp_4: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_add_19(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_5, lvalue);
                                &mut __tmp_5
                            }),
                            &raw mut __tmp_4,
                            rvalue,
                        )
                    });
                    &mut __tmp_4
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_sub_19(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_7: fixed = std::mem::zeroed();
        let mut __tmp_6: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_sub_21(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_7, lvalue);
                                &mut __tmp_7
                            }),
                            &raw mut __tmp_6,
                            rvalue,
                        )
                    });
                    &mut __tmp_6
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_lt_20(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_8: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_8, lvalue);
                    &mut __tmp_8
                })) < ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_gt_21(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_9: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_9, lvalue);
                    &mut __tmp_9
                })) > ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_le_22(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_10: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_10, lvalue);
                    &mut __tmp_10
                })) <= ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_ge_23(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_11: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_11, lvalue);
                    &mut __tmp_11
                })) >= ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_eq_24(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_12: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_12, lvalue);
                    &mut __tmp_12
                })) == ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_ne_25(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_13: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_13, lvalue);
                    &mut __tmp_13
                })) != ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_mul_assign_26(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_mul_16(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_div_assign_27(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_div_17(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_add_assign_28(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_add_18(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_sub_assign_29(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_sub_19(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn Round_Up_30(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Up(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_Down_31(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Down(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_32(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_33(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_34(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_35(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_36(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Inverse_37(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Inverse(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_44 {
    pub Whole: u16,
    pub Fraction: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_43 {
    pub Composite: anon_44,
    pub Raw: u32,
}
impl Default for anon_43 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]

pub struct fixed {
    Data: anon_43,
}
impl fixed {
pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
pub unsafe fn construct_3(this: *mut Self, mut value: f32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        value += ((1_f32)
            / (((*PRECISION_15_get_mut()) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*PRECISION_15_get_mut()) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*PRECISION_15_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_15_get_mut()) as u64)))
            as u32);
    }
pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*PRECISION_15_get_mut()) as u64)))
            as u32);
        return &mut (*this);
    }
pub unsafe fn operator_mul_assign_10(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
pub unsafe fn operator_div_assign_11(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        if (((*rvalue).Data.Raw) != (0_u32))
            && (((*rvalue).Data.Raw)
                != (*PRECISION_15_get_mut()))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*PRECISION_15_get_mut()) as u64),
            ))
            .wrapping_add(
                (((*PRECISION_15_get_mut()) >> (1)) as u64),
            ))
            .wrapping_div(((*rvalue).Data.Raw as u64))) as u32);
        }
        return &mut (*this);
    }
pub unsafe fn operator_div_assign_12(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        if (rvalue != 0) {
            (*this).Data.Raw = ((*this).Data.Raw).wrapping_div((rvalue as u32));
        }
        return &mut (*this);
    }
pub unsafe fn operator_add_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add((*rvalue).Data.Raw);
        return &mut (*this);
    }
pub unsafe fn operator_sub_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_sub((*rvalue).Data.Raw);
        return &mut (*this);
    }
pub unsafe fn operator_mul_15(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_14: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_mul_assign_9(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_14, 1);;
                            &mut __tmp_14
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_mul_16(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_15: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_mul_assign_10(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_15, 1);;
                                &mut __tmp_15
                            }),
                            rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
pub unsafe fn operator_div_17(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_16: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_div_assign_11(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_16, 1);;
                            &mut __tmp_16
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_div_18(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_17: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_div_assign_12(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_17, 1);;
                                &mut __tmp_17
                            }),
                            rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
pub unsafe fn operator_add_19(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_18: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_18, 1);;
                            &mut __tmp_18
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_add_20(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_19: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_add_assign(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_19, 1);;
                                &mut __tmp_19
                            }),
                            &mut _rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
pub unsafe fn operator_sub_21(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_20: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_20, 1);;
                            &mut __tmp_20
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_sub_22(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_21: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_sub_assign(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_21, 1);;
                                &mut __tmp_21
                            }),
                            &mut _rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
pub unsafe fn operator_shr_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw >>= rvalue;
        return &mut (*this);
    }
pub unsafe fn operator_shl_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw <<= rvalue;
        return &mut (*this);
    }
pub unsafe fn operator_shr(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_22: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_shr_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_22, 1);;
                            &mut __tmp_22
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_23: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_shl_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_23, 1);;
                            &mut __tmp_23
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
pub unsafe fn operator_lt_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            < ((rvalue as u32)
                .wrapping_mul((*PRECISION_15_get_mut()))));
    }
pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*PRECISION_15_get_mut()))));
    }
pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*PRECISION_15_get_mut()))));
    }
pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*PRECISION_15_get_mut()))));
    }
pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*PRECISION_15_get_mut()))));
    }
pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*PRECISION_15_get_mut()))));
    }
pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*PRECISION_15_get_mut())
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*PRECISION_15_get_mut()) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            > ((capvalue)
                .wrapping_mul((*PRECISION_15_get_mut()))))
        {
            (*this).Data.Raw = (capvalue)
                .wrapping_mul((*PRECISION_15_get_mut()));
        }
    }
pub unsafe fn Saturate_44(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { ((*this)) > ((*(capvalue))) }) {
            (*this) = (*capvalue);
        }
    }
pub unsafe fn Sub_Saturate_45(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            >= ((capvalue)
                .wrapping_mul((*PRECISION_15_get_mut()))))
        {
            (*this).Data.Raw = ((capvalue)
                .wrapping_mul((*PRECISION_15_get_mut())))
            .wrapping_sub((1_u32 as u32));
        }
    }
pub unsafe fn Sub_Saturate_46(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { ((*this)) >= ((*(capvalue))) }) {
            (*this).Data.Raw = ((*capvalue).Data.Raw).wrapping_sub((1_u32 as u32));
        }
    }
pub unsafe fn Inverse(this: *mut Self) {
        {
            let mut __tmp_24: fixed = std::mem::zeroed();
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_div_17(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_24, 1);
                            &mut __tmp_24
                        }),
                        &raw mut _arg0,
                        &(*this),
                    )
                });
                (*this) = _arg0;
            })
        };
    }
pub unsafe fn construct_5(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        if ((denominator) == (0)) {
            (*this).Data.Raw = 0_u32;
        } else {
            (*this).Data.Raw = ((((numerator as u64).wrapping_mul(
                ((*PRECISION_15_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
pub unsafe fn construct_4(this: *mut Self, mut ascii: *const c_char) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        if (ascii).is_null() {
            (*this).Data.Raw = 0_u32;
            return;
        }
        let mut wholepart: *const c_char = ascii;
        'loop_: while ((unsafe { cnc_isspace(((*ascii) as i32)) }) != 0) {
            ascii.postfix_inc();
        }
        let mut tptr: *const c_char = ascii;
        'loop_: while ((unsafe { cnc_isdigit(((*tptr) as i32)) }) != 0) {
            tptr.postfix_inc();
        }
        if (((*tptr) as i32) == (('%' as c_char) as i32)) {
            (*this).Data.Raw = (((((unsafe { cnc_atoi(ascii) }) as u64).wrapping_mul(
                ((*PRECISION_15_get_mut()) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            (*this).Data.Composite.Whole = {
                (*this).Data.Composite.Fraction = 0_u16;
                (*this).Data.Composite.Fraction
            };
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as c_char) as i32))
            {
                (*this).Data.Composite.Whole = ((unsafe { cnc_atoi(wholepart) }) as u16);
            }
            let mut fracpart: *const c_char =
                (cnc_strchr(ascii, (('.' as c_char) as i32)) as *const c_char);
            if !(fracpart).is_null() {
                fracpart.postfix_inc();
            }
            if !(fracpart).is_null() {
                let mut frac: u32 = ((unsafe { cnc_atoi(fracpart) }) as u32);
                let mut len: i32 = 0;
                let mut base: u32 = 1_u32;
                let mut fptr: *const c_char = fracpart;
                'loop_: while ((unsafe { cnc_isdigit(((*fptr) as i32)) }) != 0) {
                    fptr.postfix_inc();
                    len.postfix_inc();
                    base = (base).wrapping_mul((10_u32 as u32));
                }
                (*this).Data.Composite.Fraction = ((((frac as u64).wrapping_mul(
                    ((*PRECISION_15_get_mut()) as u64),
                ))
                .wrapping_div((base as u64)))
                    as u16);
            }
        }
    }
pub unsafe fn To_ASCII(
        this: *const Self,
        mut buffer: *mut c_char,
        mut maxlen: i32,
    ) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        let mut whole: u32 = ((*this).Data.Composite.Whole as u32);
        let mut frac: u32 = (((*this).Data.Composite.Fraction as u32)
            .wrapping_mul((1000_u32 as u32)))
        .wrapping_div((*PRECISION_15_get_mut()));
        let mut tbuffer: [c_char; 32] = [(0 as c_char); 32];
        if ((frac) == (0_u32)) {
            (unsafe {
                cnc_sprintf(
                    tbuffer.as_mut_ptr(),
                    c"%u".as_ptr(),
                    Box::new([(whole).into()]),
                )
            });
        } else {
            (unsafe {
                cnc_sprintf(
                    tbuffer.as_mut_ptr(),
                    c"%u.%02u".as_ptr(),
                    Box::new([(whole).into(), (frac).into()]),
                )
            });
            let mut ptr: *mut c_char = (&mut tbuffer
                [((cnc_strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_sub(1_usize))]
                as *mut c_char);
            'loop_: while (((*ptr) as i32) == (('0' as c_char) as i32)) {
                (*ptr) = ('\0' as c_char);
                ptr.postfix_dec();
            }
        }
        if ((maxlen) == (-1_i32)) {
            maxlen = (((cnc_strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_add(1_usize))
                as i32);
        }
        (unsafe {
            cnc_strncpy(
                buffer,
                (tbuffer.as_mut_ptr()).cast_const(),
                (maxlen as usize),
            )
        });
        let mut len: i32 = ((cnc_strlen((tbuffer.as_mut_ptr()).cast_const())) as i32);
        if ((len) < ((maxlen) - (1))) {
            return (len);
        }
        return ((maxlen) - (1));
    }
pub unsafe fn As_ASCII(this: *const Self) -> *const c_char {
        (unsafe {
            let _buffer: *mut c_char =
                (*buffer_131_get_mut()).as_mut_ptr();
            let _maxlen: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
            fixed::To_ASCII(this, _buffer, _maxlen)
        });
        return ((*buffer_131_get_mut()).as_mut_ptr())
            .cast_const();
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn cnc_lrotl_45(mut value: i32, mut shift: i32) -> i32 {
    return ((((value as u32) << (shift)) | ((value as u32) >> ((32) - (shift)))) as i32);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_46 {
    pub Composite: i32,
    pub Buffer: [c_char; 4],
}
impl Default for anon_46 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CRCEngine {
    CRC: i32,
    Index: i32,
    StagingBuffer: anon_46,
}
impl CRCEngine {
pub unsafe fn construct(this: *mut Self, mut initial: i32) {
        (&raw mut (*this).CRC).write(initial);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).StagingBuffer).write(<anon_46>::default());
        (*this).StagingBuffer.Composite = 0;
    }
pub unsafe fn operator_call_2(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::Value(this) });
    }
pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::Value(this) });
    }
unsafe fn Buffer_Needs_Data(this: *const Self) -> bool {
        return (((*this).Index) != (0));
    }
unsafe fn Value(this: *const Self) -> i32 {
        if (unsafe { CRCEngine::Buffer_Needs_Data(this) }) {
            return ((unsafe { cnc_lrotl_45((*this).CRC, 1) }) + ((*this).StagingBuffer.Composite));
        }
        return ((*this).CRC);
    }
pub unsafe fn operator_call_3(this: *mut Self, mut datum: c_char) {
        (*this).StagingBuffer.Buffer[((*this).Index.postfix_inc()) as usize] = datum;
        if (((*this).Index as usize) == (::std::mem::size_of::<i32>())) {
            (*this).CRC = (unsafe { CRCEngine::Value((this).cast_const()) });
            (*this).StagingBuffer.Composite = 0;
            (*this).Index = 0;
        }
    }
pub unsafe fn operator_call_4(
        this: *mut Self,
        mut buffer: *const c_void,
        mut length: i32,
    ) -> i32 {
        if (!((buffer).is_null())) && ((length) > (0)) {
            let mut dataptr: *const c_char = (buffer as *const c_char);
            let mut bytes_left: i32 = length;
            'loop_: while (bytes_left != 0)
                && (unsafe { CRCEngine::Buffer_Needs_Data((this).cast_const()) })
            {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
            let mut longptr: *const i32 = (dataptr as *const i32);
            let mut longcount: i32 = (((bytes_left as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize)))
                as i32);
            'loop_: while (longcount.postfix_dec() != 0) {
                (*this).CRC =
                    ((unsafe { cnc_lrotl_45((*this).CRC, 1) }) + (*longptr.postfix_inc()));
                bytes_left = ((bytes_left as usize)
                    .wrapping_sub((::std::mem::size_of::<i32>() as usize)))
                    as i32;
            }
            dataptr = (longptr as *const c_char);
            'loop_: while (bytes_left != 0) {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
        }
        return (unsafe { CRCEngine::Value((this).cast_const()) });
    }
}
impl Default for CRCEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCEngine = std::mem::zeroed();
                CRCEngine::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct IndexClass_INIClass_INIEntry_ptr__NodeElement {
    pub ID: i32,
    pub Data: *mut INIClass_INIEntry,
}
#[repr(C)]

pub struct IndexClass_INIClass_INIEntry_ptr_ {
    IndexTable: *mut IndexClass_INIClass_INIEntry_ptr__NodeElement,
    IndexCount: i32,
    IndexSize: i32,
    IsSorted: bool,
    Archive: *const IndexClass_INIClass_INIEntry_ptr__NodeElement,
}
impl IndexClass_INIClass_INIEntry_ptr_ {
    pub unsafe fn Add_Index(
        this: *mut Self,
        mut id: i32,
        mut data: *mut INIClass_INIEntry,
    ) -> bool {
        if ((((*this).IndexCount) + (1)) > ((*this).IndexSize)) {
            if !(unsafe {
                let _amount: i32 = if (((*this).IndexSize) == (0)) {
                    10
                } else {
                    (*this).IndexSize
                };
                IndexClass_INIClass_INIEntry_ptr_::Increase_Table_Size(this, _amount)
            }) {
                return (false);
            }
        }
        (*(*this).IndexTable.offset(((*this).IndexCount) as isize)).ID = id;
        (*(*this).IndexTable.offset(((*this).IndexCount) as isize)).Data = data;
        (*this).IndexCount.postfix_inc();
        (*this).IsSorted = false;
        return (true);
    }
    pub unsafe fn Remove_Index(this: *mut Self, mut id: i32) -> bool {
        let mut found_index: i32 = -1_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).IndexCount)) {
                'for_body: {
                    if (((*(*this).IndexTable.offset((index) as isize)).ID) == (id)) {
                        found_index = index;
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
        if ((found_index) != (-1_i32)) {
            {
                let mut index: i32 = ((found_index) + (1));
                'loop_: while ((index) < ((*this).IndexCount)) {
                    'for_body: {
                        (*(*this).IndexTable.offset(((index) - (1)) as isize)) =
                            (*(*this).IndexTable.offset((index) as isize));
                    }
                    index.postfix_inc();
                }
            }
            (*this).IndexCount.postfix_dec();
            let mut fake: IndexClass_INIClass_INIEntry_ptr__NodeElement =
                <IndexClass_INIClass_INIEntry_ptr__NodeElement>::default();
            fake.ID = 0;
            fake.Data = std::ptr::null_mut();
            (*(*this).IndexTable.offset(((*this).IndexCount) as isize)) = fake;
            (unsafe { IndexClass_INIClass_INIEntry_ptr_::Invalidate_Archive(this) });
            return (true);
        }
        return (false);
    }
    pub unsafe fn Is_Present(this: *const Self, mut id: i32) -> bool {
        if (((*this).IndexCount) == (0)) {
            return (false);
        }
        if (unsafe { IndexClass_INIClass_INIEntry_ptr_::Is_Archive_Same(this, id) }) {
            return (true);
        }
        let mut nodeptr: *const IndexClass_INIClass_INIEntry_ptr__NodeElement =
            (unsafe { IndexClass_INIClass_INIEntry_ptr_::Search_For_Node(this, id) });
        if !((nodeptr).is_null()) {
            (unsafe {
                IndexClass_INIClass_INIEntry_ptr_::Set_Archive(
                    &raw mut (*(this as *mut IndexClass_INIClass_INIEntry_ptr_)),
                    nodeptr,
                )
            });
            return (true);
        }
        return (false);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).IndexCount);
    }
    pub unsafe fn Fetch_Index(this: *const Self, mut id: i32) -> *mut INIClass_INIEntry {
        if (unsafe { IndexClass_INIClass_INIEntry_ptr_::Is_Present(this, id) }) {
            return ((*(*this).Archive).Data);
        }
        return (std::ptr::null_mut());
    }
    pub unsafe fn Clear(this: *mut Self) {
        {
            let mut __p = (*this).IndexTable;
            if !__p.is_null() {
                drop(Vec::from_raw_parts(__p, ((*this).IndexSize as usize), ((*this).IndexSize as usize)));
            }
        };
        (*this).IndexTable = std::ptr::null_mut();
        (*this).IndexCount = 0;
        (*this).IndexSize = 0;
        (*this).IsSorted = false;
        (unsafe { IndexClass_INIClass_INIEntry_ptr_::Invalidate_Archive(this) });
    }
    unsafe fn Increase_Table_Size(this: *mut Self, mut amount: i32) -> bool {
        if ((amount) < (0)) {
            return (false);
        }
        let mut table: *mut IndexClass_INIClass_INIEntry_ptr__NodeElement = ({ let mut __v: ::std::vec::Vec<IndexClass_INIClass_INIEntry_ptr__NodeElement> = ::std::vec::from_elem(<IndexClass_INIClass_INIEntry_ptr__NodeElement>::default(), (0..((((*this).IndexSize) + (amount)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        if !((table).is_null()) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).IndexCount)) {
                    'for_body: {
                        (*table.offset((index) as isize)) =
                            (*(*this).IndexTable.offset((index) as isize));
                    }
                    index.postfix_inc();
                }
            }
            {
                let mut __p = (*this).IndexTable;
                if !__p.is_null() {
                    drop(Vec::from_raw_parts(__p, ((*this).IndexSize as usize), ((*this).IndexSize as usize)));
                }
            };
            (*this).IndexTable = table;
            (*this).IndexSize += amount;
            (unsafe { IndexClass_INIClass_INIEntry_ptr_::Invalidate_Archive(this) });
            return (true);
        }
        return (false);
    }
    unsafe fn Is_Archive_Same(this: *const Self, mut id: i32) -> bool {
        if (!(((*this).Archive).is_null())) && (((*(*this).Archive).ID) == (id)) {
            return (true);
        }
        return (false);
    }
    unsafe fn Invalidate_Archive(this: *mut Self) {
        (*this).Archive = std::ptr::null();
    }
    unsafe fn Set_Archive(
        this: *mut Self,
        mut node: *const IndexClass_INIClass_INIEntry_ptr__NodeElement,
    ) {
        (*this).Archive = node;
    }
    unsafe fn Search_For_Node(
        this: *const Self,
        mut id: i32,
    ) -> *const IndexClass_INIClass_INIEntry_ptr__NodeElement {
        if (((*this).IndexCount) == (0)) {
            return std::ptr::null();
        }
        if !((*this).IsSorted) {
            cnc_qsort(
                ((&mut (*(*this).IndexTable.offset((0) as isize))
                    as *mut IndexClass_INIClass_INIEntry_ptr__NodeElement)
                    as *mut c_void),
                ((*this).IndexCount as usize),
                ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(),
                Some(std::mem::transmute::<
                    *const (),
                    unsafe extern "C" fn(*const c_void, *const c_void) -> i32,
                >(
                    (IndexClass_INIClass_INIEntry_ptr_::search_compfunc
                        as unsafe fn(*const c_void, *const c_void) -> i32)
                        as *const (),
                )),
            );
            (unsafe {
                IndexClass_INIClass_INIEntry_ptr_::Invalidate_Archive(
                    &raw mut (*(this as *mut IndexClass_INIClass_INIEntry_ptr_)),
                )
            });
            (*(this as *mut IndexClass_INIClass_INIEntry_ptr_)).IsSorted = true;
        }
        let mut node: IndexClass_INIClass_INIEntry_ptr__NodeElement =
            <IndexClass_INIClass_INIEntry_ptr__NodeElement>::default();
        node.ID = id;
        return ((cnc_bsearch(
            ((&mut node as *mut IndexClass_INIClass_INIEntry_ptr__NodeElement)
                as *const c_void),
            ((&mut (*(*this).IndexTable.offset((0) as isize))
                as *mut IndexClass_INIClass_INIEntry_ptr__NodeElement)
                as *const c_void),
            ((*this).IndexCount as usize),
            ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(),
            Some(std::mem::transmute::<
                *const (),
                unsafe extern "C" fn(*const c_void, *const c_void) -> i32,
            >(
                (IndexClass_INIClass_INIEntry_ptr_::search_compfunc
                    as unsafe fn(*const c_void, *const c_void) -> i32)
                    as *const (),
            )),
        )) as *const IndexClass_INIClass_INIEntry_ptr__NodeElement);
    }
    unsafe fn search_compfunc(
        mut ptr1: *const c_void,
        mut ptr2: *const c_void,
    ) -> i32 {
        if ((*(ptr1 as *const i32)) == (*(ptr2 as *const i32))) {
            return (0);
        }
        if ((*(ptr1 as *const i32)) < (*(ptr2 as *const i32))) {
            return (-1_i32);
        }
        return (1);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct IndexClass_INIClass_INISection_ptr__NodeElement {
    pub ID: i32,
    pub Data: *mut INIClass_INISection,
}
#[repr(C)]

pub struct IndexClass_INIClass_INISection_ptr_ {
    IndexTable: *mut IndexClass_INIClass_INISection_ptr__NodeElement,
    IndexCount: i32,
    IndexSize: i32,
    IsSorted: bool,
    Archive: *const IndexClass_INIClass_INISection_ptr__NodeElement,
}
impl IndexClass_INIClass_INISection_ptr_ {
    pub unsafe fn Add_Index(
        this: *mut Self,
        mut id: i32,
        mut data: *mut INIClass_INISection,
    ) -> bool {
        if ((((*this).IndexCount) + (1)) > ((*this).IndexSize)) {
            if !(unsafe {
                let _amount: i32 = if (((*this).IndexSize) == (0)) {
                    10
                } else {
                    (*this).IndexSize
                };
                IndexClass_INIClass_INISection_ptr_::Increase_Table_Size(this, _amount)
            }) {
                return (false);
            }
        }
        (*(*this).IndexTable.offset(((*this).IndexCount) as isize)).ID = id;
        (*(*this).IndexTable.offset(((*this).IndexCount) as isize)).Data = data;
        (*this).IndexCount.postfix_inc();
        (*this).IsSorted = false;
        return (true);
    }
    pub unsafe fn Remove_Index(this: *mut Self, mut id: i32) -> bool {
        let mut found_index: i32 = -1_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).IndexCount)) {
                'for_body: {
                    if (((*(*this).IndexTable.offset((index) as isize)).ID) == (id)) {
                        found_index = index;
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
        if ((found_index) != (-1_i32)) {
            {
                let mut index: i32 = ((found_index) + (1));
                'loop_: while ((index) < ((*this).IndexCount)) {
                    'for_body: {
                        (*(*this).IndexTable.offset(((index) - (1)) as isize)) =
                            (*(*this).IndexTable.offset((index) as isize));
                    }
                    index.postfix_inc();
                }
            }
            (*this).IndexCount.postfix_dec();
            let mut fake: IndexClass_INIClass_INISection_ptr__NodeElement =
                <IndexClass_INIClass_INISection_ptr__NodeElement>::default();
            fake.ID = 0;
            fake.Data = std::ptr::null_mut();
            (*(*this).IndexTable.offset(((*this).IndexCount) as isize)) = fake;
            (unsafe { IndexClass_INIClass_INISection_ptr_::Invalidate_Archive(this) });
            return (true);
        }
        return (false);
    }
    pub unsafe fn Is_Present(this: *const Self, mut id: i32) -> bool {
        if (((*this).IndexCount) == (0)) {
            return (false);
        }
        if (unsafe { IndexClass_INIClass_INISection_ptr_::Is_Archive_Same(this, id) }) {
            return (true);
        }
        let mut nodeptr: *const IndexClass_INIClass_INISection_ptr__NodeElement =
            (unsafe { IndexClass_INIClass_INISection_ptr_::Search_For_Node(this, id) });
        if !((nodeptr).is_null()) {
            (unsafe {
                IndexClass_INIClass_INISection_ptr_::Set_Archive(
                    &raw mut (*(this as *mut IndexClass_INIClass_INISection_ptr_)),
                    nodeptr,
                )
            });
            return (true);
        }
        return (false);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).IndexCount);
    }
    pub unsafe fn Fetch_Index(this: *const Self, mut id: i32) -> *mut INIClass_INISection {
        if (unsafe { IndexClass_INIClass_INISection_ptr_::Is_Present(this, id) }) {
            return ((*(*this).Archive).Data);
        }
        return (std::ptr::null_mut());
    }
    pub unsafe fn Clear(this: *mut Self) {
        {
            let mut __p = (*this).IndexTable;
            if !__p.is_null() {
                drop(Vec::from_raw_parts(__p, ((*this).IndexSize as usize), ((*this).IndexSize as usize)));
            }
        };
        (*this).IndexTable = std::ptr::null_mut();
        (*this).IndexCount = 0;
        (*this).IndexSize = 0;
        (*this).IsSorted = false;
        (unsafe { IndexClass_INIClass_INISection_ptr_::Invalidate_Archive(this) });
    }
    unsafe fn Increase_Table_Size(this: *mut Self, mut amount: i32) -> bool {
        if ((amount) < (0)) {
            return (false);
        }
        let mut table: *mut IndexClass_INIClass_INISection_ptr__NodeElement = ({ let mut __v: ::std::vec::Vec<IndexClass_INIClass_INISection_ptr__NodeElement> = ::std::vec::from_elem(<IndexClass_INIClass_INISection_ptr__NodeElement>::default(), (0..((((*this).IndexSize) + (amount)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        if !((table).is_null()) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).IndexCount)) {
                    'for_body: {
                        (*table.offset((index) as isize)) =
                            (*(*this).IndexTable.offset((index) as isize));
                    }
                    index.postfix_inc();
                }
            }
            {
                let mut __p = (*this).IndexTable;
                if !__p.is_null() {
                    drop(Vec::from_raw_parts(__p, ((*this).IndexSize as usize), ((*this).IndexSize as usize)));
                }
            };
            (*this).IndexTable = table;
            (*this).IndexSize += amount;
            (unsafe { IndexClass_INIClass_INISection_ptr_::Invalidate_Archive(this) });
            return (true);
        }
        return (false);
    }
    unsafe fn Is_Archive_Same(this: *const Self, mut id: i32) -> bool {
        if (!(((*this).Archive).is_null())) && (((*(*this).Archive).ID) == (id)) {
            return (true);
        }
        return (false);
    }
    unsafe fn Invalidate_Archive(this: *mut Self) {
        (*this).Archive = std::ptr::null();
    }
    unsafe fn Set_Archive(
        this: *mut Self,
        mut node: *const IndexClass_INIClass_INISection_ptr__NodeElement,
    ) {
        (*this).Archive = node;
    }
    unsafe fn Search_For_Node(
        this: *const Self,
        mut id: i32,
    ) -> *const IndexClass_INIClass_INISection_ptr__NodeElement {
        if (((*this).IndexCount) == (0)) {
            return std::ptr::null();
        }
        if !((*this).IsSorted) {
            cnc_qsort(
                ((&mut (*(*this).IndexTable.offset((0) as isize))
                    as *mut IndexClass_INIClass_INISection_ptr__NodeElement)
                    as *mut c_void),
                ((*this).IndexCount as usize),
                ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(),
                Some(std::mem::transmute::<
                    *const (),
                    unsafe extern "C" fn(*const c_void, *const c_void) -> i32,
                >(
                    (IndexClass_INIClass_INISection_ptr_::search_compfunc
                        as unsafe fn(*const c_void, *const c_void) -> i32)
                        as *const (),
                )),
            );
            (unsafe {
                IndexClass_INIClass_INISection_ptr_::Invalidate_Archive(
                    &raw mut (*(this as *mut IndexClass_INIClass_INISection_ptr_)),
                )
            });
            (*(this as *mut IndexClass_INIClass_INISection_ptr_)).IsSorted = true;
        }
        let mut node: IndexClass_INIClass_INISection_ptr__NodeElement =
            <IndexClass_INIClass_INISection_ptr__NodeElement>::default();
        node.ID = id;
        return ((cnc_bsearch(
            ((&mut node as *mut IndexClass_INIClass_INISection_ptr__NodeElement)
                as *const c_void),
            ((&mut (*(*this).IndexTable.offset((0) as isize))
                as *mut IndexClass_INIClass_INISection_ptr__NodeElement)
                as *const c_void),
            ((*this).IndexCount as usize),
            ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(),
            Some(std::mem::transmute::<
                *const (),
                unsafe extern "C" fn(*const c_void, *const c_void) -> i32,
            >(
                (IndexClass_INIClass_INISection_ptr_::search_compfunc
                    as unsafe fn(*const c_void, *const c_void) -> i32)
                    as *const (),
            )),
        )) as *const IndexClass_INIClass_INISection_ptr__NodeElement);
    }
    unsafe fn search_compfunc(
        mut ptr1: *const c_void,
        mut ptr2: *const c_void,
    ) -> i32 {
        if ((*(ptr1 as *const i32)) == (*(ptr2 as *const i32))) {
            return (0);
        }
        if ((*(ptr1 as *const i32)) < (*(ptr2 as *const i32))) {
            return (-1_i32);
        }
        return (1);
    }
}
pub type anon_47 = u32;
pub const anon_47_MAX_LINE_LENGTH: anon_47 = 128;
#[repr(C)]

struct INIClass_INIEntry {
    pub NextNode: *mut GenericNode,
    pub PrevNode: *mut GenericNode,
    pub Entry: *mut c_char,
    pub Value: *mut c_char,
}
impl INIClass_INIEntry {
    pub unsafe fn construct(
        this: *mut Self,
        mut entry: *mut c_char,
        mut value: *mut c_char,
    ) {
        (&raw mut (*this).Entry).write(entry);
        (&raw mut (*this).Value).write(value);
    }
    pub unsafe fn Index_ID(this: *const Self) -> i32 {
        return {
            let mut __tmp_25: CRCEngine = std::mem::zeroed();
            (unsafe {
                let _buffer: *const c_void = ((*this).Entry as *const c_void);
                let _length: i32 = ((cnc_strlen(((*this).Entry).cast_const())) as i32);
                CRCEngine::operator_call_4(
                    &mut (*{
                        CRCEngine::construct(&raw mut __tmp_25, 0);
                        &mut __tmp_25
                    }),
                    _buffer,
                    _length,
                )
            })
        };
    }
}
#[repr(C)]

struct INIClass_INISection {
    pub NextNode: *mut GenericNode,
    pub PrevNode: *mut GenericNode,
    pub Section: *mut c_char,
    pub EntryList: List_INIClass_INIEntry_,
    pub EntryIndex: IndexClass_INIClass_INIEntry_ptr_,
}
impl INIClass_INISection {
pub unsafe fn construct(this: *mut Self, mut section: *mut c_char) {
        (&raw mut (*this).Section).write(section);
        (&raw mut (*this).EntryList).write(<List_INIClass_INIEntry_>::zeroed());
        List_INIClass_INIEntry_::construct_list(&raw mut (*this).EntryList);

    }
pub unsafe fn Index_ID(this: *const Self) -> i32 {
        return {
            let mut __tmp_26: CRCEngine = std::mem::zeroed();
            (unsafe {
                let _buffer: *const c_void = ((*this).Section as *const c_void);
                let _length: i32 = ((cnc_strlen(((*this).Section).cast_const())) as i32);
                CRCEngine::operator_call_4(
                    &mut (*{
                        CRCEngine::construct(&raw mut __tmp_26, 0);
                        &mut __tmp_26
                    }),
                    _buffer,
                    _length,
                )
            })
        };
    }
pub unsafe fn Find_Entry(
        this: *const Self,
        mut entry: *const c_char,
    ) -> *mut INIClass_INIEntry {
        if !((entry).is_null()) {
            let mut crc: i32 = {
                let mut __tmp_29: CRCEngine = std::mem::zeroed();
                (unsafe {
                    let _buffer: *const c_void = (entry as *const c_void);
                    let _length: i32 = ((cnc_strlen(entry)) as i32);
                    CRCEngine::operator_call_4(
                        &mut (*{
                            CRCEngine::construct(&raw mut __tmp_29, 0);
                            &mut __tmp_29
                        }),
                        _buffer,
                        _length,
                    )
                })
            };
            if (unsafe {
                IndexClass_INIClass_INIEntry_ptr_::Is_Present(&raw const (*this).EntryIndex, crc)
            }) {
                return (unsafe {
                    IndexClass_INIClass_INIEntry_ptr_::Fetch_Index(
                        &raw const (*this).EntryIndex,
                        crc,
                    )
                });
            }
        }
        return std::ptr::null_mut();
    }
}
#[repr(C)]

pub struct INIClass {
    pub SectionList: List_INIClass_INISection_,
    SectionIndex: IndexClass_INIClass_INISection_ptr_,
}
impl INIClass {
pub unsafe fn Is_Loaded(this: *const Self) -> bool {
        return (!(unsafe { GenericList::Is_Empty(&raw const (*this).SectionList as *const List_INIClass_INISection_ as *const GenericList) }));
    }
pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { INIClass::Find_Section(this, section) }).is_null()));
        }
        return (!((unsafe { INIClass::Find_Entry(this, section, entry) }).is_null()));
    }
pub unsafe fn Section_Present(this: *const Self, mut section: *const c_char) -> bool {
        return (!((unsafe { INIClass::Find_Section(this, section) }).is_null()));
    }
pub unsafe fn Clear(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        if (section).is_null() {
            (unsafe { List_INIClass_INISection_::Delete(&raw mut (*this).SectionList) });
            (unsafe { IndexClass_INIClass_INISection_ptr_::Clear(&raw mut (*this).SectionIndex) });
        } else {
            let mut secptr: *mut INIClass_INISection =
                (unsafe { INIClass::Find_Section((this).cast_const(), section) });
            if !((secptr).is_null()) {
                if !((entry).is_null()) {
                    let mut entptr: *mut INIClass_INIEntry = (unsafe {
                        INIClass_INISection::Find_Entry(&raw const (*(secptr).cast_const()), entry)
                    });
                    if !((entptr).is_null()) {
                        (unsafe {
                            IndexClass_INIClass_INIEntry_ptr_::Remove_Index(
                                &raw mut (*secptr).EntryIndex,
                                (unsafe {
                                    INIClass_INIEntry::Index_ID(&raw const (*(entptr).cast_const()))
                                }),
                            )
                        });
                        {
                            let mut __p = entptr;
                            if !__p.is_null() {

                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                } else {
                    (unsafe {
                        IndexClass_INIClass_INISection_ptr_::Remove_Index(
                            &raw mut (*this).SectionIndex,
                            (unsafe {
                                INIClass_INISection::Index_ID(&raw const (*(secptr).cast_const()))
                            }),
                        )
                    });
                    {
                        let mut __p = secptr;
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            }
        }
        return (true);
    }
pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        let mut end_of_file: bool = false;
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        'loop_: while !(end_of_file) {
            (unsafe {
                let _buffer: *mut c_char = buffer.as_mut_ptr();
                let _len: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                Read_Line_48(file, _buffer, _len, &mut end_of_file)
            });
            if end_of_file {
                return (false);
            }
            if ((buffer[(0) as usize] as i32) == (('[' as c_char) as i32))
                && (!((unsafe { cnc_strchr(buffer.as_mut_ptr(), ((']' as c_char) as i32)) })
                    .is_null()))
            {
                break;
            }
        }
        'loop_: while !(end_of_file) {
            buffer[(0) as usize] = (' ' as c_char);
            let mut ptr: *mut c_char =
                (unsafe { cnc_strchr(buffer.as_mut_ptr(), ((']' as c_char) as i32)) });
            if !(ptr).is_null() {
                (*ptr) = ('\0' as c_char);
            }
            (unsafe { strtrim(buffer.as_mut_ptr()) });
            let mut secptr: *mut INIClass_INISection = {
                let mut __p: *mut INIClass_INISection =
                    Box::leak(Box::new(std::mem::zeroed()));
                INIClass_INISection::construct(
                    __p,
                    cnc_strdup((buffer.as_mut_ptr()).cast_const()),
                );
                __p
            };
            if (secptr).is_null() {
                (unsafe { INIClass::Clear(this, std::ptr::null(), std::ptr::null()) });
                return (false);
            }
            'loop__2: while !(end_of_file) {
                let mut len: i32 = (unsafe {
                    let _buffer: *mut c_char = buffer.as_mut_ptr();
                    let _len: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                    Read_Line_48(file, _buffer, _len, &mut end_of_file)
                });
                if ((buffer[(0) as usize] as i32) == (('[' as c_char) as i32))
                    && (!((unsafe {
                        cnc_strchr(buffer.as_mut_ptr(), ((']' as c_char) as i32))
                    })
                    .is_null()))
                {
                    break;
                }
                (unsafe { INIClass::Strip_Comments(buffer.as_mut_ptr()) });
                if (((len) == (0))
                    || ((buffer[(0) as usize] as i32) == ((';' as c_char) as i32)))
                    || ((buffer[(0) as usize] as i32) == (('=' as c_char) as i32))
                {
                    continue 'loop__2;
                }
                let mut divider: *mut c_char =
                    (unsafe { cnc_strchr(buffer.as_mut_ptr(), (('=' as c_char) as i32)) });
                if !(!(divider).is_null()) {
                    continue 'loop__2;
                }
                (*divider.postfix_inc()) = ('\0' as c_char);
                (unsafe { strtrim(buffer.as_mut_ptr()) });
                if !(cnc_strlen((buffer.as_mut_ptr()).cast_const()) != 0) {
                    continue 'loop__2;
                }
                (unsafe { strtrim(divider) });
                if !(cnc_strlen((divider).cast_const()) != 0) {
                    continue 'loop__2;
                }
                let mut entryptr: *mut INIClass_INIEntry = {
                    let mut __p: *mut INIClass_INIEntry =
                        Box::leak(Box::new(std::mem::zeroed()));
                    INIClass_INIEntry::construct(
                        __p,
                        cnc_strdup((buffer.as_mut_ptr()).cast_const()),
                        cnc_strdup((divider).cast_const()),
                    );
                    __p
                };
                if (entryptr).is_null() {
                    {
                        let mut __p = secptr;
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (unsafe { INIClass::Clear(this, std::ptr::null(), std::ptr::null()) });
                    return (false);
                }
                (unsafe {
                    let _id: i32 = (unsafe {
                        INIClass_INIEntry::Index_ID(&raw const (*(entryptr).cast_const()))
                    });
                    let _data: *mut INIClass_INIEntry = entryptr;
                    IndexClass_INIClass_INIEntry_ptr_::Add_Index(
                        &raw mut (*secptr).EntryIndex,
                        _id,
                        _data,
                    )
                });
                (unsafe { GenericList::Add_Tail(&raw mut (*secptr).EntryList as *mut List_INIClass_INIEntry_ as *mut GenericList, entryptr as *mut INIClass_INIEntry as *mut GenericNode) });
            }
            if (unsafe { GenericList::Is_Empty(&raw const (*secptr).EntryList as *const List_INIClass_INIEntry_ as *const GenericList) }) {
                {
                    let mut __p = secptr;
                    if !__p.is_null() {

                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            } else {
                (unsafe {
                    let _id: i32 = (unsafe {
                        INIClass_INISection::Index_ID(&raw const (*(secptr).cast_const()))
                    });
                    let _data: *mut INIClass_INISection = secptr;
                    IndexClass_INIClass_INISection_ptr_::Add_Index(
                        &raw mut (*this).SectionIndex,
                        _id,
                        _data,
                    )
                });
                (unsafe { GenericList::Add_Tail(&raw mut (*this).SectionList as *mut List_INIClass_INISection_ as *mut GenericList, secptr as *mut INIClass_INISection as *mut GenericNode) });
            }
        }
        return (true);
    }
pub unsafe fn Save(this: *const Self, pipe: *mut Pipe) -> i32 {
        let mut total: i32 = 0;
        let mut secptr: *mut INIClass_INISection =
            (unsafe { List_INIClass_INISection_::First(&raw const (*this).SectionList) });
        'loop_: while (!(secptr).is_null())
            && (unsafe { Node_INIClass_INISection_::Is_Valid(&raw const (*secptr) as *const INIClass_INISection as *const Node_INIClass_INISection_) })
        {
            total += (unsafe { pipe_dispatch_Put(pipe, (c"[".as_ptr() as *const c_void), 1) });
            total += (unsafe {
                let _source: *const c_void = ((*secptr).Section as *const c_void);
                let _slen: i32 = ((cnc_strlen(((*secptr).Section).cast_const())) as i32);
                pipe_dispatch_Put(pipe, _source, _slen)
            });
            total += (unsafe { pipe_dispatch_Put(pipe, (c"]".as_ptr() as *const c_void), 1) });
            total += (unsafe {
                pipe_dispatch_Put(pipe,
                    (c"\r\n".as_ptr() as *const c_void),
                    ((cnc_strlen(c"\r\n".as_ptr())) as i32),
                )
            });
            let mut entryptr: *mut INIClass_INIEntry =
                (unsafe { List_INIClass_INIEntry_::First(&raw const (*secptr).EntryList) });
            'loop__3: while (!(entryptr).is_null())
                && (unsafe { Node_INIClass_INIEntry_::Is_Valid(&raw const (*entryptr) as *const INIClass_INIEntry as *const Node_INIClass_INIEntry_) })
            {
                total += (unsafe {
                    let _source: *const c_void =
                        ((*entryptr).Entry as *const c_void);
                    let _slen: i32 = ((cnc_strlen(((*entryptr).Entry).cast_const())) as i32);
                    pipe_dispatch_Put(pipe, _source, _slen)
                });
                total += (unsafe { pipe_dispatch_Put(pipe, (c"=".as_ptr() as *const c_void), 1) });
                total += (unsafe {
                    let _source: *const c_void =
                        ((*entryptr).Value as *const c_void);
                    let _slen: i32 = ((cnc_strlen(((*entryptr).Value).cast_const())) as i32);
                    pipe_dispatch_Put(pipe, _source, _slen)
                });
                total += (unsafe {
                    pipe_dispatch_Put(pipe,
                        (c"\r\n".as_ptr() as *const c_void),
                        ((cnc_strlen(c"\r\n".as_ptr())) as i32),
                    )
                });
                entryptr = (unsafe { Node_INIClass_INIEntry_::Next(&raw const (*entryptr) as *const INIClass_INIEntry as *const Node_INIClass_INIEntry_) });
            }
            total += (unsafe {
                pipe_dispatch_Put(pipe,
                    (c"\r\n".as_ptr() as *const c_void),
                    ((cnc_strlen(c"\r\n".as_ptr())) as i32),
                )
            });
            secptr = (unsafe { Node_INIClass_INISection_::Next(&raw const (*secptr) as *const INIClass_INISection as *const Node_INIClass_INISection_) });
        }
        total += (unsafe { Pipe::End(pipe) });
        return (total);
    }
pub unsafe fn Find_Section(
        this: *const Self,
        mut section: *const c_char,
    ) -> *mut INIClass_INISection {
        if !((section).is_null()) {
            let mut crc: i32 = {
                let mut __tmp_27: CRCEngine = std::mem::zeroed();
                (unsafe {
                    let _buffer: *const c_void = (section as *const c_void);
                    let _length: i32 = ((cnc_strlen(section)) as i32);
                    CRCEngine::operator_call_4(
                        &mut (*{
                            CRCEngine::construct(&raw mut __tmp_27, 0);
                            &mut __tmp_27
                        }),
                        _buffer,
                        _length,
                    )
                })
            };
            if (unsafe {
                IndexClass_INIClass_INISection_ptr_::Is_Present(
                    &raw const (*this).SectionIndex,
                    crc,
                )
            }) {
                return (unsafe {
                    IndexClass_INIClass_INISection_ptr_::Fetch_Index(
                        &raw const (*this).SectionIndex,
                        crc,
                    )
                });
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Section_Count(this: *const Self) -> i32 {
        return (unsafe {
            IndexClass_INIClass_INISection_ptr_::Count(&raw const (*this).SectionIndex)
        });
    }
pub unsafe fn Entry_Count(this: *const Self, mut section: *const c_char) -> i32 {
        let mut secptr: *mut INIClass_INISection =
            (unsafe { INIClass::Find_Section(this, section) });
        if !((secptr).is_null()) {
            return (unsafe {
                IndexClass_INIClass_INIEntry_ptr_::Count(&raw const (*secptr).EntryIndex)
            });
        }
        return (0);
    }
pub unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> *mut INIClass_INIEntry {
        let mut secptr: *mut INIClass_INISection =
            (unsafe { INIClass::Find_Section(this, section) });
        if !((secptr).is_null()) {
            return (unsafe {
                INIClass_INISection::Find_Entry(&raw const (*(secptr).cast_const()), entry)
            });
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut index: i32,
    ) -> *const c_char {
        let mut secptr: *mut INIClass_INISection =
            (unsafe { INIClass::Find_Section(this, section) });
        if (!((secptr).is_null()))
            && ((index)
                < (unsafe {
                    IndexClass_INIClass_INIEntry_ptr_::Count(&raw const (*secptr).EntryIndex)
                }))
        {
            let mut entryptr: *mut INIClass_INIEntry =
                (unsafe { List_INIClass_INIEntry_::First(&raw const (*secptr).EntryList) });
            'loop_: while (!((entryptr).is_null()))
                && (unsafe { Node_INIClass_INIEntry_::Is_Valid(&raw const (*entryptr) as *const INIClass_INIEntry as *const Node_INIClass_INIEntry_) })
            {
                if ((index) == (0)) {
                    return ((*entryptr).Entry).cast_const();
                }
                index.postfix_dec();
                entryptr = (unsafe { Node_INIClass_INIEntry_::Next(&raw const (*entryptr) as *const INIClass_INIEntry as *const Node_INIClass_INIEntry_) });
            }
        }
        return std::ptr::null();
    }
pub unsafe fn Put_UUBlock(
        this: *mut Self,
        mut section: *const c_char,
        mut block: *const c_void,
        mut len: i32,
    ) -> bool {
        if (((section).is_null()) || ((block).is_null())) || ((len) < (1)) {
            return (false);
        }
        (unsafe { INIClass::Clear(this, section, std::ptr::null()) });
        let mut straw: BufferStraw = std::mem::zeroed();
    BufferStraw::construct_2(&raw mut straw, block, len);
        let mut bstraw: Base64Straw = std::mem::zeroed();
    Base64Straw::construct(&raw mut bstraw, Base64Straw_CodeControl_ENCODE);
        (unsafe { Straw::Get_From_4(&raw mut bstraw as *mut Base64Straw as *mut Straw, &mut straw as *mut BufferStraw as *mut Straw) });
        let mut counter: i32 = 1;
        'loop_: while true {
            let mut buffer: [c_char; 71] = [(0 as c_char); 71];
            let mut sbuffer: [c_char; 32] = [(0 as c_char); 32];
            let mut length: i32 = (unsafe {
                let _source: *mut c_void = (buffer.as_mut_ptr() as *mut c_void);
                let _slen: i32 = (((::std::mem::size_of::<[c_char; 71]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                bstraw.Get(_source, _slen)
            });
            buffer[(length) as usize] = ('\0' as c_char);
            if ((length) == (0)) {
                break;
            }
            (unsafe {
                cnc_sprintf(
                    sbuffer.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([(counter).into()]),
                )
            });
            (unsafe {
                INIClass::Put_String(
                    this,
                    section,
                    (sbuffer.as_mut_ptr()).cast_const(),
                    (buffer.as_mut_ptr()).cast_const(),
                )
            });
            counter.postfix_inc();
        }
        return (true);
    }
pub unsafe fn Get_UUBlock(
        this: *const Self,
        mut section: *const c_char,
        mut block: *mut c_void,
        mut len: i32,
    ) -> i32 {
        if (section).is_null() {
            return (0);
        }
        let mut b64pipe: Base64Pipe = std::mem::zeroed();
    Base64Pipe::construct(&raw mut b64pipe, Base64Pipe_CodeControl_DECODE);
        let mut bpipe: BufferPipe = std::mem::zeroed();
    BufferPipe::construct_2(&raw mut bpipe, block, len);
        (unsafe { Pipe::Put_To_6(&raw mut b64pipe as *mut Base64Pipe as *mut Pipe, &raw mut bpipe as *mut BufferPipe as *mut Pipe) });
        let mut total: i32 = 0;
        let mut counter: i32 = (unsafe { INIClass::Entry_Count(this, section) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (counter)) {
                'for_body: {
                    let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                    let mut length: i32 = (unsafe {
                        let _section: *const c_char = section;
                        let _entry: *const c_char =
                            (unsafe { INIClass::Get_Entry(this, section, index) });
                        let _buffer: *mut c_char = buffer.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                        INIClass::Get_String(this, _section, _entry, c"=".as_ptr(), _buffer, _size)
                    });
                    let mut outcount: i32 = (unsafe {
                        Base64Pipe::Put(&mut b64pipe, (buffer.as_mut_ptr() as *const c_void), length)
                    });
                    total += outcount;
                }
                index.postfix_inc();
            }
        }
        total += (unsafe { Base64Pipe::End(&mut b64pipe) });
        return (total);
    }
pub unsafe fn Put_TextBlock(
        this: *mut Self,
        mut section: *const c_char,
        mut text: *const c_char,
    ) -> bool {
        if (section).is_null() {
            return (false);
        }
        (unsafe { INIClass::Clear(this, section, std::ptr::null()) });
        let mut index: i32 = 1;
        'loop_: while (!((text).is_null())) && (((*text) as c_char) != 0) {
            let mut buffer: [c_char; 128] = [(0 as c_char); 128];
            (unsafe { cnc_strncpy(buffer.as_mut_ptr(), text, 75_usize) });
            buffer[(75) as usize] = ('\0' as c_char);
            let mut b: [c_char; 32] = [(0 as c_char); 32];
            (unsafe { cnc_sprintf(b.as_mut_ptr(), c"%d".as_ptr(), Box::new([(index).into()])) });
            let mut count: i32 = ((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as i32);
            if ((count) > (0)) {
                if ((count) >= (75)) {
                    'loop__4: while (count != 0) {
                        let mut c: c_char = buffer[(count) as usize];
                        if ((unsafe { cnc_isspace((c as i32)) }) != 0) {
                            break;
                        }
                        count.postfix_dec();
                    }
                    if ((count) == (0)) {
                        break;
                    } else {
                        buffer[(count) as usize] = ('\0' as c_char);
                    }
                }
                (unsafe { strtrim(buffer.as_mut_ptr()) });
                (unsafe {
                    INIClass::Put_String(
                        this,
                        section,
                        (b.as_mut_ptr()).cast_const(),
                        (buffer.as_mut_ptr()).cast_const(),
                    )
                });
                index.postfix_inc();
                text = ((text as *mut c_char).offset((count) as isize)).cast_const();
            } else {
                break;
            }
        }
        return (true);
    }
pub unsafe fn Get_TextBlock(
        this: *const Self,
        mut section: *const c_char,
        mut buffer: *mut c_char,
        mut len: i32,
    ) -> i32 {
        if ((len) <= (0)) {
            return (0);
        }
        (*buffer.offset((0) as isize)) = ('\0' as c_char);
        if ((len) <= (1)) {
            return (0);
        }
        let mut elen: i32 = (unsafe { INIClass::Entry_Count(this, section) });
        let mut total: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (elen)) {
                'for_body: {
                    if ((index) > (0)) {
                        (*buffer.postfix_inc()) = (' ' as c_char);
                        len.postfix_dec();
                        total.postfix_inc();
                    }
                    (unsafe {
                        let _section: *const c_char = section;
                        let _entry: *const c_char =
                            (unsafe { INIClass::Get_Entry(this, section, index) });
                        INIClass::Get_String(this, _section, _entry, c"".as_ptr(), buffer, len)
                    });
                    let mut partial: i32 = ((cnc_strlen((buffer).cast_const())) as i32);
                    total += partial;
                    buffer = (buffer).wrapping_add(partial as usize);
                    len -= partial;
                    if ((len) <= (1)) {
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
        return (total);
    }
pub unsafe fn Put_Int(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut number: i32,
        mut format: i32,
    ) -> bool {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        'switch: {
            match { format } {
                __v if __v == 1 => {
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%Xh".as_ptr(),
                            Box::new([(number).into()]),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 2 => {
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"$%X".as_ptr(),
                            Box::new([(number).into()]),
                        )
                    });
                    break 'switch;
                }
                _ => {
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(number).into()]),
                        )
                    });
                    break 'switch;
                }
            }
        };
        return (unsafe {
            INIClass::Put_String(this, section, entry, (buffer.as_mut_ptr()).cast_const())
        });
    }
pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *mut INIClass_INIEntry =
            (unsafe { INIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            if (((*(*entryptr).Value) as i32) == (('$' as c_char) as i32)) {
                (unsafe {
                    ini_sscanf_hex(((*entryptr).Value), &mut defvalue)
                });
            } else {
                if ((unsafe {
                    cnc_tolower(
                        ((*(*entryptr).Value.offset(
                            ((cnc_strlen(((*entryptr).Value).cast_const())).wrapping_sub(1_usize))
                                as isize,
                        )) as i32),
                    )
                }) == (('h' as c_char) as i32))
                {
                    (unsafe {
                        ini_sscanf_hex(((*entryptr).Value), &mut defvalue)
                    });
                } else {
                    defvalue = (unsafe { cnc_atoi(((*entryptr).Value).cast_const()) });
                }
            }
        }
        return (defvalue);
    }
pub unsafe fn Put_Hex(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut number: i32,
    ) -> bool {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%X".as_ptr(),
                Box::new([(number).into()]),
            )
        });
        return (unsafe {
            INIClass::Put_String(this, section, entry, (buffer.as_mut_ptr()).cast_const())
        });
    }
pub unsafe fn Get_Hex(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *mut INIClass_INIEntry =
            (unsafe { INIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            (unsafe {
                ini_sscanf_hex(((*entryptr).Value), &mut defvalue)
            });
        }
        return (defvalue);
    }
pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut string: *const c_char,
    ) -> bool {
        if ((section).is_null()) || ((entry).is_null()) {
            return (false);
        }
        let mut secptr: *mut INIClass_INISection =
            (unsafe { INIClass::Find_Section((this).cast_const(), section) });
        if (secptr).is_null() {
            secptr = {
                let mut __p: *mut INIClass_INISection =
                    Box::leak(Box::new(std::mem::zeroed()));
                INIClass_INISection::construct(__p, cnc_strdup(section));
                __p
            };
            if (secptr).is_null() {
                return (false);
            }
            (unsafe { GenericList::Add_Tail(&raw mut (*this).SectionList as *mut List_INIClass_INISection_ as *mut GenericList, secptr as *mut INIClass_INISection as *mut GenericNode) });
            (unsafe {
                let _id: i32 =
                    (unsafe { INIClass_INISection::Index_ID(&raw const (*(secptr).cast_const())) });
                let _data: *mut INIClass_INISection = secptr;
                IndexClass_INIClass_INISection_ptr_::Add_Index(
                    &raw mut (*this).SectionIndex,
                    _id,
                    _data,
                )
            });
        }
        let mut entryptr: *mut INIClass_INIEntry = (unsafe {
            INIClass_INISection::Find_Entry(&raw const (*(secptr).cast_const()), entry)
        });
        if !((entryptr).is_null()) {
            (unsafe {
                IndexClass_INIClass_INIEntry_ptr_::Remove_Index(
                    &raw mut (*secptr).EntryIndex,
                    (unsafe { INIClass_INIEntry::Index_ID(&raw const (*(entryptr).cast_const())) }),
                )
            });
            {
                let mut __p = entryptr;
                if !__p.is_null() {

                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        if (!((string).is_null())) && ((cnc_strlen(string)) > (0_usize)) {
            entryptr = {
                let mut __p: *mut INIClass_INIEntry =
                    Box::leak(Box::new(std::mem::zeroed()));
                INIClass_INIEntry::construct(
                    __p,
                    cnc_strdup(entry),
                    cnc_strdup(string),
                );
                __p
            };
            if (entryptr).is_null() {
                return (false);
            }
            (unsafe { GenericList::Add_Tail(&raw mut (*secptr).EntryList as *mut List_INIClass_INIEntry_ as *mut GenericList, entryptr as *mut INIClass_INIEntry as *mut GenericNode) });
            (unsafe {
                let _id: i32 =
                    (unsafe { INIClass_INIEntry::Index_ID(&raw const (*(entryptr).cast_const())) });
                let _data: *mut INIClass_INIEntry = entryptr;
                IndexClass_INIClass_INIEntry_ptr_::Add_Index(
                    &raw mut (*secptr).EntryIndex,
                    _id,
                    _data,
                )
            });
        }
        return (true);
    }
pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *const c_char,
        mut buffer: *mut c_char,
        mut size: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            if (!((buffer).is_null())) && ((size) > (0)) {
                (*buffer.offset((0) as isize)) = ('\0' as c_char);
            }
            return (0);
        }
        let mut entryptr: *mut INIClass_INIEntry =
            (unsafe { INIClass::Find_Entry(this, section, entry) });
        if !(entryptr).is_null() {
            if !((*entryptr).Value).is_null() {
                defvalue = ((*entryptr).Value).cast_const();
            }
        }
        if ((buffer).is_null()) || (!(size != 0)) {
            return (0);
        } else if (defvalue).is_null() {
            (*buffer.offset((0) as isize)) = ('\0' as c_char);
            return (0);
        } else if (((buffer).cast_const()) == (defvalue)) {
            return ((cnc_strlen((buffer).cast_const())) as i32);
        } else {
            (unsafe { cnc_strncpy(buffer, defvalue, (size as usize)) });
            (*buffer.offset(((size) - (1)) as isize)) = ('\0' as c_char);
            (unsafe { strtrim(buffer) });
            return ((cnc_strlen((buffer).cast_const())) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Put_Bool(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: bool,
    ) -> bool {
        if value {
            return (unsafe { INIClass::Put_String(this, section, entry, c"yes".as_ptr()) });
        } else {
            return (unsafe { INIClass::Put_String(this, section, entry, c"no".as_ptr()) });
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: bool,
    ) -> bool {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *mut INIClass_INIEntry =
            (unsafe { INIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            'switch: {
                match {
                    {
                        let mut __tmp_28 = { ((*(*entryptr).Value) as i32) };
                        if (0..=255).contains(&__tmp_28) {
                            (__tmp_28 as u8).to_ascii_uppercase() as i32
                        } else {
                            __tmp_28
                        }
                    }
                } {
                    __v if __v == (('Y' as c_char) as i32)
                        || __v == (('T' as c_char) as i32)
                        || __v == (('1' as c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as c_char) as i32)
                        || __v == (('F' as c_char) as i32)
                        || __v == (('0' as c_char) as i32) =>
                    {
                        return (false);
                    }
                    _ => {}
                }
            };
        }
        return (defvalue);
    }
pub unsafe fn Put_PKey(this: *mut Self, key: *const PKey) -> bool {
        let mut buffer: [c_char; 512] = [(0 as c_char); 512];
        let mut len: i32 = (unsafe {
            PKey::Encode_Modulus(
                &raw const (*key),
                (buffer.as_mut_ptr() as *mut c_void),
            )
        });
        (unsafe {
            INIClass::Put_UUBlock(
                this,
                c"PublicKey".as_ptr(),
                (buffer.as_mut_ptr() as *const c_void),
                len,
            )
        });
        len = (unsafe {
            PKey::Encode_Exponent(
                &raw const (*key),
                (buffer.as_mut_ptr() as *mut c_void),
            )
        });
        (unsafe {
            INIClass::Put_UUBlock(
                this,
                c"PrivateKey".as_ptr(),
                (buffer.as_mut_ptr() as *const c_void),
                len,
            )
        });
        return (true);
    }
pub unsafe fn Get_PKey(this: *const Self, mut fast: bool) -> PKey {
        let mut key: PKey = std::mem::zeroed();
        let mut buffer: [c_char; 512] = [(0 as c_char); 512];
        if fast {
            let mut exp: Int_64_ = {
                let mut __v: Int_64_ = std::mem::zeroed();
                Int_64_::construct_1(&raw mut __v, (unsafe { PKey::Fast_Exponent() }));
                __v
            };
            (unsafe { Int_64_::DEREncode(&raw const exp, (buffer.as_mut_ptr() as *mut u8)) });
            (unsafe {
                PKey::Decode_Exponent(&raw mut key, (buffer.as_mut_ptr() as *mut c_void))
            });
        } else {
            (unsafe {
                let _block: *mut c_void = (buffer.as_mut_ptr() as *mut c_void);
                let _len: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
                INIClass::Get_UUBlock(this, c"PrivateKey".as_ptr(), _block, _len)
            });
            (unsafe {
                PKey::Decode_Exponent(&raw mut key, (buffer.as_mut_ptr() as *mut c_void))
            });
        }
        (unsafe {
            let _block: *mut c_void = (buffer.as_mut_ptr() as *mut c_void);
            let _len: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
            INIClass::Get_UUBlock(this, c"PublicKey".as_ptr(), _block, _len)
        });
        (unsafe {
            PKey::Decode_Modulus(&raw mut key, (buffer.as_mut_ptr() as *mut c_void))
        });
        return (key);
    }
pub unsafe fn Get_Fixed(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *mut fixed,
    ) {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        let mut retval: fixed = unsafe { std::ptr::read(defvalue) };
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut _arg0, (buffer.as_mut_ptr()).cast_const());
                retval = _arg0;
            });
        }
        std::ptr::write(__return, retval);;
        return;
    }
pub unsafe fn Put_Fixed(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: *mut fixed,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(
                this,
                section,
                entry,
                (unsafe { fixed::As_ASCII(&raw const (*value)) }),
            )
        });
    }
pub unsafe fn Strip_Comments(mut buffer: *mut c_char) {
        if !((buffer).is_null()) {
            let mut comment: *mut c_char =
                (unsafe { cnc_strchr(buffer, ((';' as c_char) as i32)) });
            if !(comment).is_null() {
                (*comment) = ('\0' as c_char);
                (unsafe { strtrim(buffer) });
            }
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct Buffer {
    BufferPtr: *mut c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut c_char {
        return ((*this).BufferPtr as *mut c_char);
    }
pub unsafe fn Get_Buffer(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((*this).Size);
    }
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_1(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_3(this: *mut Self, mut buffer: *const c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_4(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0)) {
            (*this).BufferPtr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).IsAllocated = true;
        }
    }
pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let mut __p = (*this).BufferPtr;
                if !__p.is_null() {
                    drop(Vec::from_raw_parts(__p as *mut c_char, ((*this).Size as usize), ((*this).Size as usize)));
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).IsAllocated = false;
    }
}
#[repr(C)]

pub struct BufferPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    BufferPtr: Buffer,
    Index: i32,
}
impl BufferPipe {
pub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {
        Buffer::construct_1(&raw mut (*this).BufferPtr, buffer, length);
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
pub unsafe fn Put(&mut self, mut source: *const c_void, mut slen: i32) -> i32 {
        let mut total: i32 = 0;
        if ((unsafe { BufferPipe::Is_Valid((self as *mut BufferPipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            let mut len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut c_char)
                            .offset((self.Index) as isize)
                            as *mut c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                    }
                    __tmp_0
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
pub type Base64Pipe_CodeControl = u32;
pub const Base64Pipe_CodeControl_ENCODE: Base64Pipe_CodeControl = 0;
pub const Base64Pipe_CodeControl_DECODE: Base64Pipe_CodeControl = 1;
#[repr(C)]
#[derive(Default)]
pub struct Base64Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: PipeKind,

    Control: Base64Pipe_CodeControl,
    Counter: i32,
    CBuffer: [c_char; 4],
    PBuffer: [c_char; 3],
}
impl Base64Pipe {
pub unsafe fn construct(this: *mut Self, mut control: Base64Pipe_CodeControl) {
        (&raw mut (*this).Kind).write(PipeKind::Base64Pipe);
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).CBuffer).write([(0 as c_char); 4]);
        (&raw mut (*this).PBuffer).write([(0 as c_char); 3]);
    }
pub unsafe fn Put(&mut self, mut source: *const c_void, mut slen: i32) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };

        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { Pipe::Put(&mut *chain, source, slen) });
        }
        let mut total: i32 = 0;
        let mut from: *mut c_char = std::ptr::null_mut();
        let mut fromsize: i32 = 0_i32;
        let mut to: *mut c_char = std::ptr::null_mut();
        let mut tosize: i32 = 0_i32;
        if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
            from = self.PBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[c_char; 3]>() as i32);
            to = self.CBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[c_char; 4]>() as i32);
        } else {
            from = self.CBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[c_char; 4]>() as i32);
            to = self.PBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[c_char; 3]>() as i32);
        }
        if ((self.Counter) > (0)) {
            let mut len: i32 = if ((slen) < ((fromsize) - (self.Counter))) {
                slen
            } else {
                ((fromsize) - (self.Counter))
            };
            {
                let mut __tmp_0 = {
                    ((&mut (*from.offset((self.Counter) as isize)) as *mut c_char)
                        as *mut c_void)
                };
                let mut __tmp_1 = { (len as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                }
                __tmp_0
            };
            self.Counter += len;
            slen -= len;
            source =
                ((source as *mut c_char).offset((len) as isize) as *const c_void);
            if ((self.Counter) == (fromsize)) {
                let mut outcount: i32 = 0_i32;
                if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                    outcount = (unsafe {
                        Base64_Encode_59(
                            (from as *const c_void),
                            fromsize,
                            (to as *mut c_void),
                            tosize,
                        )
                    });
                } else {
                    outcount = (unsafe {
                        Base64_Decode_60(
                            (from as *const c_void),
                            fromsize,
                            (to as *mut c_void),
                            tosize,
                        )
                    });
                }
                total += (unsafe { Pipe::Put(&mut *chain, (to as *const c_void), outcount) });
                self.Counter = 0;
            }
        }
        'loop_: while ((slen) >= (fromsize)) {
            let mut outcount: i32 = 0_i32;
            if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                outcount = (unsafe {
                    Base64_Encode_59(source, fromsize, (to as *mut c_void), tosize)
                });
            } else {
                outcount = (unsafe {
                    Base64_Decode_60(source, fromsize, (to as *mut c_void), tosize)
                });
            }
            source = ((source as *mut c_char).offset((fromsize) as isize)
                as *const c_void);
            total += (unsafe { Pipe::Put(&mut *chain, (to as *const c_void), outcount) });
            slen -= fromsize;
        }
        if ((slen) > (0)) {
            {
                let mut __tmp_2 = { (from as *mut c_void) };
                let mut __tmp_3 = { (slen as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_2, __tmp_3)
                }
                __tmp_2
            };
            self.Counter = slen;
        }
        return (total);
    }
pub unsafe fn Flush(&mut self) -> i32 {
        let chain: *mut Pipe = unsafe { std::ptr::from_mut(self).cast::<Pipe>() };

        let mut len: i32 = 0;
        if (self.Counter != 0) {
            if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                let chars: i32 = (unsafe {
                    let _source: *const c_void =
                        (self.PBuffer.as_mut_ptr() as *const c_void);
                    let _slen: i32 = self.Counter;
                    let _dest: *mut c_void =
                        (self.CBuffer.as_mut_ptr() as *mut c_void);
                    let _dlen: i32 = (::std::mem::size_of::<[c_char; 4]>() as i32);
                    Base64_Encode_59(_source, _slen, _dest, _dlen)
                });
                len += (unsafe {
                    let _source: *const c_void =
                        (self.CBuffer.as_mut_ptr() as *const c_void);
                    Pipe::Put(&mut *chain, _source, chars)
                });
            } else {
                let chars: i32 = (unsafe {
                    let _source: *const c_void =
                        (self.CBuffer.as_mut_ptr() as *const c_void);
                    let _slen: i32 = self.Counter;
                    let _dest: *mut c_void =
                        (self.PBuffer.as_mut_ptr() as *mut c_void);
                    let _dlen: i32 = (::std::mem::size_of::<[c_char; 3]>() as i32);
                    Base64_Decode_60(_source, _slen, _dest, _dlen)
                });
                len += (unsafe {
                    let _source: *const c_void =
                        (self.PBuffer.as_mut_ptr() as *const c_void);
                    Pipe::Put(&mut *chain, _source, chars)
                });
            }
            self.Counter = 0;
        }
        len += (unsafe { Pipe::Flush(&mut *chain, ) });
        return (len);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct BufferStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
pub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {
        Buffer::construct_1(
            &raw mut (*this).BufferPtr,
            (buffer as *mut c_void),
            length,
        );
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
pub unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        let mut total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let mut len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut c_char)
                            .offset((self.Index) as isize)
                            as *const c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, source, __tmp_1)
                    }
                    source
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
pub type Base64Straw_CodeControl = u32;
pub const Base64Straw_CodeControl_ENCODE: Base64Straw_CodeControl = 0;
pub const Base64Straw_CodeControl_DECODE: Base64Straw_CodeControl = 1;
#[repr(C)]
#[derive(Default)]
pub struct Base64Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: StrawKind,

    Control: Base64Straw_CodeControl,
    Counter: i32,
    CBuffer: [c_char; 4],
    PBuffer: [c_char; 3],
}
impl Base64Straw {
pub unsafe fn construct(this: *mut Self, mut control: Base64Straw_CodeControl) {
        (&raw mut (*this).Kind).write(StrawKind::Base64Straw);
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).CBuffer).write([(0 as c_char); 4]);
        (&raw mut (*this).PBuffer).write([(0 as c_char); 3]);
    }
pub unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        let chain: *mut Straw = unsafe { std::ptr::from_mut(self).cast::<Straw>() };

        let mut total: i32 = 0;
        let mut from: *mut c_char = std::ptr::null_mut();
        let mut fromsize: i32 = 0_i32;
        let mut to: *mut c_char = std::ptr::null_mut();
        let mut tosize: i32 = 0_i32;
        if ((self.Control as i32) == (Base64Straw_CodeControl_ENCODE as i32)) {
            from = self.PBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[c_char; 3]>() as i32);
            to = self.CBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[c_char; 4]>() as i32);
        } else {
            from = self.CBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[c_char; 4]>() as i32);
            to = self.PBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[c_char; 3]>() as i32);
        }
        'loop_: while ((slen) > (0)) {
            if ((self.Counter) > (0)) {
                let mut len: i32 = if ((slen) < (self.Counter)) {
                    slen
                } else {
                    self.Counter
                };
                {
                    let mut __tmp_0 = {
                        ((&mut (*to.offset(((tosize) - (self.Counter)) as isize))
                            as *mut c_char) as *const c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, source, __tmp_1)
                    }
                    source
                };
                self.Counter -= len;
                slen -= len;
                source =
                    ((source as *mut c_char).offset((len) as isize) as *mut c_void);
                total += len;
            }
            if ((slen) == (0)) {
                break;
            }
            let incount: i32 = (unsafe { Straw::Get(&mut *chain, (from as *mut c_void), fromsize) });
            if ((self.Control as i32) == (Base64Straw_CodeControl_ENCODE as i32)) {
                self.Counter = (unsafe {
                    Base64_Encode_59(
                        (from as *const c_void),
                        incount,
                        (to as *mut c_void),
                        tosize,
                    )
                });
            } else {
                self.Counter = (unsafe {
                    Base64_Decode_60(
                        (from as *const c_void),
                        incount,
                        (to as *mut c_void),
                        tosize,
                    )
                });
            }
            if ((self.Counter) == (0)) {
                break;
            }
        }
        return (total);
    }
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn strtrim(mut buffer: *mut c_char) {
    if !(buffer).is_null() {
        let mut source: *mut c_char = buffer;
        'loop_: while ((unsafe { cnc_isspace(((*source) as i32)) }) != 0) {
            source.postfix_inc();
        }
        if ((source) != (buffer)) {
            (unsafe { cnc_strcpy(buffer, (source).cast_const()) });
        }
        {
            let mut index: i32 =
                (((cnc_strlen((buffer).cast_const())).wrapping_sub(1_usize)) as i32);
            'loop_: while ((index) >= (0)) {
                'for_body: {
                    if ((unsafe { cnc_isspace(((*buffer.offset((index) as isize)) as i32)) }) != 0) {
                        (*buffer.offset((index) as isize)) = ('\0' as c_char);
                    } else {
                        break 'loop_;
                    }
                }
                index.postfix_dec();
            }
        }
    }
}
pub unsafe fn Read_Line_48(
    file: *mut Straw,
    mut buffer: *mut c_char,
    mut len: i32,
    eof: *mut bool,
) -> i32 {
    if ((len) == (0)) || ((buffer).is_null()) {
        return (0);
    }
    let mut count: i32 = 0;
    'loop_: while true {
        let mut c: c_char = (0 as c_char);
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&mut c as *mut c_char) as *mut c_void);
            let _slen: i32 = (::std::mem::size_of::<c_char>() as i32);
            straw_dispatch_Get(file, _buffer, _slen)
        }) as usize)
            != (::std::mem::size_of::<c_char>()))
        {
            (*eof) = true;
            (*buffer.offset((0) as isize)) = ('\0' as c_char);
            break;
        }
        if ((c as i32) == (('\n' as c_char) as i32)) {
            break;
        }
        if ((c as i32) != (('\r' as c_char) as i32)) && (((count) + (1)) < (len)) {
            (*buffer.offset((count.postfix_inc()) as isize)) = c;
        };
    }
    (*buffer.offset((count) as isize)) = ('\0' as c_char);
    (unsafe { strtrim(buffer) });
    return ((cnc_strlen((buffer).cast_const())) as i32);
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _pad_61_SyncCell<T>(T);
impl<T> std::ops::Deref for _pad_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _pad_61_SyncCell<T> {}
unsafe impl<T> Send for _pad_61_SyncCell<T> {}

unsafe fn __static_init__pad_61() -> _pad_61_SyncCell<*const c_char> {
    _pad_61_SyncCell(unsafe {  c"=".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static _pad_61: std::sync::OnceLock<_pad_61_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _pad_61_get() -> &'static *const c_char {
    &_pad_61.get_or_init(|| unsafe { __static_init__pad_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _pad_61_get_mut() -> &'static mut *const c_char {
    let cell = _pad_61.get_or_init(|| unsafe { __static_init__pad_61() });
    &mut (*(cell as *const _pad_61_SyncCell<*const c_char> as *mut _pad_61_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _encoder_62_SyncCell<T>(T);
impl<T> std::ops::Deref for _encoder_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _encoder_62_SyncCell<T> {}
unsafe impl<T> Send for _encoder_62_SyncCell<T> {}

unsafe fn __static_init__encoder_62() -> _encoder_62_SyncCell<*const c_char> {
    _encoder_62_SyncCell(unsafe {
        c"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_ptr()

    })
}

/// The static, initialised exactly once.
pub static _encoder_62: std::sync::OnceLock<_encoder_62_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _encoder_62_get() -> &'static *const c_char {
    &_encoder_62.get_or_init(|| unsafe { __static_init__encoder_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _encoder_62_get_mut() -> &'static mut *const c_char {
    let cell = _encoder_62.get_or_init(|| unsafe { __static_init__encoder_62() });
    &mut (*(cell as *const _encoder_62_SyncCell<*const c_char> as *mut _encoder_62_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _decoder_63_SyncCell<T>(T);
impl<T> std::ops::Deref for _decoder_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _decoder_63_SyncCell<T> {}
unsafe impl<T> Send for _decoder_63_SyncCell<T> {}

unsafe fn __static_init__decoder_63() -> _decoder_63_SyncCell<[u8; 256]> {
    _decoder_63_SyncCell(unsafe {
    [
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,