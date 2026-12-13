//! Tailwind 유틸리티 문자열을 GPUI `Styled` 체이닝으로 적용하는 순수 Rust 파서입니다.
//!
//! 2-패스 해석으로 `bg-gradient-to-* from-* to-*` GPU 선형 그라데이션, CSS Grid,
//! 분수·퍼센트 폭(`w-1/2`, `w-[60%]`), 타이포그래피, `translate-x/y-*`,
//! 컬러 필터(`brightness-*`, `grayscale`, `saturate-*`) 및 `shadow-[...]`를 지원합니다.

use gpui::{FontWeight, Rgba, Styled, px, relative};

use crate::colors::parse_color_token;
use crate::effects::{build_linear_gradient, parse_gradient_direction, parse_shadow_token};
use crate::filter::TwFilter;

/// Tailwind 길이 스케일(`0`, `0.5`, `1`, `1.5`, `2`, `3`, ..., `[14.5px]`)을 px 단위로 변환합니다.
pub fn parse_length_px(raw: &str) -> Option<f32> {
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let num = inner.strip_suffix("px").unwrap_or(inner);
        return num.parse::<f32>().ok();
    }
    match raw {
        "px" => Some(1.0),
        "0" => Some(0.0),
        "0.5" => Some(2.0),
        "1" => Some(4.0),
        "1.5" => Some(6.0),
        "2" => Some(8.0),
        "2.5" => Some(10.0),
        "3" => Some(12.0),
        "3.5" => Some(14.0),
        "4" => Some(16.0),
        "5" => Some(20.0),
        "6" => Some(24.0),
        "7" => Some(28.0),
        "8" => Some(32.0),
        "9" => Some(36.0),
        "10" => Some(40.0),
        "11" => Some(44.0),
        "12" => Some(48.0),
        "14" => Some(56.0),
        "16" => Some(64.0),
        "20" => Some(80.0),
        "24" => Some(96.0),
        "28" => Some(112.0),
        "32" => Some(128.0),
        "36" => Some(144.0),
        "40" => Some(160.0),
        "44" => Some(176.0),
        "48" => Some(192.0),
        "56" => Some(224.0),
        "64" => Some(256.0),
        "72" => Some(288.0),
        "80" => Some(320.0),
        "96" => Some(384.0),
        _ => raw.parse::<f32>().ok().map(|units| units * 4.0),
    }
}

/// 분수(`1/2`, `2/3`, `3/4`, `5/12`) 또는 임의 퍼센트(`[50%]`)를 `0.0..=1.0` 비율로 변환합니다.
pub fn parse_fraction_ratio(raw: &str) -> Option<f32> {
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix("%]")) {
        return inner.parse::<f32>().ok().map(|p| (p / 100.0).clamp(0.0, 10.0));
    }
    let (num_s, den_s) = raw.split_once('/')?;
    let num = num_s.parse::<f32>().ok()?;
    let den = den_s.parse::<f32>().ok()?;
    if den <= 0.0 {
        return None;
    }
    Some(num / den)
}

/// 공백으로 구분된 전체 Tailwind 클래스 문자열을 2-패스로 해석해 요소에 적용합니다.
pub fn apply_classes<E: Styled>(mut el: E, classes: &str) -> E {
    let mut grad_angle: Option<f32> = None;
    let mut grad_from: Option<Rgba> = None;
    let mut grad_to: Option<Rgba> = None;
    let mut filter = TwFilter::default();

    // 1패스: 필터 및 그라데이션 메타데이터 수집
    for cls in classes.split_whitespace() {
        if filter.apply_token(cls) {
            continue;
        }
        if let Some(angle) = parse_gradient_direction(cls) {
            grad_angle = Some(angle);
        } else if let Some(rest) = cls.strip_prefix("from-") {
            if let Some(c) = parse_color_token(rest) {
                grad_from = Some(c);
            }
        } else if let Some(rest) = cls.strip_prefix("to-") {
            if let Some(c) = parse_color_token(rest) {
                grad_to = Some(c);
            }
        }
    }

    // 2패스: 일반 유틸리티 적용 (색상에 filter 자동 반영)
    for cls in classes.split_whitespace() {
        if cls.starts_with("bg-gradient-to-") || cls.starts_with("from-") || cls.starts_with("to-") {
            continue;
        }
        el = apply_class_with_filter(el, cls, filter);
    }

    if let (Some(angle), Some(from), Some(to)) = (grad_angle, grad_from, grad_to) {
        let from_f = filter.transform_rgba(from);
        let to_f = filter.transform_rgba(to);
        el = el.bg(build_linear_gradient(angle, from_f, to_f));
    }

    el
}

/// 단일 Tailwind 클래스를 GPUI 요소에 적용합니다.
pub fn apply_class<E: Styled>(el: E, cls: &str) -> E {
    apply_class_with_filter(el, cls, TwFilter::default())
}

fn apply_class_with_filter<E: Styled>(el: E, cls: &str, filter: TwFilter) -> E {
    if let Some(shadows) = parse_shadow_token(cls) {
        return el.shadow(shadows);
    }

    match cls {
        // Display / Flex / Grid
        "flex" => return el.flex(),
        "flex-col" => return el.flex_col(),
        "flex-row" => return el.flex_row(),
        "flex-wrap" => return el.flex_wrap(),
        "flex-nowrap" => return el.flex_nowrap(),
        "flex-1" => return el.flex_1(),
        "flex-auto" => return el.flex_auto(),
        "flex-none" => return el.flex_none(),
        "grow" => return el.flex_grow(),
        "shrink" => return el.flex_shrink(),
        "shrink-0" => return el.flex_shrink_0(),
        "grid" => return el.grid(),
        "col-span-full" => return el.col_span_full(),
        "row-span-full" => return el.row_span_full(),
        "hidden" => return el.invisible(),
        "visible" => return el.visible(),
        "items-center" => return el.items_center(),
        "items-start" => return el.items_start(),
        "items-end" => return el.items_end(),
        "items-baseline" => return el.items_baseline(),
        "justify-between" => return el.justify_between(),
        "justify-around" => return el.justify_around(),
        "justify-center" => return el.justify_center(),
        "justify-start" => return el.justify_start(),
        "justify-end" => return el.justify_end(),

        // Positioning
        "relative" => return el.relative(),
        "absolute" => return el.absolute(),
        "inset-0" => return el.inset_0(),
        "top-0" => return el.top_0(),
        "bottom-0" => return el.bottom_0(),
        "left-0" => return el.left_0(),
        "right-0" => return el.right_0(),
        "top-full" => return el.top_full(),

        // Sizing & Overflow
        "w-full" => return el.w_full(),
        "h-full" => return el.h_full(),
        "size-full" => return el.size_full(),
        "min-w-0" => return el.min_w_0(),
        "min-h-0" => return el.min_h_0(),
        "max-w-full" => return el.max_w_full(),
        "max-h-full" => return el.max_h_full(),
        "overflow-hidden" => return el.overflow_hidden(),
        "overflow-x-hidden" => return el.overflow_x_hidden(),
        "overflow-y-hidden" => return el.overflow_y_hidden(),
        "whitespace-nowrap" => return el.whitespace_nowrap(),
        "truncate" => return el.overflow_hidden().whitespace_nowrap(),

        // Border width & style
        "border" => return el.border_1(),
        "border-0" => return el.border_0(),
        "border-2" => return el.border_2(),
        "border-4" => return el.border_4(),
        "border-8" => return el.border_8(),
        "border-t" => return el.border_t_1(),
        "border-b" => return el.border_b_1(),
        "border-l" => return el.border_l_1(),
        "border-r" => return el.border_r_1(),
        "border-dashed" => return el.border_dashed(),

        // Radius
        "rounded-none" => return el.rounded_none(),
        "rounded-sm" => return el.rounded_sm(),
        "rounded" | "rounded-md" => return el.rounded_md(),
        "rounded-lg" => return el.rounded_lg(),
        "rounded-xl" => return el.rounded_xl(),
        "rounded-2xl" => return el.rounded_2xl(),
        "rounded-3xl" => return el.rounded_3xl(),
        "rounded-full" => return el.rounded_full(),

        // Typography family, style, decoration, weight & sizes
        "font-sans" => return el.font_family("Segoe UI Variable"),
        "font-mono" => return el.font_family("Consolas"),
        "font-serif" => return el.font_family("Georgia"),
        "italic" => return el.italic(),
        "underline" => return el.underline(),
        "line-through" => return el.line_through(),
        "font-thin" => return el.font_weight(FontWeight::THIN),
        "font-light" => return el.font_weight(FontWeight::LIGHT),
        "font-normal" => return el.font_weight(FontWeight::NORMAL),
        "font-medium" => return el.font_weight(FontWeight::MEDIUM),
        "font-semibold" => return el.font_weight(FontWeight::SEMIBOLD),
        "font-bold" => return el.font_weight(FontWeight::BOLD),
        "font-extrabold" => return el.font_weight(FontWeight::EXTRA_BOLD),
        "font-black" => return el.font_weight(FontWeight::BLACK),
        "text-xs" => return el.text_size(px(12.0)),
        "text-sm" => return el.text_size(px(14.0)),
        "text-base" => return el.text_size(px(16.0)),
        "text-lg" => return el.text_size(px(18.0)),
        "text-xl" => return el.text_size(px(20.0)),
        "text-2xl" => return el.text_size(px(24.0)),
        "text-3xl" => return el.text_size(px(30.0)),
        "text-4xl" => return el.text_size(px(36.0)),
        "text-left" => return el.text_left(),
        "text-center" => return el.text_center(),
        "text-right" => return el.text_right(),

        // Line height presets
        "leading-none" => return el.line_height(relative(1.0)),
        "leading-tight" => return el.line_height(relative(1.25)),
        "leading-snug" => return el.line_height(relative(1.375)),
        "leading-normal" => return el.line_height(relative(1.5)),
        "leading-relaxed" => return el.line_height(relative(1.625)),
        "leading-loose" => return el.line_height(relative(2.0)),

        // Cursor & Standard Shadows
        "cursor-pointer" => return el.cursor_pointer(),
        "cursor-text" => return el.cursor_text(),
        "cursor-grab" => return el.cursor_grab(),
        "cursor-grabbing" => return el.cursor_grabbing(),
        "cursor-default" => return el.cursor_default(),
        "cursor-not-allowed" => return el.cursor_not_allowed(),
        "cursor-move" => return el.cursor_move(),
        "cursor-ew-resize" => return el.cursor_ew_resize(),
        "cursor-ns-resize" => return el.cursor_ns_resize(),
        "shadow-sm" => return el.shadow_sm(),
        "shadow-md" => return el.shadow_md(),
        "shadow-lg" => return el.shadow_lg(),
        "shadow-xl" => return el.shadow_xl(),
        "shadow-2xl" => return el.shadow_2xl(),
        _ => {}
    }

    // CSS Grid 동적 컬럼/로우/스팬
    if let Some(rest) = cls.strip_prefix("grid-cols-") {
        if let Ok(n) = rest.parse::<u16>() {
            return el.grid_cols(n);
        }
    } else if let Some(rest) = cls.strip_prefix("grid-rows-") {
        if let Ok(n) = rest.parse::<u16>() {
            return el.grid_rows(n);
        }
    } else if let Some(rest) = cls.strip_prefix("col-span-") {
        if let Ok(n) = rest.parse::<u16>() {
            return el.col_span(n);
        }
    } else if let Some(rest) = cls.strip_prefix("row-span-") {
        if let Ok(n) = rest.parse::<u16>() {
            return el.row_span(n);
        }
    }

    // CSS Transform (translate-x/y-*, -translate-x/y-*)
    if let Some(rest) = cls.strip_prefix("translate-x-") {
        if let Some(v) = parse_length_px(rest) {
            return el.relative().left(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("-translate-x-") {
        if let Some(v) = parse_length_px(rest) {
            return el.relative().left(px(-v));
        }
    } else if let Some(rest) = cls.strip_prefix("translate-y-") {
        if let Some(v) = parse_length_px(rest) {
            return el.relative().top(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("-translate-y-") {
        if let Some(v) = parse_length_px(rest) {
            return el.relative().top(px(-v));
        }
    }

    // 색상 & 타이포그래피 & 간격 & 크기 동적 클래스
    if let Some(rest) = cls.strip_prefix("bg-") {
        if let Some(color) = parse_color_token(rest) {
            return el.bg(filter.transform_rgba(color));
        }
    } else if let Some(rest) = cls.strip_prefix("border-") {
        if let Some(color) = parse_color_token(rest) {
            return el.border_color(filter.transform_rgba(color));
        }
    } else if let Some(rest) = cls.strip_prefix("text-") {
        if rest.starts_with('[') && rest.ends_with("px]") {
            if let Some(size_px) = parse_length_px(rest) {
                return el.text_size(px(size_px));
            }
        }
        if let Some(color) = parse_color_token(rest) {
            return el.text_color(filter.transform_rgba(color));
        }
    } else if let Some(rest) = cls.strip_prefix("leading-") {
        if let Some(v) = parse_length_px(rest) {
            return el.line_height(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("gap-x-") {
        if let Some(v) = parse_length_px(rest) {
            return el.gap_x(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("gap-y-") {
        if let Some(v) = parse_length_px(rest) {
            return el.gap_y(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("gap-") {
        if let Some(v) = parse_length_px(rest) {
            return el.gap(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("p-") {
        if let Some(v) = parse_length_px(rest) {
            return el.p(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("px-") {
        if let Some(v) = parse_length_px(rest) {
            return el.px(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("py-") {
        if let Some(v) = parse_length_px(rest) {
            return el.py(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("pt-") {
        if let Some(v) = parse_length_px(rest) {
            return el.pt(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("pb-") {
        if let Some(v) = parse_length_px(rest) {
            return el.pb(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("pl-") {
        if let Some(v) = parse_length_px(rest) {
            return el.pl(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("pr-") {
        if let Some(v) = parse_length_px(rest) {
            return el.pr(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("m-") {
        if let Some(v) = parse_length_px(rest) {
            return el.m(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("mx-") {
        if let Some(v) = parse_length_px(rest) {
            return el.mx(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("my-") {
        if let Some(v) = parse_length_px(rest) {
            return el.my(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("mt-") {
        if let Some(v) = parse_length_px(rest) {
            return el.mt(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("mb-") {
        if let Some(v) = parse_length_px(rest) {
            return el.mb(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("ml-") {
        if let Some(v) = parse_length_px(rest) {
            return el.ml(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("mr-") {
        if let Some(v) = parse_length_px(rest) {
            return el.mr(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("w-") {
        if let Some(ratio) = parse_fraction_ratio(rest) {
            return el.w(relative(ratio));
        }
        if let Some(v) = parse_length_px(rest) {
            return el.w(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("h-") {
        if let Some(ratio) = parse_fraction_ratio(rest) {
            return el.h(relative(ratio));
        }
        if let Some(v) = parse_length_px(rest) {
            return el.h(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("max-w-") {
        if let Some(ratio) = parse_fraction_ratio(rest) {
            return el.max_w(relative(ratio));
        }
        if let Some(v) = parse_length_px(rest) {
            return el.max_w(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("max-h-") {
        if let Some(ratio) = parse_fraction_ratio(rest) {
            return el.max_h(relative(ratio));
        }
        if let Some(v) = parse_length_px(rest) {
            return el.max_h(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("min-w-") {
        if let Some(v) = parse_length_px(rest) {
            return el.min_w(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("min-h-") {
        if let Some(v) = parse_length_px(rest) {
            return el.min_h(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("size-") {
        if let Some(v) = parse_length_px(rest) {
            return el.size(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("top-") {
        if let Some(v) = parse_length_px(rest) {
            return el.top(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("bottom-") {
        if let Some(v) = parse_length_px(rest) {
            return el.bottom(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("left-") {
        if let Some(v) = parse_length_px(rest) {
            return el.left(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("right-") {
        if let Some(v) = parse_length_px(rest) {
            return el.right(px(v));
        }
    } else if let Some(rest) = cls.strip_prefix("opacity-") {
        if let Ok(pct) = rest.parse::<f32>() {
            return el.opacity((pct / 100.0).clamp(0.0, 1.0));
        }
    }

    el
}
