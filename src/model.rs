use anyhow::{Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};
use tiny_skia::Pixmap;
use ttf_parser::Face;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pt(pub f32, pub f32);
impl Pt {
    pub fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
    pub fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
    pub fn mul(self, s: f32) -> Self {
        Self(self.0 * s, self.1 * s)
    }
    pub fn length(self) -> f32 {
        self.0.hypot(self.1)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Area(pub Pt, pub Pt);
pub const SHEET: Area = Area(Pt(-800., -500.), Pt(800., 500.));
pub const INK: u32 = 0x222633;
pub const COLORS: [u32; 12] = [
    INK, 0x848b9c, 0xffffff, 0xef4654, 0xff872d, 0xffcc24, 0x36b963, 0x00a9a4, 0x259be6, 0x385ee7,
    0x9354dc, 0xe34b99,
];
impl Area {
    pub fn size(self) -> Pt {
        self.1.sub(self.0)
    }
    pub fn center(self) -> Pt {
        self.0.add(self.1).mul(0.5)
    }
    pub fn has(self, p: Pt) -> bool {
        p.0 >= self.0.0 && p.1 >= self.0.1 && p.0 <= self.1.0 && p.1 <= self.1.1
    }
    pub fn pad(self, d: f32) -> Self {
        Self(self.0.sub(Pt(d, d)), self.1.add(Pt(d, d)))
    }
    pub fn union(self, b: Self) -> Self {
        Self(
            Pt(self.0.0.min(b.0.0), self.0.1.min(b.0.1)),
            Pt(self.1.0.max(b.1.0), self.1.1.max(b.1.1)),
        )
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tool {
    Select,
    Hand,
    Pen,
    Brush,
    Marker,
    Eraser,
    Line,
    Arrow,
    Rect,
    Oval,
    Text,
    Photo,
    Lasso,
}
use Tool::*;
pub const TOOLS: [Tool; 12] = [
    Select, Lasso, Hand, Pen, Brush, Marker, Eraser, Line, Arrow, Rect, Oval, Text,
];
impl Tool {
    pub fn info(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Lasso => ("lasso", "Kement", "q"),
            Select => ("select", "Seç", "v"),
            Hand => ("hand", "Taşı", "h"),
            Pen => ("pen", "Kalem", "p"),
            Brush => ("brush", "Fırça", "b"),
            Marker => ("marker", "Fosforlu kalem", "m"),
            Eraser => ("eraser", "Silgi", "e"),
            Line => ("line", "Çizgi", "l"),
            Arrow => ("arrow", "Ok", "a"),
            Rect => ("rect", "Dikdörtgen", "r"),
            Oval => ("oval", "Daire", "o"),
            Text => ("text", "Metin", "t"),
            Photo => ("paste", "Görsel", ""),
        }
    }
    pub fn free(self) -> bool {
        matches!(self, Pen | Brush | Marker | Eraser)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Picture {
    data: String,
    #[serde(skip)]
    pixels: OnceLock<Pixmap>,
}
impl Picture {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let mut reader =
            image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        let img = reader.decode()?;
        let img = if img.width().max(img.height()) > 4096 {
            img.thumbnail(4096, 4096)
        } else {
            img
        };
        let mut rgba = img.into_rgba8();
        let size = tiny_skia::IntSize::from_wh(rgba.width(), rgba.height())
            .ok_or_else(|| anyhow::anyhow!("Boyut geçersiz"))?;
        for p in rgba.pixels_mut() {
            let alpha = p.0[3] as u16;
            for c in &mut p.0[0..3] {
                *c = ((*c as u16 * alpha + 127) / 255) as u8
            }
        }
        let pix = Pixmap::from_vec(rgba.into_raw(), size)
            .ok_or_else(|| anyhow::anyhow!("Görsel okunamadı"))?;
        Ok(Self {
            data: STANDARD.encode(pix.encode_png()?),
            pixels: OnceLock::from(pix),
        })
    }
    pub fn pixels(&self) -> Option<&Pixmap> {
        if self.pixels.get().is_none() {
            let pix = Pixmap::decode_png(&STANDARD.decode(&self.data).ok()?).ok()?;
            let _ = self.pixels.set(pix);
        }
        self.pixels.get()
    }
}

pub fn font() -> Face<'static> {
    static FONT: OnceLock<Vec<u8>> = OnceLock::new();
    let data = FONT.get_or_init(|| {
        #[cfg(windows)]
        let paths = {
            let root = std::env::var_os("SystemRoot").expect("SystemRoot");
            let fonts = PathBuf::from(root).join("Fonts");
            ["arial.ttf", "segoeui.ttf", "tahoma.ttf"].map(|name| fonts.join(name))
        };
        #[cfg(not(windows))]
        let paths = [
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/SFNS.ttf",
        ];
        paths
            .iter()
            .find_map(|f| fs::read(f).ok())
            .expect("Sistem yazı tipi bulunamadı")
    });
    Face::parse(data, 0).expect("Yazı tipi okunamadı")
}
pub fn advance(f: &Face, c: char, size: f32) -> (ttf_parser::GlyphId, f32) {
    let id = f
        .glyph_index(c)
        .or_else(|| f.glyph_index('?'))
        .unwrap_or_default();
    (
        id,
        f.glyph_hor_advance(id).unwrap_or(500) as f32 * size / f.units_per_em() as f32,
    )
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub tool: Tool,
    pub color: u32,
    pub width: f32,
    pub pts: Vec<Pt>,
    pub text: String,
    pub picture: Option<Arc<Picture>>,
}
impl Item {
    pub fn new(tool: Tool, color: u32, width: f32, p: Pt) -> Self {
        Self {
            tool,
            color,
            width,
            pts: vec![p],
            text: String::new(),
            picture: None,
        }
    }
    pub fn extend(&mut self, mut p: Pt, shift: bool) {
        let a = self.pts[0];
        if self.tool.free() {
            if self.pts.last() != Some(&p) {
                self.pts.push(p)
            }
            return;
        }
        if shift {
            let d = p.sub(a);
            if matches!(self.tool, Oval | Rect) {
                let side = d.0.abs().max(d.1.abs());
                p = a.add(Pt(side * d.0.signum(), side * d.1.signum()));
            } else {
                let step = std::f32::consts::FRAC_PI_4;
                let angle = (d.1.atan2(d.0) / step).round() * step;
                p = a.add(Pt(angle.cos(), angle.sin()).mul(d.length()));
            }
        }
        self.pts.truncate(1);
        self.pts.push(p)
    }
    pub fn bounds(&self) -> Area {
        let a = self.pts[0];
        if self.tool == Text {
            let f = font();
            let w = self
                .text
                .split('\n')
                .map(|s| s.chars().map(|c| advance(&f, c, self.width).1).sum::<f32>())
                .fold(self.width * 0.3, f32::max);
            return Area(
                a,
                a.add(Pt(
                    w,
                    self.width * 1.25 * self.text.split('\n').count() as f32,
                )),
            );
        }
        let area = self
            .pts
            .iter()
            .fold(Area(a, a), |b, &p| b.union(Area(p, p)));
        area.pad(match self.tool {
            Photo => 0.,
            Arrow => self.width * 3. + 9.,
            _ => self.width / 2.,
        })
    }
    pub fn hit(&self, p: Pt, tol: f32) -> bool {
        if self.tool == Eraser || !self.bounds().pad(tol).has(p) {
            return false;
        }
        if matches!(self.tool, Photo | Text | Rect | Oval) {
            return true;
        }
        let r = tol + self.width * 0.5;
        self.pts[0].sub(p).length() <= r
            || self.pts.windows(2).any(|w| {
                let d = w[1].sub(w[0]);
                let q = p.sub(w[0]);
                let t =
                    ((q.0 * d.0 + q.1 * d.1) / (d.0 * d.0 + d.1 * d.1).max(0.0001)).clamp(0., 1.);
                q.sub(d.mul(t)).length() <= r
            })
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Paper {
    #[default]
    Dots,
    Plain,
    Grid,
    Ruled,
}
impl Paper {
    pub fn info(self) -> (&'static str, &'static str) {
        match self {
            Self::Dots => ("dots", "Noktalı"),
            Self::Plain => ("plain", "Düz"),
            Self::Grid => ("grid", "Kareli"),
            Self::Ruled => ("ruled", "Çizgili"),
        }
    }
}
pub type Scene = Vec<Arc<Item>>;
#[derive(Clone, Serialize, Deserialize)]
pub struct Doc {
    #[serde(default)]
    pub paper: Paper,
    #[serde(default)]
    pub print_paper: bool,
    pub items: Scene,
    pub infinite: bool,
    pub dark: bool,
    pub center: Pt,
    pub zoom: f32,
}
impl Default for Doc {
    fn default() -> Self {
        Self {
            items: vec![],
            infinite: true,
            paper: Paper::Dots,
            print_paper: false,
            dark: false,
            center: Pt(0., 0.),
            zoom: 1.,
        }
    }
}
impl Doc {
    pub fn content(&self) -> Option<Area> {
        self.items
            .iter()
            .filter(|i| i.tool != Eraser)
            .map(|i| i.bounds())
            .reduce(Area::union)
            .map(|b| b.pad(32.))
    }
    pub fn view(&self, size: Pt) -> Area {
        let d = size.mul(0.5 / self.zoom);
        Area(self.center.sub(d), self.center.add(d))
    }
    pub fn zoom_at(&mut self, target: f32, p: Pt) {
        let z = target.clamp(0.025, 16.);
        self.center = p.add(self.center.sub(p).mul(self.zoom / z));
        self.zoom = z
    }
    pub fn fit(&mut self, size: Pt) {
        let frame = if self.infinite {
            self.content()
        } else {
            Some(SHEET)
        };
        if let Some(b) = frame {
            self.center = b.center();
            self.zoom = ((size.0 - 48.) / b.size().0)
                .min((size.1 - 48.) / b.size().1)
                .clamp(0.025, if self.infinite { 2. } else { 1. });
        } else {
            self.center = Pt::default();
            self.zoom = 1.
        }
    }
    pub fn path() -> PathBuf {
        if let Some(dir) = std::env::var_os("DRAWT_DATA_DIR") {
            return PathBuf::from(dir).join("tuval.json");
        }
        dirs::data_local_dir()
            .expect("Kullanıcı veri klasörü bulunamadı")
            .join("Drawt")
            .join("tuval.json")
    }
    pub fn load(path: &Path) -> Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let mut doc: Self = serde_json::from_slice(&fs::read(path)?)?;
        doc.validate()?;
        Ok(doc)
    }
    pub fn validate(&mut self) -> Result<()> {
        let doc = self;
        // A click with the text tool can leave a provisional empty label during autosave.
        doc.items
            .retain(|it| it.tool != Text || !it.text.trim().is_empty());
        ensure!(
            (0.025..=16.).contains(&doc.zoom)
                && doc.items.iter().all(|x| !x.pts.is_empty()
                    && x.width > 0.
                    && !matches!(x.tool, Select | Hand | Lasso)
                    && (x.tool != Photo
                        || (x.pts.len() == 2
                            && x.picture.as_ref().is_some_and(|img| img.pixels().is_some())))),
            "Kayıt geçersiz"
        );
        Ok(())
    }
    #[cfg(test)]
    pub fn save(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec(self)?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
}
