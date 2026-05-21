use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{LazyLock, Mutex};

use crate::win_ffi;

static SUPPRESS: AtomicBool = AtomicBool::new(false);
static CLIPBOARD_TX: LazyLock<Mutex<Option<mpsc::Sender<()>>>> =
    LazyLock::new(|| Mutex::new(None));

pub fn set_suppress(value: bool) {
    SUPPRESS.store(value, Ordering::SeqCst);
}

pub fn set_tx(tx: mpsc::Sender<()>) {
    *CLIPBOARD_TX.lock().unwrap() = Some(tx);
}

#[cfg(windows)]
pub fn start_listener() -> std::thread::JoinHandle<()> {
    use win_ffi::*;

    std::thread::spawn(move || unsafe {
        let class_name = to_wide("HCClipListener");
        let hinstance = GetModuleHandleW(std::ptr::null());

        let wnd_class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: class_name.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&wnd_class);

        let hwnd = CreateWindowExW(
            0, class_name.as_ptr(), std::ptr::null(), 0,
            0, 0, 0, 0,
            HWND_MESSAGE, 0, hinstance, std::ptr::null_mut(),
        );

        if hwnd == 0 { return; }

        let _ = AddClipboardFormatListener(hwnd);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, hwnd, 0, 0) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = RemoveClipboardFormatListener(hwnd);
    })
}

#[cfg(windows)]
unsafe extern "system" fn wnd_proc(
    hwnd: win_ffi::HWND,
    msg: win_ffi::UINT,
    wparam: win_ffi::WPARAM,
    lparam: win_ffi::LPARAM,
) -> win_ffi::LRESULT {
    if msg == win_ffi::WM_CLIPBOARDUPDATE && !SUPPRESS.load(Ordering::SeqCst) {
        if let Some(tx) = CLIPBOARD_TX.lock().unwrap().as_ref() {
            let _ = tx.send(());
        }
        return 0;
    }
    win_ffi::DefWindowProcW(hwnd, msg, wparam, lparam)
}
