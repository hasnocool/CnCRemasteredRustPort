extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
impl TimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (on != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
}
impl DestructibleUnsafe for TimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TimerClass::construct(this, BaseTimerEnum_BT_SYSTEM, 0);
        }
    }
}
pub unsafe fn Add_Long_To_Pointer_1(
    mut ptr: *const ::libc::c_void,
    mut size: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *const libc::c_char).offset((size) as isize)) as *mut ::libc::c_void);
}
pub static mut StubTick_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 16000 });
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        let mut value: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_2)) += 16;
        return (value);
    }
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        return ((*this).Accumulated);
    }
}
impl TimerClass {
    pub unsafe fn Stop(this: *mut Self) -> i32 {
        let mut time: i32 = (unsafe { TimerClass::Time(this) });
        (*this).Started = 0;
        return (time);
    }
}
impl TimerClass {
    pub unsafe fn Start(this: *mut Self) -> i32 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { TimerClass::Get_Ticks(this) }) + (1));
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
impl TimerClass {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).Started = 0;
        (*this).Accumulated = value;
        if (start != 0) {
            return (unsafe { TimerClass::Start(this) });
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
pub static mut TickCount_0: std::cell::LazyCell<TimerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: TimerClass = <TimerClass>::zero_init();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 1);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0))
        });
        __static
    }
});
pub unsafe fn Mem_Copy_3(
    mut source: *const ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut bytes_to_copy: u32,
) {
    {
        let mut __tmp_0 = { (bytes_to_copy as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
}
pub unsafe fn CNC_MEM_W32_TD_Reset_4() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_2)) = 16000;
    (unsafe {
        TimerClass::Set(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)),
            0,
            1,
        )
    });
}
pub unsafe fn CNC_MEM_W32_TD_SetTick_5(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_2)) = value;
}
pub unsafe fn CNC_MEM_W32_TD_Tick_6() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_2));
}
pub unsafe fn MAX_7(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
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
pub struct MemChain {
    pub Next: *mut MemChain,
    pub Prev: *mut MemChain,
    pub ID: u32,
    pub Time: u16,
    pub Size: u32,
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
pub struct MemPool {
    pub FreeChain: *mut MemChain,
    pub UsedChain: *mut MemChain,
    pub FreeMem: u32,
    pub TotalMem: u32,
    pub pad2: i32,
}
pub unsafe fn Mem_Init_8(mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
    let mut mem: *mut MemChain = std::ptr::null_mut();
    let mut pool: *mut MemPool = std::ptr::null_mut();
    size = (((size as i64) & (4294967280_i64)) as i32);
    if (!(!(buffer).is_null())) || (!(size != 0)) {
        return (0);
    }
    pool = (buffer as *mut MemPool);
    (*pool).FreeMem = ((((size as usize).wrapping_sub((::std::mem::size_of::<MemPool>() as usize)))
        >> (4)) as u32);
    (*pool).UsedChain = std::ptr::null_mut();
    (*pool).TotalMem = (*pool).FreeMem;
    mem = {
        (*pool).FreeChain = ((pool.offset((1) as isize)) as *mut MemChain);
        (*pool).FreeChain
    };
    (*mem).Next = std::ptr::null_mut();
    (*mem).Prev = std::ptr::null_mut();
    (*mem).Size = (*pool).FreeMem;
    (*mem).ID = (-1_i32 as u32);
    (*mem).Time = 0_u16;
    return (1);
}
pub unsafe fn Mem_Alloc_9(
    mut poolptr: *mut ::libc::c_void,
    mut lsize: i32,
    mut id: u32,
) -> *mut ::libc::c_void {
    let mut pool: *mut MemPool = std::ptr::null_mut();
    let mut node: *mut MemChain = std::ptr::null_mut();
    let mut remainder: u32 = 0_u32;
    let mut found: i32 = 0_i32;
    let mut size: u32 = 0_u32;
    if (!(!(poolptr).is_null())) || (!(lsize != 0)) {
        return std::ptr::null_mut();
    }
    pool = (poolptr as *mut MemPool);
    lsize = ((lsize as usize).wrapping_add((::std::mem::size_of::<MemChain>() as usize))) as i32;
    lsize = ((((lsize as i64) + (15_i64)) & (4294967280_i64)) as i32);
    size = (((lsize) >> (4)) as u32);
    if (((*pool).TotalMem) < (size)) {
        return std::ptr::null_mut();
    }
    node = (*pool).FreeChain;
    found = 0;
    'loop_: while (!(found != 0)) && (!(node).is_null()) {
        if (((*node).Size) >= (size)) {
            found = 1;
            break;
        }
        node = (*node).Next;
    }
    if !(found != 0) {
        return std::ptr::null_mut();
    }
    remainder = ((*node).Size).wrapping_sub(size);
    if ((remainder) <= (2_u32)) {
        remainder = 0_u32;
        size = (*node).Size;
    }
    (unsafe { MemNode_Unlink_10(pool, 1, node) });
    if (remainder != 0) {
        (unsafe {
            MemNode_Insert_11(
                pool,
                1,
                ((unsafe {
                    Add_Long_To_Pointer_1((node as *const ::libc::c_void), ((size as i32) << (4)))
                }) as *mut MemChain),
                remainder,
                (-1_i32 as u32),
                0,
            )
        });
    }
    (unsafe { MemNode_Insert_11(pool, 0, node, size, id, 0) });
    (*pool).FreeMem = ((*pool).FreeMem).wrapping_sub(size);
    return ((node.offset((1) as isize)) as *mut ::libc::c_void);
}
pub unsafe fn Mem_Free_12(
    mut poolptr: *mut ::libc::c_void,
    mut buffer: *mut ::libc::c_void,
) -> i32 {
    let mut pool: *mut MemPool = std::ptr::null_mut();
    let mut node: *mut MemChain = std::ptr::null_mut();
    let mut size: u32 = 0_u32;
    if (!(!(buffer).is_null())) || (!(!(poolptr).is_null())) {
        return (0);
    }
    pool = (poolptr as *mut MemPool);
    node = (buffer as *mut MemChain);
    node.postfix_dec();
    size = (*node).Size;
    (unsafe { MemNode_Unlink_10(pool, 0, node) });
    (unsafe { MemNode_Insert_11(pool, 1, node, size, (-1_i32 as u32), 1) });
    (*pool).FreeMem = ((*pool).FreeMem).wrapping_add(size);
    return (1);
}
pub unsafe fn Mem_Reference_13(mut node: *mut ::libc::c_void) {
    let mut nodeptr: *mut MemChain = std::ptr::null_mut();
    if !(!(node).is_null()) {
        return;
    }
    nodeptr = (node as *mut MemChain);
    nodeptr.postfix_dec();
    (*nodeptr).Time = (((unsafe {
        TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)))
    }) >> (4)) as u16);
}
pub unsafe fn Mem_Lock_Block_14(mut node: *mut ::libc::c_void) {
    let mut nodeptr: *mut MemChain = std::ptr::null_mut();
    if !(!(node).is_null()) {
        return;
    }
    nodeptr = (node as *mut MemChain);
    nodeptr.postfix_dec();
    (*nodeptr).Time = 1_u16;
}
pub unsafe fn Mem_In_Use_15(mut node: *mut ::libc::c_void) {
    let mut nodeptr: *mut MemChain = std::ptr::null_mut();
    if !(!(node).is_null()) {
        return;
    }
    nodeptr = (node as *mut MemChain).offset(-((1) as isize));
    (*nodeptr).Time = 0_u16;
}
pub unsafe fn Mem_Find_16(mut poolptr: *mut ::libc::c_void, mut id: u32) -> *mut ::libc::c_void {
    let mut pool: *mut MemPool = std::ptr::null_mut();
    let mut node: *mut MemChain = std::ptr::null_mut();
    if !(!(poolptr).is_null()) {
        return std::ptr::null_mut();
    }
    pool = (poolptr as *mut MemPool);
    if !(!((*pool).UsedChain).is_null()) {
        return std::ptr::null_mut();
    }
    node = (*pool).UsedChain;
    'loop_: while !(node).is_null() {
        if (((*node).ID) == (id)) {
            return ((node.offset((1) as isize)) as *mut ::libc::c_void);
        }
        node = (*node).Next;
    }
    return std::ptr::null_mut();
}
pub unsafe fn Mem_Get_ID_17(mut node: *mut ::libc::c_void) -> u32 {
    let mut nodeptr: *mut MemChain = std::ptr::null_mut();
    if !(!(node).is_null()) {
        return ((0) as u32);
    }
    nodeptr = (node as *mut MemChain).offset(-((1) as isize));
    return ((*nodeptr).ID);
}
pub unsafe fn Mem_Find_Oldest_18(mut poolptr: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut node: *mut MemChain = std::ptr::null_mut();
    let mut oldnode: *mut MemChain = std::ptr::null_mut();
    let mut oldtime: u32 = 0_u32;
    let mut basetime: u32 = 0_u32;
    let mut time: u32 = 0_u32;
    if !(!(poolptr).is_null()) {
        return std::ptr::null_mut();
    }
    oldnode = std::ptr::null_mut();
    oldtime = 0_u32;
    node = (*(poolptr as *mut MemPool)).UsedChain;
    basetime = (((unsafe {
        TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)))
    }) >> (4)) as u32);
    'loop_: while !(node).is_null() {
        if (((*node).Time as i32) > (1)) {
            time = ((*node).Time as u32).wrapping_sub(basetime);
            if ((time) < (oldtime)) || (!(!(oldnode).is_null())) {
                oldtime = time;
                oldnode = node;
            }
        }
        node = (*node).Next;
    }
    if !(oldnode).is_null() {
        oldnode.postfix_inc();
    }
    return ((oldnode) as *mut ::libc::c_void);
}
pub unsafe fn Mem_Free_Oldest_19(mut poolptr: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut node: *mut MemChain = std::ptr::null_mut();
    if !(!(poolptr).is_null()) {
        return std::ptr::null_mut();
    }
    node = ((unsafe { Mem_Find_Oldest_18(poolptr) }) as *mut MemChain);
    if ((unsafe { Mem_Free_12(poolptr, (node as *mut ::libc::c_void)) }) != 0) {
        return ((node) as *mut ::libc::c_void);
    }
    return std::ptr::null_mut();
}
pub unsafe fn Mem_Pool_Size_20(mut poolptr: *mut ::libc::c_void) -> i32 {
    let mut pool: *mut MemPool = std::ptr::null_mut();
    let mut memtotal: i32 = 0_i32;
    if !(!(poolptr).is_null()) {
        return ((Default::default()) as i32);
    }
    pool = (poolptr as *mut MemPool);
    memtotal = (((*pool).TotalMem as i32) << (4));
    memtotal =
        ((memtotal as usize).wrapping_sub((::std::mem::size_of::<MemChain>() as usize))) as i32;
    memtotal = (unsafe { MAX_7(memtotal, (0 as i32)) });
    return (memtotal);
}
pub unsafe fn Mem_Avail_21(mut poolptr: *mut ::libc::c_void) -> i32 {
    let mut pool: *mut MemPool = std::ptr::null_mut();
    let mut memtotal: i32 = 0_i32;
    if !(!(poolptr).is_null()) {
        return ((Default::default()) as i32);
    }
    pool = (poolptr as *mut MemPool);
    memtotal = (((*pool).FreeMem as i32) << (4));
    memtotal =
        ((memtotal as usize).wrapping_sub((::std::mem::size_of::<MemChain>() as usize))) as i32;
    memtotal = (unsafe { MAX_7(memtotal, (0 as i32)) });
    return (memtotal);
}
pub unsafe fn Mem_Largest_Avail_22(mut poolptr: *mut ::libc::c_void) -> i32 {
    let mut node: *mut MemChain = std::ptr::null_mut();
    let mut size: u32 = 0_u32;
    let mut truesize: i32 = 0_i32;
    if !(!(poolptr).is_null()) {
        return ((Default::default()) as i32);
    }
    node = (*(poolptr as *mut MemPool)).FreeChain;
    size = 0_u32;
    'loop_: while !(node).is_null() {
        if (((*node).Size) >= (size)) {
            size = (*node).Size;
        }
        node = (*node).Next;
    }
    truesize = ((size as i32) << (4));
    truesize =
        ((truesize as usize).wrapping_sub((::std::mem::size_of::<MemChain>() as usize))) as i32;
    truesize = (unsafe { MAX_7(truesize, 0) });
    return (truesize);
}
pub unsafe fn Mem_Cleanup_23(mut poolptr: *mut ::libc::c_void) {
    let mut pool: *mut MemPool = std::ptr::null_mut();
    let mut free: *mut MemChain = std::ptr::null_mut();
    let mut cur: *mut MemChain = std::ptr::null_mut();
    let mut size: u32 = 0_u32;
    let mut freesize: u32 = 0_u32;
    if !(!(poolptr).is_null()) {
        return;
    }
    pool = (poolptr as *mut MemPool);
    if ((!((*pool).FreeMem != 0)) || (!(!((*pool).FreeChain).is_null())))
        || (!(!((*pool).UsedChain).is_null()))
    {
        return;
    }
    freesize = (*pool).FreeMem;
    free = (*pool).FreeChain;
    (*pool).FreeChain = std::ptr::null_mut();
    cur = (*pool).UsedChain;
    'loop_: while true {
        'loop_: while ((cur) < (free)) && (!(cur).is_null()) {
            cur = (*cur).Next;
        }
        if !(!(cur).is_null()) {
            break;
        }
        if (((*cur).Time as i32) == (1)) {
            size = (((((cur as *mut libc::c_char) as usize - (free as *mut libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64) as u32);
            size >>= 4;
            freesize = (freesize).wrapping_sub(size);
            (unsafe { MemNode_Insert_11(pool, 1, free, (size as u32), (-1_i32 as u32), 0) });
            free = ((unsafe {
                let _ptr: *const ::libc::c_void = (cur as *const ::libc::c_void);
                let _size: i32 = ((((*cur).Size) << (4)) as i32);
                Add_Long_To_Pointer_1(_ptr, _size)
            }) as *mut MemChain);
            cur = (*cur).Next;
            'loop_: while ((free) == (cur)) {
                free = ((unsafe {
                    let _ptr: *const ::libc::c_void = (cur as *const ::libc::c_void);
                    let _size: i32 = ((((*cur).Size) << (4)) as i32);
                    Add_Long_To_Pointer_1(_ptr, _size)
                }) as *mut MemChain);
                cur = (*cur).Next;
            }
            if !(!(cur).is_null()) {
                break;
            }
        } else {
            size = (((*cur).Size) << (4));
            (unsafe {
                Mem_Copy_3(
                    (cur as *const ::libc::c_void),
                    (free as *mut ::libc::c_void),
                    size,
                )
            });
            cur = free;
            if !((*cur).Next).is_null() {
                (*(*cur).Next).Prev = cur;
            }
            if !((*cur).Prev).is_null() {
                (*(*cur).Prev).Next = cur;
            } else {
                (*pool).UsedChain = cur;
            }
            free =
                ((unsafe { Add_Long_To_Pointer_1((cur as *const ::libc::c_void), (size as i32)) })
                    as *mut MemChain);
        }
    }
    (unsafe { MemNode_Insert_11(pool, 1, free, freesize, (-1_i32 as u32), 0) });
}
pub unsafe fn MemNode_Unlink_10(
    mut pool: *mut MemPool,
    mut freechain: i32,
    mut node: *mut MemChain,
) {
    let mut other: *mut MemChain = std::ptr::null_mut();
    let mut chain: *mut *mut MemChain = std::ptr::null_mut();
    if (!(!(pool).is_null())) || (!(!(node).is_null())) {
        return;
    }
    if (freechain != 0) {
        chain = (&mut (*pool).FreeChain as *mut *mut MemChain);
    } else {
        chain = (&mut (*pool).UsedChain as *mut *mut MemChain);
    }
    if !((*node).Prev).is_null() {
        other = (*node).Prev;
        (*other).Next = (*node).Next;
    } else {
        (*chain) = (*node).Next;
    }
    if !((*node).Next).is_null() {
        other = (*node).Next;
        (*other).Prev = (*node).Prev;
    }
}
pub unsafe fn MemNode_Insert_11(
    mut pool: *mut MemPool,
    mut freechain: i32,
    mut node: *mut MemChain,
    mut size: u32,
    mut id: u32,
    mut merge: i32,
) {
    let mut chain: *mut *mut MemChain = std::ptr::null_mut();
    let mut prev: *mut MemChain = std::ptr::null_mut();
    let mut next: *mut MemChain = std::ptr::null_mut();
    let mut doit: i32 = 1;
    if ((!(!(pool).is_null())) || (!(!(node).is_null()))) || (!(size != 0)) {
        return;
    }
    if (freechain != 0) {
        chain = (&mut (*pool).FreeChain as *mut *mut MemChain);
    } else {
        chain = (&mut (*pool).UsedChain as *mut *mut MemChain);
    }
    if !(!(*chain).is_null()) {
        (*node).Next = std::ptr::null_mut();
        (*node).Prev = std::ptr::null_mut();
        (*node).Size = size;
        (*node).Time = (((unsafe {
            TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)))
        }) >> (4)) as u16);
        (*node).ID = id;
        (*chain) = node;
        return;
    }
    prev = std::ptr::null_mut();
    next = (*chain);
    'loop_: while (!(next).is_null()) && ((next) < (node)) {
        prev = next;
        next = (*next).Next;
    }
    if (merge != 0) {
        if !(prev).is_null() {
            if (((prev as *mut libc::c_char).offset((((*prev).Size as i32) << (4)) as isize))
                == (node as *mut libc::c_char))
            {
                (*prev).Size = ((*prev).Size).wrapping_add(size);
                size = (*prev).Size;
                node = prev;
                prev = (*prev).Prev;
                doit = 0;
            }
        }
        if !(next).is_null() {
            if (((node as *mut libc::c_char).offset(((size as i32) << (4)) as isize))
                == (next as *mut libc::c_char))
            {
                if !(doit != 0) {
                    (*node).Size = ((*node).Size).wrapping_add((*next).Size);
                    (*node).Next = (*next).Next;
                    next = (*next).Next;
                } else {
                    size = (size).wrapping_add((*next).Size);
                    next = (*next).Next;
                }
            }
        }
    }
    if !(prev).is_null() {
        (*prev).Next = node;
    } else {
        (*chain) = node;
    }
    if !(next).is_null() {
        (*next).Prev = node;
    }
    if (doit != 0) {
        (*node).Prev = prev;
        (*node).Next = next;
        (*node).Size = size;
        (*node).Time = (((unsafe {
            TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)))
        }) >> (4)) as u16);
        (*node).ID = id;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubTick_2);
    std::cell::LazyCell::force(&*&raw const TickCount_0);
}
