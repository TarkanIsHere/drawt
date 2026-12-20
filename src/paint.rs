use crate::model::*;
use Tool::*;
use anyhow::{Result, ensure};
use std::path::Path as FilePath;
use tiny_skia::*;

fn rgb(c: u32, a: u8) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, a)
}
fn ink(c: u32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(rgb(c, 255));
    p
}
fn line(pm: &mut Pixmap, path: &Path, paint: &Paint, width: f32, cap: LineCap) {
    let stroke = Stroke {
        width,
        line_cap: cap,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    pm.stroke_path(path, paint, &stroke, Transform::identity(), None)
}
fn fill(pm: &mut Pixmap, path: &Path, paint: &Paint) {
    pm.fill_path(path, paint, FillRule::Winding, Transform::identity(), None)
}

// Text and export share glyph metrics, so the on-canvas caret follows the saved text.
struct Glyph<'a>(&'a mut PathBuilder, Pt, f32);
impl ttf_parser::OutlineBuilder for Glyph<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(self.1.0 + x * self.2, self.1.1 - y * self.2)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(self.1.0 + x * self.2, self.1.1 - y * self.2)
    }
    fn quad_to(&mut self, x: f32, y: f32, u: f32, v: f32) {
        let s = self.2;
        let Pt(a, b) = self.1;
        self.0.quad_to(a + x * s, b - y * s, a + u * s, b - v * s)
    }
    fn curve_to(&mut self, x: f32, y: f32, u: f32, v: f32, i: f32, j: f32) {
        let s = self.2;
        let Pt(a, b) = self.1;
        self.0.cubic_to(
            a + x * s,
            b - y * s,
            a + u * s,
            b - v * s,
            a + i * s,
            b - j * s,
        )
    }
    fn close(&mut self) {
        self.0.close()
    }
}
pub fn caret_offset(text: &str, size: f32) -> Pt {
    let f = font();
    let last = text.rsplit('\n').next().unwrap_or("");
    Pt(
        last.chars().map(|c| advance(&f, c, size).1).sum(),
        text.matches('\n').count() as f32 * size * 1.25,
    )
}
pub fn index_at(item: &Item, p: Pt) -> usize {
    let d = p.sub(item.pts[0]);
    let row = (d.1 / (item.width * 1.25)) as usize;
    let f = font();
    let mut at = 0;
    for (r, s) in item.text.split('\n').enumerate() {
        if r == row {
            let mut x = 0.;
            for (i, c) in s.char_indices() {
                let w = advance(&f, c, item.width).1;
                if d.0 < x + w * 0.5 {
                    return at + i;
                }
                x += w
            }
            return at + s.len();
        }
        at += s.len() + 1
    }
    item.text.len()
}

pub struct Raster {
    pub view: Area,
    pub scale: f32,
    pub dark: bool,
    pub pm: Pixmap,
}
impl Raster {
    pub fn new(view: Area, scale: f32, dark: bool) -> Self {
        let size = view.size().mul(scale);
        Self {
            view,
            scale,
            dark,
            pm: Pixmap::new(
                (size.0.round() as u32).max(1),
                (size.1.round() as u32).max(1),
            )
            .unwrap(),
        }
    }
    fn xy(&self, p: Pt) -> Pt {
        p.sub(self.view.0).mul(self.scale)
    }
    fn rect(&self, b: Area) -> Option<tiny_skia::Rect> {
        let Pt(x, y) = self.xy(b.0);
        let Pt(u, v) = self.xy(b.1);
        tiny_skia::Rect::from_ltrb(x, y, u, v)
    }
    pub fn draw(&mut self, it: &Item) {
        let b = it.bounds();
        if b.1.0 < self.view.0.0
            || b.1.1 < self.view.0.1
            || b.0.0 > self.view.1.0
            || b.0.1 > self.view.1.1
        {
            return;
        }
        let mut pb = PathBuilder::new();
        let a = self.xy(it.pts[0]);
        let end = self.xy(*it.pts.last().unwrap());
        let w = it.width * self.scale;
        let c = if self.dark {
            match it.color {
                INK => 0xf2f4fc,
                0xffffff => 0x171922,
                x => x,
            }
        } else {
            it.color
        };
        let mut paint = ink(c);
        match it.tool {
            Photo => {
                if let Some(img) = it.picture.as_ref().and_then(|i| i.pixels()) {
                    let ts = Transform::from_row(
                        (end.0 - a.0) / img.width() as f32,
                        0.,
                        0.,
                        (end.1 - a.1) / img.height() as f32,
                        a.0,
                        a.1,
                    );
                    self.pm.draw_pixmap(
                        0,
                        0,
                        img.as_ref(),
                        &PixmapPaint {
                            quality: FilterQuality::Bilinear,
                            ..Default::default()
                        },
                        ts,
                        None,
                    )
                }
                return;
            }
            Text => {
                let f = font();
                let mut pos = a.add(Pt(0., w));
                for ch in it.text.chars() {
                    if ch == '\n' {
                        pos.0 = a.0;
                        pos.1 += w * 1.25;
                        continue;
                    }
                    let (id, dx) = advance(&f, ch, w);
                    f.outline_glyph(id, &mut Glyph(&mut pb, pos, w / f.units_per_em() as f32));
                    pos.0 += dx;
                }
                if let Some(path) = pb.finish() {
                    fill(&mut self.pm, &path, &paint)
                }
                return;
            }
            Tool::Rect | Oval => {
                if let Some(rect) = tiny_skia::Rect::from_ltrb(
                    a.0.min(end.0),
                    a.1.min(end.1),
                    a.0.max(end.0),
                    a.1.max(end.1),
                ) {
                    if it.tool == Tool::Rect {
                        pb.push_rect(rect)
                    } else {
                        pb.push_oval(rect)
                    }
                } else {
                    pb.move_to(a.0, a.1);
                    pb.line_to(end.0, end.1)
                }
            }
            Line | Arrow => {
                pb.move_to(a.0, a.1);
                pb.line_to(end.0, end.1);
                let v = end.sub(a);
                let len = v.length();
                if it.tool == Arrow && len > 0.01 {
                    let d = v.mul(((8. * self.scale + 2.2 * w).min(len * 0.55)) / len);
                    let base = end.sub(d);
                    let h = Pt(-d.1, d.0).mul(0.53);
                    let p = base.add(h);
                    let q = base.sub(h);
                    pb.move_to(p.0, p.1);
                    pb.line_to(end.0, end.1);
                    pb.line_to(q.0, q.1);
                }
            }
            Pen | Brush | Marker | Eraser => {
                if it.tool == Marker {
                    paint.set_color(rgb(c, 105))
                }
                if it.tool == Eraser {
                    paint.blend_mode = BlendMode::Clear
                }
                if it.pts.len() == 1 {
                    if let Some(dot) = PathBuilder::from_circle(a.0, a.1, w * 0.5) {
                        fill(&mut self.pm, &dot, &paint)
                    }
                    return;
                }
                pb.move_to(a.0, a.1);
                for pair in it.pts[1..].windows(2) {
                    let p = self.xy(pair[0]);
                    let q = p.add(self.xy(pair[1])).mul(0.5);
                    if it.tool == Pen {
                        pb.line_to(p.0, p.1)
                    } else {
                        pb.quad_to(p.0, p.1, q.0, q.1)
                    }
                }
                pb.line_to(end.0, end.1);
            }
            _ => return,
        }
        let cap = if it.tool == Marker {
            LineCap::Square
        } else {
            LineCap::Round
        };
        if let Some(path) = pb.finish() {
            line(&mut self.pm, &path, &paint, w, cap)
        }
    }
    pub fn overlay(&mut self, it: &Item, edit: Option<(usize, bool)>, ratio: f32, single: bool) {
        let mut blue = ink(if self.dark { 0x88aeff } else { 0x4261e8 });
        if let Some(rect) = self.rect(it.bounds().pad(4. * ratio / self.scale)) {
            let border = PathBuilder::from_rect(rect);
            line(&mut self.pm, &border, &blue, ratio, LineCap::Round);
            if let Some((caret, all)) = edit {
                if all {
                    blue.set_color(rgb(0x6384ff, 70));
                    fill(&mut self.pm, &border, &blue)
                } else {
                    let p = self.xy(it.pts[0].add(caret_offset(&it.text[..caret], it.width)));
                    if let Some(r) = tiny_skia::Rect::from_xywh(
                        p.0,
                        p.1,
                        1.6 * ratio,
                        it.width * self.scale * 1.16,
                    ) {
                        fill(&mut self.pm, &PathBuilder::from_rect(r), &blue)
                    }
                }
            } else if single && it.tool == Photo {
                let x = rect.right();
                let y = rect.bottom();
                if let Some(dot) = PathBuilder::from_circle(x, y, 5. * ratio) {
                    fill(&mut self.pm, &dot, &blue)
                }
            }
        }
    }
    pub fn lasso(&mut self, pts: &[Pt], ratio: f32) {
        let mut path = PathBuilder::new();
        for (i, &p) in pts.iter().enumerate() {
            let Pt(x, y) = self.xy(p);
            if i == 0 {
                path.move_to(x, y)
            } else {
                path.line_to(x, y)
            }
        }
        path.close();
        if let Some(shape) = path.finish() {
            let mut p = ink(0x496df5);
            p.set_color(rgb(0x496df5, 32));
            self.pm
                .fill_path(&shape, &p, FillRule::EvenOdd, Transform::identity(), None);
            line(
                &mut self.pm,
                &shape,
                &ink(0x557bff),
                1.6 * ratio,
                LineCap::Round,
            )
        }
    }
    pub fn finish(self, infinite: bool, screen: bool, ratio: f32, pattern: Paper) -> Pixmap {
        let mut bg = Pixmap::new(self.pm.width(), self.pm.height()).unwrap();
        let paper = if self.dark { 0x1c1e25 } else { 0xffffff };
        bg.fill(rgb(paper, 255));
        if pattern != Paper::Plain {
            let mut gap = 24. * self.scale;
            while gap < 15. * ratio {
                gap *= 2.
            }
            while gap > 32. * ratio {
                gap *= 0.5
            }
            let o = self.xy(Pt::default());
            let mut paths = PathBuilder::new();
            let Pt(w, h) = Pt(bg.width() as f32, bg.height() as f32);
            let mut x = o.0.rem_euclid(gap);
            let mut y = o.1.rem_euclid(gap);
            let color = ink(if self.dark { 0x3a3f4c } else { 0xdce0ea });
            match pattern {
                Paper::Dots => {
                    while x < w {
                        let mut j = y;
                        while j < h {
                            paths.push_circle(x, j, 0.86 * ratio);
                            j += gap
                        }
                        x += gap;
                    }
                    if let Some(path) = paths.finish() {
                        fill(&mut bg, &path, &color)
                    }
                }
                Paper::Grid | Paper::Ruled => {
                    if pattern == Paper::Grid {
                        while x < w {
                            paths.move_to(x.floor() + 0.5, 0.);
                            paths.line_to(x.floor() + 0.5, h);
                            x += gap
                        }
                    }
                    while y < h {
                        paths.move_to(0., y.floor() + 0.5);
                        paths.line_to(w, y.floor() + 0.5);
                        y += gap
                    }
                    if let Some(path) = paths.finish() {
                        line(&mut bg, &path, &color, ratio * 0.8, LineCap::Butt)
                    }
                }
                Paper::Plain => {}
            }
        }
        bg.draw_pixmap(
            0,
            0,
            self.pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        if !infinite && screen {
            let margin = ink(if self.dark { 0x101116 } else { 0xe9ebf0 });
            let Pt(x, y) = self.xy(SHEET.0);
            let Pt(u, v) = self.xy(SHEET.1);
            let w = bg.width() as f32;
            let h = bg.height() as f32;
            for (a, b, c, d) in [(0., 0., x, h), (u, 0., w, h), (0., 0., w, y), (0., v, w, h)] {
                if let Some(r) = tiny_skia::Rect::from_ltrb(a, b, c, d) {
                    bg.fill_rect(r, &margin, Transform::identity(), None)
                }
            }
        }
        bg
    }
}
pub fn export(doc: &Doc, path: &FilePath, jpeg: bool) -> Result<(u32, u32)> {
    let area = if doc.infinite {
        doc.content().unwrap_or(SHEET)
    } else {
        SHEET
    };
    let Pt(w, h) = area.size();
    let scale = (8192. / w.max(h)).min(1.);
    ensure!(
        scale > 0. && w * scale * h * scale <= 42_000_000.,
        "Çıktı çok büyük"
    );
    let mut raster = Raster::new(area, scale, false);
    for it in &doc.items {
        raster.draw(it)
    }
    let pix = raster.finish(
        doc.infinite,
        false,
        1.,
        if doc.print_paper {
            doc.paper
        } else {
            Paper::Plain
        },
    );
    let (w, h) = (pix.width(), pix.height());
    let mut data = Vec::new();
    if jpeg {
        let img = image::RgbaImage::from_raw(w, h, pix.take()).unwrap();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, 94)
            .encode_image(&image::DynamicImage::ImageRgba8(img).into_rgb8())?;
    } else {
        data = pix.encode_png()?
    }
    std::fs::write(path, data)?;
    Ok((w, h))
}

// The clipboard uses transparent PNG. Keep editable objects in memory for an internal paste.
pub fn clipboard_png(items: &Scene) -> Result<Vec<u8>> {
    let bounds = items
        .iter()
        .map(|i| i.bounds())
        .reduce(Area::union)
        .ok_or_else(|| anyhow::anyhow!("Önce bir nesne seç"))?
        .pad(2.);
    let Pt(w, h) = bounds.size();
    let mut r = Raster::new(bounds, (4096. / w.max(h)).min(1.), false);
    for item in items {
        r.draw(item)
    }
    Ok(r.pm.encode_png()?)
}
pub fn sample(doc: &Doc, p: Pt) -> u32 {
    let d = Pt(2.5, 2.5).mul(1. / doc.zoom);
    let mut r = Raster::new(Area(p.sub(d), p.add(d)), doc.zoom, false);
    for it in &doc.items {
        r.draw(it)
    }
    let color = r.finish(true, false, 1., Paper::Plain).pixel(2, 2).unwrap();
    ((color.red() as u32) << 16) | ((color.green() as u32) << 8) | color.blue() as u32
}
