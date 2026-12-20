impl Drawt {
    fn tabs(&self, t: ThemeColors, cx: &Context<Self>) -> Div {
        let n = self.book.tabs.len();
        let capacity = (((self.size.0 + LEFT - 245.) / 150.) as usize).max(1);
        let first = (self.book.active.saturating_sub(capacity - 1)).min(n.saturating_sub(capacity));
        let mut strip = row()
            .absolute()
            .left_0()
            .top(px(108.))
            .w_full()
            .h(px(36.))
            .px(px(10.))
            .gap(px(4.))
            .bg(rgb(t.hover))
            .border_b_1()
            .border_color(rgb(t.line));
        if n > capacity {
            strip = strip.child(self.btn(
                Cmd::Tab((self.book.active + n - 1) % n),
                "prev",
                "Önceki sekme",
                cx,
            ));
        }
        for i in first..(first + capacity).min(n) {
            let current = self.book.active == i;
            let name = &self.book.tabs[i].name;
            let editing = current && self.rename.is_some();
            let label = if editing {
                self.rename.as_ref().unwrap().0.clone()
            } else {
                name.clone()
            };
            let area = row()
                .id(("tab", i))
                .h(px(28.))
                .w(px(146.))
                .rounded(px(7.))
                .pl(px(9.))
                .pr(px(4.))
                .gap(px(5.))
                .when(current, |el| {
                    el.bg(rgb(t.panel)).font_weight(FontWeight::SEMIBOLD)
                })
                .when(!current, |el| el.hover(move |x| x.bg(rgb(t.line))))
                .when(editing, |el| el.border_1().border_color(rgb(t.accent)))
                .child(
                    row()
                        .id(("tab-name", i))
                        .cursor_pointer()
                        .h_full()
                        .flex_1()
                        .min_w_0()
                        .gap(px(6.))
                        .child(icon("page", if current { t.accent } else { t.dim }, 14.))
                        .on_click(cx.listener(move |s, e: &ClickEvent, win, cx| {
                            s.focus.focus(win, cx);
                            s.act(Cmd::Tab(i), cx);
                            if e.click_count() >= 2 {
                                s.act(Cmd::Rename, cx)
                            }
                        }))
                        .child(
                            div()
                                .text_size(px(12.))
                                .truncate()
                                .text_color(rgb(if current { t.accent } else { t.dim }))
                                .when(editing && self.rename.as_ref().is_some_and(|r| r.1), |el| {
                                    el.bg(rgb(t.tint))
                                })
                                .child(if editing {
                                    format!("{label}│")
                                } else {
                                    label
                                }),
                        ),
                )
                .child(
                    button(Cmd::CloseTab(i), "Sekmeyi kapat", cx)
                        .size(px(20.))
                        .rounded(px(5.))
                        .hover(move |el| el.bg(rgb(t.line)))
                        .child(icon("close", t.dim, 14.)),
                );
            strip = strip.child(area);
        }
        if n > capacity {
            strip = strip.child(self.btn(
                Cmd::Tab((self.book.active + 1) % n),
                "next",
                "Sonraki sekme",
                cx,
            ))
        }
        let (pattern, name) = self.book.doc.paper.info();
        strip
            .child(self.btn(Cmd::AddTab, "plus", "Yeni sekme   ⌘T", cx))
            .child(spacer())
            .child(
                button(Cmd::PaperMenu, "Arka planı değiştir", cx)
                    .h(px(28.))
                    .gap(px(7.))
                    .px(px(10.))
                    .text_size(px(12.))
                    .hover(move |el| el.bg(rgb(t.line)))
                    .child(icon(pattern, t.dim, 17.))
                    .child(format!("Arka plan · {name}")),
            )
    }
    fn papers(&self, t: ThemeColors, cx: &Context<Self>) -> Stateful<Div> {
        div()
            .id("paper-menu")
            .occlude()
            .absolute()
            .top(px(TOP - 2.))
            .right(px(12.))
            .w(px(182.))
            .flex()
            .flex_col()
            .rounded(px(10.))
            .shadow_lg()
            .bg(rgb(t.panel))
            .p(px(5.))
            .children(
                [Paper::Plain, Paper::Dots, Paper::Grid, Paper::Ruled]
                    .into_iter()
                    .map(|p| {
                        let (id, label) = p.info();
                        button(Cmd::Paper(p), label, cx)
                            .h(px(36.))
                            .px(px(10.))
                            .gap(px(9.))
                            .hover(move |x| x.bg(rgb(t.hover)))
                            .child(icon(id, t.dim, 17.))
                            .child(label)
                            .child(spacer())
                            .when(p == self.book.doc.paper, |x| {
                                x.child(icon("done", t.accent, 16.))
                            })
                    }),
            )
    }
    fn color_panel(
        &mut self,
        t: ThemeColors,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        use picker::{HEIGHT, WIDTH};
        let p = self.picker.as_ref().unwrap();
        let picker::Hsv(h, s, v) = p.hsv;
        if self.gradient.as_ref().is_none_or(|g| g.0 != h) {
            let next = Arc::new(picker::gradient(Some(h)));
            if let Some((_, old)) = self.gradient.replace((h, next)) {
                let _ = window.drop_image(old);
            }
        }
        let sv = self.gradient.as_ref().unwrap().1.clone();
        let region = |hue: bool, bitmap: Arc<RenderImage>, x: f32, y: f32| {
            let height = if hue { 16. } else { HEIGHT };
            div()
                .id(if hue { "hue" } else { "shade" })
                .relative()
                .w(px(WIDTH))
                .h(px(height))
                .overflow_hidden()
                .rounded(px(6.))
                .cursor(CursorStyle::Crosshair)
                .child(img(bitmap).size_full().object_fit(ObjectFit::Fill))
                .child(
                    div()
                        .absolute()
                        .left(px((x * WIDTH - 6.).clamp(0., WIDTH - 12.)))
                        .top(px((y * height - 6.).clamp(0., height - 12.)))
                        .size(px(12.))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(0xffffff))
                        .shadow_sm(),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                        if let Some(p) = &mut s.picker {
                            p.drag = Some(hue);
                            p.point(Pt(e.position.x.into(), e.position.y.into()));
                            cx.notify()
                        }
                    }),
                )
        };
        let fields =
            row()
                .gap(px(5.))
                .children(
                    ["HEX", "R", "G", "B"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, label)| {
                            let is_selected = p.input.as_ref().is_some_and(|entry| entry.0 == i);
                            let value = p.field(i);
                            let col = if is_selected && p.invalid {
                                0xeb4e55
                            } else if is_selected {
                                t.accent
                            } else {
                                t.line
                            };
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .w(px(if i == 0 { 88. } else { 47. }))
                                .child(div().text_size(px(11.)).text_color(rgb(t.dim)).child(label))
                                .child(
                                    row()
                                        .id(("field", i))
                                        .h(px(29.))
                                        .px(px(6.))
                                        .rounded(px(6.))
                                        .border_1()
                                        .border_color(rgb(col))
                                        .cursor(CursorStyle::IBeam)
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .when(
                                                    is_selected
                                                        && p.input.as_ref().is_some_and(|v| v.2),
                                                    |x| x.bg(rgb(t.tint)),
                                                )
                                                .child(if i == 0 {
                                                    format!("#{value}")
                                                } else {
                                                    value
                                                }),
                                        )
                                        .on_click(cx.listener(move |s, _, win, cx| {
                                            s.focus.focus(win, cx);
                                            if let Some(p) = &mut s.picker
                                                && p.commit()
                                            {
                                                p.start(i)
                                            }
                                            cx.notify()
                                        })),
                                )
                        }),
                );
        div()
            .id("color-panel")
            .absolute()
            .left(px(picker::LEFT))
            .top(px(picker::TOP))
            .occlude()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(12.))
            .bg(rgb(t.panel))
            .shadow_lg()
            .child(region(false, sv, s, 1. - v))
            .child(region(true, self.hue.clone(), h, 0.5))
            .child(fields)
            .when(p.invalid, |el| {
                el.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(t.dim))
                        .child("6 haneli HEX veya 0–255 arası değer gir."),
                )
            })
            .child(
                row()
                    .gap(px(7.))
                    .child(
                        div()
                            .size(px(27.))
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(t.line))
                            .bg(rgb(p.hsv.rgb())),
                    )
                    .child(self.btn(Cmd::Sample, "sample", "Tuvalden renk al   I", cx))
                    .child(spacer())
                    .child(
                        button(Cmd::Palette, "Vazgeç   Esc", cx)
                            .px(px(7.))
                            .h(px(30.))
                            .text_color(rgb(t.dim))
                            .hover(move |el| el.bg(rgb(t.hover)))
                            .child("Vazgeç"),
                    )
                    .child(
                        button(Cmd::Apply, "Rengi uygula   Enter", cx)
                            .h(px(30.))
                            .px(px(12.))
                            .bg(rgb(0x4059db))
                            .text_color(rgb(0xffffff))
                            .hover(|el| el.bg(rgb(0x334bc6)))
                            .child("Uygula"),
                    ),
            )
    }
}
