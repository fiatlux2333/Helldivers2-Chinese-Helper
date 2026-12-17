use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null_mut;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use serde::Serialize;
use tauri::Emitter;

const WM_INPUT: u32 = 0x00FF;
const RID_INPUT: u32 = 0x10000003;
const RIDEV_INPUTSINK: u32 = 0x00000100;
const HWND_MESSAGE: Hwnd = (-3isize) as Hwnd;
const CLASS_NAME: &str = "HD2CNQuickShoutRawMouse";

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

static APP: OnceLock<tauri::AppHandle> = OnceLock::new();
static MOUSE_READY: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct MouseDelta {
    dx: i32,
    dy: i32,
}

pub fn start(app: tauri::AppHandle) {
    let _ = APP.set(app);
    thread::spawn(run_message_window);
}

pub fn set_active(active: bool) {
    MOUSE_READY.store(false, Ordering::Release);
    ACTIVE.store(active, Ordering::Release);
}

// Keep listening for key-up during startup, but discard camera movement.
pub fn set_mouse_ready(ready: bool) {
    MOUSE_READY.store(ready, Ordering::Release);
}

#[repr(C)]
struct RawInputDevice {
    usage_page: u16,
    usage: u16,
    flags: u32,
    target: Hwnd,
}

#[repr(C)]
struct RawInputHeader {
    kind: u32,
    size: u32,
    device: Hwnd,
    wparam: usize,
}

#[repr(C)]
struct RawKeyboard {
    scan: u16,
    flags: u16,
    reserved: u16,
    vk: u16,
    message: u32,
    extra: u32,
}

#[repr(C)]
struct RawMouse {
    flags: u16,
    padding: u16,
    button_union: u32,
    raw_buttons: u32,
    last_x: i32,
    last_y: i32,
    extra: u32,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Message {
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[repr(C)]
struct WindowClassExW {
    size: u32,
    style: u32,
    wnd_proc: Option<WndProc>,
    class_extra: i32,
    window_extra: i32,
    instance: Hinstance,
    icon: Hwnd,
    cursor: Hwnd,
    background: Hwnd,
    menu_name: *const u16,
    class_name: *const u16,
    icon_small: Hwnd,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(class: *const WindowClassExW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Hwnd,
        instance: Hinstance,
        param: *mut c_void,
    ) -> Hwnd;
    fn RegisterRawInputDevices(devices: *const RawInputDevice, count: u32, size: u32) -> i32;
    fn GetRawInputData(
        raw: Hwnd,
        command: u32,
        data: *mut c_void,
        size: *mut u32,
        header_size: u32,
    ) -> u32;
    fn GetMessageW(message: *mut Message, window: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn DefWindowProcW(window: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(module: *const u16) -> Hinstance;
}

fn run_message_window() {
    let class_name: Vec<u16> = format!("{CLASS_NAME}\0").encode_utf16().collect();
    let window_name: Vec<u16> = "HD2CN Raw Mouse\0".encode_utf16().collect();
    unsafe {
        let instance = GetModuleHandleW(null_mut());
        let class = WindowClassExW {
            size: size_of::<WindowClassExW>() as u32,
            style: 0,
            wnd_proc: Some(window_proc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: null_mut(),
            cursor: null_mut(),
            background: null_mut(),
            menu_name: null_mut(),
            class_name: class_name.as_ptr(),
            icon_small: null_mut(),
        };
        if RegisterClassExW(&class) == 0 {
            eprintln!("[hd2cn][quick_shout_wheel] RegisterClassExW failed");
            return;
        }
        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            eprintln!("[hd2cn][quick_shout_wheel] CreateWindowExW failed");
            return;
        }
        let device = RawInputDevice {
            usage_page: 0x01,
            usage: 0x02,
            flags: RIDEV_INPUTSINK,
            target: window,
        };
        if RegisterRawInputDevices(&device, 1, size_of::<RawInputDevice>() as u32) == 0 {
            eprintln!("[hd2cn][quick_shout_wheel] RegisterRawInputDevices failed");
            return;
        }
        // Keep mouse support even if the optional key-release fallback fails.
        let keyboard = RawInputDevice { usage: 0x06, ..device };
        if RegisterRawInputDevices(&keyboard, 1, size_of::<RawInputDevice>() as u32) == 0 {
            eprintln!("[hd2cn] Wheel keyboard fallback unavailable");
        }
        let mut message = Message {
            hwnd: null_mut(),
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            point: Point { x: 0, y: 0 },
            private: 0,
        };
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            let _ = TranslateMessage(&message);
            let _ = DispatchMessageW(&message);
        }
    }
}

unsafe extern "system" fn window_proc(
    window: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if message == WM_INPUT {
        if ACTIVE.load(Ordering::Acquire) {
            let mut storage = [0u64; 8];
            let mut bytes = size_of::<[u64; 8]>() as u32;
            let header_size = size_of::<RawInputHeader>() as u32;
            let read = unsafe {
                GetRawInputData(
                    lparam as Hwnd,
                    RID_INPUT,
                    storage.as_mut_ptr().cast(),
                    &mut bytes,
                    header_size,
                )
            };
            if read != u32::MAX && read >= header_size {
                let header = unsafe { &*(storage.as_ptr().cast::<RawInputHeader>()) };
                if header.kind == 1 && read >= header_size + size_of::<RawKeyboard>() as u32 {
                    let key = unsafe {
                        &*storage.as_ptr().cast::<u8>().add(header_size as usize).cast::<RawKeyboard>()
                    };
                    if key.flags & 1 != 0 {
                        let vk = match (key.vk, key.scan) {
                            (0x10, 0x36) => 0xA1,
                            (0x10, 0x2A) => 0xA0,
                            // RI_KEY_E0 distinguishes right Ctrl from left Ctrl.
                            (0x11, _) if key.flags & 0x02 != 0 => 0xA3,
                            (0x11, _) => 0xA2,
                            _ => u32::from(key.vk),
                        };
                        super::game_monitor::release_wheel(vk);
                    }
                }
                if header.kind == 0 && MOUSE_READY.load(Ordering::Acquire)
                    && read >= header_size + size_of::<RawMouse>() as u32
                {
                    let mouse = unsafe {
                        &*(storage
                            .as_ptr()
                            .cast::<u8>()
                            .add(header_size as usize)
                            .cast::<RawMouse>())
                    };
                    // Ignore absolute/tablet packets; relative mouse counts keep working while HD2 pins the cursor.
                    if mouse.flags & 0x0001 == 0 && (mouse.last_x != 0 || mouse.last_y != 0) {
                        if let Some(app) = APP.get() {
                            let _ = app.emit_to(
                                "quick-shout-wheel",
                                "quick-shout-wheel-mouse-delta",
                                MouseDelta {
                                    dx: mouse.last_x,
                                    dy: mouse.last_y,
                                },
                            );
                        }
                    }
                }
            }
        }
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
