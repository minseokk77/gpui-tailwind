# gpui-tailwind

[English](README.md) | **한국어 (Korean)**

[![Crates.io](https://img.shields.io/crates/v/gpui-tailwind.svg)](https://crates.io/crates/gpui-tailwind)
[![Docs.rs](https://docs.rs/gpui-tailwind/badge.svg)](https://docs.rs/gpui-tailwind)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

WebView2 없이 **Tailwind CSS** 유틸리티 문법을 **GPUI (`gpui 0.2.2`)** 네이티브 요소에 직접 적용할 수 있는 순수 Rust 크레이트 워크스페이스입니다. (`gpui-tailwind` + 컴파일 타임 프로크 매크로 `gpui-tailwind-macros`)

## 주요 기능

- **컴파일 타임 0-overhead 매크로 (`tw!`, `tw_validate!`)**
  - 오타나 지원하지 않는 클래스를 컴파일 타임에 즉시 `compile_error!`로 검출
  - 정적 레이아웃·Grid·간격·크기·타이포그래피·상태 접두사를 런타임 파싱 비용 없이 GPUI 메서드 체이닝으로 직접 전개
- **레이아웃 & CSS Grid**: `flex`, `grid`, `grid-cols-1..12`, `grid-rows-1..12`, `col-span-*`, `row-span-*`, `gap-x/y-*`, 분수·퍼센트 폭 (`w-1/2`, `w-2/3`, `w-[75%]`)
- **타이포그래피 · 테두리 · 커서**: `font-sans/mono/serif`, `italic`, `underline`, `line-through`, `leading-*`, `border-dashed`, `cursor-*`
- **상태 접두사 & 반응형/다크모드**: `hover:`, `active:`, `focus:`, `group-hover:`, `group-active:`, `dark:`, `light:`, `sm:`, `md:`, `lg:`, `xl:`, `2xl:` 및 복합 접두사 (`dark:md:hover:*`)
- **Transform & 컬러/픽셀 필터**: `translate-x/y-*`, `rotate-*` (SVG GPU 변환), `brightness-*`, `grayscale`, `saturate-*`, `blur-*`
- **네이티브 애니메이션 & 트랜지션**: `animate-spin`, `animate-pulse`, `animate-bounce`, `tw_transition_bg`, `tw_transition_opacity`
- **의사 요소 & 구조/상태 셀렉터**: `before:`, `after:` (`tw_div`), `first:`, `last:`, `odd:`, `even:`, `has-[...]:` (`TwSelector`)
- **OS별 백드롭 블러 (`BackdropCaptureBackend`)**: Windows Win32 DirectComposition 호환 가우시안 블러 + GPU 둥근 모서리 클리핑 (`BlurredSnapshot`, `rounded_backdrop_blur_layer`)

## 설치

```bash
cargo add gpui-tailwind
```

또는 `Cargo.toml`에 직접 추가:

```toml
[dependencies]
gpui = "0.2.2"
gpui-tailwind = "0.2.1"
```

## 빠른 사용 예시

```rust
use gpui::{InteractiveElement, StatefulInteractiveElement, Styled, div};
use gpui_tailwind::{TwContext, TwInteractive, TwItemState, TwSelector, TwStyled, tw, tw_div};

// 1. 컴파일 타임 매크로 (런타임 파싱 0%, 오타 컴파일 에러 검출)
let card = tw!(
    div().id("card"),
    "grid grid-cols-2 gap-3 p-4 w-1/2 rounded-xl border border-dashed bg-zinc-900 hover:bg-zinc-800 active:opacity-80"
);

// 2. 반응형 + 다크모드 + 상태 접두사
let ctx = TwContext::new(1280.0, true);
let panel = div().tw_interactive_ctx(
    "bg-white dark:bg-zinc-900 md:flex-row dark:hover:bg-zinc-800",
    &ctx,
);

// 3. 의사 요소 (before:/after:)
let badge = tw_div(
    "relative flex items-center gap-2 before:w-1 before:h-4 before:rounded-full before:bg-emerald-400",
    ["ACTIVE"],
);

// 4. 구조/상태 셀렉터 (first:/last:/odd:/even:/has-[...])
let state = TwItemState::new(0, 3).with_flags(&["checked"]);
let row = div().tw_item("py-2 first:pt-0 has-[checked]:border-emerald-400", &state);
```

## 라이선스

MIT License — [LICENSE](LICENSE) 참고.
