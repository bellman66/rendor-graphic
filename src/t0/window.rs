use std::error::Error;
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC, StretchDIBits, ValidateRect, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC, SRCCOPY};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DefWindowProcW, DispatchMessageW, LoadCursorW, PeekMessageW, PostQuitMessage, RegisterClassW, TranslateMessage, CW_USEDEFAULT, IDC_ARROW, MSG, PM_REMOVE, WINDOW_EX_STYLE, WM_DESTROY, WM_PAINT, WM_QUIT, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE};
use crate::common::application_runner::ApplicationRunner;

const W: i32 = 800;
const H: i32 = 600;
const W_U32: u32 = W as u32;
const H_U32: u32 = H as u32;

pub struct WindowOpener {}

impl ApplicationRunner for WindowOpener {
    fn run() -> Result<(), Box<dyn Error>> {
        Self::new().process()
    }
}

impl WindowOpener {
    pub fn new() -> WindowOpener {
        WindowOpener {}
    }

    pub fn process(&self) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            let hinstance = GetModuleHandleW(None)?;
            let class = w!("T0FramebufferWindow");

            // 1. 윈도우 클래스 등록
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: hinstance.into(),
                lpszClassName: class,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                ..Default::default()
            };

            RegisterClassW(&wc);

            // 2. 창 생성
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class,
                w!("T0"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT, CW_USEDEFAULT, W+16, H+39,
                None, None, hinstance, None,
            )?;

            // 3. 실시간 루프: 픽셀 계산 -> 블릿
            let mut framebuffer = vec![0u32; (W * H) as usize];
            let mut t: u32 = 0;
            loop {
                let mut msg = MSG::default();

                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        return Ok(());
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                // 3.1 픽셀 계산
                t = t.wrapping_add(1);
                for y in 0..H_U32 {
                    for x in 0..W_U32 {
                        let v = (x ^ y).wrapping_add(t) & 0xFF;
                        framebuffer[(y * W_U32 + x) as usize] = (v << 16) | (v << 8) | 0x40;
                    }
                }

                let hdc = GetDC(hwnd);
                blit(hdc, &framebuffer);
                ReleaseDC(hwnd, hdc);
            }
        }
    }
}


unsafe fn blit(hdc: HDC, buf: &[u32]) {
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: W,
            biHeight: -H, // 음수 = top-down: buf[0]이 좌상단 픽셀
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    // edition 2024부터는 unsafe fn 안에서도 unsafe 호출에 블록이 필요
    unsafe {
        StretchDIBits(
            hdc,
            0, 0, W, H, // 대상 사각형
            0, 0, W, H, // 원본 사각형
            Some(buf.as_ptr() as *const _),
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                let _ = ValidateRect(hwnd, None);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
