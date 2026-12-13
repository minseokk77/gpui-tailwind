//! 상태 접두사(`hover:`, `active:`, `focus:`, `group-hover:`, `group-active:`) 및
//! 반응형(`sm:`, `md:`, `lg:`, `xl:`, `2xl:`)·다크모드(`dark:`) 해석 모듈입니다.

use std::collections::BTreeMap;

use gpui::{InteractiveElement, SharedString, StatefulInteractiveElement, Styled};

use crate::parser::apply_classes;

/// Tailwind 표준 반응형 브레이크포인트 및 다크모드 평가 컨텍스트입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwContext {
    /// 현재 창(또는 뷰포트)의 논리 너비(px).
    pub window_width: f32,
    /// 다크 테마 활성화 여부.
    pub dark: bool,
}

impl Default for TwContext {
    fn default() -> Self {
        Self {
            window_width: 1024.0,
            dark: true,
        }
    }
}

impl TwContext {
    pub const fn new(window_width: f32, dark: bool) -> Self {
        Self { window_width, dark }
    }

    /// 반응형/테마 접두사가 현재 컨텍스트와 일치하는지 검사합니다.
    pub fn matches_variant(&self, variant: &str) -> bool {
        match variant {
            "dark" => self.dark,
            "light" => !self.dark,
            "sm" => self.window_width >= 640.0,
            "md" => self.window_width >= 768.0,
            "lg" => self.window_width >= 1024.0,
            "xl" => self.window_width >= 1280.0,
            "2xl" => self.window_width >= 1536.0,
            _ => false,
        }
    }
}

/// 인터랙션 상태별로 분류된 클래스 묶음입니다.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClassifiedClasses {
    pub base: Vec<String>,
    pub hover: Vec<String>,
    pub active: Vec<String>,
    pub focus: Vec<String>,
    /// 요소에 `group` 또는 `group/<name>` 클래스가 포함된 경우 설정됩니다.
    pub group_name: Option<String>,
    /// `group-hover:` 또는 `group-hover/<name>:` 클래스 맵 (`그룹명 -> 유틸리티 목록`).
    pub group_hover: BTreeMap<String, Vec<String>>,
    /// `group-active:` 또는 `group-active/<name>:` 클래스 맵.
    pub group_active: BTreeMap<String, Vec<String>>,
}

/// 복합 접두사(`dark:md:hover:bg-zinc-800` 등)를 현재 `TwContext` 기준으로 평가해 분류합니다.
pub fn classify_classes(classes: &str, ctx: Option<&TwContext>) -> ClassifiedClasses {
    let mut out = ClassifiedClasses::default();

    for token in classes.split_whitespace() {
        if token == "group" {
            out.group_name = Some("group".to_string());
            continue;
        }
        if let Some(name) = token.strip_prefix("group/") {
            if !name.is_empty() && !name.contains(':') {
                out.group_name = Some(name.to_string());
                continue;
            }
        }

        let segments: Vec<&str> = token.split(':').collect();
        if segments.len() == 1 {
            out.base.push(token.to_string());
            continue;
        }

        let utility = segments[segments.len() - 1];
        let prefixes = &segments[..segments.len() - 1];

        let mut active_cond = true;
        let mut state: Option<(&str, Option<&str>)> = None;

        for &p in prefixes {
            if matches!(p, "dark" | "light" | "sm" | "md" | "lg" | "xl" | "2xl") {
                if let Some(c) = ctx {
                    if !c.matches_variant(p) {
                        active_cond = false;
                        break;
                    }
                } else if p != "dark" {
                    // 컨텍스트 미제공 시 반응형 접두사는 건너뜀 (다크 기본)
                    active_cond = false;
                    break;
                }
            } else if p == "hover" || p == "active" || p == "focus" {
                state = Some((p, None));
            } else if p == "group-hover" {
                state = Some(("group-hover", Some("group")));
            } else if let Some(g) = p.strip_prefix("group-hover/") {
                state = Some(("group-hover", Some(g)));
            } else if p == "group-active" {
                state = Some(("group-active", Some("group")));
            } else if let Some(g) = p.strip_prefix("group-active/") {
                state = Some(("group-active", Some(g)));
            } else {
                // before:/after:/first: 등 별도 모듈 접두사는 여기서 무시
                active_cond = false;
                break;
            }
        }

        if !active_cond {
            continue;
        }

        match state {
            None => out.base.push(utility.to_string()),
            Some(("hover", _)) => out.hover.push(utility.to_string()),
            Some(("active", _)) => out.active.push(utility.to_string()),
            Some(("focus", _)) => out.focus.push(utility.to_string()),
            Some(("group-hover", Some(g))) => {
                out.group_hover
                    .entry(g.to_string())
                    .or_default()
                    .push(utility.to_string());
            }
            Some(("group-active", Some(g))) => {
                out.group_active
                    .entry(g.to_string())
                    .or_default()
                    .push(utility.to_string());
            }
            _ => {}
        }
    }

    out
}

/// 반응형·다크모드 컨텍스트를 적용하는 확장 트레이트입니다.
pub trait TwResponsive: Styled + Sized {
    /// `dark:`, `sm:`, `md:`, `lg:`, `xl:`, `2xl:` 접두사를 평가해 스타일을 적용합니다.
    fn tw_ctx(self, classes: &str, ctx: &TwContext) -> Self {
        let classified = classify_classes(classes, Some(ctx));
        let joined = classified.base.join(" ");
        apply_classes(self, &joined)
    }
}

impl<T: Styled + Sized> TwResponsive for T {}

/// `InteractiveElement` 요소(`div()`)에 `hover:`, `focus:`, `group-hover:`를
/// 네이티브 GPUI 스타일 리파인먼트로 일괄 적용하는 확장 트레이트입니다.
pub trait TwInteractive: Styled + InteractiveElement + Sized {
    /// 상태 접두사가 포함된 Tailwind 클래스를 적용합니다 (`hover:`, `focus:`, `group-hover:`).
    fn tw_interactive(self, classes: &str) -> Self {
        apply_interactive(self, classes, None)
    }

    /// 반응형·다크모드 컨텍스트와 상태 접두사를 함께 평가해 적용합니다.
    fn tw_interactive_ctx(self, classes: &str, ctx: &TwContext) -> Self {
        apply_interactive(self, classes, Some(ctx))
    }
}

impl<T: Styled + InteractiveElement + Sized> TwInteractive for T {}

/// `StatefulInteractiveElement` 요소(`div().id(...)`)에 `active:`, `group-active:`까지 포함해
/// 모든 상태 접두사를 적용하는 확장 트레이트입니다.
pub trait TwStatefulInteractive: Styled + StatefulInteractiveElement + Sized {
    /// `hover:`, `active:`, `focus:`, `group-hover:`, `group-active:` 전체를 적용합니다.
    fn tw_stateful(self, classes: &str) -> Self {
        apply_stateful_interactive(self, classes, None)
    }

    /// 반응형·다크모드 컨텍스트와 함께 모든 상태 접두사를 적용합니다.
    fn tw_stateful_ctx(self, classes: &str, ctx: &TwContext) -> Self {
        apply_stateful_interactive(self, classes, Some(ctx))
    }
}

impl<T: Styled + StatefulInteractiveElement + Sized> TwStatefulInteractive for T {}

fn apply_interactive<E: Styled + InteractiveElement>(
    mut el: E,
    classes: &str,
    ctx: Option<&TwContext>,
) -> E {
    let classified = classify_classes(classes, ctx);

    if let Some(group) = classified.group_name {
        el = el.group(SharedString::from(group));
    }
    if !classified.base.is_empty() {
        let joined = classified.base.join(" ");
        el = apply_classes(el, &joined);
    }
    if !classified.hover.is_empty() {
        let joined = classified.hover.join(" ");
        el = el.hover(move |s| apply_classes(s, &joined));
    }
    if !classified.focus.is_empty() {
        let joined = classified.focus.join(" ");
        el = el.focus(move |s| apply_classes(s, &joined));
    }
    for (group, list) in classified.group_hover {
        let joined = list.join(" ");
        el = el.group_hover(SharedString::from(group), move |s| apply_classes(s, &joined));
    }

    el
}

fn apply_stateful_interactive<E: Styled + StatefulInteractiveElement>(
    mut el: E,
    classes: &str,
    ctx: Option<&TwContext>,
) -> E {
    let classified = classify_classes(classes, ctx);

    if let Some(group) = classified.group_name {
        el = el.group(SharedString::from(group));
    }
    if !classified.base.is_empty() {
        let joined = classified.base.join(" ");
        el = apply_classes(el, &joined);
    }
    if !classified.hover.is_empty() {
        let joined = classified.hover.join(" ");
        el = el.hover(move |s| apply_classes(s, &joined));
    }
    if !classified.active.is_empty() {
        let joined = classified.active.join(" ");
        el = el.active(move |s| apply_classes(s, &joined));
    }
    if !classified.focus.is_empty() {
        let joined = classified.focus.join(" ");
        el = el.focus(move |s| apply_classes(s, &joined));
    }
    for (group, list) in classified.group_hover {
        let joined = list.join(" ");
        el = el.group_hover(SharedString::from(group), move |s| apply_classes(s, &joined));
    }
    for (group, list) in classified.group_active {
        let joined = list.join(" ");
        el = el.group_active(SharedString::from(group), move |s| {
            apply_classes(s, &joined)
        });
    }

    el
}
