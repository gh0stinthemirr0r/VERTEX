//! System Lock Detection Module
//!
//! Detects when the Windows workstation locks and emits a Tauri event
//! so the application can trigger its own lock screen.

use tauri::{AppHandle, Emitter};
use std::sync::atomic::{AtomicBool, Ordering};

static LISTENER_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Event payload for system lock events
#[derive(Clone, serde::Serialize)]
pub struct SystemLockEvent {
    pub locked: bool,
}

/// Initialize the system lock listener
/// This should be called during app setup
pub fn init_system_lock_listener(app: AppHandle) {
    // Prevent multiple listeners
    if LISTENER_ACTIVE.swap(true, Ordering::SeqCst) {
        tracing::warn!("System lock listener already active");
        return;
    }

    #[cfg(target_os = "windows")]
    {
        std::thread::spawn(move || {
            if let Err(e) = windows_impl::run_listener(app) {
                tracing::error!("Windows lock listener error: {}", e);
            }
            LISTENER_ACTIVE.store(false, Ordering::SeqCst);
        });
    }

    #[cfg(not(target_os = "windows"))]
    {
        tracing::info!("System lock detection not supported on this platform");
        let _ = app; // Suppress unused warning
        LISTENER_ACTIVE.store(false, Ordering::SeqCst);
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::*;
    use std::sync::Mutex;

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassExW,
        CS_HREDRAW, CS_VREDRAW, HWND_MESSAGE, MSG, WNDCLASSEXW,
        WM_WTSSESSION_CHANGE,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::RemoteDesktop::{
        WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
        NOTIFY_FOR_THIS_SESSION,
    };

    // WTS session change constants
    const WTS_SESSION_LOCK: usize = 0x7;
    const WTS_SESSION_UNLOCK: usize = 0x8;

    // Store app handle in thread-local for the window proc
    thread_local! {
        static APP_HANDLE: Mutex<Option<AppHandle>> = const { Mutex::new(None) };
    }

    // Window procedure to handle session change messages
    unsafe extern "system" fn window_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_WTSSESSION_CHANGE {
            match wparam {
                WTS_SESSION_LOCK => {
                    tracing::info!("System session locked");
                    APP_HANDLE.with(|h| {
                        if let Some(app) = h.lock().unwrap().as_ref() {
                            let _ = app.emit("system-lock", SystemLockEvent { locked: true });
                        }
                    });
                }
                WTS_SESSION_UNLOCK => {
                    tracing::info!("System session unlocked");
                    APP_HANDLE.with(|h| {
                        if let Some(app) = h.lock().unwrap().as_ref() {
                            let _ = app.emit("system-unlock", SystemLockEvent { locked: false });
                        }
                    });
                }
                _ => {}
            }
        }

        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn run_listener(app: AppHandle) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        APP_HANDLE.with(|h| {
            *h.lock().unwrap() = Some(app);
        });

        unsafe {
            // Class name as wide string
            let class_name: Vec<u16> = "VertexSystemLockListener\0".encode_utf16().collect();
            let hinstance = GetModuleHandleW(std::ptr::null());

            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
                hIconSm: std::ptr::null_mut(),
            };

            let atom = RegisterClassExW(&wc);
            if atom == 0 {
                return Err("Failed to register window class".into());
            }

            // Create message-only window
            let hwnd = CreateWindowExW(
                0,                          // dwExStyle
                class_name.as_ptr(),        // lpClassName
                std::ptr::null(),           // lpWindowName
                0,                          // dwStyle
                0, 0, 0, 0,                 // x, y, width, height
                HWND_MESSAGE,               // hWndParent (message-only window)
                std::ptr::null_mut(),       // hMenu
                hinstance,                  // hInstance
                std::ptr::null(),           // lpParam
            );

            if hwnd.is_null() {
                return Err("Failed to create message-only window".into());
            }

            // Register for session notifications
            if WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) == 0 {
                return Err("Failed to register for session notifications".into());
            }

            tracing::info!("System lock listener initialized");

            // Message loop
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                DispatchMessageW(&msg);
            }

            // Cleanup
            let _ = WTSUnRegisterSessionNotification(hwnd);
        }

        Ok(())
    }
}
