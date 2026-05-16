use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SetWindowLongW, SetWindowLongPtrW, GWLP_HWNDPARENT,
};

pub fn attach_to_desktop(window_hwnd: isize) {
    let hwnd = HWND(window_hwnd);

    unsafe {
        let progman = FindWindowW(windows::core::w!("Progman"), None);
        if progman.0 == 0 {
            return;
        }

        #[cfg(target_pointer_width = "64")]
        SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, progman.0 as isize);
        
        #[cfg(target_pointer_width = "32")]
        SetWindowLongW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWL_HWNDPARENT, progman.0 as i32);

        let style = windows::Win32::UI::WindowsAndMessaging::GetWindowLongW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWL_STYLE);
        windows::Win32::UI::WindowsAndMessaging::SetWindowLongW(
            hwnd, 
            windows::Win32::UI::WindowsAndMessaging::GWL_STYLE, 
            style & !(windows::Win32::UI::WindowsAndMessaging::WS_CAPTION.0 as i32) & !(windows::Win32::UI::WindowsAndMessaging::WS_THICKFRAME.0 as i32)
        );

        windows::Win32::UI::WindowsAndMessaging::SetWindowPos(
            hwnd,
            HWND(1), // HWND_BOTTOM
            0, 0, 0, 0,
            windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE
                | windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE
                | windows::Win32::UI::WindowsAndMessaging::SWP_FRAMECHANGED,
        ).unwrap_or(());
    }
}
