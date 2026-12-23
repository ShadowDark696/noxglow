use std::sync::Once;
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindow, RegisterClassW,
    SetWindowLongPtrW, GWLP_HWNDPARENT, HTTRANSPARENT, WM_CLOSE, WM_NCHITTEST, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

const CLASS: PCWSTR = w!("NoxglowEdge");

static REGISTER: Once = Once::new();

fn handle_of(window: isize) -> HWND {
    HWND(std::ptr::with_exposed_provenance_mut(window as usize))
}

extern "system" fn answer(window: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    match message {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_CLOSE => LRESULT(0),
        _ => unsafe { DefWindowProcW(window, message, first, second) },
    }
}

pub fn create(x: i32, y: i32, width: u32, height: u32, owner: Option<HWND>) -> Result<isize> {
    REGISTER.call_once(|| {
        let class = WNDCLASSW {
            lpfnWndProc: Some(answer),
            lpszClassName: CLASS,
            ..Default::default()
        };
        unsafe { RegisterClassW(&class) };
    });
    let window = unsafe {
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP
                | WS_EX_TOPMOST
                | WS_EX_TOOLWINDOW
                | WS_EX_TRANSPARENT
                | WS_EX_LAYERED
                | WS_EX_NOACTIVATE,
            CLASS,
            w!("Noxglow edge"),
            WS_POPUP,
            x,
            y,
            width as i32,
            height as i32,
            owner,
            None,
            None,
            None,
        )?
    };
    crate::windows::pin::calm(window);
    Ok(window.0.expose_provenance() as isize)
}

pub fn is_alive(window: isize) -> bool {
    unsafe { IsWindow(Some(handle_of(window))) }.as_bool()
}

pub fn follow(window: isize, owner: Option<HWND>) {
    let window = handle_of(window);
    let owner = owner.map_or(0, |owner| owner.0 as isize);
    unsafe {
        if GetWindowLongPtrW(window, GWLP_HWNDPARENT) != owner {
            SetWindowLongPtrW(window, GWLP_HWNDPARENT, owner);
        }
    }
}

pub fn destroy(window: isize) {
    if let Err(error) = unsafe { DestroyWindow(handle_of(window)) } {
        tracing::debug!(%error, "edge window was already gone");
    }
}
