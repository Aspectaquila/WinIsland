use super::{parts::icon, *};
use crate::{
    desktop::{self, Action, Desktop},
    theme::*,
    util::PxF,
};
use futures::StreamExt;
use std::{cell::Cell, collections::HashSet, rc::Rc, sync::mpsc::Sender};

#[derive(Default)]
pub(super) struct Dashboard {
    data: Desktop,
    send: Option<Sender<Action>>,
    task: Option<Task<()>>,
    filter: usize,
    pins: HashSet<String>,
    clear: Option<Vec<String>>,
    drag: Option<(ElementId, f32)>,
    loaded: bool,
}

impl IslandView {
    pub(super) fn sync_dashboard(&mut self, cx: &mut Context<Self>) {
        let dash = &mut self.dashboard;
        dash.send = None;
        dash.task = None;
        dash.clear = None;
        dash.drag = None;
        dash.data = Desktop::default();
        dash.loaded = false;
        if self.view != View::Exp
            || !matches!(
                self.tab,
                Tab::Mixer | Tab::Controls | Tab::Discord | Tab::Clipboard
            )
        {
            return;
        }
        let tab = self.tab;
        if self.hub.read(cx).demo.is_some() {
            dash.loaded = true;
            if desktop::is_laptop() {
                dash.data.power = "Plugged in".into();
                dash.data.mode = Some(1);
            }
            dash.data.brightness = Some(72);
            dash.data.radios = [Some(true), Some(false)];
            dash.data.mic = Some(false);
            if tab == Tab::Discord {
                dash.data.voice = desktop::Voice {
                    channel: "Game night / Pixel Pals".into(),
                    members: ["Sam", "Alex", "Jo", "You"].map(String::from).to_vec(),
                    mute: Some(false),
                    deaf: Some(false),
                };
            }
            if tab == Tab::Mixer {
                dash.data.outputs = vec![
                    ("Speakers".into(), "1".into(), true),
                    ("Headphones".into(), "2".into(), false),
                ];
                dash.data.apps = [
                    ("Spotify", 0.72),
                    ("Discord", 0.45),
                    ("Chrome", 0.),
                    ("System sounds", 0.3),
                ]
                .into_iter()
                .map(|(name, level)| desktop::Session {
                    name: name.into(),
                    id: name.into(),
                    level,
                    muted: level == 0.,
                })
                .collect();
            }
            if tab == Tab::Clipboard {
                dash.data.history = true;
                dash.data.clips = [
                    ("Meet me at the station, platform 4", 1),
                    ("https://example.com", 2),
                    ("Photo from the trip", 3),
                    ("Budget.xlsx, Notes.txt", 4),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (label, kind))| desktop::Clip {
                    id: i.to_string(),
                    label: label.into(),
                    kind,
                    age: format!("{}m", 2 + i * 4),
                })
                .collect();
            }
            return;
        }
        let (send, rx) = std::sync::mpsc::channel();
        let (tx, mut stream) = futures::channel::mpsc::unbounded();
        dash.send = Some(send);
        std::thread::spawn(move || desktop::worker(tab, rx, tx));
        dash.task = Some(cx.spawn(async move |this, cx| {
            while let Some(data) = stream.next().await {
                if this
                    .update(cx, |v, cx| {
                        v.dashboard.data = data;
                        v.dashboard.loaded = true;
                        cx.notify()
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }
    fn dispatch(&self, a: Action) {
        if let Some(tx) = &self.dashboard.send {
            let _ = tx.send(a);
        }
    }
    fn launch(&self, uri: &str, cx: &App) {
        if self.hub.read(cx).demo.is_none() {
            desktop::open(uri)
        }
    }
}
fn row() -> Div {
    div().flex().items_center().gap(px(8.))
}
fn column() -> Div {
    div().flex().flex_col().gap(px(8.))
}
fn caption(t: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(14.))
        .text_color(hex(DIM_IOS))
        .child(t.into())
}
fn pill(id: impl Into<ElementId>, selected: bool, p: Palette) -> Stateful<Div> {
    row()
        .id(id)
        .h(px(32.))
        .px(px(12.))
        .rounded(px(skins::radius(p)))
        .justify_center()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .bg(if selected {
            hex(p.accent).into()
        } else {
            wa(0.075)
        })
        .text_color(if selected { hex(p.base) } else { hex(TEXT) })
        .when(!selected, |d| d.hover(|s| s.bg(wa(0.14))))
}
const TABS: [(Tab, &str, &str); 8] = [
    (Tab::Home, "home", "Home"),
    (Tab::Lyrics, "music", "Lyrics"),
    (Tab::Controls, "controls", "Controls"),
    (Tab::Discord, "headphones", "Discord"),
    (Tab::Mixer, "wave", "Mixer"),
    (Tab::Clipboard, "copy", "Clipboard"),
    (Tab::Timer, "clock", "Timer"),
    (Tab::Themes, "palette", "Themes"),
];
pub(super) fn header(tab: Tab, h: &Hub, cx: &Context<IslandView>) -> Div {
    let p = palette(h);
    let title = TABS.iter().find(|t| t.0 == tab).unwrap().2;
    let mut bar = row().gap(px(4.)).h(px(36.)).flex_none().child(
        div()
            .w(px(if tab == Tab::Home { 68. } else { 88. }))
            .flex_none()
            .text_size(px(15.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(title),
    );
    for (t, ic, label) in TABS {
        if t == Tab::Lyrics && !h.lyrics_on() {
            continue;
        }
        let active = t == tab;
        bar = bar.child(
            row()
                .id(label)
                .size(px(32.))
                .flex_none()
                .rounded(px(skins::radius(p)))
                .justify_center()
                .cursor_pointer()
                .when(active, |d| d.bg(hex(p.accent)))
                .when(!active, |d| d.hover(|s| s.bg(wa(0.12))))
                .child(icon(
                    ic,
                    17.,
                    if active { hex(p.base).into() } else { wa(0.72) },
                ))
                .on_click(cx.listener(move |v, _, _, cx| {
                    cx.stop_propagation();
                    v.set_tab(t, cx)
                })),
        )
    }
    if p.name == "Harry Potter" {
        bar = bar.child(
            row()
                .id("scar")
                .w(px(24.))
                .h(px(32.))
                .justify_center()
                .cursor_pointer()
                .child(icon("scar", 18., hex(p.accent)))
                .on_click(cx.listener(|v, _, _, cx| {
                    cx.stop_propagation();
                    v.spell = Some(Instant::now());
                    cx.notify();
                })),
        );
    }
    bar
}
pub(super) fn gear(cx: &Context<IslandView>) -> Stateful<Div> {
    row()
        .id("gear")
        .size(px(32.))
        .justify_center()
        .rounded(px(10.))
        .cursor_pointer()
        .hover(|s| s.bg(wa(0.12)))
        .child(icon("gear", 18., wa(0.72)))
        .on_click(cx.listener(|v, _, _, cx| v.open_settings(cx)))
}
fn slider(
    dash: &Dashboard,
    id: impl Into<ElementId>,
    value: f32,
    p: Palette,
    cx: &Context<IslandView>,
    change: impl Fn(&mut IslandView, f32, &mut Context<IslandView>) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let value = dash
        .drag
        .as_ref()
        .filter(|(key, _)| key == &id)
        .map(|(_, x)| *x)
        .unwrap_or(value);
    let start = id.clone();
    let moving = id.clone();
    let release = id.clone();
    let id_end = id.clone();
    let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let probe = notch::probe(bounds.clone());
    let pos = Rc::new(move |x: Pixels| {
        let b = bounds.get();
        ((x - b.origin.x).f() / b.size.width.f().max(1.)).clamp(0., 1.)
    });
    let down = pos.clone();
    let drag = pos.clone();
    row()
        .id(id)
        .relative()
        .h(px(24.))
        .flex_1()
        .cursor_pointer()
        .child(probe)
        .child(
            div()
                .w_full()
                .h(px(8.))
                .rounded_full()
                .bg(wa(0.12))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .rounded_full()
                        .bg(hex(p.accent))
                        .w(relative(value)),
                ),
        )
        .when(p.name == "Harry Potter", |d| {
            d.child(
                div()
                    .absolute()
                    .left(relative(value))
                    .ml(px(-11.))
                    .size(px(22.))
                    .rounded_full()
                    .bg(hex(p.base))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("scar", 20., hex(p.accent))),
            )
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |v, e: &MouseDownEvent, _, cx| {
                v.dashboard.drag = Some((start.clone(), down(e.position.x)));
                cx.notify()
            }),
        )
        .on_mouse_move(cx.listener(move |v, e: &MouseMoveEvent, _, cx| {
            if let Some((key, value)) = &mut v.dashboard.drag {
                if *key == moving && e.pressed_button == Some(MouseButton::Left) {
                    *value = drag(e.position.x);
                    cx.notify()
                }
            }
        }))
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |v, _, _, cx| {
                if v.dashboard
                    .drag
                    .as_ref()
                    .is_some_and(|(key, _)| key == &release)
                {
                    v.dashboard.drag = None;
                    cx.notify()
                }
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |v, e: &MouseUpEvent, _, cx| {
                if v.dashboard
                    .drag
                    .as_ref()
                    .is_some_and(|(key, _)| key == &id_end)
                {
                    v.dashboard.drag = None;
                    change(v, pos(e.position.x), cx);
                    cx.notify()
                }
            }),
        )
}
fn quick(
    id: &'static str,
    ic: &'static str,
    label: &'static str,
    sub: &str,
    active: bool,
    p: Palette,
) -> Stateful<Div> {
    column()
        .id(id)
        .flex_1()
        .gap(px(3.))
        .items_center()
        .cursor_pointer()
        .text_size(px(14.))
        .child(
            row()
                .size(px(52.))
                .mb(px(5.))
                .rounded(px(if matches!(p.name, "Pixel" | "Minecraft") {
                    skins::radius(p)
                } else {
                    26.
                }))
                .when(p.name == "Minecraft", |b| {
                    b.border_b_4().border_color(ba(0.35))
                })
                .justify_center()
                .bg(if active {
                    hex(p.accent).into()
                } else {
                    wa(0.08)
                })
                .hover(|s| s.opacity(0.78))
                .child(icon(ic, 21., if active { hex(p.base) } else { hex(TEXT) })),
        )
        .child(label)
        .child(caption(sub.to_string()))
}
pub(super) fn controls_height() -> f32 {
    if desktop::is_laptop() {
        244.0
    } else {
        176.0
    }
}

fn controls(dash: &Dashboard, h: &Hub, p: Palette, cx: &Context<IslandView>) -> Div {
    let d = &dash.data;
    let tile = || {
        column()
            .flex_1()
            .gap(px(2.))
            .bg(wa(0.06))
            .rounded(px(if matches!(p.name, "Pixel" | "Minecraft") {
                skins::radius(p)
            } else {
                16.
            }))
            .px(px(16.))
            .py(px(8.))
    };
    let mut light = tile().child(
        row()
            .child(icon("clear", 17., wa(0.8)))
            .child("Brightness")
            .child(div().flex_1())
            .child(caption(
                d.brightness.map(|n| format!("{n}%")).unwrap_or_default(),
            )),
    );
    if let Some(n) = d.brightness {
        light = light.child(row().child(slider(
            dash,
            "brightness",
            n as f32 / 100.,
            p,
            cx,
            |v, f, _| v.dispatch(Action::Brightness((f * 100.).round() as u8)),
        )));
    } else {
        light = light.child(
            caption("Open display settings")
                .id("display")
                .h(px(24.))
                .cursor_pointer()
                .on_click(cx.listener(|v, _, _, cx| v.launch("ms-settings:display", cx))),
        )
    }
    let volume = tile()
        .child(
            row()
                .id("master-mute")
                .cursor_pointer()
                .child(icon(
                    if h.muted { "speakerMute" } else { "speaker" },
                    17.,
                    wa(0.8),
                ))
                .child("Volume")
                .child(div().flex_1())
                .child(caption(if h.muted {
                    "Muted".into()
                } else {
                    format!("{:.0}%", h.volume * 100.)
                }))
                .on_click(cx.listener(|v, _, _, cx| v.hub.update(cx, |h, cx| h.toggle_mute(cx)))),
        )
        .child(
            row().child(slider(dash, "master", h.volume, p, cx, |v, f, cx| {
                v.hub.update(cx, |h, cx| h.set_volume(f, cx))
            })),
        );
    let mut buttons = row().justify_between();
    for (i, (ic, label, uri)) in [
        ("wifi", "Wi-Fi", "ms-settings:network-wifi"),
        ("bluetooth", "Bluetooth", "ms-settings:bluetooth"),
        ("clearNight", "Night light", "ms-settings:nightlight"),
        ("bell", "Focus", "ms-settings:quiethours"),
        ("mic", "Mic", "ms-settings:sound"),
        ("search", "Search", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let state = if i < 2 {
            d.radios[i]
        } else if i == 4 {
            d.mic
        } else {
            None
        };
        let sub = match (i, state) {
            (5, _) => "Apps",
            (4, Some(true)) => "Muted",
            (4, Some(false)) => "Live",
            (_, Some(true)) => "On",
            (_, Some(false)) => "Off",
            _ => "Settings",
        };
        buttons = buttons.child(
            quick(label, ic, label, sub, state == Some(true), p).on_click(cx.listener(
                move |v, _, _, cx| match (i, state) {
                    (5, _) => crate::model::post(crate::model::Event::Search),
                    (4, Some(_)) => v.dispatch(Action::Mic),
                    (0 | 1, Some(_)) => {
                        if v.dashboard.send.is_some() {
                            if let Ok(access) =
                                windows::Devices::Radios::Radio::RequestAccessAsync()
                            {
                                let send = v.dashboard.send.clone();
                                std::thread::spawn(move || {
                                    if access.get().ok()
                                        == Some(
                                            windows::Devices::Radios::RadioAccessStatus::Allowed,
                                        )
                                    {
                                        if let Some(tx) = send {
                                            let _ = tx.send(Action::Radio(i));
                                        }
                                    } else {
                                        desktop::open(uri)
                                    }
                                });
                            } else {
                                desktop::open(uri)
                            }
                        }
                    }
                    _ => v.launch(uri, cx),
                },
            )),
        )
    }
    let panel = column()
        .justify_between()
        .h(px(controls_height()))
        .child(row().child(light).child(volume))
        .child(buttons);
    if !desktop::is_laptop() {
        return panel;
    }
    let mut power = row()
        .bg(wa(0.06))
        .h(px(60.))
        .rounded(px(16.))
        .px(px(12.))
        .child(icon("bolt", 19., hex(p.accent)))
        .child(div().flex_1().child(d.power.clone()));
    for (i, name) in ["Saver", "Balanced", "Best"].into_iter().enumerate() {
        power = power.child(
            pill(name, d.mode == Some(i), p)
                .child(name)
                .on_click(cx.listener(move |v, _, _, _| v.dispatch(Action::Mode(i)))),
        )
    }
    panel.child(power)
}
fn mixer(dash: &Dashboard, p: Palette, cx: &Context<IslandView>) -> Div {
    let d = &dash.data;
    let mut list = column().id("sessions").h(px(208.)).overflow_y_scroll();
    for (i, app) in d.apps.iter().enumerate() {
        let key = app.id.clone();
        let mute = key.clone();
        list = list.child(
            row()
                .flex_none()
                .h(px(46.))
                .rounded(px(12.))
                .bg(wa(0.06))
                .px(px(12.))
                .child(icon("speaker", 17., wa(0.7)))
                .child(div().w(px(152.)).truncate().child(app.name.clone()))
                .child(
                    caption(if app.muted {
                        "Muted".into()
                    } else {
                        format!("{:.0}%", app.level * 100.)
                    })
                    .w(px(48.)),
                )
                .child(slider(
                    dash,
                    ("mix", i),
                    app.level,
                    p,
                    cx,
                    move |v, f, _| v.dispatch(Action::Mix(key.clone(), Some(f))),
                ))
                .child(
                    pill(("mute", i), false, p)
                        .px(px(8.))
                        .when(app.muted, |b| b.bg(hex(0xbb363c)))
                        .child(icon(
                            if app.muted { "speakerMute" } else { "speaker" },
                            16.,
                            gpui::white(),
                        ))
                        .on_click(cx.listener(move |v, _, _, _| {
                            v.dispatch(Action::Mix(mute.clone(), None))
                        })),
                ),
        )
    }
    if d.apps.is_empty() {
        list = list.child(caption("No audio sessions on the default output"))
    }
    let mut devices = row().id("outputs").flex_1().min_w_0().overflow_x_scroll();
    for (i, (name, id, active)) in d.outputs.iter().enumerate() {
        let key = id.clone();
        devices = devices.child(
            pill(("output", i), *active, p)
                .flex_none()
                .child(div().max_w(px(216.)).truncate().child(name.clone()))
                .on_click(cx.listener(move |v, _, _, _| v.dispatch(Action::Output(key.clone())))),
        );
    }
    column()
        .child(
            row().child(caption("Play through")).child(devices).child(
                pill("sound-settings", false, p)
                    .child(icon("gear", 16., hex(p.accent)))
                    .on_click(cx.listener(|v, _, _, cx| v.launch("ms-settings:sound", cx))),
            ),
        )
        .child(caption(if d.message.is_empty() {
            "Apps".to_string()
        } else {
            d.message.clone()
        }))
        .child(list)
}
fn voice(d: &Desktop, p: Palette, cx: &Context<IslandView>) -> Div {
    let voice = &d.voice;
    let connected = !voice.channel.is_empty();
    let (channel, server) = voice
        .channel
        .split_once(" / ")
        .unwrap_or((&voice.channel, "Discord"));
    let banner = row()
        .id("open-discord")
        .cursor_pointer()
        .gap(px(16.))
        .rounded(px(16.))
        .bg(hex(0x202447))
        .px(px(20.))
        .h(px(84.))
        .child(icon("headphones", 24., hex(0xb7beff)))
        .child(
            column()
                .gap(px(2.))
                .flex_1()
                .min_w_0()
                .child(caption(server.to_string()))
                .child(
                    div()
                        .truncate()
                        .text_size(px(20.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(if connected {
                            channel.to_string()
                        } else {
                            "Open Discord".into()
                        }),
                ),
        )
        .child(icon("chevRight", 16., wa(0.65)))
        .on_click(cx.listener(|v, _, _, cx| v.launch("discord://-/channels/@me", cx)));
    let page = column().gap(px(8.)).child(banner);
    if !connected {
        return page.child(caption(
            "Join a call and keep the Discord desktop window open to use voice controls",
        ));
    }
    let mut people = row().id("people").overflow_x_scroll().h(px(34.));
    for member in &voice.members {
        people = people.child(
            div()
                .flex_none()
                .px(px(12.))
                .py(px(4.))
                .rounded(px(8.))
                .bg(wa(0.08))
                .child(member.clone()),
        )
    }
    let count = voice.members.len();
    let mut actions = row().mt(px(4.));
    for (id, ic, label, state) in [
        ("mute", "mic", "Mute", voice.mute),
        ("deafen", "headphones", "Deafen", voice.deaf),
        ("leave", "exit", "Leave", Some(false)),
    ] {
        let sub = match (id, state) {
            ("leave", _) => "Hang up",
            (_, None) => "Unavailable",
            (_, Some(true)) => "On",
            ("mute", _) => "Live",
            _ => "Off",
        };
        actions = actions.child(
            quick(id, ic, label, sub, state == Some(true), p).when(state.is_some(), |b| {
                b.on_click(cx.listener(move |v, _, _, _| v.dispatch(Action::Voice(id))))
            }),
        )
    }
    page.child(caption(if count == 0 {
        "Show the voice channel in Discord’s sidebar to see members".into()
    } else {
        format!("{count} in voice")
    }))
    .child(people)
    .child(actions)
}

fn clipboard(dash: &Dashboard, p: Palette, cx: &Context<IslandView>) -> Div {
    let d = &dash.data;
    let mut filters = row();
    for (i, label) in ["All", "Text", "Links", "Pictures", "Files"]
        .into_iter()
        .enumerate()
    {
        filters = filters.child(pill(label, dash.filter == i, p).child(label).on_click(
            cx.listener(move |v, _, _, cx| {
                v.dashboard.filter = i;
                v.dashboard.clear = None;
                cx.notify()
            }),
        ))
    }
    let mut items = d
        .clips
        .iter()
        .filter(|c| dash.filter == 0 || dash.filter == c.kind)
        .collect::<Vec<_>>();
    items.sort_by_key(|c| !dash.pins.contains(&c.id));
    let keys = items
        .iter()
        .filter(|c| !dash.pins.contains(&c.id))
        .map(|c| c.id.clone())
        .collect::<Vec<_>>();
    filters = filters.child(div().flex_1());
    if !keys.is_empty() {
        filters = filters.child(
            pill("clear", false, p)
                .child(if dash.clear.is_some() {
                    "Confirm clear"
                } else {
                    "Clear"
                })
                .on_click(cx.listener(move |v, _, _, cx| {
                    if let Some(confirmed) = v.dashboard.clear.take() {
                        v.dispatch(Action::Clear(confirmed))
                    } else {
                        v.dashboard.clear = Some(keys.clone());
                    }
                    cx.notify()
                })),
        )
    }
    let mut list = column().id("history").h(px(192.)).overflow_y_scroll();
    if !d.history {
        list = list.child(
            pill("enable", false, p)
                .child("Open Windows clipboard history settings")
                .on_click(cx.listener(|v, _, _, cx| v.launch("ms-settings:clipboard", cx))),
        )
    } else if items.is_empty() {
        list = list.child(caption("No matching items in Windows history"))
    }
    for (i, item) in items.into_iter().enumerate() {
        let key = item.id.clone();
        let pin = key.clone();
        let pinned = dash.pins.contains(&key);
        list = list.child(
            row()
                .h(px(42.))
                .flex_none()
                .rounded(px(12.))
                .px(px(8.))
                .bg(wa(0.06))
                .child(
                    row()
                        .id(("clip", i))
                        .min_w_0()
                        .flex_1()
                        .cursor_pointer()
                        .child(icon(
                            ["copy", "copy", "link", "camera", "folder"][item.kind],
                            16.,
                            wa(0.64),
                        ))
                        .child(div().truncate().flex_1().child(item.label.clone()))
                        .child(caption(item.age.clone()))
                        .on_click(
                            cx.listener(move |v, _, _, _| v.dispatch(Action::Copy(key.clone()))),
                        ),
                )
                .child(
                    pill(("pin", i), pinned, p)
                        .px(px(8.))
                        .child(icon(
                            "tack",
                            16.,
                            if pinned { hex(p.base) } else { hex(TEXT) },
                        ))
                        .on_click(cx.listener(move |v, _, _, cx| {
                            if !v.dashboard.pins.remove(&pin) {
                                v.dashboard.pins.insert(pin.clone());
                            }
                            v.dashboard.clear = None;
                            cx.notify()
                        })),
                ),
        )
    }
    column()
        .child(filters)
        .child(list)
        .child(caption(if dash.clear.is_some() {
            "Delete visible unpinned items from Windows history?".into()
        } else if d.message.is_empty() {
            "Click to copy  ·  Pins last for this session".into()
        } else {
            d.message.clone()
        }))
}
pub(super) fn page(v: &IslandView, tab: Tab, h: &Hub, cx: &Context<IslandView>) -> AnyElement {
    let dash = &v.dashboard;
    let p = palette(h);
    let d = &dash.data;
    let body = match tab {
        Tab::Themes => skins::gallery(p, cx),
        _ if !dash.loaded => column().child(caption("Reading Windows controls…")),
        Tab::Controls => controls(dash, h, p, cx),
        Tab::Mixer => mixer(dash, p, cx),
        Tab::Discord => voice(d, p, cx),
        Tab::Clipboard => clipboard(dash, p, cx),
        _ => div(),
    };
    body.text_size(px(14.))
        .text_color(hex(TEXT))
        .into_any_element()
}
