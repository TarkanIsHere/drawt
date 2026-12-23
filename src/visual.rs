//! Optional application-level smoke test. All documents use a fresh, isolated directory.
use super::*;

pub fn schedule(win: &mut Window, view: Entity<Drawt>, dir: PathBuf, step: usize) {
    win.on_next_frame(move |win, cx| {
        let capture =
            |win: &Window, name: &str| win.render_to_image().unwrap().save(dir.join(name)).unwrap();
        match step {
            0 => {}
            1 => {
                capture(win, "light.png");
                win.dispatch_keystroke(
                    Keystroke::parse_with_os("secondary-t", cx.platform_info().os).unwrap(),
                    cx,
                );
                view.update(cx, |s, cx| {
                    assert_eq!(s.book.tabs.len(), 2);
                    s.book.name = "Notlar".into();
                    s.act(Cmd::Paper(Paper::Grid), cx);
                    s.act(Cmd::Palette, cx);
                });
            }
            2 => {
                capture(win, "palette.png");
                view.update(cx, |s, cx| {
                    let p = s.picker.as_mut().unwrap();
                    p.start(0);
                    p.type_in("2B68DF");
                    s.act(Cmd::Apply, cx);
                    assert_eq!(s.color, 0x2b68df);
                    s.act(Cmd::PaperMenu, cx)
                });
            }
            3 => {
                capture(win, "papers.png");
                view.update(cx, |s, cx| s.act(Cmd::Paper(Paper::Ruled), cx));
                let mut pic = tiny_skia::Pixmap::new(102, 66).unwrap();
                pic.fill(tiny_skia::Color::from_rgba8(30, 123, 220, 255));
                let path = dir.join("fixture.png");
                pic.save_png(&path).unwrap();
                let position = point(px(300.), px(310.));
                if std::env::var_os("DRAWT_SMALL").is_some() {
                    win.simulate_mouse_move(position, cx);
                }
                let paths = ExternalPaths(vec![path].into());
                win.dispatch_event(
                    PlatformInput::FileDrop(FileDropEvent::Entered { position, paths }),
                    cx,
                );
                win.dispatch_event(
                    PlatformInput::FileDrop(FileDropEvent::Pending { position }),
                    cx,
                );
            }
            4 => {
                win.dispatch_event(
                    PlatformInput::FileDrop(FileDropEvent::Submit {
                        position: point(px(300.), px(310.)),
                    }),
                    cx,
                );
                view.update(cx, |s, cx| {
                    assert_eq!(s.book.doc.items.len(), 1, "file drop");
                    assert_eq!(s.book.doc.items[0].tool, Photo);
                    let pos = s.world(point(px(300.), px(310.)));
                    assert!(s.book.doc.items[0].bounds().center().sub(pos).length() < 1.);
                    let mut arrow = Item::new(Arrow, 0xe85f22, 4., pos.add(Pt(75., 0.)));
                    arrow.extend(pos.add(Pt(195., 0.)), false);
                    s.book.doc.items.push(Arc::new(arrow));
                    s.act(Cmd::Tool(Lasso), cx);
                });
            }
            5 => {
                let modifiers = Modifiers::default();
                win.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        button: MouseButton::Left,
                        position: point(px(220.), px(250.)),
                        modifiers,
                        click_count: 1,
                        first_mouse: false,
                    }),
                    cx,
                );
                for (x, y) in [(535., 245.), (540., 380.), (215., 380.), (220., 250.)] {
                    win.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(x), px(y)),
                            pressed_button: Some(MouseButton::Left),
                            modifiers,
                        }),
                        cx,
                    );
                }
            }
            6 => {
                capture(win, "lasso.png");
                win.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        button: MouseButton::Left,
                        position: point(px(220.), px(250.)),
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    }),
                    cx,
                );
                view.update(cx, |s, _| assert_eq!(s.selected.len(), 2, "lasso"));
                win.dispatch_keystroke(
                    Keystroke::parse_with_os("secondary-d", cx.platform_info().os).unwrap(),
                    cx,
                );
                view.update(cx, |s, _| {
                    assert_eq!(s.book.doc.items.len(), 4, "duplicate")
                });
            }
            7 => {
                capture(win, "selection.png");
                view.update(cx, |s, cx| {
                    s.act(Cmd::Undo, cx);
                    assert_eq!(s.book.doc.items.len(), 2);
                    let items = s.book.doc.items.clone();
                    let png = gpui::Image::from_bytes(
                        gpui::ImageFormat::Png,
                        paint::clipboard_png(&items).unwrap(),
                    );
                    s.copied = Some((png.id(), items));
                    s.act(Cmd::AddTab, cx);
                    s.accept_clip(ClipboardItem::new_image(&png), cx).unwrap();
                    assert_eq!(s.selected.len(), 2);
                    assert_eq!(s.book.doc.items[1].tool, Arrow);
                    s.act(Cmd::CloseTab(2), cx);
                    s.act(Cmd::Reopen, cx);
                    assert_eq!(s.book.doc.items.len(), 2);
                    s.act(Cmd::Tab(1), cx);
                    s.act(Cmd::Tool(Pen), cx);
                    s.act(Cmd::Theme, cx);
                    s.act(Cmd::Mode, cx);
                    s.show_export = true;
                    s.begin_text(Pt(-350., -250.), None);
                    s.insert("İğde, çiçek ve gökyüzü");
                    s.update_view(cx);
                });
            }
            _ => {
                capture(win, "dark.png");
                view.update(cx, |s, _| s.flush());
                eprintln!("Drawt UI test OK");
                cx.quit();
                return;
            }
        }
        schedule(win, view, dir, step + 1);
    });
}
