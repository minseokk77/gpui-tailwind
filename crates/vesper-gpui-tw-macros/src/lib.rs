//! `vesper-gpui-tw`용 컴파일 타임 프로크 매크로 크레이트입니다.
//!
//! - `tw!(el, "flex flex-col gap-2 hover:bg-zinc-800")`:
//!   컴파일 타임에 Tailwind 클래스를 검증(오타 시 즉시 컴파일 에러)하고,
//!   지원되는 레이아웃·간격·크기·Grid·타이포그래피·상태 접두사를
//!   런타임 파싱 비용 0%의 직접 GPUI 메서드 체이닝 코드로 전개합니다.
//! - `tw_validate!("...")`:
//!   클래스 문자열의 모든 토큰이 유효한지 컴파일 타임에 검증하고 `&'static str`를 반환합니다.

use std::collections::BTreeMap;

use proc_macro::{TokenStream, TokenTree};

/// 컴파일 타임에 Tailwind 클래스를 검증하고 GPUI 메서드 체이닝 코드로 전개합니다.
///
/// 예:
/// ```ignore
/// let card = tw!(div(), "flex flex-col gap-2 p-4 rounded-xl bg-zinc-900 hover:bg-zinc-800");
/// ```
#[proc_macro]
pub fn tw(input: TokenStream) -> TokenStream {
    let (expr_code, classes) = match parse_two_args(input) {
        Ok(pair) => pair,
        Err(msg) => return compile_error(&msg),
    };

    match expand_tw_expr(&expr_code, &classes) {
        Ok(code) => code.parse().unwrap_or_else(|e| compile_error(&format!("매크로 전개 오류: {e}"))),
        Err(msg) => compile_error(&msg),
    }
}

/// 문자열 리터럴 내 모든 Tailwind 클래스의 유효성을 컴파일 타임에 검증합니다.
#[proc_macro]
pub fn tw_validate(input: TokenStream) -> TokenStream {
    let classes = match parse_single_string_literal(input) {
        Ok(s) => s,
        Err(msg) => return compile_error(&msg),
    };

    for token in classes.split_whitespace() {
        if let Err(msg) = validate_token(token) {
            return compile_error(&msg);
        }
    }

    format!("{classes:?}").parse().unwrap()
}

fn compile_error(msg: &str) -> TokenStream {
    format!("compile_error!({msg:?})").parse().unwrap()
}

fn parse_single_string_literal(input: TokenStream) -> Result<String, String> {
    let mut iter = input.into_iter();
    let Some(first) = iter.next() else {
        return Err("tw_validate!는 문자열 리터럴 1개가 필요합니다.".into());
    };
    if iter.next().is_some() {
        return Err("tw_validate!는 문자열 리터럴 1개만 받습니다.".into());
    }
    unquote_string_literal(&first)
}

fn parse_two_args(input: TokenStream) -> Result<(String, String), String> {
    let mut expr_tokens: Vec<TokenTree> = Vec::new();
    let mut after_comma: Vec<TokenTree> = Vec::new();
    let mut found_comma = false;

    for tt in input {
        if !found_comma {
            if let TokenTree::Punct(ref p) = tt {
                if p.as_char() == ',' {
                    found_comma = true;
                    continue;
                }
            }
            expr_tokens.push(tt);
        } else {
            after_comma.push(tt);
        }
    }

    if !found_comma || expr_tokens.is_empty() || after_comma.is_empty() {
        return Err("사용법: tw!(element_expr, \"flex gap-2 ...\")".into());
    }
    if after_comma.len() != 1 {
        return Err("tw!의 두 번째 인자는 단일 문자열 리터럴이어야 합니다.".into());
    }

    let expr_stream: TokenStream = expr_tokens.into_iter().collect();
    let classes = unquote_string_literal(&after_comma[0])?;
    Ok((expr_stream.to_string(), classes))
}

fn unquote_string_literal(tt: &TokenTree) -> Result<String, String> {
    let raw = match tt {
        TokenTree::Literal(lit) => lit.to_string(),
        _ => return Err("문자열 리터럴이 필요합니다.".into()),
    };
    if let Some(inner) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        Ok(inner.replace("\\\"", "\"").replace("\\\\", "\\"))
    } else if raw.starts_with("r#\"") && raw.ends_with("\"#") {
        Ok(raw[3..raw.len() - 2].to_string())
    } else if raw.starts_with("r\"") && raw.ends_with('"') {
        Ok(raw[2..raw.len() - 1].to_string())
    } else {
        Err(format!("유효한 문자열 리터럴이 아닙니다: {raw}"))
    }
}

fn expand_tw_expr(expr_code: &str, classes: &str) -> Result<String, String> {
    let mut base_tokens: Vec<&str> = Vec::new();
    let mut hover_tokens: Vec<&str> = Vec::new();
    let mut active_tokens: Vec<&str> = Vec::new();
    let mut focus_tokens: Vec<&str> = Vec::new();
    let mut group_name: Option<String> = None;
    let mut group_hover: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    let mut group_active: BTreeMap<String, Vec<&str>> = BTreeMap::new();

    for token in classes.split_whitespace() {
        validate_token(token)?;

        if token == "group" {
            group_name = Some("group".to_string());
            continue;
        }
        if let Some(name) = token.strip_prefix("group/") {
            if !name.contains(':') {
                group_name = Some(name.to_string());
                continue;
            }
        }

        if let Some((prefix, rest)) = token.rsplit_once(':') {
            match prefix {
                "hover" => hover_tokens.push(rest),
                "active" => active_tokens.push(rest),
                "focus" => focus_tokens.push(rest),
                "group-hover" => group_hover.entry("group".into()).or_default().push(rest),
                "group-active" => group_active.entry("group".into()).or_default().push(rest),
                other => {
                    if let Some(g) = other.strip_prefix("group-hover/") {
                        group_hover.entry(g.into()).or_default().push(rest);
                    } else if let Some(g) = other.strip_prefix("group-active/") {
                        group_active.entry(g.into()).or_default().push(rest);
                    } else {
                        // dark:/sm:/md:/before:/first: 등 컨텍스트 의존 접두사는 base에 보존
                        base_tokens.push(token);
                    }
                }
            }
        } else {
            base_tokens.push(token);
        }
    }

    let mut out = format!("({expr_code})");
    if let Some(g) = group_name {
        out.push_str(&format!(".group(::gpui::SharedString::from({g:?}))"));
    }
    out = append_style_chain(out, &base_tokens);

    if !hover_tokens.is_empty() {
        let body = append_style_chain("__tw_s".into(), &hover_tokens);
        out.push_str(&format!(".hover(move |__tw_s| {body})"));
    }
    if !active_tokens.is_empty() {
        let body = append_style_chain("__tw_s".into(), &active_tokens);
        out.push_str(&format!(".active(move |__tw_s| {body})"));
    }
    if !focus_tokens.is_empty() {
        let body = append_style_chain("__tw_s".into(), &focus_tokens);
        out.push_str(&format!(".focus(move |__tw_s| {body})"));
    }
    for (g, list) in group_hover {
        let body = append_style_chain("__tw_s".into(), &list);
        out.push_str(&format!(
            ".group_hover(::gpui::SharedString::from({g:?}), move |__tw_s| {body})"
        ));
    }
    for (g, list) in group_active {
        let body = append_style_chain("__tw_s".into(), &list);
        out.push_str(&format!(
            ".group_active(::gpui::SharedString::from({g:?}), move |__tw_s| {body})"
        ));
    }

    Ok(out)
}

fn append_style_chain(mut acc: String, tokens: &[&str]) -> String {
    let mut fallback_runtime: Vec<&str> = Vec::new();
    let has_gradient_or_filter = tokens.iter().any(|t| {
        t.starts_with("bg-gradient-to-")
            || t.starts_with("from-")
            || t.starts_with("to-")
            || t.starts_with("brightness-")
            || t.starts_with("saturate-")
            || *t == "grayscale"
    });

    if has_gradient_or_filter {
        let joined = tokens.join(" ");
        return format!("::vesper_gpui_tw::parser::apply_classes({acc}, {joined:?})");
    }

    for &tok in tokens {
        if let Some(call) = direct_gpui_method(tok) {
            if !fallback_runtime.is_empty() {
                let joined = fallback_runtime.join(" ");
                acc = format!("::vesper_gpui_tw::parser::apply_classes({acc}, {joined:?})");
                fallback_runtime.clear();
            }
            acc.push_str(&call);
        } else {
            fallback_runtime.push(tok);
        }
    }

    if !fallback_runtime.is_empty() {
        let joined = fallback_runtime.join(" ");
        acc = format!("::vesper_gpui_tw::parser::apply_classes({acc}, {joined:?})");
    }

    acc
}

/// 런타임 파싱 0%로 직접 GPUI `Styled` 메서드 호출로 치환 가능한 정적 유틸리티를 변환합니다.
fn direct_gpui_method(cls: &str) -> Option<String> {
    let static_call = match cls {
        "flex" => ".flex()",
        "flex-col" => ".flex_col()",
        "flex-row" => ".flex_row()",
        "flex-wrap" => ".flex_wrap()",
        "flex-nowrap" => ".flex_nowrap()",
        "flex-1" => ".flex_1()",
        "flex-auto" => ".flex_auto()",
        "flex-none" => ".flex_none()",
        "grow" => ".flex_grow()",
        "shrink" => ".flex_shrink()",
        "shrink-0" => ".flex_shrink_0()",
        "grid" => ".grid()",
        "col-span-full" => ".col_span_full()",
        "row-span-full" => ".row_span_full()",
        "items-center" => ".items_center()",
        "items-start" => ".items_start()",
        "items-end" => ".items_end()",
        "items-baseline" => ".items_baseline()",
        "justify-between" => ".justify_between()",
        "justify-around" => ".justify_around()",
        "justify-center" => ".justify_center()",
        "justify-start" => ".justify_start()",
        "justify-end" => ".justify_end()",
        "relative" => ".relative()",
        "absolute" => ".absolute()",
        "inset-0" => ".inset_0()",
        "top-0" => ".top_0()",
        "bottom-0" => ".bottom_0()",
        "left-0" => ".left_0()",
        "right-0" => ".right_0()",
        "top-full" => ".top_full()",
        "w-full" => ".w_full()",
        "h-full" => ".h_full()",
        "size-full" => ".size_full()",
        "min-w-0" => ".min_w_0()",
        "min-h-0" => ".min_h_0()",
        "max-w-full" => ".max_w_full()",
        "max-h-full" => ".max_h_full()",
        "overflow-hidden" => ".overflow_hidden()",
        "whitespace-nowrap" => ".whitespace_nowrap()",
        "truncate" => ".overflow_hidden().whitespace_nowrap()",
        "border" => ".border_1()",
        "border-0" => ".border_0()",
        "border-2" => ".border_2()",
        "border-4" => ".border_4()",
        "border-8" => ".border_8()",
        "border-t" => ".border_t_1()",
        "border-b" => ".border_b_1()",
        "border-l" => ".border_l_1()",
        "border-r" => ".border_r_1()",
        "border-dashed" => ".border_dashed()",
        "rounded-none" => ".rounded_none()",
        "rounded-sm" => ".rounded_sm()",
        "rounded" | "rounded-md" => ".rounded_md()",
        "rounded-lg" => ".rounded_lg()",
        "rounded-xl" => ".rounded_xl()",
        "rounded-2xl" => ".rounded_2xl()",
        "rounded-3xl" => ".rounded_3xl()",
        "rounded-full" => ".rounded_full()",
        "font-sans" => ".font_family(\"Segoe UI Variable\")",
        "font-mono" => ".font_family(\"Consolas\")",
        "font-serif" => ".font_family(\"Georgia\")",
        "italic" => ".italic()",
        "underline" => ".underline()",
        "line-through" => ".line_through()",
        "font-normal" => ".font_weight(::gpui::FontWeight::NORMAL)",
        "font-medium" => ".font_weight(::gpui::FontWeight::MEDIUM)",
        "font-semibold" => ".font_weight(::gpui::FontWeight::SEMIBOLD)",
        "font-bold" => ".font_weight(::gpui::FontWeight::BOLD)",
        "text-xs" => ".text_size(::gpui::px(12.0))",
        "text-sm" => ".text_size(::gpui::px(14.0))",
        "text-base" => ".text_size(::gpui::px(16.0))",
        "text-lg" => ".text_size(::gpui::px(18.0))",
        "text-xl" => ".text_size(::gpui::px(20.0))",
        "text-2xl" => ".text_size(::gpui::px(24.0))",
        "text-left" => ".text_left()",
        "text-center" => ".text_center()",
        "text-right" => ".text_right()",
        "cursor-pointer" => ".cursor_pointer()",
        "cursor-text" => ".cursor_text()",
        "cursor-grab" => ".cursor_grab()",
        "cursor-default" => ".cursor_default()",
        "cursor-not-allowed" => ".cursor_not_allowed()",
        "shadow-sm" => ".shadow_sm()",
        "shadow-md" => ".shadow_md()",
        "shadow-lg" => ".shadow_lg()",
        "shadow-xl" => ".shadow_xl()",
        "shadow-2xl" => ".shadow_2xl()",
        _ => "",
    };
    if !static_call.is_empty() {
        return Some(static_call.to_string());
    }

    if let Some(rest) = cls.strip_prefix("grid-cols-") {
        if let Ok(n) = rest.parse::<u16>() {
            return Some(format!(".grid_cols({n})"));
        }
    }
    if let Some(rest) = cls.strip_prefix("grid-rows-") {
        if let Ok(n) = rest.parse::<u16>() {
            return Some(format!(".grid_rows({n})"));
        }
    }
    if let Some(rest) = cls.strip_prefix("col-span-") {
        if let Ok(n) = rest.parse::<u16>() {
            return Some(format!(".col_span({n})"));
        }
    }
    if let Some(rest) = cls.strip_prefix("row-span-") {
        if let Ok(n) = rest.parse::<u16>() {
            return Some(format!(".row_span({n})"));
        }
    }

    // 길이·분수 직접 코드 생성
    for (prefix, method) in [
        ("gap-x-", "gap_x"),
        ("gap-y-", "gap_y"),
        ("gap-", "gap"),
        ("p-", "p"),
        ("px-", "px"),
        ("py-", "py"),
        ("pt-", "pt"),
        ("pb-", "pb"),
        ("pl-", "pl"),
        ("pr-", "pr"),
        ("m-", "m"),
        ("mx-", "mx"),
        ("my-", "my"),
        ("mt-", "mt"),
        ("mb-", "mb"),
        ("ml-", "ml"),
        ("mr-", "mr"),
        ("size-", "size"),
    ] {
        if let Some(rest) = cls.strip_prefix(prefix) {
            if let Some(v) = parse_len(rest) {
                return Some(format!(".{method}(::gpui::px({v:?}_f32))"));
            }
        }
    }

    for (prefix, method) in [("w-", "w"), ("h-", "h")] {
        if let Some(rest) = cls.strip_prefix(prefix) {
            if let Some(r) = parse_frac(rest) {
                return Some(format!(".{method}(::gpui::relative({r:?}_f32))"));
            }
            if let Some(v) = parse_len(rest) {
                return Some(format!(".{method}(::gpui::px({v:?}_f32))"));
            }
        }
    }

    None
}

fn parse_len(raw: &str) -> Option<f32> {
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let num = inner.strip_suffix("px").unwrap_or(inner);
        return num.parse::<f32>().ok();
    }
    match raw {
        "px" => Some(1.0),
        _ => raw.parse::<f32>().ok().map(|u| u * 4.0),
    }
}

fn parse_frac(raw: &str) -> Option<f32> {
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix("%]")) {
        return inner.parse::<f32>().ok().map(|p| p / 100.0);
    }
    let (n, d) = raw.split_once('/')?;
    let nf = n.parse::<f32>().ok()?;
    let df = d.parse::<f32>().ok()?;
    if df <= 0.0 { None } else { Some(nf / df) }
}

/// 컴파일 타임에 오타 클래스를 검출합니다.
fn validate_token(token: &str) -> Result<(), String> {
    if token == "group" || token.starts_with("group/") {
        return Ok(());
    }
    let utility = match token.rsplit_once(':') {
        Some((prefixes, util)) => {
            for p in prefixes.split(':') {
                let ok_prefix = matches!(
                    p,
                    "hover"
                        | "active"
                        | "focus"
                        | "group-hover"
                        | "group-active"
                        | "dark"
                        | "light"
                        | "sm"
                        | "md"
                        | "lg"
                        | "xl"
                        | "2xl"
                        | "before"
                        | "after"
                        | "first"
                        | "last"
                        | "odd"
                        | "even"
                ) || p.starts_with("group-hover/")
                    || p.starts_with("group-active/")
                    || (p.starts_with("has-[") && p.ends_with(']'));
                if !ok_prefix {
                    return Err(format!(
                        "vesper-gpui-tw: 알 수 없는 접두사 '{p}' (토큰: '{token}')"
                    ));
                }
            }
            util
        }
        None => token,
    };

    if direct_gpui_method(utility).is_some() {
        return Ok(());
    }

    let known_exact = matches!(
        utility,
        "hidden"
            | "visible"
            | "overflow-x-hidden"
            | "overflow-y-hidden"
            | "font-thin"
            | "font-light"
            | "font-extrabold"
            | "font-black"
            | "text-3xl"
            | "text-4xl"
            | "leading-none"
            | "leading-tight"
            | "leading-snug"
            | "leading-normal"
            | "leading-relaxed"
            | "leading-loose"
            | "cursor-grabbing"
            | "cursor-move"
            | "cursor-ew-resize"
            | "cursor-ns-resize"
            | "grayscale"
            | "grayscale-0"
            | "blur"
            | "blur-none"
            | "blur-sm"
            | "blur-md"
            | "blur-lg"
            | "blur-xl"
            | "blur-2xl"
            | "blur-3xl"
            | "backdrop-blur"
            | "backdrop-blur-none"
            | "backdrop-blur-sm"
            | "backdrop-blur-md"
            | "backdrop-blur-lg"
            | "backdrop-blur-xl"
            | "backdrop-blur-2xl"
            | "backdrop-blur-3xl"
            | "transition"
            | "transition-all"
            | "transition-colors"
            | "transition-opacity"
            | "transition-transform"
            | "transition-none"
            | "animate-none"
            | "animate-spin"
            | "animate-pulse"
            | "animate-bounce"
    );
    if known_exact {
        return Ok(());
    }

    let known_prefix = [
        "bg-",
        "border-",
        "text-",
        "from-",
        "to-",
        "shadow-",
        "opacity-",
        "leading-",
        "max-w-",
        "max-h-",
        "min-w-",
        "min-h-",
        "top-",
        "bottom-",
        "left-",
        "right-",
        "translate-x-",
        "-translate-x-",
        "translate-y-",
        "-translate-y-",
        "rotate-",
        "-rotate-",
        "scale-",
        "brightness-",
        "saturate-",
        "duration-",
        "content-",
    ]
    .iter()
    .any(|p| utility.starts_with(p));

    if known_prefix {
        return Ok(());
    }

    Err(format!(
        "vesper-gpui-tw: 알 수 없거나 오타가 있는 Tailwind 클래스 '{token}'"
    ))
}
