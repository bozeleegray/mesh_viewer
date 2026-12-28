//! Ahuizotl, Medium, 25 mm base: the water-dog of Aztec lake lore, crouched at the lip of a spring with its jaws open
//! and the human hand at the end of its tail raised to snatch. It drags people under; the last one is still reaching up.
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::common::{arange, smoothstep};
use crate::kits::loft::Loft;
use crate::kits::loft::Station;
use crate::kits::loft::{cord, muscle as ell};
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const WATER: f64 = 0.6;
/// A lock of hair: a flat blade from p0 leaving along d0 and falling toward `bend`, L long, w its half width
/// near the root. `side` is the direction it is broad in.
fn lock(cfg: &Cfg, p0: V3, d0: V3, ll: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (p0, d0, bend, side) = (p0, d0.unit(), bend.unit(), side.unit());
    let t = t.max(cfg.pick(0.32, 0.5));
    let tip = cfg.pick(0.29, 0.48);
    let mut rows = Vec::new();
    for u in linspace(0.0, 1.0, 8) {
        let p = p0 + (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) * ll + side * ll * wob * (2.0 * PI * u * 0.95).sin();
        let prof = if u < 0.35 { 0.75 + 0.75 * u } else { 1.0 - ((u - 0.35) / 0.65).powf(1.5) };
        let hw = tip.max(w * prof);
        rows.push((p, tip.max(t * (1.0 - 0.45 * u * u)), hw, hw));
    }
    Loft::new(&rows, side, n).blade(cfg.pick(0.17, 0.0))
}

/// A hand from the wrist along fwd, its back toward `back`. thumb: +1 or -1, the side (fwd x back) it is on. curl: bend
/// in degrees at the three joints. Returns the finger tips.
fn hand(
    f: &mut Field,
    wrist: V3,
    fwd: V3,
    back: V3,
    s: f64,
    thumb: f64,
    curl: V3,
    splay: f64,
    rmin: f64,
    nails: bool,
) -> Vec<V3> {
    let fwd = fwd.unit();
    let back = (back - fwd * back.dot(fwd)).unit();
    let side = fwd.cross(back) * thumb;
    let mm = M3([side, fwd, back]);
    let pp = |a: f64, b: f64, c: f64| wrist + mm * v(a, b, c) * s;
    let r0 = (0.46 * s).max(rmin);
    f.add(
        Loft::new(
            &[
                (pp(0.0, -0.5, 0.0), 0.72 * s, 0.6 * s, 0.6 * s),
                (pp(0.0, 0.6, 0.05), 1.0 * s, 0.6 * s, 0.6 * s),
                (pp(0.0, 1.9, 0.12), 1.55 * s, 0.6 * s, 0.6 * s),
                (pp(0.0, 2.7, 0.05), 1.6 * s, 0.52 * s, 0.55 * s),
            ],
            back,
            10,
        ),
        0.3 * s,
    );
    f.add(Ellipsoid(pp(0.95, 0.95, -0.4), v(0.6 * s, 1.05 * s, 0.5 * s), mm), 0.3 * s); // ball of the thumb
    f.add(Ellipsoid(pp(-0.95, 1.2, -0.38), v(0.5 * s, 1.1 * s, 0.42 * s), mm), 0.3 * s); // heel of the hand
    let mut tips = Vec::new();
    let fingers = vec![
        (1.2, 2.75, 14.0, v(1.5, 1.15, 0.95), 0.0),
        (0.42, 3.0, 4.0, v(1.7, 1.3, 1.0), 0.0),
        (-0.4, 2.9, -7.0, v(1.55, 1.2, 0.95), 4.0),
        (-1.18, 2.55, -19.0, v(1.2, 0.95, 0.85), 8.0),
    ];
    for (i, (x, y, sp, ln, ex)) in
        [fingers, vec![(1.15, 0.9, 52.0, v(1.35, 1.15, 0.95), -8.0)]].concat().iter().copied().enumerate()
    {
        let th = i == 4;
        let p = pp(x, y, if !th { 0.1 } else { -0.15 });
        let a = (if !th { sp * splay } else { sp }).to_radians();
        let d = (mm * v(a.sin(), a.cos(), if th { -0.35 } else { 0.0 })).unit();
        let mut up = (back - d * back.dot(d)).unit();
        if th {
            up = (up * 0.6 + d.cross(up).unit() * (if d.cross(up).dot(side) > 0.0 { 0.8 } else { -0.8 })).unit();
        }
        let (mut q, mut pts) = (0.0, vec![p]);
        for (c, l) in curl.0.into_iter().zip(ln.0.into_iter()) {
            q += ((if !th { c } else { 0.5 * c }) + ex).to_radians();
            let w = d * q.cos() - up * q.sin();
            pts.push(pts[pts.len() - 1] + w * l * s);
        }
        let nr = up * q.cos() + d * q.sin();
        let r = r0 * (if th { 1.1 } else { 1.0 });
        for j in 0..3 {
            f.add(Cone(pts[j], pts[j + 1], r * (1.0 - 0.07 * j as f64), r * (0.93 - 0.07 * j as f64)), 0.12 * s);
        }
        if !th {
            f.add(Cone(pp(x * 0.55, 0.9, 0.42), pts[0] + up * 0.1 * s, 0.2 * s, 0.3 * s), 0.22 * s); // tendon
        }
        for (j, b) in [1.06, 0.98, 0.9].into_iter().enumerate() {
            // knuckles
            f.add(Sphere(pts[j] + up * 0.05 * s, r * b), 0.3 * s);
        }
        if nails && s > 0.75 {
            let vv = (pts[3] - pts[2]).unit();
            let c = pts[3] - vv * 0.1 * s + nr * r * 0.8;
            let rr = M3([vv.cross(nr), vv, nr]);
            f.sub(Ellipsoid(c - vv * 0.05 * s, v(0.4 * s, 0.56 * s, 0.24 * s), rr), 0.05);
            f.add(Ellipsoid(c + vv * 0.12 * s - nr * 0.08 * s, v(0.27 * s, 0.55 * s, 0.2 * s), rr), 0.03);
        }
        tips.push(pts[3]);
    }
    tips
}

/// A broken stone: the convex shape cut by 15 random planes.
fn rock(c: V3, rad: V3, seed: u64) -> impl Prim {
    let mut g = Rng::new(seed);
    let n = [0; 15].map(|_| g.normal3(0.0, 1.0).unit());
    let cuts = n.map(|n| (n, g.uniform(0.72, 0.98)));
    let least = rad[0].min(rad[1]).min(rad[2]);
    let stone = move |p: V3| {
        let d = V3(std::array::from_fn(|k| (p[k] - c[k]) / rad[k]));
        cuts.iter().fold(d.len() - 1.0, |q, (n, e)| smax(q, n.dot(d) - e, 0.1)) * least
    };
    Func(stone, c - rad, c + rad)
}

/// Rocky bank and spring as a height field above the base top.
struct Shore {
    r: f64,
    n: [Noise2; 3],
}

impl Shore {
    fn new(r_top: f64, seed: u64) -> Shore {
        Shore { r: r_top - 0.2, n: [Noise2::new(3.4, seed), Noise2::new(1.1, seed + 1), Noise2::new(0.5, seed + 2)] }
    }
    fn top(&self, x: f64, y: f64) -> f64 {
        let [n1, n2, n3] = &self.n;
        let (dx, dy) = (x + 2.0, y - 2.6);
        // 1 at the water line, less on the bank
        let q = (dx / if dx > 0.0 { 7.0 } else { 15.0 }).hypot(dy / if dy > 0.0 { 14.0 } else { 8.7 })
            + 0.05 * n1.at(1.6 * x, 1.6 * y);
        let h = 2.15 + 0.35 * n1.at(x, y);
        let ledge = 0.5;
        let h = 0.45 * h + 0.55 * ledge * ((h / ledge).floor() + smoothstep(0.55, 1.0, (h / ledge).rem_euclid(1.0))); // worn strata
        let mut h = h + 0.1 * n2.at(x, y) + 0.06 * n3.at(x, y) - 0.14 * (-(n1.at(2.0 * x + 9.0, 2.0 * y) / 0.1).powi(2)).exp();
        // kept level where the hind feet stand
        for (px, py, pr) in [(2.9, 3.4, 1.4), (-2.6, 4.0, 1.4)] {
            let w = smoothstep(pr + 0.7, pr, (x - px).hypot(y - py));
            h = h * (1.0 - w) + 2.15 * w;
        }
        let r = x.hypot(y);
        let h = 0.7 + (h - 0.7) * smoothstep(self.r + 0.3, self.r - 2.6, r); // bank worn down toward the rim
        let mut wat = WATER + 0.13 * n1.at(0.9 * x + 5.0, 2.2 * y);
        for (cx, cy, r0) in [(8.0, -4.9, 1.5), (8.2, 1.6, 1.1), (-6.9, -7.0, 1.6)] {
            let s = (x - cx).hypot(y - cy) - r0;
            wat += 0.15 * (2.0 * PI * s / 1.05).cos() * (-(s / 1.7).powi(2)).exp();
        }
        let wat = wat + 0.22 * (-((q - 1.09) / 0.03).powi(2)).exp(); // lapping line along the shore
        let w = smoothstep(1.05, 0.93, q);
        let h = h * w + wat * (1.0 - w);
        let w = smoothstep(self.r + 0.05, self.r - 1.5, r).powf(0.8);
        h * w - 0.15 * (1.0 - w)
    }
}

/// Head in the frame L (x its left, -y the muzzle): short and broad like an otter's, jaws wide open.
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let up = ll.r.0[2];
    let row = |y: f64, z: f64, w: f64, a: f64, b: f64| (ll.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                row(1.3, -0.25, 1.1, 1.0, 1.2),
                row(0.0, 0.0, 1.62, 1.2, 1.25),
                row(-1.2, 0.02, 1.45, 1.02, 0.8),
                row(-2.2, -0.1, 1.02, 0.72, 0.52),
                row(-3.2, -0.12, 0.95, 0.66, 0.48),
                row(-3.85, -0.16, 0.72, 0.52, 0.4),
            ],
            up,
            20,
        ),
        0.5,
    );
    let jaw = vec![
        row(0.1, -1.1, 1.25, 0.5, 0.7),
        row(-1.0, -1.75, 1.0, 0.3, 0.55),
        row(-2.1, -2.35, 0.82, 0.27, 0.45),
        row(-2.95, -2.7, 0.62, 0.27, 0.42),
    ];
    f.add(Loft::new(&jaw, up, 16), 0.25);
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 1.15, -0.35, -0.75), v(0.6, 0.95, 1.0), M3::ID), 0.4); // jaw muscle
        f.add(ll.ell(v(sx * 0.5, -3.35, -0.26), v(0.55, 0.72, 0.5), M3::ID), 0.2); // whisker pad
    }
    // mouth: hollow between the jaws, lips, gums and teeth
    f.sub(
        Loft::new(
            &[
                row(-0.75, -0.95, 0.72, 0.3, 0.35),
                row(-1.9, -1.25, 0.75, 0.5, 0.55),
                row(-3.2, -1.5, 0.75, 0.75, 0.75),
                row(-4.6, -1.75, 0.8, 0.9, 0.9),
            ],
            up,
            14,
        ),
        0.12,
    );
    let [t0, t1] = cfg.choose([0.25, 0.35], [0.42, 0.5]); // tooth tip and root
    // tongue
    f.add(
        Loft::new(
            &[
                row(-0.9, -1.55, 0.45, 0.25, 0.35),
                row(-2.0, -1.95, 0.5, 0.26, 0.4),
                row(-3.0, -2.25, 0.46, 0.26, 0.3),
                row(-3.75, -2.75, 0.42, 0.3, 0.3),
            ],
            up,
            12,
        ),
        0.08,
    );
    for sx in [-1.0, 1.0] {
        f.add(ll.cone(v(sx * 0.55, -3.55, -0.45), v(sx * 0.58, -3.6, -1.55), t1 + 0.03, t0), 0.06); // fangs
        f.add(ll.cone(v(sx * 0.52, -2.85, -2.35), v(sx * 0.58, -3.1, -1.5), t1, t0), 0.06);
        for j in 0..3 {
            let y = -2.75 + cfg.pick(0.6, 0.72) * j as f64;
            f.add(
                ll.cone(
                    v(sx * (0.76 + 0.06 * j as f64), y, -0.45),
                    v(sx * (0.74 + 0.06 * j as f64), y - 0.05, -0.98 + 0.06 * j as f64),
                    t1 - 0.02,
                    t0,
                ),
                0.05,
            );
            f.add(
                ll.cone(
                    v(sx * (0.66 + 0.09 * j as f64), y + 0.45, -2.1 + 0.32 * j as f64),
                    v(sx * (0.68 + 0.09 * j as f64), y + 0.35, -1.6 + 0.3 * j as f64),
                    t1 - 0.02,
                    t0,
                ),
                0.05,
            );
        }
        // snarl creases up the muzzle
        for j in 0..2 {
            f.sub(
                cord(
                    &[
                        ll.p(v(sx * 0.3, -2.5 + 0.55 * j as f64, 0.68 + 0.1 * j as f64)),
                        ll.p(v(sx * 0.72, -2.65 + 0.55 * j as f64, 0.42 + 0.1 * j as f64)),
                        ll.p(v(sx * 1.0, -2.45 + 0.5 * j as f64, -0.05)),
                    ],
                    &[0.09, 0.13, 0.08],
                ),
                0.12,
            );
        }
        // eye under a heavy brow
        let e = v(sx * 0.88, -1.5, 0.62);
        f.sub(ll.ell(e + v(sx * 0.1, -0.1, 0.0), v(0.52, 0.58, 0.45), M3::ID), 0.2);
        f.add(ll.sphere(e, 0.49), 0.0);
        let a = v(sx * 0.62, -0.8, 0.25).unit();
        f.sub(ll.sphere(e + a * 0.56, 0.19), 0.05);
        f.add(
            cord(
                &[v(-sx * 0.42, -0.42, 0.12), v(-sx * 0.05, -0.38, 0.42), v(sx * 0.42, 0.0, 0.42), v(sx * 0.5, 0.45, 0.1)]
                    .into_iter()
                    .map(|q| ll.p(e + q))
                    .collect::<Vec<_>>(),
                &[0.17, 0.24, 0.24, 0.16],
            ),
            0.1,
        );
        f.add(
            cord(
                &[v(-sx * 0.38, -0.36, -0.28), v(sx * 0.1, -0.3, -0.5), v(sx * 0.5, 0.05, -0.36)]
                    .into_iter()
                    .map(|q| ll.p(e + q))
                    .collect::<Vec<_>>(),
                &[0.13, 0.17, 0.13],
            ),
            0.1,
        );
        // small pointed ears, laid half back
        let (b, tip) = (v(sx * 1.1, 0.35, 0.75), v(sx * 1.95, 1.2, 2.45));
        let (ax, op) = ((tip - b).unit(), v(sx * 0.5, -1.0, 0.25).unit());
        let op = (op - ax * op.dot(ax)).unit();
        let (wd, ln) = (ax.cross(op), (tip - b).len());
        let th = cfg.pick(0.35, 0.54);
        f.add(
            Loft::new(
                &[[-0.05, 0.7], [0.3, 0.85], [0.6, 0.62], [1.0, th.max(0.3)]]
                    .into_iter()
                    .map(|[t, w]| (ll.p(b + ax * ln * t), th * ll.s, w * ll.s, w * ll.s))
                    .collect::<Vec<_>>(),
                ll.r * wd,
                12,
            )
            .blade(0.0),
            0.15,
        );
        f.sub(
            Loft::new(
                &[[0.12, 0.42], [0.4, 0.45], [0.8, 0.27]]
                    .into_iter()
                    .map(|[t, w]| (ll.p(b + ax * ln * t + op * (th + 0.27)), 0.26, w, w))
                    .collect::<Vec<_>>(),
                ll.r * wd,
                8,
            )
            .blade(0.0),
            0.1,
        );
        // wet coat on the crown and cheeks, clumped into a ruff behind the jaw
        for (q, d, l, w) in [
            (v(0.35, -0.75, 1.02), v(0.1, 1.0, 0.3), 1.5, 0.4),
            (v(0.55, 0.2, 1.0), v(0.2, 1.0, 0.3), 1.6, 0.42),
            (v(1.45, -0.55, 0.05), v(0.3, 1.0, -0.1), 1.5, 0.4),
            (v(1.5, 0.1, -0.35), v(0.35, 1.0, -0.3), 1.6, 0.42),
            (v(1.55, -0.5, -0.65), v(0.3, 1.0, -0.5), 1.5, 0.4),
            (v(1.35, -0.2, -1.2), v(0.25, 1.0, -0.7), 1.5, 0.42),
            (v(1.05, -0.9, -1.75), v(0.2, 1.0, -0.6), 1.3, 0.36),
            (v(0.4, -0.6, -2.0), v(0.1, 1.0, -0.5), 1.4, 0.4),
        ] {
            let (q, d) = (ll.p(v(sx * q[0], q[1], q[2])), ll.r * v(sx * d[0], d[1], d[2]).unit());
            let o = (q - ll.p(v(0.0, -0.2, -0.3))).unit();
            f.add(lock(cfg, q - o * 0.1, d, l, w, d.cross(o), d - o * 0.15, 0.25, 7, 0.05 * sx), 0.1);
        }
    }
    f.add(ll.ell(v(0.0, -4.0, 0.14), v(0.5, 0.36, 0.34), M3::ID), 0.06); // nose
    for sx in [-1.0, 1.0] {
        f.sub(ll.sphere(v(sx * 0.26, -4.32, 0.1), 0.14), 0.05);
    }
    f.sub(ll.cone(v(0.0, -4.45, -0.1), v(0.0, -4.2, -0.55), 0.1, 0.1), 0.05);
}

/// A carved block leaning on the bank: the goggles, curled lip and long teeth of the rain god.
fn tlaloc(cfg: &Cfg, f: &mut Field, vv: impl Fn(f64, f64, f64) -> V3, x: f64, y: f64, z: f64, turn: f64) {
    let mm = rot(7.0, 5.0, turn);
    let ll = Local { c: vv(x, y, z), r: mm, s: 1.0 };
    let (n1, n2) = (Noise3::new(1.6, 71), Noise3::new(0.5, 72));
    let b = Cuboid(ll.c, v(2.3, 1.35, 2.75), 0.3, mm);
    let fn_ = move |p: V3| {
        let [u, _, w] = mm.inv(p - ll.c).0;
        let q = b.at(p).max((u * 0.75 + w - 3.35 + 0.35 * n1.at(p)) * 0.75); // one corner broken off
        let q = q + 0.07 * n1.at(p) + 0.04 * n2.at(p);
        q
    };
    f.add(Func(fn_, ll.c - V3::splat(3.9), ll.c + V3::splat(3.9)), 0.15);
    for (sx, sz) in [(-1.0, 1.0), (1.0, -1.0)] {
        // back: a pair of interlocked step-frets
        let path = [[1.7, -1.9], [1.7, 1.5], [0.55, 1.5], [0.55, 0.1], [1.1, 0.1], [1.1, 0.75]];
        let path = path.iter().copied().map(|[u, w]| ll.p(v(sx * (u - 0.05), 1.4, sz * w - 0.15))).collect::<Vec<_>>();
        for (p, q) in path.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(p, q, 0.24, 0.24), 0.04);
        }
    }
    let y0 = -1.35;
    let rg = cfg.pick(0.23, 0.34);
    for sx in [-1.0, 1.0] {
        let c = v(sx * 0.98, y0, 0.95);
        f.add(
            cord(
                &linspace(0.0, 2.0 * PI, 15).map(|q| ll.p(c + v(0.68 * q.cos(), 0.0, 0.68 * q.sin()))).collect::<Vec<_>>(),
                &vec![rg; 15],
            ),
            0.08,
        );
        f.add(ll.sphere(c + v(0.0, 0.1, 0.0), 0.32), 0.05);
        f.add(
            cord(
                &[[0.0, -0.2], [0.8, -0.25], [1.5, -0.45], [1.75, -0.95], [1.4, -1.2], [1.15, -0.9]]
                    .into_iter()
                    .map(|q| ll.p(v(sx * q[0], y0, q[1])))
                    .collect::<Vec<_>>(),
                &[vec![rg * 1.1; 5], vec![rg]].concat(),
            ),
            0.1,
        );
        for (a, l) in [(0.32_f64, 1.35), (0.85, 0.95)] {
            f.add(ll.cone(v(sx * a, y0, -0.5), v(sx * a, y0, -0.5 - l), 0.27, 0.2), 0.05);
        }
    }
    f.add(ll.cone(v(0.0, y0 - 0.05, 0.75), v(0.0, y0 - 0.1, 0.0), 0.24, 0.34), 0.1);
    f.add(ll.cuboid(v(0.0, y0 + 0.05, 2.05), v(1.75, 0.22, 0.24), 0.1, M3::ID), 0.08);
}

/// A fish leaping clear, joined to the water by its splash.
fn fish(cfg: &Cfg, f: &mut Field, vv: impl Fn(f64, f64, f64) -> V3, x: f64, y: f64) {
    let cc = vec![
        vv(x + 0.2, y + 1.3, 0.9),
        vv(x, y + 0.7, 2.6),
        vv(x - 0.1, y - 0.5, 4.0),
        vv(x - 0.2, y - 2.0, 4.5),
        vv(x - 0.25, y - 3.1, 4.1),
    ];
    let bb = Loft::new(
        &[
            (cc[0], 0.5, 0.52, 0.52),
            (cc[1], 0.55, 0.75, 0.75),
            (cc[2], 0.72, 1.0, 1.05),
            (cc[3], 0.68, 0.85, 0.9),
            (cc[4], 0.48, 0.48, 0.48),
        ],
        v(0.0, 0.75, 0.66),
        20,
    );
    f.add(&bb, 0.1);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(bb.surf(0.86, 62.0, sx, -0.1), 0.24), 0.03);
        // gill
        f.sub(
            cord(
                &[35.0_f64, 65.0, 95.0, 125.0, 150.0]
                    .into_iter()
                    .map(|a| bb.surf(0.72 - 0.05 * a.to_radians().sin(), a, sx, 0.02))
                    .collect::<Vec<_>>(),
                &[0.09, 0.13, 0.14, 0.13, 0.09],
            ),
            0.05,
        );
        for t in [0.25, 0.36, 0.47, 0.58] {
            for a in [45.0, 80.0, 115.0] {
                f.sub(
                    cord(
                        &[
                            bb.surf(t - 0.025, a - 16.0, sx, 0.04),
                            bb.surf(t + 0.03, a, sx, 0.04),
                            bb.surf(t - 0.025, a + 16.0, sx, 0.04),
                        ],
                        &[0.08, 0.12, 0.08],
                    ),
                    0.04,
                );
            }
        }
        let o = bb.surf(0.66, 120.0, sx, -0.15);
        f.add(lock(cfg, o, v(sx * 0.8, 0.8, -0.35), 1.5, 0.5, v(0.0, 0.4, 1.0), v(sx * 0.4, 1.0, -0.4), 0.28, 7, 0.0), 0.08);
    }
    let o = bb.surf(0.55, 0.0, 1.0, -0.2);
    f.add(lock(cfg, o, v(0.0, 0.6, 1.0), 1.5, 0.75, v(0.0, 1.0, -0.7), v(0.0, 1.0, 0.3), 0.28, 7, 0.0), 0.1); // back fin
    for (sg, r) in [(-1.0, 1.5), (1.0, 1.5)] {
        // tail fin just leaving the water
        f.add(
            lock(
                cfg,
                cc[0] + v(0.0, -0.1, 0.4),
                v(sg * 0.55, 0.4, -0.6),
                r + 0.3,
                0.55,
                v(0.6, 0.0, sg * 0.5),
                v(sg * 0.7, 0.4, -0.7),
                0.3,
                7,
                0.0,
            ),
            0.12,
        );
    }
    for i in 0..7 {
        // splash
        let a = 2.0 * PI * i as f64 / 7.0 + 0.3;
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(
            lock(
                cfg,
                cc[0] + d * 0.55 - v(0.0, 0.0, 0.5),
                d * 0.45 + v(0.0, 0.0, 1.0),
                1.5 + 0.4 * (i % 2) as f64,
                0.42,
                v(-d[1], d[0], 0.0),
                d * 1.2 + v(0.0, 0.0, 0.1),
                0.3,
                7,
                0.0,
            ),
            0.15,
        );
    }
}

/// A frog squatting in the frame L, facing -y.
fn frog(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let r = cfg.pick(0.32, 0.5);
    f.add(ll.ell(v(0.0, 0.2, 0.75), v(0.95, 1.25, 0.72), rot(-24.0, 0.0, 0.0)), 0.1);
    f.add(ll.ell(v(0.0, -0.95, 1.2), v(0.85, 0.75, 0.5), rot(-6.0, 0.0, 0.0)), 0.25);
    f.sub(
        cord(
            &[v(-0.86, -0.75, 1.08), v(-0.6, -1.4, 1.08), v(0.0, -1.72, 1.1), v(0.6, -1.4, 1.08), v(0.86, -0.75, 1.08)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &vec![0.1; 5],
        ),
        0.05,
    );
    for sx in [-1.0, 1.0] {
        f.add(ll.sphere(v(sx * 0.52, -0.95, 1.62), 0.32), 0.1);
        f.add(ll.ell(v(sx * 0.95, 0.75, 0.5), v(0.45, 0.85, 0.5), rot(25.0, 0.0, sx * 12.0)), 0.1);
        f.add(ll.cone(v(sx * 1.15, 1.0, 0.25), v(sx * 1.35, -0.3, 0.2), r, r), 0.08);
        f.add(ll.cone(v(sx * 0.75, -0.6, 0.85), v(sx * 1.0, -1.1, 0.2), r, r), 0.08);
        for d in cfg.choose([-0.45, 0.0, 0.45].as_slice(), &[0.0]) {
            f.add(ll.cone(v(sx * 1.0, -1.1, 0.18), v(sx * 1.0 + d, -1.6, 0.12), r, r), 0.05);
        }
    }
}

/// A drop of water hanging from p.
fn drip(f: &mut Field, p: V3, l: f64) {
    f.add(Cone(p, p - v(0.0, 0.0, l), 0.29, 0.29), 0.1);
    f.add(Sphere(p - v(0.0, 0.0, l), 0.36), 0.12);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2131;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = move |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 20.5), cfg.vox(cfg.pick(0.078, 0.082)));
    let land = std::sync::Arc::new(Shore::new(r_top, seed));
    let ground = land.clone();
    f.add(
        Func(move |p: V3| (p[2] - hh - ground.top(p[0], p[1])) * 0.75, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 3.6)),
        0.0,
    );
    f.add(rock(vv(2.6, -4.9, 1.0), v(2.3, 1.9, 1.35), 5), 0.12); // what its fore-hands grip
    f.add(rock(vv(-2.2, -5.6, 1.0), v(2.3, 1.9, 1.35), 8), 0.12);
    for (x, y, z, r, s) in [
        (5.1, 0.4, 0.9, 1.5, 1),
        (4.7, 4.8, 1.2, 1.4, 2),
        (-6.4, -3.2, 1.3, 1.5, 3),
        (0.2, -7.0, 0.5, 0.9, 4),
        (4.9, -2.4, 0.6, 0.9, 6),
        (2.8, 9.0, 0.9, 1.3, 9),
        (-9.3, -1.6, 0.9, 1.1, 11),
    ] {
        f.add(rock(vv(x, y, z), v(r, r * 0.85, r * 0.75), s), 0.1);
    }
    // trunk: haunches high, chest sunk between the shoulders, neck stretched out over the water
    let barrel = Loft::new(
        &[
            (vv(0.5, 6.9, 6.6), 1.0, 1.0, 1.1),
            (vv(0.5, 5.3, 7.0), 2.0, 1.8, 2.2),
            (vv(0.25, 2.8, 6.8), 1.9, 1.7, 2.2),
            (vv(0.0, 0.4, 6.1), 2.05, 1.7, 2.3),
            (vv(0.0, -2.0, 5.6), 1.95, 1.7, 2.2),
            (vv(0.0, -3.6, 5.6), 1.4, 1.4, 1.7),
        ],
        v(0.0, 0.0, 1.0),
        26,
    );
    f.add(&barrel, 0.0);
    let neck = Loft::new(
        &[(vv(0.0, -1.6, 5.9), 1.5, 1.5, 1.8), (vv(0.1, -3.6, 6.3), 1.45, 1.4, 1.65), (vv(0.35, -5.4, 7.2), 1.4, 1.25, 1.35)],
        v(0.0, 0.2, 1.0),
        16,
    );
    f.add(&neck, 0.8);
    let mut legs = Pair([[V3::default(); 6]; 2]);
    for sx in [-1.0, 1.0] {
        let (hip, kn) = (vv(sx * 1.6 + 0.4, 4.7, 7.0), vv(sx * 3.2 + 0.3, 1.8 + 0.4 * sx, 4.9));
        let hk = vv(sx * 2.8 + 0.2, 5.7 + 0.3 * sx, 3.5);
        let an = vv(sx * 2.9 + 0.2, 4.3 - 0.5 * sx, 2.65);
        f.add(ell(hip + v(0.0, 0.5, 0.4), kn, 1.45, 1.85, 0.62), 0.6);
        f.add(Sphere(kn, 0.95), 0.4);
        f.add(Cone(kn, hk, 0.95, 0.55), 0.35);
        f.add(ell(kn + v(0.0, 0.5, 0.0), hk, 0.8, 1.05, 0.5), 0.35);
        f.add(Sphere(hk, 0.62), 0.2);
        f.add(Cone(hk, an, 0.55, 0.5), 0.2);
        hand(
            &mut f,
            an,
            v(sx * 0.2, -1.0, -0.12),
            v(0.0, 0.0, 1.0),
            0.6,
            sx * -1.0,
            v(4.0, 14.0, 26.0),
            1.6,
            cfg.pick(0.33, 0.47),
            false,
        );
        let (sh, el) = (vv(sx * 1.75, -2.5, 6.3), vv(sx * 3.3, -0.9, 4.6));
        let wr = vv(sx * 2.7, -4.0 - (if sx < 0.0 { 0.5 } else { 0.0 }), 2.75);
        f.add(ell(vv(sx * 1.0, -0.8, 7.5), sh + v(0.0, 0.0, -0.4), 0.75, 1.3, 0.62), 0.4); // raised shoulder blade
        f.add(ell(sh, el, 1.05, 1.25, 0.75), 0.45);
        f.add(Sphere(el, 0.72), 0.3);
        f.add(Cone(el, wr, 0.8, 0.52), 0.3);
        f.add(ell(el, el + (wr - el) * 0.65, 0.78, 0.95, 0.6), 0.3);
        hand(
            &mut f,
            wr,
            v(sx * 0.05, -1.0, -0.22),
            v(0.0, -0.15, 1.0),
            0.68,
            sx * -1.0,
            v(6.0, 38.0, 38.0),
            1.5,
            cfg.pick(0.33, 0.47),
            false,
        );
        legs[sx] = [hip, kn, hk, sh, el, wr];
    }
    // tail and its hand
    let tl = Loft::new(
        &[
            (vv(0.5, 6.0, 7.3), 1.15, 1.15, 1.15),
            (vv(0.6, 7.6, 8.3), 1.0, 1.0, 1.0),
            (vv(0.4, 8.7, 10.7), 0.9, 0.9, 0.9),
            (vv(-0.3, 8.5, 13.8), 0.82, 0.82, 0.82),
            (vv(-0.9, 6.6, 16.4), 0.75, 0.75, 0.75),
            (vv(-0.7, 3.4, 17.2), 0.7, 0.7, 0.7),
            (vv(0.0, 1.0, 16.7), 0.72, 0.68, 0.68),
        ],
        v(1.0, 0.0, 0.0),
        34,
    );
    f.add(&tl, 0.5);
    let wr = vv(0.15, 0.6, 16.55);
    let tips =
        hand(&mut f, wr, v(0.2, -1.0, -0.12), v(0.0, -0.25, 1.0), 0.98, 1.0, v(4.0, 40.0, 40.0), 1.45, cfg.pick(0.4, 0.53), true);
    // wet coat: rows of pointed locks lying back along the body
    let down = v(0.0, 0.0, -1.0);
    let sleek = f.clone(); // the body before the coat
    let coat = |f: &mut Field, rng: &mut Rng, lf: &Loft, rows: &[f64], angs: &[f64], ll: f64, w: f64, lift: f64, fall: f64| {
        for (i, t) in rows.iter().copied().enumerate() {
            for a in angs.iter().copied() {
                for sx in [-1.0, 1.0] {
                    let a1 = a + (if i % 2 == 1 { 0.5 * (angs[1] - angs[0]) } else { 0.0 }) + rng.uniform(-4.0, 4.0);
                    let at = lf.station(t);
                    let p = lf.surf(t, a1.min(170.0), sx, -0.16);
                    let o = (p - at.c).unit();
                    let d = (-at.t + o * lift + down * fall * 0.5 * a1.to_radians().sin()).unit();
                    f.add(
                        lock(
                            cfg,
                            p,
                            d,
                            ll * rng.uniform(0.8, 1.2),
                            w * rng.uniform(0.85, 1.15),
                            d.cross(o),
                            (-at.t + down * fall - o * 0.12).unit(),
                            0.26,
                            7,
                            0.06 * (if i % 2 == 1 { 1.0 } else { -1.0 }),
                        ),
                        0.1,
                    );
                }
            }
        }
    };
    coat(
        &mut f,
        &mut rng,
        &barrel,
        &linspace(0.93, 0.12, 13).collect::<Vec<_>>(),
        &arange(24.0, 160.0, 23.0).collect::<Vec<_>>(),
        1.9,
        0.5,
        0.18,
        0.45,
    );
    coat(
        &mut f,
        &mut rng,
        &neck,
        &linspace(0.92, 0.2, 6).collect::<Vec<_>>(),
        &arange(24.0, 170.0, 27.0).collect::<Vec<_>>(),
        1.8,
        0.48,
        0.3,
        0.5,
    );
    for sx in [-1.0, 1.0] {
        let [hip, kn, hk, sh, el, wrr] = legs[sx];
        for (a, b, r0, r1, n, ll) in [
            (hip + v(0.0, 0.5, 0.4), kn, 1.5, 0.95, 6, 1.7),
            (kn, hk, 0.9, 0.6, 5, 1.3),
            (sh, el, 1.15, 0.75, 4, 1.4),
            (el, wrr, 0.75, 0.5, 5, 1.2),
        ] {
            let w = (b - a).unit();
            let u = w.cross(v(0.0, 0.0, 1.0)).unit();
            let vvv = u.cross(w);
            for i in 0..n {
                let t = (i as f64 + 0.4) / n as f64;
                for j in 0..9 {
                    let q = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 9.0;
                    let o = u * q.cos() + vvv * q.sin();
                    if (o[0] * sx) < -0.35 {
                        // inside of the leg stays sleek
                        continue;
                    }
                    let r = r0 + (r1 - r0) * t;
                    let c = a + (b - a) * t;
                    let p = sleek.surface_point(c, o, 2.6);
                    let p = p.map_or(c + o * r, |p| p);
                    let d = (w + o * 0.2 + down * 0.15).unit();
                    f.add(
                        lock(
                            cfg,
                            p - o * 0.12,
                            d,
                            ll * rng.uniform(0.8, 1.2),
                            0.42,
                            d.cross(o),
                            (w + down * 0.5 - o * 0.1).unit(),
                            0.25,
                            6,
                            0.05,
                        ),
                        0.1,
                    );
                }
            }
        }
    }
    for (i, t) in linspace(0.06, 0.86, 21).enumerate() {
        // tail
        let Station { c, s: ss, u: uu, t: tt, r } = tl.station(t);
        for j in 0..6 {
            let q = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 6.0;
            let o = uu * q.cos() + ss * q.sin();
            let d = (tt + o * 0.28).unit();
            f.add(
                lock(
                    cfg,
                    c + o * (r[0] - 0.12),
                    d,
                    1.6 * rng.uniform(0.85, 1.2),
                    0.42,
                    d.cross(o),
                    (tt + down * 0.25 + o * 0.05).unit(),
                    0.27,
                    6,
                    0.05,
                ),
                0.1,
            );
        }
    }
    // spines: the wet clumps standing along the back and up the tail root
    for (lf, ts, l0, tail) in [
        (&neck, linspace(0.85, 0.25, 4).collect::<Vec<_>>(), 2.0, false),
        (&barrel, linspace(0.78, 0.12, 9).collect::<Vec<_>>(), 2.5, false),
        (&tl, linspace(0.12, 0.4, 5).collect::<Vec<_>>(), 1.7, true),
    ] {
        for (i, t) in ts.iter().copied().enumerate() {
            let Station { c, u: uu, t: tt, r, .. } = lf.station(t);
            let bk = if tail { tt } else { -tt };
            let oo = if tail { v(0.0, 1.0, 0.2) } else { uu };
            let oo = (oo - tt * oo.dot(tt)).unit();
            for off in if i % 2 == 1 { vec![0.0] } else { vec![-0.75, 0.75] } {
                let s1 = tt.cross(oo);
                let o = (oo + s1 * off * 0.7).unit();
                f.add(
                    lock(
                        cfg,
                        c + o * (r[1] - 0.3),
                        (bk * 0.65 + o).unit(),
                        l0 * rng.uniform(0.85, 1.15),
                        0.62,
                        bk,
                        (bk * 1.1 + o * 0.35).unit(),
                        0.36,
                        8,
                        0.0,
                    ),
                    0.18,
                );
            }
        }
    }
    // the shore's company
    tlaloc(cfg, &mut f, vv, -6.2, 6.0, land.top(-6.2, 6.0) + 2.2, 24.0);
    let (ax, ay) = (8.0, -4.9); // the drowned man's arm
    let (w0, w1) = (vv(ax + 0.6, ay - 0.5, -0.3), vv(ax - 0.1, ay + 0.1, 3.9));
    f.add(Cone(w0, w1, 0.95, 0.66), 0.35);
    f.add(ell(w0 + v(0.0, 0.0, 0.4), w0 + (w1 - w0) * 0.75, 0.98, 1.02, 0.6), 0.3);
    let mm = (w1 - w0).unit();
    for t in [0.74, 0.86] {
        // bead bracelet
        let (c, u) = (w0 + (w1 - w0) * t, mm.cross(v(0.0, 1.0, 0.0)).unit());
        let vvv = mm.cross(u);
        for j in 0..9 {
            let q = 2.0 * PI * j as f64 / 9.0;
            f.add(Sphere(c + (u * q.cos() + vvv * q.sin()) * 0.76, 0.29), 0.04);
        }
    }
    hand(&mut f, w1, v(-0.28, 0.12, 1.0), v(0.75, -0.65, 0.0), 0.72, -1.0, v(-6.0, 26.0, 30.0), 1.7, cfg.pick(0.31, 0.45), false);
    fish(cfg, &mut f, vv, 8.0, 2.2);
    f.add(rock(vv(-6.9, -7.0, 0.7), v(1.7, 1.5, 0.75), 21), 0.12);
    frog(cfg, &mut f, &Local { c: vv(-6.9, -6.9, 1.25), r: rot(0.0, 0.0, 25.0), s: 0.95 });
    // reeds
    for (x, y, h, lean) in [(6.1, 7.1, 8.6, 0.2), (7.3, 6.1, 6.6, 0.3), (5.1, 8.1, 7.2, 0.0)] {
        let (a, b) = (vv(x, y, 0.2), vv(x + lean, y + 0.4, h));
        f.add(Cone(a, b, cfg.pick(0.45, 0.58), cfg.pick(0.45, 0.55)), 0.1);
        let d = (b - a).unit();
        f.add(Cone(b - d * 2.2, b - d * 0.5, 0.72, 0.66), 0.05);
    }
    for i in 0..9 {
        let q = 2.4 * i as f64;
        let o = v(q.cos(), q.sin(), 0.0);
        let p = vv(6.2, 7.0, 0.4) + o * (0.5 + 0.1 * i as f64);
        let o = o - v(0.65, 0.7, 0.0) * (1.05 * (0.65 * o[0] + 0.7 * o[1])).max(0.0); // lean in from the rim
        f.add(
            lock(
                cfg,
                p,
                o * 0.25 + v(0.0, 0.0, 1.0),
                rng.uniform(4.0, 6.2),
                0.42,
                v(-o[1], o[0], 0.0),
                o * 0.9 + v(0.0, 0.0, 0.6),
                cfg.pick(0.35, 0.56),
                9,
                0.02,
            ),
            0.08,
        );
    }
    let hl = Local { c: vv(0.55, -6.5, 7.35), r: rot(0.0, 0.0, 14.0) * rot(8.0, 0.0, 0.0) * rot(0.0, 5.0, 0.0), s: 1.02 };
    head(cfg, &mut f, &hl);
    if !cfg.fdm {
        drip(&mut f, hl.p(v(0.1, -3.0, -3.0)), 0.7);
        drip(&mut f, tips[1] + v(0.0, 0.0, -0.2), 0.8);
        drip(&mut f, tips[3] + v(0.0, 0.0, -0.2), 0.6);
    }
    f.map(|_, d| d - cfg.pick(0.0, 0.085));
    f.map(|p, d| d.max((hh - 0.55 - p[2]).max(if p[2] < hh + 1.0 { p[0].hypot(p[1]) - (r_top - 0.2) } else { -9.0 })));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (rr - 0.25)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    // fill pockets of air sealed in under the locks
    f.fill_voids();
    let head_top = hl.p(v(0.0, -0.2, 1.2))[2] - hh;
    let m = largest(f.to_solid()?);
    // merge the flat facets; keeps within the Medium triangle range
    figure(bevel_base(diam, cfg).union(&m.simplify(0.006)), &[("head_top", head_top)])
}
