//! Tailwind 색상 팔레트, 임의 Hex(`[#RRGGBB]/opacity`), 및 Vesper `@theme` 시맨틱 토큰 파서입니다.

use gpui::{Rgba, rgba};

/// Tailwind 색상 토큰(예: `white/90`, `[#141416]/95`, `apple-blue/20`, `indigo-500/20`)을 GPUI `Rgba`로 변환합니다.
pub fn parse_color_token(token: &str) -> Option<Rgba> {
    let (base, alpha_override) = match token.rsplit_once('/') {
        Some((lhs, rhs)) => {
            let pct = parse_opacity_percent(rhs)?;
            (lhs, Some(pct))
        }
        None => (token, None),
    };

    let (r, g, b, default_a) = parse_base_rgb(base)?;
    let a = alpha_override.unwrap_or(default_a);
    let packed = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32);
    Some(rgba(packed))
}

fn parse_opacity_percent(raw: &str) -> Option<u8> {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let f: f32 = inner.parse().ok()?;
        return Some((f.clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    let pct: f32 = trimmed.parse().ok()?;
    Some(((pct.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u8)
}

fn parse_hex_color(hex_str: &str) -> Option<(u8, u8, u8, u8)> {
    let hex = hex_str.trim().strip_prefix('#')?;
    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some((r, g, b, 0xff))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some((r, g, b, 0xff))
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some((r, g, b, a))
        }
        _ => None,
    }
}

fn parse_base_rgb(base: &str) -> Option<(u8, u8, u8, u8)> {
    if let Some(inner) = base.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        if inner.starts_with('#') {
            return parse_hex_color(inner);
        }
        if let Some(var_name) = inner.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
            return parse_css_var(var_name.trim());
        }
    }

    match base {
        // 기본 색상
        "transparent" => Some((0, 0, 0, 0)),
        "white" => Some((255, 255, 255, 255)),
        "black" => Some((0, 0, 0, 255)),

        // Vesper @theme 시맨틱 토큰 (RGB 28, 28, 31 = #1C1C1F)
        "glass-base" => Some((0x1c, 0x1c, 0x1f, 0xff)),
        "select-bg" => Some((0x27, 0x26, 0x2b, 0xff)),
        "panel-dark" => Some((0x10, 0x10, 0x13, 0xff)),
        "panel-card" => Some((0x09, 0x09, 0x0a, 0xff)),
        "popover-bg" => Some((0x0b, 0x0a, 0x0e, 0xff)),
        "modal-bg" => Some((0x0d, 0x0d, 0x0f, 0xff)),
        "apple-blue" => Some((0x0a, 0x84, 0xff, 0xff)),
        "brand-orange" => Some((0xff, 0x5a, 0x00, 0xff)),
        "brand-red" => Some((0xff, 0x3b, 0x30, 0xff)),
        "brand-green" => Some((0x34, 0xc7, 0x59, 0xff)),
        "widget-border" => Some((0xff, 0xff, 0xff, 0x1a)),

        // Tailwind 표준 팔레트
        "gray-200" => Some((0xe5, 0xe7, 0xeb, 0xff)),
        "gray-400" => Some((0x9c, 0xa3, 0xaf, 0xff)),

        "zinc-400" => Some((0xa1, 0xa1, 0xaa, 0xff)),
        "zinc-800" => Some((0x27, 0x27, 0x2a, 0xff)),
        "zinc-900" => Some((0x18, 0x18, 0x1b, 0xff)),
        "zinc-950" => Some((0x09, 0x09, 0x0b, 0xff)),

        "blue-300" => Some((0x93, 0xc5, 0xfd, 0xff)),
        "blue-400" => Some((0x60, 0xa5, 0xfa, 0xff)),
        "blue-500" => Some((0x3b, 0x82, 0xf6, 0xff)),

        "indigo-400" => Some((0x81, 0x8c, 0xf8, 0xff)),
        "indigo-500" => Some((0x63, 0x66, 0xf1, 0xff)),

        "cyan-400" => Some((0x22, 0xd3, 0xee, 0xff)),
        "cyan-500" => Some((0x06, 0xb6, 0xd4, 0xff)),

        "emerald-300" => Some((0x33, 0xfd, 0x9d, 0xff)),
        "emerald-400" => Some((0x00, 0xfc, 0x85, 0xff)),
        "emerald-500" => Some((0x00, 0xd9, 0x72, 0xff)),

        "green-400" => Some((0x4a, 0xde, 0x80, 0xff)),
        "green-500" => Some((0x22, 0xc5, 0x5e, 0xff)),

        "yellow-400" => Some((0xfa, 0xcc, 0x15, 0xff)),
        "yellow-500" => Some((0xea, 0xb3, 0x08, 0xff)),

        "amber-100" => Some((0xfe, 0xf3, 0xc7, 0xff)),
        "amber-200" => Some((0xfd, 0xe6, 0x8a, 0xff)),
        "amber-400" => Some((0xfb, 0xbf, 0x24, 0xff)),
        "amber-500" => Some((0xf5, 0x9e, 0x0b, 0xff)),

        "red-300" => Some((0xfc, 0xa5, 0xa5, 0xff)),
        "red-400" => Some((0xf8, 0x71, 0x71, 0xff)),
        "red-500" => Some((0xef, 0x44, 0x44, 0xff)),

        "rose-300" => Some((0xfd, 0xa4, 0xaf, 0xff)),
        "rose-400" => Some((0xfb, 0x71, 0x85, 0xff)),
        "rose-500" => Some((0xf4, 0x3f, 0x5e, 0xff)),

        "pink-200" => Some((0xfb, 0xcf, 0xe8, 0xff)),
        "pink-300" => Some((0xf9, 0xa8, 0xd4, 0xff)),
        "pink-400" => Some((0xf4, 0x72, 0xb6, 0xff)),
        "pink-500" => Some((0xec, 0x48, 0x99, 0xff)),

        "sky-200" => Some((0xba, 0xe6, 0xfd, 0xff)),
        "sky-300" => Some((0x7d, 0xd3, 0xfc, 0xff)),
        "sky-400" => Some((0x38, 0xbd, 0xf8, 0xff)),
        "sky-500" => Some((0x0e, 0xa5, 0xe9, 0xff)),

        "purple-400" => Some((0xc0, 0x84, 0xfc, 0xff)),
        _ => None,
    }
}

fn parse_css_var(var_name: &str) -> Option<(u8, u8, u8, u8)> {
    match var_name {
        "--color-glass-base" => Some((0x1c, 0x1c, 0x1e, 0xff)),
        "--color-brand-orange" => Some((0xff, 0x5a, 0x00, 0xff)),
        "--color-brand-red" => Some((0xff, 0x3b, 0x30, 0xff)),
        "--color-brand-green" => Some((0x34, 0xc7, 0x59, 0xff)),
        "--color-widget-border" => Some((0xff, 0xff, 0xff, 0x1a)),
        "--color-text-primary" => Some((0xff, 0xff, 0xff, 0xe6)),
        "--color-text-secondary" => Some((0xff, 0xff, 0xff, 0x80)),
        "--color-text-tertiary" => Some((0xff, 0xff, 0xff, 0x4d)),
        _ => None,
    }
}
