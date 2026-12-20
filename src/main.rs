mod model;
mod paint;
mod ui;
use Tool::*;
use gpui::{prelude::*, *};
use model::{COLORS, Doc, INK, Item, Picture, Pt, SHEET, Scene, TOOLS, Tool};
use std::{path::PathBuf, sync::Arc, time::Duration};
use unicode_segmentation::UnicodeSegmentation;

const LEFT: f32 = 60.;
const TOP: f32 = 108.;
const BOTTOM: f32 = 40.;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cmd {
    Tool(Tool),
    Color(u32),
    Width(f32),
    Undo,
    Redo,
    Clear,
    Paste,
    Mode,
    Theme,
    Zoom(f32),
    Fit,
    Reset,
    Export,
    SaveAs(bool),
    Done,
}
enum Drag {
    Draw(Item),
    Pan(Pt, Pt),
    Move {
        idx: usize,
        start: Pt,
        before: Scene,
        resize: bool,
    },
}
struct Edit {
    idx: usize,
    pos: usize,
    all: bool,
    before: Scene,
}
struct Drawt {
    focus: FocusHandle,
    doc: Doc,
    path: PathBuf,
    undo: Vec<Scene>,
    redo: Vec<Scene>,
    tool: Tool,
    drag: Option<Drag>,
    selected: Option<usize>,
    edit: Option<Edit>,
    space: bool,
    color: u32,
    highlight: u32,
    widths: [f32; 12],
    size: Pt,
    show_export: bool,
    frame: Option<Arc<RenderImage>>,
    dirty: bool,
    save_task: Option<Task<()>>,
    pending: bool,
    status: String,
    notice: String,
}
impl Drawt {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        #[cfg(feature = "visual-test")]
        if let Some(folder) = std::env::var_os("DRAWT_VISUAL_TEST") {
            let dir = PathBuf::from(folder);
            cx.on_next_frame(window, move |_, win, cx| {
                cx.on_next_frame(win, move |s, win, cx| {
                    win.render_to_image()
                        .unwrap()
                        .save(dir.join("light.png"))
                        .unwrap();
                    s.doc.dark = true;
                    s.doc.infinite = false;
                    s.doc.fit(s.size);
                    s.show_export = true;
                    s.begin_text(Pt(-350., -140.), None);
                    s.insert("Çizim defteri  •  İstanbul\nİğde, çiçek ve gökyüzü");
                    let mut arrow = Item::new(Arrow, COLORS[8], 8., Pt(-360., -24.));
                    arrow.extend(Pt(215., -24.), false);
                    s.doc.items.push(Arc::new(arrow));
                    s.update_view(cx);
                    cx.on_next_frame(win, move |_, win, cx| {
                        win.render_to_image()
                            .unwrap()
                            .save(dir.join("dark.png"))
                            .unwrap();
                        cx.quit();
                    });
                });
            });
        }
        let mut path = Doc::path();
        let mut notice = String::new();
        let doc = Doc::load(&path).unwrap_or_else(|_| {
            path.set_file_name(format!("kurtarma-{}.json", std::process::id()));
            notice = "Kayıt okunamadı. Yeni çalışma ayrı bir dosyaya kaydedilecek.".into();
            Doc::default()
        });
        cx.set_window_appearance(Some(if doc.dark {
            WindowAppearance::Dark
        } else {
            WindowAppearance::Light
        }));
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.on_app_quit(|this, _| {
            this.flush();
            async {}
        })
        .detach();
        cx.on_release(|this, _| this.flush()).detach();
        Self {
            focus,
            doc,
            path,
            undo: vec![],
            redo: vec![],
            tool: Pen,
            drag: None,
            selected: None,
            edit: None,
            space: false,
            color: INK,
            highlight: COLORS[5],
            widths: [1., 1., 3., 12., 28., 24., 3., 3., 3., 3., 28., 1.],
            size: Pt::default(),
            show_export: false,
            frame: None,
            dirty: true,
            save_task: None,
            pending: false,
            status: "Otomatik kayıt".into(),
            notice,
        }
    }
    fn flush(&mut self) {
        if !self.pending {
            return;
        }
        match self.doc.save(&self.path) {
            Ok(()) => {
                self.pending = false;
                self.status = "Kaydedildi".into()
            }
            Err(e) => {
                eprintln!("{e}");
                self.status = "Kaydedilemedi".into()
            }
        }
    }
    fn update_view(&mut self, cx: &mut Context<Self>) {
        self.dirty = true;
        cx.notify()
    }
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.update_view(cx);
        self.pending = true;
        self.status = "Kaydediliyor…".into();
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(380))
                .await;
            let _ = this.update(cx, |s, cx| {
                s.flush();
                cx.notify()
            });
        }));
    }
    fn remember(&mut self, before: Scene) {
        if self.undo.len() >= 100 {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear()
    }
    fn checkpoint(&mut self) {
        self.remember(self.doc.items.clone())
    }
    fn active(&self) -> Tool {
        self.selected
            .map(|i| self.doc.items[i].tool)
            .unwrap_or(self.tool)
    }
    fn width(&self) -> f32 {
        self.selected
            .map(|i| self.doc.items[i].width)
            .unwrap_or(self.widths[self.tool as usize])
    }
    fn pigment(&self) -> u32 {
        self.selected
            .map(|i| self.doc.items[i].color)
            .unwrap_or(if self.tool == Marker {
                self.highlight
            } else {
                self.color
            })
    }
    fn world(&self, pos: Point<Pixels>) -> Pt {
        let p = Pt(f32::from(pos.x) - LEFT, f32::from(pos.y) - TOP);
        self.doc.view(self.size).0.add(p.mul(1. / self.doc.zoom))
    }
    fn finish_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = self.edit.take() {
            let it = &self.doc.items[e.idx];
            let empty = it.text.trim().is_empty();
            let original = e.before.get(e.idx);
            let modified = original
                .map(|old| old.text != it.text || old.width != it.width || old.color != it.color)
                .unwrap_or(!empty);
            if empty {
                self.doc.items.remove(e.idx);
            }
            if modified {
                self.remember(e.before);
            }
            self.selected = None;
            self.changed(cx)
        }
    }
    fn begin_text(&mut self, p: Pt, hit: Option<usize>) {
        let before = self.doc.items.clone();
        let idx = hit.unwrap_or_else(|| {
            self.doc.items.push(Arc::new(Item::new(
                Text,
                self.color,
                self.widths[Text as usize],
                p,
            )));
            self.doc.items.len() - 1
        });
        let pos = paint::index_at(&self.doc.items[idx], p);
        self.tool = Text;
        self.selected = Some(idx);
        self.edit = Some(Edit {
            idx,
            pos,
            all: false,
            before,
        })
    }
    fn insert(&mut self, s: &str) {
        if let Some(e) = &mut self.edit {
            let it = Arc::make_mut(&mut self.doc.items[e.idx]);
            if e.all {
                it.text.clear();
                e.pos = 0;
                e.all = false
            }
            let input = s
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\t', "    ");
            it.text.insert_str(e.pos, &input);
            e.pos += input.len()
        }
    }
    fn down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.notice.clear();
        if self.show_export {
            self.show_export = false;
            cx.notify();
            return;
        }
        let p = self.world(e.position);
        if self.space || self.tool == Hand || e.button == MouseButton::Middle {
            self.drag = Some(Drag::Pan(
                Pt(e.position.x.into(), e.position.y.into()),
                self.doc.center,
            ));
            cx.notify();
            return;
        }
        if let Some(edit) = &mut self.edit {
            let it = &self.doc.items[edit.idx];
            if it.bounds().pad(4. / self.doc.zoom).has(p) {
                edit.pos = paint::index_at(it, p);
                edit.all = e.click_count >= 2;
                self.update_view(cx);
                return;
            }
        }
        self.finish_edit(cx);
        if !self.doc.infinite && !SHEET.has(p) {
            return;
        }
        let tol = 5. / self.doc.zoom;
        let resize = self.selected.filter(|&i| {
            self.doc.items[i].tool == Photo
                && self.doc.items[i].bounds().1.sub(p).length() < tol * 2.5
        });
        self.selected = None;
        if self.tool == Text {
            let hit = self
                .doc
                .items
                .iter()
                .rposition(|x| x.tool == Text && x.hit(p, tol));
            self.begin_text(p, hit);
        } else if self.tool == Select {
            if let Some(idx) = resize.or_else(|| self.doc.items.iter().rposition(|x| x.hit(p, tol)))
            {
                if e.click_count >= 2 && self.doc.items[idx].tool == Text {
                    self.begin_text(p, Some(idx))
                } else {
                    self.selected = Some(idx);
                    self.drag = Some(Drag::Move {
                        idx,
                        start: p,
                        before: self.doc.items.clone(),
                        resize: resize.is_some(),
                    })
                }
            }
        } else {
            self.drag = Some(Drag::Draw(Item::new(
                self.tool,
                self.pigment(),
                self.width(),
                p,
            )))
        }
        self.update_view(cx)
    }
    fn moved(&mut self, e: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.drag.is_none() {
            return;
        }
        if e.pressed_button.is_none() {
            self.end_drag(cx);
            return;
        }
        let p = self.world(e.position);
        match self.drag.as_mut().unwrap() {
            Drag::Pan(start, center) => {
                let pos = Pt(e.position.x.into(), e.position.y.into());
                self.doc.center = center.sub(pos.sub(*start).mul(1. / self.doc.zoom));
            }
            Drag::Draw(it) => it.extend(p, e.modifiers.shift),
            Drag::Move {
                idx,
                start,
                before,
                resize,
            } => {
                let diff = p.sub(*start);
                let it = Arc::make_mut(&mut self.doc.items[*idx]);
                let pts = &before[*idx].pts;
                if *resize {
                    let d = pts[1].sub(pts[0]);
                    let factor = ((d.0 + diff.0) / d.0).clamp(0.02, 100.);
                    it.pts[1] = pts[0].add(d.mul(factor));
                } else {
                    for (pt, orig) in it.pts.iter_mut().zip(pts) {
                        *pt = orig.add(diff)
                    }
                }
            }
        }
        self.update_view(cx)
    }
    fn up(&mut self, e: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let p = self.world(e.position);
        if let Some(Drag::Draw(it)) = &mut self.drag
            && p != it.pts[0]
        {
            it.extend(p, e.modifiers.shift);
        }
        self.end_drag(cx)
    }
    fn end_drag(&mut self, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag.take() {
            match drag {
                Drag::Draw(it) if it.tool.free() || it.pts.len() > 1 => {
                    self.checkpoint();
                    self.doc.items.push(Arc::new(it))
                }
                Drag::Move { idx, before, .. } if before[idx].pts != self.doc.items[idx].pts => {
                    self.remember(before)
                }
                _ => {}
            }
            self.changed(cx)
        }
    }
    fn paste(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        let clip = cx
            .read_from_clipboard()
            .ok_or_else(|| anyhow::anyhow!("Pano boş"))?;
        let bytes = match clip.entries.into_iter().next() {
            Some(ClipboardEntry::Image(img)) => img.bytes,
            Some(ClipboardEntry::ExternalPaths(paths)) if !paths.paths().is_empty() => {
                std::fs::read(&paths.paths()[0])?
            }
            Some(ClipboardEntry::String(s)) => {
                if self.edit.is_none() {
                    self.begin_text(
                        self.doc.center.sub(self.size.mul(0.18 / self.doc.zoom)),
                        None,
                    )
                }
                self.insert(&s.text);
                self.changed(cx);
                return Ok(());
            }
            _ => anyhow::bail!("Panoda görsel veya metin bulunamadı"),
        };
        let pic = Picture::decode(&bytes).map_err(|_| anyhow::anyhow!("Bu görsel açılamadı"))?;
        let pix = pic.pixels().unwrap();
        let image_size = Pt(pix.width() as f32, pix.height() as f32);
        let viewport = self.size.mul(0.75 / self.doc.zoom);
        let factor = (viewport.0 / image_size.0)
            .min(viewport.1 / image_size.1)
            .min(1.);
        let half = image_size.mul(factor * 0.5);
        self.finish_edit(cx);
        self.checkpoint();
        let mut it = Item::new(Photo, INK, 1., self.doc.center.sub(half));
        it.pts.push(self.doc.center.add(half));
        it.picture = Some(Arc::new(pic));
        self.tool = Select;
        self.selected = Some(self.doc.items.len());
        self.doc.items.push(Arc::new(it));
        self.changed(cx);
        Ok(())
    }
    fn save_as(&mut self, jpeg: bool, cx: &mut Context<Self>) {
        let desktop = PathBuf::from(std::env::var_os("HOME").unwrap()).join("Desktop");
        let ext = if jpeg { "jpg" } else { "png" };
        let popup = cx.prompt_for_new_path(&desktop, Some(&format!("Drawt.{ext}")));
        let doc = self.doc.clone();
        cx.spawn(async move |this, cx| {
            let result = async {
                let Some(mut path) = popup.await?? else {
                    return Ok(String::new());
                };
                let suffix = path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_ascii_lowercase();
                if suffix != ext && !(jpeg && suffix == "jpeg") {
                    let mut name = path.into_os_string();
                    name.push(format!(".{ext}"));
                    path = name.into();
                    anyhow::ensure!(!path.exists(), "Bu isimde dosya var. Başka bir isim seç.");
                }
                let (w, h) = cx
                    .background_executor()
                    .spawn(async move { paint::export(&doc, &path, jpeg) })
                    .await?;
                Ok::<_, anyhow::Error>(format!(
                    "{} kaydedildi  ·  {w} × {h}",
                    ext.to_ascii_uppercase()
                ))
            }
            .await;
            let _ = this.update(cx, |s, cx| {
                s.notice = result.unwrap_or_else(|e| format!("Kayıt hatası · {e}"));
                cx.notify()
            });
        })
        .detach();
    }
    fn act(&mut self, cmd: Cmd, cx: &mut Context<Self>) {
        self.end_drag(cx);
        self.notice.clear();
        if cmd != Cmd::Export {
            self.show_export = false
        }
        if matches!(
            cmd,
            Cmd::Tool(_)
                | Cmd::Undo
                | Cmd::Redo
                | Cmd::Clear
                | Cmd::Mode
                | Cmd::SaveAs(_)
                | Cmd::Done
        ) {
            self.finish_edit(cx);
            self.selected = None
        }
        match cmd {
            Cmd::Tool(t) => {
                self.tool = t;
                self.update_view(cx);
                return;
            }
            Cmd::Color(c) => {
                if self.active() == Marker {
                    self.highlight = c
                } else {
                    self.color = c
                }
                if let Some(i) = self.selected {
                    if self.edit.is_none() {
                        self.checkpoint()
                    }
                    Arc::make_mut(&mut self.doc.items[i]).color = c
                } else {
                    cx.notify();
                    return;
                }
            }
            Cmd::Width(w) => {
                let tool = self.active();
                let w = w.clamp(
                    if tool == Text { 6. } else { 1. },
                    if tool == Text { 180. } else { 120. },
                );
                self.widths[tool as usize] = w;
                if let Some(i) = self.selected {
                    if self.edit.is_none() {
                        self.checkpoint()
                    }
                    Arc::make_mut(&mut self.doc.items[i]).width = w
                } else {
                    cx.notify();
                    return;
                }
            }
            Cmd::Undo => {
                if let Some(prev) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.doc.items, prev))
                }
            }
            Cmd::Redo => {
                if let Some(next) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.doc.items, next))
                }
            }
            Cmd::Clear => {
                if !self.doc.items.is_empty() {
                    self.checkpoint();
                    self.doc.items.clear();
                    self.doc.fit(self.size)
                }
            }
            Cmd::Paste => {
                if let Err(e) = self.paste(cx) {
                    self.notice = e.to_string()
                }
                cx.notify();
                return;
            }
            Cmd::Theme => {
                self.doc.dark = !self.doc.dark;
                cx.set_window_appearance(Some(if self.doc.dark {
                    WindowAppearance::Dark
                } else {
                    WindowAppearance::Light
                }))
            }
            Cmd::Mode => {
                self.doc.infinite = !self.doc.infinite;
                self.doc.fit(self.size)
            }
            Cmd::Fit => self.doc.fit(self.size),
            Cmd::Zoom(f) => self.doc.zoom_at(self.doc.zoom * f, self.doc.center),
            Cmd::Reset => self.doc.zoom = 1.,
            Cmd::Export => {
                self.show_export = !self.show_export;
                cx.notify();
                return;
            }
            Cmd::SaveAs(jpeg) => {
                self.save_as(jpeg, cx);
                cx.notify();
                return;
            }
            Cmd::Done => {}
        }
        self.changed(cx)
    }
    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        let key = k.key.as_str();
        let m = k.modifiers;
        if m.platform || m.control {
            match key {
                "q" => {
                    self.flush();
                    cx.quit();
                    return;
                }
                "w" => {
                    self.flush();
                    window.remove_window();
                    return;
                }
                "s" | "e" => {
                    self.act(Cmd::SaveAs(m.shift), cx);
                    return;
                }
                "v" => {
                    self.act(Cmd::Paste, cx);
                    return;
                }
                "z" => {
                    self.act(if m.shift { Cmd::Redo } else { Cmd::Undo }, cx);
                    return;
                }
                "=" | "+" => {
                    self.act(Cmd::Zoom(1.25), cx);
                    return;
                }
                "-" => {
                    self.act(Cmd::Zoom(0.8), cx);
                    return;
                }
                "0" => {
                    self.act(Cmd::Fit, cx);
                    return;
                }
                "a" if self.edit.is_some() => {
                    self.edit.as_mut().unwrap().all = true;
                    self.update_view(cx);
                    return;
                }
                "c" | "x" if self.edit.is_some() => {
                    let i = self.edit.as_ref().unwrap().idx;
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.doc.items[i].text.clone(),
                    ));
                    if key == "x" {
                        self.edit.as_mut().unwrap().all = true;
                        self.insert("");
                        self.changed(cx)
                    }
                    return;
                }
                "enter" => {
                    self.act(Cmd::Done, cx);
                    return;
                }
                "left" | "right" => {}
                _ => return,
            }
        }
        if key == "escape" {
            if let Some(edit) = self.edit.take() {
                self.doc.items = edit.before;
            }
            if let Some(Drag::Move { before, .. }) = self.drag.take() {
                self.doc.items = before;
            }
            self.selected = None;
            self.show_export = false;
            self.changed(cx);
            return;
        }
        if let Some(edit) = &mut self.edit {
            let item = Arc::make_mut(&mut self.doc.items[edit.idx]);
            let t = &mut item.text;
            let prev = t[..edit.pos]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i);
            let next = edit.pos + t[edit.pos..].graphemes(true).next().map_or(0, str::len);
            match key {
                "backspace" | "delete" if edit.all => self.insert(""),
                "backspace" => {
                    t.replace_range(prev..edit.pos, "");
                    edit.pos = prev
                }
                "delete" => t.replace_range(edit.pos..next, ""),
                "left" | "right" | "home" | "end" | "up" | "down" => {
                    let p = paint::caret_offset(&t[..edit.pos], item.width);
                    edit.pos = match key {
                        "left" if !m.platform => prev,
                        "right" if !m.platform => next,
                        "home" | "left" => t[..edit.pos].rfind('\n').map_or(0, |i| i + 1),
                        "end" | "right" => {
                            t[edit.pos..].find('\n').map_or(t.len(), |i| i + edit.pos)
                        }
                        _ => paint::index_at(
                            item,
                            item.pts[0]
                                .add(p)
                                .add(Pt(0., item.width * if key == "up" { -1.1 } else { 1.4 })),
                        ),
                    };
                    edit.all = false
                }
                "enter" => self.insert("\n"),
                "space" => self.insert(" "),
                _ => {
                    if let Some(s) = &k.key_char
                        && !s.chars().any(char::is_control)
                    {
                        self.insert(s)
                    } else {
                        return;
                    }
                }
            }
            self.changed(cx);
            return;
        }
        if self.drag.is_some() {
            return;
        }
        match key {
            "space" => {
                self.space = true;
                cx.notify()
            }
            "backspace" | "delete" => {
                if let Some(idx) = self.selected.take() {
                    self.checkpoint();
                    self.doc.items.remove(idx);
                    self.changed(cx)
                }
            }
            "[" => self.act(Cmd::Width(self.width() - 1.), cx),
            "]" => self.act(Cmd::Width(self.width() + 1.), cx),
            _ => {
                if let Some(t) = TOOLS.into_iter().find(|t| t.info().2 == key) {
                    self.act(Cmd::Tool(t), cx)
                }
            }
        }
    }
}

actions!(
    drawt,
    [
        Quit, Undo, Redo, Paste, SavePng, SaveJpg, Fit, Theme, SwitchMode
    ]
);
fn main() {
    gpui_platform::application().run(|cx| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-z", Undo, None),
            KeyBinding::new("cmd-shift-z", Redo, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("cmd-s", SavePng, None),
            KeyBinding::new("cmd-shift-s", SaveJpg, None),
            KeyBinding::new("cmd-0", Fit, None),
        ]);
        cx.set_menus([
            Menu::new("Drawt").items([MenuItem::action("Drawt’tan Çık", Quit)]),
            Menu::new("Dosya").items([
                MenuItem::action("PNG Olarak Kaydet…", SavePng),
                MenuItem::action("JPEG Olarak Kaydet…", SaveJpg),
            ]),
            Menu::new("Düzen").items([
                MenuItem::action("Geri Al", Undo),
                MenuItem::action("Yinele", Redo),
                MenuItem::separator(),
                MenuItem::action("Yapıştır", Paste),
            ]),
            Menu::new("Görünüm").items([
                MenuItem::action("Ekrana Sığdır", Fit),
                MenuItem::action("Tuval Modunu Değiştir", SwitchMode),
                MenuItem::action("Temayı Değiştir", Theme),
            ]),
        ]);
        let initial = size(px(1110.), px(740.));
        #[cfg(feature = "visual-test")]
        let initial = if std::env::var_os("DRAWT_SMALL").is_some() {
            size(px(815.), px(618.))
        } else {
            initial
        };
        let bounds = Bounds::centered(None, initial, cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(815.), px(618.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Drawt".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(18.), px(22.))),
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Drawt::new(window, cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true)
    });
}

#[cfg(test)]
mod tests;
