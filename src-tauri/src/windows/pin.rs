use std::ffi::c_void;
use tauri::WebviewWindow;
use windows::core::{IUnknown, Interface, GUID, HRESULT};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::System::Com::{CoCreateInstance, IServiceProvider, CLSCTX_LOCAL_SERVER};
use windows::Win32::UI::WindowsAndMessaging::SetPropW;

const SHELL: GUID = GUID::from_u128(0xC2F03A33_21F5_47FA_B4BB_156362A2F239);
const VIEWS: GUID = GUID::from_u128(0x1841C6D7_4F9D_42C0_AF41_8747538F10E5);
const PINS: GUID = GUID::from_u128(0xB5A399E7_1C87_46B8_88E9_FC5747B171BD);
const PINS_INTERFACE: GUID = GUID::from_u128(0x4CE81583_1E4C_4632_A621_07A53543148F);
const VIEW_FOR_WINDOW: usize = 6;
const IS_PINNED: usize = 6;
const PIN: usize = 7;

type ViewForWindow = unsafe extern "system" fn(*mut c_void, HWND, *mut *mut c_void) -> HRESULT;
type IsPinned = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i32) -> HRESULT;
type Pin = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;

pub fn to_every_desktop(hwnd: HWND) -> bool {
    unsafe { pin(hwnd) }.is_some()
}

pub fn never_a_game(window: &WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        calm(hwnd);
    }
}

pub fn calm(window: HWND) {
    let _ = unsafe {
        SetPropW(
            window,
            windows::core::w!("NonRudeHWND"),
            Some(HANDLE(std::ptr::without_provenance_mut(1))),
        )
    };
}

unsafe fn pin(hwnd: HWND) -> Option<()> {
    let provider: IServiceProvider = CoCreateInstance(&SHELL, None, CLSCTX_LOCAL_SERVER).ok()?;
    let views = service(&provider, &VIEWS, &VIEWS)?;
    let pins = service(&provider, &PINS, &PINS_INTERFACE)?;
    let mut raw = std::ptr::null_mut();
    let found = method::<ViewForWindow>(&views, VIEW_FOR_WINDOW)(views.as_raw(), hwnd, &mut raw);
    if found.is_err() || raw.is_null() {
        return None;
    }
    let view = IUnknown::from_raw(raw);
    let mut pinned = 0;
    let _ = method::<IsPinned>(&pins, IS_PINNED)(pins.as_raw(), view.as_raw(), &mut pinned);
    if pinned != 0 {
        return Some(());
    }
    method::<Pin>(&pins, PIN)(pins.as_raw(), view.as_raw())
        .is_ok()
        .then_some(())
}

unsafe fn service(provider: &IServiceProvider, id: &GUID, interface: &GUID) -> Option<IUnknown> {
    let mut raw = std::ptr::null_mut();
    let found =
        (Interface::vtable(provider).QueryService)(provider.as_raw(), id, interface, &mut raw);
    (found.is_ok() && !raw.is_null()).then(|| IUnknown::from_raw(raw))
}

unsafe fn method<F: Copy>(object: &IUnknown, slot: usize) -> F {
    let table = *object.as_raw().cast::<*const *const c_void>();
    std::mem::transmute_copy(&*table.add(slot))
}
