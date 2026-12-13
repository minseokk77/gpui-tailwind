//! DOM 의사 요소(`before:`, `after:`) 및 구조/상태 셀렉터(`first:`, `last:`,
//! `odd:`, `even:`, `has-[...]`) 지원 모듈입니다.

use gpui::{Div, IntoElement, ParentElement, Styled, div};

use crate::parser::apply_classes;

/// `before:` / `after:` / 본체 클래스로 분리된 결과입니다.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PseudoSplit {
    pub main_classes: String,
    pub before_classes: String,
    pub after_classes: String,
}

/// 클래스 문자열에서 `before:*`, `after:*` 접두사를 분리합니다.
pub fn split_pseudo_elements(classes: &str) -> PseudoSplit {
    let mut main_list = Vec::new();
    let mut before_list = Vec::new();
    let mut after_list = Vec::new();

    for token in classes.split_whitespace() {
        if let Some(rest) = token.strip_prefix("before:") {
            if !rest.starts_with("content-") {
                before_list.push(rest);
            }
        } else if let Some(rest) = token.strip_prefix("after:") {
            if !rest.starts_with("content-") {
                after_list.push(rest);
            }
        } else {
            main_list.push(token);
        }
    }

    PseudoSplit {
        main_classes: main_list.join(" "),
        before_classes: before_list.join(" "),
        after_classes: after_list.join(" "),
    }
}

/// `before:` / `after:` 가상 자식 `div()`를 자동으로 앞뒤에 삽입해 주는 컨테이너 빌더입니다.
///
/// 예:
/// ```ignore
/// tw_div(
///     "relative flex items-center gap-2 before:w-1 before:h-4 before:rounded-full before:bg-emerald-400",
///     ["활성화됨"],
/// )
/// ```
pub fn tw_div<I, E>(classes: &str, children: I) -> Div
where
    I: IntoIterator<Item = E>,
    E: IntoElement,
{
    let split = split_pseudo_elements(classes);
    let mut container = apply_classes(div(), &split.main_classes);

    if !split.before_classes.is_empty() {
        container = container.child(apply_classes(div(), &split.before_classes));
    }
    for child in children {
        container = container.child(child);
    }
    if !split.after_classes.is_empty() {
        container = container.child(apply_classes(div(), &split.after_classes));
    }

    container
}

/// 리스트 아이템의 구조적 위치 및 `has-[...]` 상태 플래그를 표현합니다.
#[derive(Clone, Copy, Debug)]
pub struct TwItemState<'a> {
    pub index: usize,
    pub len: usize,
    /// `has-[checked]`, `has-[error]` 등에 매칭되는 활성 상태 키 목록입니다.
    pub has_flags: &'a [&'a str],
}

impl<'a> TwItemState<'a> {
    pub const fn new(index: usize, len: usize) -> Self {
        Self {
            index,
            len,
            has_flags: &[],
        }
    }

    pub const fn with_flags(mut self, has_flags: &'a [&'a str]) -> Self {
        self.has_flags = has_flags;
        self
    }

    pub fn is_first(&self) -> bool {
        self.index == 0
    }

    pub fn is_last(&self) -> bool {
        self.len > 0 && self.index + 1 == self.len
    }

    pub fn is_odd(&self) -> bool {
        self.index % 2 == 1
    }

    pub fn is_even(&self) -> bool {
        self.index % 2 == 0
    }

    pub fn has(&self, key: &str) -> bool {
        self.has_flags.iter().any(|&f| f == key)
    }
}

/// `first:`, `last:`, `odd:`, `even:`, `has-[key]:` 조건을 평가해 유효한 클래스 문자열만 추출합니다.
pub fn resolve_item_classes(classes: &str, state: &TwItemState<'_>) -> String {
    let mut active = Vec::new();
    for token in classes.split_whitespace() {
        if let Some(rest) = token.strip_prefix("first:") {
            if state.is_first() {
                active.push(rest);
            }
        } else if let Some(rest) = token.strip_prefix("last:") {
            if state.is_last() {
                active.push(rest);
            }
        } else if let Some(rest) = token.strip_prefix("odd:") {
            if state.is_odd() {
                active.push(rest);
            }
        } else if let Some(rest) = token.strip_prefix("even:") {
            if state.is_even() {
                active.push(rest);
            }
        } else if let Some(rest) = token.strip_prefix("has-[") {
            if let Some((key, utility)) = rest.split_once("]:") {
                if state.has(key) {
                    active.push(utility);
                }
            }
        } else {
            active.push(token);
        }
    }
    active.join(" ")
}

/// `first:`, `last:`, `odd:`, `even:`, `has-[...]:` 셀렉터를 GPUI `Styled` 요소에 적용하는 트레이트입니다.
pub trait TwSelector: Styled + Sized {
    fn tw_item(self, classes: &str, state: &TwItemState<'_>) -> Self {
        let resolved = resolve_item_classes(classes, state);
        apply_classes(self, &resolved)
    }
}

impl<T: Styled + Sized> TwSelector for T {}
