//! GPUI 네이티브 `AnimationExt` 기반 Tailwind 애니메이션(`animate-spin`, `animate-pulse`,
//! `animate-bounce`) 및 자동 보간 트랜지션(`transition-*`, `duration-*`) 모듈입니다.

use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt, ElementId, Rgba, Styled, Svg, Transformation,
    bounce, ease_in_out, pulsating_between, px, radians,
};

/// 파싱된 Tailwind 애니메이션 종류입니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwAnimationKind {
    None,
    Spin,
    Pulse,
    Bounce,
}

/// 파싱된 Tailwind 트랜지션 스펙입니다 (`transition-colors duration-200`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionSpec {
    pub enabled: bool,
    pub duration_ms: u64,
}

impl Default for TransitionSpec {
    fn default() -> Self {
        Self {
            enabled: false,
            duration_ms: 150,
        }
    }
}

/// 클래스 문자열에서 `animate-*` 종류를 추출합니다.
pub fn parse_animation_kind(classes: &str) -> TwAnimationKind {
    for cls in classes.split_whitespace() {
        match cls {
            "animate-none" => return TwAnimationKind::None,
            "animate-spin" => return TwAnimationKind::Spin,
            "animate-pulse" => return TwAnimationKind::Pulse,
            "animate-bounce" => return TwAnimationKind::Bounce,
            _ => {}
        }
    }
    TwAnimationKind::None
}

/// 클래스 문자열에서 `transition-*` 및 `duration-*` 스펙을 추출합니다.
pub fn parse_transition_spec(classes: &str) -> TransitionSpec {
    let mut spec = TransitionSpec::default();
    for cls in classes.split_whitespace() {
        match cls {
            "transition" | "transition-all" | "transition-colors" | "transition-opacity"
            | "transition-transform" => {
                spec.enabled = true;
            }
            "transition-none" => {
                spec.enabled = false;
            }
            _ => {
                if let Some(rest) = cls.strip_prefix("duration-") {
                    let num = rest
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix("ms]"))
                        .unwrap_or(rest);
                    if let Ok(ms) = num.parse::<u64>() {
                        spec.duration_ms = ms;
                    }
                }
            }
        }
    }
    spec
}

/// 두 `f32` 값을 진행률 `t (0.0..=1.0)`로 선형 보간합니다.
pub fn lerp_f32(from: f32, to: f32, t: f32) -> f32 {
    let k = t.clamp(0.0, 1.0);
    from + (to - from) * k
}

/// 두 `Rgba` 색상을 진행률 `t (0.0..=1.0)`로 선형 보간합니다.
pub fn lerp_rgba(from: Rgba, to: Rgba, t: f32) -> Rgba {
    let k = t.clamp(0.0, 1.0);
    Rgba {
        r: lerp_f32(from.r, to.r, k),
        g: lerp_f32(from.g, to.g, k),
        b: lerp_f32(from.b, to.b, k),
        a: lerp_f32(from.a, to.a, k),
    }
}

/// 일반 GPUI `Styled` 요소에 `animate-pulse` / `animate-bounce` 네이티브 애니메이션을 적용합니다.
pub fn tw_animate<E>(el: E, id: impl Into<ElementId>, classes: &str) -> AnimationElement<E>
where
    E: Styled + AnimationExt + 'static,
{
    let kind = parse_animation_kind(classes);
    let spec = parse_transition_spec(classes);
    match kind {
        TwAnimationKind::Pulse => {
            let dur = if spec.duration_ms != 150 {
                Duration::from_millis(spec.duration_ms)
            } else {
                Duration::from_millis(2000)
            };
            el.with_animation(
                id,
                Animation::new(dur)
                    .repeat()
                    .with_easing(pulsating_between(0.4, 1.0)),
                |el, delta| el.opacity(delta),
            )
        }
        TwAnimationKind::Bounce => {
            let dur = if spec.duration_ms != 150 {
                Duration::from_millis(spec.duration_ms)
            } else {
                Duration::from_millis(1000)
            };
            el.with_animation(
                id,
                Animation::new(dur).repeat().with_easing(bounce(ease_in_out)),
                |el, delta| el.relative().top(px(-8.0 * delta)),
            )
        }
        _ => el.with_animation(id, Animation::new(Duration::from_millis(1)), |el, _| el),
    }
}

/// GPUI `Svg` 아이콘에 `animate-spin` 360도 연속 회전 애니메이션을 적용합니다.
pub fn tw_animate_svg(svg_el: Svg, id: impl Into<ElementId>, classes: &str) -> AnimationElement<Svg> {
    let kind = parse_animation_kind(classes);
    let spec = parse_transition_spec(classes);
    match kind {
        TwAnimationKind::Spin => {
            let dur = if spec.duration_ms != 150 {
                Duration::from_millis(spec.duration_ms)
            } else {
                Duration::from_millis(1000)
            };
            svg_el.with_animation(id, Animation::new(dur).repeat(), |el, delta| {
                el.with_transformation(Transformation::rotate(radians(
                    delta * std::f32::consts::TAU,
                )))
            })
        }
        _ => tw_animate(svg_el, id, classes),
    }
}

/// 배경색을 `from`에서 `to`로 지정된 `duration-*` 동안 부드럽게 보간하는 트랜지션 래퍼입니다.
pub fn tw_transition_bg<E>(
    el: E,
    id: impl Into<ElementId>,
    from: Rgba,
    to: Rgba,
    classes: &str,
) -> AnimationElement<E>
where
    E: Styled + AnimationExt + 'static,
{
    let spec = parse_transition_spec(classes);
    let dur = Duration::from_millis(spec.duration_ms.max(1));
    el.with_animation(
        id,
        Animation::new(dur).with_easing(ease_in_out),
        move |el, delta| el.bg(lerp_rgba(from, to, delta)),
    )
}

/// 투명도를 `from`에서 `to`로 부드럽게 보간하는 트랜지션 래퍼입니다.
pub fn tw_transition_opacity<E>(
    el: E,
    id: impl Into<ElementId>,
    from: f32,
    to: f32,
    classes: &str,
) -> AnimationElement<E>
where
    E: Styled + AnimationExt + 'static,
{
    let spec = parse_transition_spec(classes);
    let dur = Duration::from_millis(spec.duration_ms.max(1));
    el.with_animation(
        id,
        Animation::new(dur).with_easing(ease_in_out),
        move |el, delta| el.opacity(lerp_f32(from, to, delta)),
    )
}
