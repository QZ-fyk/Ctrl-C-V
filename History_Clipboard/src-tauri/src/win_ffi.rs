// Raw Windows FFI bindings — avoids windows-rs version compatibility issues.
// All functions are unsafe and map directly to Win32 API calls.

#![allow(non_snake_case, dead_code)]

// ── Types ──
pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HMODULE = isize;
pub type HANDLE = isize;
pub type HGLOBAL = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type DWORD = u32;
pub type UINT = u32;
pub type LONG = i32;
pub type LPVOID = *mut std::ffi::c_void;
pub type LPCWSTR = *const u16;
pub type BOOL = i32;

// ── Constants ──
pub const CF_UNICODETEXT: u32 = 13;
pub const CF_TEXT: u32 = 1;
pub const CF_DIB: u32 = 8;
pub const CF_BITMAP: u32 = 2;

pub const WM_CLIPBOARDUPDATE: u32 = 0x031D;
pub const WM_DESTROY: u32 = 0x0002;

pub const GMEM_MOVEABLE: u32 = 0x0002;
pub const GMEM_ZEROINIT: u32 = 0x0040;

pub const HWND_MESSAGE: isize = -3;

pub const GWLP_USERDATA: i32 = -21;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;

pub const CW_USEDEFAULT: i32 = 0x80000000u32 as i32;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;

// ── WNDCLASSW ──
#[repr(C)]
pub struct WNDCLASSW {
    pub style: UINT,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HANDLE,
    pub hCursor: HANDLE,
    pub hbrBackground: HANDLE,
    pub lpszMenuName: LPCWSTR,
    pub lpszClassName: LPCWSTR,
}

impl Default for WNDCLASSW {
    fn default() -> Self {
        Self {
            style: 0,
            lpfnWndProc: None,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: 0,
            hIcon: 0,
            hCursor: 0,
            hbrBackground: 0,
            lpszMenuName: std::ptr::null(),
            lpszClassName: std::ptr::null(),
        }
    }
}

// ── MSG ──
#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt_x: LONG,
    pub pt_y: LONG,
}

impl Default for MSG {
    fn default() -> Self {
        Self {
            hwnd: 0, message: 0, wParam: 0, lParam: 0,
            time: 0, pt_x: 0, pt_y: 0,
        }
    }
}

// ── FFI Functions ──
extern "system" {
    // Kernel32 / Memory
    pub fn GetModuleHandleW(lpModuleName: LPCWSTR) -> HMODULE;
    pub fn GlobalAlloc(uFlags: UINT, dwBytes: usize) -> HGLOBAL;
    pub fn GlobalLock(hMem: HGLOBAL) -> LPVOID;
    pub fn GlobalUnlock(hMem: HGLOBAL) -> BOOL;
    pub fn GlobalSize(hMem: HGLOBAL) -> usize;
    pub fn GlobalFree(hMem: HGLOBAL) -> HGLOBAL;

    // User32 / Window
    pub fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: LPCWSTR,
        lpWindowName: LPCWSTR,
        dwStyle: DWORD,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HANDLE,
        hInstance: HINSTANCE,
        lpParam: LPVOID,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;

    // User32 / Clipboard
    pub fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    pub fn CloseClipboard() -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn GetClipboardData(uFormat: UINT) -> HANDLE;
    pub fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE;
    pub fn IsClipboardFormatAvailable(format: UINT) -> BOOL;
    pub fn RegisterClipboardFormatW(lpszFormat: LPCWSTR) -> UINT;
    pub fn AddClipboardFormatListener(hwnd: HWND) -> BOOL;
    pub fn RemoveClipboardFormatListener(hwnd: HWND) -> BOOL;
    pub fn GetClipboardSequenceNumber() -> DWORD;
}

/// Encode a Rust &str as null-terminated UTF-16, suitable for LPCWSTR.
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
