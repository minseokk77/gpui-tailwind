//! GPUI 네이티브 GPU 그라데이션(`linear_gradient`) 및 컬러 글로우/드롭 섀도우(`BoxShadow`) 효과 모듈입니다.

use gpui::{Background, BoxShadow, Rgba, linear_color_stop, linear_gradient, point, px, rgba};

/// 지정된 색상과 블러 반경으로 네온 글로우 `BoxShadow`를 생성합니다.
pub fn glow_shadow(color: Rgba, blur_px: f32) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(blur_px),
        spread_radius: px(0.0),
    }
}

/// 지정된 방향의 GPUI GPU 선형 그라데이션(`Background`)을 생성합니다.
pub fn build_linear_gradient(direction_angle: f32, from: Rgba, to: Rgba) -> Background {
    linear_gradient(
        direction_angle,
        linear_color_stop(from, 0.0),
        linear_color_stop(to, 1.0),
    )
}

/// Tailwind `bg-gradient-to-*` 방향 토큰을 GPUI 각도(도)로 변환합니다.
pub fn parse_gradient_direction(cls: &str) -> Option<f32> {
    match cls {
        "bg-gradient-to-t" => Some(0.0),
        "bg-gradient-to-tr" => Some(45.0),
        "bg-gradient-to-r" => Some(90.0),
        "bg-gradient-to-br" => Some(135.0),
        "bg-gradient-to-b" => Some(180.0),
        "bg-gradient-to-bl" => Some(225.0),
        "bg-gradient-to-l" => Some(270.0),
        "bg-gradient-to-tl" => Some(315.0),
        _ => None,
    }
}

/// 시맨틱 글로우 토큰(`shadow-glow-blue` 등) 및 Tailwind 임의 섀도우(`shadow-[0_0_12px_rgba(59,130,246,0.2)]`)를 파싱합니다.
pub fn parse_shadow_token(cls: &str) -> Option<Vec<BoxShadow>> {
    match cls {
        "shadow-glow-blue" => Some(vec![glow_shadow(rgba(0x3b82f638), 14.0)]),
        "shadow-glow-blue-dot" => Some(vec![glow_shadow(rgba(0x0a84ffb3), 8.0)]),
        "shadow-glow-emerald" => Some(vec![glow_shadow(rgba(0x10b98138), 14.0)]),
        "shadow-glow-pink" => Some(vec![glow_shadow(rgba(0xf472b6cc), 8.0)]),
        "shadow-glow-rose" => Some(vec![glow_shadow(rgba(0xf43f5e33), 10.0)]),
        "shadow-glow-red" => Some(vec![glow_shadow(rgba(0xef444438), 16.0)]),
        "shadow-glow-white" => Some(vec![glow_shadow(rgba(0xffffff40), 10.0)]),
        "shadow-modal" => Some(vec![BoxShadow {
            color: rgba(0x000000cc).into(),
            offset: point(px(0.0), px(8.0)),
            blur_radius: px(32.0),
            spread_radius: px(0.0),
        }]),
        _ => parse_arbitrary_shadow(cls),
    }
}

/// `shadow-[0_0_20px_rgba(10,132,255,0.15)]` 형식의 임의 Tailwind BoxShadow 문자열을 파싱합니다.
fn parse_arbitrary_shadow(cls: &str) -> Option<Vec<BoxShadow>> {
    let inner = cls.strip_prefix("shadow-[")?.strip_suffix(']')?;
    let parts: Vec<&str> = inner.split('_').collect();
    if parts.len() < 4 {
        return None;
    }
    let ox = parse_px_opt(parts[0])?;
    let oy = parse_px_opt(parts[1])?;
    let blur = parse_px_opt(parts[2])?;
    let color = parse_rgba_func(parts[3])?;
    Some(vec![BoxShadow {
        color: color.into(),
        offset: point(px(ox), px(oy)),
        blur_radius: px(blur),
        spread_radius: px(0.0),
    }])
}

fn parse_px_opt(s: &str) -> Option<f32> {
    s.strip_suffix("px").unwrap_or(s).parse::<f32>().ok()
}

fn parse_rgba_func(s: &str) -> Option<Rgba> {
    let inner = s.strip_prefix("rgba(")?.strip_suffix(')')?;
    let nums: Vec<&str> = inner.split(',').map(str::trim).collect();
    if nums.len() != 4 {
        return None;
    }
    let r: u8 = nums[0].parse().ok()?;
    let g: u8 = nums[1].parse().ok()?;
    let b: u8 = nums[2].parse().ok()?;
    let a_f: f32 = nums[3].parse().ok()?;
    let a = (a_f.clamp(0.0, 1.0) * 255.0).round() as u8;
    let packed = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32);
    Some(rgba(packed))
}
