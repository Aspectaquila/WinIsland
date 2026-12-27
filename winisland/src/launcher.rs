use crate::{
    app::AppState,
    input::{SubmitEvent, TextInput},
    island::parts::icon,
    theme::*,
};
use gpui::{prelude::FluentBuilder, *};
use std::{
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use windows::{
    core::{Result as WinResult, PWSTR},
    Win32::{System::Com::*, UI::Shell::*},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    App,
    Folder,
    File,
}
#[derive(Clone)]
struct Entry {
    name: String,
    key: String,
    target: String,
    kind: Kind,
}
impl Entry {
    fn new(name: String, target: String, kind: Kind) -> Self {
        Self {
            key: name.to_lowercase(),
            name,
            target,
            kind,
        }
    }
}

unsafe fn take_text(s: PWSTR) -> String {
    let value = s.to_string().unwrap_or_default();
    CoTaskMemFree(Some(s.0.cast()));
    value
}
unsafe fn applications(items: &mut Vec<Entry>) -> WinResult<()> {
    let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
    let iter: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
    loop {
        let mut next = [None];
        iter.Next(&mut next, None)?;
        let [Some(item)] = next else { break };
        if let (Ok(name), Ok(id)) = (
            item.GetDisplayName(SIGDN_NORMALDISPLAY)
                .map(|p| take_text(p)),
            item.GetDisplayName(SIGDN_PARENTRELATIVEPARSING)
                .map(|p| take_text(p)),
        ) {
            if !name.is_empty() && !id.is_empty() {
                items.push(Entry::new(
                    name,
                    format!(r"shell:AppsFolder\{id}"),
                    Kind::App,
                ));
            }
        }
    }
    Ok(())
}

fn scan(roots: Vec<PathBuf>, recursive: bool, items: &mut Vec<Entry>) {
    let mut dirs = std::collections::VecDeque::from(roots);
    while let Some(dir) = dirs.pop_front() {
        let Ok(files) = dir.read_dir() else { continue };
        for file in files.flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            if name.starts_with('.')
                || matches!(name.as_str(), "node_modules" | "target" | "__pycache__") && recursive
            {
                continue;
            }
            let Ok(info) = file.metadata() else { continue };
            let flags = info.file_attributes();
            if flags & 6 != 0 {
                continue;
            }
            let path = file.path();
            let kind = if info.is_dir() {
                if recursive && flags & 0x400 == 0 {
                    dirs.push_back(path.clone());
                }
                Kind::Folder
            } else {
                Kind::File
            };
            items.push(Entry::new(name, path.to_string_lossy().into_owned(), kind));
            if items.len() >= 100_000 {
                return;
            }
        }
    }
}
type Index = Arc<Vec<Entry>>;
static CACHE: Mutex<Option<(Instant, Index)>> = Mutex::new(None);
fn index() -> Index {
    let mut cache = CACHE.lock().unwrap();
    if let Some((at, data)) = cache.as_ref() {
        if at.elapsed() < Duration::from_secs(60) {
            return data.clone();
        }
    }
    let mut items = Vec::new();
    let mut roots = Vec::new();
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let _ = applications(&mut items);
        for id in [
            FOLDERID_Desktop,
            FOLDERID_Documents,
            FOLDERID_Downloads,
            FOLDERID_Music,
            FOLDERID_Pictures,
            FOLDERID_Videos,
        ] {
            if let Ok(value) = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) {
                let path = PathBuf::from(take_text(value));
                if let Some(name) = path.file_name() {
                    items.push(Entry::new(
                        name.to_string_lossy().into_owned(),
                        path.to_string_lossy().into_owned(),
                        Kind::Folder,
                    ));
                    roots.push(path);
                }
            }
        }
        if com {
            CoUninitialize()
        }
    }
    scan(roots, true, &mut items);
    items.sort_unstable_by(|a, b| (a.kind, &a.key, &a.target).cmp(&(b.kind, &b.key, &b.target)));
    let data = Arc::new(items);
    *cache = Some((Instant::now(), data.clone()));
    data
}
fn search(data: &[Entry], query: &str) -> Vec<Entry> {
    let mut local = Vec::new();
    let mut q = query.trim();
    let mut entries = data;
    if Path::new(q).is_absolute() && q.as_bytes().get(1) == Some(&b':') {
        if let Some(i) = q.rfind(['\\', '/']) {
            scan(vec![PathBuf::from(&q[..=i])], false, &mut local);
            entries = &local;
            q = &q[i + 1..];
        }
    }
    let key = q.to_lowercase();
    let words: Vec<_> = key.split_whitespace().collect();
    let mut hits = Vec::new();
    for e in entries {
        let score = if e.key == key {
            0
        } else if e.key.starts_with(&key) {
            1
        } else if words.iter().all(|w| e.key.contains(w)) {
            2
        } else {
            continue;
        };
        hits.push((score, e));
    }
    hits.sort_unstable_by_key(|(score, e)| {
        (
            *score,
            e.kind,
            if key.is_empty() { 0 } else { e.key.len() },
            &e.key,
            &e.target,
        )
    });
    hits.into_iter().take(100).map(|(_, e)| e.clone()).collect()
}
pub struct Launcher {
    input: Entity<TextInput>,
    results: Vec<Entry>,
    selected: usize,
    task: Option<Task<()>>,
    pending: bool,
    failed: bool,
    query: String,
}
pub fn open(cx: &mut App) {
    if let Some(handle) = cx.global::<AppState>().launcher {
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            return;
        }
    }
    let bounds = Bounds::centered(None, size(px(660.), px(464.)), cx);
    let handle = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            kind: WindowKind::PopUp,
            show: false,
            focus: false,
            titlebar: None,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        |window, cx| {
            if let Some(hwnd) = crate::win::hwnd_of(window) {
                crate::win::style_launcher(hwnd);
            }
            window.set_window_title("WinIsland Search");
            cx.new(|cx| Launcher::new(window, cx))
        },
    );
    if let Ok(handle) = handle {
        cx.global_mut::<AppState>().launcher = Some(handle);
        let _ = handle.update(cx, |_, w, _| w.activate_window());
    }
}
impl Launcher {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            let mut field = TextInput::new("Search apps, files and folders", cx);
            field.font_size = 18.;
            field
        });
        input.focus_handle(cx).focus(window);
        cx.observe(&input, |s, input, cx| {
            let q = input.read(cx).text();
            if q != s.query {
                s.query = q;
                s.refresh(cx)
            }
        })
        .detach();
        cx.subscribe_in(&input, window, |s, _, _: &SubmitEvent, w, cx| {
            s.launch(w, cx)
        })
        .detach();
        cx.observe_window_activation(window, |_, w, _| {
            if !w.is_window_active() {
                w.remove_window()
            }
        })
        .detach();
        let mut s = Self {
            input,
            results: Vec::new(),
            selected: 0,
            task: None,
            pending: false,
            failed: false,
            query: String::new(),
        };
        s.refresh(cx);
        s
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.pending = true;
        self.failed = false;
        self.selected = 0;
        self.results.clear();
        let q = self.query.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let results = cx
                .background_executor()
                .spawn(async move { search(&index(), &q) })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.results = results;
                s.pending = false;
                cx.notify()
            });
        }));
        cx.notify()
    }
    fn launch(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(e) = self.results.get(self.selected) else {
            return;
        };
        let target = e.target.clone();
        let handle = w.window_handle();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let ok = crate::desktop::try_open(&target);
            if com {
                CoUninitialize();
            }
            let _ = tx.send(ok);
        });
        cx.spawn(async move |this, cx| {
            let ok = rx.await.unwrap_or(false);
            let _ = handle.update(cx, |_, w, cx| {
                if ok {
                    w.remove_window()
                } else {
                    let _ = this.update(cx, |s, cx| {
                        s.failed = true;
                        cx.notify()
                    });
                }
            });
        })
        .detach();
    }
    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.results.len().saturating_sub(1));
        self.failed = false;
        cx.notify()
    }
}
fn row() -> Div {
    div().flex().items_center()
}
impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette(cx.global::<AppState>().hub.read(cx));
        let mut list = div().flex().flex_col().flex_1().p(px(8.));
        if self.results.is_empty() {
            list = list
                .items_center()
                .justify_center()
                .gap(px(12.))
                .text_color(hex(DIM))
                .child(icon("search", 28., hex(p.accent)))
                .child(if self.pending {
                    "Searching…"
                } else {
                    "No matches"
                })
                .when(!self.pending, |s| {
                    s.child(
                        div()
                            .text_size(px(14.))
                            .child("Try a shorter name or type a full folder path"),
                    )
                });
        }
        let start = self.selected.saturating_sub(6);
        for (i, e) in self.results.iter().enumerate().skip(start).take(7) {
            let (glyph, label) = match e.kind {
                Kind::App => ("application", "App"),
                Kind::Folder => ("folder", "Folder"),
                Kind::File => ("document", "File"),
            };
            let selected = i == self.selected;
            list = list.child(
                row()
                    .id(i)
                    .h(px(48.))
                    .px(px(12.))
                    .gap(px(12.))
                    .rounded(px(10.))
                    .cursor_pointer()
                    .when(selected, |s| s.bg(wa(0.11)))
                    .when(!selected, |s| s.hover(|s| s.bg(wa(0.055))))
                    .child(icon(
                        glyph,
                        20.,
                        if selected { hex(p.accent) } else { hex(DIM) },
                    ))
                    .child(div().flex_1().min_w_0().truncate().child(e.name.clone()))
                    .child(div().text_color(hex(DIM)).text_size(px(14.)).child(label))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.selected = i;
                        s.launch(w, cx)
                    })),
            );
        }
        let detail = if self.failed {
            "Couldn’t open this result".into()
        } else if let Some(e) = self
            .results
            .get(self.selected)
            .filter(|e| e.kind != Kind::App)
        {
            e.target.clone()
        } else {
            "WinIsland Search".into()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(hex(p.base))
            .text_color(hex(TEXT))
            .font_family(FONT_TEXT)
            .text_size(px(16.))
            .rounded(px(20.))
            .overflow_hidden()
            .on_key_down(cx.listener(
                |s, e: &KeyDownEvent, w, cx| match e.keystroke.key.as_str() {
                    "escape" => w.remove_window(),
                    "up" => s.step(-1, cx),
                    "down" => s.step(1, cx),
                    "pageup" => s.step(-7, cx),
                    "pagedown" => s.step(7, cx),
                    _ => {}
                },
            ))
            .on_scroll_wheel(cx.listener(|s, e: &ScrollWheelEvent, _, cx| {
                let dy = e.delta.pixel_delta(px(16.)).y;
                if dy != px(0.) {
                    s.step(if dy > px(0.) { -1 } else { 1 }, cx)
                }
            }))
            .child(
                row()
                    .h(px(64.))
                    .px(px(20.))
                    .gap(px(12.))
                    .border_b_1()
                    .border_color(wa(0.1))
                    .child(icon("winisland", 24., wa(0.58)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .h(px(24.))
                            .child(self.input.clone()),
                    )
                    .child(div().text_size(px(14.)).text_color(hex(DIM)).child("Esc")),
            )
            .child(list)
            .child(
                row()
                    .h(px(48.))
                    .px(px(20.))
                    .gap(px(16.))
                    .text_size(px(14.))
                    .border_t_1()
                    .border_color(wa(0.1))
                    .text_color(hex(DIM))
                    .child(div().flex_1().min_w_0().truncate().child(detail))
                    .when(!self.results.is_empty(), |r| {
                        r.child("↑ ↓  Select")
                            .child(div().text_color(hex(p.accent)).child("Enter  Open"))
                    }),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::{index, search, Entry, Kind};
    #[test]
    fn ranking() {
        let items = vec![
            Entry::new("Notepad".into(), "".into(), Kind::App),
            Entry::new("Note".into(), "".into(), Kind::Folder),
            Entry::new("My notes.md".into(), "".into(), Kind::File),
        ];
        assert_eq!(
            search(&items, "NOTE")
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
            ["Note", "Notepad", "My notes.md"]
        );
        assert_eq!(search(&items, "md my").len(), 1);
        assert!(search(&items, "missing").is_empty());
    }
    #[test]
    fn installed_apps() {
        let data = index();
        assert!(data.iter().any(|e| e.kind == Kind::App));
        assert!(data.iter().any(|e| e.kind == Kind::Folder));
    }
}
