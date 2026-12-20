use super::{Arc, Doc, INK, Item, PathBuf, Picture, Pt, Tool, Tool::*, paint};
use crate::model::{Area, advance, font};

fn stroke(tool: Tool, a: Pt, b: Pt) -> Item {
    let mut i = Item::new(tool, 0xe43120, 6., a);
    i.extend(b, false);
    i
}
fn tile() -> paint::Raster {
    paint::Raster::new(Area(Pt(0., 0.), Pt(120., 120.)), 1., false)
}
fn temp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("drawt-test-{}-{name}", std::process::id()))
}
#[test]
fn starts_infinite_and_zooms_about_pointer() {
    let mut d = Doc::default();
    assert!(d.infinite);
    assert!(d.items.is_empty());
    let anchor = Pt(-85., 150.);
    let offset = anchor.sub(d.center).mul(d.zoom);
    d.zoom_at(2.5, anchor);
    assert_eq!(offset, anchor.sub(d.center).mul(d.zoom));
    d.zoom_at(0., anchor);
    assert!(d.zoom > 0.);
}
#[test]
fn all_drawing_tools_make_marks_and_eraser_clears() {
    for tool in [Pen, Brush, Marker, Line, Arrow, Rect, Oval] {
        let mut r = tile();
        r.draw(&stroke(tool, Pt(10., 10.), Pt(88., 78.)));
        assert!(
            r.pm.pixels().iter().filter(|p| p.alpha() != 0).count() > 60,
            "{tool:?}"
        );
    }
    let mut r = tile();
    r.draw(&stroke(Marker, Pt(2., 50.), Pt(95., 50.)));
    assert_eq!(r.pm.pixel(45, 50).unwrap().alpha(), 105);
    r.draw(&stroke(Eraser, Pt(45., 15.), Pt(45., 80.)));
    assert_eq!(r.pm.pixel(45, 50).unwrap().alpha(), 0);
    assert_eq!(r.pm.pixel(60, 50).unwrap().alpha(), 105);
}
#[test]
fn square_and_circle_constraints() {
    for tool in [Rect, Oval] {
        let mut it = Item::new(tool, INK, 1., Pt(20., 40.));
        it.extend(Pt(-20., 58.), true);
        let size = it.bounds().size();
        assert_eq!(size.0, size.1);
        assert!(it.hit(Pt(2., 55.), 1.));
    }
}
#[test]
fn turkish_glyphs_and_multiline_caret() {
    let mut it = Item::new(Text, INK, 17., Pt(5., 5.));
    it.text = "İğüşöç\nÇizim".into();
    let f = font();
    for c in "İğüşöçĞÜŞÖÇı".chars() {
        assert_ne!(advance(&f, c, 18.).0.0, 0)
    }
    let prefix = "İğüşöç\nÇi";
    let p = it.pts[0].add(paint::caret_offset(prefix, it.width));
    assert_eq!(paint::index_at(&it, p), prefix.len());
    let mut r = tile();
    r.draw(&it);
    assert!(r.pm.pixels().iter().filter(|p| p.alpha() > 0).count() > 150)
}
#[test]
fn picture_and_editable_text_survive_atomic_save() {
    let p = temp("restore.json");
    let mut doc = Doc {
        dark: true,
        zoom: 1.25,
        center: Pt(6., 42.),
        ..Doc::default()
    };
    let mut r = tile();
    r.draw(&stroke(Pen, Pt(5., 20.), Pt(97., 20.)));
    let bytes = r.pm.encode_png().unwrap();
    let mut image = stroke(Photo, Pt(0., 0.), Pt(120., 120.));
    image.picture = Some(Arc::new(Picture::decode(&bytes).unwrap()));
    let mut text = Item::new(Text, INK, 20., Pt(1., 40.));
    text.text = "İlk".into();
    doc.items = vec![Arc::new(image), Arc::new(text)];
    doc.save(&p).unwrap();
    Arc::make_mut(&mut doc.items[1]).text.push_str(" not");
    doc.save(&p).unwrap();
    let d = Doc::load(&p).unwrap();
    assert_eq!(d.center, doc.center);
    assert!(d.dark);
    assert_eq!(d.zoom, 1.25);
    assert_eq!(d.items[1].text, "İlk not");
    let mut out = tile();
    out.draw(&d.items[0]);
    assert_eq!(out.pm.pixel(10, 20), r.pm.pixel(10, 20));
    std::fs::remove_file(p).unwrap();
}
#[test]
fn png_and_jpeg_export_the_whole_document() {
    let mut doc = Doc {
        dark: true,
        zoom: 4.,
        center: Pt(1000., 400.),
        ..Doc::default()
    };
    doc.items
        .push(Arc::new(stroke(Line, Pt(-400., -120.), Pt(400., -120.))));
    for jpg in [false, true] {
        let path = temp(if jpg { "export.jpg" } else { "export.png" });
        let (w, h) = paint::export(&doc, &path, jpg).unwrap();
        assert!(w >= 864 && h >= 64);
        let img = image::open(&path).unwrap().into_rgb8();
        assert_eq!(img.dimensions(), (w, h));
        assert!(img.get_pixel(w / 2, h / 2).0[1] < 130);
        assert!(img.get_pixel(1, 1).0.iter().all(|v| *v > 245));
        std::fs::remove_file(path).unwrap();
    }
    doc.infinite = false;
    let path = temp("sheet.png");
    assert_eq!(paint::export(&doc, &path, false).unwrap(), (1600, 1000));
    std::fs::remove_file(path).unwrap();
}
#[test]
fn corrupt_data_is_rejected_without_rewriting() {
    let path = temp("corrupt.json");
    std::fs::write(&path, "{").unwrap();
    assert!(Doc::load(&path).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn empty_text_draft_does_not_reappear() {
    let path = temp("empty-draft.json");
    let mut d = Doc::default();
    d.items
        .push(Arc::new(Item::new(Text, INK, 28., Pt(42., 0.))));
    d.save(&path).unwrap();
    assert!(Doc::load(&path).unwrap().items.is_empty());
    std::fs::remove_file(path).unwrap();
}

use crate::{
    book::Book,
    model::Paper,
    picker::{Hsv, Picker},
    selection,
};

#[test]
fn migrates_old_file_and_restores_tab_state() {
    let dir = temp("migration");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("oturum.json");
    let old = dir.join("tuval.json");
    let json = r#"{"items":[],"infinite":true,"dark":true,"center":[1.0,3.0],"zoom":1.5}"#;
    std::fs::write(&old, json).unwrap();
    let mut book = Book::read(&path).unwrap();
    assert_eq!(book.doc.paper, Paper::Dots);
    book.name = "Şema".to_owned();
    book.doc.paper = Paper::Ruled;
    book.add();
    book.doc.paper = Paper::Grid;
    assert!(book.doc.dark);
    book.doc
        .items
        .push(Arc::new(stroke(Arrow, Pt(0., 0.), Pt(20., 30.))));
    book.add();
    book.close(1);
    book.save(&path).unwrap();
    let mut next = Book::read(&path).unwrap();
    assert_eq!(next.active, 1);
    assert_eq!(next.tabs.len(), 2);
    next.switch(0);
    assert_eq!(next.name, "Şema");
    assert_eq!(next.doc.zoom, 1.5);
    assert_eq!(next.doc.paper, Paper::Ruled);
    next.reopen();
    assert_eq!(next.doc.items[0].tool, Arrow);
    assert_eq!(next.doc.paper, Paper::Grid);
    assert_eq!(std::fs::read_to_string(&old).unwrap(), json);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(old).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn undo_never_crosses_tabs_or_mutates_copies() {
    let mut book = Book::new(Doc::default());
    book.undo.push(vec![]);
    book.doc
        .items
        .push(Arc::new(stroke(Line, Pt(4., 2.), Pt(14., 10.))));
    let selected = selection::pick(&book.doc.items, &[0]);
    book.add();
    book.doc.items = selection::translated(&selected, Pt(8., 11.));
    book.undo_redo(false);
    assert_eq!(book.doc.items[0].pts[0], Pt(12., 13.));
    book.switch(0);
    book.undo_redo(false);
    assert!(book.doc.items.is_empty());
    book.undo_redo(true);
    assert_eq!(book.doc.items[0].pts[0], Pt(4., 2.));
}

#[test]
fn lasso_detects_crossings_skips_eraser_and_excludes_concave_gap() {
    let items = vec![
        Arc::new(stroke(Pen, Pt(8., 12.), Pt(10., 15.))),
        Arc::new(stroke(Line, Pt(-5., 20.), Pt(108., 20.))),
        Arc::new(stroke(Eraser, Pt(4., 12.), Pt(6., 16.))),
        Arc::new(stroke(Pen, Pt(65., 65.), Pt(85., 90.))),
    ];
    let poly = [
        Pt(0., 0.),
        Pt(100., 0.),
        Pt(100., 40.),
        Pt(40., 40.),
        Pt(40., 100.),
        Pt(0., 100.),
    ];
    let selected = selection::lasso(&items, &poly);
    assert_eq!(selected, vec![0, 1]);
    let mut remaining = items.clone();
    selection::delete(&mut remaining, &selected);
    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0].tool, Eraser);
    let png = paint::clipboard_png(&selection::pick(&items, &selected)).unwrap();
    assert!(tiny_skia::Pixmap::decode_png(&png).is_ok());
}

#[test]
fn color_entry_round_trips_and_checks_values() {
    for c in [
        0, 0xffffff, 0xff007f, 0x010203, 0x808080, 0x8034fd, 0x00ff00, 0x123456,
    ] {
        assert_eq!(Hsv::from_rgb(c).rgb(), c)
    }
    let mut p = Picker::new(0);
    p.start(0);
    p.type_in("#aBAc12");
    assert!(p.commit());
    assert_eq!(p.hsv.rgb(), 0xabac12);
    p.start(2);
    p.type_in("255");
    assert!(p.commit());
    assert_eq!(p.hsv.rgb(), 0xabff12);
    p.start(1);
    p.type_in("256");
    assert!(!p.commit());
    assert_eq!(p.hsv.rgb(), 0xabff12);
}

#[test]
fn sampler_uses_artwork_not_selection_or_paper() {
    let mut d = Doc {
        dark: true,
        paper: Paper::Grid,
        ..Default::default()
    };
    d.items
        .push(Arc::new(stroke(Brush, Pt(4., 21.), Pt(58., 21.))));
    assert_eq!(paint::sample(&d, Pt(20., 21.)), 0xe43120);
    d.items
        .push(Arc::new(stroke(Eraser, Pt(20., 5.), Pt(20., 45.))));
    assert_eq!(paint::sample(&d, Pt(20., 21.)), 0xffffff);
}

#[test]
fn background_is_optional_in_exports() {
    let path = temp("patterns.png");
    let mut d = Doc::default();
    d.items
        .push(Arc::new(stroke(Line, Pt(0., 0.), Pt(20., 0.))));
    let mut counts = vec![];
    for paper in [Paper::Plain, Paper::Dots, Paper::Ruled, Paper::Grid] {
        d.paper = paper;
        d.print_paper = true;
        paint::export(&d, &path, false).unwrap();
        let image = image::open(&path).unwrap().into_rgb8();
        counts.push(image.pixels().filter(|p| p.0[1] != 255).count());
    }
    assert!(counts.windows(2).all(|c| c[0] < c[1]), "{counts:?}");
    d.print_paper = false;
    paint::export(&d, &path, false).unwrap();
    assert_eq!(
        image::open(&path)
            .unwrap()
            .into_rgb8()
            .pixels()
            .filter(|p| p.0[1] != 255)
            .count(),
        counts[0]
    );
    std::fs::remove_file(path).unwrap();
}
