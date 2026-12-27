//! Colours and fonts.

use gpui::{hsla, rgb, rgba, Hsla, Rgba};

pub const FONT_TEXT: &str = "Segoe UI Variable Text";
pub const FONT_DISPLAY: &str = "Segoe UI Variable Display";
pub const FONT_MONO: &str = "Cascadia Mono";

pub fn hex(c: u32) -> Rgba {
    rgb(c)
}
pub fn hexa(c: u32) -> Rgba {
    rgba(c)
}
/// White with alpha
pub fn wa(a: f32) -> Hsla {
    hsla(0.0, 0.0, 1.0, a)
}
pub fn ba(a: f32) -> Hsla {
    hsla(0.0, 0.0, 0.0, a)
}

// iOS system colours (dark)
pub const GREEN: u32 = 0x30D158;
pub const ORANGE: u32 = 0xFF9F0A;
pub const BLUE: u32 = 0x0A84FF;
pub const PINK: u32 = 0xFF375F;
pub const RED: u32 = 0xFF453A;
pub const INDIGO: u32 = 0x5E5CE6;
pub const PURPLE: u32 = 0xBF5AF2;
pub const TEAL: u32 = 0x40C8E0;
pub const GREY: u32 = 0x8E8E93;
pub const GRAPHITE: u32 = 0x48484A;

pub const TEXT: u32 = 0xF5F5F7;
pub const DIM: u32 = 0xACAAB3;
pub const DIM_IOS: u32 = 0xB0AFB8;
pub const DIM2: u32 = 0x636366;
pub const ACCENT: u32 = 0x8FD3FF;

pub fn tint_color(t: Option<(f32, f32, f32)>) -> Hsla {
    match t {
        Some((h, s, l)) => hsla(h, s, l, 1.0),
        None => rgb(ACCENT).into(),
    }
}

pub fn with_alpha(c: impl Into<Hsla>, a: f32) -> Hsla {
    let mut c = c.into();
    c.a = a;
    c
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub name: &'static str,
    pub base: u32,
    pub accent: u32,
}
pub const PALETTES: [Palette; 8] = [
    Palette {
        name: "Ash",
        base: 0x101013,
        accent: 0xe6e5ec,
    },
    Palette {
        name: "Honey",
        base: 0x151310,
        accent: 0xdec49b,
    },
    Palette {
        name: "Tide",
        base: 0x0c141d,
        accent: 0x99cefa,
    },
    Palette {
        name: "Mint",
        base: 0x0c1714,
        accent: 0x97dfbf,
    },
    Palette {
        name: "Lilac",
        base: 0x16121f,
        accent: 0xc9b4ff,
    },
    Palette {
        name: "Harry Potter",
        base: 0x1d1523,
        accent: 0xffd792,
    },
    Palette {
        name: "Pixel",
        base: 0x17142e,
        accent: 0x77f6ed,
    },
    Palette {
        name: "Minecraft",
        base: 0x10231e,
        accent: 0xb4e583,
    },
];
pub fn palette(h: &crate::hub::Hub) -> Palette {
    let name = h.settings.doc["island"]["theme"]
        .as_str()
        .unwrap_or_default();
    PALETTES
        .into_iter()
        .find(|p| p.name == name)
        .unwrap_or(PALETTES[0])
}
