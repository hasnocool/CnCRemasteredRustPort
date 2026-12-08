extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe)]
pub struct GenericNode {
    NextNode: *mut GenericNode,
    PrevNode: *mut GenericNode,
}
impl GenericNode {
    pub unsafe fn copy_from(this: *mut Self, node: *mut GenericNode) {
        (&raw mut (*this).NextNode).write(std::ptr::null_mut());
        (&raw mut (*this).PrevNode).write(std::ptr::null_mut());
        (unsafe { GenericNode::Link(&raw mut (*node), this) });
    }
    pub unsafe fn copy_assign(this: *mut Self, node: *mut GenericNode) -> *mut GenericNode {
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
impl DefaultConstructibleUnsafe for GenericNode {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NextNode).write(std::ptr::null_mut());
        (&raw mut (*this).PrevNode).write(std::ptr::null_mut());
    }
}
impl DestructibleUnsafe for GenericNode {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { GenericNode::Unlink(this) });
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MoveAssignableUnsafe)]
pub struct GenericList {
    #[destroy]
    FirstNode: GenericNode,
    #[destroy]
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
    pub unsafe fn Delete(this: *mut Self) {
        'loop_: while (unsafe {
            GenericNode::Is_Valid(
                &raw const (*(unsafe { GenericNode::Next(&raw const (*this).FirstNode) })
                    .cast_const()),
            )
        }) {
            {
                let __p = (unsafe { GenericNode::Next(&raw const (*this).FirstNode) });
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl DefaultConstructibleUnsafe for GenericList {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).FirstNode);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).LastNode);
        (unsafe {
            let _node: *mut GenericNode = (&mut (*this).LastNode as *mut GenericNode);
            GenericNode::Link(&raw mut (*this).FirstNode, _node)
        });
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct List_INIClass_INIEntry_ {}
impl List_INIClass_INIEntry_ {
    pub unsafe fn First(this: *const Self) -> *mut INIClass_INIEntry {
        return ((unsafe { GenericList::First((this).cast_const()) }) as *mut INIClass_INIEntry);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct List_INIClass_INISection_ {}
impl List_INIClass_INISection_ {
    pub unsafe fn First(this: *const Self) -> *mut INIClass_INISection {
        return ((unsafe { GenericList::First((this).cast_const()) }) as *mut INIClass_INISection);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct Node_INIClass_INIEntry_ {}
impl Node_INIClass_INIEntry_ {
    pub unsafe fn Next(this: *const Self) -> *mut INIClass_INIEntry {
        return ((unsafe { GenericNode::Next((this).cast_const()) }) as *mut INIClass_INIEntry);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (unsafe { GenericNode::Is_Valid((this).cast_const()) });
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct Node_INIClass_INISection_ {}
impl Node_INIClass_INISection_ {
    pub unsafe fn Next(this: *const Self) -> *mut INIClass_INISection {
        return ((unsafe { GenericNode::Next((this).cast_const()) }) as *mut INIClass_INISection);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (unsafe { GenericNode::Is_Valid((this).cast_const()) });
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
    pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
    pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u64, construct_1, value)]
pub struct Int_64_ {
    reg: [u32; 64],
}
impl Int_64_ {
    pub unsafe fn construct_1(this: *mut Self, mut value: u64) {
        (&raw mut (*this).reg).write([0_u32; 64]);
        (unsafe {
            XMP_Init_13(
                (&mut (*this).reg[(0) as usize] as *mut u32),
                (value as u32),
                64,
            )
        });
    }
    pub unsafe fn DEREncode(this: *const Self, mut output: *mut u8) -> i32 {
        return (unsafe {
            XMP_DER_Encode_14((&(*this).reg[(0) as usize] as *const u32), output, 64)
        });
    }
}
impl Default for Int_64_ {
    fn default() -> Self {
        unsafe { Int_64_ { reg: [0_u32; 64] } }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
}
impl DefaultConstructibleUnsafe for PKey {
    unsafe fn default_constructor(this: *mut Self) {
        Int_64_::construct_1(&raw mut (*this).Modulus, 0_u64);
        Int_64_::construct_1(&raw mut (*this).Exponent, 0_u64);
        (&raw mut (*this).BitPrecision).write(0);
    }
}
impl Default for PKey {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PKey = <PKey>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut PRECISION_15: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_16(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = <fixed>::zero_init();
        let mut __tmp_0: fixed = <fixed>::zero_init();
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
        let mut __tmp_3: fixed = <fixed>::zero_init();
        let mut __tmp_2: fixed = <fixed>::zero_init();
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
        let mut __tmp_5: fixed = <fixed>::zero_init();
        let mut __tmp_4: fixed = <fixed>::zero_init();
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
        let mut __tmp_7: fixed = <fixed>::zero_init();
        let mut __tmp_6: fixed = <fixed>::zero_init();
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
        let mut __tmp_8: fixed = <fixed>::zero_init();
        (unsafe {
            LessThanComparableUnsafe::less(
                &(*{
                    fixed::construct_2(&raw mut __tmp_8, lvalue);
                    &mut __tmp_8
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_gt_21(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_9: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::greater(
                &(*{
                    fixed::construct_2(&raw mut __tmp_9, lvalue);
                    &mut __tmp_9
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_le_22(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_10: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::less_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_10, lvalue);
                    &mut __tmp_10
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_ge_23(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_11: fixed = <fixed>::zero_init();
        (unsafe {
            PartiallyOrderedWithUnsafe::greater_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_11, lvalue);
                    &mut __tmp_11
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_eq_24(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_12: fixed = <fixed>::zero_init();
        (unsafe {
            WeaklyEqualityComparableWithUnsafe::equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_12, lvalue);
                    &mut __tmp_12
                }),
                rvalue,
            )
        })
    };
}
pub unsafe fn operator_ne_25(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_13: fixed = <fixed>::zero_init();
        (unsafe {
            WeaklyEqualityComparableWithUnsafe::not_equal(
                &(*{
                    fixed::construct_2(&raw mut __tmp_13, lvalue);
                    &mut __tmp_13
                }),
                rvalue,
            )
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
pub unsafe fn Round_Up_30(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round_Up(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Round_Down_31(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round_Down(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Round_32(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Round(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Saturate_33(__return: *mut fixed, value: *const fixed, mut capvalue: u32) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Saturate_34(__return: *mut fixed, value: *const fixed, capvalue: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Sub_Saturate_35(__return: *mut fixed, value: *const fixed, mut capvalue: u32) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Sub_Saturate_36(__return: *mut fixed, value: *const fixed, capvalue: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
pub unsafe fn Inverse_37(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Inverse(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_44 {
    pub Whole: u16,
    pub Fraction: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(u32, construct_2, value)]
#[cpp_from(f32, construct_3, value)]
#[cpp_into(u32, to_u32)]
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
            / (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) as u64)))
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
                != (*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) as u64),
            ))
            .wrapping_add(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) >> (1)) as u64),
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
            let mut __tmp_14: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_mul_assign_9(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_14, &(*this));
                            &mut __tmp_14
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_mul_16(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_15: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_mul_assign_10(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_15, &(*this));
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
            let mut __tmp_16: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_div_assign_11(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_16, &(*this));
                            &mut __tmp_16
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_div_18(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_17: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_div_assign_12(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_17, &(*this));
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
            let mut __tmp_18: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_18, &(*this));
                            &mut __tmp_18
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_add_20(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_19: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_add_assign(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_19, &(*this));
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
            let mut __tmp_20: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_20, &(*this));
                            &mut __tmp_20
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_sub_22(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_21: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_sub_assign(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_21, &(*this));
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
            let mut __tmp_22: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_shr_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_22, &(*this));
                            &mut __tmp_22
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_23: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_shl_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_23, &(*this));
                            &mut __tmp_23
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
    pub unsafe fn operator_lt_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            < ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))));
    }
    pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))));
    }
    pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))));
    }
    pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))));
    }
    pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))));
    }
    pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))));
    }
    pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15))
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
    pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            > ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))))
        {
            (*this).Data.Raw = (capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)));
        }
    }
    pub unsafe fn Saturate_44(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { PartiallyOrderedWithUnsafe::greater(&raw const (*this), capvalue) }) {
            assign_unsafe!((*this) = (*capvalue));
        }
    }
    pub unsafe fn Sub_Saturate_45(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            >= ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)))))
        {
            (*this).Data.Raw = ((capvalue)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15))))
            .wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Sub_Saturate_46(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { PartiallyOrderedWithUnsafe::greater_equal(&raw const (*this), capvalue) }) {
            (*this).Data.Raw = ((*capvalue).Data.Raw).wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Inverse(this: *mut Self) {
        {
            let mut __tmp_24: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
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
                assign_unsafe!((*this) = _arg0)
            })
        };
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(<anon_43>::default());
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        (*this).Data.Raw = (*rvalue).Data.Raw;
    }
}
impl LessThanComparableUnsafe for fixed {
    unsafe fn less(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) < ((*rvalue).Data.Raw));
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn cnc_lrotl_45(mut value: i32, mut shift: i32) -> i32 {
    return ((((value as u32) << (shift)) | ((value as u32) >> ((32) - (shift)))) as i32);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_46 {
    pub Composite: i32,
    pub Buffer: [libc::c_char; 4],
}
impl Default for anon_46 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
#[cpp_into(i32, to_i32)]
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
}
impl DefaultConstructibleUnsafe for CRCEngine {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CRCEngine::construct(this, 0);
        }
    }
}
impl Default for CRCEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCEngine = <CRCEngine>::zero_init();
                CRCEngine::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
struct IndexClass_INIClass_INIEntry_ptr__NodeElement {
    pub ID: i32,
    pub Data: *mut INIClass_INIEntry,
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveConstructibleUnsafe, SwappableUnsafe)]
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
            let __p = (*this).IndexTable;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(),
                )))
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
        let mut table: *mut IndexClass_INIClass_INIEntry_ptr__NodeElement = Box::leak(
            (0..((((*this).IndexSize) + (amount)) as usize))
                .map(|_| <IndexClass_INIClass_INIEntry_ptr__NodeElement>::default())
                .collect::<Box<[IndexClass_INIClass_INIEntry_ptr__NodeElement]>>(),
        )
        .as_mut_ptr();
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
                let __p = (*this).IndexTable;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(
                            ),
                    )))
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
            libc::qsort(
                ((&mut (*(*this).IndexTable.offset((0) as isize))
                    as *mut IndexClass_INIClass_INIEntry_ptr__NodeElement)
                    as *mut ::libc::c_void),
                ((*this).IndexCount as usize),
                ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(),
                Some(std::mem::transmute::<
                    *const (),
                    unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
                >(
                    (IndexClass_INIClass_INIEntry_ptr_::search_compfunc
                        as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32)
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
        return ((libc::bsearch(
            ((&mut node as *mut IndexClass_INIClass_INIEntry_ptr__NodeElement)
                as *const ::libc::c_void),
            ((&mut (*(*this).IndexTable.offset((0) as isize))
                as *mut IndexClass_INIClass_INIEntry_ptr__NodeElement)
                as *const ::libc::c_void),
            ((*this).IndexCount as usize),
            ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(),
            Some(std::mem::transmute::<
                *const (),
                unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
            >(
                (IndexClass_INIClass_INIEntry_ptr_::search_compfunc
                    as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32)
                    as *const (),
            )),
        )) as *const IndexClass_INIClass_INIEntry_ptr__NodeElement);
    }
    unsafe fn search_compfunc(
        mut ptr1: *const ::libc::c_void,
        mut ptr2: *const ::libc::c_void,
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
impl DestructibleUnsafe for IndexClass_INIClass_INIEntry_ptr_ {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { IndexClass_INIClass_INIEntry_ptr_::Clear(this) });
    }
}
impl CopyAssignableUnsafe for IndexClass_INIClass_INIEntry_ptr_ {
    unsafe fn copy_assign(this: *mut Self, src: *const Self) -> *mut Self {
        IndexClass_INIClass_INIEntry_ptr_::copy_assign(this, src);
        this
    }
}
impl MoveAssignableUnsafe for IndexClass_INIClass_INIEntry_ptr_ {
    unsafe fn move_assign(this: *mut Self, src: *mut Self) -> *mut Self {
        IndexClass_INIClass_INIEntry_ptr_::copy_assign(this, src);
        this
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
struct IndexClass_INIClass_INISection_ptr__NodeElement {
    pub ID: i32,
    pub Data: *mut INIClass_INISection,
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveConstructibleUnsafe, SwappableUnsafe)]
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
            let __p = (*this).IndexTable;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(),
                )))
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
        let mut table: *mut IndexClass_INIClass_INISection_ptr__NodeElement = Box::leak(
            (0..((((*this).IndexSize) + (amount)) as usize))
                .map(|_| <IndexClass_INIClass_INISection_ptr__NodeElement>::default())
                .collect::<Box<[IndexClass_INIClass_INISection_ptr__NodeElement]>>(),
        )
        .as_mut_ptr();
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
                let __p = (*this).IndexTable;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(
                            ),
                    )))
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
            libc::qsort(
                ((&mut (*(*this).IndexTable.offset((0) as isize))
                    as *mut IndexClass_INIClass_INISection_ptr__NodeElement)
                    as *mut ::libc::c_void),
                ((*this).IndexCount as usize),
                ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(),
                Some(std::mem::transmute::<
                    *const (),
                    unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
                >(
                    (IndexClass_INIClass_INISection_ptr_::search_compfunc
                        as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32)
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
        return ((libc::bsearch(
            ((&mut node as *mut IndexClass_INIClass_INISection_ptr__NodeElement)
                as *const ::libc::c_void),
            ((&mut (*(*this).IndexTable.offset((0) as isize))
                as *mut IndexClass_INIClass_INISection_ptr__NodeElement)
                as *const ::libc::c_void),
            ((*this).IndexCount as usize),
            ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(),
            Some(std::mem::transmute::<
                *const (),
                unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
            >(
                (IndexClass_INIClass_INISection_ptr_::search_compfunc
                    as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32)
                    as *const (),
            )),
        )) as *const IndexClass_INIClass_INISection_ptr__NodeElement);
    }
    unsafe fn search_compfunc(
        mut ptr1: *const ::libc::c_void,
        mut ptr2: *const ::libc::c_void,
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
impl DestructibleUnsafe for IndexClass_INIClass_INISection_ptr_ {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { IndexClass_INIClass_INISection_ptr_::Clear(this) });
    }
}
impl CopyAssignableUnsafe for IndexClass_INIClass_INISection_ptr_ {
    unsafe fn copy_assign(this: *mut Self, src: *const Self) -> *mut Self {
        IndexClass_INIClass_INISection_ptr_::copy_assign(this, src);
        this
    }
}
impl MoveAssignableUnsafe for IndexClass_INIClass_INISection_ptr_ {
    unsafe fn move_assign(this: *mut Self, src: *mut Self) -> *mut Self {
        IndexClass_INIClass_INISection_ptr_::copy_assign(this, src);
        this
    }
}
pub type anon_47 = u32;
pub const anon_47_MAX_LINE_LENGTH: anon_47 = 128;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe)]
struct INIClass_INIEntry {
    pub Entry: *mut libc::c_char,
    pub Value: *mut libc::c_char,
}
impl INIClass_INIEntry {
    pub unsafe fn construct(
        this: *mut Self,
        mut entry: *mut libc::c_char,
        mut value: *mut libc::c_char,
    ) {
        (&raw mut (*this).Entry).write(entry);
        (&raw mut (*this).Value).write(value);
    }
    pub unsafe fn Index_ID(this: *const Self) -> i32 {
        return {
            let mut __tmp_25: CRCEngine = <CRCEngine>::zero_init();
            (unsafe {
                let _buffer: *const ::libc::c_void = ((*this).Entry as *const ::libc::c_void);
                let _length: i32 = ((libc::strlen(((*this).Entry).cast_const())) as i32);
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
impl DestructibleUnsafe for INIClass_INIEntry {
    unsafe fn destroy(this: *mut Self) {
        libcc2rs::free_unsafe(((*this).Entry as *mut ::libc::c_void));
        (*this).Entry = std::ptr::null_mut();
        libcc2rs::free_unsafe(((*this).Value as *mut ::libc::c_void));
        (*this).Value = std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for INIClass_INIEntry {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            INIClass_INIEntry::construct(this, std::ptr::null_mut(), std::ptr::null_mut());
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DefaultConstructibleUnsafe)]
#[cpp_from(*mut libc::c_char , construct, value)]
struct INIClass_INISection {
    pub Section: *mut libc::c_char,
    pub EntryList: List_INIClass_INIEntry_,
    pub EntryIndex: IndexClass_INIClass_INIEntry_ptr_,
}
impl INIClass_INISection {
    pub unsafe fn construct(this: *mut Self, mut section: *mut libc::c_char) {
        (&raw mut (*this).Section).write(section);
        (&raw mut (*this).EntryList).write(<List_INIClass_INIEntry_>::default());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).EntryIndex);
    }
    pub unsafe fn Index_ID(this: *const Self) -> i32 {
        return {
            let mut __tmp_26: CRCEngine = <CRCEngine>::zero_init();
            (unsafe {
                let _buffer: *const ::libc::c_void = ((*this).Section as *const ::libc::c_void);
                let _length: i32 = ((libc::strlen(((*this).Section).cast_const())) as i32);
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
}
impl DestructibleUnsafe for INIClass_INISection {
    unsafe fn destroy(this: *mut Self) {
        libcc2rs::free_unsafe(((*this).Section as *mut ::libc::c_void));
        (*this).Section = std::ptr::null_mut();
        (unsafe { GenericList::Delete(&raw mut (*this).EntryList) });
        DestructibleUnsafe::destroy(&raw mut (*this).EntryIndex);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe)]
pub struct INIClass {
    SectionList: List_INIClass_INISection_,
    SectionIndex: IndexClass_INIClass_INISection_ptr_,
}
impl INIClass {
    pub unsafe fn Is_Loaded(this: *const Self) -> bool {
        return (!(unsafe { GenericList::Is_Empty(&raw const (*this).SectionList) }));
    }
    pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { INIClass::Find_Section(this, section) }).is_null()));
        }
        return (!((unsafe { INIClass::Find_Entry(this, section, entry) }).is_null()));
    }
    pub unsafe fn Section_Present(this: *const Self, mut section: *const libc::c_char) -> bool {
        return (!((unsafe { INIClass::Find_Section(this, section) }).is_null()));
    }
}
impl DefaultConstructibleUnsafe for INIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SectionList).write(<List_INIClass_INISection_>::default());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SectionIndex);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_into(*mut ::libc::c_void , to_pmutlibcc_void)]
#[cpp_into(*mut libc::c_char , to_pmutlibcc_char)]
pub struct Buffer {
    BufferPtr: *mut ::libc::c_void,
    Size: i64,
    IsAllocated: bool,
}
impl Buffer {
    pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut libc::c_char {
        return ((*this).BufferPtr as *mut libc::c_char);
    }
    pub unsafe fn Get_Buffer(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn Get_Size(this: *const Self) -> i64 {
        return ((*this).Size);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
pub struct BufferPipe {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferPipe {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut length: i32) {
        Buffer::construct_1(&raw mut (*this).BufferPtr, buffer, (length as i64));
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
pub type Base64Pipe_CodeControl = u32;
pub const Base64Pipe_CodeControl_ENCODE: Base64Pipe_CodeControl = 0;
pub const Base64Pipe_CodeControl_DECODE: Base64Pipe_CodeControl = 1;
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(Base64Pipe_CodeControl, construct, value)]
pub struct Base64Pipe {
    Control: Base64Pipe_CodeControl,
    Counter: i32,
    CBuffer: [libc::c_char; 4],
    PBuffer: [libc::c_char; 3],
}
impl Base64Pipe {
    pub unsafe fn construct(this: *mut Self, mut control: Base64Pipe_CodeControl) {
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).CBuffer).write([(0 as libc::c_char); 4]);
        (&raw mut (*this).PBuffer).write([(0 as libc::c_char); 3]);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
pub struct BufferStraw {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *const ::libc::c_void, mut length: i32) {
        Buffer::construct_1(
            &raw mut (*this).BufferPtr,
            (buffer as *mut ::libc::c_void),
            (length as i64),
        );
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
pub type Base64Straw_CodeControl = u32;
pub const Base64Straw_CodeControl_ENCODE: Base64Straw_CodeControl = 0;
pub const Base64Straw_CodeControl_DECODE: Base64Straw_CodeControl = 1;
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(Base64Straw_CodeControl, construct, value)]
pub struct Base64Straw {
    Control: Base64Straw_CodeControl,
    Counter: i32,
    CBuffer: [libc::c_char; 4],
    PBuffer: [libc::c_char; 3],
}
impl Base64Straw {
    pub unsafe fn construct(this: *mut Self, mut control: Base64Straw_CodeControl) {
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).CBuffer).write([(0 as libc::c_char); 4]);
        (&raw mut (*this).PBuffer).write([(0 as libc::c_char); 3]);
    }
}
impl DestructibleUnsafe for INIClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { INIClass::Clear(this, std::ptr::null(), std::ptr::null()) });
        DestructibleUnsafe::destroy(&raw mut (*this).SectionIndex);
    }
}
impl INIClass {
    pub unsafe fn Clear(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        if (section).is_null() {
            (unsafe { GenericList::Delete(&raw mut (*this).SectionList) });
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
                            let __p = entptr;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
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
                        let __p = secptr;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            }
        }
        return (true);
    }
}
impl INIClass {
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        let mut end_of_file: bool = false;
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        'loop_: while !(end_of_file) {
            (unsafe {
                let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
                let _len: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                Read_Line_48(file, _buffer, _len, &mut end_of_file)
            });
            if end_of_file {
                return (false);
            }
            if ((buffer[(0) as usize] as i32) == (('[' as libc::c_char) as i32))
                && (!((unsafe { strchr_49(buffer.as_mut_ptr(), ((']' as libc::c_char) as i32)) })
                    .is_null()))
            {
                break;
            }
        }
        'loop_: while !(end_of_file) {
            buffer[(0) as usize] = (' ' as libc::c_char);
            let mut ptr: *mut libc::c_char =
                (unsafe { strchr_49(buffer.as_mut_ptr(), ((']' as libc::c_char) as i32)) });
            if !(ptr).is_null() {
                (*ptr) = ('\0' as libc::c_char);
            }
            (unsafe { strtrim_50(buffer.as_mut_ptr()) });
            let mut secptr: *mut INIClass_INISection = {
                let __p: *mut INIClass_INISection =
                    Box::leak(Box::new(<INIClass_INISection>::zero_init()));
                INIClass_INISection::construct(
                    __p,
                    libcc2rs::strdup_unsafe((buffer.as_mut_ptr()).cast_const()),
                );
                __p
            };
            if (secptr).is_null() {
                (unsafe { INIClass::Clear(this, std::ptr::null(), std::ptr::null()) });
                return (false);
            }
            'loop_: while !(end_of_file) {
                let mut len: i32 = (unsafe {
                    let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
                    let _len: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                    Read_Line_48(file, _buffer, _len, &mut end_of_file)
                });
                if ((buffer[(0) as usize] as i32) == (('[' as libc::c_char) as i32))
                    && (!((unsafe {
                        strchr_49(buffer.as_mut_ptr(), ((']' as libc::c_char) as i32))
                    })
                    .is_null()))
                {
                    break;
                }
                (unsafe { INIClass::Strip_Comments(buffer.as_mut_ptr()) });
                if (((len) == (0))
                    || ((buffer[(0) as usize] as i32) == ((';' as libc::c_char) as i32)))
                    || ((buffer[(0) as usize] as i32) == (('=' as libc::c_char) as i32))
                {
                    continue 'loop_;
                }
                let mut divider: *mut libc::c_char =
                    (unsafe { strchr_49(buffer.as_mut_ptr(), (('=' as libc::c_char) as i32)) });
                if !(!(divider).is_null()) {
                    continue 'loop_;
                }
                (*divider.postfix_inc()) = ('\0' as libc::c_char);
                (unsafe { strtrim_50(buffer.as_mut_ptr()) });
                if !(libc::strlen((buffer.as_mut_ptr()).cast_const()) != 0) {
                    continue 'loop_;
                }
                (unsafe { strtrim_50(divider) });
                if !(libc::strlen((divider).cast_const()) != 0) {
                    continue 'loop_;
                }
                let mut entryptr: *mut INIClass_INIEntry = {
                    let __p: *mut INIClass_INIEntry =
                        Box::leak(Box::new(<INIClass_INIEntry>::zero_init()));
                    INIClass_INIEntry::construct(
                        __p,
                        libcc2rs::strdup_unsafe((buffer.as_mut_ptr()).cast_const()),
                        libcc2rs::strdup_unsafe((divider).cast_const()),
                    );
                    __p
                };
                if (entryptr).is_null() {
                    {
                        let __p = secptr;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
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
                (unsafe { GenericList::Add_Tail(&raw mut (*secptr).EntryList, entryptr) });
            }
            if (unsafe { GenericList::Is_Empty(&raw const (*secptr).EntryList) }) {
                {
                    let __p = secptr;
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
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
                (unsafe { GenericList::Add_Tail(&raw mut (*this).SectionList, secptr) });
            }
        }
        return (true);
    }
}
impl INIClass {
    pub unsafe fn Save(this: *const Self, pipe: *mut Pipe) -> i32 {
        let mut total: i32 = 0;
        let mut secptr: *mut INIClass_INISection =
            (unsafe { List_INIClass_INISection_::First(&raw const (*this).SectionList) });
        'loop_: while (!(secptr).is_null())
            && (unsafe { Node_INIClass_INISection_::Is_Valid(&raw const (*secptr)) })
        {
            total += (unsafe { (*pipe).Put((c"[".as_ptr() as *const ::libc::c_void), 1) });
            total += (unsafe {
                let _source: *const ::libc::c_void = ((*secptr).Section as *const ::libc::c_void);
                let _slen: i32 = ((libc::strlen(((*secptr).Section).cast_const())) as i32);
                (*pipe).Put(_source, _slen)
            });
            total += (unsafe { (*pipe).Put((c"]".as_ptr() as *const ::libc::c_void), 1) });
            total += (unsafe {
                (*pipe).Put(
                    (c"\r\n".as_ptr() as *const ::libc::c_void),
                    ((libc::strlen(c"\r\n".as_ptr())) as i32),
                )
            });
            let mut entryptr: *mut INIClass_INIEntry =
                (unsafe { List_INIClass_INIEntry_::First(&raw const (*secptr).EntryList) });
            'loop_: while (!(entryptr).is_null())
                && (unsafe { Node_INIClass_INIEntry_::Is_Valid(&raw const (*entryptr)) })
            {
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((*entryptr).Entry as *const ::libc::c_void);
                    let _slen: i32 = ((libc::strlen(((*entryptr).Entry).cast_const())) as i32);
                    (*pipe).Put(_source, _slen)
                });
                total += (unsafe { (*pipe).Put((c"=".as_ptr() as *const ::libc::c_void), 1) });
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((*entryptr).Value as *const ::libc::c_void);
                    let _slen: i32 = ((libc::strlen(((*entryptr).Value).cast_const())) as i32);
                    (*pipe).Put(_source, _slen)
                });
                total += (unsafe {
                    (*pipe).Put(
                        (c"\r\n".as_ptr() as *const ::libc::c_void),
                        ((libc::strlen(c"\r\n".as_ptr())) as i32),
                    )
                });
                entryptr = (unsafe { Node_INIClass_INIEntry_::Next(&raw const (*entryptr)) });
            }
            total += (unsafe {
                (*pipe).Put(
                    (c"\r\n".as_ptr() as *const ::libc::c_void),
                    ((libc::strlen(c"\r\n".as_ptr())) as i32),
                )
            });
            secptr = (unsafe { Node_INIClass_INISection_::Next(&raw const (*secptr)) });
        }
        total += (unsafe { (*pipe).End() });
        return (total);
    }
}
impl INIClass {
    unsafe fn Find_Section(
        this: *const Self,
        mut section: *const libc::c_char,
    ) -> *mut INIClass_INISection {
        if !((section).is_null()) {
            let mut crc: i64 = {
                let mut __tmp_27: CRCEngine = <CRCEngine>::zero_init();
                ((unsafe {
                    let _buffer: *const ::libc::c_void = (section as *const ::libc::c_void);
                    let _length: i32 = ((libc::strlen(section)) as i32);
                    CRCEngine::operator_call_4(
                        &mut (*{
                            CRCEngine::construct(&raw mut __tmp_27, 0);
                            &mut __tmp_27
                        }),
                        _buffer,
                        _length,
                    )
                }) as i64)
            };
            if (unsafe {
                IndexClass_INIClass_INISection_ptr_::Is_Present(
                    &raw const (*this).SectionIndex,
                    (crc as i32),
                )
            }) {
                return (unsafe {
                    IndexClass_INIClass_INISection_ptr_::Fetch_Index(
                        &raw const (*this).SectionIndex,
                        (crc as i32),
                    )
                });
            }
        }
        return std::ptr::null_mut();
    }
}
impl INIClass {
    pub unsafe fn Section_Count(this: *const Self) -> i32 {
        return (unsafe {
            IndexClass_INIClass_INISection_ptr_::Count(&raw const (*this).SectionIndex)
        });
    }
}
impl INIClass {
    pub unsafe fn Entry_Count(this: *const Self, mut section: *const libc::c_char) -> i32 {
        let mut secptr: *mut INIClass_INISection =
            (unsafe { INIClass::Find_Section(this, section) });
        if !((secptr).is_null()) {
            return (unsafe {
                IndexClass_INIClass_INIEntry_ptr_::Count(&raw const (*secptr).EntryIndex)
            });
        }
        return (0);
    }
}
impl INIClass {
    unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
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
}
impl INIClass {
    pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut index: i32,
    ) -> *const libc::c_char {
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
                && (unsafe { Node_INIClass_INIEntry_::Is_Valid(&raw const (*entryptr)) })
            {
                if ((index) == (0)) {
                    return ((*entryptr).Entry).cast_const();
                }
                index.postfix_dec();
                entryptr = (unsafe { Node_INIClass_INIEntry_::Next(&raw const (*entryptr)) });
            }
        }
        return std::ptr::null();
    }
}
impl INIClass {
    pub unsafe fn Put_UUBlock(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut block: *const ::libc::c_void,
        mut len: i32,
    ) -> bool {
        if (((section).is_null()) || ((block).is_null())) || ((len) < (1)) {
            return (false);
        }
        (unsafe { INIClass::Clear(this, section, std::ptr::null()) });
        object_unsafe!(straw, BufferStraw::construct_2(block, len));
        object_unsafe!(bstraw, Base64Straw(Base64Straw_CodeControl_ENCODE));
        (unsafe { Straw::Get_From_4(&raw mut bstraw, &mut straw) });
        let mut counter: i32 = 1;
        'loop_: while true {
            let mut buffer: [libc::c_char; 71] = [(0 as libc::c_char); 71];
            let mut sbuffer: [libc::c_char; 32] = [(0 as libc::c_char); 32];
            let mut length: i32 = (unsafe {
                let _source: *mut ::libc::c_void = (buffer.as_mut_ptr() as *mut ::libc::c_void);
                let _slen: i32 = (((::std::mem::size_of::<[libc::c_char; 71]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                bstraw.Get(_source, _slen)
            });
            buffer[(length) as usize] = ('\0' as libc::c_char);
            if ((length) == (0)) {
                break;
            }
            (unsafe {
                sprintf_51(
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
}
impl INIClass {
    pub unsafe fn Get_UUBlock(
        this: *const Self,
        mut section: *const libc::c_char,
        mut block: *mut ::libc::c_void,
        mut len: i32,
    ) -> i32 {
        if (section).is_null() {
            return (0);
        }
        object_unsafe!(b64pipe, Base64Pipe(Base64Pipe_CodeControl_DECODE));
        object_unsafe!(bpipe, BufferPipe::construct_2(block, len));
        (unsafe { b64pipe.Put_To_5((&mut bpipe as *mut BufferPipe)) });
        let mut total: i32 = 0;
        let mut counter: i32 = (unsafe { INIClass::Entry_Count(this, section) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (counter)) {
                'for_body: {
                    let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                    let mut length: i32 = (unsafe {
                        let _section: *const libc::c_char = section;
                        let _entry: *const libc::c_char =
                            (unsafe { INIClass::Get_Entry(this, section, index) });
                        let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                        INIClass::Get_String(this, _section, _entry, c"=".as_ptr(), _buffer, _size)
                    });
                    let mut outcount: i32 = (unsafe {
                        b64pipe.Put((buffer.as_mut_ptr() as *const ::libc::c_void), length)
                    });
                    total += outcount;
                }
                index.postfix_inc();
            }
        }
        total += (unsafe { b64pipe.End() });
        return (total);
    }
}
impl INIClass {
    pub unsafe fn Put_TextBlock(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut text: *const libc::c_char,
    ) -> bool {
        if (section).is_null() {
            return (false);
        }
        (unsafe { INIClass::Clear(this, section, std::ptr::null()) });
        let mut index: i32 = 1;
        'loop_: while (!((text).is_null())) && (!(((*text) as i64).is_null())) {
            let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe { strncpy_52(buffer.as_mut_ptr(), text, 75_usize) });
            buffer[(75) as usize] = ('\0' as libc::c_char);
            let mut b: [libc::c_char; 32] = [(0 as libc::c_char); 32];
            (unsafe { sprintf_51(b.as_mut_ptr(), c"%d".as_ptr(), Box::new([(index).into()])) });
            let mut count: i32 = ((libc::strlen((buffer.as_mut_ptr()).cast_const())) as i32);
            if ((count) > (0)) {
                if ((count) >= (75)) {
                    'loop_: while (count != 0) {
                        let mut c: libc::c_char = buffer[(count) as usize];
                        if ((unsafe { isspace_53((c as i32)) }) != 0) {
                            break;
                        }
                        count.postfix_dec();
                    }
                    if ((count) == (0)) {
                        break;
                    } else {
                        buffer[(count) as usize] = ('\0' as libc::c_char);
                    }
                }
                (unsafe { strtrim_50(buffer.as_mut_ptr()) });
                (unsafe {
                    INIClass::Put_String(
                        this,
                        section,
                        (b.as_mut_ptr()).cast_const(),
                        (buffer.as_mut_ptr()).cast_const(),
                    )
                });
                index.postfix_inc();
                text = ((text as *mut libc::c_char).offset((count) as isize)).cast_const();
            } else {
                break;
            }
        }
        return (true);
    }
}
impl INIClass {
    pub unsafe fn Get_TextBlock(
        this: *const Self,
        mut section: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut len: i32,
    ) -> i32 {
        if ((len) <= (0)) {
            return (0);
        }
        (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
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
                        (*buffer.postfix_inc()) = (' ' as libc::c_char);
                        len.postfix_dec();
                        total.postfix_inc();
                    }
                    (unsafe {
                        let _section: *const libc::c_char = section;
                        let _entry: *const libc::c_char =
                            (unsafe { INIClass::Get_Entry(this, section, index) });
                        INIClass::Get_String(this, _section, _entry, c"".as_ptr(), buffer, len)
                    });
                    let mut partial: i32 = ((libc::strlen((buffer).cast_const())) as i32);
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
}
impl INIClass {
    pub unsafe fn Put_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut number: i32,
        mut format: i32,
    ) -> bool {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        'switch: {
            match { format } {
                __v if __v == 1 => {
                    (unsafe {
                        sprintf_51(
                            buffer.as_mut_ptr(),
                            c"%Xh".as_ptr(),
                            Box::new([(number).into()]),
                        )
                    });
                    break 'switch;
                }
                __v if __v == 2 => {
                    (unsafe {
                        sprintf_51(
                            buffer.as_mut_ptr(),
                            c"$%X".as_ptr(),
                            Box::new([(number).into()]),
                        )
                    });
                    break 'switch;
                }
                _ => {
                    (unsafe {
                        sprintf_51(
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
}
impl INIClass {
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *mut INIClass_INIEntry =
            (unsafe { INIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            if (((*(*entryptr).Value) as i32) == (('$' as libc::c_char) as i32)) {
                (unsafe {
                    sscanf_54(
                        ((*entryptr).Value).cast_const(),
                        c"$%x".as_ptr(),
                        Box::new([(&mut defvalue as *mut i32).into()]),
                    )
                });
            } else {
                if ((unsafe {
                    tolower_55(
                        ((*(*entryptr).Value.offset(
                            ((libc::strlen(((*entryptr).Value).cast_const())).wrapping_sub(1_usize))
                                as isize,
                        )) as i32),
                    )
                }) == (('h' as libc::c_char) as i32))
                {
                    (unsafe {
                        sscanf_54(
                            ((*entryptr).Value).cast_const(),
                            c"%xh".as_ptr(),
                            Box::new([(&mut defvalue as *mut i32).into()]),
                        )
                    });
                } else {
                    defvalue = (unsafe { atoi_56(((*entryptr).Value).cast_const()) });
                }
            }
        }
        return (defvalue);
    }
}
impl INIClass {
    pub unsafe fn Put_Hex(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut number: i32,
    ) -> bool {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        (unsafe {
            sprintf_51(
                buffer.as_mut_ptr(),
                c"%X".as_ptr(),
                Box::new([(number).into()]),
            )
        });
        return (unsafe {
            INIClass::Put_String(this, section, entry, (buffer.as_mut_ptr()).cast_const())
        });
    }
}
impl INIClass {
    pub unsafe fn Get_Hex(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *mut INIClass_INIEntry =
            (unsafe { INIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            (unsafe {
                sscanf_54(
                    ((*entryptr).Value).cast_const(),
                    c"%x".as_ptr(),
                    Box::new([(&mut defvalue as *mut i32).into()]),
                )
            });
        }
        return (defvalue);
    }
}
impl INIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut string: *const libc::c_char,
    ) -> bool {
        if ((section).is_null()) || ((entry).is_null()) {
            return (false);
        }
        let mut secptr: *mut INIClass_INISection =
            (unsafe { INIClass::Find_Section((this).cast_const(), section) });
        if (secptr).is_null() {
            secptr = {
                let __p: *mut INIClass_INISection =
                    Box::leak(Box::new(<INIClass_INISection>::zero_init()));
                INIClass_INISection::construct(__p, libcc2rs::strdup_unsafe(section));
                __p
            };
            if (secptr).is_null() {
                return (false);
            }
            (unsafe { GenericList::Add_Tail(&raw mut (*this).SectionList, secptr) });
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
                let __p = entryptr;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        if (!((string).is_null())) && ((libc::strlen(string)) > (0_usize)) {
            entryptr = {
                let __p: *mut INIClass_INIEntry =
                    Box::leak(Box::new(<INIClass_INIEntry>::zero_init()));
                INIClass_INIEntry::construct(
                    __p,
                    libcc2rs::strdup_unsafe(entry),
                    libcc2rs::strdup_unsafe(string),
                );
                __p
            };
            if (entryptr).is_null() {
                return (false);
            }
            (unsafe { GenericList::Add_Tail(&raw mut (*secptr).EntryList, entryptr) });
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
}
impl INIClass {
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            if (!((buffer).is_null())) && ((size) > (0)) {
                (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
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
            (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
            return (0);
        } else if (((buffer).cast_const()) == (defvalue)) {
            return ((libc::strlen((buffer).cast_const())) as i32);
        } else {
            (unsafe { strncpy_52(buffer, defvalue, (size as usize)) });
            (*buffer.offset(((size) - (1)) as isize)) = ('\0' as libc::c_char);
            (unsafe { strtrim_50(buffer) });
            return ((libc::strlen((buffer).cast_const())) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl INIClass {
    pub unsafe fn Put_Bool(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: bool,
    ) -> bool {
        if value {
            return (unsafe { INIClass::Put_String(this, section, entry, c"yes".as_ptr()) });
        } else {
            return (unsafe { INIClass::Put_String(this, section, entry, c"no".as_ptr()) });
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl INIClass {
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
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
                    __v if __v == (('Y' as libc::c_char) as i32)
                        || __v == (('T' as libc::c_char) as i32)
                        || __v == (('1' as libc::c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as libc::c_char) as i32)
                        || __v == (('F' as libc::c_char) as i32)
                        || __v == (('0' as libc::c_char) as i32) =>
                    {
                        return (false);
                    }
                    _ => {}
                }
            };
        }
        return (defvalue);
    }
}
impl INIClass_INISection {
    pub unsafe fn Find_Entry(
        this: *const Self,
        mut entry: *const libc::c_char,
    ) -> *mut INIClass_INIEntry {
        if !((entry).is_null()) {
            let mut crc: i32 = {
                let mut __tmp_29: CRCEngine = <CRCEngine>::zero_init();
                (unsafe {
                    let _buffer: *const ::libc::c_void = (entry as *const ::libc::c_void);
                    let _length: i32 = ((libc::strlen(entry)) as i32);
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
impl INIClass {
    pub unsafe fn Put_PKey(this: *mut Self, key: *const PKey) -> bool {
        let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        let mut len: i32 = (unsafe {
            PKey::Encode_Modulus(
                &raw const (*key),
                (buffer.as_mut_ptr() as *mut ::libc::c_void),
            )
        });
        (unsafe {
            INIClass::Put_UUBlock(
                this,
                c"PublicKey".as_ptr(),
                (buffer.as_mut_ptr() as *const ::libc::c_void),
                len,
            )
        });
        len = (unsafe {
            PKey::Encode_Exponent(
                &raw const (*key),
                (buffer.as_mut_ptr() as *mut ::libc::c_void),
            )
        });
        (unsafe {
            INIClass::Put_UUBlock(
                this,
                c"PrivateKey".as_ptr(),
                (buffer.as_mut_ptr() as *const ::libc::c_void),
                len,
            )
        });
        return (true);
    }
}
impl INIClass {
    pub unsafe fn Get_PKey(this: *const Self, mut fast: bool) -> PKey {
        object_unsafe!(key, PKey);
        let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        if fast {
            let mut exp: Int_64_ = {
                let mut __v: Int_64_ = <Int_64_>::zero_init();
                Int_64_::construct_1(&raw mut __v, ((unsafe { PKey::Fast_Exponent() }) as u64));
                __v
            };
            (unsafe { Int_64_::DEREncode(&raw const exp, (buffer.as_mut_ptr() as *mut u8)) });
            (unsafe {
                PKey::Decode_Exponent(&raw mut key, (buffer.as_mut_ptr() as *mut ::libc::c_void))
            });
        } else {
            (unsafe {
                let _block: *mut ::libc::c_void = (buffer.as_mut_ptr() as *mut ::libc::c_void);
                let _len: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
                INIClass::Get_UUBlock(this, c"PrivateKey".as_ptr(), _block, _len)
            });
            (unsafe {
                PKey::Decode_Exponent(&raw mut key, (buffer.as_mut_ptr() as *mut ::libc::c_void))
            });
        }
        (unsafe {
            let _block: *mut ::libc::c_void = (buffer.as_mut_ptr() as *mut ::libc::c_void);
            let _len: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
            INIClass::Get_UUBlock(this, c"PublicKey".as_ptr(), _block, _len)
        });
        (unsafe {
            PKey::Decode_Modulus(&raw mut key, (buffer.as_mut_ptr() as *mut ::libc::c_void))
        });
        return (key);
    }
}
impl INIClass {
    pub unsafe fn Get_Fixed(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        defvalue: *mut fixed,
    ) {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        object_unsafe!(retval, fixed, defvalue);
        if ((unsafe {
            let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            INIClass::Get_String(this, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                fixed::construct_4(&raw mut _arg0, (buffer.as_mut_ptr()).cast_const());
                assign_unsafe!(retval = _arg0)
            });
        }
        ConstructFromUnsafe::construct_from(__return, &(retval));
        return;
    }
}
impl INIClass {
    pub unsafe fn Put_Fixed(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        value: *mut fixed,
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
}
impl INIClass {
    unsafe fn Strip_Comments(mut buffer: *mut libc::c_char) {
        if !((buffer).is_null()) {
            let mut comment: *mut libc::c_char =
                (unsafe { strchr_49(buffer, ((';' as libc::c_char) as i32)) });
            if !(comment).is_null() {
                (*comment) = ('\0' as libc::c_char);
                (unsafe { strtrim_50(buffer) });
            }
        }
    }
}
pub unsafe fn strtrimcpp_57(mut buffer: *mut libc::c_char) {
    if !(buffer).is_null() {
        let mut source: *mut libc::c_char = buffer;
        'loop_: while ((unsafe { isspace_53(((*source) as i32)) }) != 0) {
            source.postfix_inc();
        }
        if ((source) != (buffer)) {
            (unsafe { strcpy_58(buffer, (source).cast_const()) });
        }
        {
            let mut index: i32 =
                (((libc::strlen((buffer).cast_const())).wrapping_sub(1_usize)) as i32);
            'loop_: while ((index) >= (0)) {
                'for_body: {
                    if ((unsafe { isspace_53(((*buffer.offset((index) as isize)) as i32)) }) != 0) {
                        (*buffer.offset((index) as isize)) = ('\0' as libc::c_char);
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
    mut buffer: *mut libc::c_char,
    mut len: i32,
    eof: *mut bool,
) -> i32 {
    if ((len) == (0)) || ((buffer).is_null()) {
        return (0);
    }
    let mut count: i32 = 0;
    'loop_: while true {
        let mut c: libc::c_char = (0 as libc::c_char);
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut c as *mut libc::c_char) as *mut ::libc::c_void);
            let _slen: i32 = (::std::mem::size_of::<libc::c_char>() as i32);
            (*file).Get(_buffer, _slen)
        }) as usize)
            != (::std::mem::size_of::<libc::c_char>()))
        {
            (*eof) = true;
            (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
            break;
        }
        if ((c as i32) == (('\n' as libc::c_char) as i32)) {
            break;
        }
        if ((c as i32) != (('\r' as libc::c_char) as i32)) && (((count) + (1)) < (len)) {
            (*buffer.offset((count.postfix_inc()) as isize)) = c;
        };
    }
    (*buffer.offset((count) as isize)) = ('\0' as libc::c_char);
    (unsafe { strtrimcpp_57(buffer) });
    return ((libc::strlen((buffer).cast_const())) as i32);
}
impl DestructibleUnsafe for Straw {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Straw = (*this).ChainTo;
                (*(*this).ChainFrom).Get_From_3(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Straw {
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
}
impl Straw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}
impl DestructibleUnsafe for Pipe {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Pipe = (*this).ChainTo;
                (*(*this).ChainFrom).Put_To_5(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Pipe {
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
}
impl Pipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Put(source, length) });
        }
        return (length);
    }
}
impl Pipe {
    unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
    }
}
pub static mut _pad_61: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"=".as_ptr() });
pub static mut _encoder_62: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        c"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_ptr()
    });
pub static mut _decoder_63: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
});
pub static mut PacketChars_64: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_65 {
    pub C3: u8,
    pub C2: u8,
    pub C1: u8,
    pub pad: u8,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
    mut source: *const ::libc::c_void,
    mut slen: i32,
    mut dest: *mut ::libc::c_void,
    mut dlen: i32,
) -> i32 {
    if ((((source).is_null()) || ((slen) == (0))) || ((dest).is_null())) || ((dlen) == (0)) {
        return (0);
    }
    let mut total: i32 = 0;
    let mut sptr: *const u8 = (source as *const u8);
    let mut dptr: *mut u8 = (dest as *mut u8);
    'loop_: while ((slen) > (0))
        && ((dlen) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_64)))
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
        (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_62))
            .offset((((packet.Raw) >> (18)) & (63_u32)) as isize))
            as u8);
        (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_62))
            .offset((((packet.Raw) >> (12)) & (63_u32)) as isize))
            as u8);
        if ((pad) < (2)) {
            (*dptr.postfix_inc()) =
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_62))
                    .offset((((packet.Raw) >> (6)) & (63_u32)) as isize)) as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _pad_61))
                .offset((0) as isize)) as u8);
        }
        if ((pad) < (1)) {
            (*dptr.postfix_inc()) =
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_62))
                    .offset(((packet.Raw) & (63_u32)) as isize)) as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _pad_61))
                .offset((0) as isize)) as u8);
        }
        dlen -= (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_64));
        total += (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_64));
    }
    if ((dlen) > (0)) {
        (*dptr) = (('\0' as libc::c_char) as u8);
    }
    return (total);
}
pub unsafe fn Base64_Decode_60(
    mut source: *const ::libc::c_void,
    mut slen: i32,
    mut dest: *mut ::libc::c_void,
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
        'loop_: while ((pcount) < (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_64)))
            && ((slen) > (0))
        {
            let mut c: u8 = (*sptr.postfix_inc());
            slen.postfix_dec();
            let mut code: u8 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _decoder_63))[(c) as usize];
            if ((code as i32) == (254)) {
                continue 'loop_;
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
impl Int_64_ {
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
        object_unsafe!(result, Int_64_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Error_9)) = (unsafe {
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
impl DefaultConstructibleUnsafe for Int_64_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).reg).write([0_u32; 64]);
        (unsafe { XMP_Init_13((&mut (*this).reg[(0) as usize] as *mut u32), 0_u32, 64) });
    }
}
impl PKey {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut exponent: *const ::libc::c_void,
        mut modulus: *const ::libc::c_void,
    ) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Modulus);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Exponent);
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
}
pub type anon_69 = u32;
pub const anon_69_SIGNIFICANT_BITS: anon_69 = 15;
pub type anon_70 = u32;
pub const anon_70_MULT_CONSTANT: anon_70 = 1103515245;
pub const anon_70_ADD_CONSTANT: anon_70 = 12345;
pub const anon_70_THROW_AWAY_BITS: anon_70 = 10;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(i32, to_i32, mut_ptr)]
pub struct RandomClass {
    pub Seed: u64,
}
impl RandomClass {
    pub unsafe fn to_i32(this: *mut Self) -> i32 {
        return (unsafe { RandomClass::operator_call_3(this) });
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct RandomStraw {
    SeedBits: i32,
    Current: i32,
    Random: [RandomClass; 32],
}
impl RandomStraw {}
impl PKey {}
impl PKey {
    pub unsafe fn Encode_Modulus(this: *const Self, mut buffer: *mut ::libc::c_void) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        return (unsafe { Int_64_::DEREncode(&raw const (*this).Modulus, (buffer as *mut u8)) });
    }
}
impl PKey {
    pub unsafe fn Encode_Exponent(this: *const Self, mut buffer: *mut ::libc::c_void) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        return (unsafe { Int_64_::DEREncode(&raw const (*this).Exponent, (buffer as *mut u8)) });
    }
}
impl PKey {
    pub unsafe fn Decode_Modulus(this: *mut Self, mut buffer: *mut ::libc::c_void) {
        (unsafe { Int_64_::DERDecode(&raw mut (*this).Modulus, (buffer as *mut u8).cast_const()) });
        (*this).BitPrecision = ((unsafe { Int_64_::BitCount(&raw const (*this).Modulus) }) - (1));
    }
}
impl PKey {
    pub unsafe fn Decode_Exponent(this: *mut Self, mut buffer: *mut ::libc::c_void) {
        (unsafe {
            Int_64_::DERDecode(&raw mut (*this).Exponent, (buffer as *mut u8).cast_const())
        });
    }
}
impl PKey {
    pub unsafe fn Generate(
        random: *mut Straw,
        mut bits: i32,
        fastkey: *mut PKey,
        slowkey: *mut PKey,
    ) {
        (*fastkey);
        (*slowkey);
    }
}
impl PKey {
    pub unsafe fn Encrypt(
        this: *const Self,
        mut source: *const ::libc::c_void,
        mut slen: i32,
        mut dest: *mut ::libc::c_void,
    ) -> i32 {
        let mut total: i32 = 0;
        'loop_: while ((slen) >= (unsafe { PKey::Plain_Block_Size(this) })) {
            let mut temp: Int_64_ = {
                let mut __v: Int_64_ = <Int_64_>::zero_init();
                Int_64_::construct_1(&raw mut __v, 0_u64);
                __v
            };
            {
                let mut __tmp_0 = { ((&mut temp as *mut Int_64_) as *mut ::libc::c_void) };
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
                let mut __tmp_2 = { ((&mut temp as *mut Int_64_) as *const ::libc::c_void) };
                let mut __tmp_3 = { ((unsafe { PKey::Crypt_Block_Size(this) }) as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_2, dest, __tmp_3)
                }
                dest
            };
            slen -= (unsafe { PKey::Plain_Block_Size(this) });
            source = ((source as *mut libc::c_char)
                .offset((unsafe { PKey::Plain_Block_Size(this) }) as isize)
                as *const ::libc::c_void);
            dest = ((dest as *mut libc::c_char)
                .offset((unsafe { PKey::Crypt_Block_Size(this) }) as isize)
                as *mut ::libc::c_void);
            total += (unsafe { PKey::Crypt_Block_Size(this) });
        }
        return (total);
    }
}
impl PKey {
    pub unsafe fn Decrypt(
        this: *const Self,
        mut source: *const ::libc::c_void,
        mut slen: i32,
        mut dest: *mut ::libc::c_void,
    ) -> i32 {
        let mut total: i32 = 0;
        object_unsafe!(temp, Int_64_);
        'loop_: while ((slen) >= (unsafe { PKey::Crypt_Block_Size(this) })) {
            temp = {
                let mut __v: Int_64_ = <Int_64_>::zero_init();
                Int_64_::construct_1(&raw mut __v, 0_u64);
                __v
            };
            {
                let mut __tmp_4 = { ((&mut temp as *mut Int_64_) as *mut ::libc::c_void) };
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
                let mut __tmp_6 = { ((&mut temp as *mut Int_64_) as *const ::libc::c_void) };
                let mut __tmp_7 = { ((unsafe { PKey::Plain_Block_Size(this) }) as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_6, dest, __tmp_7)
                }
                dest
            };
            slen -= (unsafe { PKey::Crypt_Block_Size(this) });
            source = ((source as *mut libc::c_char)
                .offset((unsafe { PKey::Crypt_Block_Size(this) }) as isize)
                as *const ::libc::c_void);
            dest = ((dest as *mut libc::c_char)
                .offset((unsafe { PKey::Plain_Block_Size(this) }) as isize)
                as *mut ::libc::c_void);
            total += (unsafe { PKey::Plain_Block_Size(this) });
        }
        return (total);
    }
}
impl DefaultConstructibleUnsafe for RandomStraw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SeedBits).write(0);
        (&raw mut (*this).Current).write(0);
        (&raw mut (*this).Random).write(std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: RandomClass = <RandomClass>::zero_init();
            RandomClass::construct(&raw mut __v, 0_u32);
            __v
        }));
        (unsafe { RandomStraw::Reset(this) });
    }
}
pub type anon_71 = u32;
pub const anon_71_SA: anon_71 = 1732584193;
pub const anon_71_SB: anon_71 = 4023233417;
pub const anon_71_SC: anon_71 = 2562383102;
pub const anon_71_SD: anon_71 = 271733878;
pub const anon_71_SE: anon_71 = 3285377520;
pub const anon_71_K1: anon_71 = 1518500249;
pub const anon_71_K2: anon_71 = 1859775393;
pub const anon_71_K3: anon_71 = 2400959708;
pub const anon_71_K4: anon_71 = 3395469782;
pub const anon_71_SRC_BLOCK_SIZE: anon_71 = 64;
pub const anon_71_PROC_BLOCK_SIZE: anon_71 = 320;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SHAEngine {
    IsCached: bool,
    FinalResult: SHAEngine_SHADigest,
    Acc: SHAEngine_SHADigest,
    Length: i32,
    PartialCount: i32,
    Partial: [libc::c_char; 64],
}
impl SHAEngine {
    pub unsafe fn Init(this: *mut Self) {
        {
            let __p: *mut SHAEngine = Box::leak(Box::new(<SHAEngine>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
    }
    pub unsafe fn Digest_Size() -> i32 {
        return ((::std::mem::size_of::<SHAEngine_SHADigest>()) as i32);
    }
    unsafe fn Get_Constant(this: *const Self, mut index: i32) -> i32 {
        if ((index) < (20)) {
            return (anon_71_K1 as i32);
        }
        if ((index) < (40)) {
            return (anon_71_K2 as i32);
        }
        if ((index) < (60)) {
            return (anon_71_K3 as i32);
        }
        return (anon_71_K4 as i32);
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
}
impl DefaultConstructibleUnsafe for SHAEngine {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCached).write(false);
        (&raw mut (*this).FinalResult).write(<SHAEngine_SHADigest>::default());
        (&raw mut (*this).Acc).write(<SHAEngine_SHADigest>::default());
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).PartialCount).write(0);
        (&raw mut (*this).Partial).write([(0 as libc::c_char); 64]);
        (*this).Acc.Long[(0) as usize] = (anon_71_SA as u32);
        (*this).Acc.Long[(1) as usize] = (anon_71_SB as u32);
        (*this).Acc.Long[(2) as usize] = (anon_71_SC as u32);
        (*this).Acc.Long[(3) as usize] = (anon_71_SD as u32);
        (*this).Acc.Long[(4) as usize] = (anon_71_SE as u32);
    }
}
impl Default for SHAEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SHAEngine = <SHAEngine>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl DestructibleUnsafe for RandomStraw {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { RandomStraw::Reset(this) });
    }
}
impl RandomStraw {
    pub unsafe fn Reset(this: *mut Self) {
        (*this).SeedBits = 0;
        (*this).Current = 0;
        {
            let mut __tmp_0 = { ((*this).Random.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[RandomClass; 32]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Bits_Needed(this: *const Self) -> i32 {
        let total: i32 =
            (((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)) as i32);
        if (((*this).SeedBits) < (total)) {
            return ((total) - ((*this).SeedBits));
        }
        return (0);
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Bit(this: *mut Self, mut seed: i32) {
        let mut ptr: *mut libc::c_char = ((&mut (*this).Random[(0) as usize] as *mut RandomClass)
            as *mut RandomClass as *mut libc::c_char)
            .offset(
                (((((*this).SeedBits) / (8)) as usize)
                    .wrapping_rem((::std::mem::size_of::<[RandomClass; 32]>() as usize)))
                    as isize,
            );
        let mut frac: libc::c_char = (((1) << (((*this).SeedBits) & ((8) - (1)))) as libc::c_char);
        if (((seed) & (1)) != 0) {
            (*ptr) = (((*ptr) as i32) ^ (frac as i32)) as libc::c_char;
        }
        (*this).SeedBits.postfix_inc();
        if (((*this).SeedBits as usize)
            == ((::std::mem::size_of::<[RandomClass; 32]>() as usize).wrapping_mul(8_usize)))
        {
            (unsafe { RandomStraw::Scramble_Seed(this) });
        }
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Byte(this: *mut Self, mut seed: libc::c_char) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (8)) {
                'for_body: {
                    (unsafe { RandomStraw::Seed_Bit(this, (seed as i32)) });
                    seed = ((seed as i32) >> 1) as libc::c_char;
                }
                index.postfix_inc();
            }
        }
    }
}
impl RandomStraw {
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
}
impl RandomStraw {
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
}
impl RandomStraw {
    unsafe fn Scramble_Seed(this: *mut Self) {
        object_unsafe!(sha, SHAEngine);
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize) < (::std::mem::size_of::<[RandomClass; 32]>())) {
                'for_body: {
                    let mut digest: [libc::c_char; 20] = [(0 as libc::c_char); 20];
                    (unsafe {
                        let _data: *const ::libc::c_void = ((&mut (*this).Random[(0) as usize]
                            as *mut RandomClass)
                            as *const ::libc::c_void);
                        let _length: i32 = (::std::mem::size_of::<[RandomClass; 32]>() as i32);
                        SHAEngine::Hash(&raw mut sha, _data, _length)
                    });
                    (unsafe {
                        SHAEngine::Result(
                            &raw const sha,
                            (digest.as_mut_ptr() as *mut ::libc::c_void),
                        )
                    });
                    let mut tocopy: i32 = (if ((::std::mem::size_of::<[libc::c_char; 20]>())
                        < ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize))))
                    {
                        ::std::mem::size_of::<[libc::c_char; 20]>()
                    } else {
                        ((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                            .wrapping_sub((index as usize)))
                    } as i32);
                    {
                        let mut __tmp_1 = {
                            (((&mut (*this).Random[(0) as usize] as *mut RandomClass)
                                as *mut RandomClass
                                as *mut libc::c_char)
                                .offset((index) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_2 = { (digest.as_mut_ptr() as *const ::libc::c_void) };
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
}
impl RandomClass {
    pub unsafe fn construct(this: *mut Self, mut seed: u32) {
        (&raw mut (*this).Seed).write((seed as u64));
    }
}
impl RandomClass {}
impl RandomClass {
    pub unsafe fn operator_call_3(this: *mut Self) -> i32 {
        (*this).Seed = (((*this).Seed).wrapping_mul((anon_70_MULT_CONSTANT as u64)))
            .wrapping_add((anon_70_ADD_CONSTANT as u64));
        return (((((*this).Seed) >> (anon_70_THROW_AWAY_BITS as i32))
            & ((!((!0) << (anon_69_SIGNIFICANT_BITS as i32))) as u64)) as i32);
    }
}
impl RandomClass {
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
impl SHAEngine {
    unsafe fn Process_Partial(this: *mut Self, data: *mut *const ::libc::c_void, length: *mut i32) {
        if ((*length) == (0)) || ((*data).is_null()) {
            return;
        }
        if (((*this).PartialCount) == (0))
            && (((*length) as u32) >= (anon_71_SRC_BLOCK_SIZE as u32))
        {
            return;
        }
        let mut add_count: i32 = (if ((((*length) as i32) as u32)
            < ((anon_71_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32))))
        {
            (((*length) as i32) as u32)
        } else {
            ((anon_71_SRC_BLOCK_SIZE as u32).wrapping_sub(((*this).PartialCount as u32)))
        } as i32);
        {
            let mut __tmp_0 = {
                ((&mut (*this).Partial[((*this).PartialCount) as usize] as *mut libc::c_char)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_1 = { (add_count as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping((*data), __tmp_0, __tmp_1)
            }
            __tmp_0
        };
        (*data) = ((*data).offset((add_count) as isize) as *const ::libc::c_void);
        (*this).PartialCount += add_count;
        (*length) -= add_count;
        if (((*this).PartialCount as u32) == (anon_71_SRC_BLOCK_SIZE as u32)) {
            (unsafe {
                let _source: *const ::libc::c_void = ((&mut (*this).Partial[(0) as usize]
                    as *mut libc::c_char)
                    as *const ::libc::c_void);
                let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                SHAEngine::Process_Block((this).cast_const(), _source, _acc)
            });
            (*this).Length += (anon_71_SRC_BLOCK_SIZE as i32);
            (*this).PartialCount = 0;
        }
    }
}
impl SHAEngine {
    pub unsafe fn Hash(this: *mut Self, mut data: *const ::libc::c_void, mut length: i32) {
        (*this).IsCached = false;
        (unsafe { SHAEngine::Process_Partial(this, &mut data, &mut length) });
        if ((length) == (0)) {
            return;
        }
        let mut blocks: i32 =
            (((length as u32).wrapping_div((anon_71_SRC_BLOCK_SIZE as u32))) as i32);
        let mut source: *const i32 = (data as *const i32);
        {
            let mut bcount: i32 = 0;
            'loop_: while ((bcount) < (blocks)) {
                'for_body: {
                    (unsafe {
                        let _acc: *mut SHAEngine_SHADigest = &mut (*this).Acc;
                        SHAEngine::Process_Block(
                            (this).cast_const(),
                            (source as *const ::libc::c_void),
                            _acc,
                        )
                    });
                    (*this).Length += (anon_71_SRC_BLOCK_SIZE as i32);
                    source = (source).wrapping_add(
                        ((anon_71_SRC_BLOCK_SIZE as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))
                            as usize) as usize,
                    );
                    length -= (anon_71_SRC_BLOCK_SIZE as i32);
                }
                bcount.postfix_inc();
            }
        }
        data = (source as *const ::libc::c_void);
        (unsafe { SHAEngine::Process_Partial(this, &mut data, &mut length) });
    }
}
impl SHAEngine {
    pub unsafe fn Result(this: *const Self, mut result: *mut ::libc::c_void) -> i32 {
        if (*this).IsCached {
            {
                let mut __tmp_2 = {
                    ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const ::libc::c_void)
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
        let mut partial: [libc::c_char; 64] = [(0 as libc::c_char); 64];
        {
            let mut __tmp_3 = { (partial.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_4 = { ((*this).Partial.as_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[libc::c_char; 64]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_4,
                    __tmp_3,
                    ::std::mem::size_of::<[libc::c_char; 64]>(),
                )
            }
            __tmp_3
        };
        partial[(partialcount) as usize] = (-128 as libc::c_char);
        let mut acc: SHAEngine_SHADigest = (*this).Acc;
        if (((anon_71_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) < (9_u32)) {
            if ((((partialcount) + (1)) as u32) < (anon_71_SRC_BLOCK_SIZE as u32)) {
                {
                    let mut __tmp_5 = {
                        ((&mut partial[((partialcount) + (1)) as usize] as *mut libc::c_char)
                            as *mut ::libc::c_void)
                    };
                    let byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..(((anon_71_SRC_BLOCK_SIZE as u32)
                        .wrapping_sub((((partialcount) + (1)) as u32)))
                        as usize)
                    {
                        *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
                    }
                    __tmp_5
                };
            }
            (unsafe {
                SHAEngine::Process_Block(
                    this,
                    ((&mut partial[(0) as usize] as *mut libc::c_char) as *const ::libc::c_void),
                    &mut acc,
                )
            });
            partialcount = 0;
        } else {
            partialcount.postfix_inc();
        }
        {
            let mut __tmp_6 = {
                ((&mut partial[(partialcount) as usize] as *mut libc::c_char)
                    as *mut ::libc::c_void)
            };
            let byte_0 = __tmp_6 as *mut u8;
            for offset in
                0..(((anon_71_SRC_BLOCK_SIZE as u32).wrapping_sub((partialcount as u32))) as usize)
            {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_6
        };
        (*((&mut partial[((anon_71_SRC_BLOCK_SIZE as u32).wrapping_sub(4_u32)) as usize]
            as *mut libc::c_char) as *mut i32)) =
            (((((((((length) * (8)) >> (24)) as i64) & (255_i64))
                | (((((length) * (8)) >> (8)) as i64) & (65280_i64)))
                | (((((length) * (8)) << (8)) as i64) & (16711680_i64)))
                | (((((length) * (8)) << (24)) as i64) & (4278190080_i64))) as i32);
        (unsafe {
            SHAEngine::Process_Block(
                this,
                ((&mut partial[(0) as usize] as *mut libc::c_char) as *const ::libc::c_void),
                &mut acc,
            )
        });
        {
            let mut __tmp_7 = {
                (((&(*this).FinalResult as *const SHAEngine_SHADigest) as *mut libc::c_char)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_8 = { ((&mut acc as *mut SHAEngine_SHADigest) as *const ::libc::c_void) };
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
                    (*this).FinalResult.Long[(index) as usize] =
                        (((((((((*this).FinalResult.Long[(index) as usize]) >> (24)) as i64)
                            & (255_i64))
                            | (((((*this).FinalResult.Long[(index) as usize]) >> (8)) as i64)
                                & (65280_i64)))
                            | (((((*this).FinalResult.Long[(index) as usize]) << (8)) as i64)
                                & (16711680_i64)))
                            | (((((*this).FinalResult.Long[(index) as usize]) << (24)) as i64)
                                & (4278190080_i64))) as i32);
                }
                index.postfix_inc();
            }
        }
        (*(&raw const (*this).IsCached).cast_mut()) = true;
        {
            let mut __tmp_9 =
                { ((&(*this).FinalResult as *const SHAEngine_SHADigest) as *const ::libc::c_void) };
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
}
pub unsafe fn _rotl_72(mut X: i32, mut n: i32) -> i32 {
    return (((((X) << (n)) as u32)
        | ((X as u32)
            >> ((((::std::mem::size_of::<i32>() as usize).wrapping_mul(8_usize)) as usize)
                .wrapping_sub((n as usize))))) as i32);
}
impl SHAEngine {
    unsafe fn Process_Block(
        this: *const Self,
        mut source: *const ::libc::c_void,
        acc: *mut SHAEngine_SHADigest,
    ) {
        let mut block: [i32; 80] = [0_i32; 80];
        let mut data: *const i32 = (source as *const i32);
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index as usize)
            < ((anon_71_SRC_BLOCK_SIZE as usize)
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
        index = (((anon_71_SRC_BLOCK_SIZE as usize)
            .wrapping_div((::std::mem::size_of::<i32>() as usize))) as i32);
        'loop_: while ((index as usize)
            < ((anon_71_PROC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                block[(index) as usize] = (unsafe {
                    _rotl_72(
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
            < ((anon_71_PROC_BLOCK_SIZE as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize))))
        {
            'for_body: {
                let mut temp: i32 = ((((((unsafe { _rotl_73(alt.Long[(0) as usize], 5) })
                    .wrapping_add(
                        ((unsafe {
                            let _X: i32 = (alt.Long[(1) as usize] as i32);
                            let _Y: i32 = (alt.Long[(2) as usize] as i32);
                            let _Z: i32 = (alt.Long[(3) as usize] as i32);
                            SHAEngine::Do_Function(this, index, _X, _Y, _Z)
                        }) as u32),
                    ))
                .wrapping_add(alt.Long[(4) as usize]))
                .wrapping_add((block[(index) as usize] as u32)))
                .wrapping_add(((unsafe { SHAEngine::Get_Constant(this, index) }) as u32)))
                    as i32);
                alt.Long[(4) as usize] = alt.Long[(3) as usize];
                alt.Long[(3) as usize] = alt.Long[(2) as usize];
                alt.Long[(2) as usize] = (unsafe { _rotl_73(alt.Long[(1) as usize], 30) });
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
impl fixed {
    pub unsafe fn construct_5(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        if ((denominator) == (0)) {
            (*this).Data.Raw = 0_u32;
        } else {
            (*this).Data.Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn construct_4(this: *mut Self, mut ascii: *const libc::c_char) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        if (ascii).is_null() {
            (*this).Data.Raw = 0_u32;
            return;
        }
        let mut wholepart: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isspace_53(((*ascii) as i32)) }) != 0) {
            ascii.postfix_inc();
        }
        let mut tptr: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isdigit_74(((*tptr) as i32)) }) != 0) {
            tptr.postfix_inc();
        }
        if (((*tptr) as i32) == (('%' as libc::c_char) as i32)) {
            (*this).Data.Raw = (((((unsafe { atoi_56(ascii) }) as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            (*this).Data.Composite.Whole = {
                (*this).Data.Composite.Fraction = 0_u16;
                (*this).Data.Composite.Fraction
            };
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as libc::c_char) as i32))
            {
                (*this).Data.Composite.Whole = ((unsafe { atoi_56(wholepart) }) as u16);
            }
            let mut fracpart: *const libc::c_char =
                (libc::strchr(ascii, (('.' as libc::c_char) as i32)) as *const libc::c_char);
            if !(fracpart).is_null() {
                fracpart.postfix_inc();
            }
            if !(fracpart).is_null() {
                let mut frac: u32 = ((unsafe { atoi_56(fracpart) }) as u32);
                let mut len: i32 = 0;
                let mut base: u32 = 1_u32;
                let mut fptr: *const libc::c_char = fracpart;
                'loop_: while ((unsafe { isdigit_74(((*fptr) as i32)) }) != 0) {
                    fptr.postfix_inc();
                    len.postfix_inc();
                    base = (base).wrapping_mul((10_u32 as u32));
                }
                (*this).Data.Composite.Fraction = ((((frac as u64).wrapping_mul(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)) as u64),
                ))
                .wrapping_div((base as u64)))
                    as u16);
            }
        }
    }
}
pub static mut _1_2_38: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 1, 2);
        __v
    }
});
pub static mut _1_3_39: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 1, 3);
        __v
    }
});
pub static mut _1_4_40: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 1, 4);
        __v
    }
});
pub static mut _3_4_41: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 3, 4);
        __v
    }
});
pub static mut _2_3_42: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: fixed = <fixed>::zero_init();
        fixed::construct_5(&raw mut __v, 2, 3);
        __v
    }
});
impl fixed {}
impl fixed {}
impl fixed {
    pub unsafe fn To_ASCII(
        this: *const Self,
        mut buffer: *mut libc::c_char,
        mut maxlen: i32,
    ) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        let mut whole: u32 = ((*this).Data.Composite.Whole as u32);
        let mut frac: u32 = (((*this).Data.Composite.Fraction as u32)
            .wrapping_mul((1000_u32 as u32)))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_15)));
        let mut tbuffer: [libc::c_char; 32] = [(0 as libc::c_char); 32];
        if ((frac) == (0_u32)) {
            (unsafe {
                sprintf_51(
                    tbuffer.as_mut_ptr(),
                    c"%u".as_ptr(),
                    Box::new([(whole).into()]),
                )
            });
        } else {
            (unsafe {
                sprintf_51(
                    tbuffer.as_mut_ptr(),
                    c"%u.%02u".as_ptr(),
                    Box::new([(whole).into(), (frac).into()]),
                )
            });
            let mut ptr: *mut libc::c_char = (&mut tbuffer
                [((libc::strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_sub(1_usize))]
                as *mut libc::c_char);
            'loop_: while (((*ptr) as i32) == (('0' as libc::c_char) as i32)) {
                (*ptr) = ('\0' as libc::c_char);
                ptr.postfix_dec();
            }
        }
        if ((maxlen) == (-1_i32)) {
            maxlen = (((libc::strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_add(1_usize))
                as i32);
        }
        (unsafe {
            strncpy_52(
                buffer,
                (tbuffer.as_mut_ptr()).cast_const(),
                (maxlen as usize),
            )
        });
        let mut len: i32 = ((libc::strlen((tbuffer.as_mut_ptr()).cast_const())) as i32);
        if ((len) < ((maxlen) - (1))) {
            return (len);
        }
        return ((maxlen) - (1));
    }
}
impl fixed {
    pub unsafe fn As_ASCII(this: *const Self) -> *const libc::c_char {
        (unsafe {
            let _buffer: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_75)).as_mut_ptr();
            let _maxlen: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
            fixed::To_ASCII(this, _buffer, _maxlen)
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_75)).as_mut_ptr())
            .cast_const();
    }
}
static mut buffer_75: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
impl CRCEngine {
    pub unsafe fn operator_call_3(this: *mut Self, mut datum: libc::c_char) {
        (*this).StagingBuffer.Buffer[((*this).Index.postfix_inc()) as usize] = datum;
        if (((*this).Index as usize) == (::std::mem::size_of::<i32>())) {
            (*this).CRC = (unsafe { CRCEngine::Value((this).cast_const()) });
            (*this).StagingBuffer.Composite = 0;
            (*this).Index = 0;
        }
    }
}
impl CRCEngine {
    pub unsafe fn operator_call_4(
        this: *mut Self,
        mut buffer: *const ::libc::c_void,
        mut length: i32,
    ) -> i32 {
        if (!((buffer).is_null())) && ((length) > (0)) {
            let mut dataptr: *const libc::c_char = (buffer as *const libc::c_char);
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
            dataptr = (longptr as *const libc::c_char);
            'loop_: while (bytes_left != 0) {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
        }
        return (unsafe { CRCEngine::Value((this).cast_const()) });
    }
}
pub static mut Error_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Carry_10: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut Borrow_11: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
impl CopyAssignableUnsafe for Base64Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Base64Pipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Base64Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Base64Straw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Buffer::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("Buffer::copy_constructor is never defined")
    }
}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("Buffer::destroy is never defined")
    }
}
impl CopyAssignableUnsafe for BufferPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for BufferStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for GenericList {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("GenericList::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for IndexClass_INIClass_INIEntry_ptr_ {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("IndexClass_INIClass_INIEntry_ptr_::copy_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for IndexClass_INIClass_INIEntry_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("IndexClass_INIClass_INIEntry_ptr_::default_constructor is never defined")
    }
}
impl CopyConstructibleUnsafe for IndexClass_INIClass_INISection_ptr_ {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("IndexClass_INIClass_INISection_ptr_::copy_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for IndexClass_INIClass_INISection_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("IndexClass_INIClass_INISection_ptr_::default_constructor is never defined")
    }
}
impl CopyAssignableUnsafe for Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Pipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for RandomStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("RandomStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
impl PartiallyOrderedWithUnsafe for Int_64_ {
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(lhs: *const Self, rhs: *const Self) -> bool {
        ((Int_64_::operator_gt(lhs, rhs)) != 0)
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        ((Int_64_::operator_le(lhs, rhs)) != 0)
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        ((Int_64_::operator_ge(lhs, rhs)) != 0)
    }
}
impl PartiallyOrderedWithUnsafe for fixed {
    unsafe fn greater(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) > ((*rvalue).Data.Raw));
    }
    unsafe fn less_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) <= ((*rvalue).Data.Raw));
    }
    unsafe fn greater_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) >= ((*rvalue).Data.Raw));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
}
impl WeaklyEqualityComparableWithUnsafe for fixed {
    unsafe fn equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) == ((*rvalue).Data.Raw));
    }
    unsafe fn not_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) != ((*rvalue).Data.Raw));
    }
}
unsafe impl Pipe for Base64Pipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Put(source, slen) });
        }
        let total: i32 = 0;
        let from: *mut libc::c_char = std::ptr::null_mut();
        let fromsize: i32 = 0_i32;
        let to: *mut libc::c_char = std::ptr::null_mut();
        let tosize: i32 = 0_i32;
        if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
            from = self.PBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[libc::c_char; 3]>() as i32);
            to = self.CBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[libc::c_char; 4]>() as i32);
        } else {
            from = self.CBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[libc::c_char; 4]>() as i32);
            to = self.PBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[libc::c_char; 3]>() as i32);
        }
        if ((self.Counter) > (0)) {
            let len: i32 = if ((slen) < ((fromsize) - (self.Counter))) {
                slen
            } else {
                ((fromsize) - (self.Counter))
            };
            {
                let mut __tmp_0 = {
                    ((&mut (*from.offset((self.Counter) as isize)) as *mut libc::c_char)
                        as *mut ::libc::c_void)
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
                ((source as *mut libc::c_char).offset((len) as isize) as *const ::libc::c_void);
            if ((self.Counter) == (fromsize)) {
                let outcount: i32 = 0_i32;
                if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                    outcount = (unsafe {
                        Base64_Encode_59(
                            (from as *const ::libc::c_void),
                            fromsize,
                            (to as *mut ::libc::c_void),
                            tosize,
                        )
                    });
                } else {
                    outcount = (unsafe {
                        Base64_Decode_60(
                            (from as *const ::libc::c_void),
                            fromsize,
                            (to as *mut ::libc::c_void),
                            tosize,
                        )
                    });
                }
                total += (unsafe { self.Put((to as *const ::libc::c_void), outcount) });
                self.Counter = 0;
            }
        }
        'loop_: while ((slen) >= (fromsize)) {
            let outcount: i32 = 0_i32;
            if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                outcount = (unsafe {
                    Base64_Encode_59(source, fromsize, (to as *mut ::libc::c_void), tosize)
                });
            } else {
                outcount = (unsafe {
                    Base64_Decode_60(source, fromsize, (to as *mut ::libc::c_void), tosize)
                });
            }
            source = ((source as *mut libc::c_char).offset((fromsize) as isize)
                as *const ::libc::c_void);
            total += (unsafe { self.Put((to as *const ::libc::c_void), outcount) });
            slen -= fromsize;
        }
        if ((slen) > (0)) {
            {
                let mut __tmp_2 = { (from as *mut ::libc::c_void) };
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
    unsafe fn Flush(&mut self) -> i32 {
        let len: i32 = 0;
        if (self.Counter != 0) {
            if ((self.Control as i32) == (Base64Pipe_CodeControl_ENCODE as i32)) {
                let chars: i32 = (unsafe {
                    let _source: *const ::libc::c_void =
                        (self.PBuffer.as_mut_ptr() as *const ::libc::c_void);
                    let _slen: i32 = self.Counter;
                    let _dest: *mut ::libc::c_void =
                        (self.CBuffer.as_mut_ptr() as *mut ::libc::c_void);
                    let _dlen: i32 = (::std::mem::size_of::<[libc::c_char; 4]>() as i32);
                    Base64_Encode_59(_source, _slen, _dest, _dlen)
                });
                len += (unsafe {
                    let _source: *const ::libc::c_void =
                        (self.CBuffer.as_mut_ptr() as *const ::libc::c_void);
                    self.Put(_source, chars)
                });
            } else {
                let chars: i32 = (unsafe {
                    let _source: *const ::libc::c_void =
                        (self.CBuffer.as_mut_ptr() as *const ::libc::c_void);
                    let _slen: i32 = self.Counter;
                    let _dest: *mut ::libc::c_void =
                        (self.PBuffer.as_mut_ptr() as *mut ::libc::c_void);
                    let _dlen: i32 = (::std::mem::size_of::<[libc::c_char; 3]>() as i32);
                    Base64_Decode_60(_source, _slen, _dest, _dlen)
                });
                len += (unsafe {
                    let _source: *const ::libc::c_void =
                        (self.PBuffer.as_mut_ptr() as *const ::libc::c_void);
                    self.Put(_source, chars)
                });
            }
            self.Counter = 0;
        }
        len += (unsafe { self.Flush() });
        return (len);
    }
}
unsafe impl Pipe for BufferPipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferPipe::Is_Valid((self as *mut BufferPipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0_i64)) {
                let theoretical_max: i32 =
                    (((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) })
                        - (self.Index as i64)) as i32);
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
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *mut ::libc::c_void)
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
unsafe impl Straw for Base64Straw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        let from: *mut libc::c_char = std::ptr::null_mut();
        let fromsize: i32 = 0_i32;
        let to: *mut libc::c_char = std::ptr::null_mut();
        let tosize: i32 = 0_i32;
        if ((self.Control as i32) == (Base64Straw_CodeControl_ENCODE as i32)) {
            from = self.PBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[libc::c_char; 3]>() as i32);
            to = self.CBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[libc::c_char; 4]>() as i32);
        } else {
            from = self.CBuffer.as_mut_ptr();
            fromsize = (::std::mem::size_of::<[libc::c_char; 4]>() as i32);
            to = self.PBuffer.as_mut_ptr();
            tosize = (::std::mem::size_of::<[libc::c_char; 3]>() as i32);
        }
        'loop_: while ((slen) > (0)) {
            if ((self.Counter) > (0)) {
                let len: i32 = if ((slen) < (self.Counter)) {
                    slen
                } else {
                    self.Counter
                };
                {
                    let mut __tmp_0 = {
                        ((&mut (*to.offset(((tosize) - (self.Counter)) as isize))
                            as *mut libc::c_char) as *const ::libc::c_void)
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
                    ((source as *mut libc::c_char).offset((len) as isize) as *mut ::libc::c_void);
                total += len;
            }
            if ((slen) == (0)) {
                break;
            }
            let incount: i32 = (unsafe { self.Get((from as *mut ::libc::c_void), fromsize) });
            if ((self.Control as i32) == (Base64Straw_CodeControl_ENCODE as i32)) {
                self.Counter = (unsafe {
                    Base64_Encode_59(
                        (from as *const ::libc::c_void),
                        incount,
                        (to as *mut ::libc::c_void),
                        tosize,
                    )
                });
            } else {
                self.Counter = (unsafe {
                    Base64_Decode_60(
                        (from as *const ::libc::c_void),
                        incount,
                        (to as *mut ::libc::c_void),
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
unsafe impl Straw for BufferStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0_i64)) {
                let theoretical_max: i32 =
                    (((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) })
                        - (self.Index as i64)) as i32);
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
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *const ::libc::c_void)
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
unsafe impl Straw for RandomStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Get(source, slen) });
        }
        let total: i32 = 0;
        'loop_: while ((slen) > (0)) {
            (*(source as *mut libc::c_char)) = ((unsafe {
                RandomClass::to_i32(&raw mut self.Random[(self.Current.postfix_inc()) as usize])
            }) as libc::c_char);
            self.Current = (((self.Current as usize).wrapping_rem(
                (((::std::mem::size_of::<[RandomClass; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<RandomClass>() as usize)))
                    as usize),
            )) as i32);
            source = ((source as *mut libc::c_char)
                .offset((::std::mem::size_of::<libc::c_char>()) as isize)
                as *mut ::libc::c_void);
            slen.postfix_dec();
            total.postfix_inc();
        }
        return (total);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_15);
    std::cell::LazyCell::force(&*&raw const _pad_61);
    std::cell::LazyCell::force(&*&raw const _encoder_62);
    std::cell::LazyCell::force(&*&raw const _decoder_63);
    std::cell::LazyCell::force(&*&raw const PacketChars_64);
    std::cell::LazyCell::force(&*&raw const _1_2_38);
    std::cell::LazyCell::force(&*&raw const _1_3_39);
    std::cell::LazyCell::force(&*&raw const _1_4_40);
    std::cell::LazyCell::force(&*&raw const _3_4_41);
    std::cell::LazyCell::force(&*&raw const _2_3_42);
    std::cell::LazyCell::force(&*&raw const Error_9);
    std::cell::LazyCell::force(&*&raw const Carry_10);
    std::cell::LazyCell::force(&*&raw const Borrow_11);
}
