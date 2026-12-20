use crate::model::{Area, Item, Pt, Scene, Tool::*};
use std::sync::Arc;

pub fn group_bounds(items: &Scene, indices: &[usize]) -> Option<Area> {
    indices
        .iter()
        .map(|&i| items[i].bounds())
        .reduce(Area::union)
}
pub fn translated(items: &Scene, delta: Pt) -> Scene {
    items
        .iter()
        .map(|it| {
            let mut result = (**it).clone();
            for p in &mut result.pts {
                *p = p.add(delta)
            }
            Arc::new(result)
        })
        .collect()
}
pub fn pick(items: &Scene, indices: &[usize]) -> Scene {
    items
        .iter()
        .enumerate()
        .filter(|(i, _)| indices.contains(i))
        .map(|(_, it)| it.clone())
        .collect()
}
pub fn delete(items: &mut Scene, indices: &[usize]) {
    let mut n = 0;
    items.retain(|_| {
        let keep = !indices.contains(&n);
        n += 1;
        keep
    })
}
fn cross(a: Pt, b: Pt) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn intersects(a: Pt, b: Pt, c: Pt, d: Pt) -> bool {
    let u = b.sub(a);
    let v = d.sub(c);
    let den = cross(u, v);
    if den.abs() < 1e-7 {
        return false;
    }
    let t = cross(c.sub(a), v) / den;
    let s = cross(c.sub(a), u) / den;
    (0.0..=1.).contains(&t) && (0.0..=1.).contains(&s)
}
fn closed(points: &[Pt]) -> impl Iterator<Item = (Pt, Pt)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}
fn inside(poly: &[Pt], p: Pt) -> bool {
    closed(poly).fold(false, |inside, (a, b)| {
        inside ^ ((a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0)
    })
}
fn touches(it: &Item, poly: &[Pt], bounds: Area) -> bool {
    if it.tool == Eraser {
        return false;
    }
    let b = it.bounds();
    if bounds.1.0 < b.0.0 || bounds.1.1 < b.0.1 || bounds.0.0 > b.1.0 || bounds.0.1 > b.1.1 {
        return false;
    }
    let outline: Vec<Pt>;
    let pts = match it.tool {
        Text | Photo | Rect => {
            outline = vec![b.0, Pt(b.1.0, b.0.1), b.1, Pt(b.0.0, b.1.1), b.0];
            &outline
        }
        Oval => {
            outline = (0..=48)
                .map(|i| {
                    let angle = std::f32::consts::TAU * i as f32 / 48.;
                    b.center()
                        .add(Pt(b.size().0 * angle.cos(), b.size().1 * angle.sin()).mul(0.5))
                })
                .collect();
            &outline
        }
        _ => &it.pts,
    };
    inside(poly, pts[0])
        || pts
            .windows(2)
            .any(|p| closed(poly).any(|(a, b)| intersects(a, b, p[0], p[1])))
}
pub fn lasso(items: &Scene, poly: &[Pt]) -> Vec<usize> {
    if poly.len() < 3 {
        return vec![];
    }
    let b = poly
        .iter()
        .fold(Area(poly[0], poly[0]), |b, &p| b.union(Area(p, p)));
    items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| touches(it, poly, b).then_some(i))
        .collect()
}
