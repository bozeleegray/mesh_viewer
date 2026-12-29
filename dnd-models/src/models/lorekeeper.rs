//! Lorekeeper (#1764), elf, Medium NPC, 25 mm base: he follows the last line of a scroll down with one finger. It is longer than
//! it was yesterday; the scroll has put out leaves. The owl on the shelf reads along, its head turned to get at the letters.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::city::{brows, sole};
use crate::kits::common::leaf;
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::{turf, TURF};
use crate::kits::temple_folk::strip;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;

fn body() -> Body {
    Body::new(at(-1.0, 2.0, TURF - 0.05), rot(0.0, 0.0, 4.0), rot(9.0, 0.0, 2.0), rot(27.0, 0.0, 6.0), 0.93)
}
/// The scroll: from the roll in his left hand down to his hem and over the ground.
fn page() -> Vec<V3> {
    spline(&[at(1.1, -3.0, 13.3), at(0.9, -2.85, 11.0), at(0.65, -2.1, 7.0), at(0.7, -1.75, 3.6), at(1.0, -2.6, 1.35), at(1.5, -4.8, 0.85), at(2.2, -7.6, 0.85)], 5)
}
/// Half the width of the scroll.
const WIDE: f64 = 1.75;
fn across() -> V3 {
    v(1.0, 0.16, 0.0).unit()
}

/// Frame of the shelf that the roots have grown into: -y looks at him.
fn shelf_frame() -> Local {
    Local(at(7.1, 3.3, TURF), rot(0.0, 0.0, -38.0), 1.0)
}
/// Height of the top of each board over the ground.
const BOARDS: [f64; 3] = [1.0, 5.1, 9.2];

fn shelf(cfg: &Cfg) -> Vec<Op> {
    let l = shelf_frame();
    let mut o = Vec::new();
    for (s, seed) in [(-1.0, 1764), (1.0, 1765)] {
        let p = [l.p(s * 3.1, 0.6, -1.0), l.p(s * 2.7, 0.5, 3.0), l.p(s * 2.95, 0.6, 6.6), l.p(s * 2.55, 0.5, 9.3)];
        o.push(root(cfg, &p, &[1.15, 0.75, 0.7, 0.62], seed));
        let p = [l.p(s * 2.8, 0.4, 0.9), l.p(s * 3.0, -1.6, 0.5), l.p(s * 2.3, -3.2, -0.6)];
        o.push(root(cfg, &p, &[0.85, 0.65, 0.5], seed + 2));
        // a curl at the top
        o.push(add(curve(&[l.p(s * 2.55, 0.5, 9.2), l.p(s * 2.9, 0.4, 10.4), l.p(s * 2.3, 0.3, 11.1), l.p(s * 1.85, 0.3, 10.5)], &[0.62, 0.5, 0.42, cfg.pick(0.32, 0.46)]), 0.12));
    }
    for z in BOARDS {
        o.push(add(l.cuboid([0.0, 0.0, z - 0.35], [2.85, 1.35, 0.35], 0.2), 0.12));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[-2.4, -1.37, z - 0.3], [0.0, -1.37, z - 0.42], [2.4, -1.37, z - 0.32]], &[0.09]), 0.04)); // grain
        }
    }
    // the back is closed by thin roots
    for (x, lean) in cfg.choose(vec![(-1.7, 0.5), (-0.5, -0.4), (0.7, 0.5), (1.8, -0.4)], vec![(-1.2, 0.4), (1.0, -0.4)]) {
        o.push(add(curve(&[l.p(x, 1.1, 0.3), l.p(x + lean, 1.2, 4.6), l.p(x, 1.1, 9.0)], &[cfg.pick(0.42, 0.55)]), 0.1));
    }
    // books upright, spines to the front; one leans
    let up = M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)]);
    let mut stand = |x: f64, z: f64, tall: f64, thick: f64, lean: f64| {
        let k = Local(l.p(x, -0.15, z + tall - 0.08), l.r * rot(0.0, lean, 0.0) * up, 1.0);
        o.extend(book(cfg, &k, [1.05, tall, thick]));
    };
    stand(-1.75, BOARDS[0], 1.55, 0.5, 0.0);
    stand(-0.75, BOARDS[0], 1.4, 0.48, 0.0);
    stand(0.3, BOARDS[0], 1.6, 0.55, 0.0);
    stand(1.5, BOARDS[0], 1.45, 0.45, -14.0);
    stand(-1.6, BOARDS[1], 1.5, 0.6, 0.0);
    stand(1.75, BOARDS[1], 1.45, 0.5, 0.0);
    stand(0.75, BOARDS[1], 1.6, 0.48, 0.0);
    // rolled scrolls between them
    for (x, z) in [(-0.45, 0.4), (-0.4, 1.15)] {
        o.push(add(Disc(l.p(x, -1.2, BOARDS[1] + z), l.p(x, 0.9, BOARDS[1] + z), 0.42, 0.08), 0.05));
        o.push(sub(Sphere(l.p(x, -1.25, BOARDS[1] + z), 0.2), 0.03));
    }
    // the owl looks down at the page
    o.extend(owl(cfg, &Local(l.p(-0.1, -0.35, BOARDS[2] + 0.02), l.r * rot(6.0, 0.0, -14.0), 1.05), 52.0));
    o
}

fn floor(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1764, &[(-9.4, 2.2), (6.6, -6.6), (-3.0, 9.0)]);
    // a pile of books, the top one open face down
    let c = at(-6.6, -4.6, TURF - 0.05);
    let mut z = 0.0;
    for (i, (e, turn)) in [([2.1, 1.6, 0.6], 20.0), ([1.9, 1.45, 0.5], -8.0), ([1.75, 1.35, 0.55], 34.0)].into_iter().enumerate() {
        z += e[2];
        o.extend(book(cfg, &Local(c + UP * z + v(0.1 * i as f64, 0.0, 0.0), rot(0.0, 0.0, turn), 1.0), e));
        z += e[2] - 0.06;
    }
    let l = Local(c + UP * z, rot(0.0, 0.0, 5.0), 1.0);
    let t = cfg.pick(0.32, 0.45);
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid_r([s * 0.75, 0.0, 0.42], [0.95, 1.25, t], 0.12, rot(0.0, s * 24.0, 0.0)), 0.06));
        o.push(add(l.cuboid_r([s * 0.7, 0.0, 0.2], [0.8, 1.1, 0.3], 0.1, rot(0.0, s * 24.0, 0.0)), 0.04));
    }
    o.push(add(l.cone([0.0, -1.2, 0.8], [0.0, 1.2, 0.8], cfg.pick(0.34, 0.45), cfg.pick(0.34, 0.45)), 0.06));
    o.push(root(cfg, &[at(-10.4, -1.4, -0.4), at(-8.9, 1.4, 0.8), at(-8.4, 4.6, 0.9), at(-5.6, 8.2, -0.4)], &[0.8, 0.95, 0.95, 0.7], 1770));
    o.extend(litter(cfg, &[(-3.4, -8.2, 80.0), (5.0, -8.6, 10.0), (-1.4, -5.6, 200.0), (4.6, -2.4, 320.0), (2.6, 7.4, 60.0)], 0.9));
    o
}

/// The scroll with its writing and its leaves.
fn scroll(cfg: &Cfg) -> Vec<Op> {
    let p = page();
    let x = across();
    let n = p.len();
    let t = cfg.pick(0.3, 0.46);
    let mut o = strip(&p, x, WIDE, t);
    // the roll still in his hand, and the rolled end on the ground
    let rod_end = cfg.r_haft(0.45);
    for (c, r) in [(p[0] + UP * 0.35, 0.62), (p[n - 1] + v(0.1, -0.35, 0.25), 0.72)] {
        o.push(add(Disc(c - x * WIDE, c + x * WIDE, r, 0.1), 0.08));
        o.push(add(rod(c - x * (WIDE + 0.75), c + x * (WIDE + 0.75), rod_end), 0.04));
        for s in [-1.0, 1.0] {
            o.push(add(Sphere(c + x * (s * (WIDE + 0.85)), rod_end + 0.13), 0.05));
        }
    }
    // writing on the part that lies on the ground, seen from above
    for i in n - 11..n - 2 {
        let d = (p[i + 1] - p[i]).unit();
        let up = x.cross(d) * if x.cross(d)[2] < 0.0 { -1.0 } else { 1.0 };
        let q = p[i] + up * (t + 0.02);
        for (a, b) in if i % 2 == 0 { [(-1.3, -0.2), (0.1, 1.25)] } else { [(-1.25, 0.35), (0.65, 1.3)] } {
            o.push(sub(rod(q + x * a, q + x * b, cfg.pick(0.1, 0.17)), 0.03));
        }
    }
    // shoots from both edges, thicker toward the end
    for (i, s, k) in cfg.choose(
        vec![(4, -1.0, 0.7), (8, 1.0, 0.75), (12, -1.0, 0.85), (15, 1.0, 0.9), (19, -1.0, 1.0), (22, 1.0, 1.0), (25, -1.0, 1.05), (28, 1.0, 1.1)],
        vec![(8, 1.0, 0.95), (14, -1.0, 1.0), (21, 1.0, 1.15), (26, -1.0, 1.2)],
    ) {
        let i = usize::min(i, n - 2);
        let a = p[i] + x * (s * (WIDE - 0.1));
        let low = i > 21;
        let e = a + x * (s * 1.0) + if low { UP * 0.7 } else { v(0.0, -0.5, 0.75) };
        o.push(add(curve(&[a - x * (0.3 * s), mix(a, e, 0.5) + UP * 0.05, e], &[cfg.pick(0.32, 0.45), cfg.pick(0.28, 0.42)]), 0.08));
        let n = if low { v(0.0, -0.3, 1.0) } else { v(0.0, -1.0, 0.25) };
        o.extend(leaf(cfg, e - x * (0.2 * s), n, x * s + UP * 0.3, k));
        if !cfg.fdm {
            o.extend(leaf(cfg, mix(a, e, 0.55), n, x * (0.3 * s) + UP * if low { 0.2 } else { 1.0 } + v(0.0, if low { -1.0 } else { 0.0 }, 0.0), 0.7 * k));
        }
    }
    o
}

fn robe() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.15 * ((9.0 - z) / 7.0).clamp(0.0, 1.0) * (8.0 * a).cos()
    }
    let rows = vec![[0.3, 3.1, 2.95, 0.0, 0.0], [4.0, 2.75, 2.55, 0.0, 0.1], [8.0, 2.4, 2.05, 0.0, 0.1], [10.3, 2.15, 1.7, 0.0, 0.05]];
    Gown { rows, folds, frame: body().stand }
}

/// The outer robe, open in front; it hangs from the shoulders of his bent back.
fn over() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.2 * ((13.0 - z) / 9.0).clamp(0.0, 1.0) * (6.0 * a + 0.3).cos()
    }
    // the hem hangs straight down although the back leans: the rows shift forward toward the ground
    let rows = vec![
        [2.0, 3.55, 3.2, 0.0, -0.75],
        [6.0, 3.2, 2.8, 0.0, -0.2],
        [10.0, 2.85, 2.35, 0.0, 0.25],
        [13.4, 2.85, 2.2, 0.0, 0.2],
        [15.2, 2.75, 1.85, 0.0, 0.25],
        [16.4, 1.9, 1.5, 0.0, 0.3],
        [17.2, 1.35, 1.3, 0.0, 0.25],
    ];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let (k, g) = (robe(), b.jerkin(0.92, 0.0));
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.extend(shoe(b.stand.p(1.2 * s, -1.4, sole(0.9)), b.stand.dir(0.25 * s, -1.0, 0.0), 0.9));
    }
    let mut late = Vec::new();
    for z in cfg.choose(vec![0.75, 1.5], vec![0.8]) {
        late.push(add(k.band(-180.0, 180.0, z, 0.0, cfg.pick(0.3, 0.45)), 0.05));
    }
    for z in [9.4, 10.0] {
        late.push(add(g.band(-180.0, 180.0, z, 0.08, cfg.pick(0.34, 0.45)), 0.06));
    }
    // lens in a ring on a cord
    let c = g.on(12.0, 12.3, 0.55).0;
    let n = g.on(12.0, 12.3, 0.0).1;
    late.push(add(hoop(c, n, 0.88, cfg.pick(0.3, 0.42)), 0.05));
    late.push(add(Disc(c - n * 0.5, c + n * 0.1, 0.85, 0.08), 0.06));
    late.push(add(curve(&[g.on(-48.0, 16.1, 0.1).0, g.on(-20.0, 14.6, 0.25).0, c + UP * 0.95, g.on(32.0, 14.6, 0.25).0, g.on(52.0, 16.1, 0.1).0], &[cfg.pick(0.25, 0.42)]), 0.06));
    o.push(add(k, 0.1));
    o.push(add(g, 0.12));
    o.push(b.neck(0.85));
    o.extend(cloak(cfg, over, &[(2.0, 46.0), (10.0, 44.0), (14.0, 40.0), (16.2, 34.0), (17.2, 28.0)]));
    let m = over();
    // border of leaves on the outer robe
    for s in [-1.0, 1.0] {
        for z in cfg.choose(vec![3.0, 4.6, 6.2, 7.8], vec![3.4, 6.6]) {
            let (p, n) = m.on(s * 62.0, z, 0.02);
            o.extend(leaf(cfg, p, n, UP + UP.cross(n) * (0.5 * s), 0.72));
        }
    }
    late.push(add(m.band(48.0, 312.0, 2.35, 0.0, cfg.pick(0.32, 0.46)), 0.06));
    // satchel at his right hip, a book looking out
    let (p, n) = m.on(-84.0, 8.2, 0.7);
    let s = Local(p, M3([UP.cross(n), n, UP]), 1.0);
    late.push(add(s.cuboid([0.0, 0.0, -0.9], [1.75, 0.85, 1.55], 0.35), 0.08));
    late.push(add(s.cuboid([0.0, 0.25, -0.2], [1.85, 0.8, 0.95], 0.35), 0.03));
    late.push(add(s.sphere([0.0, 1.05, -1.0], cfg.pick(0.32, 0.45)), 0.04));
    late.push(add(s.cuboid_r([0.55, -0.15, 1.0], [0.95, 0.42, 1.1], 0.1, rot(0.0, 12.0, 0.0)), 0.04));
    let strap = [s.p(-1.6, 0.0, 0.3), m.on(-60.0, 11.6, 0.15).0, m.on(-20.0, 14.2, 0.35).0, m.on(36.0, 16.2, 0.25).0, m.on(150.0, 15.0, 0.15).0, m.on(-130.0, 11.0, 0.15).0, s.p(1.6, 0.0, 0.3)];
    late.push(add(curve(&strap, &[cfg.pick(0.34, 0.46)]), 0.08));
    o.extend(late);
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let l = b.head;
    let mut o = face(cfg, &l, Mouth::Shut, (0.05, -0.17), (0.75, 0.29), 1.0);
    o.extend(wrinkles(cfg, &l));
    o.extend(brows(cfg, &l, [(0.62, 0.95), (0.62, 0.9)], 0.24));
    o.extend(pointed_ears(cfg, &l, [1.75, 1.0, 1.0]));
    // thin hair from a high forehead, down his back to the knees
    let m = over();
    o.push(add(l.ell([0.0, 0.45, 0.6], [1.9, 1.9, 1.98]), 0.1));
    let end = l.local(m.on(180.0, 5.2, 0.3).0);
    let mid = l.local(m.on(180.0, 12.0, 0.45).0);
    o.extend(fall(cfg, &l, [mid[0], mid[1], mid[2]], [end[0], end[1], end[2]], 1.45));
    let (t, u) = (l.local(m.on(172.0, 7.2, 0.7).0), l.local(m.on(180.0, 7.6, 0.75).0));
    o.push(add(curve(&[l.p(t[0] + 1.5, t[1] - 0.35, t[2]), l.p(u[0], u[1] + 0.1, u[2]), l.p(t[0] - 1.9, t[1] - 0.35, t[2])], &[cfg.pick(0.34, 0.48)]), 0.08)); // ribbon round it
    for s in [-1.0, 1.0] {
        // a long lock before each shoulder
        let q = [m.on(s * 38.0, 14.8, 0.4).0, m.on(s * 36.0, 11.8, 0.4).0].map(|p| l.local(p));
        o.extend(lock(cfg, &l, &[[s * 1.35, -0.75, 1.5], [s * 1.95, -0.55, 0.0], [q[0][0], q[0][1], q[0][2]], [q[1][0], q[1][1], q[1][2]]], [1.0, 0.0, 0.0], 0.32, 2, (0.4, 0.29), 0.1));
        // beard, thin and in two points
        o.extend(lock(cfg, &l, &[[s * 0.3, -1.85, -1.8], [s * 0.42, -2.0, -2.8], [s * 0.3, -1.75, -4.0]], [1.0, 0.0, 0.0], 0.28, 2, (0.36, 0.28), 0.1));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let robe: Sleeve = |c, j| wide_sleeve_on(c, j, 0.58, j[2] + (j[2] - j[1]).unit() * 0.4, 1.7, c.pick(0.55, 0.75));
    let x = across();
    let p = page();
    // left hand on the end of the roll
    let c = p[0] + UP * 0.35 + x * (WIDE - 0.5);
    let sh = b.shoulder(1.0);
    let hold = Hold { c, axis: x, rh: 0.66, out: sh - c, thumb: -1.0 };
    let mut o = holding(cfg, sh, hold, b.trunk.dir(0.9, 0.3, -1.0), robe).0;
    // right forefinger on the line, on the side he reads
    let q = p[4] - x * 0.35;
    let fwd = (v(0.75, -0.75, -0.1)).unit();
    let palm = q - fwd * 2.25 + v(-0.1, 0.35, 0.15);
    o.extend(open_arm(cfg, -1.0, b.shoulder(-1.0), palm, fwd, v(0.25, -0.1, -1.0), b.trunk.dir(-1.0, 0.4, -0.6), [(3.0, 1.1), (52.0, 1.0), (58.0, 1.0), (62.0, 0.95)], 0.7, robe).0);
    o.push(add(Ellipsoid(q + v(0.0, 0.1, 0.0), v(0.35, 0.35, 0.35), M3::ID), 0.05)); // fingertip on the page
    o.push(add(Cone(palm + fwd * 1.9, q, cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = floor(cfg);
    ops.extend(shelf(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(scroll(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.05, 2.5)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
