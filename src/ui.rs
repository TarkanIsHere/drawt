use super::*;

#[derive(Clone, Copy)]
struct ThemeColors {
    panel: u32,
    fg: u32,
    dim: u32,
    line: u32,
    hover: u32,
    accent: u32,
    tint: u32,
}
impl ThemeColors {
    fn new(dark: bool) -> Self {
        if dark {
            Self {
                panel: 0x262830,
                fg: 0xf4f5fc,
                dim: 0xb3b9c6,
                line: 0x3c404d,
                hover: 0x343844,
                accent: 0xabbaff,
                tint: 0x323f6e,
            }
        } else {
            Self {
                panel: 0xffffff,
                fg: 0x252938,
                dim: 0x60697b,
                line: 0xe3e6ee,
                hover: 0xf0f2f7,
                accent: 0x3651d2,
                tint: 0xe9edff,
            }
        }
    }
}
struct Hint(String);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x232635))
            .text_color(rgb(0xffffff))
            .text_size(px(12.))
            .rounded(px(7.))
            .px(px(10.))
            .py(px(6.))
            .child(self.0.clone())
    }
}
fn icon(name: &str, color: u32, size: f32) -> Svg {
    let path = match name {
        "lasso" => "M8 19C-1 16 1 4 12 4c12 0 13 14 1 15M8 19c0-3 5-3 5 0s-5 3-5 0m1 2-2 2",
        "grid" => "M3 3h18v18H3ZM9 3v18m6 0V3M3 9h18M3 15h18",
        "dots" => "M5 5h.4M12 5h.4M19 5h.4M5 12h.4M12 12h.4M19 12h.4M5 19h.4M12 19h.4M19 19h.4",
        "ruled" => "M4 5h16M4 10h16M4 15h16M4 20h16",
        "plain" => "M4 4h16v16H4z",
        "close" => "M6 6l12 12M6 18L18 6",
        "prev" => "M15 5l-7 7 7 7",
        "next" => "M9 5l7 7-7 7",
        "copy" => "M9 9h12v12H9zM15 5V3H3v12h2",
        "duplicate" => "M9 9h12v12H9zM15 5V3H3v12h2M12 15h6M15 12v6",
        "sample" => "M4 17l10-10 3 3L7 20l-4 1zM12 5l7 7M15 7l4-4q3-1 2 2l-4 4",
        "palette" => {
            "M21 12c0-5-4-9-9-9s-9 4-9 9 4 9 9 9c3 0 1-3 1-4 0-3 8 1 8-5ZM8 9h.4M12 7h.4M16 9h.4M7 13h.4"
        }
        "select" => "M4 3L20 11L13 13L10 21Z",
        "hand" => {
            "M7.5 12V6a1.6 1.6 0 0 1 3.2 0v5V4a1.6 1.6 0 0 1 3.2 0v7V5.5a1.6 1.6 0 0 1 3.2 0V12 8a1.6 1.6 0 0 1 3.2 0v6c0 5-3 8-7.5 8-3 0-5-1.5-6.5-4L3 12.5c-1.3-2.3 1-4 2.5-2.5l2 2.5"
        }
        "pen" => {
            "M4.5 15.5L16.8 3.2Q18 2 19.4 3.4l1.2 1.2Q22 6 20.8 7.2L8.5 19.5 3 21z M14.5 5.5l4 4M4.5 15.5l4 4"
        }
        "brush" => {
            "M8.4 13.6Q10 9 19.6 3q3-1 1.4 2c-4 6-7.5 9.6-10.5 10.8M9 13.5C3 12 6 18 2 20c7 2 11-2 8.5-5Z"
        }
        "marker" => "M10 16l-4-4L15 3l6 6-9 9zM8 14l-4 4 2 2 5-3M2 21h12",
        "eraser" => "M10.5 5.5L3 13q-1 1 0 2l6 6h4L21 13q1-1 0-2l-7-7q-1-1-2 0zM6 10l9 9M12 21h9",
        "line" => "M4 20L20 4",
        "arrow" => "M4 20L20 4M8 4h12v12",
        "rect" => "M5 4H19Q21 4 21 6V18Q21 20 19 20H5Q3 20 3 18V6Q3 4 5 4Z",
        "oval" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0",
        "text" => "M4 8V4H20V8M12 4V20M8 20H16",
        "undo" => "M9 4L3 10L9 16M3 10H14C22 10 22 20 15 20H12",
        "redo" => "M15 4L21 10L15 16M21 10H10C2 10 2 20 9 20H12",
        "paste" => "M9 5H6q-2 0-2 2v12q0 2 2 2h12q2 0 2-2V7q0-2-2-2h-3M9 3h6v4H9ZM8 12h8M8 16h6",
        "clear" => "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7",
        "inf" => "M12 12C6 1 2 8 2 12s4 11 10 0 10-4 10 0-4 11-10 0Z",
        "page" => "M5 3h10l4 4v14H5ZM14 3v5h5",
        "sun" => {
            "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0 M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"
        }
        "moon" => "M20.5 14.5A9 9 0 1 1 9.5 3.5a8 8 0 0 0 11 11Z",
        "export" => "M12 3v12M7 8l5-5 5 5M4 13v6q0 2 2 2h12q2 0 2-2v-6",
        "fit" => "M3 9V4h6M15 4h6v5M3 15v5h6m6 0h6v-5",
        "plus" => "M5 12h14M12 5v14",
        "minus" => "M5 12h14",
        "done" => "M4 12l5 5L20 6",
        "logo" => "M18 4L10 17C6 23 1 17 6 12Q10 8 13 12C15 15 11 23 21 14",
        _ => "",
    };
    let weight = match name {
        "logo" => 3.2,
        "dots" => 3.,
        _ => 1.85,
    };
    svg().size(px(size)).text_color(rgb(color)).data(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="none" stroke="black" stroke-width="{weight}" stroke-linecap="round" stroke-linejoin="round" d="{path}"/></svg>"#).as_bytes())
}
fn row() -> Div {
    div().flex().flex_row().items_center()
}
fn spacer() -> Div {
    div().flex_1()
}
fn divider(t: ThemeColors) -> Div {
    div().mx(px(8.)).w(px(1.)).h(px(20.)).bg(rgb(t.line))
}
fn shortcut_label(label: &str) -> String {
    if cfg!(windows) {
        label.replace("⇧⌘", "Ctrl+Shift+").replace('⌘', "Ctrl+")
    } else {
        label.to_owned()
    }
}

fn button(cmd: Cmd, label: &str, cx: &Context<Drawt>) -> Stateful<Div> {
    let tip = shortcut_label(label);
    row()
        .id(SharedString::from(format!("{cmd:?}-{label}")))
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(px(8.))
        .on_click(cx.listener(move |s, _, window, cx| {
            s.focus.focus(window, cx);
            if cmd == Cmd::Clear && !s.book.doc.items.is_empty() {
                let response = window.prompt(
                    PromptLevel::Warning,
                    "Tüm tuval temizlensin mi?",
                    Some(&shortcut_label("Sayfa dışındaki çizimler de temizlenecek. Uygulamayı kapatmadan önce ⌘Z ile geri alabilirsin.")),
                    &[PromptButton::cancel("Vazgeç"), PromptButton::ok("Temizle")],
                    cx,
                );
                cx.spawn(async move |this, cx| {
                    if response.await == Ok(1) {
                        let _ = this.update(cx, |s, cx| s.act(Cmd::Clear, cx));
                    }
                }).detach();
                return;
            }
            s.act(cmd, cx)
        }))
        .tooltip(move |_, cx| cx.new(|_| Hint(tip.clone())).into())
}
impl Drawt {
    fn btn(&self, cmd: Cmd, id: &str, tip: &str, cx: &Context<Self>) -> Stateful<Div> {
        let t = ThemeColors::new(self.book.doc.dark);
        let active = cmd == Cmd::Tool(self.tool);
        let disabled = matches!(cmd, Cmd::Undo) && self.book.undo.is_empty() && self.edit.is_none()
            || matches!(cmd, Cmd::Redo) && self.book.redo.is_empty();
        let col = if active { t.accent } else { t.fg };
        button(cmd, tip, cx)
            .size(px(if matches!(cmd, Cmd::Tool(_)) {
                if self.size.1 < 500. { 32. } else { 38. }
            } else {
                32.
            }))
            .when(active, |el| el.bg(rgb(t.tint)))
            .when(disabled, |el| el.opacity(0.35).cursor_default())
            .when(!active && !disabled, |el| {
                el.hover(move |x| x.bg(rgb(t.hover)))
                    .active(move |x| x.bg(rgb(t.tint)))
            })
            .child(icon(
                id,
                col,
                if matches!(cmd, Cmd::Tool(_)) {
                    21.
                } else {
                    18.
                },
            ))
    }
    fn header(&self, t: ThemeColors, cx: &Context<Self>) -> Div {
        let full = self.size.0 > 860.;
        row()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(56.))
            .pl(px(if cfg!(target_os = "macos") { 88. } else { 16. }))
            .pr(px(16.))
            .gap(px(3.))
            .border_b_1()
            .border_color(rgb(t.line))
            .child(
                row()
                    .gap(px(6.))
                    .mr(px(14.))
                    .child(
                        div()
                            .size(px(27.))
                            .rounded(px(8.))
                            .bg(rgb(0x435ce2))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("logo", 0xffffff, 23.)),
                    )
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child("Drawt"),
                    ),
            )
            .child(divider(t))
            .child(self.btn(Cmd::Undo, "undo", "Geri al   ⌘Z", cx))
            .child(self.btn(Cmd::Redo, "redo", "Yinele   ⇧⌘Z", cx))
            .child(divider(t))
            .child(
                button(Cmd::Paste, "Yapıştır   ⌘V", cx)
                    .h(px(32.))
                    .px(px(7.))
                    .gap(px(6.))
                    .hover(move |x| x.bg(rgb(t.hover)))
                    .child(icon("paste", t.fg, 18.))
                    .when(full, |x| x.child("Yapıştır")),
            )
            .child(self.btn(
                Cmd::Clear,
                "clear",
                "Tuvali temizle   ·   ⌘Z ile geri al",
                cx,
            ))
            .child(
                spacer()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                button(
                    Cmd::Mode,
                    if self.book.doc.infinite {
                        "Sabit sayfaya geç"
                    } else {
                        "Sonsuz tuvale geç"
                    },
                    cx,
                )
                .gap(px(7.))
                .h(px(32.))
                .px(px(10.))
                .bg(rgb(t.hover))
                .hover(move |x| x.bg(rgb(t.tint)))
                .child(icon(
                    if self.book.doc.infinite {
                        "inf"
                    } else {
                        "page"
                    },
                    t.fg,
                    19.,
                ))
                .child(if self.book.doc.infinite {
                    "Sonsuz tuval"
                } else {
                    "Sabit sayfa"
                }),
            )
            .child(self.btn(
                Cmd::Theme,
                if self.book.doc.dark { "sun" } else { "moon" },
                "Temayı değiştir",
                cx,
            ))
            .child(
                button(Cmd::Export, "Dışa aktar", cx)
                    .ml(px(8.))
                    .h(px(34.))
                    .px(px(14.))
                    .gap(px(8.))
                    .bg(rgb(0x4059db))
                    .hover(|x| x.bg(rgb(0x334bc6)))
                    .text_color(rgb(0xffffff))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(icon("export", 0xffffff, 17.))
                    .child("Dışa aktar"),
            )
    }
    fn options(&self, t: ThemeColors, cx: &Context<Self>) -> Div {
        let tool = self.active();
        let w = self.width();
        let full = self.size.0 > 957.;
        let mut bar = row()
            .absolute()
            .left_0()
            .top(px(56.))
            .w_full()
            .h(px(52.))
            .px(px(18.))
            .border_b_1()
            .border_color(rgb(t.line))
            .child(
                row()
                    .gap(px(8.))
                    .w(px(if full { 130. } else { 106. }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(icon(tool.info().0, t.accent, 18.))
                    .child(tool.info().1),
            );
        if self.selected.len() > 1 {
            return bar
                .child(divider(t))
                .child(format!("{} nesne seçili", self.selected.len()))
                .child(divider(t))
                .child(self.btn(Cmd::Copy, "copy", "Kopyala   ⌘C", cx))
                .child(self.btn(Cmd::Duplicate, "duplicate", "Çoğalt   ⌘D", cx))
                .child(
                    div()
                        .ml(px(12.))
                        .text_color(rgb(t.dim))
                        .child("Taşımak için sürükle   ·   Silmek için Delete"),
                );
        }
        if matches!(tool, Hand | Select | Photo | Lasso) {
            return bar
                .child(divider(t))
                .child(div().text_color(rgb(t.dim)).child(match tool {
                    Lasso => "Nesnelerin çevresini çiz. Seçimi taşımak için sürükle.",
                    Hand => "Tuvali sürükle veya izleme dörtgeninde iki parmakla kaydır.",
                    Photo => "Görseli taşı veya sağ alt köşeden boyutlandır.",
                    _ => "Bir nesneyi tıklayıp taşı. Metni düzenlemek için çift tıkla.",
                }));
        }
        if tool != Eraser {
            bar = bar.child(divider(t)).child(
                row().gap(px(if full { 5. } else { 0. })).children(
                    COLORS
                        .into_iter()
                        .zip([
                            "Mürekkep",
                            "Gri",
                            "Beyaz",
                            "Kırmızı",
                            "Turuncu",
                            "Sarı",
                            "Yeşil",
                            "Turkuaz",
                            "Mavi",
                            "Lacivert",
                            "Mor",
                            "Pembe",
                        ])
                        .map(|(color, name)| {
                            let chosen = self.pigment() == color;
                            button(Cmd::Color(color), name, cx)
                                .size(px(if full { 28. } else { 26. }))
                                .rounded_full()
                                .border_2()
                                .border_color(rgb(if chosen { t.accent } else { t.panel }))
                                .hover(move |x| x.border_color(rgb(t.dim)))
                                .child(
                                    div()
                                        .size(px(20.))
                                        .bg(rgb(color))
                                        .rounded_full()
                                        .border_1()
                                        .border_color(rgba(0x81859540)),
                                )
                        }),
                ),
            );
        }
        if tool != Eraser {
            let c = self.pigment();
            bar = bar
                .child(
                    button(Cmd::Palette, "Renk seçici  ·  HEX ve RGB", cx)
                        .ml(px(4.))
                        .size(px(29.))
                        .bg(rgb(t.hover))
                        .hover(move |el| el.bg(rgb(t.tint)))
                        .child(icon(
                            "palette",
                            if COLORS.contains(&c) { t.fg } else { c },
                            21.,
                        )),
                )
                .when(full, |el| {
                    el.child(self.btn(Cmd::Sample, "sample", "Damlalık   I", cx))
                });
        }
        let step = if matches!(tool, Text | Marker | Eraser) {
            2.
        } else {
            1.
        };
        let sizes = match tool {
            Text => [14., 20., 28., 40., 60.],
            Marker | Eraser => [8., 16., 24., 32., 48.],
            Brush => [3., 6., 12., 20., 30.],
            _ => [1., 3., 5., 8., 12.],
        };
        bar = bar
            .child(divider(t))
            .when(full, |el| {
                el.child(
                    div()
                        .mr(px(6.))
                        .text_color(rgb(t.dim))
                        .child(if tool == Text { "Boyut" } else { "Kalınlık" }),
                )
            })
            .child(
                row()
                    .gap(px(1.))
                    .children(sizes.into_iter().enumerate().map(|(i, val)| {
                        let chosen = val == w;
                        button(Cmd::Width(val), &format!("{val} px"), cx)
                            .size(px(27.))
                            .when(chosen, |x| x.bg(rgb(t.tint)))
                            .hover(move |x| x.bg(rgb(t.hover)))
                            .child(
                                div()
                                    .size(px(3. + i as f32 * 2.6))
                                    .rounded_full()
                                    .bg(rgb(if chosen { t.accent } else { t.fg })),
                            )
                    })),
            )
            .child(
                row()
                    .ml(px(7.))
                    .bg(rgb(t.hover))
                    .rounded(px(8.))
                    .child(self.btn(Cmd::Width(w - step), "minus", "İncelt", cx))
                    .child(div().w(px(46.)).text_center().child(format!("{w} px")))
                    .child(self.btn(Cmd::Width(w + step), "plus", "Kalınlaştır", cx)),
            );
        if self.edit.is_some() {
            bar = bar.child(spacer()).child(
                button(Cmd::Done, "Bitir   ⌘Enter", cx)
                    .bg(rgb(t.tint))
                    .text_color(rgb(t.accent))
                    .h(px(30.))
                    .px(px(9.))
                    .gap(px(4.))
                    .child(icon("done", t.accent, 16.))
                    .when(full, |el| el.child("Bitir")),
            )
        }
        bar
    }
    fn rail(&self, t: ThemeColors, cx: &Context<Self>) -> Div {
        // 12 buttons, 3 dividers, 14 gaps and top padding need 553 px.
        let roomy = self.size.1 >= 556.;
        let mut rail = div()
            .absolute()
            .left_0()
            .top(px(TOP))
            .bottom(px(BOTTOM))
            .w(px(LEFT))
            .flex()
            .flex_col()
            .items_center()
            .pt(px(8.))
            .gap(px(if roomy { 4. } else { 1. }))
            .border_r_1()
            .border_color(rgb(t.line));
        for tool in TOOLS {
            if matches!(tool, Pen | Line | Text) {
                rail = rail.child(
                    div()
                        .h(px(1.))
                        .my(px(if roomy { 5. } else { 2. }))
                        .w(px(26.))
                        .bg(rgb(t.line)),
                )
            }
            let (id, name, key) = tool.info();
            rail = rail.child(self.btn(
                Cmd::Tool(tool),
                id,
                &format!("{name}   {}", key.to_uppercase()),
                cx,
            ))
        }
        rail
    }
    fn footer(&self, t: ThemeColors, cx: &Context<Self>) -> Div {
        let hint = if !self.notice.is_empty() {
            self.notice.clone()
        } else if self.edit.is_some() {
            shortcut_label("⌘Enter ile bitir   ·   Esc ile vazgeç")
        } else if !self.selected.is_empty() {
            "Silmek için Delete tuşuna bas".into()
        } else if self.tool == Text {
            "Yazmak veya düzenlemek için tıkla".into()
        } else if matches!(self.tool, Rect | Oval | Arrow | Line) {
            "Oranı veya açıyı sabitlemek için Shift’e bas".into()
        } else if !self.book.doc.infinite {
            "1600 × 1000 px".into()
        } else {
            "Boşluk + sürükle ile gezin".into()
        };
        row()
            .absolute()
            .bottom_0()
            .w_full()
            .px(px(16.))
            .h(px(BOTTOM))
            .gap(px(7.))
            .text_size(px(12.))
            .text_color(rgb(t.dim))
            .border_t_1()
            .border_color(rgb(t.line))
            .child(
                div()
                    .size(px(7.))
                    .rounded_full()
                    .bg(rgb(if self.status == "Kaydedilemedi" {
                        0xee4950
                    } else if self.pending {
                        0xeaa33c
                    } else {
                        0x27a377
                    })),
            )
            .child(self.status.clone())
            .child(divider(t))
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(hint),
            )
            .child(self.btn(Cmd::Zoom(0.8), "minus", "Uzaklaştır   ⌘−", cx))
            .child(
                button(Cmd::Reset, "Gerçek boyut", cx)
                    .w(px(52.))
                    .h(px(28.))
                    .hover(move |x| x.bg(rgb(t.hover)))
                    .text_color(rgb(t.fg))
                    .child(format!("%{:.0}", self.book.doc.zoom * 100.)),
            )
            .child(self.btn(Cmd::Zoom(1.25), "plus", "Yakınlaştır   ⌘+", cx))
            .child(divider(t))
            .child(self.btn(Cmd::Fit, "fit", "Ekrana sığdır   ⌘0", cx))
    }
    fn scene(&mut self, window: &mut Window) -> Arc<RenderImage> {
        let view = window.viewport_size();
        let size = Pt(
            (f32::from(view.width) - LEFT).max(1.),
            (f32::from(view.height) - TOP - BOTTOM).max(1.),
        );
        if size != self.size {
            self.size = size;
            self.dirty = true
        }
        if self.dirty || self.frame.is_none() {
            let ratio = (if self.drag.is_some() {
                1.
            } else {
                window.scale_factor()
            })
            .min(3960. / size.0.max(size.1));
            let mut raster = paint::Raster::new(
                self.book.doc.view(size),
                self.book.doc.zoom * ratio,
                self.book.doc.dark,
            );
            for it in &self.book.doc.items {
                raster.draw(it)
            }
            if let Some(Drag::Draw(it)) = &self.drag {
                raster.draw(it)
            }
            if let Some(Drag::LassoPath(pts)) = &self.drag
                && pts.len() > 1
            {
                raster.lasso(pts, ratio)
            }
            for &i in &self.selected {
                raster.overlay(
                    &self.book.doc.items[i],
                    self.edit.as_ref().map(|e| (e.pos, e.all)),
                    ratio,
                    self.selected.len() == 1,
                )
            }
            let pix = raster.finish(self.book.doc.infinite, true, ratio, self.book.doc.paper);
            let (w, h) = (pix.width(), pix.height());
            let mut bytes = pix.take();
            for p in bytes.as_chunks_mut::<4>().0 {
                p.swap(0, 2)
            }
            let frame = image::Frame::new(image::RgbaImage::from_raw(w, h, bytes).unwrap());
            if let Some(old) = self.frame.replace(Arc::new(RenderImage::new(vec![frame]))) {
                let _ = window.drop_image(old);
            }
            self.dirty = false
        }
        self.frame.as_ref().unwrap().clone()
    }
}
impl Render for Drawt {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.scene(window);
        let t = ThemeColors::new(self.book.doc.dark);
        let cursor = if self.sampling {
            CursorStyle::Crosshair
        } else if matches!(self.drag, Some(Drag::Pan(..))) {
            CursorStyle::ClosedHand
        } else if self.space || self.tool == Hand {
            CursorStyle::OpenHand
        } else {
            match self.tool {
                Text => CursorStyle::IBeam,
                Select => CursorStyle::Arrow,
                _ => CursorStyle::Crosshair,
            }
        };
        let board = div()
            .id("tuval")
            .absolute()
            .left(px(LEFT))
            .top(px(TOP))
            .right_0()
            .bottom(px(BOTTOM))
            .cursor(cursor)
            .overflow_hidden()
            .on_drag_move(
                cx.listener(|s, e: &DragMoveEvent<ExternalPaths>, window, cx| {
                    s.file_drag = window
                        .last_input_was_keyboard()
                        .then(|| (e.drag(cx).clone(), e.bounds));
                }),
            )
            .on_drop(cx.listener(Self::drop_files))
            .drag_over::<ExternalPaths>(|style, _, _, _| {
                style.border_2().border_color(rgb(0x4059db))
            })
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::down))
            .on_mouse_move(cx.listener(Self::moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::up))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::up))
            .on_mouse_up_out(MouseButton::Middle, cx.listener(Self::up))
            .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                let delta = e.delta.pixel_delta(px(28.));
                if e.modifiers.platform
                    || e.modifiers.control
                    || matches!(e.delta, ScrollDelta::Lines(_))
                {
                    let f = (f32::from(delta.y) * 0.005).exp();
                    let p = s.world(e.position);
                    let doc = &mut s.book.doc;
                    doc.zoom_at(doc.zoom * f, p)
                } else {
                    let doc = &mut s.book.doc;
                    doc.center = doc
                        .center
                        .sub(Pt(delta.x.into(), delta.y.into()).mul(1. / doc.zoom))
                }
                s.changed(cx);
            }))
            .on_pinch(cx.listener(|s, e: &PinchEvent, _, cx| {
                let p = s.world(e.position);
                let doc = &mut s.book.doc;
                doc.zoom_at(doc.zoom * (1. + e.delta), p);
                s.changed(cx)
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, win, _| {
                        let _ = win.paint_image(b, b, Default::default(), frame, 0, false);
                    },
                )
                .size_full(),
            );
        div()
            .size_full()
            .relative()
            .bg(rgb(t.panel))
            .text_color(rgb(t.fg))
            .text_size(px(13.))
            .track_focus(&self.focus)
            .on_action(cx.listener(|s, _: &Undo, _, cx| s.act(Cmd::Undo, cx)))
            .on_action(cx.listener(|s, _: &Redo, _, cx| s.act(Cmd::Redo, cx)))
            .on_action(cx.listener(|s, _: &Paste, _, cx| s.clip_command(Cmd::Paste, cx)))
            .on_action(cx.listener(|s, _: &AddTab, _, cx| s.act(Cmd::AddTab, cx)))
            .on_action(cx.listener(|s, _: &ReopenTab, _, cx| s.act(Cmd::Reopen, cx)))
            .on_action(cx.listener(|s, _: &CopyObjects, _, cx| s.clip_command(Cmd::Copy, cx)))
            .on_action(cx.listener(|s, _: &CutObjects, _, cx| s.clip_command(Cmd::Cut, cx)))
            .on_action(cx.listener(|s, _: &Duplicate, _, cx| s.clip_command(Cmd::Duplicate, cx)))
            .on_action(cx.listener(|s, _: &SelectAll, _, cx| s.clip_command(Cmd::SelectAll, cx)))
            .on_action(cx.listener(|s, _: &Fit, _, cx| s.act(Cmd::Fit, cx)))
            .on_action(cx.listener(|s, _: &SavePng, _, cx| s.act(Cmd::SaveAs(false), cx)))
            .on_action(cx.listener(|s, _: &SaveJpg, _, cx| s.act(Cmd::SaveAs(true), cx)))
            .on_action(cx.listener(|s, _: &Theme, _, cx| s.act(Cmd::Theme, cx)))
            .on_action(cx.listener(|s, _: &SwitchMode, _, cx| s.act(Cmd::Mode, cx)))
            .on_key_down(cx.listener(Self::key))
            .on_key_up(cx.listener(|s, e: &KeyUpEvent, _, cx| {
                if e.keystroke.key == "space" {
                    s.space = false;
                    cx.notify()
                }
            }))
            .child(board)
            .child(self.header(t, cx))
            .child(self.options(t, cx))
            .child(self.tabs(t, cx))
            .child(self.rail(t, cx))
            .child(self.footer(t, cx))
            .when(self.paper_menu, |root| root.child(self.papers(t, cx)))
            .when(self.picker.is_some(), |root| {
                root.child(self.color_panel(t, window, cx))
            })
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if let Some(p) = &mut s.picker
                    && p.drag.is_some()
                {
                    if e.dragging() {
                        p.point(Pt(e.position.x.into(), e.position.y.into()));
                        cx.notify()
                    } else {
                        p.drag = None
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, _| {
                    if let Some(p) = &mut s.picker {
                        p.drag = None
                    }
                }),
            )
            .when(self.show_export, |root| {
                root.child(
                    div()
                        .id("formats")
                        .occlude()
                        .absolute()
                        .right(px(16.))
                        .top(px(50.))
                        .flex()
                        .flex_col()
                        .p(px(5.))
                        .w(px(210.))
                        .rounded(px(11.))
                        .shadow_lg()
                        .bg(rgb(t.panel))
                        .child(
                            button(Cmd::PrintPaper, "Arka plan desenini çıktıya ekle", cx)
                                .h(px(36.))
                                .px(px(10.))
                                .gap(px(7.))
                                .hover(move |el| el.bg(rgb(t.hover)))
                                .child(
                                    row()
                                        .size(px(16.))
                                        .justify_center()
                                        .rounded(px(4.))
                                        .border_1()
                                        .border_color(rgb(t.dim))
                                        .when(self.book.doc.print_paper, |el| {
                                            el.child(icon("done", t.accent, 14.))
                                        }),
                                )
                                .child("Deseni dahil et")
                                .child(spacer()),
                        )
                        .children(
                            [(false, "PNG", "⌘S"), (true, "JPEG", "⇧⌘S")]
                                .into_iter()
                                .map(|(jpg, label, key)| {
                                    button(Cmd::SaveAs(jpg), label, cx)
                                        .w_full()
                                        .px(px(12.))
                                        .h(px(38.))
                                        .gap(px(10.))
                                        .hover(move |el| el.bg(rgb(t.hover)))
                                        .child(icon("page", t.dim, 16.))
                                        .child(label)
                                        .child(spacer())
                                        .child(
                                            div().text_color(rgb(t.dim)).child(shortcut_label(key)),
                                        )
                                }),
                        ),
                )
            })
    }
}

include!("panels.rs");
