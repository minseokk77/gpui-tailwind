# gpui-tailwind

**English** | [한국어 (Korean)](https://github.com/minseokk77/gpui-tailwind/blob/main/README.ko.md)

[![Crates.io](https://img.shields.io/crates/v/gpui-tailwind.svg)](https://crates.io/crates/gpui-tailwind)
[![Docs.rs](https://docs.rs/gpui-tailwind/badge.svg)](https://docs.rs/gpui-tailwind)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/minseokk77/gpui-tailwind/blob/main/LICENSE)

Pure Rust **Tailwind CSS** utility styling, compile-time `tw!()` proc-macro, native GPUI animations, pseudo-elements, and Win32 Gaussian `backdrop-blur` for **[GPUI](https://www.gpui.rs/) (`gpui 0.2.2`)** — with zero WebView overhead.

## Features

- **Compile-Time Zero-Overhead Macro (`tw!`, `tw_validate!`)**
  - Detects typos and unsupported classes at compile time via `compile_error!`.
  - Expands static layout, CSS Grid, spacing, sizing, typography, and state prefixes directly into GPUI method chains with zero runtime string parsing.
- **Layout & CSS Grid**: `flex`, `grid`, `grid-cols-1..12`, `grid-rows-1..12`, `col-span-*`, `row-span-*`, `gap-x/y-*`, fractional & percentage sizing (`w-1/2`, `w-2/3`, `w-[75%]`).
- **Typography, Borders & Cursors**: `font-sans/mono/serif`, `italic`, `underline`, `line-through`, `leading-*`, `border-dashed`, `cursor-*`.
- **State Prefixes, Responsive & Dark Mode**: `hover:`, `active:`, `focus:`, `group-hover:`, `group-active:`, `dark:`, `light:`, `sm:`, `md:`, `lg:`, `xl:`, `2xl:`, and compound prefixes (`dark:md:hover:*`).
- **Transforms & Color/Pixel Filters**: `translate-x/y-*`, SVG GPU `rotate-*`, `brightness-*`, `grayscale`, `saturate-*`, `blur-*`.
- **Native Animations & Transitions**: `animate-spin`, `animate-pulse`, `animate-bounce`, `tw_transition_bg`, `tw_transition_opacity` powered by GPUI `AnimationExt`.
- **Pseudo-Elements & Structural Selectors**: `before:`, `after:` (`tw_div`), and `first:`, `last:`, `odd:`, `even:`, `has-[...]:` (`TwSelector`).
- **Pluggable Backdrop Blur (`BackdropCaptureBackend`)**: Fast Win32 DirectComposition-compatible Gaussian `backdrop-blur` with GPU rounded corner clipping (`BlurredSnapshot`, `rounded_backdrop_blur_layer`).

## Installation

```bash
cargo add gpui-tailwind
```

Or add to your `Cargo.toml`:

```toml
[dependencies]
gpui = "0.2.2"
gpui-tailwind = "0.2.1"
```

## Quick Start

```rust
use gpui::{InteractiveElement, StatefulInteractiveElement, Styled, div};
use gpui_tailwind::{TwContext, TwInteractive, TwItemState, TwSelector, TwStyled, tw, tw_div};

// 1. Compile-time macro (0% runtime parsing, compile-time typo checking)
let card = tw!(
    div().id("card"),
    "grid grid-cols-2 gap-3 p-4 w-1/2 rounded-xl border border-dashed bg-zinc-900 hover:bg-zinc-800 active:opacity-80"
);

// 2. Responsive + Dark Mode + State prefixes
let ctx = TwContext::new(1280.0, true);
let panel = div().tw_interactive_ctx(
    "bg-white dark:bg-zinc-900 md:flex-row dark:hover:bg-zinc-800",
    &ctx,
);

// 3. Pseudo-elements (before: / after:)
let badge = tw_div(
    "relative flex items-center gap-2 before:w-1 before:h-4 before:rounded-full before:bg-emerald-400",
    ["ACTIVE"],
);

// 4. Structural & state selectors (first: / last: / odd: / even: / has-[...])
let state = TwItemState::new(0, 3).with_flags(&["checked"]);
let row = div().tw_item("py-2 first:pt-0 has-[checked]:border-emerald-400", &state);
```

## Workspace Crates

- [`gpui-tailwind`](https://crates.io/crates/gpui-tailwind): Core parser, interactive/responsive/dark-mode engine, motion, pseudo-elements, and backdrop blur.
- [`gpui-tailwind-macros`](https://crates.io/crates/gpui-tailwind-macros): Zero-dependency compile-time `tw!()` and `tw_validate!()` procedural macros.

## License

MIT License — see [LICENSE](https://github.com/minseokk77/gpui-tailwind/blob/main/LICENSE).
