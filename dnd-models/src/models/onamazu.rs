//! Onamazu, Medium, 25 mm base: the earthquake catfish of Japanese folklore. It lies under the islands and shakes them
//! when it thrashes, unless the god of Kashima holds it down with the keystone (kaname-ishi). Here, after the
//! namazu-e prints of 1855, it has broken up through a town: the body curls round the base, the tail lashes over the
//! roofs, and the god Takemikazuchi stands on the keystone on its neck, sword planted.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::monster::num::{Cells, gradient, nearest, smoothstep};
use crate::kits::swept::{Place, Row, Sweep, tri, tube};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, FAR, Field, Func, Local, Op, Prim, Tube, add, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// The spine; see `Row`.
const SPINE: [Row; 10] = [
    (-0.7, -7.0, 3.5, 3.5, 2.0, v(0.0, 0.0, 1.0)),
    (-0.5, -4.6, 3.5, 3.7, 2.6, v(0.0, 0.0, 1.0)),
    (0.3, -1.4, 3.1, 3.2, 2.9, v(0.0, 0.0, 1.0)),
    (2.6, 2.4, 2.7, 2.7, 2.8, v(0.0, 0.0, 1.0)),
    (2.8, 6.1, 2.4, 2.2, 2.6, v(0.0, 0.0, 1.0)),
    (-1.0, 8.3, 2.3, 1.75, 2.3, v(0.0, 0.0, 1.0)),
    (-5.4, 6.9, 2.7, 1.35, 1.95, v(0.0, 0.0, 1.0)),
    (-8.0, 3.7, 4.6, 1.05, 1.6, v(0.25, 0.7, 1.0)),
    (-8.4, 1.6, 7.8, 0.85, 1.25, v(0.8, 0.8, 0.3)),
    (-7.5, 1.0, 10.6, 0.7, 1.0, v(1.0, 0.5, -0.2)),
];
/// Put the swept body, its relief and its fins into the field.
fn body_field(cfg: &Cfg, f: &mut Field, sw: &Sweep, seed: u64) {
    let kn = &sw.knot;
    let (n1, n2) = (Noise3::new(1.5, seed), Noise3::new(0.45, seed + 1));
    // signed bend, + where the u side is inside the curve
    let ds = gradient(&sw.s.iter().map(|&s| v(s, 0.0, 0.0)).collect::<Vec<_>>());
    let bends = gradient(&sw.t).iter().zip(&sw.u).zip(&ds).map(|((t, &u), ds)| t.dot(u) / ds[0]).collect::<Vec<_>>();
    let fins =
        [(1.0, kn[4] - 0.6, kn[9] - 0.2, cfg.pick(1.25, 1.0), 0.95), (-1.0, kn[6] + 1.2, kn[9] - 0.2, cfg.pick(1.3, 1.0), 0.95)];
    f.map(|p, old| {
        let Some(Place { s, u, v, w, a, b, mut d }) = sw.place(p, 5.6) else { return old };
        if d.abs() < 0.6 {
            let (un, vn) = (u / a, v / b);
            let th = un.atan2(vn);
            let on = smoothstep(kn[2] - 0.6, kn[2] + 1.0, s);
            let blotch = smoothstep(0.05, 0.2, n1.at(p)) * smoothstep(-0.6, 0.1, th.cos()); // raised, slimy blotches
            let mut rel = 0.13 * on * blotch + 0.03 * on * n2.at(p);
            let line = (-((th.abs() - 1.42) * a / 0.13).powi(2)).exp(); // lateral line, beaded with pores
            rel -= cfg.pick(0.15, 0.1) * on * line * (0.65 + 0.35 * (2.0 * PI * s / 0.62).cos());
            let bend = interp(s, &sw.s, &bends) * un.signum();
            let fold = ((bend - 0.05) / 0.12).clamp(0.0, 1.0) * (un.abs() * 1.6 - 0.5).clamp(0.0, 1.0);
            // folds inside the bends
            rel -= cfg.pick(0.26, 0.2) * on * fold * (-((tri(s / 1.05 + 0.1 * vn) - 1.0) / 0.28).powi(2)).exp();
            d -= rel;
        }
        for (sg, s0, s1, hmax, pitch) in fins {
            let t = ((s - s0) / (s1 - s0)).clamp(0.0, 1.0);
            let e: f64 = sg * v - 0.88 * b;
            let ray = tri((s - 0.7 * e.max(0.0)) / pitch);
            let hgt = hmax * (PI * t.powf(0.8)).sin().powf(0.55) * (cfg.pick(0.86, 0.97) + cfg.pick(0.14, 0.03) * ray);
            let tk = cfg.pick(0.33, 0.64)
                + 0.22 * (1.0 - e / 0.9).clamp(0.0, 1.0)
                + 0.11 * (-((1.0 - ray) * pitch / 2.0 / 0.15).powi(2)).exp();
            let fin = (u.abs() - tk).max((e - hgt) * 0.8).max((-sg * v).max(w.abs() - 0.3));
            d = smin(d, if t > 0.0 && t < 1.0 { fin } else { 9.0 }, 0.3);
        }
        old.min(d)
    });
}

/// A part evaluated in a wider window: the ellipsoids understate the distance along their flat sides, and a tight window
/// would leave steps in the blends.
struct Wide(Box<dyn Prim>);

impl Prim for Wide {
    fn bbox(&self) -> (V3, V3) {
        self.0.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        self.0.at(p)
    }
    fn pad(&self) -> f64 {
        1.2
    }
}

/// Soft-rayed fin with a rounded outline: apex c, opening along axis to +-spread (rad).
fn fan(cfg: &Cfg, c: V3, axis: V3, nrm: V3, ll: f64, spread: f64, rays: f64, cup: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let ax = axis.unit();
    let nn = nrm.perp(ax).unit();
    let sd = nn.cross(ax);
    let t = cfg.pick(0.34, 0.65);
    let fn_ = move |at: V3| {
        let [p, o, m] = [ax, sd, nn].map(|e| (at - c).dot(e));
        let r = (p * p + o * o).sqrt() + 1e-06;
        let phi = o.atan2(p);
        let x = (phi / spread).clamp(-1.2, 1.2);
        let tri = tri((x + 1.0) * (rays - 1.0) / 2.0);
        let out = ll * (1.0 - 0.2 * x.abs().powi(3)) * (cfg.pick(0.94, 1.0) + cfg.pick(0.06, 0.0) * (tri * PI / 2.0).sin());
        let dr = (1.0 - tri) * spread / (rays - 1.0) * r;
        let th = t + 0.45 * (1.0 - r / (0.5 * ll)).clamp(0.0, 1.0) + cfg.pick(0.15, 0.08) * (-(dr / 0.2).powi(2)).exp();
        let d = smin(-(r - out) * 0.85, -(phi.abs() - spread) * r.min(2.0) + 0.2, 0.5); // rounded corners
        ((m - cup * r * r / ll).abs() - th).max(-d) * 0.85
    };
    let e = ll + cup.abs() * ll * 0.3 + 0.6;
    Func(fn_, c - V3::splat(e), c + V3::splat(e))
}

/// Catfish head; local x left, y back along the skull, z up. The mouth gapes toward -y.
fn head_ops(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    // flat skull upper jaw dropped lower jaw
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.4, 0.45), v(3.8, 3.7, 1.75), M3::ID), 0.8),
        add(ll.ell(v(0.0, -1.9, 0.55), v(3.35, 2.0, 1.15), M3::ID), 0.5),
        add(ll.ell(v(0.0, -0.8, -2.15), v(3.35, 3.1, 0.95), rot(19.0, 0.0, 0.0)), 0.5),
    ];
    ops.push(sub(ll.ell(v(0.0, -3.0, -0.85), v(2.8, 3.5, 1.35), rot(9.0, 0.0, 0.0)), 0.15)); // maw
    ops.push(add(ll.ell(v(0.0, -1.4, -1.95), v(1.25, 2.0, 0.5), rot(18.0, 0.0, 0.0)), 0.2)); // tongue
    let ph = linspace(-1.45, 1.45, 25).collect::<Vec<_>>();
    let up = ph.iter().copied().map(|t| ll.p(v(3.1 * t.sin(), -0.9 - 2.75 * t.cos(), 0.1 + 0.5 * t.cos()))).collect::<Vec<_>>();
    let lo = ph.iter().copied().map(|t| ll.p(v(3.1 * t.sin(), -0.9 - 2.75 * t.cos(), -0.9 - 1.35 * t.cos()))).collect::<Vec<_>>();
    ops.push(add(Tube::new(&up, &ph.iter().copied().map(|tt| 0.36 + 0.16 * tt.cos()).collect::<Vec<_>>(), false), 0.14));
    ops.push(add(Tube::new(&lo, &ph.iter().copied().map(|tt| 0.38 + 0.16 * tt.cos()).collect::<Vec<_>>(), false), 0.14));
    let r = cfg.pick(0.38, 0.56);
    for t in linspace(-1.05, 1.05, (cfg.pick(8.0, 4.0)) as usize) {
        // bands of small, blunt teeth just inside the lips
        let (x, y) = (2.75 * t.sin(), -0.85 - 2.35 * t.cos());
        ops.push(add(
            Cone(ll.p(v(x, y, 0.2 + 0.35 * t.cos())), ll.p(v(x, y + 0.15, -0.42 + 0.35 * t.cos())), r * 1.3, r * 0.65),
            0.04,
        ));
        ops.push(add(
            Cone(ll.p(v(x, y, -1.05 - 1.15 * t.cos())), ll.p(v(x, y + 0.15, -0.5 - 1.05 * t.cos())), r * 1.25, r * 0.8),
            0.04,
        ));
    }
    for x in [-1.0, 1.0] {
        // corner eye mound brow over the eye pupil nostril
        ops.push(add(
            Tube::new(
                &[ll.p(v(x * 3.0, -1.1, 0.2)), ll.p(v(x * 3.35, -0.4, -0.35)), ll.p(v(x * 3.0, -1.0, -1.1))],
                &[0.4, 0.5, 0.4],
                false,
            ),
            0.25,
        ));
        ops.push(add(ll.ell(v(x * 2.35, -1.5, 1.45), v(0.72, 0.75, 0.5), M3::ID), 0.3));
        ops.push(add(ll.ell(v(x * 2.5, -1.5, 1.82), v(0.68, 0.66, 0.46), rot(0.0, x * 24.0, 0.0)), 0.12));
        ops.push(add(ll.sphere(v(x * 2.7, -1.86, 1.6), 0.56), 0.04));
        ops.push(sub(ll.sphere(v(x * 3.0, -2.36, 1.68), 0.23), 0.08));
        ops.push(sub(ll.sphere(v(x * 0.75, -3.1, 1.45), 0.2), 0.06));
        ops.push(add(
            tube(&[ll.p(v(x * 0.75, -2.95, 1.35)), ll.p(v(x * 0.8, -2.6, 1.6))], cfg.r_feature(0.3), cfg.r_feature(0.25), 3),
            0.1,
        ));
        ops.push(add(ll.ell(v(x * 2.75, 1.2, 0.0), v(1.2, 1.75, 1.6), M3::ID), 0.4)); // gill cover
    }
    for x in [-1.0, 1.0] {
        // long, shallow furrows either side of the skull's midline
        ops.push(sub(
            tube(&[ll.p(v(x * 0.55, -1.5, 2.12)), ll.p(v(x * 0.75, 0.2, 2.32)), ll.p(v(x * 0.6, 2.2, 2.2))], 0.1, 0.1, 6),
            0.25,
        ));
    }
    let (a, b) = (cfg.pick(0.5, 0.66), cfg.pick(0.31, 0.56));
    for (x, ww) in [
        (-1.0, vec![v(-2.6, -2.7, 0.55), v(-4.3, -3.6, 1.6), v(-5.9, -2.9, 2.9), v(-6.9, -1.2, 2.5), v(-6.6, 0.0, 1.2)]),
        (1.0, vec![v(2.6, -2.7, 0.55), v(4.5, -3.7, 1.9), v(6.1, -3.2, 3.9), v(6.6, -1.8, 5.6), v(5.5, -0.9, 6.3)]),
    ] {
        // whisker barbels
        ops.push(add(tube(&ww.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(), a, b, 8), 0.2));
        let cc = vec![v(x * 1.3, -2.8, -2.6), v(x * 1.7, -3.5, -2.9), v(x * 2.5, -3.7, -3.2), v(x * 3.2, -3.1, -3.4)];
        // chin barbels
        ops.push(add(
            tube(&cc.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(), cfg.pick(0.4, 0.56), cfg.pick(0.31, 0.5), 6),
            0.15,
        ));
    }
    ops
}

/// The keystone: a worn boulder with a twisted shimenawa and paper shide. c = its foot; returns ops, top.
fn stone_ops(cfg: &Cfg, c: V3, seed: u64) -> (Vec<Op>, V3) {
    let cfg = *cfg;
    let (n1, n2) = (Noise3::new(1.7, seed), Noise3::new(0.5, seed + 1));
    let (rx, ry, h) = (2.45, 2.3, 4.5);
    let ell = Ellipsoid(c + v(0.0, 0.0, h * 0.42), v(rx, ry, h * 0.62), M3::ID);
    let (lo, hi) = ell.bbox();
    let rock = Arc::new(move |p: V3| {
        let d = ell.at(p).max(p[2] - (c[2] + h - 0.15 + 0.1 * n1.at(p)));
        d + 0.2 * n1.at(p) + 0.05 * n2.at(p)
    });
    let mut ops = vec![add(
        Func(
            {
                let rock = rock.clone();
                move |p: V3| rock(p)
            },
            lo - V3::splat(0.3),
            hi + V3::splat(0.3),
        ),
        0.12,
    )];
    let (zr, r0, tw) = (c[2] + 2.85, cfg.pick(0.42, 0.55), 15);
    let rope = move |p: V3| {
        // three strands laid round a ring
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let ph = y.atan2(x);
        let rad = ((x / (rx + 0.12)).powi(2) + (y / (ry + 0.12)).powi(2)).sqrt() * (rx + ry + 0.24) / 2.0;
        let (m, z) = (rad - (rx + ry + 0.24) / 2.0, p[2] - zr);
        let ps = z.atan2(m);
        ((m * m + z * z).sqrt()
            - r0 * (cfg.pick(0.86, 0.94) + cfg.pick(0.24, 0.14) * (1.5 * ps + tw as f64 * ph / 2.0).cos().abs()))
            * 0.8
    };
    let e = v(rx + 1.0, ry + 1.0, 0.8);
    ops.push(add(Func(rope, v(c[0], c[1], zr) - e, v(c[0], c[1], zr) + e), 0.03));
    for &deg in cfg.choose(&[-140.0_f64, -90.0, -40.0, 40.0, 140.0][..], &[-150.0, -90.0, -30.0, 90.0][..]) {
        // folded paper, stepping down the stone in a zigzag
        let t = deg.to_radians();
        let rock = rock.clone();
        let shide = move |p: V3| {
            let u = (modulo((p[1] - c[1]).atan2(p[0] - c[0]) - t + PI, 2.0 * PI) - PI) * rx;
            let z = p[2] - zr;
            let (lip, mut flat) = (-0.25, FAR as f64);
            for j in 0..3 {
                // panels hang to alternate sides, their lower edges slanted
                let q = u - (if j % 2 == 1 { 0.24 } else { -0.24 });
                let e = z - lip + 0.62 * j as f64 + (if j % 2 == 1 { 0.35 } else { -0.35 }) * q;
                flat = flat.min((q.abs() - cfg.pick(0.42, 0.6)).max((e + 0.4).abs() - 0.38));
            }
            let proud = cfg.pick(0.14, 0.1) + cfg.pick(0.1, 0.05) * (-(z - lip) / 0.62).clamp(0.0, 2.0).floor() / 2.0;
            flat.max(rock(p) - proud).max(-rock(p) - 0.5) * 0.9
        };
        let q = c + v(rx * t.cos(), ry * t.sin(), zr - c[2] - 1.3);
        ops.push(add(Func(shide, q - V3::splat(1.4), q + V3::splat(1.4)), 0.0));
    }
    (ops, c + v(0.0, 0.0, h - 0.15))
}

/// Takemikazuchi, 6.5 mm, standing on c with both hands on the pommel of the planted sword.
fn god_ops(cfg: &Cfg, c: V3, yaw: f64) -> (Vec<Op>, f64) {
    let ll = Local { c: c, r: rot(0.0, 0.0, yaw), s: cfg.pick(1.12, 1.24) };
    let mut ops = Vec::new();
    for x in [-1.0, 1.0] {
        // boots hakama gathered cuff
        ops.push(add(ll.ell(v(x * 1.0, -0.35, 0.18), v(cfg.pick(0.42, 0.5), 0.72, cfg.pick(0.32, 0.42)), M3::ID), 0.05));
        ops.push(add(ll.cone(v(x * 0.95, 0.0, 0.75), v(x * 0.42, 0.1, 2.0), 0.68, 0.62), 0.12));
        ops.push(add(ll.ell(v(x * 0.95, -0.02, 0.62), v(0.72, 0.72, 0.3), M3::ID), 0.08));
        for k in [-0.35, 0.05, 0.42] {
            // pleats
            ops.push(sub(
                Tube::new(&[ll.p(v(x * 1.0 + k, -0.72, 0.75)), ll.p(v(x * 0.5 + k * 0.6, -0.58, 1.9))], &[0.09, 0.06], false),
                0.05,
            ));
        }
    }
    // trunk sash
    ops.push(add(ll.ell(v(0.0, 0.1, 2.75), v(0.85, 0.66, 1.05), M3::ID), 0.15));
    ops.push(add(ll.ell(v(0.0, 0.1, 2.08), v(0.86, 0.72, 0.2), M3::ID), 0.05));
    for k in 0..3 {
        // lamellar cuirass
        ops.push(add(ll.ell(v(0.0, 0.05, 2.5 + 0.36 * k as f64), v(0.86 - 0.03 * k as f64, 0.72, 0.21), M3::ID), 0.03));
    }
    for x in [-1.0, 1.0] {
        let (sh, el, ha) = (v(x * 0.9, 0.05, 3.35), v(x * 1.38, -0.4, 2.65), v(x * 0.24, -1.12, 2.62));
        // shoulder plate hanging sleeve
        ops.push(add(ll.ell(v(x * 1.0, 0.05, 3.3), v(0.52, 0.55, 0.42), rot(0.0, x * 25.0, 0.0)), 0.08));
        ops.push(add(tube(&[ll.p(sh), ll.p(el), ll.p(ha)], cfg.pick(0.48, 0.56), cfg.pick(0.38, 0.52), 4), 0.1));
        ops.push(add(ll.ell(v(x * 1.3, -0.3, 2.3), v(cfg.pick(0.33, 0.54), 0.55, 0.72), rot(0.0, x * -12.0, 0.0)), 0.15));
    }
    // hands grip guard blade, into the stone
    ops.push(add(ll.sphere(v(0.0, -1.14, 2.62), cfg.pick(0.4, 0.48)), 0.06));
    ops.push(add(ll.cone(v(0.0, -1.14, 2.6), v(0.0, -1.14, 3.15), cfg.pick(0.27, 0.42), cfg.pick(0.3, 0.42)), 0.03));
    ops.push(add(ll.sphere(v(0.0, -1.14, 3.2), cfg.pick(0.34, 0.45)), 0.03));
    ops.push(add(ll.cuboid(v(0.0, -1.14, 2.15), v(0.66, cfg.pick(0.34, 0.48), cfg.pick(0.24, 0.4)), 0.08, M3::ID), 0.03));
    ops.push(add(ll.cuboid(v(0.0, -1.14, 0.95), v(cfg.pick(0.3, 0.42), cfg.pick(0.28, 0.42), 1.25), 0.1, M3::ID), 0.03));
    let h = v(0.0, -0.1, 4.25);
    // beard nose brows hair topknot
    ops.push(add(ll.ell(h, v(0.6, 0.62, 0.7), M3::ID), 0.08));
    ops.push(add(ll.cone(v(0.0, 0.05, 3.5), h, 0.4, 0.4), 0.1));
    ops.push(add(ll.cone(v(0.0, -0.5, 3.95), v(0.0, -0.66, 3.3), 0.42, cfg.pick(0.24, 0.36)), 0.08));
    ops.push(add(ll.ell(v(0.0, -0.72, 4.22), v(0.13, 0.16, 0.2), M3::ID), 0.05));
    ops.push(add(ll.ell(v(0.0, -0.58, 4.47), v(0.46, 0.2, 0.12), M3::ID), 0.03));
    ops.push(add(ll.ell(v(0.0, 0.12, 4.6), v(0.66, 0.66, 0.46), M3::ID), 0.05));
    ops.push(add(ll.ell(v(0.0, 0.2, 5.15), v(0.32, 0.36, 0.34), M3::ID), 0.08));
    for x in [-1.0, 1.0] {
        // looped hair over the ears
        ops.push(sub(ll.sphere(v(x * 0.25, -0.76, 4.3), 0.11), 0.02));
        ops.push(add(ll.ell(v(x * 0.64, 0.0, 4.02), v(cfg.pick(0.28, 0.38), cfg.pick(0.3, 0.4), 0.42), M3::ID), 0.05));
    }
    for (z, y, w) in [(3.1, 0.62, 0.75), (2.5, 0.82, 0.88), (1.9, 0.98, 1.0), (1.3, 1.1, 1.12), (0.7, 1.22, 1.25)] {
        // cloak
        ops.push(add(ll.ell(v(0.05, y, z), v(w, cfg.pick(0.36, 0.44), 0.7), rot(12.0, 0.0, 0.0)), 0.4));
    }
    for x in [-0.55, 0.0, 0.5] {
        ops.push(sub(
            tube(&[ll.p(v(x * 0.7, 1.12, 3.0)), ll.p(v(x, 1.4, 1.9)), ll.p(v(x * 1.35, 1.66, 0.4))], 0.08, 0.17, 5),
            0.1,
        ));
    }
    (ops, ll.p(v(0.0, 0.2, 5.49))[2])
}

/// Tiled house: w half width across the ridge (x), l half length along it (y), h wall height. c = floor centre.
fn house_ops(cfg: &Cfg, c: V3, rr: M3, w: f64, l: f64, h: f64) -> Vec<Op> {
    let ll = Local { c: c, r: rr, s: 1.0 };
    let mut ops = vec![add(ll.cuboid(v(0.0, 0.0, h / 2.0 - 1.0), v(w * 0.78, l * 0.84, h / 2.0 + 1.0), 0.04, M3::ID), 0.02)];
    let q = cfg.pick(0.35, 0.55); // half width of a timber
    for x in [-1.0, 1.0] {
        // posts, and shutters between them
        for &t in cfg.choose(&[-1.0, 0.0, 1.0][..], &[-1.0, 1.0][..]) {
            ops.push(add(ll.cuboid(v(x * w * 0.76, t * l * 0.8, h / 2.0 - 0.8), v(q, q, h / 2.0 + 0.8), 0.03, M3::ID), 0.02));
            ops.push(add(ll.cuboid(v(t * w * 0.72, x * l * 0.82, h / 2.0 - 0.8), v(q, q, h / 2.0 + 0.8), 0.03, M3::ID), 0.02));
        }
        for t in [-0.4, 0.4] {
            for &z in cfg.choose(&[0.52][..], &[][..]) {
                ops.push(sub(ll.cuboid(v(x * w * 0.8, t * l * 0.8, h * z), v(0.2, l * 0.17, h * 0.25), 0.03, M3::ID), 0.02));
            }
        }
        if !cfg.fdm {
            // doorway
            ops.push(sub(ll.cuboid(v(-0.36 * w, x * l * 0.86, h * 0.45), v(w * 0.13, 0.2, h * 0.36), 0.03, M3::ID), 0.02));
        }
    }
    let (rise, th, pt) = (w * 0.95, cfg.pick(0.85, 1.35), cfg.pick(0.62, 0.95));
    let roof = move |p: V3| {
        let V3([x, y, z]) = rr.inv(p - ll.c);
        let t = (x.abs() / (w * 1.12)).clamp(0.0, 1.2);
        let sweep = 0.35 * (y.abs() / l).powi(3) * t; // upturned corners
        let top = h + th + rise * (1.0 - t).max(0.0).powf(1.25) + sweep;
        let ribs = 0.15 * (1.0 - (2.0 * tri(y / pt)).powi(2) / 1.6).clamp(0.0, 1.0).sqrt();
        let rows = (t * w * 1.12 / 0.62 - (t * w * 1.12 / 0.62).floor()) * 0.1;
        let d = ((z - top - ribs + 0.07 - rows) * 0.68).max(h - 0.05 + sweep * 0.8 - z);
        d.max(x.abs() - (w * 1.12)).max(y.abs() - (l * 1.06))
    };
    let e = rr.0[0].abs() * (w * 1.2) + rr.0[1].abs() * (l * 1.15) + rr.0[2].abs() * (rise + 1.2) + V3::splat(0.2);
    let m = ll.p(v(0.0, 0.0, h + rise * 0.5));
    ops.push(add(Func(roof, m - e, m + e), 0.0));
    let zt = h + th + rise;
    ops.push(add(ll.cuboid(v(0.0, 0.0, zt - 0.05), v(q + 0.05, l * 1.12, q), 0.1, M3::ID), 0.03)); // ridge
    for y in [-1.0, 1.0] {
        // onigawara
        ops.push(add(
            ll.ell(v(0.0, y * l * 1.1, zt + 0.1), v(cfg.pick(0.46, 0.62), cfg.pick(0.4, 0.55), cfg.pick(0.55, 0.62)), M3::ID),
            0.04,
        ));
        for &x in cfg.choose(&[-1.0, 0.0, 1.0][..], &[0.0][..]) {
            // gable timbers
            ops.push(add(
                ll.cuboid(
                    v(x * w * 0.42, y * l * 1.04, h + th * 0.5 + 0.1),
                    v(q, 0.2, rise * (if x == 0.0 { 0.6 } else { 0.22 })),
                    0.03,
                    M3::ID,
                ),
                0.02,
            ));
        }
        ops.push(add(ll.cuboid(v(0.0, y * l * 0.96, h + 0.12), v(w * 0.98, 0.42, q), 0.03, M3::ID), 0.02));
    }
    ops
}

fn torii_ops(cfg: &Cfg, c: V3, rr: M3, s: f64) -> Vec<Op> {
    let ll = Local { c: c, r: rr, s: s };
    let r = cfg.pick(0.4, 0.58);
    let mut ops = Vec::new();
    for x in [-1.0, 1.0] {
        ops.push(add(ll.cone(v(x * 1.75, 0.0, -0.8), v(x * 1.5, 0.0, 4.0), r * 1.1, r), 0.03));
        ops.push(add(ll.cone(v(x * 1.74, 0.0, -0.8), v(x * 1.72, 0.0, 0.55), r * 1.5, r * 1.4), 0.03));
    }
    ops.push(add(ll.cuboid(v(0.0, 0.0, 2.95), v(2.2, cfg.pick(0.3, 0.48), cfg.pick(0.3, 0.45)), 0.05, M3::ID), 0.03)); // nuki
    ops.push(add(ll.cuboid(v(0.0, 0.0, 3.5), v(0.3, cfg.pick(0.32, 0.5), 0.6), 0.05, M3::ID), 0.03)); // tablet
    let kk = linspace(-2.75, 2.75, 9).map(|x| ll.p(v(x, 0.0, 4.25 + 0.05 * x * x))).collect::<Vec<_>>();
    for (a, b) in kk.windows(2).map(|w| (w[0], w[1])) {
        // curved lintel
        let d = (b - a).unit();
        let sd = ll.r.0[1];
        let mm = M3([d, sd, d.cross(sd)]);
        ops.push(add(
            Cuboid((a + b) / 2.0, v((b - a).len() / 2.0 + 0.1, cfg.pick(0.48, 0.6) * s, cfg.pick(0.36, 0.48) * s), 0.06, mm),
            0.02,
        ));
    }
    ops
}

/// Height z(x, y) of the broken ground: plates tipped up toward the fish, with fissures between them.
fn ground(cfg: &Cfg, hh: f64, body: &Sweep, seed: u64) -> impl Fn(f64, f64) -> f64 + Sync {
    let mut rng = Rng::new(seed);
    let sp = cfg.pick(3.8, 4.3);
    let g = (-4..5).map(|q| q as f64 * sp).collect::<Vec<_>>();
    let mut pts = Vec::new();
    for &x in &g {
        for &y in &g {
            pts.push(v(x + rng.uniform(-0.95, 0.95), y + rng.uniform(-0.95, 0.95), 0.0));
        }
    }
    let flat = |q: V3| v(q[0], q[1], 0.0);
    let spine = body.p[..body.p.len() - 40].iter().map(|&q| flat(q)).collect::<Vec<_>>();
    let near = pts.iter().map(|&q| nearest(&spine, q)).collect::<Vec<_>>();
    let k = near.iter().map(|&(_, ds)| (-((ds - 2.0).max(0.0) / 2.4).powi(2)).exp()).collect::<Vec<_>>();
    let off = k.iter().map(|k| 0.55 + 0.75 * k + rng.uniform(-0.25, 0.25)).collect::<Vec<_>>();
    let mut tilt = Vec::new();
    for ((&q, &(i, _)), k) in pts.iter().zip(&near).zip(&k) {
        let toward = spine[i] - q;
        let toward = toward / (toward.len() + 1e-6);
        tilt.push(toward * (0.3 * k) + v(rng.uniform(-0.07, 0.07), rng.uniform(-0.07, 0.07), 0.0));
    }
    let tree = Cells::new(&pts, 2.0);
    let (n1, n2, n3) = (Noise2::new(0.7, seed), Noise2::new(1.1, seed + 1), Noise2::new(1.1, seed + 2));
    let wide = cfg.pick(0.85, 1.4);
    move |xx: f64, yy: f64| {
        let [(j, d0), (_, d1)] = tree.nearest::<2>(v(xx + 0.35 * n2.at(xx, yy), yy + 0.35 * n3.at(xx, yy), 0.0));
        let gap = d1 - d0;
        let hp = off[j] + tilt[j].dot(v(xx, yy, 0.0) - pts[j]) + 0.07 * n1.at(xx, yy);
        let hp = hp.clamp(0.3, 2.3);
        let r = (xx * xx + yy * yy).sqrt();
        let hp = hp * (1.0 - 0.8 * smoothstep(9.4, 11.3, r));
        let e = smoothstep(0.25, wide, gap);
        hh - 0.12 + (hp + 0.12) * e
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6969;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(
        v(-r_top - 0.6, -r_top - 0.6, hh - 0.7),
        v(r_top + 0.6, r_top + 0.6, hh + 18.0),
        cfg.vox(cfg.pick(0.095, 0.098)),
    );
    let body = Sweep::new(&SPINE, hh);
    body_field(cfg, &mut f, &body, seed);
    // fish
    let hc = v(-0.75, -6.3, hh + 3.75);
    let hl = Local { c: hc, r: rot(-9.0, 0.0, -7.0), s: 0.92 };
    let mut ops = head_ops(cfg, &hl);
    for x in [-1.0, 1.0] {
        // pectoral fins braced on the ground
        let a = body.p[34] + body.u[34] * x * 2.9 * body.u[34][0].signum() + v(0.0, 0.0, -1.2);
        ops.push(add(Ellipsoid(a, v(0.9, 0.9, 0.7), M3::ID), 0.4));
        ops.push(add(fan(cfg, a, v(x, 0.05, 0.12), v(0.0, -0.75, 1.0), 3.4, 0.62, 6.0, -0.1), 0.25));
    }
    let mut ops = ops.into_iter().map(|o| Op { prim: Box::new(Wide(o.prim)), ..o }).collect::<Vec<_>>();
    // tail fin
    ops.push(add(
        fan(
            cfg,
            body.p[body.p.len() - 3],
            body.t[body.t.len() - 1] + v(0.15, 0.0, 0.0),
            body.u[body.u.len() - 1],
            4.3,
            0.72,
            8.0,
            0.18,
        ),
        0.35,
    ));
    f.apply_ops(&ops);
    for x in [-1.0, 1.0] {
        // gill openings: a curved slit cut into the finished skin
        let (o, mut g) = (v(-0.3, -3.1, hh + 3.3), Vec::new());
        for a in linspace(38.0, 128.0, 10).map(f64::to_radians) {
            g.push(f.surface_point(o + v(0.0, 0.95 * (2.0 * (a - 0.45)).sin(), 0.0), v(x * a.sin(), 0.0, a.cos()), 6.0));
        }
        if let Some(g) = g.into_iter().collect::<Option<Vec<V3>>>() {
            f.sub(Tube::new(&g, &linspace(0.3, 2.9, g.len()).map(|t| 0.1 + 0.15 * t.sin()).collect::<Vec<_>>(), false), 0.12);
        }
    }
    // keystone and god
    let k = 46;
    let foot = body.p[k] + body.d[k] * (body.b[k] - 0.7);
    let (ops, top) = stone_ops(cfg, foot, seed + 5);
    f.apply_ops(&ops);
    let (ops, ht) = god_ops(cfg, top - v(0.0, 0.0, 0.12), -8.0);
    f.apply_ops(&ops.into_iter().map(|o| Op { k: o.k + if o.cut { 0.0 } else { cfg.pick(0.0, 0.14) }, ..o }).collect::<Vec<_>>());
    let head_top = ht - hh;
    // town
    let mut ops = house_ops(cfg, v(7.3, -3.6, hh + 0.9), rot(-7.0, 17.0, 12.0), 2.1, 2.5, 1.9);
    ops.extend(house_ops(cfg, v(-3.4, 2.7, hh + 1.0), rot(9.0, -13.0, -32.0), 1.75, 2.0, 1.8));
    ops.extend(torii_ops(cfg, v(-7.6, -4.2, hh + 0.7), rot(-6.0, -13.0, -38.0), 0.95));
    f.apply_ops(&ops);
    // ground
    // on FDM the earth packs against whatever stands in it, so no thin wedges are left at the joints
    let ground = ground(cfg, hh, &body, seed + 9);
    f.map(|p, d| smin(d, ((p[2] - ground(p[0], p[1])) * 0.75).max(p[0].hypot(p[1]) - (r_top - 0.2)), cfg.pick(0.12, 0.55)));
    f.map(|p, d| d.max((hh - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (rr - 0.1))));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = f.to_solid()?;
    figure(bevel_base(25.0, cfg).union(&m), &[("head_top", head_top)])
}
