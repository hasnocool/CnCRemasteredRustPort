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
    pub FirstNode: GenericNode,
    pub LastNode: GenericNode,
}
impl List_INIClass_INIEntry_ {
    pub unsafe fn First(this: *const Self) -> *mut INIClass_INIEntry {
        return ((unsafe { GenericList::First((this as *const List_INIClass_INIEntry_ as *const GenericList)) }) as *mut INIClass_INIEntry);
    }
}
#[repr(C)]
pub struct List_INIClass_INISection_ {
    pub FirstNode: GenericNode,
    pub LastNode: GenericNode,
}
impl List_INIClass_INISection_ {
    pub unsafe fn First(this: *const Self) -> *mut INIClass_INISection {
        return ((unsafe { GenericList::First((this as *const List_INIClass_INISection_ as *const GenericList)) }) as *mut INIClass_INISection);
    }
}
#[repr(C)]
#[derive(Default)]
pub struct Node_INIClass_INIEntry_ {
    pub NextNode: *mut GenericNode,
    pub PrevNode: *mut GenericNode,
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
    pub NextNode: *mut GenericNode,
    pub PrevNode: *mut GenericNode,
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
    pub Fraction: u16,
    pub Whole: u16,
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
                    ((unsafe { cnc_lrotl_45((*this).CRC, 1) }).wrapping_add(longptr.read_unaligned()));
                longptr = longptr.add(1);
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
            return (!((unsafe { INIClass::Find_Section(this as *mut INIClass, section) }).is_null()));
        }
        return (!((unsafe { INIClass::Find_Entry(this as *mut INIClass, section, entry) }).is_null()));
    }
pub unsafe fn Section_Present(this: *const Self, mut section: *const c_char) -> bool {
        return (!((unsafe { INIClass::Find_Section(this as *mut INIClass, section) }).is_null()));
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
                (unsafe { INIClass::Clear(this as *mut INIClass, std::ptr::null(), std::ptr::null()) });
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
                    (unsafe { INIClass::Clear(this as *mut INIClass, std::ptr::null(), std::ptr::null()) });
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
            (unsafe { INIClass::Find_Section(this as *mut INIClass, section) });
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
            (unsafe { INIClass::Find_Section(this as *mut INIClass, section) });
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
            (unsafe { INIClass::Find_Section(this as *mut INIClass, section) });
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
        (unsafe { INIClass::Clear(this as *mut INIClass, section, std::ptr::null()) });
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
                    this as *mut INIClass,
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
        let mut counter: i32 = (unsafe { INIClass::Entry_Count(this as *mut INIClass, section) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (counter)) {
                'for_body: {
                    let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                    let mut length: i32 = (unsafe {
                        let _section: *const c_char = section;
                        let _entry: *const c_char =
                            (unsafe { INIClass::Get_Entry(this as *mut INIClass, section, index) });
                        let _buffer: *mut c_char = buffer.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                        INIClass::Get_String(this as *mut INIClass, _section, _entry, c"=".as_ptr(), _buffer, _size)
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
        (unsafe { INIClass::Clear(this as *mut INIClass, section, std::ptr::null()) });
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
                        this as *mut INIClass,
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
        let mut elen: i32 = (unsafe { INIClass::Entry_Count(this as *mut INIClass, section) });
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
                            (unsafe { INIClass::Get_Entry(this as *mut INIClass, section, index) });
                        INIClass::Get_String(this as *mut INIClass, _section, _entry, c"".as_ptr(), buffer, len)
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
            INIClass::Put_String(this as *mut INIClass, section, entry, (buffer.as_mut_ptr()).cast_const())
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
            (unsafe { INIClass::Find_Entry(this as *mut INIClass, section, entry) });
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
            INIClass::Put_String(this as *mut INIClass, section, entry, (buffer.as_mut_ptr()).cast_const())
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
            (unsafe { INIClass::Find_Entry(this as *mut INIClass, section, entry) });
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
            (unsafe { INIClass::Find_Entry(this as *mut INIClass, section, entry) });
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
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"yes".as_ptr()) });
        } else {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"no".as_ptr()) });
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
            (unsafe { INIClass::Find_Entry(this as *mut INIClass, section, entry) });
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
                this as *mut INIClass,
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
                this as *mut INIClass,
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
                INIClass::Get_UUBlock(this as *mut INIClass, c"PrivateKey".as_ptr(), _block, _len)
            });
            (unsafe {
                PKey::Decode_Exponent(&raw mut key, (buffer.as_mut_ptr() as *mut c_void))
            });
        }
        (unsafe {
            let _block: *mut c_void = (buffer.as_mut_ptr() as *mut c_void);
            let _len: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
            INIClass::Get_UUBlock(this as *mut INIClass, c"PublicKey".as_ptr(), _block, _len)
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
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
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
                this as *mut INIClass,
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

    /// Dispatch tag (base prefix): this segment is a buffer sink.
    pub Kind: PipeKind,

    BufferPtr: Buffer,
    Index: i32,
}
impl BufferPipe {
pub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {
        (&raw mut (*this).Kind).write(PipeKind::BufferPipe);
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {
        (&raw mut (*this).Kind).write(PipeKind::BufferPipe);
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

    /// Dispatch tag (base prefix): this segment is a buffer source.
    pub Kind: StrawKind,

    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
pub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {
        (&raw mut (*this).Kind).write(StrawKind::BufferStraw);
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {
        (&raw mut (*this).Kind).write(StrawKind::BufferStraw);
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
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 62_u8,
        254_u8, 254_u8, 254_u8, 63_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8,
        60_u8, 61_u8, 254_u8, 254_u8, 254_u8, 255_u8, 254_u8, 254_u8, 254_u8, 0_u8, 1_u8, 2_u8,
        3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8, 14_u8, 15_u8, 16_u8,
        17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8,
        35_u8, 36_u8, 37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8,
        48_u8, 49_u8, 50_u8, 51_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _decoder_63: std::sync::OnceLock<_decoder_63_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _decoder_63_get() -> &'static [u8; 256] {
    &_decoder_63.get_or_init(|| unsafe { __static_init__decoder_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _decoder_63_get_mut() -> &'static mut [u8; 256] {
    let cell = _decoder_63.get_or_init(|| unsafe { __static_init__decoder_63() });
    &mut (*(cell as *const _decoder_63_SyncCell<[u8; 256]> as *mut _decoder_63_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PacketChars_64_SyncCell<T>(T);
impl<T> std::ops::Deref for PacketChars_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PacketChars_64_SyncCell<T> {}
unsafe impl<T> Send for PacketChars_64_SyncCell<T> {}

unsafe fn __static_init_PacketChars_64() -> PacketChars_64_SyncCell<i32> {
    PacketChars_64_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static PacketChars_64: std::sync::OnceLock<PacketChars_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PacketChars_64_get() -> &'static i32 {
    &PacketChars_64.get_or_init(|| unsafe { __static_init_PacketChars_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PacketChars_64_get_mut() -> &'static mut i32 {
    let cell = PacketChars_64.get_or_init(|| unsafe { __static_init_PacketChars_64() });
    &mut (*(cell as *const PacketChars_64_SyncCell<i32> as *mut PacketChars_64_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_65 {
    pub C3: u8,
    pub C2: u8,
    pub C1: u8,
    pub pad: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union PacketType {
    pub Char: anon_65,
    pub Raw: u32,
}
impl Default for PacketType {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Base64_Encode_59(
    mut source: *const c_void,
    mut slen: i32,
    mut dest: *mut c_void,
    mut dlen: i32,
) -> i32 {
    if ((((source).is_null()) || ((slen) == (0))) || ((dest).is_null())) || ((dlen) == (0)) {
        return (0);
    }
    let mut total: i32 = 0;
    let mut sptr: *const u8 = (source as *const u8);
    let mut dptr: *mut u8 = (dest as *mut u8);
    'loop_: while ((slen) > (0))
        && ((dlen) >= (*PacketChars_64_get_mut()))
    {
        let mut packet: PacketType = <PacketType>::default();
        let mut pad: i32 = 0;
        packet.Raw = 0_u32;
        packet.Char.C1 = (*sptr.postfix_inc());
        slen.postfix_dec();
        if (slen != 0) {
            packet.Char.C2 = (*sptr.postfix_inc());
            slen.postfix_dec();
        } else {
            pad.postfix_inc();
        }
        if (slen != 0) {
            packet.Char.C3 = (*sptr.postfix_inc());
            slen.postfix_dec();
        } else {
            pad.postfix_inc();
        }
        (*dptr.postfix_inc()) = ((*(*_encoder_62_get_mut())
            .offset((((packet.Raw) >> (18)) & (63_u32)) as isize))
            as u8);
        (*dptr.postfix_inc()) = ((*(*_encoder_62_get_mut())
            .offset((((packet.Raw) >> (12)) & (63_u32)) as isize))
            as u8);
        if ((pad) < (2)) {
            (*dptr.postfix_inc()) =
                ((*(*_encoder_62_get_mut())
                    .offset((((packet.Raw) >> (6)) & (63_u32)) as isize)) as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*_pad_61_get_mut())
                .offset((0) as isize)) as u8);
        }
        if ((pad) < (1)) {
            (*dptr.postfix_inc()) =
                ((*(*_encoder_62_get_mut())
                    .offset(((packet.Raw) & (63_u32)) as isize)) as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*_pad_61_get_mut())
                .offset((0) as isize)) as u8);
        }
        dlen -= (*PacketChars_64_get_mut());
        total += (*PacketChars_64_get_mut());
    }
    if ((dlen) > (0)) {
        (*dptr) = (('\0' as c_char) as u8);
    }
    return (total);
}
pub unsafe fn Base64_Decode_60(
    mut source: *const c_void,
    mut slen: i32,
    mut dest: *mut c_void,
    mut dlen: i32,
) -> i32 {
    if ((((source).is_null()) || ((slen) == (0))) || ((dest).is_null())) || ((dlen) == (0)) {
        return (0);
    }
    let mut total: i32 = 0;
    let mut sptr: *const u8 = (source as *const u8);
    let mut dptr: *mut u8 = (dest as *mut u8);
    'loop_: while ((slen) > (0)) && ((dlen) > (0)) {
        let mut packet: PacketType = <PacketType>::default();
        packet.Raw = 0_u32;
        let mut pcount: i32 = 0;
        'loop__5: while ((pcount) < (*PacketChars_64_get_mut()))
            && ((slen) > (0))
        {
            let mut c: u8 = (*sptr.postfix_inc());
            slen.postfix_dec();
            let mut code: u8 =
                (*_decoder_63_get_mut())[(c) as usize];
            if ((code as i32) == (254)) {
                continue 'loop__5;
            }
            if ((code as i32) == (255)) {
                slen = 0;
                break;
            }
            'switch: {
                match { pcount } {
                    __v if __v == 0 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (18));
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (12));
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (6));
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        packet.Raw |= ((code as u32) & (63_u32));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            pcount.postfix_inc();
        }
        (*dptr.postfix_inc()) = packet.Char.C1;
        dlen.postfix_dec();
        total.postfix_inc();
        if ((dlen) > (0)) && ((pcount) > (2)) {
            (*dptr.postfix_inc()) = packet.Char.C2;
            dlen.postfix_dec();
            total.postfix_inc();
        }
        if ((dlen) > (0)) && ((pcount) > (3)) {
            (*dptr.postfix_inc()) = packet.Char.C3;
            dlen.postfix_dec();
            total.postfix_inc();
        }
    }
    return (total);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);

const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type anon_69 = u32;
pub const anon_69_SIGNIFICANT_BITS: anon_69 = 15;
pub type anon_70 = u32;
pub const anon_70_MULT_CONSTANT: anon_70 = 1103515245;
pub const anon_70_ADD_CONSTANT: anon_70 = 12345;
pub const anon_70_THROW_AWAY_BITS: anon_70 = 10;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RandomClass {
    pub Seed: u32,
}
impl RandomClass {
pub unsafe fn to_i32(this: *mut Self) -> i32 {
        return (unsafe { RandomClass::operator_call_3(this) });
    }
pub unsafe fn construct(this: *mut Self, mut seed: u32) {
        (&raw mut (*this).Seed).write(seed);
    }
pub unsafe fn operator_call_3(this: *mut Self) -> i32 {
        (*this).Seed = (((*this).Seed).wrapping_mul((anon_70_MULT_CONSTANT as u32)))
            .wrapping_add((anon_70_ADD_CONSTANT as u32));
        return (((((*this).Seed) >> (anon_70_THROW_AWAY_BITS as i32))
            & ((!((!0) << (anon_69_SIGNIFICANT_BITS as i32))) as u32)) as i32);
    }
pub unsafe fn operator_call_4(this: *mut Self, mut minval: i32, mut maxval: i32) -> i32 {
        if ((minval) == (maxval)) {
            return (minval);
        }
        if ((minval) > (maxval)) {
            let mut temp: i32 = minval;
            minval = maxval;
            maxval = temp;
        }
        let mut magnitude: i32 = ((maxval) - (minval));
        let mut highbit: i32 = ((anon_69_SIGNIFICANT_BITS as i32) - (1));
        'loop_: while (((magnitude) & ((1) << (highbit))) == (0)) && ((highbit) > (0)) {
            highbit.postfix_dec();
        }
        let mut mask: i32 = (!((!0_i64) << ((highbit) + (1))) as i32);
        let mut pick: i32 = ((magnitude) + (1));
        'loop_: while ((pick) > (magnitude)) {
            pick = ((unsafe { RandomClass::operator_call_3(this) }) & (mask));
        }
        return ((pick) + (minval));
    }
}
#[repr(C)]

pub struct RandomStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    SeedBits: i32,
    Current: i32,
    Random: [RandomClass; 32],
}

pub unsafe fn _Byte_Precision_71(mut value: u32) -> i32 {
    let mut byte_count: i32 = 0_i32;
    byte_count = (::std::mem::size_of::<u32>() as i32);
    'loop_: while (byte_count != 0) {
        'for_body: {
            if (((value) >> (((byte_count) - (1)) * (8))) != 0) {
                break 'loop_;
            }
        }
        byte_count.postfix_dec();
    }
    return (byte_count);
}
pub unsafe fn XMP_DER_Length_Encode_72(mut length: u32, mut output: *mut u8) -> i32 {
    assert!(!((output).is_null()));
    let mut header_length: i32 = 0;
    if ((length) <= (127_u32)) {
        (*output.offset((header_length.postfix_inc()) as isize)) = (length as u8);
    } else {
        (*output.offset((header_length.postfix_inc()) as isize)) =
            (((unsafe { _Byte_Precision_71(length) }) | (128)) as u8);
        {
            let mut byte_counter: i32 = (unsafe { _Byte_Precision_71(length) });
            'loop_: while (byte_counter != 0) {
                'for_body: {
                    (*output.offset((header_length.postfix_inc()) as isize)) =
                        (((length) >> (((byte_counter) - (1)) * (8))) as u8);
                }
                byte_counter.prefix_dec();
            }
        }
    }
    return (header_length);
}
pub unsafe fn XMP_DER_Encode_14(
    mut from: *const u32,
    mut output: *mut u8,
    mut precision: i32,
) -> i32 {
    assert!(!((from).is_null()));
    assert!(!((output).is_null()));
    assert!(((precision) > (0)));
    let mut buffer: [u8; 257] = [0_u8; 257];
    let mut header_count: i32 = 0;
    let mut number_count: u32 = (unsafe { XMP_Encode_73(buffer.as_mut_ptr(), from, precision) });
    (*output.offset((header_count.postfix_inc()) as isize)) = 2_u8;
    header_count += (unsafe {
        XMP_DER_Length_Encode_72(
            number_count,
            (&mut (*output.offset((header_count) as isize)) as *mut u8),
        )
    });
    {
        let mut __tmp_0 = {
            ((&mut (*output.offset((header_count) as isize)) as *mut u8) as *mut c_void)
        };
        let mut __tmp_1 = { (buffer.as_mut_ptr() as *const c_void) };
        let mut __tmp_2 = { (number_count as usize) };
        if __tmp_2 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
        }
        __tmp_0
    };
    return (((header_count as u32).wrapping_add(number_count)) as i32);
}
pub unsafe fn XMP_DER_Decode_68(mut result: *mut u32, mut input: *const u8, mut precision: i32) {
    assert!(!((result).is_null()));
    assert!(!((input).is_null()));
    assert!(((precision) > (0)));
    if (((*input.postfix_inc()) as i32) == (2)) {
        let mut byte_count: u32 = 0_u32;
        if ((((*input) as i32) & (128)) == (0)) {
            byte_count = ((*input.postfix_inc()) as u32);
        } else {
            let mut length: i32 = (((*input.postfix_inc()) as i32) & (127));
            if ((length) > (2)) {
                return;
            }
            byte_count = ((*input.postfix_inc()) as u32);
            if ((length) > (1)) {
                byte_count = (((byte_count) << (8)) | ((*input.postfix_inc()) as u32));
            }
        }
        if ((byte_count as usize)
            <= ((precision as usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))))
        {
            (unsafe { XMP_Signed_Decode_74(result, input, (byte_count as i32), precision) });
        }
    }
}
pub unsafe fn XMP_Encode_75(
    mut to: *mut u8,
    mut tobytes: u32,
    mut from: *const u32,
    mut precision: i32,
) -> u32 {
    assert!(!((to).is_null()));
    assert!(!((from).is_null()));
    assert!(((tobytes) > (0_u32)));
    assert!(((precision) > (0)));
    let mut frombytes: u32 =
        (((precision as usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as u32);
    let mut filler: u8 = ((if (unsafe { XMP_Is_Negative_4(from, precision) }) {
        255
    } else {
        0
    }) as u8);
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < (((tobytes).wrapping_sub(frombytes)) as i32)) {
        'for_body: {
            (*to.postfix_inc()) = filler;
        }
        index.postfix_inc();
    }
    let mut fptr: *const u8 = (from as *const u8).offset(
        (if ((tobytes) < (frombytes)) {
            (tobytes)
        } else {
            (frombytes)
        }) as isize,
    );
    index = 0;
    'loop_: while ((index)
        < ((if ((tobytes) < (frombytes)) {
            (tobytes)
        } else {
            (frombytes)
        }) as i32))
    {
        'for_body: {
            (*to.postfix_inc()) = ((fptr.prefix_dec_deref()));
        }
        index.postfix_inc();
    }
    return (tobytes);
}
pub unsafe fn XMP_Encode_73(mut to: *mut u8, mut from: *const u32, mut precision: i32) -> u32 {
    assert!(!((to).is_null()));
    assert!(!((from).is_null()));
    assert!(((precision) > (0)));
    let mut is_negative: bool = (unsafe { XMP_Is_Negative_4(from, precision) });
    let mut filler: u8 = ((if is_negative { 255 } else { 0 }) as u8);
    let mut number_ptr: *mut u8 = std::ptr::null_mut();
    let end: *mut u8 = (from as *mut u8);
    number_ptr = end.offset((precision) as isize).offset(-((1) as isize));
    'loop_: while ((number_ptr) > (end)) {
        'for_body: {
            if (((*number_ptr) as i32) != (filler as i32)) {
                break 'loop_;
            }
        }
        number_ptr.postfix_dec();
    }
    let mut index: u32 = 0_u32;
    if (((((*number_ptr) as i32) & (128)) != 0) && (!(is_negative)))
        || ((!((((*number_ptr) as i32) & (128)) != 0)) && (is_negative))
    {
        (*to.offset((index.postfix_inc()) as isize)) = filler;
    }
    (*to.offset((index.postfix_inc()) as isize)) = (*number_ptr);
    'loop_: while ((number_ptr) != (end)) {
        (*to.offset((index.postfix_inc()) as isize)) = ((number_ptr.prefix_dec_deref()));
    }
    return (index);
}
pub unsafe fn XMP_Signed_Decode_74(
    mut result: *mut u32,
    mut from: *const u8,
    mut frombytes: i32,
    mut precision: i32,
) {
    assert!(!((result).is_null()));
    assert!(!((from).is_null()));
    assert!(((frombytes) > (0)));
    assert!(((precision) > (0)));
    let mut filler: u8 = ((if ((((*from) as i32) & (128)) != 0) {
        255
    } else {
        0
    }) as u8);
    let mut fillcount: i32 = ((((precision as usize)
        .wrapping_mul((::std::mem::size_of::<u32>() as usize)))
    .wrapping_sub((frombytes as usize))) as i32);
    let mut dest: *mut u8 =
        ((&mut (*result.offset((precision) as isize)) as *mut u32) as *mut u32 as *mut u8);
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < (fillcount)) {
        'for_body: {
            *(dest.prefix_dec()) = filler;
        }
        index.postfix_inc();
    }
    index = 0;
    'loop_: while ((index) < (frombytes)) {
        'for_body: {
            *(dest.prefix_dec()) = (*from.postfix_inc());
        }
        index.postfix_inc();
    }
}
pub unsafe fn XMP_Unsigned_Decode_76(
    mut result: *mut u32,
    mut from: *const u8,
    mut frombytes: i32,
    mut precision: i32,
) {
    assert!(!((result).is_null()));
    assert!(!((from).is_null()));
    assert!(((frombytes) > (0)));
    assert!(((precision) > (0)));
    let mut fillcount: i32 = ((((precision as usize)
        .wrapping_mul((::std::mem::size_of::<u32>() as usize)))
    .wrapping_sub((frombytes as usize))) as i32);
    let mut dest: *mut u8 =
        ((&mut (*result.offset((precision) as isize)) as *mut u32) as *mut u32 as *mut u8);
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < (fillcount)) {
        'for_body: {
            *(dest.prefix_dec()) = (('\0' as c_char) as u8);
        }
        index.postfix_inc();
    }
    index = 0;
    'loop_: while ((index) < (frombytes)) {
        'for_body: {
            *(dest.prefix_dec()) = (*from.postfix_inc());
        }
        index.postfix_inc();
    }
}
pub unsafe fn XMP_Significance_6(mut number: *const u32, mut precision: i32) -> i32 {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    number = (number).wrapping_add(precision as usize);
    let mut __do_while = true;
    'loop_: while __do_while || (((precision.prefix_dec_deref())) != 0) {
        __do_while = false;
        if (((number.prefix_dec_deref())) != 0) {
            break;
        }
    }
    return (precision);
}
pub unsafe fn XMP_Inc_77(mut number: *mut u32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    let mut __do_while = true;
    'loop_: while __do_while || (((precision.prefix_dec_deref())) != 0) {
        __do_while = false;
        (*number) = (*number).wrapping_add(1_u32);
        if ((*number) != 0) {
            break;
        }
        number.postfix_inc();
    }
}
pub unsafe fn XMP_Dec_78(mut number: *mut u32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    let mut __do_while = true;
    'loop_: while __do_while || (((precision.prefix_dec_deref())) != 0) {
        __do_while = false;
        (*number) = (*number).wrapping_sub(1_u32);
        if ((*number) != (!0_u32)) {
            break;
        }
        number.postfix_inc();
    }
}
pub unsafe fn XMP_Neg_79(mut number: *mut u32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    (unsafe { XMP_Not_80(number, precision) });
    (unsafe { XMP_Inc_77(number, precision) });
}
pub unsafe fn XMP_Abs_81(mut number: *mut u32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    if (unsafe { XMP_Is_Negative_4((number).cast_const(), precision) }) {
        (unsafe { XMP_Neg_79(number, precision) });
    }
}
pub unsafe fn XMP_Shift_Right_Bits_82(mut number: *mut u32, mut bits: i32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((bits) >= (0)));
    assert!(((precision) > (0)));
    if ((bits) == (0)) {
        return;
    }
    if ((bits) == (32)) {
        number = (number).wrapping_add(precision as usize);
        let mut carry: u32 = 0_u32;
        'loop_: while (precision.postfix_dec() != 0) {
            number.postfix_dec();
            let mut temp: u32 = (*number);
            (*number) = carry;
            carry = temp;
        }
        return;
    }
    if ((bits) < (32)) {
        number = (number).wrapping_add(precision as usize);
        let mut carry: u32 = 0_u32;
        let mut bitmask: u32 = ((((1_i64) << (bits)) - (1_i64)) as u32);
        let mut unbits: i32 = ((32) - (bits));
        'loop_: while (precision.postfix_dec() != 0) {
            number.postfix_dec();
            let mut temp: u32 = ((*number) & (bitmask));
            (*number) >>= bits;
            (*number) |= ((carry) << (unbits));
            carry = temp;
        }
        return;
    }
    let mut digits_to_shift: i32 = ((bits) / (32));
    let mut bits_to_shift: i32 = ((bits) % (32));
    let mut index: i32 = 0_i32;
    index = digits_to_shift;
    'loop_: while ((index) < ((precision) - (1))) {
        'for_body: {
            (*number) = (((*(number.offset((digits_to_shift) as isize))) >> (bits_to_shift))
                | ((*(number.offset(((digits_to_shift) + (1)) as isize)))
                    << ((32) - (bits_to_shift))));
            number.postfix_inc();
        }
        index.postfix_inc();
    }
    if ((digits_to_shift) < (precision)) {
        (*number) = ((*(number.offset((digits_to_shift) as isize))) >> (bits_to_shift));
        number.postfix_inc();
    }
    index = 0;
    'loop_: while ((index)
        < (if ((digits_to_shift) < (precision)) {
            (digits_to_shift)
        } else {
            (precision)
        }))
    {
        'for_body: {
            (*number.postfix_inc()) = 0_u32;
        }
        index.postfix_inc();
    }
}
pub unsafe fn XMP_Shift_Left_Bits_83(mut number: *mut u32, mut bits: i32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((bits) >= (0)));
    assert!(((precision) > (0)));
    if ((bits) == (0)) {
        return;
    }
    if ((bits) == (32)) {
        let mut carry: u32 = 0_u32;
        'loop_: while (precision.postfix_dec() != 0) {
            let mut temp: u32 = (*number);
            (*number) = carry;
            carry = temp;
            number.postfix_inc();
        }
        return;
    }
    if ((bits) < (32)) {
        let mut carry: u32 = 0_u32;
        let mut bitmask: u32 = !((-1_i32 as u32) >> (bits));
        let mut unbits: i32 = ((32) - (bits));
        'loop_: while (precision.postfix_dec() != 0) {
            let mut temp: u32 = ((*number) & (bitmask));
            (*number) = (((*number) << (bits)) | ((carry) >> (unbits)));
            carry = temp;
            number.postfix_inc();
        }
        return;
    }
    let mut digits_to_shift: i32 = ((bits) / (32));
    let mut bits_to_shift: i32 = ((bits) % (32));
    let mut index: i32 = 0_i32;
    number = (number).wrapping_add(((precision) - (1)) as usize);
    index = digits_to_shift;
    'loop_: while ((index) < ((precision) - (1))) {
        'for_body: {
            (*number) = (((*(number.offset(-((digits_to_shift) as isize)))) << (bits_to_shift))
                | ((*(number.offset(-(((digits_to_shift) + (1)) as isize))))
                    >> ((32) - (bits_to_shift))));
            number.postfix_dec();
        }
        index.postfix_inc();
    }
    if ((digits_to_shift) < (precision)) {
        (*number) = ((*(number.offset(-((digits_to_shift) as isize)))) << (bits_to_shift));
        number.postfix_dec();
    }
    index = 0;
    'loop_: while ((index)
        < (if ((digits_to_shift) < (precision)) {
            (digits_to_shift)
        } else {
            (precision)
        }))
    {
        'for_body: {
            (*number.postfix_dec()) = 0_u32;
        }
        index.postfix_inc();
    }
}
pub unsafe fn XMP_Rotate_Left_84(
    mut number: *mut u32,
    mut carry: bool,
    mut precision: i32,
) -> bool {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    'loop_: while (precision.postfix_dec() != 0) {
        let mut temp: bool = ((((*number) as i64) & (2147483648_i64)) != (0_i64));
        (*number) = ((*number) << (1));
        if carry {
            (*number) = (*number).wrapping_add(1_u32);
        }
        carry = temp;
        number.postfix_inc();
    }
    return carry;
}
pub unsafe fn XMP_Not_80(mut number: *mut u32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (precision)) {
            'for_body: {
                (*number) = !(*number);
                number.postfix_inc();
            }
            index.postfix_inc();
        }
    }
}
pub unsafe fn XMP_Init_13(mut number: *mut u32, mut value: u32, mut precision: i32) {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    {
        let mut __tmp_3 = { (number as *mut c_void) };
        let mut byte_0 = __tmp_3 as *mut u8;
        for offset in 0..(precision as usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))
        {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_3
    };
    (*number) = value;
}
pub unsafe fn XMP_Count_Bits_66(mut number: *const u32, mut precision: i32) -> u32 {
    assert!(!((number).is_null()));
    assert!(((precision) > (0)));
    let mut sub_precision: i32 = (unsafe { XMP_Significance_6(number, precision) });
    if !(sub_precision != 0) {
        return ((0) as u32);
    }
    let mut total_bit_count: i32 = (unsafe { XMP_Digits_To_Bits_1(sub_precision) });
    number = (number).wrapping_add(((sub_precision) - (1)) as usize);
    let mut high_bit_mask: u32 = 2147483648_u32;
    'loop_: while !(((*number) & (high_bit_mask)) != 0) {
        high_bit_mask >>= 1;
        total_bit_count.postfix_dec();
    }
    return ((total_bit_count) as u32);
}
pub unsafe fn XMP_Count_Bytes_85(mut number: *const u32, mut precision: i32) -> i32 {
    let mut ptr: *mut u8 = (number as *mut u8);
    let mut count: i32 = 0;
    {
        let mut index: u32 = 0_u32;
        'loop_: while ((index as usize)
            < ((precision as usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))))
        {
            'for_body: {
                if !((*ptr) != 0) {
                    break 'loop_;
                }
                count.postfix_inc();
                ptr.postfix_inc();
            }
            index.postfix_inc();
        }
    }
    return (count);
}
pub unsafe fn XMP_Move_86(mut dest: *mut u32, mut source: *const u32, mut precision: i32) {
    {
        let mut __tmp_4 = { (dest as *mut c_void) };
        let mut __tmp_5 = { (source as *const c_void) };
        let mut __tmp_6 =
            { (precision as usize).wrapping_mul((::std::mem::size_of::<u32>() as usize)) };
        if __tmp_6 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, __tmp_6)
        }
        __tmp_4
    };
}
pub unsafe fn XMP_Compare_87(
    mut left_number: *const u32,
    mut right_number: *const u32,
    mut precision: i32,
) -> i32 {
    left_number = (left_number).wrapping_add(((precision) - (1)) as usize);
    right_number = (right_number).wrapping_add(((precision) - (1)) as usize);
    let mut __do_while = true;
    'loop_: while __do_while || (((precision.prefix_dec_deref())) != 0) {
        __do_while = false;
        if ((*left_number) < (*right_number)) {
            return -1_i32;
        }
        if ((*left_number) > (*right_number)) {
            return 1;
        }
        left_number.postfix_dec();
        right_number.postfix_dec();
    }
    return 0;
}
pub unsafe fn XMP_Add_88(
    mut result: *mut u32,
    mut left_number: *const u32,
    mut right_number: *const u32,
    mut carry: bool,
    mut precision: i32,
) -> bool {
    'loop_: while (precision.postfix_dec() != 0) {
        let mut term: u32 = (*left_number).wrapping_add((*right_number));
        let mut final_: u32 = (term).wrapping_add((carry as u32));
        carry = (((term) < (*left_number)) || ((carry) && ((final_) == (0_u32))));
        right_number.postfix_inc();
        left_number.postfix_inc();
        (*result.postfix_inc()) = final_;
    }
    return (carry);
}
pub unsafe fn XMP_Add_Int_89(
    mut result: *mut u32,
    mut left_number: *const u32,
    mut right_number: u32,
    mut carry: bool,
    mut precision: i32,
) -> bool {
    'loop_: while (precision.postfix_dec() != 0) {
        let mut term: u32 = (*left_number).wrapping_add(right_number);
        let mut final_: u32 = (term).wrapping_add((carry as u32));
        carry = (((term) < (*left_number)) || ((carry) && ((final_) == (0_u32))));
        right_number = 0_u32;
        left_number.postfix_inc();
        (*result.postfix_inc()) = final_;
    }
    return (carry);
}
pub unsafe fn XMP_Sub_90(
    mut result: *mut u32,
    mut left_number: *const u32,
    mut right_number: *const u32,
    mut borrow: bool,
    mut precision: i32,
) -> bool {
    let mut left_number_ptr: *const u16 = (left_number as *const u16);
    let mut right_number_ptr: *const u16 = (right_number as *const u16);
    let mut result_ptr: *mut u16 = (result as *mut u16);
    precision *= 2;
    'loop_: while (precision.postfix_dec() != 0) {
        let mut x: u32 = (((*left_number_ptr) as u32).wrapping_sub(((*right_number_ptr) as u32)))
            .wrapping_sub((borrow as u32));
        right_number_ptr.postfix_inc();
        left_number_ptr.postfix_inc();
        (*result_ptr.postfix_inc()) = (x as u16);
        borrow = ((((1_i64) << (16)) & (x as i64)) != (0_i64));
    }
    return (borrow);
}
pub unsafe fn XMP_Sub_Int_91(
    mut result: *mut u32,
    mut left_number: *const u32,
    mut right_number: u16,
    mut borrow: bool,
    mut precision: i32,
) -> bool {
    let mut left_number_ptr: *const u16 = (left_number as *const u16);
    let mut result_ptr: *mut u16 = (result as *mut u16);
    precision *= 2;
    'loop_: while (precision.postfix_dec() != 0) {
        let mut x: u32 = (((*left_number_ptr) as u32).wrapping_sub((right_number as u32)))
            .wrapping_sub((borrow as u32));
        left_number_ptr.postfix_inc();
        (*result_ptr.postfix_inc()) = (x as u16);
        borrow = ((((1_i64) << (16)) & (x as i64)) != (0_i64));
        right_number = 0_u16;
    }
    return (borrow);
}
pub unsafe fn XMP_Unsigned_Mult_92(
    mut prod: *mut u32,
    mut multiplicand: *const u32,
    mut multiplier: *const u32,
    mut precision: i32,
) -> i32 {
    (unsafe { XMP_Init_13(prod, 0_u32, precision) });
    if (unsafe { XMP_Test_Eq_Int_5(multiplicand, 0, precision) })
        || (unsafe { XMP_Test_Eq_Int_5(multiplier, 0, precision) })
    {
        return 0;
    }
    let mut total_bit_count: i32 = ((unsafe { XMP_Count_Bits_66(multiplier, precision) }) as i32);
    let mut high_bit_mask: u32 = (unsafe { XMP_Bits_To_Mask_3(total_bit_count) });
    let mut sub_precision: i32 = (unsafe { XMP_Bits_To_Digits_2(total_bit_count) });
    if !(sub_precision != 0) {
        return (0);
    }
    multiplier = (multiplier).wrapping_add(sub_precision as usize);
    'loop_: while (total_bit_count.postfix_dec() != 0) {
        (unsafe { XMP_Shift_Left_Bits_83(prod, 1, precision) });
        if (((*(multiplier.offset(-((1) as isize)))) & (high_bit_mask)) != 0) {
            (unsafe {
                let _result: *mut u32 = prod;
                let _left_number: *const u32 = (prod).cast_const();
                XMP_Add_88(_result, _left_number, multiplicand, false, precision)
            });
        }
        high_bit_mask >>= 1;
        if !(high_bit_mask != 0) {
            high_bit_mask = 2147483648_u32;
            multiplier.postfix_dec();
        }
    }
    return 0;
}
pub unsafe fn XMP_Unsigned_Mult_Int_93(
    mut prod: *mut u32,
    mut multiplicand: *const u32,
    mut multiplier: i16,
    mut precision: i32,
) -> i32 {
    let mut m2: *const u16 = (multiplicand as *const u16);
    let mut pr: *mut u16 = (prod as *mut u16);
    let mut carry: u32 = 0_u32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((precision) * (2))) {
            'for_body: {
                let mut p: u32 =
                    ((multiplier as u32).wrapping_mul(((*m2) as u32))).wrapping_add(carry);
                (*pr) = (p as u16);
                carry = ((p) >> (16));
                m2.postfix_inc();
                pr.postfix_inc();
            }
            i.prefix_inc();
        }
    }
    return (0);
}
pub unsafe fn XMP_Signed_Mult_Int_94(
    mut prod: *mut u32,
    mut multiplicand: *const u32,
    mut multiplier: i16,
    mut precision: i32,
) -> i32 {
    if (unsafe { XMP_Is_Negative_4(multiplicand, precision) }) {
        let mut abs_multiplicand: [u32; 64] = [0_u32; 64];
        (unsafe { XMP_Move_86(abs_multiplicand.as_mut_ptr(), multiplicand, precision) });
        (unsafe { XMP_Neg_79(abs_multiplicand.as_mut_ptr(), precision) });
        if ((multiplier as i32) < (0)) {
            multiplier = (-(multiplier as i32) as i16);
            (unsafe {
                XMP_Unsigned_Mult_Int_93(
                    prod,
                    (abs_multiplicand.as_mut_ptr()).cast_const(),
                    multiplier,
                    precision,
                )
            });
        } else {
            (unsafe {
                XMP_Unsigned_Mult_Int_93(
                    prod,
                    (abs_multiplicand.as_mut_ptr()).cast_const(),
                    multiplier,
                    precision,
                )
            });
            (unsafe { XMP_Neg_79(prod, precision) });
        }
    } else {
        if ((multiplier as i32) < (0)) {
            multiplier = (-(multiplier as i32) as i16);
            (unsafe { XMP_Unsigned_Mult_Int_93(prod, multiplicand, multiplier, precision) });
            (unsafe { XMP_Neg_79(prod, precision) });
        } else {
            (unsafe { XMP_Unsigned_Mult_Int_93(prod, multiplicand, multiplier, precision) });
        }
    }
    return (0);
}
pub unsafe fn XMP_Signed_Mult_95(
    mut prod: *mut u32,
    mut multiplicand: *const u32,
    mut multiplier: *const u32,
    mut precision: i32,
) -> i32 {
    if (unsafe { XMP_Is_Negative_4(multiplicand, precision) }) {
        let mut abs_multiplicand: [u32; 64] = [0_u32; 64];
        (unsafe { XMP_Move_86(abs_multiplicand.as_mut_ptr(), multiplicand, precision) });
        (unsafe { XMP_Neg_79(abs_multiplicand.as_mut_ptr(), precision) });
        if (unsafe { XMP_Is_Negative_4(multiplier, precision) }) {
            let mut abs_multiplier: [u32; 64] = [0_u32; 64];
            (unsafe { XMP_Move_86(abs_multiplier.as_mut_ptr(), multiplier, precision) });
            (unsafe { XMP_Neg_79(abs_multiplier.as_mut_ptr(), precision) });
            (unsafe {
                XMP_Unsigned_Mult_92(
                    prod,
                    (abs_multiplicand.as_mut_ptr()).cast_const(),
                    (abs_multiplier.as_mut_ptr()).cast_const(),
                    precision,
                )
            });
        } else {
            (unsafe {
                XMP_Unsigned_Mult_92(
                    prod,
                    (abs_multiplicand.as_mut_ptr()).cast_const(),
                    multiplier,
                    precision,
                )
            });
            (unsafe { XMP_Neg_79(prod, precision) });
        }
    } else {
        if (unsafe { XMP_Is_Negative_4(multiplier, precision) }) {
            let mut abs_multiplier: [u32; 64] = [0_u32; 64];
            (unsafe { XMP_Move_86(abs_multiplier.as_mut_ptr(), multiplier, precision) });
            (unsafe { XMP_Neg_79(abs_multiplier.as_mut_ptr(), precision) });
            (unsafe {
                XMP_Unsigned_Mult_92(
                    prod,
                    multiplicand,
                    (abs_multiplier.as_mut_ptr()).cast_const(),
                    precision,
                )
            });
            (unsafe { XMP_Neg_79(prod, precision) });
        } else {
            (unsafe { XMP_Unsigned_Mult_92(prod, multiplicand, multiplier, precision) });
        }
    }
    return (0);
}
pub unsafe fn XMP_Unsigned_Div_Int_96(
    mut quotient: *mut u32,
    mut dividend: *const u32,
    mut divisor: u16,
    mut precision: i32,
) -> u16 {
    if !(divisor != 0) {
        return 0_u16;
    }
    let mut remainder: u16 = 0_u16;
    (unsafe { XMP_Init_13(quotient, 0_u32, precision) });
    let mut total_bit_count: i32 = ((unsafe { XMP_Count_Bits_66(dividend, precision) }) as i32);
    let mut digit_precision: i32 = (unsafe { XMP_Bits_To_Digits_2(total_bit_count) });
    let mut dividend_ptr: *const u32 = dividend.offset(((digit_precision) - (1)) as isize);
    if !(digit_precision != 0) {
        return ((0) as u16);
    }
    let mut high_bit_mask: u32 = (unsafe { XMP_Bits_To_Mask_3(total_bit_count) });
    let mut quotient_ptr: *mut u32 = quotient.offset(((digit_precision) - (1)) as isize);
    'loop_: while (total_bit_count.postfix_dec() != 0) {
        remainder = ((remainder as i32) << 1) as u16;
        if (((*dividend_ptr) & (high_bit_mask)) != 0) {
            remainder.postfix_inc();
        }
        if ((remainder as i32) >= (divisor as i32)) {
            remainder = ((remainder as i32) - (divisor as i32)) as u16;
            (*quotient_ptr) |= high_bit_mask;
        }
        high_bit_mask >>= 1;
        if !(high_bit_mask != 0) {
            high_bit_mask = 2147483648_u32;
            dividend_ptr.prefix_dec();
            quotient_ptr.prefix_dec();
        }
    }
    return (remainder);
}
pub unsafe fn XMP_Unsigned_Div_97(
    mut remainder: *mut u32,
    mut quotient: *mut u32,
    mut dividend: *const u32,
    mut divisor: *const u32,
    mut precision: i32,
) -> i32 {
    if (unsafe { XMP_Test_Eq_Int_5(divisor, 0, precision) }) {
        return (-1_i32);
    }
    (unsafe { XMP_Init_13(remainder, 0_u32, precision) });
    (unsafe { XMP_Init_13(quotient, 0_u32, precision) });
    let mut total_bit_count: i32 = ((unsafe { XMP_Count_Bits_66(dividend, precision) }) as i32);
    let mut digit_precision: i32 = (unsafe { XMP_Bits_To_Digits_2(total_bit_count) });
    if !(digit_precision != 0) {
        return (0);
    }
    let mut dividend_ptr: *const u32 = dividend.offset(((digit_precision) - (1)) as isize);
    let mut quotient_ptr: *mut u32 = quotient.offset(((digit_precision) - (1)) as isize);
    let mut high_bit_mask: u32 = (unsafe { XMP_Bits_To_Mask_3(total_bit_count) });
    'loop_: while (total_bit_count.postfix_dec() != 0) {
        (unsafe { XMP_Shift_Left_Bits_83(remainder, 1, precision) });
        if (((*dividend_ptr) & (high_bit_mask)) != (0_u32)) {
            (unsafe { XMP_Inc_77(remainder, precision) });
        }
        if ((unsafe { XMP_Compare_87((remainder).cast_const(), divisor, precision) }) >= (0)) {
            (unsafe {
                let _result: *mut u32 = remainder;
                let _left_number: *const u32 = (remainder).cast_const();
                XMP_Sub_90(_result, _left_number, divisor, false, precision)
            });
            (*quotient_ptr) |= high_bit_mask;
        }
        high_bit_mask >>= 1;
        if !(high_bit_mask != 0) {
            high_bit_mask = 2147483648_u32;
            dividend_ptr.postfix_dec();
            quotient_ptr.postfix_dec();
        }
    }
    return 0;
}
pub unsafe fn XMP_Signed_Div_98(
    mut remainder: *mut u32,
    mut quotient: *mut u32,
    mut dividend: *const u32,
    mut divisor: *const u32,
    mut precision: i32,
) {
    let mut negative: bool = false;
    let mut scratch_dividend: [u32; 64] = [0_u32; 64];
    (unsafe { XMP_Move_86(scratch_dividend.as_mut_ptr(), dividend, precision) });
    let mut scratch_divisor: [u32; 64] = [0_u32; 64];
    (unsafe { XMP_Move_86(scratch_divisor.as_mut_ptr(), divisor, precision) });
    if (unsafe { XMP_Is_Negative_4((scratch_dividend.as_mut_ptr()).cast_const(), precision) }) {
        (unsafe { XMP_Neg_79(scratch_dividend.as_mut_ptr(), precision) });
        negative = !(negative);
    }
    if (unsafe { XMP_Is_Negative_4((scratch_divisor.as_mut_ptr()).cast_const(), precision) }) {
        (unsafe { XMP_Neg_79(scratch_divisor.as_mut_ptr(), precision) });
        negative = !(negative);
    }
    (unsafe {
        XMP_Unsigned_Div_97(
            remainder,
            quotient,
            (scratch_dividend.as_mut_ptr()).cast_const(),
            (scratch_divisor.as_mut_ptr()).cast_const(),
            precision,
        )
    });
    if negative {
        (unsafe { XMP_Neg_79(quotient, precision) });
        if !(unsafe { XMP_Test_Eq_Int_5((remainder).cast_const(), 0, precision) }) {
            (unsafe { XMP_Dec_78(quotient, precision) });
            (unsafe { XMP_Neg_79(remainder, precision) });
            (unsafe {
                let _result: *mut u32 = remainder;
                let _left_number: *const u32 = (remainder).cast_const();
                XMP_Add_88(
                    _result,
                    _left_number,
                    (scratch_divisor.as_mut_ptr()).cast_const(),
                    false,
                    precision,
                )
            });
        }
    }
}
pub unsafe fn XMP_Inverse_A_Mod_B_99(
    mut result: *mut u32,
    mut number: *const u32,
    mut modulus: *const u32,
    mut precision: i32,
) {
    let mut g: [[u32; 64]; 3] = [[0_u32; 64]; 3];
    (unsafe { XMP_Move_86(g[(0) as usize].as_mut_ptr(), modulus, precision) });
    (unsafe { XMP_Move_86(g[(1) as usize].as_mut_ptr(), number, precision) });
    let mut v: [[u32; 64]; 3] = [[0_u32; 64]; 3];
    (unsafe { XMP_Init_13(v[(0) as usize].as_mut_ptr(), 0_u32, precision) });
    (unsafe { XMP_Init_13(v[(1) as usize].as_mut_ptr(), 1_u32, precision) });
    let mut y: [u32; 64] = [0_u32; 64];
    let mut i: i32 = 0_i32;
    i = 1;
    'loop_: while !(unsafe {
        XMP_Test_Eq_Int_5(
            (g[((i) % (3)) as usize].as_mut_ptr()).cast_const(),
            0,
            precision,
        )
    }) {
        'for_body: {
            (unsafe {
                let _remainder: *mut u32 = g[(((i) + (1)) % (3)) as usize].as_mut_ptr();
                let _dividend: *const u32 =
                    (g[(((i) - (1)) % (3)) as usize].as_mut_ptr()).cast_const();
                let _divisor: *const u32 = (g[((i) % (3)) as usize].as_mut_ptr()).cast_const();
                XMP_Unsigned_Div_97(_remainder, y.as_mut_ptr(), _dividend, _divisor, precision)
            });
            (unsafe {
                XMP_Unsigned_Mult_92(
                    result,
                    (v[((i) % (3)) as usize].as_mut_ptr()).cast_const(),
                    (y.as_mut_ptr()).cast_const(),
                    precision,
                )
            });
            (unsafe {
                let _result: *mut u32 = v[(((i) + (1)) % (3)) as usize].as_mut_ptr();
                let _left_number: *const u32 =
                    (v[(((i) - (1)) % (3)) as usize].as_mut_ptr()).cast_const();
                XMP_Sub_90(
                    _result,
                    _left_number,
                    (result).cast_const(),
                    false,
                    precision,
                )
            });
        }
        i.postfix_inc();
    }
    if (unsafe {
        XMP_Is_Negative_4(
            (v[(((i) - (1)) % (3)) as usize].as_mut_ptr()).cast_const(),
            precision,
        )
    }) {
        (unsafe {
            let _result: *mut u32 = v[(((i) - (1)) % (3)) as usize].as_mut_ptr();
            let _left_number: *const u32 =
                (v[(((i) - (1)) % (3)) as usize].as_mut_ptr()).cast_const();
            XMP_Add_88(_result, _left_number, modulus, false, precision)
        });
    }
    (unsafe {
        XMP_Move_86(
            result,
            (v[(((i) - (1)) % (3)) as usize].as_mut_ptr()).cast_const(),
            precision,
        )
    });
}
pub unsafe fn XMP_Reciprocal_100(
    mut quotient: *mut u32,
    mut divisor: *const u32,
    mut precision: i32,
) -> i32 {
    let mut remainder: [u32; 64] = [0_u32; 64];
    if (unsafe { XMP_Test_Eq_Int_5(divisor, 0, precision) }) {
        return -1_i32;
    }
    (unsafe { XMP_Init_13(remainder.as_mut_ptr(), 0_u32, precision) });
    (unsafe { XMP_Init_13(quotient, 0_u32, precision) });
    let mut total_bit_count: u32 = (unsafe { XMP_Count_Bits_66(divisor, precision) });
    let mut high_bit_mask: u32 =
        (unsafe { XMP_Bits_To_Mask_3((((total_bit_count).wrapping_add(1_u32)) as i32)) });
    let mut sub_precision: i32 =
        (unsafe { XMP_Bits_To_Digits_2((((total_bit_count).wrapping_add(1_u32)) as i32)) });
    (unsafe {
        XMP_Set_Bit_7(
            remainder.as_mut_ptr(),
            (total_bit_count).wrapping_sub(1_u32),
        )
    });
    quotient = (quotient).wrapping_add(((sub_precision) - (1)) as usize);
    'loop_: while (total_bit_count.postfix_dec() != 0) {
        (unsafe { XMP_Shift_Left_Bits_83(remainder.as_mut_ptr(), 1, precision) });
        if ((unsafe { XMP_Compare_87((remainder.as_mut_ptr()).cast_const(), divisor, precision) })
            >= (0))
        {
            (unsafe {
                let _result: *mut u32 = remainder.as_mut_ptr();
                let _left_number: *const u32 = (remainder.as_mut_ptr()).cast_const();
                XMP_Sub_90(_result, _left_number, divisor, false, precision)
            });
            (*quotient) |= high_bit_mask;
        }
        high_bit_mask >>= 1;
        if !(high_bit_mask != 0) {
            high_bit_mask = 2147483648_u32;
            quotient.postfix_dec();
        }
    }
    (unsafe { XMP_Init_13(remainder.as_mut_ptr(), 0_u32, precision) });
    return 0;
}
pub unsafe fn XMP_Decode_ASCII_101(
    mut str: *const c_char,
    mut mpn: *mut u32,
    mut precision: i32,
) {
    (unsafe { XMP_Init_13(mpn, 0_u32, precision) });
    if !(!(str).is_null()) {
        return;
    }
    let mut i: i32 = ((cnc_strlen(str)) as i32);
    if ((i) == (0)) {
        return;
    }
    let mut radix: u16 = 0_u16;
    'switch: {
        match {
            {
                let mut __tmp_7 = { ((*str.offset(((i) - (1)) as isize)) as i32) };
                if (0..=255).contains(&__tmp_7) {
                    (__tmp_7 as u8).to_ascii_uppercase() as i32
                } else {
                    __tmp_7
                }
            }
        } {
            __v if __v == (('.' as c_char) as i32) => {
                radix = 10_u16;
                break 'switch;
            }
            __v if __v == (('H' as c_char) as i32) => {
                radix = 16_u16;
                break 'switch;
            }
            __v if __v == (('O' as c_char) as i32) => {
                radix = 8_u16;
                break 'switch;
            }
            __v if __v == (('B' as c_char) as i32) => {
                radix = 2_u16;
                break 'switch;
            }
            _ => {
                radix = 10_u16;
                break 'switch;
            }
        }
    };
    let mut minus: bool = (((*str) as i32) == (('-' as c_char) as i32));
    if minus {
        str.postfix_inc();
    }
    let mut c: u32 = 0_u32;
    'loop_: while (({
        c = (((*str.postfix_inc()) as u8) as u32);
        c
    }) != (0_u32))
    {
        if ((c) == ((',' as c_char) as u32)) {
            continue 'loop_;
        }
        if !((unsafe { cnc_isxdigit(((c as c_char) as i32)) }) != 0) {
            break;
        }
        if ((unsafe { cnc_isdigit(((c as c_char) as i32)) }) != 0) {
            c = (c).wrapping_sub((('0' as c_char) as u32));
        } else {
            c = (((((({
                let mut __tmp_8 = { ((c as c_char) as i32) };
                if (0..=255).contains(&__tmp_8) {
                    (__tmp_8 as u8).to_ascii_uppercase() as i32
                } else {
                    __tmp_8
                }
            }) - (('A' as c_char) as i32)) as u8) as i32)
                + (10)) as u32);
        }
        if ((c) >= (radix as u32)) {
            break;
        }
        (unsafe {
            let _prod: *mut u32 = mpn;
            let _multiplicand: *const u32 = (mpn).cast_const();
            XMP_Unsigned_Mult_Int_93(_prod, _multiplicand, (radix as i16), precision)
        });
        (unsafe {
            let _result: *mut u32 = mpn;
            let _left_number: *const u32 = (mpn).cast_const();
            XMP_Add_Int_89(_result, _left_number, c, false, precision)
        });
    }
    if minus {
        (unsafe { XMP_Neg_79(mpn, precision) });
    }
}
pub unsafe fn XMP_Hybrid_Mul_104(
    mut prod: *mut u16,
    mut multiplicand: *mut u16,
    mut multiplier: u16,
    mut precision: i32,
) {
    let mut carry: u32 = 0_u32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (precision)) {
            'for_body: {
                let mut p: u32 =
                    (multiplier as u32).wrapping_mul(((*multiplicand.postfix_inc()) as u32));
                p = (p).wrapping_add(((*prod) as u32).wrapping_add(carry));
                (*prod.postfix_inc()) = (p as u16);
                carry = ((p) >> (16));
            }
            i.prefix_inc();
        }
    }
    (*prod) = (((*prod) as i32) + ((carry as u16) as i32)) as u16;
}
pub unsafe fn XMP_Double_Mul_105(
    mut prod: *mut u32,
    mut multiplicand: *const u32,
    mut multiplier: *const u32,
    mut precision: i32,
) {
    (unsafe { XMP_Init_13(prod, 0_u32, ((precision) * (2))) });
    let mut multiplier_ptr: *const u16 = (multiplier as *const u16);
    let mut product_ptr: *mut u16 = (prod as *mut u16);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((precision) * (2))) {
            'for_body: {
                (unsafe {
                    XMP_Hybrid_Mul_104(
                        product_ptr.postfix_inc(),
                        (multiplicand as *mut u16),
                        (*multiplier_ptr.postfix_inc()),
                        ((precision) * (2)),
                    )
                });
            }
            i.prefix_inc();
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _modulus_shift_106_SyncCell<T>(T);
impl<T> std::ops::Deref for _modulus_shift_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _modulus_shift_106_SyncCell<T> {}
unsafe impl<T> Send for _modulus_shift_106_SyncCell<T> {}

unsafe fn __static_init__modulus_shift_106() -> _modulus_shift_106_SyncCell<i32> {
    _modulus_shift_106_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static _modulus_shift_106: std::sync::OnceLock<_modulus_shift_106_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _modulus_shift_106_get() -> &'static i32 {
    &_modulus_shift_106.get_or_init(|| unsafe { __static_init__modulus_shift_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _modulus_shift_106_get_mut() -> &'static mut i32 {
    let cell = _modulus_shift_106.get_or_init(|| unsafe { __static_init__modulus_shift_106() });
    &mut (*(cell as *const _modulus_shift_106_SyncCell<i32> as *mut _modulus_shift_106_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _reciprical_high_digit_107_SyncCell<T>(T);
impl<T> std::ops::Deref for _reciprical_high_digit_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _reciprical_high_digit_107_SyncCell<T> {}
unsafe impl<T> Send for _reciprical_high_digit_107_SyncCell<T> {}

unsafe fn __static_init__reciprical_high_digit_107() -> _reciprical_high_digit_107_SyncCell<u16> {
    _reciprical_high_digit_107_SyncCell(unsafe {  0_u16
    })
}

/// The static, initialised exactly once.
pub static _reciprical_high_digit_107: std::sync::OnceLock<_reciprical_high_digit_107_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _reciprical_high_digit_107_get() -> &'static u16 {
    &_reciprical_high_digit_107.get_or_init(|| unsafe { __static_init__reciprical_high_digit_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _reciprical_high_digit_107_get_mut() -> &'static mut u16 {
    let cell = _reciprical_high_digit_107.get_or_init(|| unsafe { __static_init__reciprical_high_digit_107() });
    &mut (*(cell as *const _reciprical_high_digit_107_SyncCell<u16> as *mut _reciprical_high_digit_107_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _reciprical_low_digit_108_SyncCell<T>(T);
impl<T> std::ops::Deref for _reciprical_low_digit_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _reciprical_low_digit_108_SyncCell<T> {}
unsafe impl<T> Send for _reciprical_low_digit_108_SyncCell<T> {}

unsafe fn __static_init__reciprical_low_digit_108() -> _reciprical_low_digit_108_SyncCell<u16> {
    _reciprical_low_digit_108_SyncCell(unsafe {  0_u16
    })
}

/// The static, initialised exactly once.
pub static _reciprical_low_digit_108: std::sync::OnceLock<_reciprical_low_digit_108_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _reciprical_low_digit_108_get() -> &'static u16 {
    &_reciprical_low_digit_108.get_or_init(|| unsafe { __static_init__reciprical_low_digit_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _reciprical_low_digit_108_get_mut() -> &'static mut u16 {
    let cell = _reciprical_low_digit_108.get_or_init(|| unsafe { __static_init__reciprical_low_digit_108() });
    &mut (*(cell as *const _reciprical_low_digit_108_SyncCell<u16> as *mut _reciprical_low_digit_108_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _modulus_sub_precision_109_SyncCell<T>(T);
impl<T> std::ops::Deref for _modulus_sub_precision_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _modulus_sub_precision_109_SyncCell<T> {}
unsafe impl<T> Send for _modulus_sub_precision_109_SyncCell<T> {}

unsafe fn __static_init__modulus_sub_precision_109() -> _modulus_sub_precision_109_SyncCell<i32> {
    _modulus_sub_precision_109_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static _modulus_sub_precision_109: std::sync::OnceLock<_modulus_sub_precision_109_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _modulus_sub_precision_109_get() -> &'static i32 {
    &_modulus_sub_precision_109.get_or_init(|| unsafe { __static_init__modulus_sub_precision_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _modulus_sub_precision_109_get_mut() -> &'static mut i32 {
    let cell = _modulus_sub_precision_109.get_or_init(|| unsafe { __static_init__modulus_sub_precision_109() });
    &mut (*(cell as *const _modulus_sub_precision_109_SyncCell<i32> as *mut _modulus_sub_precision_109_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _modulus_bit_count_110_SyncCell<T>(T);
impl<T> std::ops::Deref for _modulus_bit_count_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _modulus_bit_count_110_SyncCell<T> {}
unsafe impl<T> Send for _modulus_bit_count_110_SyncCell<T> {}

unsafe fn __static_init__modulus_bit_count_110() -> _modulus_bit_count_110_SyncCell<i32> {
    _modulus_bit_count_110_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static _modulus_bit_count_110: std::sync::OnceLock<_modulus_bit_count_110_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _modulus_bit_count_110_get() -> &'static i32 {
    &_modulus_bit_count_110.get_or_init(|| unsafe { __static_init__modulus_bit_count_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _modulus_bit_count_110_get_mut() -> &'static mut i32 {
    let cell = _modulus_bit_count_110.get_or_init(|| unsafe { __static_init__modulus_bit_count_110() });
    &mut (*(cell as *const _modulus_bit_count_110_SyncCell<i32> as *mut _modulus_bit_count_110_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _scratch_modulus_111_SyncCell<T>(T);
impl<T> std::ops::Deref for _scratch_modulus_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _scratch_modulus_111_SyncCell<T> {}
unsafe impl<T> Send for _scratch_modulus_111_SyncCell<T> {}

unsafe fn __static_init__scratch_modulus_111() -> _scratch_modulus_111_SyncCell<[u32; 64]> {
    _scratch_modulus_111_SyncCell(unsafe {  [0_u32; 64]
    })
}

/// The static, initialised exactly once.
pub static _scratch_modulus_111: std::sync::OnceLock<_scratch_modulus_111_SyncCell<[u32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _scratch_modulus_111_get() -> &'static [u32; 64] {
    &_scratch_modulus_111.get_or_init(|| unsafe { __static_init__scratch_modulus_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _scratch_modulus_111_get_mut() -> &'static mut [u32; 64] {
    let cell = _scratch_modulus_111.get_or_init(|| unsafe { __static_init__scratch_modulus_111() });
    &mut (*(cell as *const _scratch_modulus_111_SyncCell<[u32; 64]> as *mut _scratch_modulus_111_SyncCell<[u32; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _double_staging_number_112_SyncCell<T>(T);
impl<T> std::ops::Deref for _double_staging_number_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _double_staging_number_112_SyncCell<T> {}
unsafe impl<T> Send for _double_staging_number_112_SyncCell<T> {}

unsafe fn __static_init__double_staging_number_112() -> _double_staging_number_112_SyncCell<[u32; 130]> {
    _double_staging_number_112_SyncCell(unsafe {  [0_u32; 130]
    })
}

/// The static, initialised exactly once.
pub static _double_staging_number_112: std::sync::OnceLock<_double_staging_number_112_SyncCell<[u32; 130]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _double_staging_number_112_get() -> &'static [u32; 130] {
    &_double_staging_number_112.get_or_init(|| unsafe { __static_init__double_staging_number_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _double_staging_number_112_get_mut() -> &'static mut [u32; 130] {
    let cell = _double_staging_number_112.get_or_init(|| unsafe { __static_init__double_staging_number_112() });
    &mut (*(cell as *const _double_staging_number_112_SyncCell<[u32; 130]> as *mut _double_staging_number_112_SyncCell<[u32; 130]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _mod_quotient_113_SyncCell<T>(T);
impl<T> std::ops::Deref for _mod_quotient_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _mod_quotient_113_SyncCell<T> {}
unsafe impl<T> Send for _mod_quotient_113_SyncCell<T> {}

unsafe fn __static_init__mod_quotient_113() -> _mod_quotient_113_SyncCell<[u32; 4]> {
    _mod_quotient_113_SyncCell(unsafe {  [0_u32; 4]
    })
}

/// The static, initialised exactly once.
pub static _mod_quotient_113: std::sync::OnceLock<_mod_quotient_113_SyncCell<[u32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _mod_quotient_113_get() -> &'static [u32; 4] {
    &_mod_quotient_113.get_or_init(|| unsafe { __static_init__mod_quotient_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _mod_quotient_113_get_mut() -> &'static mut [u32; 4] {
    let cell = _mod_quotient_113.get_or_init(|| unsafe { __static_init__mod_quotient_113() });
    &mut (*(cell as *const _mod_quotient_113_SyncCell<[u32; 4]> as *mut _mod_quotient_113_SyncCell<[u32; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _mod_divisor_114_SyncCell<T>(T);
impl<T> std::ops::Deref for _mod_divisor_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _mod_divisor_114_SyncCell<T> {}
unsafe impl<T> Send for _mod_divisor_114_SyncCell<T> {}

unsafe fn __static_init__mod_divisor_114() -> _mod_divisor_114_SyncCell<[u32; 4]> {
    _mod_divisor_114_SyncCell(unsafe {  [0_u32; 4]
    })
}

/// The static, initialised exactly once.
pub static _mod_divisor_114: std::sync::OnceLock<_mod_divisor_114_SyncCell<[u32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _mod_divisor_114_get() -> &'static [u32; 4] {
    &_mod_divisor_114.get_or_init(|| unsafe { __static_init__mod_divisor_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _mod_divisor_114_get_mut() -> &'static mut [u32; 4] {
    let cell = _mod_divisor_114.get_or_init(|| unsafe { __static_init__mod_divisor_114() });
    &mut (*(cell as *const _mod_divisor_114_SyncCell<[u32; 4]> as *mut _mod_divisor_114_SyncCell<[u32; 4]>)).0
}
pub unsafe fn XMP_Prepare_Modulus_115(mut n_modulus: *const u32, mut precision: i32) -> i32 {
    (unsafe {
        XMP_Move_86(
            (*_scratch_modulus_111_get_mut()).as_mut_ptr(),
            n_modulus,
            precision,
        )
    });
    (*_modulus_bit_count_110_get_mut()) = ((unsafe {
        XMP_Count_Bits_66(
            ((*_scratch_modulus_111_get_mut()).as_mut_ptr())
                .cast_const(),
            precision,
        )
    }) as i32);
    (*_modulus_sub_precision_109_get_mut()) =
        ((((*_modulus_bit_count_110_get_mut()) + (16)) - (1))
            / (16));
    let mut sub_precision: i32 = (unsafe {
        XMP_Significance_6(
            ((*_scratch_modulus_111_get_mut()).as_mut_ptr())
                .cast_const(),
            precision,
        )
    });
    (unsafe {
        XMP_Move_86(
            (*_mod_divisor_114_get_mut()).as_mut_ptr(),
            (&mut (*_scratch_modulus_111_get_mut())
                [((sub_precision) - (2)) as usize] as *mut u32)
                .cast_const(),
            2,
        )
    });
    (*_modulus_shift_106_get_mut()) = (((unsafe {
        XMP_Count_Bits_66(
            ((*_mod_divisor_114_get_mut()).as_mut_ptr())
                .cast_const(),
            2,
        )
    })
    .wrapping_sub((((2) * (16)) as u32)))
        as i32);
    (unsafe {
        XMP_Shift_Right_Bits_82(
            (*_mod_divisor_114_get_mut()).as_mut_ptr(),
            (*_modulus_shift_106_get_mut()),
            2,
        )
    });
    (unsafe {
        XMP_Reciprocal_100(
            (*_mod_quotient_113_get_mut()).as_mut_ptr(),
            ((*_mod_divisor_114_get_mut()).as_mut_ptr())
                .cast_const(),
            2,
        )
    });
    (unsafe {
        XMP_Shift_Right_Bits_82(
            (*_mod_quotient_113_get_mut()).as_mut_ptr(),
            1,
            2,
        )
    });
    (*_modulus_shift_106_get_mut()) =
        ((((*_modulus_shift_106_get_mut()) + ((16) - (1)))
            % (16))
            + (1));
    (unsafe {
        XMP_Inc_77(
            (*_mod_quotient_113_get_mut()).as_mut_ptr(),
            2,
        )
    });
    if ((unsafe {
        XMP_Count_Bits_66(
            ((*_mod_quotient_113_get_mut()).as_mut_ptr())
                .cast_const(),
            2,
        )
    }) > (((2) * (16)) as u32))
    {
        (unsafe {
            XMP_Shift_Right_Bits_82(
                (*_mod_quotient_113_get_mut()).as_mut_ptr(),
                1,
                2,
            )
        });
        (*_modulus_shift_106_get_mut()).postfix_dec();
    }
    let mut mpm: *mut u16 = ((*_mod_quotient_113_get_mut())
        .as_mut_ptr() as *mut u16);
    (*_reciprical_low_digit_108_get_mut()) =
        (*mpm.postfix_inc());
    (*_reciprical_high_digit_107_get_mut()) = (*mpm);
    return 0;
}
pub unsafe fn XMP_Mod_Mult_116(
    mut prod: *mut u32,
    mut multiplicand: *const u32,
    mut multiplier: *const u32,
    mut precision: i32,
) -> i32 {
    (unsafe {
        XMP_Double_Mul_105(
            (*_double_staging_number_112_get_mut())
                .as_mut_ptr(),
            multiplicand,
            multiplier,
            precision,
        )
    });
    let mut double_precision: i32 = (((precision) * (2)) + (1));
    (*_double_staging_number_112_get_mut())
        [((double_precision) - (1)) as usize] = 0_u32;
    let mut dmi: i32 = ((unsafe {
        XMP_Significance_6(
            ((*_double_staging_number_112_get_mut())
                .as_mut_ptr())
            .cast_const(),
            double_precision,
        )
    }) * (2));
    if ((dmi) >= (*_modulus_sub_precision_109_get_mut())) {
        (unsafe {
            XMP_Inc_77(
                (*_double_staging_number_112_get_mut())
                    .as_mut_ptr(),
                double_precision,
            )
        });
        (unsafe {
            XMP_Neg_79(
                (*_double_staging_number_112_get_mut())
                    .as_mut_ptr(),
                double_precision,
            )
        });
        let mut nqd: i32 = (((dmi) + (1))
            - (*_modulus_sub_precision_109_get_mut()));
        let mut dmph: *mut u16 =
            ((*_double_staging_number_112_get_mut())
                .as_mut_ptr() as *mut u16)
                .offset((dmi) as isize)
                .offset((1) as isize);
        let mut dmpl: *mut u16 = dmph.offset(
            -((*_modulus_sub_precision_109_get_mut())
                as isize),
        );
        'loop_: while (nqd != 0) {
            'for_body: {
                dmph.prefix_dec();
                dmpl.prefix_dec();
                let mut q: u16 = (unsafe { mp_quo_digit_117(dmph) });
                if ((q as i32) > (0)) {
                    (unsafe {
                        XMP_Hybrid_Mul_104(
                            dmpl,
                            ((*_scratch_modulus_111_get_mut())
                                .as_mut_ptr() as *mut u16),
                            q,
                            ((precision) * (2)),
                        )
                    });
                    if !((((*dmph) as i32) & (32768)) != 0) {
                        let mut dmp: *mut u16 = dmpl;
                        if (unsafe {
                            let _result: *mut u32 = (dmp as *mut u32);
                            let _left_number: *const u32 = (dmp as *mut u32).cast_const();
                            XMP_Sub_90(
                                _result,
                                _left_number,
                                ((*_scratch_modulus_111_get_mut())
                                .as_mut_ptr())
                                .cast_const(),
                                false,
                                precision,
                            )
                        }) {
                            (*dmph).postfix_dec();
                        }
                    }
                }
            }
            nqd.postfix_dec();
        }
        (unsafe {
            XMP_Neg_79(
                (*_double_staging_number_112_get_mut())
                    .as_mut_ptr(),
                precision,
            )
        });
        (unsafe {
            XMP_Dec_78(
                (*_double_staging_number_112_get_mut())
                    .as_mut_ptr(),
                precision,
            )
        });
    }
    (unsafe {
        XMP_Move_86(
            prod,
            ((*_double_staging_number_112_get_mut())
                .as_mut_ptr())
            .cast_const(),
            precision,
        )
    });
    return (0);
}
pub unsafe fn XMP_Mod_Mult_Clear_118(mut precision: i32) {
    (unsafe {
        XMP_Init_13(
            (*_scratch_modulus_111_get_mut()).as_mut_ptr(),
            0_u32,
            precision,
        )
    });
    (unsafe {
        XMP_Init_13(
            (*_double_staging_number_112_get_mut())
                .as_mut_ptr(),
            0_u32,
            precision,
        )
    });
    (unsafe {
        let _number: *mut u32 =
            (*_mod_quotient_113_get_mut()).as_mut_ptr();
        let _precision: i32 = (((::std::mem::size_of::<[u32; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
            as i32);
        XMP_Init_13(_number, 0_u32, _precision)
    });
    (unsafe {
        let _number: *mut u32 =
            (*_mod_divisor_114_get_mut()).as_mut_ptr();
        let _precision: i32 = (((::std::mem::size_of::<[u32; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
            as i32);
        XMP_Init_13(_number, 0_u32, _precision)
    });
    (*_modulus_shift_106_get_mut()) = {
        (*_modulus_bit_count_110_get_mut()) = 0;
        (*_modulus_bit_count_110_get_mut())
    };
    (*_reciprical_high_digit_107_get_mut()) = {
        (*_reciprical_low_digit_108_get_mut()) = 0_u16;
        (*_reciprical_low_digit_108_get_mut())
    };
    (*_modulus_sub_precision_109_get_mut()) = 0;
}
pub unsafe fn mp_quo_digit_117(mut dividend: *mut u16) -> u16 {
    let mut q: u32 = 0_u32;
    let mut q0: u32 = 0_u32;
    let mut q1: u32 = 0_u32;
    let mut q2: u32 = 0_u32;
    q1 = (((((*dividend.offset((-2_i32) as isize)) as i32) ^ ((!0 as u16) as i32)) as u32)
        .wrapping_mul(
            ((*_reciprical_high_digit_107_get_mut()) as u32),
        ))
    .wrapping_add(
        ((*_reciprical_high_digit_107_get_mut()) as u32),
    );
    q2 = ((((((((*dividend.offset((-1_i32) as isize)) as i32) ^ ((!0 as u16) as i32)) as u32)
        .wrapping_mul(
            ((*_reciprical_low_digit_108_get_mut()) as u32),
        )) as i64)
        + ((1_i64) << (16))) as u32);
    q0 = (((q1) >> (1)).wrapping_add(((q2) >> (1)))).wrapping_add(1_u32);
    q1 = ((((*dividend.offset((-1_i32) as isize)) as i32) ^ ((!0 as u16) as i32)) as u32)
        .wrapping_mul(
            ((*_reciprical_high_digit_107_get_mut()) as u32),
        );
    q2 = ((((*dividend.offset((0) as isize)) as i32) ^ ((!0 as u16) as i32)) as u32).wrapping_mul(
        ((*_reciprical_low_digit_108_get_mut()) as u32),
    );
    q = ((((q0) >> (16)).wrapping_add(((q1) >> (1)))).wrapping_add(((q2) >> (1))))
        .wrapping_add(1_u32);
    q = ((q) >> ((16) - (2))).wrapping_add(
        ((((((*dividend.offset((0) as isize)) as i32) ^ ((!0 as u16) as i32)) as u32)
            .wrapping_mul(
                ((*_reciprical_high_digit_107_get_mut())
                    as u32),
            ))
            << (1)),
    );
    q >>= (*_modulus_shift_106_get_mut());
    return ((if ((q) < (((((1_i64) << (16)) as u32) as u32).wrapping_sub(1_u32))) {
        (q)
    } else {
        (((((1_i64) << (16)) as u32) as u32).wrapping_sub(1_u32))
    }) as u16);
}
pub unsafe fn xmp_exponent_mod_67(
    mut expout: *mut u32,
    mut expin: *const u32,
    mut exponent_ptr: *const u32,
    mut modulus: *const u32,
    mut precision: i32,
) -> i32 {
    let mut product: [u32; 64] = [0_u32; 64];
    (unsafe { XMP_Init_13(expout, 1_u32, precision) });
    if (unsafe { XMP_Test_Eq_Int_5(exponent_ptr, 0, precision) }) {
        if (unsafe { XMP_Test_Eq_Int_5(expin, 0, precision) }) {
            return -1_i32;
        }
        return 0;
    }
    if (unsafe { XMP_Test_Eq_Int_5(modulus, 0, precision) }) {
        return -2_i32;
    }
    if ((unsafe { XMP_Compare_87(expin, modulus, precision) }) >= (0)) {
        return -3_i32;
    }
    if ((unsafe { XMP_Compare_87(exponent_ptr, modulus, precision) }) >= (0)) {
        return -4_i32;
    }
    let mut limited_precision: i32 = (unsafe { XMP_Significance_6(modulus, precision) });
    if ((unsafe { XMP_Prepare_Modulus_115(modulus, limited_precision) }) != 0) {
        return -5_i32;
    }
    let mut total_bit_count: i32 =
        ((unsafe { XMP_Count_Bits_66(exponent_ptr, limited_precision) }) as i32);
    let mut sub_precision: i32 = (unsafe { XMP_Bits_To_Digits_2(total_bit_count) });
    if !(sub_precision != 0) {
        return (0);
    }
    let mut high_bit_mask: u32 = (unsafe { XMP_Bits_To_Mask_3(total_bit_count) });
    exponent_ptr = (exponent_ptr).wrapping_add(((sub_precision) - (1)) as usize);
    total_bit_count.postfix_dec();
    (unsafe { XMP_Move_86(expout, expin, limited_precision) });
    high_bit_mask >>= 1;
    if !(high_bit_mask != 0) {
        high_bit_mask = 2147483648_u32;
        exponent_ptr.postfix_dec();
    }
    'loop_: while (total_bit_count.postfix_dec() != 0) {
        (unsafe {
            let _multiplicand: *const u32 = (expout).cast_const();
            let _multiplier: *const u32 = (expout).cast_const();
            XMP_Mod_Mult_116(
                product.as_mut_ptr(),
                _multiplicand,
                _multiplier,
                limited_precision,
            )
        });
        if (((*exponent_ptr) & (high_bit_mask)) != 0) {
            (unsafe {
                XMP_Mod_Mult_116(
                    expout,
                    (product.as_mut_ptr()).cast_const(),
                    expin,
                    limited_precision,
                )
            });
        } else {
            (unsafe {
                XMP_Move_86(
                    expout,
                    (product.as_mut_ptr()).cast_const(),
                    limited_precision,
                )
            });
        }
        high_bit_mask >>= 1;
        if !(high_bit_mask != 0) {
            high_bit_mask = 2147483648_u32;
            exponent_ptr.postfix_dec();
        }
    }
    (unsafe { XMP_Init_13(product.as_mut_ptr(), 0_u32, limited_precision) });
    (unsafe { XMP_Mod_Mult_Clear_118(limited_precision) });
    return 0;
}
pub unsafe fn memrev_119(mut buffer: *mut c_char, mut length: usize) {
    let mut r2: *mut c_char =
        (&mut (*buffer.offset(((length).wrapping_sub(1_usize)) as isize)) as *mut c_char);
    'loop_: while ((buffer) < (r2)) {
        let mut b: c_char = (*buffer);
        (*buffer.postfix_inc()) = (*r2);
        (*r2.postfix_dec()) = b;
    }
}
pub unsafe fn pfunc_120(mut pkey: *const c_void, mut base: *const c_void) -> i32 {
    if (((*(pkey as *mut u16)) as i32) < ((*(base as *mut u16)) as i32)) {
        return (-1_i32);
    }
    if (((*(pkey as *mut u16)) as i32) > ((*(base as *mut u16)) as i32)) {
        return (1);
    }
    return (0);
}
pub unsafe fn XMP_Is_Small_Prime_121(mut candidate: *const u32, mut precision: i32) -> bool {
    if ((unsafe { XMP_Significance_6(candidate, precision) }) > (1)) {
        return (false);
    }
    if ((*candidate)
        > ((*primeTable_0_get_mut())
            [((((::std::mem::size_of::<[u16; 3511]>() as usize)
                .wrapping_div((::std::mem::size_of::<u16>() as usize))) as usize)
                .wrapping_sub(1_usize))] as u32))
    {
        return false;
    }
    let mut ptr: *mut u32 = ((cnc_bsearch(
        ((&mut candidate as *mut *const u32) as *const c_void),
        ((&mut (*primeTable_0_get_mut())[(0) as usize]
            as *mut u16) as *const c_void),
        ((::std::mem::size_of::<[u16; 3511]>() as usize)
            .wrapping_div((::std::mem::size_of::<u16>() as usize))),
        ::std::mem::size_of::<u16>(),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const c_void, *const c_void) -> i32,
        >(
            (pfunc_120 as unsafe fn(*const c_void, *const c_void) -> i32)
                as *const (),
        )),
    )) as *mut u32);
    return (!((ptr).is_null()));
}
pub unsafe fn XMP_Small_Divisors_Test_122(mut candidate: *const u32, mut precision: i32) -> bool {
    let mut quotient: [u32; 64] = [0_u32; 64];
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[u16; 3511]>() as usize)
                .wrapping_div((::std::mem::size_of::<u16>() as usize))))
        {
            'for_body: {
                if (((unsafe {
                    XMP_Unsigned_Div_Int_96(
                        quotient.as_mut_ptr(),
                        candidate,
                        (*primeTable_0_get_mut())
                            [(i) as usize],
                        precision,
                    )
                }) as i32)
                    == (0))
                {
                    return (false);
                }
            }
            i.postfix_inc();
        }
    }
    return (true);
}
pub unsafe fn XMP_Fermat_Test_123(
    mut candidate_prime: *const u32,
    mut rounds: u32,
    mut precision: i32,
) -> bool {
    assert!(
        ((rounds as usize)
            < ((::std::mem::size_of::<[u16; 3511]>() as usize)
                .wrapping_div((::std::mem::size_of::<u16>() as usize))))
    );
    let mut term: [u32; 64] = [0_u32; 64];
    (unsafe { XMP_Move_86(term.as_mut_ptr(), candidate_prime, precision) });
    (unsafe { XMP_Dec_78(term.as_mut_ptr(), precision) });
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (rounds)) {
            'for_body: {
                let mut result: [u32; 64] = [0_u32; 64];
                let mut small_prime: [u32; 64] = [0_u32; 64];
                (unsafe {
                    XMP_Init_13(
                        small_prime.as_mut_ptr(),
                        ((*primeTable_0_get_mut())
                            [(i) as usize] as u32),
                        precision,
                    )
                });
                (unsafe {
                    xmp_exponent_mod_67(
                        result.as_mut_ptr(),
                        (small_prime.as_mut_ptr()).cast_const(),
                        (term.as_mut_ptr()).cast_const(),
                        candidate_prime,
                        precision,
                    )
                });
                if !(unsafe { XMP_Test_Eq_Int_5((result.as_mut_ptr()).cast_const(), 1, precision) })
                {
                    return (false);
                }
            }
            i.postfix_inc();
        }
    }
    return (true);
}
pub unsafe fn XMP_Rabin_Miller_Test_124(
    rng: *mut Straw,
    mut w: *const u32,
    mut rounds: i32,
    mut precision: i32,
) -> bool {
    let mut wminus1: [u32; 64] = [0_u32; 64];
    (unsafe { XMP_Sub_Int_91(wminus1.as_mut_ptr(), w, 1_u16, false, precision) });
    let mut maxbitprecision: u32 = ((((precision as usize)
        .wrapping_mul((::std::mem::size_of::<u32>() as usize)))
    .wrapping_mul(8_usize)) as u32);
    let mut a: u32 = 0_u32;
    a = 0_u32;
    'loop_: while ((a) < (maxbitprecision)) {
        'for_body: {
            if (unsafe { XMP_Test_Bit_8((wminus1.as_mut_ptr()).cast_const(), a) }) {
                break 'loop_;
            }
        }
        a.postfix_inc();
    }
    let mut m: [u32; 64] = [0_u32; 64];
    (unsafe {
        XMP_Move_86(
            m.as_mut_ptr(),
            (wminus1.as_mut_ptr()).cast_const(),
            precision,
        )
    });
    (unsafe { XMP_Shift_Right_Bits_82(wminus1.as_mut_ptr(), (a as i32), precision) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (rounds)) {
            'for_body: {
                let mut b: [u32; 64] = [0_u32; 64];
                let mut temp: [u32; 64] = [0_u32; 64];
                (unsafe { XMP_Init_13(temp.as_mut_ptr(), 2_u32, precision) });
                (unsafe {
                    XMP_Randomize_125(
                        b.as_mut_ptr(),
                        rng,
                        (temp.as_mut_ptr()).cast_const(),
                        (wminus1.as_mut_ptr()).cast_const(),
                        precision,
                    )
                });
                let mut z: [u32; 64] = [0_u32; 64];
                (unsafe {
                    xmp_exponent_mod_67(
                        z.as_mut_ptr(),
                        (b.as_mut_ptr()).cast_const(),
                        (m.as_mut_ptr()).cast_const(),
                        w,
                        precision,
                    )
                });
                if (unsafe { XMP_Test_Eq_Int_5((z.as_mut_ptr()).cast_const(), 1, precision) })
                    || ((unsafe {
                        XMP_Compare_87(
                            (z.as_mut_ptr()).cast_const(),
                            (wminus1.as_mut_ptr()).cast_const(),
                            precision,
                        )
                    }) == (0))
                {
                    break 'for_body;
                }
                let mut j: i32 = 0_i32;
                j = 1;
                'loop__6: while ((j) < (a as i32)) {
                    'for_body_2: {
                        let mut t2: [u32; 64] = [0_u32; 64];
                        (unsafe {
                            xmp_exponent_mod_67(
                                t2.as_mut_ptr(),
                                (z.as_mut_ptr()).cast_const(),
                                (temp.as_mut_ptr()).cast_const(),
                                w,
                                precision,
                            )
                        });
                        if ((unsafe {
                            XMP_Compare_87(
                                (t2.as_mut_ptr()).cast_const(),
                                (wminus1.as_mut_ptr()).cast_const(),
                                precision,
                            )
                        }) == (0))
                        {
                            break 'loop__6;
                        }
                        if (unsafe {
                            XMP_Test_Eq_Int_5((z.as_mut_ptr()).cast_const(), 1, precision)
                        }) {
                            return false;
                        }
                    }
                    j.postfix_inc();
                }
                if ((j as u32) == (a)) {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub unsafe fn XMP_Randomize_126(
    mut result: *mut u32,
    rng: *mut Straw,
    mut total_bits: i32,
    mut precision: i32,
) {
    assert!(((unsafe { XMP_Bits_To_Digits_2(total_bits,) }) <= ((2048) / (32))));
    total_bits = (if ((total_bits) < ((precision) * (32))) {
        (total_bits)
    } else {
        ((precision) * (32))
    });
    let mut nbytes: u32 = ((((total_bits) / (8)) + (1)) as u32);
    (unsafe { XMP_Init_13(result, 0_u32, precision) });
    (unsafe { straw_dispatch_Get(rng, (result as *mut c_void), (nbytes as i32)) });
    (*(result as *mut u8).offset(((nbytes).wrapping_sub(1_u32)) as isize)) =
        (((*(result as *mut u8).offset(((nbytes).wrapping_sub(1_u32)) as isize)) as i32)
            & (((!((!0) << ((total_bits) % (8)))) as u8) as i32)) as u8;
}
pub unsafe fn XMP_Randomize_125(
    mut result: *mut u32,
    rng: *mut Straw,
    mut minval: *const u32,
    mut maxval: *const u32,
    mut precision: i32,
) {
    let mut range: [u32; 64] = [0_u32; 64];
    (unsafe { XMP_Sub_90(range.as_mut_ptr(), maxval, minval, false, precision) });
    let mut bit_count: u32 =
        (unsafe { XMP_Count_Bits_66((range.as_mut_ptr()).cast_const(), precision) });
    let mut __do_while = true;
    'loop_: while __do_while
        || ((unsafe {
            XMP_Compare_87(
                (result).cast_const(),
                (range.as_mut_ptr()).cast_const(),
                precision,
            )
        }) > (0))
    {
        __do_while = false;
        (unsafe { XMP_Randomize_126(result, rng, (bit_count as i32), precision) });
    }
    (unsafe {
        let _result: *mut u32 = result;
        let _left_number: *const u32 = (result).cast_const();
        XMP_Add_88(_result, _left_number, minval, false, precision)
    });
}
pub unsafe fn XMP_Is_Prime_127(mut prime: *const u32, mut precision: i32) -> bool {
    if !(((*prime) & (1_u32)) != 0) {
        return (false);
    }
    if (unsafe { XMP_Is_Small_Prime_121(prime, precision) }) {
        return (true);
    }
    if !(unsafe { XMP_Small_Divisors_Test_122(prime, precision) }) {
        return (false);
    }
    if !(unsafe { XMP_Fermat_Test_123(prime, 2_u32, precision) }) {
        return (false);
    }
    return (true);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct primeTable_0_SyncCell<T>(T);
impl<T> std::ops::Deref for primeTable_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for primeTable_0_SyncCell<T> {}
unsafe impl<T> Send for primeTable_0_SyncCell<T> {}

unsafe fn __static_init_primeTable_0() -> primeTable_0_SyncCell<[u16; 3511]> {
    primeTable_0_SyncCell(unsafe {
        [
            2_u16, 3_u16, 5_u16, 7_u16, 11_u16, 13_u16, 17_u16, 19_u16, 23_u16, 29_u16, 31_u16,
            37_u16, 41_u16, 43_u16, 47_u16, 53_u16, 59_u16, 61_u16, 67_u16, 71_u16, 73_u16, 79_u16,
            83_u16, 89_u16, 97_u16, 101_u16, 103_u16, 107_u16, 109_u16, 113_u16, 127_u16, 131_u16,
            137_u16, 139_u16, 149_u16, 151_u16, 157_u16, 163_u16, 167_u16, 173_u16, 179_u16,
            181_u16, 191_u16, 193_u16, 197_u16, 199_u16, 211_u16, 223_u16, 227_u16, 229_u16,
            233_u16, 239_u16, 241_u16, 251_u16, 257_u16, 263_u16, 269_u16, 271_u16, 277_u16,
            281_u16, 283_u16, 293_u16, 307_u16, 311_u16, 313_u16, 317_u16, 331_u16, 337_u16,
            347_u16, 349_u16, 353_u16, 359_u16, 367_u16, 373_u16, 379_u16, 383_u16, 389_u16,
            397_u16, 401_u16, 409_u16, 419_u16, 421_u16, 431_u16, 433_u16, 439_u16, 443_u16,
            449_u16, 457_u16, 461_u16, 463_u16, 467_u16, 479_u16, 487_u16, 491_u16, 499_u16,
            503_u16, 509_u16, 521_u16, 523_u16, 541_u16, 547_u16, 557_u16, 563_u16, 569_u16,
            571_u16, 577_u16, 587_u16, 593_u16, 599_u16, 601_u16, 607_u16, 613_u16, 617_u16,
            619_u16, 631_u16, 641_u16, 643_u16, 647_u16, 653_u16, 659_u16, 661_u16, 673_u16,
            677_u16, 683_u16, 691_u16, 701_u16, 709_u16, 719_u16, 727_u16, 733_u16, 739_u16,
            743_u16, 751_u16, 757_u16, 761_u16, 769_u16, 773_u16, 787_u16, 797_u16, 809_u16,
            811_u16, 821_u16, 823_u16, 827_u16, 829_u16, 839_u16, 853_u16, 857_u16, 859_u16,
            863_u16, 877_u16, 881_u16, 883_u16, 887_u16, 907_u16, 911_u16, 919_u16, 929_u16,
            937_u16, 941_u16, 947_u16, 953_u16, 967_u16, 971_u16, 977_u16, 983_u16, 991_u16,
            997_u16, 1009_u16, 1013_u16, 1019_u16, 1021_u16, 1031_u16, 1033_u16, 1039_u16,
            1049_u16, 1051_u16, 1061_u16, 1063_u16, 1069_u16, 1087_u16, 1091_u16, 1093_u16,
            1097_u16, 1103_u16, 1109_u16, 1117_u16, 1123_u16, 1129_u16, 1151_u16, 1153_u16,
            1163_u16, 1171_u16, 1181_u16, 1187_u16, 1193_u16, 1201_u16, 1213_u16, 1217_u16,
            1223_u16, 1229_u16, 1231_u16, 1237_u16, 1249_u16, 1259_u16, 1277_u16, 1279_u16,
            1283_u16, 1289_u16, 1291_u16, 1297_u16, 1301_u16, 1303_u16, 1307_u16, 1319_u16,
            1321_u16, 1327_u16, 1361_u16, 1367_u16, 1373_u16, 1381_u16, 1399_u16, 1409_u16,
            1423_u16, 1427_u16, 1429_u16, 1433_u16, 1439_u16, 1447_u16, 1451_u16, 1453_u16,
            1459_u16, 1471_u16, 1481_u16, 1483_u16, 1487_u16, 1489_u16, 1493_u16, 1499_u16,
            1511_u16, 1523_u16, 1531_u16, 1543_u16, 1549_u16, 1553_u16, 1559_u16, 1567_u16,
            1571_u16, 1579_u16, 1583_u16, 1597_u16, 1601_u16, 1607_u16, 1609_u16, 1613_u16,
            1619_u16, 1621_u16, 1627_u16, 1637_u16, 1657_u16, 1663_u16, 1667_u16, 1669_u16,
            1693_u16, 1697_u16, 1699_u16, 1709_u16, 1721_u16, 1723_u16, 1733_u16, 1741_u16,
            1747_u16, 1753_u16, 1759_u16, 1777_u16, 1783_u16, 1787_u16, 1789_u16, 1801_u16,
            1811_u16, 1823_u16, 1831_u16, 1847_u16, 1861_u16, 1867_u16, 1871_u16, 1873_u16,
            1877_u16, 1879_u16, 1889_u16, 1901_u16, 1907_u16, 1913_u16, 1931_u16, 1933_u16,
            1949_u16, 1951_u16, 1973_u16, 1979_u16, 1987_u16, 1993_u16, 1997_u16, 1999_u16,
            2003_u16, 2011_u16, 2017_u16, 2027_u16, 2029_u16, 2039_u16, 2053_u16, 2063_u16,
            2069_u16, 2081_u16, 2083_u16, 2087_u16, 2089_u16, 2099_u16, 2111_u16, 2113_u16,
            2129_u16, 2131_u16, 2137_u16, 2141_u16, 2143_u16, 2153_u16, 2161_u16, 2179_u16,
            2203_u16, 2207_u16, 2213_u16, 2221_u16, 2237_u16, 2239_u16, 2243_u16, 2251_u16,
            2267_u16, 2269_u16, 2273_u16, 2281_u16, 2287_u16, 2293_u16, 2297_u16, 2309_u16,
            2311_u16, 2333_u16, 2339_u16, 2341_u16, 2347_u16, 2351_u16, 2357_u16, 2371_u16,
            2377_u16, 2381_u16, 2383_u16, 2389_u16, 2393_u16, 2399_u16, 2411_u16, 2417_u16,
            2423_u16, 2437_u16, 2441_u16, 2447_u16, 2459_u16, 2467_u16, 2473_u16, 2477_u16,
            2503_u16, 2521_u16, 2531_u16, 2539_u16, 2543_u16, 2549_u16, 2551_u16, 2557_u16,
            2579_u16, 2591_u16, 2593_u16, 2609_u16, 2617_u16, 2621_u16, 2633_u16, 2647_u16,
            2657_u16, 2659_u16, 2663_u16, 2671_u16, 2677_u16, 2683_u16, 2687_u16, 2689_u16,
            2693_u16, 2699_u16, 2707_u16, 2711_u16, 2713_u16, 2719_u16, 2729_u16, 2731_u16,
            2741_u16, 2749_u16, 2753_u16, 2767_u16, 2777_u16, 2789_u16, 2791_u16, 2797_u16,
            2801_u16, 2803_u16, 2819_u16, 2833_u16, 2837_u16, 2843_u16, 2851_u16, 2857_u16,
            2861_u16, 2879_u16, 2887_u16, 2897_u16, 2903_u16, 2909_u16, 2917_u16, 2927_u16,
            2939_u16, 2953_u16, 2957_u16, 2963_u16, 2969_u16, 2971_u16, 2999_u16, 3001_u16,
            3011_u16, 3019_u16, 3023_u16, 3037_u16, 3041_u16, 3049_u16, 3061_u16, 3067_u16,
            3079_u16, 3083_u16, 3089_u16, 3109_u16, 3119_u16, 3121_u16, 3137_u16, 3163_u16,
            3167_u16, 3169_u16, 3181_u16, 3187_u16, 3191_u16, 3203_u16, 3209_u16, 3217_u16,
            3221_u16, 3229_u16, 3251_u16, 3253_u16, 3257_u16, 3259_u16, 3271_u16, 3299_u16,
            3301_u16, 3307_u16, 3313_u16, 3319_u16, 3323_u16, 3329_u16, 3331_u16, 3343_u16,
            3347_u16, 3359_u16, 3361_u16, 3371_u16, 3373_u16, 3389_u16, 3391_u16, 3407_u16,
            3413_u16, 3433_u16, 3449_u16, 3457_u16, 3461_u16, 3463_u16, 3467_u16, 3469_u16,
            3491_u16, 3499_u16, 3511_u16, 3517_u16, 3527_u16, 3529_u16, 3533_u16, 3539_u16,
            3541_u16, 3547_u16, 3557_u16, 3559_u16, 3571_u16, 3581_u16, 3583_u16, 3593_u16,
            3607_u16, 3613_u16, 3617_u16, 3623_u16, 3631_u16, 3637_u16, 3643_u16, 3659_u16,
            3671_u16, 3673_u16, 3677_u16, 3691_u16, 3697_u16, 3701_u16, 3709_u16, 3719_u16,
            3727_u16, 3733_u16, 3739_u16, 3761_u16, 3767_u16, 3769_u16, 3779_u16, 3793_u16,
            3797_u16, 3803_u16, 3821_u16, 3823_u16, 3833_u16, 3847_u16, 3851_u16, 3853_u16,
            3863_u16, 3877_u16, 3881_u16, 3889_u16, 3907_u16, 3911_u16, 3917_u16, 3919_u16,
            3923_u16, 3929_u16, 3931_u16, 3943_u16, 3947_u16, 3967_u16, 3989_u16, 4001_u16,
            4003_u16, 4007_u16, 4013_u16, 4019_u16, 4021_u16, 4027_u16, 4049_u16, 4051_u16,
            4057_u16, 4073_u16, 4079_u16, 4091_u16, 4093_u16, 4099_u16, 4111_u16, 4127_u16,
            4129_u16, 4133_u16, 4139_u16, 4153_u16, 4157_u16, 4159_u16, 4177_u16, 4201_u16,
            4211_u16, 4217_u16, 4219_u16, 4229_u16, 4231_u16, 4241_u16, 4243_u16, 4253_u16,
            4259_u16, 4261_u16, 4271_u16, 4273_u16, 4283_u16, 4289_u16, 4297_u16, 4327_u16,
            4337_u16, 4339_u16, 4349_u16, 4357_u16, 4363_u16, 4373_u16, 4391_u16, 4397_u16,
            4409_u16, 4421_u16, 4423_u16, 4441_u16, 4447_u16, 4451_u16, 4457_u16, 4463_u16,
            4481_u16, 4483_u16, 4493_u16, 4507_u16, 4513_u16, 4517_u16, 4519_u16, 4523_u16,
            4547_u16, 4549_u16, 4561_u16, 4567_u16, 4583_u16, 4591_u16, 4597_u16, 4603_u16,
            4621_u16, 4637_u16, 4639_u16, 4643_u16, 4649_u16, 4651_u16, 4657_u16, 4663_u16,
            4673_u16, 4679_u16, 4691_u16, 4703_u16, 4721_u16, 4723_u16, 4729_u16, 4733_u16,
            4751_u16, 4759_u16, 4783_u16, 4787_u16, 4789_u16, 4793_u16, 4799_u16, 4801_u16,
            4813_u16, 4817_u16, 4831_u16, 4861_u16, 4871_u16, 4877_u16, 4889_u16, 4903_u16,
            4909_u16, 4919_u16, 4931_u16, 4933_u16, 4937_u16, 4943_u16, 4951_u16, 4957_u16,
            4967_u16, 4969_u16, 4973_u16, 4987_u16, 4993_u16, 4999_u16, 5003_u16, 5009_u16,
            5011_u16, 5021_u16, 5023_u16, 5039_u16, 5051_u16, 5059_u16, 5077_u16, 5081_u16,
            5087_u16, 5099_u16, 5101_u16, 5107_u16, 5113_u16, 5119_u16, 5147_u16, 5153_u16,
            5167_u16, 5171_u16, 5179_u16, 5189_u16, 5197_u16, 5209_u16, 5227_u16, 5231_u16,
            5233_u16, 5237_u16, 5261_u16, 5273_u16, 5279_u16, 5281_u16, 5297_u16, 5303_u16,
            5309_u16, 5323_u16, 5333_u16, 5347_u16, 5351_u16, 5381_u16, 5387_u16, 5393_u16,
            5399_u16, 5407_u16, 5413_u16, 5417_u16, 5419_u16, 5431_u16, 5437_u16, 5441_u16,
            5443_u16, 5449_u16, 5471_u16, 5477_u16, 5479_u16, 5483_u16, 5501_u16, 5503_u16,
            5507_u16, 5519_u16, 5521_u16, 5527_u16, 5531_u16, 5557_u16, 5563_u16, 5569_u16,
            5573_u16, 5581_u16, 5591_u16, 5623_u16, 5639_u16, 5641_u16, 5647_u16, 5651_u16,
            5653_u16, 5657_u16, 5659_u16, 5669_u16, 5683_u16, 5689_u16, 5693_u16, 5701_u16,
            5711_u16, 5717_u16, 5737_u16, 5741_u16, 5743_u16, 5749_u16, 5779_u16, 5783_u16,
            5791_u16, 5801_u16, 5807_u16, 5813_u16, 5821_u16, 5827_u16, 5839_u16, 5843_u16,
            5849_u16, 5851_u16, 5857_u16, 5861_u16, 5867_u16, 5869_u16, 5879_u16, 5881_u16,
            5897_u16, 5903_u16, 5923_u16, 5927_u16, 5939_u16, 5953_u16, 5981_u16, 5987_u16,
            6007_u16, 6011_u16, 6029_u16, 6037_u16, 6043_u16, 6047_u16, 6053_u16, 6067_u16,
            6073_u16, 6079_u16, 6089_u16, 6091_u16, 6101_u16, 6113_u16, 6121_u16, 6131_u16,
            6133_u16, 6143_u16, 6151_u16, 6163_u16, 6173_u16, 6197_u16, 6199_u16, 6203_u16,
            6211_u16, 6217_u16, 6221_u16, 6229_u16, 6247_u16, 6257_u16, 6263_u16, 6269_u16,
            6271_u16, 6277_u16, 6287_u16, 6299_u16, 6301_u16, 6311_u16, 6317_u16, 6323_u16,
            6329_u16, 6337_u16, 6343_u16, 6353_u16, 6359_u16, 6361_u16, 6367_u16, 6373_u16,
            6379_u16, 6389_u16, 6397_u16, 6421_u16, 6427_u16, 6449_u16, 6451_u16, 6469_u16,
            6473_u16, 6481_u16, 6491_u16, 6521_u16, 6529_u16, 6547_u16, 6551_u16, 6553_u16,
            6563_u16, 6569_u16, 6571_u16, 6577_u16, 6581_u16, 6599_u16, 6607_u16, 6619_u16,
            6637_u16, 6653_u16, 6659_u16, 6661_u16, 6673_u16, 6679_u16, 6689_u16, 6691_u16,
            6701_u16, 6703_u16, 6709_u16, 6719_u16, 6733_u16, 6737_u16, 6761_u16, 6763_u16,
            6779_u16, 6781_u16, 6791_u16, 6793_u16, 6803_u16, 6823_u16, 6827_u16, 6829_u16,
            6833_u16, 6841_u16, 6857_u16, 6863_u16, 6869_u16, 6871_u16, 6883_u16, 6899_u16,
            6907_u16, 6911_u16, 6917_u16, 6947_u16, 6949_u16, 6959_u16, 6961_u16, 6967_u16,
            6971_u16, 6977_u16, 6983_u16, 6991_u16, 6997_u16, 7001_u16, 7013_u16, 7019_u16,
            7027_u16, 7039_u16, 7043_u16, 7057_u16, 7069_u16, 7079_u16, 7103_u16, 7109_u16,
            7121_u16, 7127_u16, 7129_u16, 7151_u16, 7159_u16, 7177_u16, 7187_u16, 7193_u16,
            7207_u16, 7211_u16, 7213_u16, 7219_u16, 7229_u16, 7237_u16, 7243_u16, 7247_u16,
            7253_u16, 7283_u16, 7297_u16, 7307_u16, 7309_u16, 7321_u16, 7331_u16, 7333_u16,
            7349_u16, 7351_u16, 7369_u16, 7393_u16, 7411_u16, 7417_u16, 7433_u16, 7451_u16,
            7457_u16, 7459_u16, 7477_u16, 7481_u16, 7487_u16, 7489_u16, 7499_u16, 7507_u16,
            7517_u16, 7523_u16, 7529_u16, 7537_u16, 7541_u16, 7547_u16, 7549_u16, 7559_u16,
            7561_u16, 7573_u16, 7577_u16, 7583_u16, 7589_u16, 7591_u16, 7603_u16, 7607_u16,
            7621_u16, 7639_u16, 7643_u16, 7649_u16, 7669_u16, 7673_u16, 7681_u16, 7687_u16,
            7691_u16, 7699_u16, 7703_u16, 7717_u16, 7723_u16, 7727_u16, 7741_u16, 7753_u16,
            7757_u16, 7759_u16, 7789_u16, 7793_u16, 7817_u16, 7823_u16, 7829_u16, 7841_u16,
            7853_u16, 7867_u16, 7873_u16, 7877_u16, 7879_u16, 7883_u16, 7901_u16, 7907_u16,
            7919_u16, 7927_u16, 7933_u16, 7937_u16, 7949_u16, 7951_u16, 7963_u16, 7993_u16,
            8009_u16, 8011_u16, 8017_u16, 8039_u16, 8053_u16, 8059_u16, 8069_u16, 8081_u16,
            8087_u16, 8089_u16, 8093_u16, 8101_u16, 8111_u16, 8117_u16, 8123_u16, 8147_u16,
            8161_u16, 8167_u16, 8171_u16, 8179_u16, 8191_u16, 8209_u16, 8219_u16, 8221_u16,
            8231_u16, 8233_u16, 8237_u16, 8243_u16, 8263_u16, 8269_u16, 8273_u16, 8287_u16,
            8291_u16, 8293_u16, 8297_u16, 8311_u16, 8317_u16, 8329_u16, 8353_u16, 8363_u16,
            8369_u16, 8377_u16, 8387_u16, 8389_u16, 8419_u16, 8423_u16, 8429_u16, 8431_u16,
            8443_u16, 8447_u16, 8461_u16, 8467_u16, 8501_u16, 8513_u16, 8521_u16, 8527_u16,
            8537_u16, 8539_u16, 8543_u16, 8563_u16, 8573_u16, 8581_u16, 8597_u16, 8599_u16,
            8609_u16, 8623_u16, 8627_u16, 8629_u16, 8641_u16, 8647_u16, 8663_u16, 8669_u16,
            8677_u16, 8681_u16, 8689_u16, 8693_u16, 8699_u16, 8707_u16, 8713_u16, 8719_u16,
            8731_u16, 8737_u16, 8741_u16, 8747_u16, 8753_u16, 8761_u16, 8779_u16, 8783_u16,
            8803_u16, 8807_u16, 8819_u16, 8821_u16, 8831_u16, 8837_u16, 8839_u16, 8849_u16,
            8861_u16, 8863_u16, 8867_u16, 8887_u16, 8893_u16, 8923_u16, 8929_u16, 8933_u16,
            8941_u16, 8951_u16, 8963_u16, 8969_u16, 8971_u16, 8999_u16, 9001_u16, 9007_u16,
            9011_u16, 9013_u16, 9029_u16, 9041_u16, 9043_u16, 9049_u16, 9059_u16, 9067_u16,
            9091_u16, 9103_u16, 9109_u16, 9127_u16, 9133_u16, 9137_u16, 9151_u16, 9157_u16,
            9161_u16, 9173_u16, 9181_u16, 9187_u16, 9199_u16, 9203_u16, 9209_u16, 9221_u16,
            9227_u16, 9239_u16, 9241_u16, 9257_u16, 9277_u16, 9281_u16, 9283_u16, 9293_u16,
            9311_u16, 9319_u16, 9323_u16, 9337_u16, 9341_u16, 9343_u16, 9349_u16, 9371_u16,
            9377_u16, 9391_u16, 9397_u16, 9403_u16, 9413_u16, 9419_u16, 9421_u16, 9431_u16,
            9433_u16, 9437_u16, 9439_u16, 9461_u16, 9463_u16, 9467_u16, 9473_u16, 9479_u16,
            9491_u16, 9497_u16, 9511_u16, 9521_u16, 9533_u16, 9539_u16, 9547_u16, 9551_u16,
            9587_u16, 9601_u16, 9613_u16, 9619_u16, 9623_u16, 9629_u16, 9631_u16, 9643_u16,
            9649_u16, 9661_u16, 9677_u16, 9679_u16, 9689_u16, 9697_u16, 9719_u16, 9721_u16,
            9733_u16, 9739_u16, 9743_u16, 9749_u16, 9767_u16, 9769_u16, 9781_u16, 9787_u16,
            9791_u16, 9803_u16, 9811_u16, 9817_u16, 9829_u16, 9833_u16, 9839_u16, 9851_u16,
            9857_u16, 9859_u16, 9871_u16, 9883_u16, 9887_u16, 9901_u16, 9907_u16, 9923_u16,
            9929_u16, 9931_u16, 9941_u16, 9949_u16, 9967_u16, 9973_u16, 10007_u16, 10009_u16,
            10037_u16, 10039_u16, 10061_u16, 10067_u16, 10069_u16, 10079_u16, 10091_u16, 10093_u16,
            10099_u16, 10103_u16, 10111_u16, 10133_u16, 10139_u16, 10141_u16, 10151_u16, 10159_u16,
            10163_u16, 10169_u16, 10177_u16, 10181_u16, 10193_u16, 10211_u16, 10223_u16, 10243_u16,
            10247_u16, 10253_u16, 10259_u16, 10267_u16, 10271_u16, 10273_u16, 10289_u16, 10301_u16,
            10303_u16, 10313_u16, 10321_u16, 10331_u16, 10333_u16, 10337_u16, 10343_u16, 10357_u16,
            10369_u16, 10391_u16, 10399_u16, 10427_u16, 10429_u16, 10433_u16, 10453_u16, 10457_u16,
            10459_u16, 10463_u16, 10477_u16, 10487_u16, 10499_u16, 10501_u16, 10513_u16, 10529_u16,
            10531_u16, 10559_u16, 10567_u16, 10589_u16, 10597_u16, 10601_u16, 10607_u16, 10613_u16,
            10627_u16, 10631_u16, 10639_u16, 10651_u16, 10657_u16, 10663_u16, 10667_u16, 10687_u16,
            10691_u16, 10709_u16, 10711_u16, 10723_u16, 10729_u16, 10733_u16, 10739_u16, 10753_u16,
            10771_u16, 10781_u16, 10789_u16, 10799_u16, 10831_u16, 10837_u16, 10847_u16, 10853_u16,
            10859_u16, 10861_u16, 10867_u16, 10883_u16, 10889_u16, 10891_u16, 10903_u16, 10909_u16,
            10937_u16, 10939_u16, 10949_u16, 10957_u16, 10973_u16, 10979_u16, 10987_u16, 10993_u16,
            11003_u16, 11027_u16, 11047_u16, 11057_u16, 11059_u16, 11069_u16, 11071_u16, 11083_u16,
            11087_u16, 11093_u16, 11113_u16, 11117_u16, 11119_u16, 11131_u16, 11149_u16, 11159_u16,
            11161_u16, 11171_u16, 11173_u16, 11177_u16, 11197_u16, 11213_u16, 11239_u16, 11243_u16,
            11251_u16, 11257_u16, 11261_u16, 11273_u16, 11279_u16, 11287_u16, 11299_u16, 11311_u16,
            11317_u16, 11321_u16, 11329_u16, 11351_u16, 11353_u16, 11369_u16, 11383_u16, 11393_u16,
            11399_u16, 11411_u16, 11423_u16, 11437_u16, 11443_u16, 11447_u16, 11467_u16, 11471_u16,
            11483_u16, 11489_u16, 11491_u16, 11497_u16, 11503_u16, 11519_u16, 11527_u16, 11549_u16,
            11551_u16, 11579_u16, 11587_u16, 11593_u16, 11597_u16, 11617_u16, 11621_u16, 11633_u16,
            11657_u16, 11677_u16, 11681_u16, 11689_u16, 11699_u16, 11701_u16, 11717_u16, 11719_u16,
            11731_u16, 11743_u16, 11777_u16, 11779_u16, 11783_u16, 11789_u16, 11801_u16, 11807_u16,
            11813_u16, 11821_u16, 11827_u16, 11831_u16, 11833_u16, 11839_u16, 11863_u16, 11867_u16,
            11887_u16, 11897_u16, 11903_u16, 11909_u16, 11923_u16, 11927_u16, 11933_u16, 11939_u16,
            11941_u16, 11953_u16, 11959_u16, 11969_u16, 11971_u16, 11981_u16, 11987_u16, 12007_u16,
            12011_u16, 12037_u16, 12041_u16, 12043_u16, 12049_u16, 12071_u16, 12073_u16, 12097_u16,
            12101_u16, 12107_u16, 12109_u16, 12113_u16, 12119_u16, 12143_u16, 12149_u16, 12157_u16,
            12161_u16, 12163_u16, 12197_u16, 12203_u16, 12211_u16, 12227_u16, 12239_u16, 12241_u16,
            12251_u16, 12253_u16, 12263_u16, 12269_u16, 12277_u16, 12281_u16, 12289_u16, 12301_u16,
            12323_u16, 12329_u16, 12343_u16, 12347_u16, 12373_u16, 12377_u16, 12379_u16, 12391_u16,
            12401_u16, 12409_u16, 12413_u16, 12421_u16, 12433_u16, 12437_u16, 12451_u16, 12457_u16,
            12473_u16, 12479_u16, 12487_u16, 12491_u16, 12497_u16, 12503_u16, 12511_u16, 12517_u16,
            12527_u16, 12539_u16, 12541_u16, 12547_u16, 12553_u16, 12569_u16, 12577_u16, 12583_u16,
            12589_u16, 12601_u16, 12611_u16, 12613_u16, 12619_u16, 12637_u16, 12641_u16, 12647_u16,
            12653_u16, 12659_u16, 12671_u16, 12689_u16, 12697_u16, 12703_u16, 12713_u16, 12721_u16,
            12739_u16, 12743_u16, 12757_u16, 12763_u16, 12781_u16, 12791_u16, 12799_u16, 12809_u16,
            12821_u16, 12823_u16, 12829_u16, 12841_u16, 12853_u16, 12889_u16, 12893_u16, 12899_u16,
            12907_u16, 12911_u16, 12917_u16, 12919_u16, 12923_u16, 12941_u16, 12953_u16, 12959_u16,
            12967_u16, 12973_u16, 12979_u16, 12983_u16, 13001_u16, 13003_u16, 13007_u16, 13009_u16,
            13033_u16, 13037_u16, 13043_u16, 13049_u16, 13063_u16, 13093_u16, 13099_u16, 13103_u16,
            13109_u16, 13121_u16, 13127_u16, 13147_u16, 13151_u16, 13159_u16, 13163_u16, 13171_u16,
            13177_u16, 13183_u16, 13187_u16, 13217_u16, 13219_u16, 13229_u16, 13241_u16, 13249_u16,
            13259_u16, 13267_u16, 13291_u16, 13297_u16, 13309_u16, 13313_u16, 13327_u16, 13331_u16,
            13337_u16, 13339_u16, 13367_u16, 13381_u16, 13397_u16, 13399_u16, 13411_u16, 13417_u16,
            13421_u16, 13441_u16, 13451_u16, 13457_u16, 13463_u16, 13469_u16, 13477_u16, 13487_u16,
            13499_u16, 13513_u16, 13523_u16, 13537_u16, 13553_u16, 13567_u16, 13577_u16, 13591_u16,
            13597_u16, 13613_u16, 13619_u16, 13627_u16, 13633_u16, 13649_u16, 13669_u16, 13679_u16,
            13681_u16, 13687_u16, 13691_u16, 13693_u16, 13697_u16, 13709_u16, 13711_u16, 13721_u16,
            13723_u16, 13729_u16, 13751_u16, 13757_u16, 13759_u16, 13763_u16, 13781_u16, 13789_u16,
            13799_u16, 13807_u16, 13829_u16, 13831_u16, 13841_u16, 13859_u16, 13873_u16, 13877_u16,
            13879_u16, 13883_u16, 13901_u16, 13903_u16, 13907_u16, 13913_u16, 13921_u16, 13931_u16,
            13933_u16, 13963_u16, 13967_u16, 13997_u16, 13999_u16, 14009_u16, 14011_u16, 14029_u16,
            14033_u16, 14051_u16, 14057_u16, 14071_u16, 14081_u16, 14083_u16, 14087_u16, 14107_u16,
            14143_u16, 14149_u16, 14153_u16, 14159_u16, 14173_u16, 14177_u16, 14197_u16, 14207_u16,
            14221_u16, 14243_u16, 14249_u16, 14251_u16, 14281_u16, 14293_u16, 14303_u16, 14321_u16,
            14323_u16, 14327_u16, 14341_u16, 14347_u16, 14369_u16, 14387_u16, 14389_u16, 14401_u16,
            14407_u16, 14411_u16, 14419_u16, 14423_u16, 14431_u16, 14437_u16, 14447_u16, 14449_u16,
            14461_u16, 14479_u16, 14489_u16, 14503_u16, 14519_u16, 14533_u16, 14537_u16, 14543_u16,
            14549_u16, 14551_u16, 14557_u16, 14561_u16, 14563_u16, 14591_u16, 14593_u16, 14621_u16,
            14627_u16, 14629_u16, 14633_u16, 14639_u16, 14653_u16, 14657_u16, 14669_u16, 14683_u16,
            14699_u16, 14713_u16, 14717_u16, 14723_u16, 14731_u16, 14737_u16, 14741_u16, 14747_u16,
            14753_u16, 14759_u16, 14767_u16, 14771_u16, 14779_u16, 14783_u16, 14797_u16, 14813_u16,
            14821_u16, 14827_u16, 14831_u16, 14843_u16, 14851_u16, 14867_u16, 14869_u16, 14879_u16,
            14887_u16, 14891_u16, 14897_u16, 14923_u16, 14929_u16, 14939_u16, 14947_u16, 14951_u16,
            14957_u16, 14969_u16, 14983_u16, 15013_u16, 15017_u16, 15031_u16, 15053_u16, 15061_u16,
            15073_u16, 15077_u16, 15083_u16, 15091_u16, 15101_u16, 15107_u16, 15121_u16, 15131_u16,
            15137_u16, 15139_u16, 15149_u16, 15161_u16, 15173_u16, 15187_u16, 15193_u16, 15199_u16,
            15217_u16, 15227_u16, 15233_u16, 15241_u16, 15259_u16, 15263_u16, 15269_u16, 15271_u16,
            15277_u16, 15287_u16, 15289_u16, 15299_u16, 15307_u16, 15313_u16, 15319_u16, 15329_u16,
            15331_u16, 15349_u16, 15359_u16, 15361_u16, 15373_u16, 15377_u16, 15383_u16, 15391_u16,
            15401_u16, 15413_u16, 15427_u16, 15439_u16, 15443_u16, 15451_u16, 15461_u16, 15467_u16,
            15473_u16, 15493_u16, 15497_u16, 15511_u16, 15527_u16, 15541_u16, 15551_u16, 15559_u16,
            15569_u16, 15581_u16, 15583_u16, 15601_u16, 15607_u16, 15619_u16, 15629_u16, 15641_u16,
            15643_u16, 15647_u16, 15649_u16, 15661_u16, 15667_u16, 15671_u16, 15679_u16, 15683_u16,
            15727_u16, 15731_u16, 15733_u16, 15737_u16, 15739_u16, 15749_u16, 15761_u16, 15767_u16,
            15773_u16, 15787_u16, 15791_u16, 15797_u16, 15803_u16, 15809_u16, 15817_u16, 15823_u16,
            15859_u16, 15877_u16, 15881_u16, 15887_u16, 15889_u16, 15901_u16, 15907_u16, 15913_u16,
            15919_u16, 15923_u16, 15937_u16, 15959_u16, 15971_u16, 15973_u16, 15991_u16, 16001_u16,
            16007_u16, 16033_u16, 16057_u16, 16061_u16, 16063_u16, 16067_u16, 16069_u16, 16073_u16,
            16087_u16, 16091_u16, 16097_u16, 16103_u16, 16111_u16, 16127_u16, 16139_u16, 16141_u16,
            16183_u16, 16187_u16, 16189_u16, 16193_u16, 16217_u16, 16223_u16, 16229_u16, 16231_u16,
            16249_u16, 16253_u16, 16267_u16, 16273_u16, 16301_u16, 16319_u16, 16333_u16, 16339_u16,
            16349_u16, 16361_u16, 16363_u16, 16369_u16, 16381_u16, 16411_u16, 16417_u16, 16421_u16,
            16427_u16, 16433_u16, 16447_u16, 16451_u16, 16453_u16, 16477_u16, 16481_u16, 16487_u16,
            16493_u16, 16519_u16, 16529_u16, 16547_u16, 16553_u16, 16561_u16, 16567_u16, 16573_u16,
            16603_u16, 16607_u16, 16619_u16, 16631_u16, 16633_u16, 16649_u16, 16651_u16, 16657_u16,
            16661_u16, 16673_u16, 16691_u16, 16693_u16, 16699_u16, 16703_u16, 16729_u16, 16741_u16,
            16747_u16, 16759_u16, 16763_u16, 16787_u16, 16811_u16, 16823_u16, 16829_u16, 16831_u16,
            16843_u16, 16871_u16, 16879_u16, 16883_u16, 16889_u16, 16901_u16, 16903_u16, 16921_u16,
            16927_u16, 16931_u16, 16937_u16, 16943_u16, 16963_u16, 16979_u16, 16981_u16, 16987_u16,
            16993_u16, 17011_u16, 17021_u16, 17027_u16, 17029_u16, 17033_u16, 17041_u16, 17047_u16,
            17053_u16, 17077_u16, 17093_u16, 17099_u16, 17107_u16, 17117_u16, 17123_u16, 17137_u16,
            17159_u16, 17167_u16, 17183_u16, 17189_u16, 17191_u16, 17203_u16, 17207_u16, 17209_u16,
            17231_u16, 17239_u16, 17257_u16, 17291_u16, 17293_u16, 17299_u16, 17317_u16, 17321_u16,
            17327_u16, 17333_u16, 17341_u16, 17351_u16, 17359_u16, 17377_u16, 17383_u16, 17387_u16,
            17389_u16, 17393_u16, 17401_u16, 17417_u16, 17419_u16, 17431_u16, 17443_u16, 17449_u16,
            17467_u16, 17471_u16, 17477_u16, 17483_u16, 17489_u16, 17491_u16, 17497_u16, 17509_u16,
            17519_u16, 17539_u16, 17551_u16, 17569_u16, 17573_u16, 17579_u16, 17581_u16, 17597_u16,
            17599_u16, 17609_u16, 17623_u16, 17627_u16, 17657_u16, 17659_u16, 17669_u16, 17681_u16,
            17683_u16, 17707_u16, 17713_u16, 17729_u16, 17737_u16, 17747_u16, 17749_u16, 17761_u16,
            17783_u16, 17789_u16, 17791_u16, 17807_u16, 17827_u16, 17837_u16, 17839_u16, 17851_u16,
            17863_u16, 17881_u16, 17891_u16, 17903_u16, 17909_u16, 17911_u16, 17921_u16, 17923_u16,
            17929_u16, 17939_u16, 17957_u16, 17959_u16, 17971_u16, 17977_u16, 17981_u16, 17987_u16,
            17989_u16, 18013_u16, 18041_u16, 18043_u16, 18047_u16, 18049_u16, 18059_u16, 18061_u16,
            18077_u16, 18089_u16, 18097_u16, 18119_u16, 18121_u16, 18127_u16, 18131_u16, 18133_u16,
            18143_u16, 18149_u16, 18169_u16, 18181_u16, 18191_u16, 18199_u16, 18211_u16, 18217_u16,
            18223_u16, 18229_u16, 18233_u16, 18251_u16, 18253_u16, 18257_u16, 18269_u16, 18287_u16,
            18289_u16, 18301_u16, 18307_u16, 18311_u16, 18313_u16, 18329_u16, 18341_u16, 18353_u16,
            18367_u16, 18371_u16, 18379_u16, 18397_u16, 18401_u16, 18413_u16, 18427_u16, 18433_u16,
            18439_u16, 18443_u16, 18451_u16, 18457_u16, 18461_u16, 18481_u16, 18493_u16, 18503_u16,
            18517_u16, 18521_u16, 18523_u16, 18539_u16, 18541_u16, 18553_u16, 18583_u16, 18587_u16,
            18593_u16, 18617_u16, 18637_u16, 18661_u16, 18671_u16, 18679_u16, 18691_u16, 18701_u16,
            18713_u16, 18719_u16, 18731_u16, 18743_u16, 18749_u16, 18757_u16, 18773_u16, 18787_u16,
            18793_u16, 18797_u16, 18803_u16, 18839_u16, 18859_u16, 18869_u16, 18899_u16, 18911_u16,
            18913_u16, 18917_u16, 18919_u16, 18947_u16, 18959_u16, 18973_u16, 18979_u16, 19001_u16,
            19009_u16, 19013_u16, 19031_u16, 19037_u16, 19051_u16, 19069_u16, 19073_u16, 19079_u16,
            19081_u16, 19087_u16, 19121_u16, 19139_u16, 19141_u16, 19157_u16, 19163_u16, 19181_u16,
            19183_u16, 19207_u16, 19211_u16, 19213_u16, 19219_u16, 19231_u16, 19237_u16, 19249_u16,
            19259_u16, 19267_u16, 19273_u16, 19289_u16, 19301_u16, 19309_u16, 19319_u16, 19333_u16,
            19373_u16, 19379_u16, 19381_u16, 19387_u16, 19391_u16, 19403_u16, 19417_u16, 19421_u16,
            19423_u16, 19427_u16, 19429_u16, 19433_u16, 19441_u16, 19447_u16, 19457_u16, 19463_u16,
            19469_u16, 19471_u16, 19477_u16, 19483_u16, 19489_u16, 19501_u16, 19507_u16, 19531_u16,
            19541_u16, 19543_u16, 19553_u16, 19559_u16, 19571_u16, 19577_u16, 19583_u16, 19597_u16,
            19603_u16, 19609_u16, 19661_u16, 19681_u16, 19687_u16, 19697_u16, 19699_u16, 19709_u16,
            19717_u16, 19727_u16, 19739_u16, 19751_u16, 19753_u16, 19759_u16, 19763_u16, 19777_u16,
            19793_u16, 19801_u16, 19813_u16, 19819_u16, 19841_u16, 19843_u16, 19853_u16, 19861_u16,
            19867_u16, 19889_u16, 19891_u16, 19913_u16, 19919_u16, 19927_u16, 19937_u16, 19949_u16,
            19961_u16, 19963_u16, 19973_u16, 19979_u16, 19991_u16, 19993_u16, 19997_u16, 20011_u16,
            20021_u16, 20023_u16, 20029_u16, 20047_u16, 20051_u16, 20063_u16, 20071_u16, 20089_u16,
            20101_u16, 20107_u16, 20113_u16, 20117_u16, 20123_u16, 20129_u16, 20143_u16, 20147_u16,
            20149_u16, 20161_u16, 20173_u16, 20177_u16, 20183_u16, 20201_u16, 20219_u16, 20231_u16,
            20233_u16, 20249_u16, 20261_u16, 20269_u16, 20287_u16, 20297_u16, 20323_u16, 20327_u16,
            20333_u16, 20341_u16, 20347_u16, 20353_u16, 20357_u16, 20359_u16, 20369_u16, 20389_u16,
            20393_u16, 20399_u16, 20407_u16, 20411_u16, 20431_u16, 20441_u16, 20443_u16, 20477_u16,
            20479_u16, 20483_u16, 20507_u16, 20509_u16, 20521_u16, 20533_u16, 20543_u16, 20549_u16,
            20551_u16, 20563_u16, 20593_u16, 20599_u16, 20611_u16, 20627_u16, 20639_u16, 20641_u16,
            20663_u16, 20681_u16, 20693_u16, 20707_u16, 20717_u16, 20719_u16, 20731_u16, 20743_u16,
            20747_u16, 20749_u16, 20753_u16, 20759_u16, 20771_u16, 20773_u16, 20789_u16, 20807_u16,
            20809_u16, 20849_u16, 20857_u16, 20873_u16, 20879_u16, 20887_u16, 20897_u16, 20899_u16,
            20903_u16, 20921_u16, 20929_u16, 20939_u16, 20947_u16, 20959_u16, 20963_u16, 20981_u16,
            20983_u16, 21001_u16, 21011_u16, 21013_u16, 21017_u16, 21019_u16, 21023_u16, 21031_u16,
            21059_u16, 21061_u16, 21067_u16, 21089_u16, 21101_u16, 21107_u16, 21121_u16, 21139_u16,
            21143_u16, 21149_u16, 21157_u16, 21163_u16, 21169_u16, 21179_u16, 21187_u16, 21191_u16,
            21193_u16, 21211_u16, 21221_u16, 21227_u16, 21247_u16, 21269_u16, 21277_u16, 21283_u16,
            21313_u16, 21317_u16, 21319_u16, 21323_u16, 21341_u16, 21347_u16, 21377_u16, 21379_u16,
            21383_u16, 21391_u16, 21397_u16, 21401_u16, 21407_u16, 21419_u16, 21433_u16, 21467_u16,
            21481_u16, 21487_u16, 21491_u16, 21493_u16, 21499_u16, 21503_u16, 21517_u16, 21521_u16,
            21523_u16, 21529_u16, 21557_u16, 21559_u16, 21563_u16, 21569_u16, 21577_u16, 21587_u16,
            21589_u16, 21599_u16, 21601_u16, 21611_u16, 21613_u16, 21617_u16, 21647_u16, 21649_u16,
            21661_u16, 21673_u16, 21683_u16, 21701_u16, 21713_u16, 21727_u16, 21737_u16, 21739_u16,
            21751_u16, 21757_u16, 21767_u16, 21773_u16, 21787_u16, 21799_u16, 21803_u16, 21817_u16,
            21821_u16, 21839_u16, 21841_u16, 21851_u16, 21859_u16, 21863_u16, 21871_u16, 21881_u16,
            21893_u16, 21911_u16, 21929_u16, 21937_u16, 21943_u16, 21961_u16, 21977_u16, 21991_u16,
            21997_u16, 22003_u16, 22013_u16, 22027_u16, 22031_u16, 22037_u16, 22039_u16, 22051_u16,
            22063_u16, 22067_u16, 22073_u16, 22079_u16, 22091_u16, 22093_u16, 22109_u16, 22111_u16,
            22123_u16, 22129_u16, 22133_u16, 22147_u16, 22153_u16, 22157_u16, 22159_u16, 22171_u16,
            22189_u16, 22193_u16, 22229_u16, 22247_u16, 22259_u16, 22271_u16, 22273_u16, 22277_u16,
            22279_u16, 22283_u16, 22291_u16, 22303_u16, 22307_u16, 22343_u16, 22349_u16, 22367_u16,
            22369_u16, 22381_u16, 22391_u16, 22397_u16, 22409_u16, 22433_u16, 22441_u16, 22447_u16,
            22453_u16, 22469_u16, 22481_u16, 22483_u16, 22501_u16, 22511_u16, 22531_u16, 22541_u16,
            22543_u16, 22549_u16, 22567_u16, 22571_u16, 22573_u16, 22613_u16, 22619_u16, 22621_u16,
            22637_u16, 22639_u16, 22643_u16, 22651_u16, 22669_u16, 22679_u16, 22691_u16, 22697_u16,
            22699_u16, 22709_u16, 22717_u16, 22721_u16, 22727_u16, 22739_u16, 22741_u16, 22751_u16,
            22769_u16, 22777_u16, 22783_u16, 22787_u16, 22807_u16, 22811_u16, 22817_u16, 22853_u16,
            22859_u16, 22861_u16, 22871_u16, 22877_u16, 22901_u16, 22907_u16, 22921_u16, 22937_u16,
            22943_u16, 22961_u16, 22963_u16, 22973_u16, 22993_u16, 23003_u16, 23011_u16, 23017_u16,
            23021_u16, 23027_u16, 23029_u16, 23039_u16, 23041_u16, 23053_u16, 23057_u16, 23059_u16,
            23063_u16, 23071_u16, 23081_u16, 23087_u16, 23099_u16, 23117_u16, 23131_u16, 23143_u16,
            23159_u16, 23167_u16, 23173_u16, 23189_u16, 23197_u16, 23201_u16, 23203_u16, 23209_u16,
            23227_u16, 23251_u16, 23269_u16, 23279_u16, 23291_u16, 23293_u16, 23297_u16, 23311_u16,
            23321_u16, 23327_u16, 23333_u16, 23339_u16, 23357_u16, 23369_u16, 23371_u16, 23399_u16,
            23417_u16, 23431_u16, 23447_u16, 23459_u16, 23473_u16, 23497_u16, 23509_u16, 23531_u16,
            23537_u16, 23539_u16, 23549_u16, 23557_u16, 23561_u16, 23563_u16, 23567_u16, 23581_u16,
            23593_u16, 23599_u16, 23603_u16, 23609_u16, 23623_u16, 23627_u16, 23629_u16, 23633_u16,
            23663_u16, 23669_u16, 23671_u16, 23677_u16, 23687_u16, 23689_u16, 23719_u16, 23741_u16,
            23743_u16, 23747_u16, 23753_u16, 23761_u16, 23767_u16, 23773_u16, 23789_u16, 23801_u16,
            23813_u16, 23819_u16, 23827_u16, 23831_u16, 23833_u16, 23857_u16, 23869_u16, 23873_u16,
            23879_u16, 23887_u16, 23893_u16, 23899_u16, 23909_u16, 23911_u16, 23917_u16, 23929_u16,
            23957_u16, 23971_u16, 23977_u16, 23981_u16, 23993_u16, 24001_u16, 24007_u16, 24019_u16,
            24023_u16, 24029_u16, 24043_u16, 24049_u16, 24061_u16, 24071_u16, 24077_u16, 24083_u16,
            24091_u16, 24097_u16, 24103_u16, 24107_u16, 24109_u16, 24113_u16, 24121_u16, 24133_u16,
            24137_u16, 24151_u16, 24169_u16, 24179_u16, 24181_u16, 24197_u16, 24203_u16, 24223_u16,
            24229_u16, 24239_u16, 24247_u16, 24251_u16, 24281_u16, 24317_u16, 24329_u16, 24337_u16,
            24359_u16, 24371_u16, 24373_u16, 24379_u16, 24391_u16, 24407_u16, 24413_u16, 24419_u16,
            24421_u16, 24439_u16, 24443_u16, 24469_u16, 24473_u16, 24481_u16, 24499_u16, 24509_u16,
            24517_u16, 24527_u16, 24533_u16, 24547_u16, 24551_u16, 24571_u16, 24593_u16, 24611_u16,
            24623_u16, 24631_u16, 24659_u16, 24671_u16, 24677_u16, 24683_u16, 24691_u16, 24697_u16,
            24709_u16, 24733_u16, 24749_u16, 24763_u16, 24767_u16, 24781_u16, 24793_u16, 24799_u16,
            24809_u16, 24821_u16, 24841_u16, 24847_u16, 24851_u16, 24859_u16, 24877_u16, 24889_u16,
            24907_u16, 24917_u16, 24919_u16, 24923_u16, 24943_u16, 24953_u16, 24967_u16, 24971_u16,
            24977_u16, 24979_u16, 24989_u16, 25013_u16, 25031_u16, 25033_u16, 25037_u16, 25057_u16,
            25073_u16, 25087_u16, 25097_u16, 25111_u16, 25117_u16, 25121_u16, 25127_u16, 25147_u16,
            25153_u16, 25163_u16, 25169_u16, 25171_u16, 25183_u16, 25189_u16, 25219_u16, 25229_u16,
            25237_u16, 25243_u16, 25247_u16, 25253_u16, 25261_u16, 25301_u16, 25303_u16, 25307_u16,
            25309_u16, 25321_u16, 25339_u16, 25343_u16, 25349_u16, 25357_u16, 25367_u16, 25373_u16,
            25391_u16, 25409_u16, 25411_u16, 25423_u16, 25439_u16, 25447_u16, 25453_u16, 25457_u16,
            25463_u16, 25469_u16, 25471_u16, 25523_u16, 25537_u16, 25541_u16, 25561_u16, 25577_u16,
            25579_u16, 25583_u16, 25589_u16, 25601_u16, 25603_u16, 25609_u16, 25621_u16, 25633_u16,
            25639_u16, 25643_u16, 25657_u16, 25667_u16, 25673_u16, 25679_u16, 25693_u16, 25703_u16,
            25717_u16, 25733_u16, 25741_u16, 25747_u16, 25759_u16, 25763_u16, 25771_u16, 25793_u16,
            25799_u16, 25801_u16, 25819_u16, 25841_u16, 25847_u16, 25849_u16, 25867_u16, 25873_u16,
            25889_u16, 25903_u16, 25913_u16, 25919_u16, 25931_u16, 25933_u16, 25939_u16, 25943_u16,
            25951_u16, 25969_u16, 25981_u16, 25997_u16, 25999_u16, 26003_u16, 26017_u16, 26021_u16,
            26029_u16, 26041_u16, 26053_u16, 26083_u16, 26099_u16, 26107_u16, 26111_u16, 26113_u16,
            26119_u16, 26141_u16, 26153_u16, 26161_u16, 26171_u16, 26177_u16, 26183_u16, 26189_u16,
            26203_u16, 26209_u16, 26227_u16, 26237_u16, 26249_u16, 26251_u16, 26261_u16, 26263_u16,
            26267_u16, 26293_u16, 26297_u16, 26309_u16, 26317_u16, 26321_u16, 26339_u16, 26347_u16,
            26357_u16, 26371_u16, 26387_u16, 26393_u16, 26399_u16, 26407_u16, 26417_u16, 26423_u16,
            26431_u16, 26437_u16, 26449_u16, 26459_u16, 26479_u16, 26489_u16, 26497_u16, 26501_u16,
            26513_u16, 26539_u16, 26557_u16, 26561_u16, 26573_u16, 26591_u16, 26597_u16, 26627_u16,
            26633_u16, 26641_u16, 26647_u16, 26669_u16, 26681_u16, 26683_u16, 26687_u16, 26693_u16,
            26699_u16, 26701_u16, 26711_u16, 26713_u16, 26717_u16, 26723_u16, 26729_u16, 26731_u16,
            26737_u16, 26759_u16, 26777_u16, 26783_u16, 26801_u16, 26813_u16, 26821_u16, 26833_u16,
            26839_u16, 26849_u16, 26861_u16, 26863_u16, 26879_u16, 26881_u16, 26891_u16, 26893_u16,
            26903_u16, 26921_u16, 26927_u16, 26947_u16, 26951_u16, 26953_u16, 26959_u16, 26981_u16,
            26987_u16, 26993_u16, 27011_u16, 27017_u16, 27031_u16, 27043_u16, 27059_u16, 27061_u16,
            27067_u16, 27073_u16, 27077_u16, 27091_u16, 27103_u16, 27107_u16, 27109_u16, 27127_u16,
            27143_u16, 27179_u16, 27191_u16, 27197_u16, 27211_u16, 27239_u16, 27241_u16, 27253_u16,
            27259_u16, 27271_u16, 27277_u16, 27281_u16, 27283_u16, 27299_u16, 27329_u16, 27337_u16,
            27361_u16, 27367_u16, 27397_u16, 27407_u16, 27409_u16, 27427_u16, 27431_u16, 27437_u16,
            27449_u16, 27457_u16, 27479_u16, 27481_u16, 27487_u16, 27509_u16, 27527_u16, 27529_u16,
            27539_u16, 27541_u16, 27551_u16, 27581_u16, 27583_u16, 27611_u16, 27617_u16, 27631_u16,
            27647_u16, 27653_u16, 27673_u16, 27689_u16, 27691_u16, 27697_u16, 27701_u16, 27733_u16,
            27737_u16, 27739_u16, 27743_u16, 27749_u16, 27751_u16, 27763_u16, 27767_u16, 27773_u16,
            27779_u16, 27791_u16, 27793_u16, 27799_u16, 27803_u16, 27809_u16, 27817_u16, 27823_u16,
            27827_u16, 27847_u16, 27851_u16, 27883_u16, 27893_u16, 27901_u16, 27917_u16, 27919_u16,
            27941_u16, 27943_u16, 27947_u16, 27953_u16, 27961_u16, 27967_u16, 27983_u16, 27997_u16,
            28001_u16, 28019_u16, 28027_u16, 28031_u16, 28051_u16, 28057_u16, 28069_u16, 28081_u16,
            28087_u16, 28097_u16, 28099_u16, 28109_u16, 28111_u16, 28123_u16, 28151_u16, 28163_u16,
            28181_u16, 28183_u16, 28201_u16, 28211_u16, 28219_u16, 28229_u16, 28277_u16, 28279_u16,
            28283_u16, 28289_u16, 28297_u16, 28307_u16, 28309_u16, 28319_u16, 28349_u16, 28351_u16,
            28387_u16, 28393_u16, 28403_u16, 28409_u16, 28411_u16, 28429_u16, 28433_u16, 28439_u16,
            28447_u16, 28463_u16, 28477_u16, 28493_u16, 28499_u16, 28513_u16, 28517_u16, 28537_u16,
            28541_u16, 28547_u16, 28549_u16, 28559_u16, 28571_u16, 28573_u16, 28579_u16, 28591_u16,
            28597_u16, 28603_u16, 28607_u16, 28619_u16, 28621_u16, 28627_u16, 28631_u16, 28643_u16,
            28649_u16, 28657_u16, 28661_u16, 28663_u16, 28669_u16, 28687_u16, 28697_u16, 28703_u16,
            28711_u16, 28723_u16, 28729_u16, 28751_u16, 28753_u16, 28759_u16, 28771_u16, 28789_u16,
            28793_u16, 28807_u16, 28813_u16, 28817_u16, 28837_u16, 28843_u16, 28859_u16, 28867_u16,
            28871_u16, 28879_u16, 28901_u16, 28909_u16, 28921_u16, 28927_u16, 28933_u16, 28949_u16,
            28961_u16, 28979_u16, 29009_u16, 29017_u16, 29021_u16, 29023_u16, 29027_u16, 29033_u16,
            29059_u16, 29063_u16, 29077_u16, 29101_u16, 29123_u16, 29129_u16, 29131_u16, 29137_u16,
            29147_u16, 29153_u16, 29167_u16, 29173_u16, 29179_u16, 29191_u16, 29201_u16, 29207_u16,
            29209_u16, 29221_u16, 29231_u16, 29243_u16, 29251_u16, 29269_u16, 29287_u16, 29297_u16,
            29303_u16, 29311_u16, 29327_u16, 29333_u16, 29339_u16, 29347_u16, 29363_u16, 29383_u16,
            29387_u16, 29389_u16, 29399_u16, 29401_u16, 29411_u16, 29423_u16, 29429_u16, 29437_u16,
            29443_u16, 29453_u16, 29473_u16, 29483_u16, 29501_u16, 29527_u16, 29531_u16, 29537_u16,
            29567_u16, 29569_u16, 29573_u16, 29581_u16, 29587_u16, 29599_u16, 29611_u16, 29629_u16,
            29633_u16, 29641_u16, 29663_u16, 29669_u16, 29671_u16, 29683_u16, 29717_u16, 29723_u16,
            29741_u16, 29753_u16, 29759_u16, 29761_u16, 29789_u16, 29803_u16, 29819_u16, 29833_u16,
            29837_u16, 29851_u16, 29863_u16, 29867_u16, 29873_u16, 29879_u16, 29881_u16, 29917_u16,
            29921_u16, 29927_u16, 29947_u16, 29959_u16, 29983_u16, 29989_u16, 30011_u16, 30013_u16,
            30029_u16, 30047_u16, 30059_u16, 30071_u16, 30089_u16, 30091_u16, 30097_u16, 30103_u16,
            30109_u16, 30113_u16, 30119_u16, 30133_u16, 30137_u16, 30139_u16, 30161_u16, 30169_u16,
            30181_u16, 30187_u16, 30197_u16, 30203_u16, 30211_u16, 30223_u16, 30241_u16, 30253_u16,
            30259_u16, 30269_u16, 30271_u16, 30293_u16, 30307_u16, 30313_u16, 30319_u16, 30323_u16,
            30341_u16, 30347_u16, 30367_u16, 30389_u16, 30391_u16, 30403_u16, 30427_u16, 30431_u16,
            30449_u16, 30467_u16, 30469_u16, 30491_u16, 30493_u16, 30497_u16, 30509_u16, 30517_u16,
            30529_u16, 30539_u16, 30553_u16, 30557_u16, 30559_u16, 30577_u16, 30593_u16, 30631_u16,
            30637_u16, 30643_u16, 30649_u16, 30661_u16, 30671_u16, 30677_u16, 30689_u16, 30697_u16,
            30703_u16, 30707_u16, 30713_u16, 30727_u16, 30757_u16, 30763_u16, 30773_u16, 30781_u16,
            30803_u16, 30809_u16, 30817_u16, 30829_u16, 30839_u16, 30841_u16, 30851_u16, 30853_u16,
            30859_u16, 30869_u16, 30871_u16, 30881_u16, 30893_u16, 30911_u16, 30931_u16, 30937_u16,
            30941_u16, 30949_u16, 30971_u16, 30977_u16, 30983_u16, 31013_u16, 31019_u16, 31033_u16,
            31039_u16, 31051_u16, 31063_u16, 31069_u16, 31079_u16, 31081_u16, 31091_u16, 31121_u16,
            31123_u16, 31139_u16, 31147_u16, 31151_u16, 31153_u16, 31159_u16, 31177_u16, 31181_u16,
            31183_u16, 31189_u16, 31193_u16, 31219_u16, 31223_u16, 31231_u16, 31237_u16, 31247_u16,
            31249_u16, 31253_u16, 31259_u16, 31267_u16, 31271_u16, 31277_u16, 31307_u16, 31319_u16,
            31321_u16, 31327_u16, 31333_u16, 31337_u16, 31357_u16, 31379_u16, 31387_u16, 31391_u16,
            31393_u16, 31397_u16, 31469_u16, 31477_u16, 31481_u16, 31489_u16, 31511_u16, 31513_u16,
            31517_u16, 31531_u16, 31541_u16, 31543_u16, 31547_u16, 31567_u16, 31573_u16, 31583_u16,
            31601_u16, 31607_u16, 31627_u16, 31643_u16, 31649_u16, 31657_u16, 31663_u16, 31667_u16,
            31687_u16, 31699_u16, 31721_u16, 31723_u16, 31727_u16, 31729_u16, 31741_u16, 31751_u16,
            31769_u16, 31771_u16, 31793_u16, 31799_u16, 31817_u16, 31847_u16, 31849_u16, 31859_u16,
            31873_u16, 31883_u16, 31891_u16, 31907_u16, 31957_u16, 31963_u16, 31973_u16, 31981_u16,
            31991_u16, 32003_u16, 32009_u16, 32027_u16, 32029_u16, 32051_u16, 32057_u16, 32059_u16,
            32063_u16, 32069_u16, 32077_u16, 32083_u16, 32089_u16, 32099_u16, 32117_u16, 32119_u16,
            32141_u16, 32143_u16, 32159_u16, 32173_u16, 32183_u16, 32189_u16, 32191_u16, 32203_u16,
            32213_u16, 32233_u16, 32237_u16, 32251_u16, 32257_u16, 32261_u16, 32297_u16, 32299_u16,
            32303_u16, 32309_u16, 32321_u16, 32323_u16, 32327_u16, 32341_u16, 32353_u16, 32359_u16,
            32363_u16, 32369_u16, 32371_u16, 32377_u16, 32381_u16, 32401_u16, 32411_u16, 32413_u16,
            32423_u16, 32429_u16, 32441_u16, 32443_u16, 32467_u16, 32479_u16, 32491_u16, 32497_u16,
            32503_u16, 32507_u16, 32531_u16, 32533_u16, 32537_u16, 32561_u16, 32563_u16, 32569_u16,
            32573_u16, 32579_u16, 32587_u16, 32603_u16, 32609_u16, 32611_u16, 32621_u16, 32633_u16,
            32647_u16, 32653_u16, 32687_u16, 32693_u16, 32707_u16, 32713_u16, 32717_u16, 32719_u16,
        ]

    })
}

/// The static, initialised exactly once.
pub static primeTable_0: std::sync::OnceLock<primeTable_0_SyncCell<[u16; 3511]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn primeTable_0_get() -> &'static [u16; 3511] {
    &primeTable_0.get_or_init(|| unsafe { __static_init_primeTable_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn primeTable_0_get_mut() -> &'static mut [u16; 3511] {
    let cell = primeTable_0.get_or_init(|| unsafe { __static_init_primeTable_0() });
    &mut (*(cell as *const primeTable_0_SyncCell<[u16; 3511]> as *mut primeTable_0_SyncCell<[u16; 3511]>)).0
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type anon_128 = u32;
pub const anon_128_SA: anon_128 = 1732584193;
pub const anon_128_SB: anon_128 = 4023233417;
pub const anon_128_SC: anon_128 = 2562383102;
pub const anon_128_SD: anon_128 = 271733878;
pub const anon_128_SE: anon_128 = 3285377520;
pub const anon_128_K1: anon_128 = 1518500249;
pub const anon_128_K2: anon_128 = 1859775393;
pub const anon_128_K3: anon_128 = 2400959708;
pub const anon_128_K4: anon_128 = 3395469782;
pub const anon_128_SRC_BLOCK_SIZE: anon_128 = 64;
pub const anon_128_PROC_BLOCK_SIZE: anon_128 = 320;
#[repr(C)]
#[derive(Copy, Clone)]
pub union SHAEngine_SHADigest {
    pub Long: [u32; 5],
    pub Char: [u8; 20],
}
impl Default for SHAEngine_SHADigest {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SHAEngine {
    IsCached: bool,
    FinalResult: SHAEngine_SHADigest,
    Acc: SHAEngine_SHADigest,
    Length: i32,
    PartialCount: i32,
    Partial: [c_char; 64],
}
impl SHAEngine {
pub unsafe fn Init(this: *mut Self) {
        {
            let mut __p: *mut SHAEngine = Box::leak(Box::new(std::mem::zeroed()));

            __p
        };
    }
pub unsafe fn Digest_Size() -> i32 {
        return ((::std::mem::size_of::<SHAEngine_SHADigest>()) as i32);
    }
unsafe fn Get_Constant(this: *const Self, mut index: i32) -> i32 {
        if ((index) < (20)) {
            return (anon_128_K1 as i32);
        }
        if ((index) < (40)) {
            return (anon_128_K2 as i32);
        }
        if ((index) < (60)) {
            return (anon_128_K3 as i32);
        }
        return (anon_128_K4 as i32);
    }
unsafe fn Function1(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return ((Z) ^ ((X) & ((Y) ^ (Z))));
    }
unsafe fn Function2(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return (((X) ^ (Y)) ^ (Z));
    }
unsafe fn Function3(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return (((X) & (Y)) | ((Z) & ((X) | (Y))));
    }
unsafe fn Function4(this: *const Self, mut X: i32, mut Y: i32, mut Z: i32) -> i32 {
        return (((X) ^ (Y)) ^ (Z));
    }
unsafe fn Do_Function(
        this: *const Self,
        mut index: i32,
        mut X: i32,
        mut Y: i32,
        mut Z: i32,
    ) -> i32 {
        if ((index) < (20)) {
            return (unsafe { SHAEngine::Function1(this, X, Y, Z) });
        }
        if ((index) < (40)) {
            return (unsafe { SHAEngine::Function2(this, X, Y, Z) });
        }
        if ((index) < (60)) {
            return (unsafe { SHAEngine::Function3(this, X, Y, Z) });
        }
        return (unsafe { SHAEngine::Function4(this, X, Y, Z) });
    }
unsafe fn Process_Partial(this: *mut Self, mut data: *mut *const c_void, mut length: *mut i32) {
        if ((*length) == (0)) || ((*data).is_null()) {
            return;
        }
        if (((*this).PartialCount) == (0))
            && (((*length) as u32) >= (anon_128_SRC_BLOCK_SIZE as u32))
        {
            return;
        }
        let mut add_count: i32 = (if ((((*length) as i32) as u32)
            < ((anon_128_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32))))
        {
            (((*length) as i32) as u32)
        } else {
            ((anon_128_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32)))
        } as i32);
        {
            let mut __tmp_0 = {
                ((&mut (*this).Partial[((*this).PartialCount) as usize] as *mut c_char)
                    as *mut c_void)
            };
            let mut __tmp_1 = { (add_count as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping((*data), __tmp_0, __tmp_1)
            }
            __tmp_0
        };
        (*data) = ((*data).offset((add_count) as isize) as *const c_void);
        (*this).PartialCount += add_count;
        (*length) -= add_count;
        if (((*this).PartialCount as u32) == (anon_128_SRC_BLOCK_SIZE as u32)) {
            (unsafe {
                let _source: *const c_void = ((&mut (*this).Partial[(0) as usize]
                    as *mut c_char)
                    as *const c_void);
                let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                SHAEngine::Process_Block((this).cast_const(), _source, _acc)
            });
            (*this).Length += (anon_128_SRC_BLOCK_SIZE as i32);
            (*this).PartialCount = 0;
        }
    }
pub unsafe fn Hash(this: *mut Self, mut data: *const c_void, mut length: i32) {
        (*this).IsCached = false;
        (unsafe { SHAEngine::Process_Partial(this, &mut data, &mut length) });
        if ((length) == (0)) {
            return;
        }
        let mut blocks: i32 =
            (((length as u32).wrapping_div((anon_128_SRC_BLOCK_SIZE as u32))) as i32);
        let mut source: *const i32 = (data as *const i32);
        {
            let mut bcount: i32 = 0;
            'loop_: while ((bcount) < (blocks)) {
                'for_body: {
                    (unsafe {
                        let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                        SHAEngine::Process_Block(
                            (this).cast_const(),
                            (source as *const c_void),
                            _acc,
                        )
                    });
                    (*this).Length += (anon_128_SRC_BLOCK_SIZE as i32);
                    source = (source).wrapping_add(
                        ((anon_128_SRC_BLOCK_SIZE as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))
                            as usize) as usize,
                    );
                    length -= (anon_128_SRC_BLOCK_SIZE as i32);
                }
                bcount.postfix_inc();
            }
        }
        data = (source as *const c_void);
        (unsafe { SHAEngine::Process_Partial(this, &mut data, &mut length) });
    }
pub unsafe fn Result(this: *const Self, mut result: *mut c_void) -> i32 {
        if (*this).IsCached {
            {
                let mut __tmp_2 = {
                    ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const c_void)
                };
                if ::std::mem::size_of::<SHAEngine_SHADigest>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_2,
                        result,
                        ::std::mem::size_of::<SHAEngine_SHADigest>(),
                    )
                }
                result
            };
        }
        let mut length: i32 = (((*this).Length) + ((*this).PartialCount));
        let mut partialcount: i32 = (*this).PartialCount;
        let mut partial: [c_char; 64] = [(0 as c_char); 64];
        {
            let mut __tmp_3 = { (partial.as_mut_ptr() as *mut c_void) };
            let mut __tmp_4 = { ((*this).Partial.as_ptr() as *const c_void) };
            if ::std::mem::size_of::<[c_char; 64]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_4,
                    __tmp_3,
                    ::std::mem::size_of::<[c_char; 64]>(),
                )
            }
            __tmp_3
        };
        partial[(partialcount) as usize] = (-128 as c_char);
        let mut acc: SHAEngine_SHADigest = (*this).Acc;
        if (((anon_128_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) < (9_u32)) {
            if ((((partialcount) + (1)) as u32) < (anon_128_SRC_BLOCK_SIZE as u32)) {
                {
                    let mut __tmp_5 = {
                        ((&mut partial[((partialcount) + (1)) as usize] as *mut c_char)
                            as *mut c_void)
                    };
                    let mut byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..(((anon_128_SRC_BLOCK_SIZE as u32)
                        .wrapping_sub((((partialcount) + (1)) as u32)))
                        as usize)
                    {
                        *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
                    }
                    __tmp_5
                };
            }
            (unsafe {
                SHAEngine::Process_Block(
                    this,
                    ((&mut partial[(0) as usize] as *mut c_char) as *const c_void),
                    &mut acc,
                )
            });
            partialcount = 0;
        } else {
            partialcount.postfix_inc();
        }
        {
            let mut __tmp_6 = {
                ((&mut partial[(partialcount) as usize] as *mut c_char)
                    as *mut c_void)
            };
            let mut byte_0 = __tmp_6 as *mut u8;
            for offset in
                0..(((anon_128_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_6
        };
        (*((&mut partial[((anon_128_SRC_BLOCK_SIZE as u32).wrapping_sub(4_u32)) as usize]
            as *mut c_char) as *mut i32)) =
            (((((((((length) * (8)) >> (24)) as i64) & (255_i64))
                | (((((length) * (8)) >> (8)) as i64) & (65280_i64)))
                | (((((length) * (8)) << (8)) as i64) & (16711680_i64)))
                | (((((length) * (8)) << (24)) as i64) & (4278190080_i64))) as i32);
        (unsafe {
            SHAEngine::Process_Block(
                this,
                ((&mut partial[(0) as usize] as *mut c_char) as *const c_void),
                &mut acc,
            )
        });
        {
            let mut __tmp_7 = {
                (((&(*this).FinalResult as *const SHAEngine_SHADigest) as *mut c_char)
                    as *mut c_void)
            };
            let mut __tmp_8 = { ((&mut acc as *mut SHAEngine_SHADigest) as *const c_void) };
            if ::std::mem::size_of::<SHAEngine_SHADigest>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_8,
                    __tmp_7,
                    ::std::mem::size_of::<SHAEngine_SHADigest>(),
                )
            }
            __tmp_7
        };
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<SHAEngine_SHADigest>() as usize)
                    .wrapping_div((::std::mem::size_of::<i32>() as usize))))
            {
                'for_body: {
                    (*(this as *mut Self)).FinalResult.Long[(index) as usize] =
                        (((((((((*this).FinalResult.Long[(index) as usize]) >> (24)) as i64)
                            & (255_i64))
                            | (((((*this).FinalResult.Long[(index) as usize]) >> (8)) as i64)
                                & (65280_i64)))
                            | (((((*this).FinalResult.Long[(index) as usize]) << (8)) as i64)
                                & (16711680_i64)))
                            | (((((*this).FinalResult.Long[(index) as usize]) << (24)) as i64)
                                & (4278190080_i64))) as u32);
                }
                index.postfix_inc();
            }
        }
        (*(&raw const (*this).IsCached).cast_mut()) = true;
        {
            let mut __tmp_9 =
                { ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const c_void) };
            if ::std::mem::size_of::<SHAEngine_SHADigest>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_9,
                    result,
                    ::std::mem::size_of::<SHAEngine_SHADigest>(),
                )
            }
            result
        };
        return ((::std::mem::size_of::<SHAEngine_SHADigest>()) as i32);
    }
unsafe fn Process_Block(
        this: *const Self,
        mut source: *const c_void,
        acc: *mut SHAEngine_SHADigest,
    ) {
        let mut block: [i32; 80] = [0_i32; 80];
        let mut data: *const i32 = (source as *const i32);
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index as usize)
            < ((anon_128_SRC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] =
                    ((((((((*data.offset((index) as isize)) >> (24)) as i64) & (255_i64))
                        | ((((*data.offset((index) as isize)) >> (8)) as i64) & (65280_i64)))
                        | ((((*data.offset((index) as isize)) << (8)) as i64) & (16711680_i64)))
                        | ((((*data.offset((index) as isize)) << (24)) as i64) & (4278190080_i64)))
                        as i32);
            }
            index.postfix_inc();
        }
        index = (((anon_128_SRC_BLOCK_SIZE as usize)
            .wrapping_div((::std::mem::size_of::<i32>() as usize))) as i32);
        'loop_: while ((index as usize)
            < ((anon_128_PROC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] = (unsafe {
                    _rotl_129(
                        ((((block[((index) - (3)) as usize]) ^ (block[((index) - (8)) as usize]))
                            ^ (block[((index) - (14)) as usize]))
                            ^ (block[((index) - (16)) as usize])),
                        1,
                    )
                });
            }
            index.postfix_inc();
        }
        let mut alt: SHAEngine_SHADigest = (*acc);
        index = 0;
        'loop_: while ((index as usize)
            < ((anon_128_PROC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                let mut temp: i32 = ((((((unsafe { _rotl_129((alt.Long[(0) as usize] as i32), 5) })
                    .wrapping_add(
                        ((unsafe {
                            let _X: i32 = (alt.Long[(1) as usize] as i32);
                            let _Y: i32 = (alt.Long[(2) as usize] as i32);
                            let _Z: i32 = (alt.Long[(3) as usize] as i32);
                            SHAEngine::Do_Function(this, index, _X, _Y, _Z)
                        }) as i32),
                    ))
                .wrapping_add((alt.Long[(4) as usize] as i32)))
                .wrapping_add((block[(index) as usize] as i32)))
                .wrapping_add(((unsafe { SHAEngine::Get_Constant(this, index) }) as i32)))
                    as i32);
                alt.Long[(4) as usize] = alt.Long[(3) as usize];
                alt.Long[(3) as usize] = alt.Long[(2) as usize];
                alt.Long[(2) as usize] = (unsafe { _rotl_129((alt.Long[(1) as usize] as i32), 30) } as u32);
                alt.Long[(1) as usize] = alt.Long[(0) as usize];
                alt.Long[(0) as usize] = (temp as u32);
            }
            index.postfix_inc();
        }
        (*acc).Long[(0) as usize] =
            ((*acc).Long[(0) as usize]).wrapping_add(alt.Long[(0) as usize]);
        (*acc).Long[(1) as usize] =
            ((*acc).Long[(1) as usize]).wrapping_add(alt.Long[(1) as usize]);
        (*acc).Long[(2) as usize] =
            ((*acc).Long[(2) as usize]).wrapping_add(alt.Long[(2) as usize]);
        (*acc).Long[(3) as usize] =
            ((*acc).Long[(3) as usize]).wrapping_add(alt.Long[(3) as usize]);
        (*acc).Long[(4) as usize] =
            ((*acc).Long[(4) as usize]).wrapping_add(alt.Long[(4) as usize]);
    }
}
impl Default for SHAEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SHAEngine = std::mem::zeroed();

                __v
            }
        }
    }
}
impl RandomStraw {
pub unsafe fn Reset(this: *mut Self) {
        (*this).SeedBits = 0;
        (*this).Current = 0;
        {
            let mut __tmp_0 = { ((*this).Random.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[RandomClass; 32]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_0
        };
    }
pub unsafe fn Seed_Bits_Needed(this: *const Self) -> i32 {
        let mut total: i32 =
            (((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)) as i32);
        if (((*this).SeedBits) < (total)) {
            return ((total) - ((*this).SeedBits));
        }
        return (0);
    }
pub unsafe fn Seed_Bit(this: *mut Self, mut seed: i32) {
        let mut ptr: *mut c_char = ((&mut (*this).Random[(0) as usize] as *mut RandomClass)
            as *mut RandomClass as *mut c_char)
            .offset(
                (((((*this).SeedBits) / (8)) as usize)
                    .wrapping_rem((::std::mem::size_of::<[RandomClass; 32]>() as usize)))
                    as isize,
            );
        let mut frac: c_char = (((1) << (((*this).SeedBits) & ((8) - (1)))) as c_char);
        if (((seed) & (1)) != 0) {
            (*ptr) = (((*ptr) as i32) ^ (frac as i32)) as c_char;
        }
        (*this).SeedBits.postfix_inc();
        if (((*this).SeedBits as usize)
            == ((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)))
        {
            (unsafe { RandomStraw::Scramble_Seed(this) });
        }
    }
pub unsafe fn Seed_Byte(this: *mut Self, mut seed: c_char) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (8)) {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, (seed as i32)) });
                    seed = ((seed as i32) >> 1) as c_char;
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Seed_Short(this: *mut Self, mut seed: i16) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<i16>() as usize).wrapping_mul(8_usize)))
            {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, (seed as i32)) });
                    seed = ((seed as i32) >> 1) as i16;
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Seed_Long(this: *mut Self, mut seed: i32) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<i32>() as usize).wrapping_mul(8_usize)))
            {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, seed) });
                    seed >>= 1;
                }
                index.postfix_inc();
            }
        }
    }
unsafe fn Scramble_Seed(this: *mut Self) {
        let mut sha: SHAEngine = std::mem::zeroed();
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize) < (::std::mem::size_of::<[RandomClass; 32]>())) {
                'for_body: {
                    let mut digest: [c_char; 20] = [(0 as c_char); 20];
                    (unsafe {
                        let _data: *const c_void = ((&mut (*this).Random[(0) as usize]
                            as *mut RandomClass)
                            as *const c_void);
                        let _length: i32 = (::std::mem::size_of::<[RandomClass; 32]>() as i32);
                        SHAEngine::Hash(&raw mut sha, _data, _length)
                    });
                    (unsafe {
                        SHAEngine::Result(
                            &raw const sha,
                            (digest.as_mut_ptr() as *mut c_void),
                        )
                    });
                    let mut tocopy: i32 = (if ((::std::mem::size_of::<[c_char; 20]>())
                        < ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize))))
                    {
                        ::std::mem::size_of::<[c_char; 20]>()
                    } else {
                        ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize)))
                    } as i32);
                    {
                        let mut __tmp_1 = {
                            (((&mut (*this).Random[(0) as usize] as *mut RandomClass)
                                as *mut RandomClass
                                as *mut c_char)
                                .offset((index) as isize)
                                as *mut c_void)
                        };
                        let mut __tmp_2 = { (digest.as_mut_ptr() as *const c_void) };
                        let mut __tmp_3 = { (tocopy as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                        }
                        __tmp_1
                    };
                }
                index.postfix_inc();
            }
        }
    }
unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Get(source, slen) });
        }
        let mut total: i32 = 0;
        'loop_: while ((slen) > (0)) {
            (*(source as *mut c_char)) = ((unsafe {
                RandomClass::to_i32(&raw mut self.Random[(self.Current.postfix_inc()) as usize])
            }) as c_char);
            self.Current = (((self.Current as usize).wrapping_rem(
                (((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<RandomClass>() as usize)))
                    as usize),
            )) as i32);
            source = ((source as *mut c_char)
                .offset((::std::mem::size_of::<c_char>()) as isize)
                as *mut c_void);
            slen.postfix_dec();
            total.postfix_inc();
        }
        return (total);
    }
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

pub unsafe fn _rotl_129(mut X: i32, mut n: i32) -> i32 {
    return (((((X) << (n)) as u32)
        | ((X as u32)
            >> ((((::std::mem::size_of::<i32>() as usize).wrapping_mul(8_usize)) as usize)
                .wrapping_sub((n as usize))))) as i32);
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _1_2_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _1_2_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _1_2_38_SyncCell<T> {}
unsafe impl<T> Send for _1_2_38_SyncCell<T> {}

unsafe fn __static_init__1_2_38() -> _1_2_38_SyncCell<fixed> {
    _1_2_38_SyncCell(unsafe {
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 1, 2);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _1_2_38: std::sync::OnceLock<_1_2_38_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _1_2_38_get() -> &'static fixed {
    &_1_2_38.get_or_init(|| unsafe { __static_init__1_2_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _1_2_38_get_mut() -> &'static mut fixed {
    let cell = _1_2_38.get_or_init(|| unsafe { __static_init__1_2_38() });
    &mut (*(cell as *const _1_2_38_SyncCell<fixed> as *mut _1_2_38_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _1_3_39_SyncCell<T>(T);
impl<T> std::ops::Deref for _1_3_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _1_3_39_SyncCell<T> {}
unsafe impl<T> Send for _1_3_39_SyncCell<T> {}

unsafe fn __static_init__1_3_39() -> _1_3_39_SyncCell<fixed> {
    _1_3_39_SyncCell(unsafe {
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 1, 3);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _1_3_39: std::sync::OnceLock<_1_3_39_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _1_3_39_get() -> &'static fixed {
    &_1_3_39.get_or_init(|| unsafe { __static_init__1_3_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _1_3_39_get_mut() -> &'static mut fixed {
    let cell = _1_3_39.get_or_init(|| unsafe { __static_init__1_3_39() });
    &mut (*(cell as *const _1_3_39_SyncCell<fixed> as *mut _1_3_39_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _1_4_40_SyncCell<T>(T);
impl<T> std::ops::Deref for _1_4_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _1_4_40_SyncCell<T> {}
unsafe impl<T> Send for _1_4_40_SyncCell<T> {}

unsafe fn __static_init__1_4_40() -> _1_4_40_SyncCell<fixed> {
    _1_4_40_SyncCell(unsafe {
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 1, 4);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _1_4_40: std::sync::OnceLock<_1_4_40_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _1_4_40_get() -> &'static fixed {
    &_1_4_40.get_or_init(|| unsafe { __static_init__1_4_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _1_4_40_get_mut() -> &'static mut fixed {
    let cell = _1_4_40.get_or_init(|| unsafe { __static_init__1_4_40() });
    &mut (*(cell as *const _1_4_40_SyncCell<fixed> as *mut _1_4_40_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _3_4_41_SyncCell<T>(T);
impl<T> std::ops::Deref for _3_4_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _3_4_41_SyncCell<T> {}
unsafe impl<T> Send for _3_4_41_SyncCell<T> {}

unsafe fn __static_init__3_4_41() -> _3_4_41_SyncCell<fixed> {
    _3_4_41_SyncCell(unsafe {
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 3, 4);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _3_4_41: std::sync::OnceLock<_3_4_41_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _3_4_41_get() -> &'static fixed {
    &_3_4_41.get_or_init(|| unsafe { __static_init__3_4_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _3_4_41_get_mut() -> &'static mut fixed {
    let cell = _3_4_41.get_or_init(|| unsafe { __static_init__3_4_41() });
    &mut (*(cell as *const _3_4_41_SyncCell<fixed> as *mut _3_4_41_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _2_3_42_SyncCell<T>(T);
impl<T> std::ops::Deref for _2_3_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _2_3_42_SyncCell<T> {}
unsafe impl<T> Send for _2_3_42_SyncCell<T> {}

unsafe fn __static_init__2_3_42() -> _2_3_42_SyncCell<fixed> {
    _2_3_42_SyncCell(unsafe {
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 2, 3);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _2_3_42: std::sync::OnceLock<_2_3_42_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _2_3_42_get() -> &'static fixed {
    &_2_3_42.get_or_init(|| unsafe { __static_init__2_3_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _2_3_42_get_mut() -> &'static mut fixed {
    let cell = _2_3_42.get_or_init(|| unsafe { __static_init__2_3_42() });
    &mut (*(cell as *const _2_3_42_SyncCell<fixed> as *mut _2_3_42_SyncCell<fixed>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_131_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_131_SyncCell<T> {}
unsafe impl<T> Send for buffer_131_SyncCell<T> {}

unsafe fn __static_init_buffer_131() -> buffer_131_SyncCell<[c_char; 32]> {
    buffer_131_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static buffer_131: std::sync::OnceLock<buffer_131_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_131_get() -> &'static [c_char; 32] {
    &buffer_131.get_or_init(|| unsafe { __static_init_buffer_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_131_get_mut() -> &'static mut [c_char; 32] {
    let cell = buffer_131.get_or_init(|| unsafe { __static_init_buffer_131() });
    &mut (*(cell as *const buffer_131_SyncCell<[c_char; 32]> as *mut buffer_131_SyncCell<[c_char; 32]>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Error_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Error_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Error_9_SyncCell<T> {}
unsafe impl<T> Send for Error_9_SyncCell<T> {}

unsafe fn __static_init_Error_9() -> Error_9_SyncCell<i32> {
    Error_9_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Error_9: std::sync::OnceLock<Error_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Error_9_get() -> &'static i32 {
    &Error_9.get_or_init(|| unsafe { __static_init_Error_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Error_9_get_mut() -> &'static mut i32 {
    let cell = Error_9.get_or_init(|| unsafe { __static_init_Error_9() });
    &mut (*(cell as *const Error_9_SyncCell<i32> as *mut Error_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Carry_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Carry_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Carry_10_SyncCell<T> {}
unsafe impl<T> Send for Carry_10_SyncCell<T> {}

unsafe fn __static_init_Carry_10() -> Carry_10_SyncCell<bool> {
    Carry_10_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Carry_10: std::sync::OnceLock<Carry_10_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Carry_10_get() -> &'static bool {
    &Carry_10.get_or_init(|| unsafe { __static_init_Carry_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Carry_10_get_mut() -> &'static mut bool {
    let cell = Carry_10.get_or_init(|| unsafe { __static_init_Carry_10() });
    &mut (*(cell as *const Carry_10_SyncCell<bool> as *mut Carry_10_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Borrow_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Borrow_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Borrow_11_SyncCell<T> {}
unsafe impl<T> Send for Borrow_11_SyncCell<T> {}

unsafe fn __static_init_Borrow_11() -> Borrow_11_SyncCell<bool> {
    Borrow_11_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Borrow_11: std::sync::OnceLock<Borrow_11_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Borrow_11_get() -> &'static bool {
    &Borrow_11.get_or_init(|| unsafe { __static_init_Borrow_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Borrow_11_get_mut() -> &'static mut bool {
    let cell = Borrow_11.get_or_init(|| unsafe { __static_init_Borrow_11() });
    &mut (*(cell as *const Borrow_11_SyncCell<bool> as *mut Borrow_11_SyncCell<bool>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);

#[repr(C)]

pub struct CacheStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: StrawKind,

    BufferPtr: Buffer,
    Index: i32,
    Length: i32,
}
impl CacheStraw {
pub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).Length).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut length: i32) {
        Buffer::construct_4(&raw mut (*this).BufferPtr, length);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).Length).write(0);
    }
pub unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
pub unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        let chain: *mut Straw = unsafe { std::ptr::from_mut(self).cast::<Straw>() };

        let mut total: i32 = 0;
        if ((unsafe { CacheStraw::Is_Valid((self as *mut CacheStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            'loop_: while ((slen) > (0)) {
                if ((self.Length) > (0)) {
                    let tocopy: i32 = if ((self.Length) < (slen)) {
                        self.Length
                    } else {
                        slen
                    };
                    {
                        let mut __tmp_2 = {
                            (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                                as *mut c_char)
                                .offset((self.Index) as isize)
                                as *const c_void)
                        };
                        let mut __tmp_3 = { (tocopy as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, source, __tmp_3)
                        }
                        source
                    };
                    slen -= tocopy;
                    self.Index += tocopy;
                    total += tocopy;
                    self.Length -= tocopy;
                    source = ((source as *mut c_char).offset((tocopy) as isize)
                        as *mut c_void);
                }
                if ((slen) == (0)) {
                    break;
                }
                self.Length = (unsafe {
                    let _buffer: *mut c_void =
                        (unsafe { Buffer::to_pmutlibcc_void(&raw const self.BufferPtr) });
                    let _slen: i32 = (unsafe { Buffer::Get_Size(&raw const self.BufferPtr) });
                    Straw::Get(&mut *chain, _buffer, _slen)
                });
                self.Index = 0;
                if ((self.Length) == (0)) {
                    break;
                }
            }
        }
        return (total);
    }

    /// Dispatch tag, installed by the wrapper's `new()`.
    pub unsafe fn set_kind_shim(this: *mut Self) {
        (&raw mut (*this).Kind).write(StrawKind::CacheStraw);
    }}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_GAP: StructType = 0;
pub const StructType_STRUCT_WEAP: StructType = 1;
pub const StructType_STRUCT_POWER: StructType = 2;
pub const StructType_STRUCT_REFINERY: StructType = 3;
pub const StructType_STRUCT_BARRACKS: StructType = 4;
pub const StructType_STRUCT_COUNT: StructType = 5;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub unsafe fn operator_inc_132(n: *mut StructType) -> StructType {
    (*n) = ((((*n) as i32) + (1)) as StructType);
    return (*n);
}
pub unsafe fn operator_post_inc_133(n: *mut StructType, mut _a1: i32) -> StructType {
    let mut old: StructType = (*n);
    (*n) = ((((*n) as i32) + (1)) as StructType);
    return old;
}
pub type UnitType = c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_JEEP: UnitType = 2;
pub const UnitType_UNIT_MCV: UnitType = 3;
pub const UnitType_UNIT_COUNT: UnitType = 4;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type BulletType = c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_INVISIBLE: BulletType = 0;
pub const BulletType_BULLET_CANNON: BulletType = 1;
pub const BulletType_BULLET_TORPEDO: BulletType = 2;
pub const BulletType_BULLET_FIREBALL: BulletType = 3;
pub const BulletType_BULLET_COUNT: BulletType = 4;
pub const BulletType_BULLET_FIRST: BulletType = 0;
pub unsafe fn operator_inc_134(n: *mut BulletType) -> BulletType {
    (*n) = ((((*n) as i32) + (1)) as BulletType);
    return (*n);
}
pub unsafe fn operator_post_inc_135(n: *mut BulletType, mut _a1: i32) -> BulletType {
    let mut old: BulletType = (*n);
    (*n) = ((((*n) as i32) + (1)) as BulletType);
    return old;
}
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 0;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 3;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_COUNT: HousesType = 11;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub unsafe fn operator_inc_136(n: *mut HousesType) -> HousesType {
    (*n) = ((((*n) as i32) + (1)) as HousesType);
    return (*n);
}
pub unsafe fn operator_post_inc_137(n: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*n);
    (*n) = ((((*n) as i32) + (1)) as HousesType);
    return old;
}
pub type TerrainType = c_char;
pub const TerrainType_TERRAIN_NONE: TerrainType = -1;
pub const TerrainType_TERRAIN_TREE1: TerrainType = 0;
pub const TerrainType_TERRAIN_TREE2: TerrainType = 1;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 2;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 3;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type ThemeType = c_char;
pub const ThemeType_THEME_QUIET: ThemeType = -3;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_BIGF: ThemeType = 0;
pub const ThemeType_THEME_CRUS: ThemeType = 1;
pub const ThemeType_THEME_FAC1: ThemeType = 2;
pub const ThemeType_THEME_COUNT: ThemeType = 3;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_AIR: SourceType = 4;
pub const SourceType_SOURCE_COUNT: SourceType = 5;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
pub type CrateType = u8;
pub const CrateType_CRATE_MONEY: CrateType = 0;
pub const CrateType_CRATE_UNIT: CrateType = 1;
pub const CrateType_CRATE_CLOAK: CrateType = 2;
pub const CrateType_CRATE_ARMOR: CrateType = 3;
pub const CrateType_CRATE_COUNT: CrateType = 4;
pub const CrateType_CRATE_FIRST: CrateType = 0;
pub type VQType = c_char;
pub const VQType_VQ_NONE: VQType = -1;
pub const VQType_VQ_AAGUN: VQType = 0;
pub const VQType_VQ_MIG: VQType = 1;
pub const VQType_VQ_BATTLE: VQType = 2;
pub const VQType_VQ_COUNT: VQType = 3;
pub const VQType_VQ_FIRST: VQType = 0;
pub unsafe fn operator_inc_138(n: *mut VQType) -> VQType {
    (*n) = ((((*n) as i32) + (1)) as VQType);
    return (*n);
}
pub unsafe fn operator_post_inc_139(n: *mut VQType, mut _a1: i32) -> VQType {
    let mut old: VQType = (*n);
    (*n) = ((((*n) as i32) + (1)) as VQType);
    return old;
}
pub type VocType = i16;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_GIRL_OKAY: VocType = 0;
pub const VocType_VOC_GIRL_YEAH: VocType = 1;
pub const VocType_VOC_ACKNOWL: VocType = 2;
pub const VocType_VOC_AFFIRM: VocType = 3;
pub const VocType_VOC_COUNT: VocType = 4;
pub const VocType_VOC_FIRST: VocType = 0;
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 1;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 2;
pub const AnimType_ANIM_COUNT: AnimType = 3;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 4;
pub const WarheadType_WARHEAD_TESLA: WarheadType = 5;
pub const WarheadType_WARHEAD_DOG: WarheadType = 6;
pub const WarheadType_WARHEAD_NUKE: WarheadType = 7;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 8;
pub const WarheadType_WARHEAD_FIRST: WarheadType = 0;
pub unsafe fn operator_inc_140(n: *mut WarheadType) -> WarheadType {
    (*n) = ((((*n) as i32) + (1)) as WarheadType);
    return (*n);
}
pub unsafe fn operator_post_inc_141(n: *mut WarheadType, mut _a1: i32) -> WarheadType {
    let mut old: WarheadType = (*n);
    (*n) = ((((*n) as i32) + (1)) as WarheadType);
    return old;
}
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_COLT45: WeaponType = 0;
pub const WeaponType_WEAPON_VULCAN: WeaponType = 1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 2;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 3;
pub const WeaponType_WEAPON_SCUD: WeaponType = 4;
pub const WeaponType_WEAPON_COUNT: WeaponType = 5;
pub const WeaponType_WEAPON_FIRST: WeaponType = 0;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_VERY_FAST: MPHType = 100;
pub const MPHType_MPH_LIGHT_SPEED: MPHType = 255;
#[repr(C)]

pub struct CCINIClass {
    pub SectionList: List_INIClass_INISection_,
    pub SectionIndex: IndexClass_INIClass_INISection_ptr_,
    IsDigestPresent: bool,
    Digest: [u8; 20],
}
impl CCINIClass {
    /// `CCINIClass()` (`CCINI.H:49`): the digest flag is false, and the
    /// `INIClass` base links its section list's sentinels.
    pub unsafe fn construct(this: *mut Self) {
        std::ptr::write(this, std::mem::zeroed());
        List_INIClass_INISection_::construct_list(&raw mut (*this).SectionList);
    }
}

impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            let mut __v: CCINIClass = std::mem::zeroed();
            CCINIClass::construct(&raw mut __v);
            __v
        }
    }
}
impl CCINIClass {
pub unsafe fn Load(this: *mut Self, file: *mut Straw, mut withdigest: bool) -> i32 {
        let mut ok: bool = (unsafe { INIClass::Load(this as *mut INIClass, file) });
        (unsafe { CCINIClass::Invalidate_Message_Digest(this) });
        if (ok) && (withdigest) {
            let mut digest: [u8; 20] = [0_u8; 20];
            let mut len: i32 = (unsafe {
                let _buffer: *mut c_void = (digest.as_mut_ptr() as *mut c_void);
                let _len: i32 = (::std::mem::size_of::<[u8; 20]>() as i32);
                INIClass::Get_UUBlock(this as *mut INIClass, c"Digest".as_ptr(), _buffer, _len)
            });
            if ((len) > (0)) {
                (unsafe { INIClass::Clear(this as *mut INIClass, c"Digest".as_ptr(), std::ptr::null()) });
                (unsafe { CCINIClass::Calculate_Message_Digest(this) });
                if (({
                    let mut sa = core::slice::from_raw_parts(
                        (digest.as_mut_ptr() as *const c_void) as *const u8,
                        ::std::mem::size_of::<[u8; 20]>(),
                    );
                    let mut sb = core::slice::from_raw_parts(
                        ((*this).Digest.as_mut_ptr() as *const c_void) as *const u8,
                        ::std::mem::size_of::<[u8; 20]>(),
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                }) != (0))
                {
                    return (2);
                }
            }
        }
        return ((ok) as i32);
    }
pub unsafe fn Save(this: *const Self, pipe: *mut Pipe, mut withdigest: bool) -> i32 {
        if !(withdigest) {
            return (unsafe { INIClass::Save(this as *const INIClass, pipe) });
        }
        (unsafe {
            INIClass::Clear(
                this as *mut INIClass,
                c"Digest".as_ptr(),
                std::ptr::null(),
            )
        });
        (unsafe { CCINIClass::Calculate_Message_Digest(this as *mut CCINIClass) });
        (unsafe {
            let _block: *const c_void = ((*this).Digest.as_ptr() as *const c_void);
            let _len: i32 = (::std::mem::size_of::<[u8; 20]>() as i32);
            INIClass::Put_UUBlock(
                this as *mut INIClass,
                c"Digest".as_ptr(),
                _block,
                _len,
            )
        });
        let mut length: i32 = (unsafe { INIClass::Save(this as *const INIClass, pipe) });
        (unsafe {
            INIClass::Clear(
                this as *mut INIClass,
                c"Digest".as_ptr(),
                std::ptr::null(),
            )
        });
        return (length);
    }
pub unsafe fn Get_Lepton(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: u16,
    ) -> u16 {
        let mut result: fixed = {
            let mut __v: fixed = std::mem::zeroed();
            (unsafe {
                let mut _defvalue: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_5(&raw mut __v, (defvalue as i32), 256);
                    __v
                };
                INIClass::Get_Fixed(this as *mut INIClass, &raw mut __v, section, entry, &mut _defvalue)
            });
            __v
        };
        return ((unsafe { fixed::operator_mul_16(&raw const result, 256) }) as u16);
    }
pub unsafe fn Put_Lepton(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: u16,
    ) -> bool {
        return (unsafe {
            let mut _value: fixed = {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_5(&raw mut __v, (value as i32), 256);
                __v
            };
            INIClass::Put_Fixed(this as *mut INIClass, section, entry, &mut _value)
        });
    }
pub unsafe fn Get_MPHType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: MPHType,
    ) -> MPHType {
        let mut val: i32 = (unsafe {
            INIClass::Get_Int(this as *mut INIClass, section, entry, (((defvalue as i32) * (100)) / (256)))
        });
        return ((unsafe { _Scale_To_256_142(val) }) as MPHType);
    }
pub unsafe fn Put_MPHType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: MPHType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_Int(this as *mut INIClass, section, entry, (((value as i32) * (100)) / (256)), 0)
        });
    }
pub unsafe fn Get_Owners(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        let mut ownable: i32 = defvalue;
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            ownable = 0;
            let mut name: *mut c_char =
                (unsafe { crate::cnc_strtok(buffer.as_mut_ptr(), c",".as_ptr()) });
            'loop_: while !(name).is_null() {
                ownable |= (unsafe { crate::Owner_From_Name((name).cast_const()) });
                name = (unsafe { crate::cnc_strtok(std::ptr::null_mut(), c",".as_ptr()) });
            }
        }
        return (ownable);
    }
pub unsafe fn Put_Owners(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: i32,
    ) -> bool {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        buffer[(0) as usize] = ('\0' as c_char);
        if (((value as i64)
            & ((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                | ((1_i64) << (HousesType_HOUSE_GOOD as i32))))
            == ((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                | ((1_i64) << (HousesType_HOUSE_GOOD as i32))))
        {
            (unsafe { cnc_strcat(buffer.as_mut_ptr(), c"allies".as_ptr()) });
            value = ((value as i64)
                & !((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
                    | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
                    | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))) as i32;
        }
        if (((value as i64)
            & ((((1_i64) << (HousesType_HOUSE_USSR as i32))
                | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                | ((1_i64) << (HousesType_HOUSE_BAD as i32))))
            == ((((1_i64) << (HousesType_HOUSE_USSR as i32))
                | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                | ((1_i64) << (HousesType_HOUSE_BAD as i32))))
        {
            if ((buffer[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
                (unsafe { cnc_strcat(buffer.as_mut_ptr(), c",".as_ptr()) });
            }
            (unsafe { cnc_strcat(buffer.as_mut_ptr(), c"soviet".as_ptr()) });
            value = ((value as i64)
                & !((((1_i64) << (HousesType_HOUSE_USSR as i32))
                    | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32)))) as i32;
        }
        {
            let mut house: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    if (((value) & ((1) << (house as i32))) != (0)) {
                        if ((buffer[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
                            (unsafe { cnc_strcat(buffer.as_mut_ptr(), c",".as_ptr()) });
                        }
                        (unsafe {
                            cnc_strcat(buffer.as_mut_ptr(), (unsafe { crate::House_Name(house) }))
                        });
                    }
                }
                (unsafe {
                    let _n: *mut HousesType = &mut house;
                    operator_post_inc_137(_n, 0)
                });
            }
        }
        if ((buffer[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
            return (unsafe {
                INIClass::Put_String(this as *mut INIClass, section, entry, (buffer.as_mut_ptr()).cast_const())
            });
        }
        return (true);
    }
pub unsafe fn Get_ArmorType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: ArmorType,
    ) -> ArmorType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        (unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(
                this as *mut INIClass,
                section,
                entry,
                (unsafe { crate::Armor_Name(defvalue) }),
                _buffer,
                _size,
            )
        });
        return (unsafe { crate::Armor_From_Name((buffer.as_mut_ptr()).cast_const()) });
    }
pub unsafe fn Put_ArmorType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: ArmorType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Armor_Name(value) }))
        });
    }
pub unsafe fn Get_VocType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: VocType,
    ) -> VocType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        (unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(
                this as *mut INIClass,
                section,
                entry,
                (unsafe { crate::Voc_Name(defvalue) }),
                _buffer,
                _size,
            )
        });
        return (unsafe { crate::Voc_From_Name((buffer.as_mut_ptr()).cast_const()) });
    }
pub unsafe fn Put_VocType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: VocType,
    ) -> bool {
        if ((value as i32) == (VocType_VOC_NONE as i32)) {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"<none>".as_ptr()) });
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Voc_Name(value) }))
        });
    }
pub unsafe fn Get_AnimType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: AnimType,
    ) -> AnimType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        (unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(
                this as *mut INIClass,
                section,
                entry,
                (unsafe { crate::Anim_Name(defvalue) }),
                _buffer,
                _size,
            )
        });
        return (unsafe { crate::Anim_From_Name((buffer.as_mut_ptr()).cast_const()) });
    }
pub unsafe fn Put_AnimType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: AnimType,
    ) -> bool {
        if ((value as i32) == (AnimType_ANIM_NONE as i32)) {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"<none>".as_ptr()) });
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Anim_Name(value) }))
        });
    }
pub unsafe fn Get_UnitType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: UnitType,
    ) -> UnitType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        let mut def: *const c_char = c"<none>".as_ptr();
        if ((defvalue as i32) != (UnitType_UNIT_NONE as i32)) {
            def = (unsafe { crate::Unit_Name(defvalue) });
        }
        (unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, def, _buffer, _size)
        });
        return (unsafe { crate::Unit_From_Name((buffer.as_mut_ptr()).cast_const()) });
    }
pub unsafe fn Put_UnitType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: UnitType,
    ) -> bool {
        if ((value as i32) == (UnitType_UNIT_NONE as i32)) {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"<none>".as_ptr()) });
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Unit_Name(value) }))
        });
    }
pub unsafe fn Get_WeaponType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: WeaponType,
    ) -> WeaponType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::Weapon_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return (defvalue);
    }
pub unsafe fn Put_WeaponType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: WeaponType,
    ) -> bool {
        if ((value as i32) == (WeaponType_WEAPON_NONE as i32)) {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"<none>".as_ptr()) });
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Weapon_Name(value) }))
        });
    }
pub unsafe fn Get_WarheadType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: WarheadType,
    ) -> WarheadType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            {
                let mut wh: WarheadType = WarheadType_WARHEAD_FIRST;
                'loop_: while ((wh as i32) < (WarheadType_WARHEAD_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            cnc_strcasecmp(
                                (unsafe { crate::Warhead_Name(wh) }),
                                (buffer.as_mut_ptr()).cast_const(),
                            )
                        }) == (0))
                        {
                            return (wh);
                        }
                    }
                    (unsafe {
                        let _n: *mut WarheadType = &mut wh;
                        operator_post_inc_141(_n, 0)
                    });
                }
            }
        }
        return (defvalue);
    }
pub unsafe fn Put_WarheadType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: WarheadType,
    ) -> bool {
        if ((value as i32) == (WarheadType_WARHEAD_NONE as i32)) {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"<none>".as_ptr()) });
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Warhead_Name(value) }))
        });
    }
pub unsafe fn Get_OverlayType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: OverlayType,
    ) -> OverlayType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::Overlay_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return (defvalue);
    }
pub unsafe fn Put_OverlayType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: OverlayType,
    ) -> bool {
        assert!(((value as i32) != (OverlayType_OVERLAY_NONE as i32)));
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Overlay_Name(value) }))
        });
    }
pub unsafe fn Get_BulletType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: BulletType,
    ) -> BulletType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            {
                let mut proj: BulletType = BulletType_BULLET_FIRST;
                'loop_: while ((proj as i32) < (BulletType_BULLET_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            cnc_strcasecmp(
                                (unsafe { crate::Bullet_Name(proj) }),
                                (buffer.as_mut_ptr()).cast_const(),
                            )
                        }) == (0))
                        {
                            return (proj);
                        }
                    }
                    (unsafe {
                        let _n: *mut BulletType = &mut proj;
                        operator_post_inc_135(_n, 0)
                    });
                }
            }
        }
        return (defvalue);
    }
pub unsafe fn Put_BulletType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: BulletType,
    ) -> bool {
        if ((value as i32) == (BulletType_BULLET_NONE as i32)) {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"<none>".as_ptr()) });
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Bullet_Name(value) }))
        });
    }
pub unsafe fn Get_HousesType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: HousesType,
    ) -> HousesType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::House_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return (defvalue);
    }
pub unsafe fn Put_HousesType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: HousesType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::House_Name(value) }))
        });
    }
pub unsafe fn Get_VQType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: VQType,
    ) -> VQType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            {
                let mut vq: VQType = VQType_VQ_FIRST;
                'loop_: while ((vq as i32) < (VQType_VQ_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            cnc_strcasecmp(
                                (buffer.as_mut_ptr()).cast_const(),
                                (unsafe { crate::VQ_Name(vq) }),
                            )
                        }) == (0))
                        {
                            return (vq);
                        }
                    }
                    (unsafe {
                        let _n: *mut VQType = &mut vq;
                        operator_post_inc_139(_n, 0)
                    });
                }
            }
        }
        return (defvalue);
    }
pub unsafe fn Put_VQType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: VQType,
    ) -> bool {
        if ((value as i32) == (VQType_VQ_NONE as i32)) {
            return (unsafe { INIClass::Put_String(this as *mut INIClass, section, entry, c"<none>".as_ptr()) });
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::VQ_Name(value) }))
        });
    }
pub unsafe fn Get_TheaterType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: TheaterType,
    ) -> TheaterType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::Theater_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return (defvalue);
    }
pub unsafe fn Put_TheaterType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: TheaterType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Theater_Name(value) }))
        });
    }
pub unsafe fn Get_TriggerType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> *mut TriggerTypeClass {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::Trigger_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Put_TriggerType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: *mut TriggerTypeClass,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(
                this as *mut INIClass,
                section,
                entry,
                (unsafe { crate::Trigger_Name((value).cast_const()) }),
            )
        });
    }
pub unsafe fn Get_ThemeType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: ThemeType,
    ) -> ThemeType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::Theme_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return (defvalue);
    }
pub unsafe fn Put_ThemeType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: ThemeType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(
                this as *mut INIClass,
                section,
                entry,
                (unsafe { crate::Theme_Base_Name(value) }),
            )
        });
    }
pub unsafe fn Get_SourceType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: SourceType,
    ) -> SourceType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::Source_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return (defvalue);
    }
pub unsafe fn Put_SourceType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: SourceType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Source_Name(value) }))
        });
    }
pub unsafe fn Get_CrateType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: CrateType,
    ) -> CrateType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe { crate::Crate_From_Name((buffer.as_mut_ptr()).cast_const()) });
        }
        return (defvalue);
    }
pub unsafe fn Put_CrateType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: CrateType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Crate_Name(value) }))
        });
    }
pub unsafe fn Get_TerrainType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: TerrainType,
    ) -> TerrainType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            return (unsafe {
                crate::Terrain_From_Name(
                    (unsafe { crate::cnc_strtok(buffer.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
        }
        return (defvalue);
    }
pub unsafe fn Put_TerrainType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: TerrainType,
    ) -> bool {
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (unsafe { crate::Terrain_Name(value) }))
        });
    }
pub unsafe fn Get_Buildings(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        let mut pre: i32 = 0_i32;
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            INIClass::Get_String(this as *mut INIClass, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            pre = 0;
            let mut token: *mut c_char =
                (unsafe { crate::cnc_strtok(buffer.as_mut_ptr(), c",".as_ptr()) });
            'loop_: while (!((token).is_null()))
                && (((*token) as i32) != (('\0' as c_char) as i32))
            {
                let mut building: StructType =
                    (unsafe { crate::Building_From_Name((token).cast_const()) });
                if ((building as i32) != (StructType_STRUCT_NONE as i32)) {
                    pre = ((pre as i64) | ((1_i64) << (building as i32))) as i32;
                }
                token = (unsafe { crate::cnc_strtok(std::ptr::null_mut(), c",".as_ptr()) });
            }
        } else {
            pre = defvalue;
        }
        return (pre);
    }
pub unsafe fn Put_Buildings(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: i32,
    ) -> bool {
        let mut buffer: [c_char; 128] = [0 as c_char; 128];
        let mut maxi: i32 = if ((32) < (StructType_STRUCT_COUNT as i32)) {
            32
        } else {
            (StructType_STRUCT_COUNT as i32)
        };
        {
            let mut index: StructType = StructType_STRUCT_FIRST;
            'loop_: while ((index as i32) < (maxi)) {
                'for_body: {
                    if (((value as i64) & ((1_i64) << (index as i32))) != (0_i64)) {
                        if ((buffer[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
                            (unsafe { cnc_strcat(buffer.as_mut_ptr(), c",".as_ptr()) });
                        }
                        (unsafe {
                            cnc_strcat(
                                buffer.as_mut_ptr(),
                                (unsafe { crate::Building_IniName(index) }),
                            )
                        });
                    }
                }
                (unsafe {
                    let _n: *mut StructType = &mut index;
                    operator_post_inc_133(_n, 0)
                });
            }
        }
        return (unsafe {
            INIClass::Put_String(this as *mut INIClass, section, entry, (buffer.as_mut_ptr()).cast_const())
        });
    }
pub unsafe fn Get_Unique_ID(this: *const Self) -> i32 {
        if !((*this).IsDigestPresent) {
            (unsafe {
                CCINIClass::Calculate_Message_Digest(this as *mut CCINIClass)
            });
        }
        return {
            let mut __tmp_0: CRCEngine = std::mem::zeroed();
            (unsafe {
                let _buffer: *const c_void =
                    ((&(*this).Digest[(0) as usize] as *const u8) as *const c_void);
                let _length: i32 = (::std::mem::size_of::<[u8; 20]>() as i32);
                CRCEngine::operator_call_4(
                    &mut (*{
                        CRCEngine::construct(&raw mut __tmp_0, 0);
                        &mut __tmp_0
                    }),
                    _buffer,
                    _length,
                )
            })
        };
    }
unsafe fn Calculate_Message_Digest(this: *mut Self) {
        (unsafe {
            let _self_: *const CCINIClass = (this).cast_const();
            let _out: *mut u8 = (*this).Digest.as_mut_ptr();
            crate::Calculate_Digest(_self_, _out)
        });
        (*this).IsDigestPresent = true;
    }
unsafe fn Invalidate_Message_Digest(this: *mut Self) {
        (*this).IsDigestPresent = false;
    }
}

pub unsafe fn _Scale_To_256_142(mut val: i32) -> i32 {
    val = (if ((val) < (100)) { (val) } else { (100) });
    val = (if ((val) > (0)) { (val) } else { (0) });
    val = (((val) * (256)) / (100));
    val = (if ((val) < (255)) { (val) } else { (255) });
    return (val);
}

#[derive(Clone, Copy, Default)]
pub struct TriggerTypeClass;

/// Which implementation a Straw segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum StrawKind {
    Straw = 0,
    CacheStraw = 1,
    Base64Straw = 2,
    Source = 3,
    BufferStraw = 4,
}
impl Default for StrawKind {
    fn default() -> Self {
        StrawKind::Straw
    }
}

/// Virtual dispatch for `Straw::Get` through the chain.
/// Generated -- do not edit by hand.
#[allow(unused_variables)]
pub unsafe fn straw_dispatch_Get(p: *mut Straw, source: *mut c_void, length: i32) -> i32 {
    unsafe {
        match (*p).Kind {
            StrawKind::Straw => Straw::Get(&mut *(p as *mut Straw), source, length),
            StrawKind::CacheStraw => CacheStraw::Get_shim(&mut *(p as *mut CacheStraw), source, length),
            StrawKind::Source => crate::source_get(p, source, length),
            StrawKind::BufferStraw => BufferStraw::Get(&mut *(p as *mut BufferStraw), source, length),
            StrawKind::Base64Straw => Base64Straw::Get_shim(&mut *(p as *mut Base64Straw), source, length),
        }
    }
}

/// Which implementation a Pipe segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum PipeKind {
    Pipe = 0,
    Base64Pipe = 1,
    Sink = 2,
    BufferPipe = 3,
}
impl Default for PipeKind {
    fn default() -> Self {
        PipeKind::Pipe
    }
}

/// Virtual dispatch for `Pipe::Put` through the chain.
/// Generated -- do not edit by hand.
#[allow(unused_variables)]
pub unsafe fn pipe_dispatch_Put(p: *mut Pipe, source: *const c_void, length: i32) -> i32 {
    unsafe {
        match (*p).Kind {
            PipeKind::Pipe => Pipe::Put(&mut *(p as *mut Pipe), source, length),
            PipeKind::Base64Pipe => Base64Pipe::Put_shim(&mut *(p as *mut Base64Pipe), source, length),
            PipeKind::Sink => crate::sink_put(p, source, length),
            PipeKind::BufferPipe => BufferPipe::Put(&mut *(p as *mut BufferPipe), source, length),
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_15_get();
    *_pad_61_get();
    *_encoder_62_get();
    *_decoder_63_get();
    *PacketChars_64_get();
    *_modulus_shift_106_get();
    *_reciprical_high_digit_107_get();
    *_reciprical_low_digit_108_get();
    *_modulus_sub_precision_109_get();
    *_modulus_bit_count_110_get();
    *_scratch_modulus_111_get();
    *_double_staging_number_112_get();
    *_mod_quotient_113_get();
    *_mod_divisor_114_get();
    *primeTable_0_get();
    *_1_2_38_get();
    *_1_3_39_get();
    *_1_4_40_get();
    *_3_4_41_get();
    *_2_3_42_get();
    *Error_9_get();
    *Carry_10_get();
    *Borrow_11_get();
}

impl List_INIClass_INISection_ {
    /// A zeroed list: two unlinked sentinels.
    pub unsafe fn zeroed() -> Self {
        std::mem::zeroed()
    }

    /// `GenericList()`, in place: the two sentinels link into a closed ring.
    /// `Default` cannot do this -- linking a local and returning it leaves the
    /// links pointing into the dead frame, and the links are the whole point.
    pub unsafe fn construct_list(this: *mut Self) {
        std::ptr::write(this, Self::zeroed());
        GenericNode::Link(&raw mut (*this).FirstNode, &raw mut (*this).LastNode);
    }
}

impl List_INIClass_INIEntry_ {
    /// A zeroed list: two unlinked sentinels.
    pub unsafe fn zeroed() -> Self {
        std::mem::zeroed()
    }

    /// `GenericList()`, in place.
    pub unsafe fn construct_list(this: *mut Self) {
        std::ptr::write(this, Self::zeroed());
        GenericNode::Link(&raw mut (*this).FirstNode, &raw mut (*this).LastNode);
    }
}

impl GenericList {
    /// A zeroed list: two unlinked sentinels.
    pub unsafe fn zeroed() -> Self {
        std::mem::zeroed()
    }

    /// `GenericList()`, in place.
    pub unsafe fn construct_list(this: *mut Self) {
        std::ptr::write(this, Self::zeroed());
        GenericNode::Link(&raw mut (*this).FirstNode, &raw mut (*this).LastNode);
    }
}

impl Default for GenericNode {
    fn default() -> Self {
        // `GenericNode()`: two null links, which is what a freshly allocated
        // entry has before the list links it.
        Self { NextNode: std::ptr::null_mut(), PrevNode: std::ptr::null_mut() }
    }
}

/// The three `sscanf` call sites the INI reader makes (`$%x`, `%xh`, `%x`),
/// which all parse one hex integer. A leading `$` and a trailing `h` are
/// accepted either way, because that is what the three formats are. Returns the
/// number of conversions performed, and leaves the caller's value alone when it
/// performed none -- the original ignores `sscanf`'s return, so a value that
/// does not parse keeps the default.
unsafe fn ini_sscanf_hex(source: *const c_char, out: *mut i32) -> i32 {
    if source.is_null() || out.is_null() {
        return 0;
    }
    unsafe {
        let mut p = source;
        if *p == (b'$' as c_char) {
            p = p.offset(1);
        }
        let mut value: i32 = 0;
        let mut digits = 0;
        while *p != 0 {
            let c = (*p as u8).to_ascii_uppercase();
            if c.is_ascii_digit() {
                value = value.wrapping_mul(16).wrapping_add((c - b'0') as i32);
            } else if (b'A'..=b'F').contains(&c) {
                value = value.wrapping_mul(16).wrapping_add((c - b'A' + 10) as i32);
            } else {
                break;
            }
            digits += 1;
            p = p.offset(1);
        }
        if digits == 0 {
            return 0;
        }
        *out = value;
        1
    }
}

impl List_INIClass_INISection_ {
    /// `GenericList::Delete`, instantiated for `INISection`.
    pub unsafe fn Delete(this: *mut Self) {
        // The head is re-read with a volatile load each pass: the node it names
        // is unlinked by the destructor that runs inside the loop, and without
        // the volatile the optimiser is free to hoist the load out of the loop
        // -- which drops the same section twice (the release build did exactly
        // that; the debug build did not, because it does not optimise).
        'loop_: {
            let head: *mut GenericNode =
                unsafe { std::ptr::read_volatile(&(*this).FirstNode) }.NextNode;
            if !(unsafe { GenericNode::Is_Valid(head) }) {
                break 'loop_;
            }
            {
                let mut __p: *mut INIClass_INISection = head as *mut INIClass_INISection;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}

impl List_INIClass_INIEntry_ {
    /// `GenericList::Delete`, instantiated for `INIEntry`.
    pub unsafe fn Delete(this: *mut Self) {
        // See the section list's `Delete`: the volatile read is what keeps the
        // optimiser from hoisting the head load out of a loop whose body
        // unlinks the node it names.
        'loop_: {
            let head: *mut GenericNode =
                unsafe { std::ptr::read_volatile(&(*this).FirstNode) }.NextNode;
            if !(unsafe { GenericNode::Is_Valid(head) }) {
                break 'loop_;
            }
            {
                let mut __p: *mut INIClass_INIEntry = head as *mut INIClass_INIEntry;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}

impl Drop for INIClass_INIEntry {
    fn drop(&mut self) {
        // `INIEntry::~INIEntry`: free the duplicated strings, then
        // `GenericNode::~GenericNode`, which unlinks -- the unlink is what
        // makes `GenericList::Delete`'s walk terminate.
        unsafe {
            let node: *mut GenericNode = std::ptr::from_mut(self).cast();
            cnc_free((self.Entry).cast::<c_void>());
            cnc_free((self.Value).cast::<c_void>());
            GenericNode::Unlink(node);
        }
    }
}

impl Drop for INIClass_INISection {
    fn drop(&mut self) {
        // `INISection::~INISection`: the entry list, the section string, and
        // the node unlink -- the same order the original runs them in.
        unsafe {
            let node: *mut GenericNode = std::ptr::from_mut(self).cast();
            List_INIClass_INIEntry_::Delete(&raw mut self.EntryList);
            cnc_free((self.Section).cast::<c_void>());
            GenericNode::Unlink(node);
        }
    }
}

impl Straw {
    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_3`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(&mut *(this as *mut Straw), other)
    }
    pub unsafe fn get_from_base_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_3(&mut *(this as *mut Straw), next)
    }
}

impl CacheStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }
}

impl Base64Straw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }
}

impl Pipe {
    /// `Pipe::Put_To` through the base prefix (`Pipe::Put_To_5`).
    pub unsafe fn put_to_shim(this: *mut Self, next: *mut Self) {
        let other: *mut Pipe = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Pipe>()
        };
        Pipe::Put_To_5(&mut *(this as *mut Pipe), other)
    }
    pub unsafe fn put_to_base_shim(this: *mut Self, next: *mut Pipe) {
        Pipe::Put_To_5(&mut *(this as *mut Pipe), next)
    }

    /// `Pipe::End`, the original's inline `virtual int End(void)
    /// {return(Flush());}` in pipe.h, which cpp2rust leaves out of the class
    /// it writes for the base.
    pub unsafe fn End(this: *mut Self) -> i32 {
        Pipe::Flush(&mut *this)
    }
}

impl Base64Pipe {
    /// The dispatcher's entry into the derived `Put`.
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, length: i32) -> i32 {
        Self::Put(this, source, length)
    }

    /// The dispatcher's entry into the derived `Flush`.
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        Self::Flush(this)
    }

    /// `Base64Pipe::End`, the same inline in the derived class.
    pub unsafe fn End(this: &mut Self) -> i32 {
        Self::Flush(this)
    }
}
