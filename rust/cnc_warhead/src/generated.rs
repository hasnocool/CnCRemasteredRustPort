use std::ffi::{c_char, c_void};
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_0_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_0_SyncCell<T> {}

unsafe fn __static_init_PRECISION_0() -> PRECISION_0_SyncCell<u32> {
    PRECISION_0_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_0: std::sync::OnceLock<PRECISION_0_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get() -> &'static u32 {
    &PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get_mut() -> &'static mut u32 {
    let cell = PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() });
    &mut (*(cell as *const PRECISION_0_SyncCell<u32> as *mut PRECISION_0_SyncCell<u32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (((value as u16) as u32) << (16));
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (((value as u16) as u32) << (16));
    }
    pub unsafe fn construct_3(this: *mut Self, mut ascii: *const c_char) {
        (&raw mut (*this).Raw).write(0_u32);
        if (ascii).is_null() {
            (*this).Raw = 0_u32;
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
            (*this).Raw = (((((unsafe { cnc_atoi(ascii) }) as u64).wrapping_mul(
                ((*PRECISION_0_get_mut()) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            (*this).Raw = 0_u32;
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as c_char) as i32))
            {
                (*this).Raw = ((((unsafe { cnc_atoi(wholepart) }) as u16) as u32) << (16));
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
                (*this).Raw |= ((((frac as u64).wrapping_mul(
                    ((*PRECISION_0_get_mut()) as u64),
                ))
                .wrapping_div((base as u64))) as u32);
            }
        }
    }
    pub unsafe fn operator_eq_7(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw)
            == ((rvalue as u32)
                .wrapping_mul((*PRECISION_0_get_mut()))));
    }
    pub unsafe fn Raw_Bits(this: *const Self) -> u32 {
        return (*this).Raw;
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
pub unsafe fn warhead_strtok_4(
    mut string: *mut c_char,
    mut delimiters: *const c_char,
) -> *mut c_char {
    if !(string).is_null() {
        (*next_5_get_mut()) = string;
    }
    if !(!(*next_5_get_mut()).is_null()) {
        return std::ptr::null_mut();
    }
    string = (*next_5_get_mut());
    'loop_: while ((*string) != 0)
        && (!(cnc_strchr(delimiters, ((*string) as i32)) as *const c_char).is_null())
    {
        string.postfix_inc();
    }
    if !((*string) != 0) {
        (*next_5_get_mut()) = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    (*next_5_get_mut()) = string;
    'loop_: while ((*(*next_5_get_mut())) != 0)
        && (!(!(cnc_strchr(
            delimiters,
            ((*(*next_5_get_mut())) as i32),
        ) as *const c_char)
            .is_null()))
    {
        (*next_5_get_mut()).postfix_inc();
    }
    if ((*(*next_5_get_mut())) != 0) {
        (*(*next_5_get_mut())) = ('\0' as c_char);
        (*next_5_get_mut()).postfix_inc();
    } else {
        (*next_5_get_mut()) = std::ptr::null_mut();
    }
    return string;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct next_5_SyncCell<T>(T);
impl<T> std::ops::Deref for next_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for next_5_SyncCell<T> {}
unsafe impl<T> Send for next_5_SyncCell<T> {}

unsafe fn __static_init_next_5() -> next_5_SyncCell<*mut c_char> {
    next_5_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static next_5: std::sync::OnceLock<next_5_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn next_5_get() -> &'static *mut c_char {
    &next_5.get_or_init(|| unsafe { __static_init_next_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn next_5_get_mut() -> &'static mut *mut c_char {
    let cell = next_5.get_or_init(|| unsafe { __static_init_next_5() });
    &mut (*(cell as *const next_5_SyncCell<*mut c_char> as *mut next_5_SyncCell<*mut c_char>)).0
}
pub type anon_6 = u32;
pub const anon_6_MAX_WARHEAD_ENTRIES: anon_6 = 16;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass_WarheadIniEntry {
    pub Section: *const c_char,
    pub Name: *const c_char,
    pub Value: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_WarheadIniEntry; 16],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: *const c_char,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(index) as usize].Section, section)) == (0))
                        && ((cnc_strcmp((*this).Entries[(index) as usize].Name, entry)) == (0))
                    {
                        (*this).Entries[(index) as usize].Value = value;
                        return true;
                    }
                }
                index.postfix_inc();
            }
        }
        if (((*this).Count) >= (anon_6_MAX_WARHEAD_ENTRIES as i32)) {
            return false;
        }
        (*this).Entries[((*this).Count) as usize].Section = section;
        (*this).Entries[((*this).Count) as usize].Name = entry;
        (*this).Entries[((*this).Count) as usize].Value = value;
        (*this).Count.postfix_inc();
        return true;
    }
    pub unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> *const CCINIClass_WarheadIniEntry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(index) as usize].Section, section)) == (0)) {
                        if ((entry).is_null())
                            || ((cnc_strcmp((*this).Entries[(index) as usize].Name, entry))
                                == (0))
                        {
                            return (&(*this).Entries[(index) as usize]
                                as *const CCINIClass_WarheadIniEntry);
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        return std::ptr::null();
    }
    pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { CCINIClass::Find_Entry(this, section, std::ptr::null()) })
                .is_null()));
        }
        return (!((unsafe { CCINIClass::Find_Entry(this, section, entry) }).is_null()));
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
        let mut entryptr: *const CCINIClass_WarheadIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            defvalue = (unsafe { CCINIClass::Parse_Int((*entryptr).Value) });
        }
        return (defvalue);
    }
    pub unsafe fn Parse_Hex(mut text: *const c_char, mut count: i32) -> i32 {
        let mut value: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) && ((*text.offset((index) as isize)) != 0) {
                'for_body: {
                    let mut digit: c_char = (*text.offset((index) as isize));
                    let mut number: i32 = 0_i32;
                    if ((digit as i32) >= (('0' as c_char) as i32))
                        && ((digit as i32) <= (('9' as c_char) as i32))
                    {
                        number = ((digit as i32) - (('0' as c_char) as i32));
                    } else if ((digit as i32) >= (('a' as c_char) as i32))
                        && ((digit as i32) <= (('f' as c_char) as i32))
                    {
                        number = (((digit as i32) - (('a' as c_char) as i32)) + (10));
                    } else if ((digit as i32) >= (('A' as c_char) as i32))
                        && ((digit as i32) <= (('F' as c_char) as i32))
                    {
                        number = (((digit as i32) - (('A' as c_char) as i32)) + (10));
                    } else {
                        break 'loop_;
                    }
                    value = (((value) * (16)) + (number));
                }
                index.postfix_inc();
            }
        }
        return (value);
    }
    pub unsafe fn Parse_Int(mut text: *const c_char) -> i32 {
        if (((*text) as i32) == (('$' as c_char) as i32)) {
            return (unsafe { CCINIClass::Parse_Hex(text.offset((1) as isize), 64) });
        }
        let mut length: i32 = ((cnc_strlen(text)) as i32);
        if ((length) > (0))
            && ((((*text.offset(((length) - (1)) as isize)) as i32)
                == (('h' as c_char) as i32))
                || (((*text.offset(((length) - (1)) as isize)) as i32)
                    == (('H' as c_char) as i32)))
        {
            return (unsafe { CCINIClass::Parse_Hex(text, ((length) - (1))) });
        }
        return (unsafe { cnc_atoi(text) });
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
        let mut entryptr: *const CCINIClass_WarheadIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            'switch: {
                match { ((*(*entryptr).Value) as i32) } {
                    __v if __v == (('Y' as c_char) as i32)
                        || __v == (('y' as c_char) as i32)
                        || __v == (('T' as c_char) as i32)
                        || __v == (('t' as c_char) as i32)
                        || __v == (('1' as c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as c_char) as i32)
                        || __v == (('n' as c_char) as i32)
                        || __v == (('F' as c_char) as i32)
                        || __v == (('f' as c_char) as i32)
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
        let mut entryptr: *const CCINIClass_WarheadIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if !(entryptr).is_null() {
            if !((*entryptr).Value).is_null() {
                defvalue = (*entryptr).Value;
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
            let mut first: i32 = 0;
            'loop_: while ((*buffer.offset((first) as isize)) != 0)
                && ((unsafe { cnc_isspace(((*buffer.offset((first) as isize)) as i32)) }) != 0)
            {
                first.postfix_inc();
            }
            if (first != 0) {
                let mut index: i32 = 0;
                'loop_: while ((*buffer.offset(((first) + (index)) as isize)) != 0) {
                    (*buffer.offset((index) as isize)) =
                        (*buffer.offset(((first) + (index)) as isize));
                    index.postfix_inc();
                }
                (*buffer.offset((index) as isize)) = ('\0' as c_char);
            }
            let mut last: i32 = (((cnc_strlen((buffer).cast_const())) as i32) - (1));
            'loop_: while ((last) >= (0))
                && ((unsafe { cnc_isspace(((*buffer.offset((last) as isize)) as i32)) }) != 0)
            {
                (*buffer.offset((last) as isize)) = ('\0' as c_char);
                last.postfix_dec();
            }
            return ((cnc_strlen((buffer).cast_const())) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_8 = u32;
pub const anon_8_WARHEAD_HEAP_CAPACITY: anon_8 = 16;
pub const anon_8_WARHEAD_HEAP_SLOT: anon_8 = 128;
#[repr(C)]
#[derive(Copy, Clone)]
pub union WarheadHeapStorage {
    pub Bytes: [u8; 2048],
    pub Alignment: *mut c_void,
}
impl Default for WarheadHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TFixedIHeapClass {
    Storage: WarheadHeapStorage,
    FreeFlag: [bool; 16],
    ActivePointers: [*mut WarheadTypeClass; 16],
    ActiveCount: i32,
    Size: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn ID(this: *const Self, mut pointer: *const WarheadTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const c_char) as usize
                - ((*this).Storage.Bytes.as_ptr() as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64)
                / ((*this).Size as i64)) as i32);
        }
        return (-1_i32);
    }
    pub unsafe fn Alloc(this: *mut Self) -> *mut WarheadTypeClass {
        if (((*this).ActiveCount) < (anon_8_WARHEAD_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_8_WARHEAD_HEAP_CAPACITY as i32)) {
                    'for_body: {
                        if !((*this).FreeFlag[(scan) as usize]) {
                            index = scan;
                            break 'loop_;
                        }
                    }
                    scan.postfix_inc();
                }
            }
            if ((index) != (-1_i32)) {
                (*this).ActiveCount.postfix_inc();
                (*this).FreeFlag[(index) as usize] = true;
                let mut pointer: *mut WarheadTypeClass = (((*this)
                    .Storage
                    .Bytes
                    .as_mut_ptr()
                    .offset(((index) * ((*this).Size)) as isize))
                    as *mut WarheadTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                {
                    let mut __tmp_0 = { (pointer as *mut c_void) };
                    let mut byte_0 = __tmp_0 as *mut u8;
                    for offset in 0..((*this).Size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_0
                };
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut WarheadTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 =
                (unsafe { TFixedIHeapClass::ID((this).cast_const(), (pointer).cast_const()) });
            if ((index) >= (0)) && ((index) < (anon_8_WARHEAD_HEAP_CAPACITY as i32)) {
                if (*this).FreeFlag[(index) as usize] {
                    let mut oldcount: i32 = (*this).ActiveCount;
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    {
                        let mut slot: i32 = 0;
                        'loop_: while ((slot) < (oldcount)) {
                            'for_body: {
                                if (((*this).ActivePointers[(slot) as usize]) == (pointer)) {
                                    {
                                        let mut shift: i32 = slot;
                                        'loop__2: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body_2: {
                                                (*this).ActivePointers[(shift) as usize] = (*this)
                                                    .ActivePointers
                                                    [((shift) + (1)) as usize];
                                            }
                                            shift.postfix_inc();
                                        }
                                    }
                                    break 'loop_;
                                }
                            }
                            slot.postfix_inc();
                        }
                    }
                }
            }
        }
        return ((false) as i32);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut WarheadTypeClass {
        return (*this).ActivePointers[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Capacity(this: *const Self) -> i32 {
        return (anon_8_WARHEAD_HEAP_CAPACITY as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NoInitClass {}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WarheadTypeClass {
    pub ID: i32,
    pub IniName: *const c_char,
    pub SpreadFactor: i32,
    pub IsWallDestroyer: bool,
    pub IsWoodDestroyer: bool,
    pub IsTiberiumDestroyer: bool,
    pub IsOrganic: bool,
    pub Modifier: [fixed; 5],
    pub ExplosionSet: i32,
    pub InfantryDeath: i32,
}
impl WarheadTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).ID).write(
            (unsafe {
                TFixedIHeapClass::ID(
                    &raw const (*Warheads_9_get_mut()),
                    (this).cast_const(),
                )
            }),
        );
        (&raw mut (*this).IniName).write(name);
        (&raw mut (*this).SpreadFactor).write(1);
        (&raw mut (*this).IsWallDestroyer).write(false);
        (&raw mut (*this).IsWoodDestroyer).write(false);
        (&raw mut (*this).IsTiberiumDestroyer).write(false);
        (&raw mut (*this).IsOrganic).write(false);
        (&raw mut (*this).Modifier).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: fixed = std::mem::zeroed();
            
            __v
        }));
        (&raw mut (*this).ExplosionSet).write(0);
        (&raw mut (*this).InfantryDeath).write(0);
        {
            let mut armor: ArmorType = ArmorType_ARMOR_FIRST;
            'loop_: while ((armor as i32) < (ArmorType_ARMOR_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut _rvalue, 1);
                        (*this).Modifier[(armor) as usize] = _rvalue;
                    });
                }
                armor = (((armor as i32) + (1)) as ArmorType);
            }
        }
    }
pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write(std::ptr::null());
        (&raw mut (*this).SpreadFactor).write(0_i32);
        (&raw mut (*this).IsWallDestroyer).write(false);
        (&raw mut (*this).IsWoodDestroyer).write(false);
        (&raw mut (*this).IsTiberiumDestroyer).write(false);
        (&raw mut (*this).IsOrganic).write(false);
        (&raw mut (*this).Modifier).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: fixed = std::mem::zeroed();
            
            __v
        }));
        (&raw mut (*this).ExplosionSet).write(0_i32);
        (&raw mut (*this).InfantryDeath).write(0_i32);
    }
pub unsafe fn operator_new_4(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName);
    }
pub unsafe fn operator_new_3(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*Warheads_9_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*Warheads_9_get_mut()),
                (pointer as *mut WarheadTypeClass),
            )
        });
    }
pub unsafe fn As_Pointer(mut warhead: WarheadType) -> *mut WarheadTypeClass {
        if ((warhead as i32) != (WarheadType_WARHEAD_NONE as i32)) {
            return (unsafe {
                TFixedIHeapClass::Ptr(
                    &raw const (*Warheads_9_get_mut()),
                    (warhead as i32),
                )
            });
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { WarheadTypeClass::Name((this).cast_const()) }),
                std::ptr::null(),
            )
        }) {
            (*this).SpreadFactor = (unsafe {
                let _section: *const c_char =
                    (unsafe { WarheadTypeClass::Name((this).cast_const()) });
                let _defvalue: i32 = (*this).SpreadFactor;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Spread".as_ptr(), _defvalue)
            });
            (*this).IsWallDestroyer = (unsafe {
                let _section: *const c_char =
                    (unsafe { WarheadTypeClass::Name((this).cast_const()) });
                let _defvalue: bool = (*this).IsWallDestroyer;
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Wall".as_ptr(), _defvalue)
            });
            (*this).IsWoodDestroyer = (unsafe {
                let _section: *const c_char =
                    (unsafe { WarheadTypeClass::Name((this).cast_const()) });
                let _defvalue: bool = (*this).IsWoodDestroyer;
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Wood".as_ptr(), _defvalue)
            });
            (*this).IsTiberiumDestroyer = (unsafe {
                let _section: *const c_char =
                    (unsafe { WarheadTypeClass::Name((this).cast_const()) });
                let _defvalue: bool = (*this).IsTiberiumDestroyer;
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Ore".as_ptr(), _defvalue)
            });
            (*this).ExplosionSet = (unsafe {
                let _section: *const c_char =
                    (unsafe { WarheadTypeClass::Name((this).cast_const()) });
                let _defvalue: i32 = (*this).ExplosionSet;
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    _section,
                    c"Explosion".as_ptr(),
                    _defvalue,
                )
            });
            (*this).InfantryDeath = (unsafe {
                let _section: *const c_char =
                    (unsafe { WarheadTypeClass::Name((this).cast_const()) });
                let _defvalue: i32 = (*this).InfantryDeath;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"InfDeath".as_ptr(), _defvalue)
            });
            let mut buffer: [c_char; 128] = [(0 as c_char); 128];
            if ((unsafe {
                let _buffer: *mut c_char = buffer.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                CCINIClass::Get_String(
                    &raw const (*ini),
                    (unsafe { WarheadTypeClass::Name((this).cast_const()) }),
                    c"Verses".as_ptr(),
                    c"100%%,100%%,100%%,100%%,100%%".as_ptr(),
                    _buffer,
                    _size,
                )
            }) != 0)
            {
                let mut aval: *mut c_char =
                    (unsafe { warhead_strtok_4(buffer.as_mut_ptr(), c",".as_ptr()) });
                {
                    let mut armor: ArmorType = ArmorType_ARMOR_FIRST;
                    'loop_: while ((armor as i32) < (ArmorType_ARMOR_COUNT as i32)) {
                        'for_body: {
                            (unsafe {
                                let mut _rvalue: fixed = std::mem::zeroed();
                                fixed::construct_3(&raw mut _rvalue, (aval).cast_const());
                                (*this).Modifier[(armor) as usize] = _rvalue;
                            });
                            aval =
                                (unsafe { warhead_strtok_4(std::ptr::null_mut(), c",".as_ptr()) });
                        }
                        armor = (((armor as i32) + (1)) as ArmorType);
                    }
                }
            }
            (*this).IsOrganic = (unsafe {
                fixed::operator_eq_7(
                    &raw const (*this).Modifier[(ArmorType_ARMOR_STEEL) as usize],
                    0,
                )
            });
            return (true);
        }
        return (false);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Warheads_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Warheads_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Warheads_9_SyncCell<T> {}
unsafe impl<T> Send for Warheads_9_SyncCell<T> {}

unsafe fn __static_init_Warheads_9() -> Warheads_9_SyncCell<TFixedIHeapClass> {
    Warheads_9_SyncCell(<TFixedIHeapClass as Default>::default())
}
/// The static, initialised exactly once.
pub static Warheads_9: std::sync::OnceLock<Warheads_9_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Warheads_9_get() -> &'static TFixedIHeapClass {
    &Warheads_9.get_or_init(|| unsafe { __static_init_Warheads_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Warheads_9_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = Warheads_9.get_or_init(|| unsafe { __static_init_Warheads_9() });
    &mut (*(cell as *const Warheads_9_SyncCell<TFixedIHeapClass> as *mut Warheads_9_SyncCell<TFixedIHeapClass>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
    let _ = Warheads_9_get();
}

impl Default for TFixedIHeapClass {
    fn default() -> Self {
        Self {
            Storage: WarheadHeapStorage::default(),
            FreeFlag: [false; 16],
            ActivePointers: [std::ptr::null_mut(); 16],
            ActiveCount: 0,
            Size: anon_8_WARHEAD_HEAP_SLOT as i32,
        }
    }
}
