use std::ffi::{c_char, c_void};
#[repr(C, packed)]
#[derive(Copy, Clone, Default)]
pub struct RGBQUAD {
    pub rgbBlue: u8,
    pub rgbGreen: u8,
    pub rgbRed: u8,
    pub rgbReserved: u8,
}
#[repr(C, packed)]
#[derive(Copy, Clone, Default)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}
#[repr(C, packed)]
#[derive(Copy, Clone, Default)]
pub struct BITMAPFILEHEADER {
    pub bfType: u16,
    pub bfSize: u32,
    pub bfReserved1: u16,
    pub bfReserved2: u16,
    pub bfOffBits: u32,
}
#[repr(C, packed)]
#[derive(Copy, Clone, Default)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RECT {
    pub dummy: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PAINTSTRUCT {
    pub hdc: *mut c_void,
    pub fErase: i32,
    pub rcPaint: RECT,
    pub fRestore: i32,
    pub fIncUpdate: i32,
    pub rgbReserved: [u8; 32],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PALETTEENTRY {
    pub peRed: u8,
    pub peGreen: u8,
    pub peBlue: u8,
    pub peFlags: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LOGPALETTE {
    pub palVersion: u16,
    pub palNumEntries: u16,
    pub palPalEntry: [PALETTEENTRY; 1],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Bmp8Read {
    pub count: u32,
    pub requested: u32,
    pub bytes: [u8; 65536],
}
impl Default for Bmp8Read {
    fn default() -> Self {
        unsafe {
            Bmp8Read {
                count: 0_u32,
                requested: 0_u32,
                bytes: [0_u8; 65536],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Bmp8Recorder {
    pub reads: [Bmp8Read; 8],
    pub read_count: i32,
    pub pal_version: u16,
    pub pal_entries: u16,
    pub pal: [PALETTEENTRY; 256],
    pub dib_header: BITMAPINFOHEADER,
    pub dib_valid: i32,
}
impl Default for Bmp8Recorder {
    fn default() -> Self {
        unsafe {
            Bmp8Recorder {
                reads: [<Bmp8Read>::default(); 8],
                read_count: 0_i32,
                pal_version: 0_u16,
                pal_entries: 0_u16,
                pal: [<PALETTEENTRY>::default(); 256],
                dib_header: <BITMAPINFOHEADER>::default(),
                dib_valid: 0_i32,
            }
        }
    }
}
pub unsafe fn bmp8_fopen_2(mut path: *const c_char) -> *mut c_void {
    (*bmp8_recorder_inited_1_get_mut()) = 1;
    return cnc_fopen(path, c"rb".as_ptr());
}
pub unsafe fn CreateFile_3(
    mut name: *const c_char,
    mut _a1: u32,
    mut _a2: u32,
    mut _a3: *mut c_void,
    mut _a4: u32,
    mut _a5: u32,
    mut _a6: *mut c_void,
) -> *mut c_void {
    return ((unsafe { bmp8_fopen_2(name) }) as *mut c_void);
}
pub unsafe fn ReadFile_4(
    mut hFile: *mut c_void,
    mut buffer: *mut c_void,
    mut bytes: u32,
    mut read: *mut u32,
    mut _a4: *mut c_void,
) -> i32 {
    if (((hFile).is_null()) || ((buffer).is_null())) || ((bytes) == (0_u32)) {
        return 0;
    }
    let mut got: usize = cnc_fread(
        buffer,
        1_usize,
        (bytes as usize),
        (hFile as *mut c_void),
    );
    if !(read).is_null() {
        (*read) = (got as u32);
    }
    if ((*bmp8_recorder_inited_1_get_mut()) != 0)
        && (((*bmp8_recorder_0_get_mut()).read_count) < (8))
    {
        let r: *mut Bmp8Read =
            &mut (*bmp8_recorder_0_get_mut()).reads
                [((*bmp8_recorder_0_get_mut())
                    .read_count
                    .postfix_inc()) as usize];
        (*r).requested = bytes;
        (*r).count = (got as u32);
        let mut take: usize = if ((got) < (65536_usize)) {
            got
        } else {
            65536_usize
        };
        {
            let mut __tmp_0 = { ((*r).bytes.as_mut_ptr() as *mut c_void) };
            let mut __tmp_1 = { (buffer).cast_const() };
            if take != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, take)
            }
            __tmp_0
        };
    }
    return 1;
}
pub unsafe fn CloseHandle_5(mut hFile: *mut c_void) -> i32 {
    if (hFile).is_null() {
        return 0;
    }
    cnc_fclose((hFile as *mut c_void));
    return 1;
}
pub unsafe fn DeleteObject_6(mut _a0: *mut c_void) -> i32 {
    return 1;
}
pub unsafe fn GlobalAlloc_7(mut _a0: u32, mut bytes: usize) -> *mut c_void {
    return cnc_malloc(bytes);
}
pub unsafe fn GlobalLock_8(mut h: *mut c_void) -> *mut c_void {
    return h;
}
pub unsafe fn GlobalUnlock_9(mut _a0: *mut c_void) -> i32 {
    return 1;
}
pub unsafe fn GetDC_10(mut _a0: *mut c_void) -> *mut c_void {
    return (1 as *mut c_void);
}
pub unsafe fn ReleaseDC_11(mut _a0: *mut c_void, mut _a1: *mut c_void) -> i32 {
    return 1;
}
pub unsafe fn SelectPalette_12(
    mut _a0: *mut c_void,
    mut _a1: *mut c_void,
    mut _a2: i32,
) -> *mut c_void {
    return (1 as *mut c_void);
}
pub unsafe fn RealizePalette_13(mut _a0: *mut c_void) -> u32 {
    return 1_u32;
}
pub unsafe fn CreatePalette_14(mut log: *mut LOGPALETTE) -> *mut c_void {
    let mut l: *mut LOGPALETTE = (log as *mut LOGPALETTE);
    (*bmp8_recorder_0_get_mut()).pal_version =
        (if !(l).is_null() {
            ((*l).palVersion as i32)
        } else {
            0
        } as u16);
    (*bmp8_recorder_0_get_mut()).pal_entries =
        (if !(l).is_null() {
            ((*l).palNumEntries as i32)
        } else {
            0
        } as u16);
    if !(l).is_null() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*bmp8_recorder_0_get_mut()).pal
                        [(i) as usize] = (*(*l).palPalEntry.as_mut_ptr().add((i) as usize));
                }
                i.postfix_inc();
            }
        }
    }
    return (1 as *mut c_void);
}
pub unsafe fn CreateDIBitmap_15(
    mut _a0: *mut c_void,
    mut header: *const BITMAPINFOHEADER,
    mut _a2: u32,
    mut _a3: *const c_void,
    mut _a4: *mut BITMAPINFO,
    mut _a5: u32,
) -> *mut c_void {
    if !(header).is_null() {
        (*bmp8_recorder_0_get_mut()).dib_header = (*header);
        (*bmp8_recorder_0_get_mut()).dib_valid = 1;
    }
    return (1 as *mut c_void);
}
#[repr(C)]
#[derive(Clone)]
pub struct BMP8 {
    pub hBMP: *mut c_void,
    pub hPal: *mut c_void,
    pub hWnd: *mut c_void,
}
impl BMP8 {
    pub unsafe fn Init(
        this: *mut Self,
        mut szFile: *const c_char,
        mut hWnd: *mut c_void,
    ) -> bool {
        let mut i: i32 = 0_i32;
        let mut string: [c_char; 128] = [(0 as c_char); 128];
        let mut dwRead: u32 = 0_u32;
        let mut bitmapHeader: BITMAPFILEHEADER = <BITMAPFILEHEADER>::default();
        let mut bitmapInfoHeader: BITMAPINFOHEADER = <BITMAPINFOHEADER>::default();
        let mut lpLogPalette: *mut LOGPALETTE = std::ptr::null_mut();
        let mut palData: *mut c_char = std::ptr::null_mut();
        let mut hmem2: *mut c_void = std::ptr::null_mut();
        let mut lpvBits: *mut c_void = std::ptr::null_mut();
        let mut ps: PAINTSTRUCT = <PAINTSTRUCT>::default();
        let mut hdc: *mut c_void = std::ptr::null_mut();
        let mut select: *mut c_void = std::ptr::null_mut();
        let mut realize: u32 = 0_u32;
        let mut rect: RECT = <RECT>::default();
        (*this).hWnd = hWnd;
        let mut hFile: *mut c_void = (unsafe {
            CreateFile_3(
                szFile,
                2147483648_u32,
                1_u32,
                std::ptr::null_mut(),
                3_u32,
                1_u32,
                std::ptr::null_mut(),
            )
        });
        if !(!(hFile).is_null()) {
            return false;
        }
        (unsafe {
            ReadFile_4(
                hFile,
                ((&mut bitmapHeader as *mut BITMAPFILEHEADER) as *mut c_void),
                (::std::mem::size_of::<BITMAPFILEHEADER>() as u32),
                (&mut dwRead as *mut u32),
                std::ptr::null_mut(),
            )
        });
        (unsafe {
            ReadFile_4(
                hFile,
                ((&mut bitmapInfoHeader as *mut BITMAPINFOHEADER) as *mut c_void),
                (::std::mem::size_of::<BITMAPINFOHEADER>() as u32),
                (&mut dwRead as *mut u32),
                std::ptr::null_mut(),
            )
        });
        let mut infoHeaderMem: *mut c_void = (unsafe {
            GlobalAlloc_7(
                66_u32,
                (::std::mem::size_of::<BITMAPINFOHEADER>() as usize).wrapping_add(
                    ((((1) << (bitmapInfoHeader.biBitCount as i32)) as usize)
                        .wrapping_mul((::std::mem::size_of::<RGBQUAD>() as usize))),
                ),
            )
        });
        let mut lpHeaderMem: *mut BITMAPINFO =
            ((unsafe { GlobalLock_8(infoHeaderMem) }) as *mut BITMAPINFO);
        (*lpHeaderMem).bmiHeader.biSize = bitmapInfoHeader.biSize;
        (*lpHeaderMem).bmiHeader.biWidth = bitmapInfoHeader.biWidth;
        (*lpHeaderMem).bmiHeader.biHeight = bitmapInfoHeader.biHeight;
        (*lpHeaderMem).bmiHeader.biPlanes = bitmapInfoHeader.biPlanes;
        (*lpHeaderMem).bmiHeader.biBitCount = bitmapInfoHeader.biBitCount;
        (*lpHeaderMem).bmiHeader.biCompression = bitmapInfoHeader.biCompression;
        (*lpHeaderMem).bmiHeader.biSizeImage = bitmapInfoHeader.biSizeImage;
        (*lpHeaderMem).bmiHeader.biXPelsPerMeter = bitmapInfoHeader.biXPelsPerMeter;
        (*lpHeaderMem).bmiHeader.biYPelsPerMeter = bitmapInfoHeader.biYPelsPerMeter;
        (*lpHeaderMem).bmiHeader.biClrUsed = bitmapInfoHeader.biClrUsed;
        (*lpHeaderMem).bmiHeader.biClrImportant = bitmapInfoHeader.biClrImportant;
        (unsafe {
            ReadFile_4(
                hFile,
                ((*lpHeaderMem).bmiColors.as_mut_ptr() as *mut c_void),
                (((((1) << (bitmapInfoHeader.biBitCount as i32)) as usize)
                    .wrapping_mul((::std::mem::size_of::<RGBQUAD>() as usize)))
                    as u32),
                (&mut dwRead as *mut u32),
                std::ptr::null_mut(),
            )
        });
        lpLogPalette = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((::std::mem::size_of::<LOGPALETTE>() as usize).wrapping_add(
                ((::std::mem::size_of::<PALETTEENTRY>() as usize).wrapping_mul(256_usize) as usize),
            ))).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut LOGPALETTE);
        (*lpLogPalette).palVersion = 768_u16;
        (*lpLogPalette).palNumEntries = 256_u16;
        palData = ((*lpHeaderMem).bmiColors.as_mut_ptr() as *mut c_char);
        i = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*(*lpLogPalette).palPalEntry.as_mut_ptr().add((i) as usize)).peRed =
                    ((*palData.postfix_inc()) as u8);
                (*(*lpLogPalette).palPalEntry.as_mut_ptr().add((i) as usize)).peGreen =
                    ((*palData.postfix_inc()) as u8);
                (*(*lpLogPalette).palPalEntry.as_mut_ptr().add((i) as usize)).peBlue =
                    ((*palData.postfix_inc()) as u8);
                (*(*lpLogPalette).palPalEntry.as_mut_ptr().add((i) as usize)).peFlags =
                    ((*palData.postfix_inc()) as u8);
            }
            i.postfix_inc();
        }
        (*this).hPal = (unsafe { CreatePalette_14(lpLogPalette) });
        {
            let mut __p = lpLogPalette;
                if !__p.is_null() {
                    let __len = (
                        ::std::mem::size_of::<LOGPALETTE>()
                            + 256 * ::std::mem::size_of::<PALETTEENTRY>()
                    );
                    ::std::mem::drop(Box::from_raw(
                        ::std::slice::from_raw_parts_mut(
                            __p as *mut u8,
                            __len,
                        ),
                    ))
                }
        };
        hmem2 = (unsafe {
            GlobalAlloc_7(
                66_u32,
                (((bitmapHeader.bfSize).wrapping_sub(bitmapHeader.bfOffBits)) as usize),
            )
        });
        lpvBits = (unsafe { GlobalLock_8(hmem2) });
        (unsafe {
            ReadFile_4(
                hFile,
                lpvBits,
                ((bitmapHeader.bfSize).wrapping_sub(bitmapHeader.bfOffBits)),
                (&mut dwRead as *mut u32),
                std::ptr::null_mut(),
            )
        });
        hdc = (unsafe { GetDC_10(hWnd) });
        select = (unsafe { SelectPalette_12(hdc, (*this).hPal, 0) });
        if !(!(select).is_null()) {
            return false;
        }
        realize = (unsafe { RealizePalette_13(hdc) });
        if ((realize) == (-1_i32 as u32)) {
            return false;
        }
        (*this).hBMP = (unsafe {
            CreateDIBitmap_15(
                hdc,
                (&mut bitmapInfoHeader as *mut BITMAPINFOHEADER).cast_const(),
                4_u32,
                (lpvBits).cast_const(),
                lpHeaderMem,
                0_u32,
            )
        });
        (unsafe { ReleaseDC_11(hWnd, hdc) });
        (unsafe { GlobalUnlock_9(infoHeaderMem) });
        (unsafe { GlobalUnlock_9(hmem2) });
        (unsafe { CloseHandle_5(hFile) });
        if !(!((*this).hBMP).is_null()) {
            return false;
        }
        return true;
    }
}
#[allow(non_camel_case_types)]
struct bmp8_recorder_0_SyncCell(std::cell::UnsafeCell<Box<Bmp8Recorder>>);

unsafe impl Sync for bmp8_recorder_0_SyncCell {}
unsafe impl Send for bmp8_recorder_0_SyncCell {}

impl bmp8_recorder_0_SyncCell {
    fn get(&self) -> &Bmp8Recorder {
        unsafe { &*self.0.get() }
    }

    fn get_mut(&self) -> &mut Bmp8Recorder {
        unsafe { &mut *self.0.get() }
    }
}

unsafe fn __static_init_bmp8_recorder_0() -> bmp8_recorder_0_SyncCell {
    // `new_uninit` allocates without initialising, `write_bytes` zeroes it in
    // place, and the cell holds the pointer -- so no half-megabyte value is ever
    // built as a stack temporary.
    let cell = Box::<Bmp8Recorder>::new_uninit();
    unsafe {
        let raw = Box::into_raw(cell) as *mut Bmp8Recorder;
        std::ptr::write_bytes(raw, 0, 1);
        bmp8_recorder_0_SyncCell(std::cell::UnsafeCell::new(Box::from_raw(raw)))
    }
}

/// The static, initialised exactly once.
pub static bmp8_recorder_0: std::sync::OnceLock<bmp8_recorder_0_SyncCell> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bmp8_recorder_0_get() -> &'static Bmp8Recorder {
    bmp8_recorder_0.get_or_init(|| unsafe { __static_init_bmp8_recorder_0() }).get()
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`.
#[allow(non_snake_case)]
pub unsafe fn bmp8_recorder_0_get_mut() -> &'static mut Bmp8Recorder {
    bmp8_recorder_0.get_or_init(|| unsafe { __static_init_bmp8_recorder_0() }).get_mut()
}/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct bmp8_recorder_inited_1_SyncCell<T>(T);
impl<T> std::ops::Deref for bmp8_recorder_inited_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for bmp8_recorder_inited_1_SyncCell<T> {}
unsafe impl<T> Send for bmp8_recorder_inited_1_SyncCell<T> {}

unsafe fn __static_init_bmp8_recorder_inited_1() -> bmp8_recorder_inited_1_SyncCell<i32> {
    bmp8_recorder_inited_1_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static bmp8_recorder_inited_1: std::sync::OnceLock<bmp8_recorder_inited_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bmp8_recorder_inited_1_get() -> &'static i32 {
    &bmp8_recorder_inited_1.get_or_init(|| unsafe { __static_init_bmp8_recorder_inited_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn bmp8_recorder_inited_1_get_mut() -> &'static mut i32 {
    let cell = bmp8_recorder_inited_1.get_or_init(|| unsafe { __static_init_bmp8_recorder_inited_1() });
    &mut (*(cell as *const bmp8_recorder_inited_1_SyncCell<i32> as *mut bmp8_recorder_inited_1_SyncCell<i32>)).0
}
pub unsafe fn bmp8_reset_recorder_16() {
    {
        let mut byte_0 = ((&raw mut (*bmp8_recorder_0_get_mut())
            as *mut Bmp8Recorder) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<Bmp8Recorder>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*bmp8_recorder_0_get_mut())
            as *mut Bmp8Recorder) as *mut c_void)
    };
    (*bmp8_recorder_inited_1_get_mut()) = 1;
}
pub unsafe fn __cpp2rust_init_globals() {
    *bmp8_recorder_0_get();
    *bmp8_recorder_inited_1_get();
}
