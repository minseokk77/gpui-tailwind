//! CSS 필터(`brightness-*`, `grayscale`, `saturate-*`, `blur-*`) 및
//! CSS Transform(`rotate-*`, `scale-*`, `translate-x/y-*`) 해석 및 적용 모듈입니다.

use gpui::{Rgba, Svg, Transformation, radians};

/// CSS 컬러/픽셀 필터 상태입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwFilter {
    /// 명도 배율 (`1.0` = 기본, `0.5` = `brightness-50`, `1.25` = `brightness-125`).
    pub brightness: f32,
    /// 채도 배율 (`1.0` = 기본, `0.0` = `grayscale` / `saturate-0`).
    pub saturate: f32,
    /// 블러 반경(px) (`0.0` = 없음).
    pub blur_px: f32,
}

impl Default for TwFilter {
    fn default() -> Self {
        Self {
            brightness: 1.0,
            saturate: 1.0,
            blur_px: 0.0,
        }
    }
}

impl TwFilter {
    /// 기본값(변경 없음)인지 확인합니다.
    pub fn is_identity(&self) -> bool {
        (self.brightness - 1.0).abs() < 1e-4
            && (self.saturate - 1.0).abs() < 1e-4
            && self.blur_px <= 0.0
    }

    /// 단일 Tailwind 필터 클래스(`brightness-*`, `grayscale`, `saturate-*`, `blur-*`)를 누적합니다.
    pub fn apply_token(&mut self, cls: &str) -> bool {
        match cls {
            "grayscale" => {
                self.saturate = 0.0;
                return true;
            }
            "grayscale-0" => {
                self.saturate = 1.0;
                return true;
            }
            "blur-none" => {
                self.blur_px = 0.0;
                return true;
            }
            "blur-sm" => {
                self.blur_px = 4.0;
                return true;
            }
            "blur" => {
                self.blur_px = 8.0;
                return true;
            }
            "blur-md" => {
                self.blur_px = 12.0;
                return true;
            }
            "blur-lg" => {
                self.blur_px = 16.0;
                return true;
            }
            "blur-xl" => {
                self.blur_px = 24.0;
                return true;
            }
            "blur-2xl" => {
                self.blur_px = 40.0;
                return true;
            }
            "blur-3xl" => {
                self.blur_px = 64.0;
                return true;
            }
            _ => {}
        }
        if let Some(rest) = cls.strip_prefix("brightness-") {
            if let Ok(pct) = rest.parse::<f32>() {
                self.brightness = (pct / 100.0).max(0.0);
                return true;
            }
        }
        if let Some(rest) = cls.strip_prefix("saturate-") {
            if let Ok(pct) = rest.parse::<f32>() {
                self.saturate = (pct / 100.0).max(0.0);
                return true;
            }
        }
        false
    }

    /// GPUI `Rgba` 색상에 명도·채도 필터를 적용합니다.
    pub fn transform_rgba(&self, c: Rgba) -> Rgba {
        if (self.brightness - 1.0).abs() < 1e-4 && (self.saturate - 1.0).abs() < 1e-4 {
            return c;
        }
        // Rec.709 휘도 기준 채도 보간 후 명도 곱셈
        let luma = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let r = (luma + (c.r - luma) * self.saturate) * self.brightness;
        let g = (luma + (c.g - luma) * self.saturate) * self.brightness;
        let b = (luma + (c.b - luma) * self.saturate) * self.brightness;
        Rgba {
            r: r.clamp(0.0, 1.0),
            g: g.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
            a: c.a,
        }
    }

    /// BGRA 픽셀 버퍼에 명도·채도 필터를 1-패스로 적용합니다 (`BlurredSnapshot` 등 이미지용).
    pub fn apply_to_bgra(&self, bgra: &mut [u8]) {
        if (self.brightness - 1.0).abs() < 1e-4 && (self.saturate - 1.0).abs() < 1e-4 {
            return;
        }
        for px in bgra.chunks_exact_mut(4) {
            let b = px[0] as f32 / 255.0;
            let g = px[1] as f32 / 255.0;
            let r = px[2] as f32 / 255.0;
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let nr = ((luma + (r - luma) * self.saturate) * self.brightness).clamp(0.0, 1.0);
            let ng = ((luma + (g - luma) * self.saturate) * self.brightness).clamp(0.0, 1.0);
            let nb = ((luma + (b - luma) * self.saturate) * self.brightness).clamp(0.0, 1.0);
            px[0] = (nb * 255.0).round() as u8;
            px[1] = (ng * 255.0).round() as u8;
            px[2] = (nr * 255.0).round() as u8;
        }
    }
}

/// CSS Transform 파싱 결과입니다 (`rotate-*`, `scale-*`, `translate-x/y-*`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TwTransform {
    /// 시계 방향 회전 각도(도, degree).
    pub rotate_deg: f32,
    /// 스케일 배율 (기본 `1.0`).
    pub scale: Option<f32>,
    /// X축 평행 이동(px).
    pub translate_x_px: Option<f32>,
    /// Y축 평행 이동(px).
    pub translate_y_px: Option<f32>,
}

impl TwTransform {
    /// 공백으로 구분된 Tailwind 클래스에서 Transform 토큰을 추출합니다.
    pub fn parse(classes: &str) -> Self {
        let mut out = Self::default();
        for cls in classes.split_whitespace() {
            out.apply_token(cls);
        }
        out
    }

    /// 단일 Transform 토큰을 적용합니다.
    pub fn apply_token(&mut self, cls: &str) -> bool {
        let (neg, body) = match cls.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, cls),
        };
        let sign = if neg { -1.0 } else { 1.0 };

        if let Some(rest) = body.strip_prefix("rotate-") {
            if let Some(deg) = parse_angle_deg(rest) {
                self.rotate_deg = sign * deg;
                return true;
            }
        }
        if let Some(rest) = body.strip_prefix("scale-") {
            if let Ok(pct) = rest.parse::<f32>() {
                self.scale = Some((pct / 100.0).max(0.0));
                return true;
            }
        }
        if let Some(rest) = body.strip_prefix("translate-x-") {
            if let Some(v) = crate::parser::parse_length_px(rest) {
                self.translate_x_px = Some(sign * v);
                return true;
            }
        }
        if let Some(rest) = body.strip_prefix("translate-y-") {
            if let Some(v) = crate::parser::parse_length_px(rest) {
                self.translate_y_px = Some(sign * v);
                return true;
            }
        }
        false
    }

    /// GPUI `Svg`용 `Transformation`을 생성합니다.
    pub fn to_gpui_transformation(&self) -> Transformation {
        Transformation::rotate(radians(self.rotate_deg.to_radians()))
    }
}

/// `Svg` 요소에 Tailwind `rotate-*` 등 GPU 변환을 직접 적용하는 확장 트레이트입니다.
pub trait TwSvgTransform: Sized {
    fn tw_transform(self, classes: &str) -> Self;
}

impl TwSvgTransform for Svg {
    fn tw_transform(self, classes: &str) -> Self {
        let tf = TwTransform::parse(classes);
        if tf.rotate_deg.abs() > 1e-4 {
            self.with_transformation(tf.to_gpui_transformation())
        } else {
            self
        }
    }
}

fn parse_angle_deg(raw: &str) -> Option<f32> {
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let num = inner.strip_suffix("deg").unwrap_or(inner);
        return num.parse::<f32>().ok();
    }
    raw.parse::<f32>().ok()
}
