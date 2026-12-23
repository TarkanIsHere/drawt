use super::*;
use anyhow::{Result, ensure};

impl Drawt {
    pub fn finish_rename(&mut self, cx: &mut Context<Self>) {
        if let Some((name, _)) = self.rename.take() {
            let name = name.trim();
            if !name.is_empty() {
                self.book.name = name.to_owned()
            }
            self.changed(cx)
        }
    }
    pub fn input_key(&mut self, k: &Keystroke, cx: &mut Context<Self>) -> bool {
        let key = k.key.as_str();
        let meta = k.modifiers.secondary(cx) || k.modifiers.control;
        let text = if key == "space" {
            " "
        } else {
            k.key_char.as_deref().unwrap_or("")
        };
        if self.picker.is_some() || self.rename.is_some() {
            if meta {
                match key {
                    "v" => self.clip_command(Cmd::Paste, cx),
                    "c" => self.clip_command(Cmd::Copy, cx),
                    "a" => self.clip_command(Cmd::SelectAll, cx),
                    _ => return false,
                }
                return true;
            }
            if let Some(p) = &mut self.picker {
                match key {
                    "escape" => self.picker = None,
                    "enter" => self.act(Cmd::Apply, cx),
                    "backspace" | "delete" => {
                        if let Some((_, ref mut s, ref mut reset)) = p.input {
                            if *reset {
                                s.clear();
                                *reset = false
                            } else {
                                s.pop();
                            }
                            p.invalid = false
                        }
                    }
                    "tab" => {
                        let i = p
                            .input
                            .as_ref()
                            .map(|(i, _, _)| (i + if k.modifiers.shift { 3 } else { 1 }) % 4)
                            .unwrap_or(0);
                        if p.commit() {
                            p.start(i)
                        }
                    }
                    _ => p.type_in(text),
                }
            } else if let Some((s, reset)) = &mut self.rename {
                match key {
                    "escape" => self.rename = None,
                    "enter" | "tab" => self.finish_rename(cx),
                    "backspace" | "delete" => {
                        if *reset {
                            s.clear();
                            *reset = false
                        } else {
                            s.pop();
                        }
                    }
                    _ => {
                        if !text.is_empty() && !text.chars().any(char::is_control) {
                            if *reset {
                                s.clear();
                                *reset = false
                            }
                            if s.chars().count() < 42 {
                                s.push_str(text)
                            }
                        }
                    }
                }
            }
            cx.notify();
            return true;
        }
        if key == "escape" && (self.sampling || self.paper_menu || self.show_export) {
            self.sampling = false;
            self.paper_menu = false;
            self.show_export = false;
            self.notice.clear();
            cx.notify();
            return true;
        }
        false
    }
    pub fn clip_command(&mut self, cmd: Cmd, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.picker {
            match cmd {
                Cmd::SelectAll => {
                    if let Some((_, _, ref mut r)) = p.input {
                        *r = true
                    } else {
                        p.start(0)
                    }
                }
                Cmd::Copy => cx.write_to_clipboard(ClipboardItem::new_string(
                    p.field(p.input.as_ref().map(|f| f.0).unwrap_or(0)),
                )),
                Cmd::Paste => {
                    if let Some(s) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        p.type_in(&s);
                        p.commit();
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }
        if let Some((s, reset)) = &mut self.rename {
            match cmd {
                Cmd::SelectAll => *reset = true,
                Cmd::Copy | Cmd::Cut => {
                    cx.write_to_clipboard(ClipboardItem::new_string(s.clone()));
                    if cmd == Cmd::Cut {
                        s.clear()
                    }
                }
                Cmd::Paste => {
                    if let Some(t) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        if *reset {
                            s.clear();
                            *reset = false
                        }
                        s.extend(
                            t.chars()
                                .filter(|c| !c.is_control())
                                .take(42 - s.chars().count().min(42)),
                        );
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }
        self.act(cmd, cx)
    }
    fn insert_group(&mut self, objects: Scene, cx: &mut Context<Self>) {
        if objects.is_empty() {
            return;
        }
        self.finish_edit(cx);
        self.checkpoint();
        let start = self.book.doc.items.len();
        self.book.doc.items.extend(objects);
        self.selected = (start..self.book.doc.items.len()).collect();
        self.tool = Select;
        self.changed(cx)
    }
    pub fn delete_selected(&mut self, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            return;
        }
        self.checkpoint();
        selection::delete(&mut self.book.doc.items, &self.selected);
        self.selected.clear();
        self.changed(cx)
    }
    pub fn copy_selection(&mut self, cmd: Cmd, cx: &mut Context<Self>) {
        if let Some(e) = &self.edit
            && cmd != Cmd::Duplicate
        {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.book.doc.items[e.idx].text.clone(),
            ));
            if cmd == Cmd::Cut {
                self.edit.as_mut().unwrap().all = true;
                self.insert("");
                self.changed(cx)
            }
            return;
        }
        if cmd == Cmd::Duplicate && self.edit.is_some() {
            let i = self.edit.as_ref().unwrap().idx;
            self.finish_edit(cx);
            if i >= self.book.doc.items.len() {
                return;
            }
            self.selected = vec![i]
        }
        let items = selection::pick(&self.book.doc.items, &self.selected);
        if items.is_empty() {
            self.notice = "Önce seçim aracı veya kementle bir nesne seç".into();
            cx.notify();
            return;
        }
        if cmd == Cmd::Duplicate {
            self.insert_group(
                selection::translated(&items, Pt(22., 22.).mul(1. / self.book.doc.zoom)),
                cx,
            );
            return;
        }
        match paint::clipboard_png(&items) {
            Ok(bytes) => {
                let image = gpui::Image::from_bytes(gpui::ImageFormat::Png, bytes);
                self.notice = format!("{} nesne kopyalandı", items.len());
                self.copied = Some((image.id(), items));
                cx.write_to_clipboard(ClipboardItem::new_image(&image));
                if cmd == Cmd::Cut {
                    self.delete_selected(cx);
                    self.notice = "Seçim kesildi".into()
                }
            }
            Err(e) => self.notice = e.to_string(),
        }
        cx.notify()
    }
    pub fn paste(&mut self, cx: &mut Context<Self>) -> Result<()> {
        let clip = cx
            .read_from_clipboard()
            .ok_or_else(|| anyhow::anyhow!("Pano boş"))?;
        self.accept_clip(clip, cx)
    }
    pub fn accept_clip(&mut self, clip: ClipboardItem, cx: &mut Context<Self>) -> Result<()> {
        match clip.entries.into_iter().next() {
            Some(ClipboardEntry::Image(img)) => {
                if let Some((id, items)) = &self.copied
                    && *id == img.id()
                {
                    let center = items
                        .iter()
                        .map(|it| it.bounds())
                        .reduce(model::Area::union)
                        .unwrap()
                        .center();
                    let dest = if self.book.doc.view(self.size).has(center) {
                        center.add(Pt(22., 22.).mul(1. / self.book.doc.zoom))
                    } else {
                        self.book.doc.center
                    };
                    self.insert_group(selection::translated(items, dest.sub(center)), cx)
                } else {
                    let picture = Picture::decode(&img.bytes)
                        .map_err(|_| anyhow::anyhow!("Görsel açılamadı"))?;
                    let it = self.photo(picture, self.book.doc.center);
                    self.insert_group(vec![Arc::new(it)], cx)
                }
            }
            Some(ClipboardEntry::ExternalPaths(paths)) => {
                self.add_files(paths.paths(), self.book.doc.center, cx)?
            }
            Some(ClipboardEntry::String(s)) => {
                if self.edit.is_none() {
                    self.begin_text(
                        self.book
                            .doc
                            .center
                            .sub(self.size.mul(0.18 / self.book.doc.zoom)),
                        None,
                    )
                }
                self.insert(&s.text);
                self.changed(cx);
            }
            _ => anyhow::bail!("Panoda görsel veya metin bulunamadı"),
        }
        Ok(())
    }
    fn photo(&self, pic: Picture, center: Pt) -> Item {
        let pix = pic.pixels().unwrap();
        let size = Pt(pix.width() as f32, pix.height() as f32);
        let viewport = self.size.mul(0.72 / self.book.doc.zoom);
        let mut scale = (viewport.0 / size.0).min(viewport.1 / size.1).min(1.);
        if !self.book.doc.infinite {
            scale = scale.min(1500. / size.0).min(900. / size.1)
        }
        let half = size.mul(scale * 0.5);
        let p = if self.book.doc.infinite {
            center
        } else {
            Pt(
                center.0.clamp(-800. + half.0, 800. - half.0),
                center.1.clamp(-500. + half.1, 500. - half.1),
            )
        };
        let mut it = Item::new(Photo, INK, 1., p.sub(half));
        it.pts.push(p.add(half));
        it.picture = Some(Arc::new(pic));
        it
    }
    pub fn add_files(&mut self, paths: &[PathBuf], p: Pt, cx: &mut Context<Self>) -> Result<()> {
        let mut group = Scene::new();
        for path in paths {
            let Ok(meta) = path.metadata() else { continue };
            if !meta.is_file() || meta.len() > 128 * 1024 * 1024 {
                continue;
            }
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let Ok(pic) = Picture::decode(&bytes) else {
                continue;
            };
            let offset = group.len() as f32 * 24. / self.book.doc.zoom;
            group.push(Arc::new(self.photo(pic, p.add(Pt(offset, offset)))));
        }
        ensure!(!group.is_empty(), "Görsel okunamadı. PNG veya JPEG dene.");
        let n = group.len();
        self.insert_group(group, cx);
        self.notice = if n == paths.len() {
            format!("{n} görsel eklendi")
        } else {
            format!("{n} görsel eklendi, {} dosya atlandı", paths.len() - n)
        };
        Ok(())
    }
    pub fn drop_files(&mut self, paths: &ExternalPaths, win: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(win, cx);
        self.end_drag(cx);
        self.finish_rename(cx);
        self.picker = None;
        self.show_export = false;
        self.paper_menu = false;
        self.sampling = false;
        let p = self.world(win.mouse_position());
        if let Err(e) = self.add_files(paths.paths(), p, cx) {
            self.notice = e.to_string()
        }
        cx.notify()
    }
}
