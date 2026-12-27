use super::{parts::icon, *};
use crate::theme::*;
static HARRY_P_AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

pub fn load_fonts(cx: &App) {
    use std::borrow::Cow;

    let fonts: [&'static [u8]; 3] = [
        include_bytes!("../../../branding/fonts/PixelifySans.ttf"),
        include_bytes!("../../../branding/fonts/Monocraft.ttf"),
        include_bytes!("../../../branding/fonts/NewRocker.ttf"),
    ];
    let text = cx.text_system();
    let _ = text.add_fonts(fonts.into_iter().map(Cow::Borrowed).collect());
    HARRY_P_AVAILABLE.get_or_init(|| text.all_font_names().iter().any(|name| name == "Harry P"));
}

pub fn family(p: Palette, default: &'static str) -> &'static str {
    match p.name {
        "Harry Potter" if HARRY_P_AVAILABLE.get().copied().unwrap_or(false) => "Harry P",
        "Harry Potter" => "New Rocker",
        "Pixel" => "Pixelify Sans",
        "Minecraft" => "Monocraft",
        _ => default,
    }
}

pub fn radius(p: Palette) -> f32 {
    match p.name {
        "Pixel" => 0.,
        "Minecraft" => 3.,
        "Harry Potter" => 16.,
        _ => 10.,
    }
}

fn sample(p: Palette) -> Div {
    let wizard = p.name == "Harry Potter";
    let pixel = p.name == "Pixel";
    let mut meter = div().flex().gap(px(2.)).w_full().items_center().h(px(16.));
    for i in 0..16 {
        let color = if pixel {
            [0xff85ad, 0xffc674, 0x77f6ed][i / 6]
        } else {
            p.accent
        };
        meter = meter.child(
            div()
                .flex_1()
                .h(px(if wizard {
                    2.
                } else if pixel {
                    [4., 8., 12., 16., 12., 8., 4.][i % 7]
                } else {
                    10.
                }))
                .bg(with_alpha(hex(color), if i < 11 { 1. } else { 0.2 })),
        );
    }
    div()
        .w_full()
        .h(px(90.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(8.))
        .px(px(12.))
        .rounded(px(radius(p)))
        .bg(wa(0.055))
        .border_1()
        .border_color(with_alpha(hex(p.accent), 0.22))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .font_family(family(p, FONT_TEXT))
                .text_size(px(24.))
                .text_color(hex(p.accent))
                .child("12:45")
                .child(icon(
                    if wizard {
                        "scar"
                    } else if pixel {
                        "wave"
                    } else {
                        "cube"
                    },
                    22.,
                    hex(p.accent),
                )),
        )
        .child(meter)
}

pub fn choices(
    current: Palette,
    mut bind: impl FnMut(Palette, Stateful<Div>) -> Stateful<Div>,
) -> Div {
    let mut scenes = div().flex().gap(px(12.));
    let mut colors = div().flex().gap(px(8.));
    for p in PALETTES {
        let active = p.name == current.name;
        let card = div()
            .id(p.name)
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .cursor_pointer()
            .bg(hex(p.base))
            .border_1()
            .overflow_hidden()
            .border_color(if active {
                hex(p.accent).into()
            } else {
                wa(0.17)
            })
            .hover(move |s| s.border_color(hex(p.accent)));
        if matches!(p.name, "Harry Potter" | "Pixel" | "Minecraft") {
            let card = card
                .flex_col()
                .rounded(px(16.))
                .h(px(154.))
                .p(px(12.))
                .justify_between()
                .child(sample(p))
                .child(
                    div()
                        .w_full()
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .font_family(family(p, FONT_TEXT))
                        .text_size(px(16.))
                        .text_color(hex(p.accent))
                        .child(p.name)
                        .child(div().flex_1())
                        .when(active, |d| d.child(icon("check", 16., hex(p.accent)))),
                );
            scenes = scenes.child(bind(p, card));
        } else {
            let card = card
                .h(px(44.))
                .rounded(px(12.))
                .gap(px(8.))
                .justify_center()
                .text_size(px(13.))
                .font_family(FONT_TEXT)
                .child(
                    div()
                        .size(px(18.))
                        .rounded_full()
                        .bg(hex(p.accent))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(active, |d| d.child(icon("check", 13., hex(p.base)))),
                )
                .child(p.name);
            colors = colors.child(bind(p, card));
        }
    }
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(scenes)
        .child(
            div()
                .text_size(px(12.))
                .text_color(wa(0.7))
                .child("Classic colors"),
        )
        .child(colors)
}

pub(super) fn gallery(current: Palette, cx: &Context<IslandView>) -> Div {
    choices(current, |p, card| {
        card.on_click(cx.listener(move |v, _, _, cx| {
            v.spell = None;
            v.hub
                .update(cx, |h, cx| h.set_setting("island.theme", p.name.into(), cx));
            v.content_at = Instant::now();
            cx.notify();
        }))
    })
}

pub(super) fn spell_layer(p: Palette, g: Geo, v: &IslandView) -> Option<Div> {
    let mut layer = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden();
    let spell = v.spell.map(|t| t.elapsed().as_secs_f32()).unwrap_or(2.);
    let magic = p.name == "Harry Potter";
    if !magic || spell >= 1.8 || v.view != View::Exp {
        return None;
    }
    let t = spell / 1.8;
    let opacity = (t * std::f32::consts::PI).sin();
    let size = (g.h * 0.68).min(168.) * (0.6 + 0.4 * ease_out(t * 3.));
    layer = layer.child(
        div()
            .absolute()
            .left(px((g.w - size) / 2.))
            .top(px((g.h - size) / 2.))
            .opacity(opacity * 0.84)
            .child(icon("scar", size, hex(p.accent))),
    );
    for i in 0..44 {
        let angle = i as f32 * 2.4;
        let r = (i % 7) as f32 * 0.05 + 0.18;
        let x = g.w * (0.5 + r * t.sqrt() * angle.cos());
        let y = g.h * (0.5 + r * t.sqrt() * angle.sin()) - t * 16.;
        layer = layer.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .opacity(opacity)
                .child(icon("sparkle", 8. + (i % 4) as f32 * 3., hex(p.accent))),
        );
    }

    Some(layer)
}
