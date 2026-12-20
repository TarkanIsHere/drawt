use crate::model::Pt;

pub const WIDTH: f32 = 244.;
pub const HEIGHT: f32 = 120.;
pub const LEFT: f32 = 166.;
pub const TOP: f32 = 108.;
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Hsv(pub f32, pub f32, pub f32);
impl Hsv {
    pub fn from_rgb(c: u32) -> Self {
        let r = (c >> 16) as f32 / 255.;
        let g = ((c >> 8) & 255) as f32 / 255.;
        let b = (c & 255) as f32 / 255.;
        let v = r.max(g).max(b);
        let d = v - r.min(g).min(b);
        if d == 0. {
            return Self(0., 0., v);
        }
        let hue = if v == r {
            (g - b) / d
        } else if v == g {
            2. + (b - r) / d
        } else {
            4. + (r - g) / d
        };
        Self(hue.rem_euclid(6.) / 6., d / v, v)
    }
    pub fn rgb(self) -> u32 {
        let Hsv(h, s, v) = self;
        let channel = |offset: f32| {
            let k = (offset + h * 6.) % 6.;
            ((v - v * s * k.min(4. - k).clamp(0., 1.)) * 255.).round() as u32
        };
        channel(5.) << 16 | channel(3.) << 8 | channel(1.)
    }
}
#[derive(Default)]
pub struct Picker {
    pub hsv: Hsv,
    pub drag: Option<bool>,
    pub input: Option<(usize, String, bool)>,
    pub invalid: bool,
}
impl Picker {
    pub fn new(color: u32) -> Self {
        Self {
            hsv: Hsv::from_rgb(color),
            ..Default::default()
        }
    }
    pub fn field(&self, i: usize) -> String {
        if let Some((index, ref s, _)) = self.input
            && index == i
        {
            return s.clone();
        }
        let c = self.hsv.rgb();
        if i == 0 {
            format!("{c:06X}")
        } else {
            format!("{}", (c >> ((3 - i) * 8)) & 255)
        }
    }
    pub fn start(&mut self, i: usize) {
        self.invalid = false;
        self.input = Some((i, self.field(i), true))
    }
    pub fn commit(&mut self) -> bool {
        if let Some((i, ref s, _)) = self.input {
            let rgb = if i == 0 {
                s.strip_prefix('#').unwrap_or(s).to_owned()
            } else {
                s.clone()
            };
            let c = if i == 0 {
                if rgb.len() == 6 {
                    u32::from_str_radix(&rgb, 16).ok()
                } else {
                    None
                }
            } else {
                let shift = (3 - i) * 8;
                rgb.parse::<u8>()
                    .ok()
                    .map(|n| (self.hsv.rgb() & !(255 << shift)) | ((n as u32) << shift))
            };
            if let Some(c) = c {
                self.hsv = Hsv::from_rgb(c);
                self.input = None;
                self.invalid = false
            } else {
                self.invalid = true;
                return false;
            }
        }
        true
    }
    pub fn type_in(&mut self, text: &str) {
        if self.input.is_none() {
            self.start(0)
        }
        let (idx, s, replace) = self.input.as_mut().unwrap();
        let input = text.trim().trim_start_matches('#');
        let valid = if *idx == 0 {
            input.chars().all(|c| c.is_ascii_hexdigit())
        } else {
            input.chars().all(|c| c.is_ascii_digit())
        };
        if !valid || input.is_empty() {
            return;
        }
        if *replace {
            s.clear();
            *replace = false
        }
        let cap = if *idx == 0 { 6 } else { 3 };
        if s.len() + input.len() <= cap {
            s.push_str(&input.to_ascii_uppercase());
            self.invalid = false
        }
    }
    pub fn point(&mut self, p: Pt) {
        let x = ((p.0 - LEFT - 14.) / WIDTH).clamp(0., 1.);
        let y = ((p.1 - TOP - 14.) / HEIGHT).clamp(0., 1.);
        if let Some(hue) = self.drag {
            self.input = None;
            self.invalid = false;
            if hue {
                self.hsv.0 = x
            } else {
                self.hsv.1 = x;
                self.hsv.2 = 1. - y
            }
        }
    }
}
pub fn gradient(hue: Option<f32>) -> gpui::RenderImage {
    let h = if hue.is_some() { HEIGHT as u32 } else { 1 };
    let img = image::RgbaImage::from_fn(WIDTH as u32, h, |x, y| {
        let u = x as f32 / (WIDTH - 1.);
        let c = if let Some(hue) = hue {
            Hsv(hue, u, 1. - y as f32 / (HEIGHT - 1.))
        } else {
            Hsv(u, 1., 1.)
        };
        let c = c.rgb();
        image::Rgba([c as u8, (c >> 8) as u8, (c >> 16) as u8, 255])
    });
    gpui::RenderImage::new(vec![image::Frame::new(img)])
}
