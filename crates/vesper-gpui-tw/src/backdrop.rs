//! WebView2 없이 CSS `backdrop-blur-md` 효과를 순수 Rust로 구현하는 고속 가우시안 블러 백드롭 모듈입니다.
//!
//! 창 영역을 Win32 화면 DC에서 캡처한 뒤 1/4 축소 및 3-패스 분리형 박스 블러(가우시안 근사)를 적용해
//! GPUI `RenderImage`로 변환합니다 (`360×928` 기준 약 1~2ms).

use std::sync::Arc;

use gpui::{Div, ObjectFit, RenderImage, div, img, prelude::*};
use image::{Frame, RgbaImage};
use smallvec::smallvec;

use crate::TwStyled;
use crate::filter::TwFilter;

const DOWNSCALE_FACTOR: usize = 4;
const BLUR_PASSES: usize = 3;

/// OS별 창 배경 캡처 백엔드 추상화 트레이트입니다.
/// Windows는 Win32 GDI `BitBlt`를 기본 사용하며, macOS/Linux 등 타 플랫폼용 커스텀 백엔드를 주입할 수 있습니다.
pub trait BackdropCaptureBackend: Send + Sync {
    /// 대상 창 핸들을 BGRA 버퍼 `(width, height, bgra)`로 캡처합니다.
    fn capture_window_bgra(&self, native_handle: isize) -> Option<(usize, usize, Vec<u8>)>;
}

/// Windows 기본 Win32 GDI 백드롭 캡처 백엔드입니다.
#[cfg(windows)]
pub struct Win32BackdropBackend;

/// 비-Windows 환경(macOS/Linux/Headless)용 안전 폴백 백엔드입니다.
pub struct FallbackBackdropBackend;

impl BackdropCaptureBackend for FallbackBackdropBackend {
    fn capture_window_bgra(&self, _native_handle: isize) -> Option<(usize, usize, Vec<u8>)> {
        None
    }
}

/// Tailwind `backdrop-blur-*` 클래스 토큰을 다운스케일 블러 반경(px)으로 변환합니다.
pub fn parse_backdrop_blur_radius(cls: &str) -> Option<usize> {
    match cls {
        "backdrop-blur-none" => Some(0),
        "backdrop-blur-sm" => Some(2),
        "backdrop-blur" | "backdrop-blur-md" => Some(4),
        "backdrop-blur-lg" => Some(6),
        "backdrop-blur-xl" => Some(8),
        "backdrop-blur-2xl" => Some(12),
        "backdrop-blur-3xl" => Some(16),
        _ => None,
    }
}

/// 창 전체의 축소·블러된 BGRA 픽셀 스냅샷입니다.
/// 모달 전체 배경 또는 드롭다운 등 임의 영역의 `rounded-xl` 네이티브 크롭 이미지로 즉시 변환할 수 있습니다.
#[derive(Clone)]
pub struct BlurredSnapshot {
    width: usize,
    height: usize,
    bgra: Vec<u8>,
}

impl BlurredSnapshot {
    /// 스냅샷에 `TwFilter`(`brightness-*`, `grayscale`, `saturate-*`)를 적용한 새 스냅샷을 반환합니다.
    pub fn with_filter(&self, filter: TwFilter) -> Self {
        let mut cloned = self.clone();
        filter.apply_to_bgra(&mut cloned.bgra);
        cloned
    }

    /// 전체 창 영역을 GPUI `RenderImage`로 변환합니다.
    pub fn to_render_image(&self) -> Option<Arc<RenderImage>> {
        let buffer = RgbaImage::from_raw(self.width as u32, self.height as u32, self.bgra.clone())?;
        Some(Arc::new(RenderImage::new(smallvec![Frame::new(buffer)])))
    }

    /// 창 논리 좌표 `(x, y, w, h)`에 해당하는 부분 영역만 초고속으로 잘라 `RenderImage`로 반환합니다.
    /// 반환된 이미지는 `img(...).size_full().rounded_xl()`로 GPUI GPU 둥근 모서리가 완벽히 적용됩니다.
    pub fn crop_to_render_image(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        window_w: f32,
        window_h: f32,
    ) -> Option<Arc<RenderImage>> {
        if window_w <= 1.0 || window_h <= 1.0 || w <= 1.0 || h <= 1.0 {
            return None;
        }
        let sx0 = ((x / window_w) * self.width as f32).floor().clamp(0.0, (self.width - 1) as f32)
            as usize;
        let sy0 = ((y / window_h) * self.height as f32)
            .floor()
            .clamp(0.0, (self.height - 1) as f32) as usize;
        let sx1 = (((x + w) / window_w) * self.width as f32)
            .ceil()
            .clamp((sx0 + 1) as f32, self.width as f32) as usize;
        let sy1 = (((y + h) / window_h) * self.height as f32)
            .ceil()
            .clamp((sy0 + 1) as f32, self.height as f32) as usize;
        let cw = sx1.saturating_sub(sx0).max(1);
        let ch = sy1.saturating_sub(sy0).max(1);

        let mut sub = vec![0u8; cw * ch * 4];
        for row in 0..ch {
            let src_off = ((sy0 + row) * self.width + sx0) * 4;
            let dst_off = row * cw * 4;
            sub[dst_off..dst_off + cw * 4].copy_from_slice(&self.bgra[src_off..src_off + cw * 4]);
        }
        let buffer = RgbaImage::from_raw(cw as u32, ch as u32, sub)?;
        Some(Arc::new(RenderImage::new(smallvec![Frame::new(buffer)])))
    }
}

/// 커스텀 `BackdropCaptureBackend`를 사용해 창 배경을 캡처하고 가우시안 블러 스냅샷을 생성합니다.
pub fn capture_window_blur_with_backend(
    backend: &dyn BackdropCaptureBackend,
    native_handle: isize,
    blur_radius: usize,
) -> Option<BlurredSnapshot> {
    let (width, height, raw_bgra) = backend.capture_window_bgra(native_handle)?;
    let (small_w, small_h, mut small_bgra) =
        downscale_bgra(&raw_bgra, width, height, DOWNSCALE_FACTOR);
    if blur_radius > 0 {
        for _ in 0..BLUR_PASSES {
            separable_box_blur(&mut small_bgra, small_w, small_h, blur_radius);
        }
    }
    Some(BlurredSnapshot {
        width: small_w,
        height: small_h,
        bgra: small_bgra,
    })
}

/// 현재 Win32 창 영역을 캡처하고 고속 가우시안 블러가 적용된 `BlurredSnapshot`을 생성합니다.
#[cfg(windows)]
impl BackdropCaptureBackend for Win32BackdropBackend {
    fn capture_window_bgra(&self, hwnd_raw: isize) -> Option<(usize, usize, Vec<u8>)> {
        capture_win32_bgra(hwnd_raw)
    }
}

#[cfg(windows)]
fn capture_win32_bgra(hwnd_raw: isize) -> Option<(usize, usize, Vec<u8>)> {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;

    if hwnd_raw == 0 {
        return None;
    }
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    let mut rect = RECT::default();
    unsafe {
        GetWindowRect(hwnd, &mut rect).ok()?;
    }
    let width = (rect.right - rect.left).max(0) as usize;
    let height = (rect.bottom - rect.top).max(0) as usize;
    if width < 16 || height < 16 || width > 4096 || height > 4096 {
        return None;
    }

    let mut raw_bgra = vec![0u8; width * height * 4];
    let captured = unsafe {
        let screen_dc = GetDC(None);
        if screen_dc.is_invalid() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        if mem_dc.is_invalid() {
            let _ = ReleaseDC(None, screen_dc);
            return None;
        }
        let bitmap = CreateCompatibleBitmap(screen_dc, width as i32, height as i32);
        if bitmap.is_invalid() {
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(None, screen_dc);
            return None;
        }
        let prev = SelectObject(mem_dc, bitmap.into());
        let ok = BitBlt(
            mem_dc,
            0,
            0,
            width as i32,
            height as i32,
            Some(screen_dc),
            rect.left,
            rect.top,
            SRCCOPY,
        )
        .is_ok();

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32), // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let lines = if ok {
            GetDIBits(
                mem_dc,
                bitmap,
                0,
                height as u32,
                Some(raw_bgra.as_mut_ptr().cast()),
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };

        let _ = SelectObject(mem_dc, prev);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        lines > 0
    };

    if !captured {
        return None;
    }
    Some((width, height, raw_bgra))
}

/// 현재 Win32 창 영역을 캡처하고 고속 가우시안 블러가 적용된 `BlurredSnapshot`을 생성합니다.
#[cfg(windows)]
pub fn capture_window_blur_snapshot(hwnd_raw: isize, blur_radius: usize) -> Option<BlurredSnapshot> {
    capture_window_blur_with_backend(&Win32BackdropBackend, hwnd_raw, blur_radius.max(1))
}

#[cfg(not(windows))]
pub fn capture_window_blur_snapshot(
    _hwnd_raw: isize,
    _blur_radius: usize,
) -> Option<BlurredSnapshot> {
    None
}

/// 현재 Win32 창 영역을 캡처하고 고속 가우시안 블러가 적용된 GPUI `RenderImage`를 생성합니다.
pub fn capture_window_blur(hwnd_raw: isize, blur_radius: usize) -> Option<Arc<RenderImage>> {
    capture_window_blur_snapshot(hwnd_raw, blur_radius).and_then(|s| s.to_render_image())
}

/// 모달 뒤에 깔리는 블러 이미지 + 반투명 틴트 백드롭 레이어를 생성합니다.
pub fn backdrop_blur_layer(blur_img: Option<Arc<RenderImage>>, tint_classes: &str) -> Div {
    let mut layer = div().tw("absolute inset-0 size-full overflow-hidden");
    if let Some(image) = blur_img {
        layer = layer.child(
            img(image)
                .w_full()
                .h_full()
                .object_fit(ObjectFit::Fill),
        );
    }
    layer.child(div().tw("absolute inset-0 size-full").tw(tint_classes))
}

/// 플로팅 드롭다운·팝오버 내부에서 크롭된 블러 이미지에 `rounded-xl` GPU 모서리를 완벽 적용하는 레이어입니다.
pub fn rounded_backdrop_blur_layer(
    cropped_img: Option<Arc<RenderImage>>,
    tint_classes: &str,
) -> Div {
    let mut layer = div().tw("absolute inset-0 size-full rounded-xl overflow-hidden");
    if let Some(image) = cropped_img {
        layer = layer.child(
            img(image)
                .w_full()
                .h_full()
                .rounded_xl()
                .object_fit(ObjectFit::Fill),
        );
    }
    layer.child(div().tw("absolute inset-0 size-full rounded-xl").tw(tint_classes))
}

fn downscale_bgra(src: &[u8], w: usize, h: usize, factor: usize) -> (usize, usize, Vec<u8>) {
    let dw = (w / factor).max(1);
    let dh = (h / factor).max(1);
    let mut out = vec![0u8; dw * dh * 4];
    for dy in 0..dh {
        let sy0 = dy * factor;
        for dx in 0..dw {
            let sx0 = dx * factor;
            let (mut sb, mut sg, mut sr, mut count) = (0u32, 0u32, 0u32, 0u32);
            for oy in 0..factor {
                let sy = (sy0 + oy).min(h - 1);
                for ox in 0..factor {
                    let sx = (sx0 + ox).min(w - 1);
                    let idx = (sy * w + sx) * 4;
                    sb += src[idx] as u32;
                    sg += src[idx + 1] as u32;
                    sr += src[idx + 2] as u32;
                    count += 1;
                }
            }
            let dst = (dy * dw + dx) * 4;
            out[dst] = (sb / count) as u8;
            out[dst + 1] = (sg / count) as u8;
            out[dst + 2] = (sr / count) as u8;
            out[dst + 3] = 255;
        }
    }
    (dw, dh, out)
}

pub(crate) fn separable_box_blur(buf: &mut [u8], w: usize, h: usize, radius: usize) {
    let mut tmp = vec![0u8; buf.len()];
    let kernel = (radius * 2 + 1) as u32;

    // 수평 패스
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let (mut b, mut g, mut r) = (0u32, 0u32, 0u32);
            for k in 0..=(radius * 2) {
                let sx = (x + k).saturating_sub(radius).min(w - 1);
                let idx = (row + sx) * 4;
                b += buf[idx] as u32;
                g += buf[idx + 1] as u32;
                r += buf[idx + 2] as u32;
            }
            let dst = (row + x) * 4;
            tmp[dst] = (b / kernel) as u8;
            tmp[dst + 1] = (g / kernel) as u8;
            tmp[dst + 2] = (r / kernel) as u8;
            tmp[dst + 3] = 255;
        }
    }

    // 수직 패스
    for y in 0..h {
        for x in 0..w {
            let (mut b, mut g, mut r) = (0u32, 0u32, 0u32);
            for k in 0..=(radius * 2) {
                let sy = (y + k).saturating_sub(radius).min(h - 1);
                let idx = (sy * w + x) * 4;
                b += tmp[idx] as u32;
                g += tmp[idx + 1] as u32;
                r += tmp[idx + 2] as u32;
            }
            let dst = (y * w + x) * 4;
            buf[dst] = (b / kernel) as u8;
            buf[dst + 1] = (g / kernel) as u8;
            buf[dst + 2] = (r / kernel) as u8;
            buf[dst + 3] = 255;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_blur_smooths_impulse_pixel() {
        let mut buf = vec![0u8; 9 * 9 * 4];
        let center = (4 * 9 + 4) * 4;
        buf[center] = 255;
        buf[center + 1] = 255;
        buf[center + 2] = 255;
        buf[center + 3] = 255;
        separable_box_blur(&mut buf, 9, 9, 1);
        assert!(buf[center] < 255 && buf[center] > 0);
        let neighbor = (4 * 9 + 5) * 4;
        assert!(buf[neighbor] > 0);
    }
}
