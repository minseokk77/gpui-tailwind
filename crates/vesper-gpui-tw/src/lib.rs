//! # vesper-gpui-tw
//!
//! WebView2 없이 Tailwind CSS 유틸리티(Flex/Grid, 타이포그래피, 분수 폭, 상태 접두사,
//! 반응형·다크모드, Transform, 필터, 애니메이션·트랜지션, 의사 요소·셀렉터, OS별 백드롭 블러,
//! 컴파일 타임 `tw!()` 매크로)를 GPUI에 직접 적용하는 순수 Rust 라이브러리입니다.

extern crate self as vesper_gpui_tw;

pub mod backdrop;
pub mod colors;
pub mod effects;
pub mod filter;
pub mod interactive;
pub mod motion;
pub mod parser;
pub mod pseudo;

use gpui::{Rgba, Styled};

/// 모든 GPUI `Styled` 요소에 `.tw("...")` Tailwind 클래스 체이닝과 `.tw_glow(...)`를 제공하는 확장 트레이트입니다.
pub trait TwStyled: Styled + Sized {
    /// 공백으로 구분된 Tailwind 유틸리티 클래스 목록을 적용합니다 (`bg-gradient-to-* from-* to-*`, `grid-cols-*`, `w-1/2`, `brightness-*`, `shadow-[...]` 포함).
    fn tw(self, classes: &str) -> Self {
        parser::apply_classes(self, classes)
    }

    /// 지정된 색상과 블러 반경의 네이티브 GPU 글로우 섀도우를 적용합니다.
    fn tw_glow(self, color: Rgba, blur_px: f32) -> Self {
        self.shadow(vec![effects::glow_shadow(color, blur_px)])
    }
}

impl<T: Styled + Sized> TwStyled for T {}

pub use backdrop::{
    BackdropCaptureBackend, BlurredSnapshot, FallbackBackdropBackend, backdrop_blur_layer,
    capture_window_blur, capture_window_blur_snapshot, capture_window_blur_with_backend,
    parse_backdrop_blur_radius, rounded_backdrop_blur_layer,
};
#[cfg(windows)]
pub use backdrop::Win32BackdropBackend;
pub use colors::parse_color_token;
pub use effects::{build_linear_gradient, glow_shadow, parse_shadow_token};
pub use filter::{TwFilter, TwSvgTransform, TwTransform};
pub use interactive::{
    ClassifiedClasses, TwContext, TwInteractive, TwResponsive, TwStatefulInteractive,
    classify_classes,
};
pub use motion::{
    TransitionSpec, TwAnimationKind, lerp_f32, lerp_rgba, parse_animation_kind,
    parse_transition_spec, tw_animate, tw_animate_svg, tw_transition_bg, tw_transition_opacity,
};
pub use pseudo::{
    PseudoSplit, TwItemState, TwSelector, resolve_item_classes, split_pseudo_elements, tw_div,
};
pub use vesper_gpui_tw_macros::{tw, tw_validate};

#[cfg(test)]
mod tests {
    use gpui::{InteractiveElement, StatefulInteractiveElement, Styled, div};

    use super::*;

    #[test]
    fn parses_hex_and_opacity_tokens() {
        let solid = parse_color_token("[#141416]").expect("hex 색상 파싱 성공");
        assert!((solid.a - 1.0).abs() < 1e-3);

        let alpha = parse_color_token("white/50").expect("알파 토큰 파싱 성공");
        assert!((alpha.a - 0.5).abs() < 0.02);

        let theme = parse_color_token("indigo-500/20").expect("인디고 알파 토큰 파싱 성공");
        assert!((theme.a - 0.2).abs() < 0.02);

        let cyan = parse_color_token("cyan-500/20").expect("시안 알파 토큰 파싱 성공");
        assert!((cyan.a - 0.2).abs() < 0.02);
    }

    #[test]
    fn parses_css_theme_variables() {
        assert!(parse_color_token("[var(--color-glass-base)]").is_some());
        assert!(parse_color_token("[var(--color-text-primary)]").is_some());
    }

    #[test]
    fn parses_length_scales_fractions_and_arbitrary_px() {
        assert_eq!(parser::parse_length_px("3.5"), Some(14.0));
        assert_eq!(parser::parse_length_px("44"), Some(176.0));
        assert_eq!(parser::parse_length_px("32"), Some(128.0));
        assert_eq!(parser::parse_length_px("[17.5px]"), Some(17.5));
        assert_eq!(parser::parse_length_px("px"), Some(1.0));

        assert!((parser::parse_fraction_ratio("1/2").unwrap() - 0.5).abs() < 1e-4);
        assert!((parser::parse_fraction_ratio("2/3").unwrap() - (2.0 / 3.0)).abs() < 1e-4);
        assert!((parser::parse_fraction_ratio("[75%]").unwrap() - 0.75).abs() < 1e-4);
    }

    #[test]
    fn parses_arbitrary_and_semantic_glow_shadows() {
        let semantic = parse_shadow_token("shadow-glow-blue").expect("시맨틱 블루 글로우");
        assert_eq!(semantic.len(), 1);

        let arb = parse_shadow_token("shadow-[0_0_20px_rgba(10,132,255,0.15)]")
            .expect("임의 RGBA 글로우 파싱");
        assert_eq!(arb.len(), 1);
    }

    #[test]
    fn classifies_interactive_responsive_and_dark_prefixes() {
        let desktop_dark = TwContext::new(1280.0, true);
        let c = classify_classes(
            "group/card bg-white dark:bg-zinc-900 sm:flex-row lg:grid-cols-4 hover:bg-zinc-800 dark:hover:text-white active:opacity-80 focus:border-blue-500 group-hover/card:underline",
            Some(&desktop_dark),
        );
        assert_eq!(c.group_name.as_deref(), Some("card"));
        assert!(c.base.contains(&"bg-zinc-900".to_string()));
        assert!(c.base.contains(&"flex-row".to_string()));
        assert!(c.base.contains(&"grid-cols-4".to_string()));
        assert!(c.hover.contains(&"bg-zinc-800".to_string()));
        assert!(c.hover.contains(&"text-white".to_string()));
        assert!(c.active.contains(&"opacity-80".to_string()));
        assert!(c.focus.contains(&"border-blue-500".to_string()));
        assert_eq!(
            c.group_hover.get("card").map(Vec::as_slice),
            Some(&["underline".to_string()][..])
        );

        let mobile_light = TwContext::new(360.0, false);
        let m = classify_classes("bg-white dark:bg-zinc-900 md:grid-cols-3", Some(&mobile_light));
        assert_eq!(m.base, vec!["bg-white".to_string()]);
    }

    #[test]
    fn parses_transform_filter_and_motion_specs() {
        let tf = TwTransform::parse("rotate-180 scale-110 -translate-x-2 translate-y-[12px]");
        assert!((tf.rotate_deg - 180.0).abs() < 1e-4);
        assert!((tf.scale.unwrap() - 1.1).abs() < 1e-4);
        assert_eq!(tf.translate_x_px, Some(-8.0));
        assert_eq!(tf.translate_y_px, Some(12.0));

        let mut flt = TwFilter::default();
        assert!(flt.apply_token("brightness-50"));
        assert!(flt.apply_token("grayscale"));
        assert!(flt.apply_token("blur-md"));
        let dimmed = flt.transform_rgba(Rgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 });
        assert!((dimmed.r - dimmed.g).abs() < 1e-4);
        assert!(dimmed.r < 0.2);

        assert_eq!(parse_animation_kind("flex animate-spin"), TwAnimationKind::Spin);
        let tr = parse_transition_spec("transition-colors duration-250");
        assert!(tr.enabled);
        assert_eq!(tr.duration_ms, 250);
        assert_eq!(parse_backdrop_blur_radius("backdrop-blur-xl"), Some(8));
    }

    #[test]
    fn resolves_pseudo_elements_and_structural_selectors() {
        let split = split_pseudo_elements(
            "relative flex before:content-[''] before:w-1 before:bg-emerald-400 after:w-2",
        );
        assert_eq!(split.main_classes, "relative flex");
        assert_eq!(split.before_classes, "w-1 bg-emerald-400");
        assert_eq!(split.after_classes, "w-2");

        let state = TwItemState::new(0, 3).with_flags(&["checked"]);
        let resolved = resolve_item_classes(
            "py-2 first:pt-0 last:pb-0 odd:bg-zinc-900 even:bg-zinc-950 has-[checked]:border-emerald-400",
            &state,
        );
        assert_eq!(resolved, "py-2 pt-0 bg-zinc-950 border-emerald-400");
    }

    #[test]
    fn compile_time_tw_macro_expands_and_validates() {
        const VALID: &str = tw_validate!("grid grid-cols-3 gap-2 w-1/2 hover:bg-zinc-800 dark:text-white");
        assert!(VALID.contains("grid-cols-3"));

        let _el = tw!(
            div().id("tw-macro-test"),
            "grid grid-cols-2 col-span-2 gap-3 p-4 w-1/2 rounded-xl border border-dashed italic underline font-mono cursor-pointer hover:bg-zinc-800 active:opacity-80"
        );
    }
}
