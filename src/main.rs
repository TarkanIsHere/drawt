#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "visual-test")),
    windows_subsystem = "windows"
)]

mod book;
mod commands;
mod picker;
mod selection;
#[cfg(feature = "visual-test")]
mod visual;
use book::Book;
use model::Paper;
use picker::Picker;
mod model;
mod paint;
mod ui;
use Tool::*;
use gpui::{prelude::*, *};
use model::{COLORS, Doc, INK, Item, Picture, Pt, SHEET, Scene, TOOLS, Tool};
use std::{path::PathBuf, sync::Arc, time::Duration};
use unicode_segmentation::UnicodeSegmentation;

const LEFT: f32 = 60.;
const TOP: f32 = 144.;
const BOTTOM: f32 = 40.;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cmd {
    AddTab,
    Tab(usize),
    CloseTab(usize),
    Reopen,
    Rename,
    Copy,
    Cut,
    Duplicate,
    SelectAll,
    PaperMenu,
    Paper(Paper),
    PrintPaper,
    Palette,
    Apply,
    Sample,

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
    LassoPath(Vec<Pt>),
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
    book: Book,
    file_drag: Option<(ExternalPaths, Bounds<Pixels>)>,
    copied: Option<(u64, Scene)>,
    rename: Option<(String, bool)>,
    paper_menu: bool,
    picker: Option<Picker>,
    sampling: bool,
    hue: Arc<RenderImage>,
    gradient: Option<(f32, Arc<RenderImage>)>,
    path: PathBuf,

    tool: Tool,
    drag: Option<Drag>,
    selected: Vec<usize>,
    edit: Option<Edit>,
    space: bool,
    color: u32,
    highlight: u32,
    widths: [f32; 13],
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
            assert_eq!(Doc::path().parent(), Some(dir.as_path()));
            assert!(!dir.join("oturum.json").exists() && !dir.join("tuval.json").exists());
            visual::schedule(window, cx.entity(), dir, 0);
        }
        let mut path = Doc::path().with_file_name("oturum.json");
        let mut notice = String::new();
        let book = Book::read(&path).unwrap_or_else(|_| {
            path.set_file_name(format!("kurtarma-{}.json", std::process::id()));
            notice = "Kayıt okunamadı. Yeni çalışma ayrı bir dosyaya kaydedilecek.".into();
            Book::new(Doc::default())
        });
        cx.set_window_appearance(Some(if book.doc.dark {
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
            book,
            path,
            copied: None,
            file_drag: None,
            rename: None,
            paper_menu: false,
            picker: None,
            sampling: false,
            hue: Arc::new(picker::gradient(None)),
            gradient: None,
            tool: Pen,
            drag: None,
            selected: vec![],
            edit: None,
            space: false,
            color: INK,
            highlight: COLORS[5],
            widths: [1., 1., 3., 12., 28., 24., 3., 3., 3., 3., 28., 1., 1.],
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
        match self.book.save(&self.path) {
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
        if self.book.undo.len() >= 100 {
            self.book.undo.remove(0);
        }
        self.book.undo.push(before);
        self.book.redo.clear()
    }
    fn checkpoint(&mut self) {
        self.remember(self.book.doc.items.clone())
    }
    fn single(&self) -> Option<usize> {
        if self.selected.len() == 1 {
            Some(self.selected[0])
        } else {
            None
        }
    }
    fn active(&self) -> Tool {
        self.single()
            .map(|i| self.book.doc.items[i].tool)
            .unwrap_or(self.tool)
    }
    fn width(&self) -> f32 {
        self.single()
            .map(|i| self.book.doc.items[i].width)
            .unwrap_or(self.widths[self.tool as usize])
    }
    fn pigment(&self) -> u32 {
        self.single()
            .map(|i| self.book.doc.items[i].color)
            .unwrap_or(if self.tool == Marker {
                self.highlight
            } else {
                self.color
            })
    }
    fn world(&self, pos: Point<Pixels>) -> Pt {
        let p = Pt(f32::from(pos.x) - LEFT, f32::from(pos.y) - TOP);
        self.book
            .doc
            .view(self.size)
            .0
            .add(p.mul(1. / self.book.doc.zoom))
    }
    fn finish_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = self.edit.take() {
            let it = &self.book.doc.items[e.idx];
            let empty = it.text.trim().is_empty();
            let original = e.before.get(e.idx);
            let modified = original
                .map(|old| old.text != it.text || old.width != it.width || old.color != it.color)
                .unwrap_or(!empty);
            if empty {
                self.book.doc.items.remove(e.idx);
            }
            if modified {
                self.remember(e.before);
            }
            self.selected.clear();
            self.changed(cx)
        }
    }
    fn begin_text(&mut self, p: Pt, hit: Option<usize>) {
        let before = self.book.doc.items.clone();
        let idx = hit.unwrap_or_else(|| {
            self.book.doc.items.push(Arc::new(Item::new(
                Text,
                self.color,
                self.widths[Text as usize],
                p,
            )));
            self.book.doc.items.len() - 1
        });
        let pos = paint::index_at(&self.book.doc.items[idx], p);
        self.tool = Text;
        self.selected = vec![idx];
        self.edit = Some(Edit {
            idx,
            pos,
            all: false,
            before,
        })
    }
    fn insert(&mut self, s: &str) {
        if let Some(e) = &mut self.edit {
            let it = Arc::make_mut(&mut self.book.doc.items[e.idx]);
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
        if self.sampling {
            let c = paint::sample(&self.book.doc, self.world(e.position));
            self.sampling = false;
            self.act(Cmd::Color(c), cx);
            self.notice = format!("#{c:06X} seçildi");
            return;
        }
        self.finish_rename(cx);
        if self.show_export || self.picker.is_some() || self.paper_menu {
            self.picker = None;
            self.paper_menu = false;
            self.show_export = false;
            cx.notify();
            return;
        }
        let p = self.world(e.position);
        if self.space || self.tool == Hand || e.button == MouseButton::Middle {
            self.drag = Some(Drag::Pan(
                Pt(e.position.x.into(), e.position.y.into()),
                self.book.doc.center,
            ));
            cx.notify();
            return;
        }
        if let Some(edit) = &mut self.edit {
            let it = &self.book.doc.items[edit.idx];
            if it.bounds().pad(4. / self.book.doc.zoom).has(p) {
                edit.pos = paint::index_at(it, p);
                edit.all = e.click_count >= 2;
                self.update_view(cx);
                return;
            }
        }
        self.finish_edit(cx);
        if !self.book.doc.infinite && !SHEET.has(p) {
            return;
        }
        let tol = 5. / self.book.doc.zoom;
        let resize = self.single().filter(|&i| {
            self.book.doc.items[i].tool == Photo
                && self.book.doc.items[i].bounds().1.sub(p).length() < tol * 2.5
        });
        if self.tool == Lasso {
            self.selected.clear();
            self.drag = Some(Drag::LassoPath(vec![p]));
        } else if self.tool == Text {
            self.selected.clear();
            let hit = self
                .book
                .doc
                .items
                .iter()
                .rposition(|x| x.tool == Text && x.hit(p, tol));
            self.begin_text(p, hit);
        } else if self.tool == Select {
            let items = &self.book.doc.items;
            let hit = resize.or_else(|| items.iter().rposition(|x| x.hit(p, tol)));
            let in_group = self.selected.len() > 1
                && selection::group_bounds(items, &self.selected)
                    .is_some_and(|b| b.pad(tol).has(p));
            if e.modifiers.shift {
                if let Some(i) = hit {
                    if self.selected.contains(&i) {
                        self.selected.retain(|&x| x != i)
                    } else {
                        self.selected.push(i);
                        self.selected.sort_unstable()
                    }
                }
            } else if let Some(idx) = hit
                && e.click_count >= 2
                && items[idx].tool == Text
            {
                self.begin_text(p, Some(idx));
            } else {
                if !in_group {
                    self.selected = hit.into_iter().collect()
                }
                if let Some(&idx) = self.selected.first() {
                    self.drag = Some(Drag::Move {
                        idx,
                        start: p,
                        before: items.clone(),
                        resize: resize.is_some(),
                    })
                }
            }
        } else {
            self.selected.clear();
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
                self.book.doc.center = center.sub(pos.sub(*start).mul(1. / self.book.doc.zoom));
            }
            Drag::Draw(it) => it.extend(p, e.modifiers.shift),
            Drag::LassoPath(pts) => {
                if pts.last().unwrap().sub(p).length() * self.book.doc.zoom > 1.5 {
                    pts.push(p)
                }
            }
            Drag::Move {
                idx,
                start,
                before,
                resize,
            } => {
                let diff = p.sub(*start);
                for &i in &self.selected {
                    let it = Arc::make_mut(&mut self.book.doc.items[i]);
                    let pts = &before[i].pts;
                    if *resize && i == *idx {
                        let d = pts[1].sub(pts[0]);
                        let factor = ((d.0 + diff.0) / d.0).clamp(0.02, 100.);
                        it.pts[1] = pts[0].add(d.mul(factor))
                    } else {
                        for (pt, orig) in it.pts.iter_mut().zip(pts) {
                            *pt = orig.add(diff)
                        }
                    }
                }
            }
        }
        self.update_view(cx)
    }
    fn up(&mut self, e: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        // GPUI suppresses hover after a keyboard shortcut, even for FileDrop events.
        // In that case on_drop is skipped, but the capture phase still sees the release.
        if window.last_input_was_keyboard()
            && cx.has_active_drag()
            && let Some((paths, bounds)) = self.file_drag.take()
            && bounds.contains(&e.position)
        {
            self.drop_files(&paths, window, cx);
            cx.stop_active_drag(window);
            return;
        }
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
                Drag::LassoPath(poly) => {
                    self.selected = selection::lasso(&self.book.doc.items, &poly);
                    if !self.selected.is_empty() {
                        self.tool = Select;
                    }
                    self.update_view(cx);
                    return;
                }
                Drag::Draw(it) if it.tool.free() || it.pts.len() > 1 => {
                    self.checkpoint();
                    self.book.doc.items.push(Arc::new(it))
                }
                Drag::Move { idx, before, .. }
                    if before[idx].pts != self.book.doc.items[idx].pts =>
                {
                    self.remember(before)
                }
                _ => {}
            }
            self.changed(cx)
        }
    }
    fn save_as(&mut self, jpeg: bool, cx: &mut Context<Self>) {
        let desktop = dirs::desktop_dir()
            .filter(|dir| dir.is_dir())
            .or_else(dirs::home_dir)
            .unwrap_or_default();
        let ext = if jpeg { "jpg" } else { "png" };
        let popup = cx.prompt_for_new_path(&desktop, Some(&format!("Drawt.{ext}")));
        let doc = self.book.doc.clone();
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
        self.finish_rename(cx);
        if cmd != Cmd::PaperMenu {
            self.paper_menu = false
        }
        if !matches!(cmd, Cmd::Palette | Cmd::Apply) {
            self.picker = None
        }
        self.sampling = false;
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
            self.selected.clear()
        }
        match cmd {
            Cmd::Tab(_) | Cmd::AddTab | Cmd::Reopen | Cmd::CloseTab(_) | Cmd::Rename => {
                self.finish_edit(cx);
                self.selected.clear();
                match cmd {
                    Cmd::Tab(i) => self.book.switch(i),
                    Cmd::AddTab => self.book.add(),
                    Cmd::CloseTab(i) => self.book.close(i),
                    Cmd::Reopen => self.book.reopen(),
                    Cmd::Rename => self.rename = Some((self.book.name.clone(), true)),
                    _ => unreachable!(),
                }
                self.space = false;
                if self.tool == Text {
                    self.tool = Pen
                }
            }
            Cmd::PaperMenu => {
                self.paper_menu = !self.paper_menu;
                cx.notify();
                return;
            }
            Cmd::Paper(p) => self.book.doc.paper = p,
            Cmd::PrintPaper => {
                self.book.doc.print_paper = !self.book.doc.print_paper;
                self.show_export = true
            }
            Cmd::Palette => {
                self.picker = if self.picker.is_none() {
                    Some(Picker::new(self.pigment()))
                } else {
                    None
                };
                cx.notify();
                return;
            }
            Cmd::Sample => {
                self.sampling = true;
                self.notice = "Tuvalden renk seç   ·   Esc ile vazgeç".into();
                cx.notify();
                return;
            }
            Cmd::Apply => {
                if let Some(p) = &mut self.picker
                    && p.commit()
                {
                    let c = p.hsv.rgb();
                    self.act(Cmd::Color(c), cx)
                }
                cx.notify();
                return;
            }
            Cmd::SelectAll => {
                if let Some(e) = &mut self.edit {
                    e.all = true
                } else {
                    self.tool = Select;
                    self.selected = self
                        .book
                        .doc
                        .items
                        .iter()
                        .enumerate()
                        .filter_map(|(i, x)| (x.tool != Eraser).then_some(i))
                        .collect()
                }
                self.update_view(cx);
                return;
            }
            Cmd::Copy | Cmd::Cut | Cmd::Duplicate => {
                self.copy_selection(cmd, cx);
                return;
            }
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
                if let Some(i) = self.single() {
                    if self.edit.is_none() {
                        self.checkpoint()
                    }
                    Arc::make_mut(&mut self.book.doc.items[i]).color = c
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
                if let Some(i) = self.single() {
                    if self.edit.is_none() {
                        self.checkpoint()
                    }
                    Arc::make_mut(&mut self.book.doc.items[i]).width = w
                } else {
                    cx.notify();
                    return;
                }
            }
            Cmd::Undo | Cmd::Redo => self.book.undo_redo(cmd == Cmd::Redo),
            Cmd::Clear => {
                if !self.book.doc.items.is_empty() {
                    self.checkpoint();
                    self.book.doc.items.clear();
                    self.book.doc.fit(self.size)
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
                self.book.doc.dark = !self.book.doc.dark;
                cx.set_window_appearance(Some(if self.book.doc.dark {
                    WindowAppearance::Dark
                } else {
                    WindowAppearance::Light
                }))
            }
            Cmd::Mode => {
                self.book.doc.infinite = !self.book.doc.infinite;
                self.book.doc.fit(self.size)
            }
            Cmd::Fit => self.book.doc.fit(self.size),
            Cmd::Zoom(f) => {
                let doc = &mut self.book.doc;
                doc.zoom_at(doc.zoom * f, doc.center)
            }
            Cmd::Reset => self.book.doc.zoom = 1.,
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
        if self.input_key(k, cx) {
            return;
        }
        let key = k.key.as_str();
        let m = k.modifiers;
        if m.secondary(cx) || m.control {
            match key {
                "q" => {
                    self.flush();
                    cx.quit();
                    return;
                }
                "w" if self.book.tabs.len() > 1 => {
                    self.act(Cmd::CloseTab(self.book.active), cx);
                    return;
                }
                "w" => {
                    self.flush();
                    window.remove_window();
                    return;
                }
                "t" | "n" => {
                    self.act(if m.shift { Cmd::Reopen } else { Cmd::AddTab }, cx);
                    return;
                }
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                    self.act(Cmd::Tab(key.parse::<usize>().unwrap() - 1), cx);
                    return;
                }
                "tab" | "[" | "]" => {
                    let n = self.book.tabs.len();
                    let i = (self.book.active + if m.shift || key == "[" { n - 1 } else { 1 }) % n;
                    self.act(Cmd::Tab(i), cx);
                    return;
                }
                "c" | "x" | "d" if self.edit.is_none() => {
                    self.act(
                        match key {
                            "c" => Cmd::Copy,
                            "x" => Cmd::Cut,
                            _ => Cmd::Duplicate,
                        },
                        cx,
                    );
                    return;
                }
                "a" if self.edit.is_none() => {
                    self.act(Cmd::SelectAll, cx);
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
                        self.book.doc.items[i].text.clone(),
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
                self.book.doc.items = edit.before;
            }
            if let Some(Drag::Move { before, .. }) = self.drag.take() {
                self.book.doc.items = before;
            }
            self.selected.clear();
            self.show_export = false;
            self.sampling = false;
            self.paper_menu = false;
            self.notice.clear();
            self.changed(cx);
            return;
        }
        if let Some(edit) = &mut self.edit {
            let item = Arc::make_mut(&mut self.book.doc.items[edit.idx]);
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
            "i" => self.act(Cmd::Sample, cx),
            "f2" => self.act(Cmd::Rename, cx),
            "space" => {
                self.space = true;
                cx.notify()
            }
            "backspace" | "delete" => self.delete_selected(cx),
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
        Quit,
        Undo,
        Redo,
        Paste,
        SavePng,
        SaveJpg,
        Fit,
        Theme,
        SwitchMode,
        AddTab,
        ReopenTab,
        CopyObjects,
        Duplicate,
        SelectAll,
        CutObjects
    ]
);
fn shortcut(cx: &App, keys: &str, action: impl Action) -> KeyBinding {
    KeyBinding::load(keys, Box::new(action), None, false, None, cx).unwrap()
}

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
            shortcut(cx, "secondary-t", AddTab),
            shortcut(cx, "secondary-shift-t", ReopenTab),
            shortcut(cx, "secondary-c", CopyObjects),
            shortcut(cx, "secondary-x", CutObjects),
            shortcut(cx, "secondary-d", Duplicate),
            shortcut(cx, "secondary-a", SelectAll),
            shortcut(cx, "secondary-q", Quit),
            shortcut(cx, "secondary-z", Undo),
            shortcut(cx, "secondary-shift-z", Redo),
            shortcut(cx, "secondary-v", Paste),
            shortcut(cx, "secondary-s", SavePng),
            shortcut(cx, "secondary-shift-s", SaveJpg),
            shortcut(cx, "secondary-0", Fit),
        ]);
        cx.set_menus([
            Menu::new("Drawt").items([MenuItem::action("Drawt’tan Çık", Quit)]),
            Menu::new("Dosya").items([
                MenuItem::action("Yeni Sekme", AddTab),
                MenuItem::action("Kapatılan Sekmeyi Aç", ReopenTab),
                MenuItem::separator(),
                MenuItem::action("PNG Olarak Kaydet…", SavePng),
                MenuItem::action("JPEG Olarak Kaydet…", SaveJpg),
            ]),
            Menu::new("Düzen").items([
                MenuItem::action("Geri Al", Undo),
                MenuItem::action("Yinele", Redo),
                MenuItem::separator(),
                MenuItem::action("Kes", CutObjects),
                MenuItem::action("Kopyala", CopyObjects),
                MenuItem::action("Yapıştır", Paste),
                MenuItem::action("Çoğalt", Duplicate),
                MenuItem::action("Tümünü Seç", SelectAll),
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
                    appears_transparent: cfg!(target_os = "macos"),
                    traffic_light_position: cfg!(target_os = "macos")
                        .then_some(point(px(18.), px(22.))),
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
