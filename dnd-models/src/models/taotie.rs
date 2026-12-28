//! Taotie, Large, 50 mm base: the glutton of Chinese myth, whose mask is cast on bronze ritual vessels: raised
//! eyes, curled horns, a central flange and no lower jaw. The Lüshi Chunqiu says the taotie on the Zhou bronzes
//! has a head but no body: it was devouring a man, and before it could swallow him the harm reached its own body.
//! Here the mask has come alive at that moment, dragging itself over a temple floor on two clawed forelegs with
//! the man half down its throat and its own neck ending in a torn stump.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord as lcord;
use crate::kits::monster::loft::lock;
use crate::kits::monster::mushhushshu::Swept;
use crate::kits::monster::mushhushshu::scale_height;
use crate::kits::parts::Drum;
use crate::mesh::no_specks;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SKULL: [(f64, f64, f64, f64, f64); 7] = [
    (-5.0, 11.4, 6.2, 5.2, 4.0),
    (-2.6, 11.6, 8.0, 6.8, 5.6),
    (1.2, 10.8, 8.9, 7.6, 7.2),
    (5.2, 9.2, 8.2, 7.0, 7.4),
    (9.0, 7.4, 6.5, 5.7, 6.2),
    (12.4, 5.9, 5.0, 4.6, 5.0),
    (15.4, 5.0, 4.2, 4.0, 4.3),
];
const SPIRAL: [[f64; 2]; 8] =
    [[-0.37, -0.37], [0.37, -0.37], [0.37, 0.37], [-0.37, 0.37], [-0.37, -0.12], [0.12, -0.12], [0.12, 0.12], [-0.1, 0.12]];
const SPIRAL_FDM: [[f64; 2]; 6] = [[-0.33, -0.33], [0.33, -0.33], [0.33, 0.33], [-0.33, 0.33], [-0.33, 0.0], [0.0, 0.0]];
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    top: f64,
}

/// `loft.cord`, never thinner than 1.1 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> impl Prim + 'static {
    lcord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

/// Relief 0..1 of square spirals, one to each unit cell of (a, b), mirrored from cell to cell.
fn spiral_relief(cfg: &Cfg, a: f64, b: f64) -> f64 {
    let (ia, ib) = (a.floor(), b.floor());
    let (u, vv) = (a - ia - 0.5, b - ib - 0.5);
    let u = if modulo(ia, 2.0) == 0.0 { u } else { -u };
    let vv = if modulo(ib, 2.0) == 0.0 { vv } else { -vv };
    let path: &[[f64; 2]] = if cfg.fdm { &SPIRAL_FDM } else { &SPIRAL };
    let mut d: f64 = 9.0;
    for (p, q) in path[..path.len() - 1].iter().copied().zip(path[1..].iter().copied()) {
        let e = [q[0] - p[0], q[1] - p[1]];
        let t = (((u - p[0]) * e[0] + (vv - p[1]) * e[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(0.0, 1.0);
        d = d.min((u - p[0] - e[0] * t).abs().max((vv - p[1] - e[1] * t).abs()));
    }
    let w = cfg.pick(0.07, 0.1);
    1.0 - smoothstep(w, w + 0.055, d)
}

/// Swept form with thunder-pattern spirals (or scales) raised on it, n_round to the circumference.
struct Bronze {
    form: Swept,
    cfg: Cfg,
    n_round: f64,
    amp: f64,
    scales: bool,
    split: f64,
}

impl Bronze {
    fn new(cfg: &Cfg, rows: &[[f64; 6]], dorsal: V3, n_round: f64, amp: f64, scales: bool) -> Bronze {
        let form = Swept::new(rows, Some(dorsal));
        // from the row of panels where the form grows narrow, half as many panels, twice as large
        let last = form.len[form.len.len() - 1];
        let thin =
            (0..form.r.len()).find(|&i| (form.r[i][0] + form.r[i][1] + form.r[i][2]) / 3.0 < 6.2 && form.len[i] > 0.4 * last);
        let split = thin.map_or(1e6, |i| 2.0 * (form.turns[i] * n_round / (4.0 * PI)).round_ties_even());
        Bronze { form, cfg: *cfg, n_round, amp, scales, split }
    }
}

impl Prim for Bronze {
    fn bbox(&self) -> (V3, V3) {
        self.form.bbox()
    }
    fn pad(&self) -> f64 {
        self.amp
    }
    fn at(&self, p: V3) -> f64 {
        let f = &self.form;
        let (d, j, th) = f.coords(p);
        if d.abs() >= 1.2 {
            return d;
        }
        let t = f.turns[j] + (p - f.c[j]).dot(f.t[j]) / ((f.r[j][0] + f.r[j][1] + f.r[j][2]) / 3.0);
        let h = if self.scales {
            scale_height(t, th, self.n_round, 0.0)
        } else {
            let q = self.n_round / (2.0 * PI);
            let (a, b) = (t * q, th * q);
            let big = a > self.split;
            spiral_relief(&self.cfg, if big { (a - self.split) / 2.0 } else { a }, if big { b / 2.0 } else { b })
        };
        d - self.amp * h
    }
}

/// Cord through local points.
fn volute(cfg: &Cfg, pp: &dyn Fn(V3) -> V3, pts: &[V3], rs: &[f64], k: f64) -> Op {
    add(cord(cfg, &pts.iter().copied().map(|p| pp(p)).collect::<Vec<_>>(), rs), k)
}

/// Raised round spiral cast on the ellipsoid (c, rad), centred where `look` leaves it.
fn cheek_spiral(cfg: &Cfg, p: &dyn Fn(V3) -> V3, c: V3, rad: V3, look: V3, size: f64, s: f64) -> Op {
    let (c, rad) = (c, rad);
    let (u, vv, w) = frame(look, UP);
    let mut pts: Vec<V3> = Vec::new();
    for q in linspace(0.0, 1.0, 15) {
        let (a, r) = (s * (0.6 + q * 3.3 * PI), size * (0.12 + 0.88 * q));
        let o = (w + (u * a.cos() + vv * a.sin()) * r).unit();
        pts.push(p(c + o / o.zip(rad, |a, b| a / b).len()));
    }
    let r = cfg.pick(0.27, 0.34);
    add(lcord(&pts, &vec![r; 15]), 0.1)
}

/// Returns (masses, details, skull form) of the mask; local frame: faces -Y, z = 0 on the floor.
fn head_ops(cfg: &Cfg, cc: V3, rr: M3) -> (Vec<Op>, Vec<Op>, Swept) {
    let pp = |q: V3| cc + rr * q;
    let ee = |q: V3, rad: V3, rr2: Option<M3>| {
        Ellipsoid(
            pp(q),
            rad,
            match rr2 {
                Some(rr2) => rr * rr2,
                None => rr,
            },
        )
    };
    let skull = Bronze::new(
        cfg,
        &SKULL
            .iter()
            .copied()
            .map(|(y, z, a, b, c)| {
                let q0 = pp(v(0.0, y, z));
                [q0[0], q0[1], q0[2], a, b, c]
            })
            .collect::<Vec<_>>(),
        rr * v(0.0, 0.0, 1.0),
        cfg.choose(16, 12) as f64,
        cfg.pick(0.34, 0.36),
        false,
    );
    let form = skull.form.clone();
    let mut b = vec![add(skull, 0.0)];
    b.push(add(ee(v(0.0, -7.0, 13.6), v(5.6, 2.2, 2.6), None), 0.8));
    b.push(add(ee(v(0.0, -8.2, 9.2), v(4.4, 3.4, 2.9), None), 1.0));
    b.push(add(ee(v(0.0, -7.4, 7.0), v(6.0, 3.6, 1.9), None), 0.8));
    for s in [-1.0, 1.0] {
        b.push(add(ee(v(s * 6.2, -4.6, 9.0), v(2.6, 3.0, 3.2), None), 0.8));
        b.push(add(ee(v(s * 6.5, -2.8, 4.6), v(2.4, 3.6, 4.4), Some(rot(0.0, s * 8.0, 0.0))), 1.0));
    }
    b.push(sub(ee(v(0.0, -7.2, 2.6), v(4.7, 8.2, 4.5), None), 0.5)); // the maw, open to the floor: no lower jaw
    let mut d: Vec<Op> = Vec::new();
    // nose: broad bulb, wrinkled bridge, flared nostrils
    d.push(add(ee(v(0.0, -11.0, 9.3), v(1.6, 1.4, 1.35), None), 0.5));
    for (z, w) in [(10.9, 1.9), (11.9, 1.7), (12.9, 1.5)] {
        d.push(volute(
            cfg,
            &pp,
            &[
                v(-w, -9.6 + (z - 10.9) * 0.55, z + 0.35),
                v(0.0, -10.7 + (z - 10.9) * 0.7, z),
                v(w, -9.6 + (z - 10.9) * 0.55, z + 0.35),
            ],
            &[0.3, 0.48, 0.3],
            0.2,
        ));
    }
    for s in [-1.0, 1.0] {
        d.push(volute(
            cfg,
            &pp,
            &[
                v(s * 0.7, -11.9, 8.5),
                v(s * 1.9, -11.9, 8.3),
                v(s * 2.8, -11.0, 9.0),
                v(s * 2.3, -11.0, 10.1),
                v(s * 1.4, -11.4, 10.0),
            ],
            &[0.45, 0.6, 0.65, 0.5, 0.42],
            0.15,
        ));
        d.push(sub(ee(v(s * 1.55, -12.1, 9.2), v(0.55, 0.9, 0.5), None), 0.1));
        // eyes: a bulging ball in a raised almond rim, the inner corner drawn down
        let e = v(s * 4.1, -8.5, 11.7);
        d.push(sub(Sphere(pp(e + v(0.0, -0.6, 0.0)), 2.0), 0.25));
        d.push(add(Sphere(pp(e), 1.85), 0.05));
        let rim = [(-2.9, -1.2, -1.7), (-1.7, -0.9, 0.6), (0.0, -0.7, 1.85), (1.9, 0.5, 1.1), (3.1, 1.7, 0.4)]
            .into_iter()
            .map(|q| e + v(q.0, q.1, q.2).zip(v(s, 1.0, 1.0), |a, b| a * b))
            .collect::<Vec<_>>();
        d.push(volute(cfg, &pp, &rim, &[0.32, 0.5, 0.62, 0.55, 0.32], 0.15));
        let rim = [(-2.9, -1.2, -1.7), (-1.3, -1.1, -1.45), (0.3, -0.8, -1.8), (1.9, 0.4, -1.0), (3.1, 1.7, 0.4)]
            .into_iter()
            .map(|q| e + v(q.0, q.1, q.2).zip(v(s, 1.0, 1.0), |a, b| a * b))
            .collect::<Vec<_>>();
        d.push(volute(cfg, &pp, &rim, &[0.32, 0.42, 0.5, 0.45, 0.32], 0.15));
        let look = v(-s * 0.12, -1.0, -0.12).unit();
        d.push(add(Ring(pp(e + look * 1.68), (rr * look).unit(), 0.82, cfg.pick(0.2, 0.3)), 0.05));
        d.push(sub(Sphere(pp(e + look * 1.95), 0.55), 0.05));
        // brow: thick, knotted at the root, ending in a volute beside the eye
        d.push(volute(
            cfg,
            &pp,
            &[
                v(s * 0.9, -9.7, 13.5),
                v(s * 2.6, -9.6, 14.7),
                v(s * 5.0, -8.5, 15.4),
                v(s * 7.4, -6.4, 15.0),
                v(s * 8.7, -4.7, 13.5),
                v(s * 8.5, -4.9, 11.9),
                v(s * 7.4, -5.9, 11.9),
                v(s * 7.2, -6.1, 13.0),
            ],
            &[0.95, 1.05, 1.05, 0.95, 0.8, 0.66, 0.55, 0.5],
            0.25,
        ));
        d.push(volute(
            cfg,
            &pp,
            &[v(s * 1.5, -8.8, 15.2), v(s * 3.4, -8.0, 16.4), v(s * 5.4, -6.6, 16.8)],
            &[0.4, 0.55, 0.35],
            0.2,
        ));
        // upper lip: out from under the nose, over the fangs, down the jowl and out into a scroll
        d.push(volute(
            cfg,
            &pp,
            &[
                v(0.0, -11.3, 7.0),
                v(s * 1.8, -11.2, 6.7),
                v(s * 3.9, -9.9, 6.6),
                v(s * 5.5, -8.2, 5.6),
                v(s * 6.0, -7.2, 3.6),
                v(s * 6.8, -6.8, 1.7),
                v(s * 8.7, -5.7, 1.3),
                v(s * 9.9, -4.6, 2.7),
                v(s * 9.3, -5.1, 4.2),
                v(s * 8.1, -6.0, 3.8),
            ],
            &[0.7, 0.85, 0.92, 0.95, 0.9, 0.95, 0.9, 0.78, 0.62, 0.5],
            0.25,
        ));
        d.push(volute(
            cfg,
            &pp,
            &[v(s * 3.4, -11.0, 8.6), v(s * 5.0, -9.3, 8.5), v(s * 6.8, -7.4, 7.2), v(s * 8.0, -5.6, 6.2)],
            &[0.35, 0.5, 0.5, 0.3],
            0.2,
        )); // snarl fold
        d.push(cheek_spiral(cfg, &pp, v(s * 6.2, -4.6, 9.0), v(2.75, 3.15, 3.35), v(s * 1.0, -0.75, -0.02), 0.75, s));
        d.push(cheek_spiral(cfg, &pp, v(s * 6.5, -2.8, 4.6), v(2.5, 3.7, 4.5), v(s * 1.0, -0.3, 0.0), 0.7, -s));
        // fangs and teeth
        d.push(volute(
            cfg,
            &pp,
            &[v(s * 3.7, -9.7, 6.4), v(s * 4.0, -10.6, 4.4), v(s * 3.7, -10.5, 2.4), v(s * 3.2, -10.0, 1.0)],
            &[0.95, 0.82, 0.58, cfg.r_feature(0.28)],
            0.12,
        ));
        d.push(volute(
            cfg,
            &pp,
            &[v(s * 5.2, -7.8, 4.6), v(s * 5.0, -8.7, 3.2), v(s * 4.6, -8.9, 1.9)],
            &[0.7, 0.56, cfg.r_feature(0.28)],
            0.1,
        ));
        for (x, l) in [(0.55, 1.5), (1.6, 1.7), (2.6, 1.6)] {
            let y = -11.0 + 0.1 * x * x;
            d.push(add(Cone(pp(v(s * x, y, 6.4)), pp(v(s * x, y - 0.1, 6.3 - l)), 0.52, cfg.r_feature(0.26)), 0.06));
        }
        // volute horns
        let hp = vec![
            v(s * 5.0, -2.2, 16.0),
            v(s * 8.4, -2.6, 18.2),
            v(s * 11.8, -3.6, 20.2),
            v(s * 13.9, -5.0, 23.2),
            v(s * 13.2, -6.4, 26.4),
            v(s * 10.4, -7.2, 27.8),
            v(s * 8.0, -7.2, 26.2),
            v(s * 8.2, -7.0, 23.9),
            v(s * 9.9, -7.0, 23.5),
        ];
        let horn = Swept::new(
            &hp.iter()
                .copied()
                .zip([2.5, 2.2, 1.95, 1.72, 1.48, 1.22, 0.98, 0.78, 0.6])
                .map(|(p, r)| {
                    let q0 = pp(p);
                    [q0[0], q0[1], q0[2], r, r, r]
                })
                .collect::<Vec<_>>(),
            Some(rr * v(0.0, -1.0, 0.0)),
        );
        let horn_at = horn.clone();
        d.push(add(horn, 0.5));
        let l = horn_at.len[horn_at.len.len() - 1];
        for q in common::arange(3.6, l * 0.93, cfg.pick(1.75, 2.3)) {
            // raised rings, closer toward the tip
            let i = nearest_length(&horn_at, q);
            d.push(add(Ring(horn_at.c[i], horn_at.t[i], horn_at.r[i][0] * 0.96, cfg.pick(0.3, 0.34)), 0.12));
        }
        // leaf ears with a hollow inside
        let (a, m, t) = (v(s * 7.8, -1.0, 12.8), v(s * 10.6, -1.8, 13.4), v(s * 14.2, -1.4, 12.4));
        d.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(a);
                        [q0[0], q0[1], q0[2], 0.6, 1.0, 1.0]
                    },
                    {
                        let q0 = pp(m);
                        [q0[0], q0[1], q0[2], 0.6, 1.8, 1.7]
                    },
                    {
                        let q0 = pp((m + t) / 2.0);
                        [q0[0], q0[1], q0[2], 0.55, 1.35, 1.3]
                    },
                    {
                        let q0 = pp(t);
                        [q0[0], q0[1], q0[2], cfg.r_feature(0.36), cfg.r_feature(0.4), cfg.r_feature(0.4)]
                    },
                ],
                Some(rr * v(0.0, 0.0, 1.0)),
                14,
            )
            .blade(0.0),
            0.3,
        ));
        d.push(sub(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(v(s * 9.2, -2.75, 13.1));
                        [q0[0], q0[1], q0[2], 0.3, 0.5, 0.5]
                    },
                    {
                        let q0 = pp(v(s * 11.0, -2.9, 13.3));
                        [q0[0], q0[1], q0[2], 0.35, 0.95, 0.9]
                    },
                    {
                        let q0 = pp(v(s * 12.8, -2.6, 12.9));
                        [q0[0], q0[1], q0[2], 0.25, 0.35, 0.35]
                    },
                ],
                Some(rr * v(0.0, 0.0, 1.0)),
                14,
            )
            .blade(0.0),
            0.1,
        ));
    }
    // hooked flanges, from the nose over the crown and down the nape
    let tf = cfg.pick(0.42, 0.56);
    for (y, z, dy, dz, l) in [
        (-9.6, 13.6, -0.75, 0.65, 1.5),
        (-8.7, 15.6, -0.5, 0.85, 1.9),
        (-6.6, 17.0, -0.3, 0.95, 2.2),
        (-3.9, 18.0, -0.1, 1.0, 2.4),
        (-1.0, 18.4, 0.05, 1.0, 2.6),
        (2.0, 18.0, 0.2, 1.0, 2.6),
        (4.9, 16.4, 0.4, 0.9, 2.5),
        (7.5, 14.1, 0.5, 0.85, 2.3),
        (9.9, 11.9, 0.5, 0.85, 2.1),
        (12.2, 10.3, 0.4, 0.9, 1.8),
        (14.4, 9.1, 0.35, 0.95, 1.5),
    ] {
        let (o, up) = (v(0.0, y, z), v(0.0, dy, dz).unit());
        let back = v(0.0, up[2], -up[1]); // along the ridge, to the rear
        d.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(o - up * 0.9);
                        [q0[0], q0[1], q0[2], tf, 1.25, 1.1]
                    },
                    {
                        let q0 = pp(o + up * 0.45 * l);
                        [q0[0], q0[1], q0[2], tf, 1.1, 0.95]
                    },
                    {
                        let q0 = pp(o + up * 0.85 * l + back * 0.7);
                        [q0[0], q0[1], q0[2], tf, 0.75, 0.6]
                    },
                    {
                        let q0 = pp(o + up * l + back * 1.6);
                        [q0[0], q0[1], q0[2], tf, 0.42, 0.42]
                    },
                ],
                Some(rr * back),
                14,
            )
            .blade(0.0),
            0.12,
        ));
    }
    (b, d, form)
}

/// The sample of the line at `length` mm along it.
fn nearest_length(form: &Swept, length: f64) -> usize {
    (0..form.len.len()).min_by(|&a, &b| (form.len[a] - length).abs().total_cmp(&(form.len[b] - length).abs())).unwrap_or(0)
}

/// Hooked locks in two rings behind the ears and jowls.
fn mane_ops(cfg: &Cfg, skull: &Swept) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let mut rng = Rng::new(11);
    for (ring, (y, l, n)) in [(3.4, 5.0, 7), (7.6, 4.4, 6)].into_iter().enumerate() {
        let i = nearest_length(skull, y + 5.0);
        for s in [-1.0, 1.0] {
            for a in linspace(24.0, 128.0, n).map(|t| t + 6.0 * ring as f64) {
                let t = a.to_radians();
                let ss = skull.s[i] * (if skull.s[i][0] * s > 0.0 { 1.0 } else { -1.0 });
                let (u, tt, r) = (skull.u[i], skull.t[i], skull.r[i]);
                let o = ss * t.sin() + u * t.cos();
                let q = skull.c[i] + ss * t.sin() * r[0] * 0.93 + u * t.cos() * (if a < 90.0 { r[1] } else { r[2] }) * 0.93;
                let side = tt.cross(o).unit();
                ops.push(add(
                    lock(
                        cfg,
                        q,
                        (o * 0.75 + tt).unit(),
                        l * rng.uniform(0.9, 1.15),
                        0.85,
                        side,
                        tt * 0.9 + o * 0.5,
                        0.52,
                        11,
                        0.14 * (-1.0_f64).powf((a as usize) as f64) * s,
                    ),
                    0.15,
                ));
            }
        }
    }
    ops
}

/// Torn end of the neck: hollow throat, ragged hide, trailing vertebrae.
fn stump_ops(cfg: &Cfg, c: V3, r: M3) -> Vec<Op> {
    let pp = |q: V3| c + r * q;
    let (y0, z0) = (16.0, 4.9);
    let mut ops = vec![sub(Ellipsoid(pp(v(0.0, y0 + 3.8, z0)), v(3.15, 4.3, 3.05), r), 0.2)];
    let mut rng = Rng::new(5);
    let n = cfg.choose(13, 10);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let o = v(a.sin(), 0.0, a.cos());
        let q = v(0.0, y0 - 0.6, z0) + o.zip(v(3.9, 0.0, 3.7), |a, b| a * b);
        ops.push(add(
            lock(
                cfg,
                pp(q),
                r * (v(0.0, 1.0, 0.0) + o * 0.1),
                rng.uniform(2.6, 4.4),
                1.05,
                r * o.cross(v(0.0, 1.0, 0.0)),
                r * (v(0.0, 0.8, 0.0) + o * rng.uniform(-0.2, 0.9)),
                0.62,
                11,
                0.1,
            ),
            0.2,
        ));
    }
    let sp = vec![v(0.0, 13.4, 5.6), v(0.1, 15.6, 5.3), v(0.4, 17.5, 4.5), v(0.9, 19.2, 3.3), v(1.6, 20.7, 2.0)];
    ops.push(add(cord(cfg, &sp.iter().copied().map(|p| pp(p)).collect::<Vec<_>>(), &[1.0, 0.9, 0.8, 0.7, 0.6]), 0.0));
    for (i, p) in sp[1..].iter().copied().enumerate() {
        let k = 1.0 - 0.13 * i as f64;
        let t = (sp[i + 1] - sp[i]).unit();
        let up = v(1.0, 0.0, 0.0).cross(t).unit();
        ops.push(add(Ellipsoid(pp(p), v(1.35 * k, 0.75 * k, 1.2 * k), r * rot(-20.0 - 10.0 * i as f64, 0.0, 0.0)), 0.12));
        ops.push(add(Cone(pp(p), pp(p + up * 2.0 * k + t * 0.5), 0.6 * k, cfg.r_feature(0.34)), 0.12));
        for s in [-1.0, 1.0] {
            ops.push(add(Cone(pp(p), pp(p + v(s * 2.0 * k, 0.3, 0.1)), 0.55 * k, cfg.r_feature(0.34)), 0.12));
        }
    }
    ops
}

/// Clawed foot; c: middle of the paw's back. drop(i): how far below c each claw tip comes down.
fn paw_ops(cfg: &Cfg, c: V3, yaw: f64, drop: &dyn Fn(usize) -> f64) -> Vec<Op> {
    let rr = rot(0.0, 0.0, yaw);
    let p = |q: V3| c + rr * q;
    let mut ops = vec![add(Ellipsoid(p(v(0.0, 0.0, 0.0)), v(2.2, 2.1, 1.25), rr), 0.6)];
    for (i, a) in [-40.0_f64, -13.0, 14.0, 42.0].into_iter().enumerate() {
        let u = [a.to_radians().sin(), -a.to_radians().cos()];
        let l = [3.3, 3.9, 3.9, 3.3][i];
        let z = -drop(i);
        let q = |r: f64, h: f64| p(v(u[0] * r, u[1] * r, h));
        ops.push(add(cord(cfg, &[q(0.9, 0.1), q(l * 0.62, 0.65), q(l, z * 0.5 + 0.15)], &[0.95, 0.92, 0.75]), 0.2));
        ops.push(add(Ellipsoid(q(l * 0.62, 0.95), v(0.72, 0.72, 0.55), rr), 0.15));
        ops.push(add(
            cord(
                cfg,
                &[q(l - 0.2, z * 0.5 + 0.3), q(l + 1.2, z * 0.5 + 0.35), q(l + 2.1, z)],
                &[0.62, 0.52, cfg.r_feature(0.28)],
            ),
            0.06,
        ));
    }
    ops.push(add(
        cord(
            cfg,
            &[
                p(v(1.4 * (if yaw < 0.0 { 1.0 } else { -1.0 }), 0.8, 0.1)),
                p(v(2.7 * (if yaw < 0.0 { 1.0 } else { -1.0 }), 0.2, 0.1)),
                p(v(3.1 * (if yaw < 0.0 { 1.0 } else { -1.0 }), -0.7, -0.8)),
            ],
            &[0.7, 0.55, cfg.r_feature(0.3)],
        ),
        0.15,
    ));
    ops
}

fn leg_ops(cfg: &Cfg, pts: &[V3], rs: &[f64], h: f64) -> Vec<Op> {
    let pts = pts.iter().copied().map(|p| p + v(0.0, 0.0, h)).collect::<Vec<_>>();
    let leg = Bronze::new(
        cfg,
        &pts.iter().copied().zip(rs.iter().copied()).map(|(p, a)| [p[0], p[1], p[2], a, a * 1.05, a]).collect::<Vec<_>>(),
        v(0.0, 0.4, 1.0),
        cfg.choose(11, 8) as f64,
        cfg.pick(0.3, 0.32),
        true,
    );
    let mut ops = vec![add(leg, 0.7)];
    let e = pts[2];
    let out = v(e[0].signum(), 1.4, 0.5).unit();
    for (k, (dz, l)) in [(0.9, 3.0), (-0.8, 3.4), (-2.3, 2.6)].into_iter().enumerate() {
        // flame-shaped locks at the elbow
        let q = e + v(0.0, 0.4, dz) + out * 0.9;
        ops.push(add(lock(cfg, q, out, l, 0.7, v(0.0, 0.0, 1.0), out + v(0.0, 0.2, 0.9 - 0.3 * k as f64), 0.45, 11, 0.1), 0.15));
    }
    ops.insert(1, add(Ellipsoid(pts[0] + v(0.0, 0.0, 0.3), v(2.6, 3.2, 3.2), M3::ID), 0.7));
    ops
}

/// The man it is swallowing: belly down out of the maw, one hand clawing the floor, one braced.
fn man_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let z = |q: V3| v(q[0], q[1], q[2] + h);
    let mut ops = vec![add(
        Loft::new(
            &vec![
                {
                    let q0 = z(v(0.2, -5.0, 3.2));
                    [q0[0], q0[1], q0[2], 2.5, 1.6, 2.0]
                },
                {
                    let q0 = z(v(0.4, -8.6, 3.0));
                    [q0[0], q0[1], q0[2], 2.2, 1.45, 1.7]
                },
                {
                    let q0 = z(v(0.7, -11.6, 2.9));
                    [q0[0], q0[1], q0[2], 2.6, 1.5, 1.6]
                },
                {
                    let q0 = z(v(1.0, -14.0, 3.3));
                    [q0[0], q0[1], q0[2], 2.7, 1.25, 1.4]
                },
                {
                    let q0 = z(v(1.1, -15.2, 3.6));
                    [q0[0], q0[1], q0[2], 1.7, 1.0, 1.1]
                },
            ],
            Some(v(0.0, 0.0, 1.0)),
            14,
        ),
        0.0,
    )];
    for y in [-9.2, -10.6, -12.2] {
        // folds dragged toward the maw
        for s in [-1.0, 1.0] {
            ops.push(add(
                cord(
                    cfg,
                    &[z(v(0.6 + s * 2.5, y - 1.6, 3.2)), z(v(0.5 + s * 1.5, y - 0.2, 4.3)), z(v(0.4 + s * 0.3, y + 1.4, 4.55))],
                    &[0.26, 0.34, 0.26],
                ),
                0.15,
            ));
        }
    }
    ops.push(add(cord(cfg, &[z(v(-1.8, -8.6, 3.9)), z(v(0.4, -8.7, 4.65)), z(v(2.6, -8.6, 3.9))], &[0.45, 0.5, 0.45]), 0.1)); // sash
    // head, thrown up and screaming; crossed collar
    let (c, r) = (z(v(1.2, -17.2, 5.3)), rot(-16.0, 6.0, 10.0));
    let p = |q: V3| c + r * q;
    let e = |q: V3, rad: V3| Ellipsoid(p(q), rad, r);
    ops.push(add(Cone(z(v(1.1, -14.6, 3.7)), p(v(0.0, 0.5, -0.8)), 1.0, 0.95), 0.3));
    ops.push(add(cord(cfg, &[p(v(-1.5, 1.4, -1.3)), p(v(-1.1, -0.4, -2.2)), p(v(0.5, -1.1, -2.6))], &[0.4, 0.42, 0.36]), 0.1));
    ops.push(add(cord(cfg, &[p(v(1.5, 1.4, -1.3)), p(v(1.1, -0.4, -2.2)), p(v(-0.4, -1.1, -2.7))], &[0.4, 0.42, 0.36]), 0.1));
    ops.push(add(e(v(0.0, 0.1, 0.45), v(1.5, 1.7, 1.55)), 0.15));
    ops.push(add(e(v(0.0, -0.65, -0.75), v(1.1, 1.05, 1.3)), 0.35));
    for s in [-1.0, 1.0] {
        ops.push(sub(e(v(s * 0.6, -1.65, 0.2), v(0.42, 0.4, 0.34)), 0.1));
        ops.push(add(Sphere(p(v(s * 0.6, -1.3, 0.17)), 0.3), 0.02));
        ops.push(add(
            cord(cfg, &[p(v(s * 0.2, -1.65, 0.55)), p(v(s * 0.65, -1.6, 0.85)), p(v(s * 1.15, -1.2, 0.55))], &[0.2, 0.24, 0.18]),
            0.08,
        ));
        ops.push(add(e(v(s * 0.75, -1.25, -0.4), v(0.4, 0.35, 0.3)), 0.15));
        ops.push(add(e(v(s * 1.45, 0.1, -0.1), v(0.25, 0.4, 0.55)), 0.08));
    }
    ops.push(add(cord(cfg, &[p(v(0.0, -1.6, 0.45)), p(v(0.0, -2.05, -0.2))], &[0.24, 0.36]), 0.1));
    ops.push(sub(e(v(0.0, -1.65, -1.05), v(0.5, 0.6, 0.48)), 0.06));
    ops.push(add(
        lock(
            cfg,
            p(v(0.0, -1.45, -1.75)),
            r * v(0.0, -0.4, -1.0),
            1.5,
            0.5,
            r * v(1.0, 0.0, 0.0),
            r * v(0.0, 0.3, -1.0),
            0.35,
            11,
            0.1,
        ),
        0.1,
    ));
    for i in 0..9 {
        // hair combed up to a topknot
        let a = (-112.0 + 28.0 * i as f64).to_radians();
        let q = v(1.45 * a.sin(), 0.15 + 1.6 * a.cos(), 0.95 - 0.3 * a.cos());
        ops.push(add(
            cord(cfg, &[p(q), p(v(q[0] * 0.75, 0.2 + (q[1] - 0.2) * 0.75, 1.75)), p(v(0.0, 0.35, 2.15))], &[0.3, 0.36, 0.3]),
            0.08,
        ));
    }
    ops.push(add(Sphere(p(v(0.0, 0.35, 2.6)), 0.72), 0.08));
    ops.push(add(Ring(p(v(0.0, 0.35, 2.15)), r.0[2], 0.55, 0.24), 0.04));
    ops.push(add(Cone(p(v(-1.35, 0.35, 2.55)), p(v(1.35, 0.35, 2.75)), cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.03));
    // arms in wide sleeves, hands
    for (mut sh, mut el, mut wr, hd) in [
        (v(3.0, -14.0, 3.4), v(5.6, -16.0, 3.2), v(6.1, -18.6, 1.5), v(0.1, -1.0, -0.12)),
        (v(-1.0, -14.0, 3.4), v(-3.6, -15.8, 2.5), v(-3.3, -19.0, 1.3), v(0.12, -1.0, -0.12)),
    ] {
        (sh, el, wr) = (z(sh), z(el), z(wr));
        let f = (wr - el).unit();
        ops.push(add(cord(cfg, &[sh, (sh + el) / 2.0 + v(0.0, 0.0, 0.3), el], &[1.2, 1.1, 1.0]), 0.35));
        ops.push(add(
            Loft::new(
                &vec![
                    [el[0], el[1], el[2], 0.95, 0.95, 0.95],
                    {
                        let q0 = el + f * 1.4;
                        [q0[0], q0[1], q0[2], 1.0, 0.95, 1.3]
                    },
                    {
                        let q0 = el + f * 2.3;
                        [q0[0], q0[1], q0[2], 1.05, 0.95, 1.6]
                    },
                ],
                Some(v(0.0, 0.0, 1.0)),
                14,
            )
            .cap(0.3),
            0.3,
        ));
        ops.push(add(Ring(el + f * 2.35 + v(0.0, 0.0, -0.1), f.unit(), 0.98, 0.26), 0.12));
        ops.push(add(Cone(el + f * 1.8, wr, 0.6, 0.52), 0.05));
        let u = hd.unit();
        let si = v(0.0, 0.0, 1.0).cross(u).unit();
        ops.push(add(Ellipsoid(wr + u * 0.7 - v(0.0, 0.0, 0.15), v(0.8, 0.85, 0.42), M3([si, u, si.cross(u)])), 0.15));
        for k in [-1.5, -0.5, 0.5, 1.5] {
            let a = wr + u * 1.2 + si * k * 0.42;
            ops.push(add(
                cord(
                    cfg,
                    &[a, a + u * 0.7 + si * k * 0.18 + v(0.0, 0.0, 0.25), a + u * 1.35 + si * k * 0.28 - v(0.0, 0.0, 0.75)],
                    &[cfg.r_feature(0.3), cfg.r_feature(0.3), cfg.r_feature(0.27)],
                ),
                0.04,
            ));
        }
    }
    ops
}

fn bone(cfg: &Cfg, c: V3, a: f64, l: f64) -> Vec<Op> {
    let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
    let n = v(-d[1], d[0], 0.0);
    let r = cfg.r_haft(0.45);
    let c = c;
    let ops = vec![add(Cone(c - d * l / 2.0, c + d * l / 2.0, r, r), 0.0)];
    {
        let mut all: Vec<Op> = ops;
        all.extend({
            let mut list = Vec::new();
            for e in [-1.0, 1.0] {
                for o in [-1.0, 1.0] {
                    list.push(add(Sphere(c + d * e * l / 2.0 + n * o * 0.42, r + 0.1), 0.12));
                }
            }
            list
        });
        all
    }
}

/// Tripod cauldron on its side, its mouth along ax; spirals and flanges in a band round the bowl.
fn ding_ops(cfg: &Cfg, c: V3, ax: V3) -> Vec<Op> {
    let (u, vv, w) = frame(ax, UP);
    let m = M3([u, vv, w]);
    let p = |q: V3| c + m * q;
    let mut ops = vec![
        add(Ellipsoid(p(v(0.0, 0.0, 0.0)), v(3.9, 3.9, 3.7), m), 0.0),
        add(Drum::new(p(v(0.0, 0.0, -0.2)), p(v(0.0, 0.0, 1.9)), 3.95, 3.95), 0.3),
        sub(Cuboid(p(v(0.0, 0.0, 4.1)), v(5.0, 5.0, 2.0), 0.0, m), 0.05),
        add(Ring(p(v(0.0, 0.0, 1.95)), w, 3.95, cfg.pick(0.42, 0.55)), 0.1),
        sub(Ellipsoid(p(v(0.0, 0.0, 1.2)), cfg.choose(v(3.2, 3.2, 3.6), v(2.9, 2.9, 3.3)), m), 0.1),
        add(Ring(p(v(0.0, 0.0, -1.1)), w, 3.75, cfg.pick(0.24, 0.32)), 0.08),
    ];
    for i in 0..6 {
        // flanges and eye bosses of a small mask band
        let a = PI * i as f64 / 3.0 + 0.3;
        ops.push(add(
            Cuboid(
                p(v(3.95 * a.cos(), 3.95 * a.sin(), 0.4)),
                v(0.5, cfg.pick(0.3, 0.52), 1.1),
                0.1,
                m * rot(0.0, 0.0, a.to_degrees()),
            ),
            0.05,
        ));
        for da in [-0.27, 0.27] {
            ops.push(add(Sphere(p(v(3.9 * (a + da).cos(), 3.9 * (a + da).sin(), 0.6)), cfg.pick(0.45, 0.6)), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        // upright loop handles
        let q = [(-1.0, 1.8), (-1.0, 3.4), (0.0, 4.0), (1.0, 3.4), (1.0, 1.8)]
            .into_iter()
            .map(|(t, z)| p(v(s * 3.9, t * 1.15, z)))
            .collect::<Vec<_>>();
        ops.push(add(cord(cfg, &q, &vec![cfg.r_haft(0.5); 5]), 0.08));
    }
    for i in 0..3 {
        // legs, swelling at the hip and foot
        let a = 2.0 * PI * i as f64 / 3.0 + 0.5;
        let o = [a.cos(), a.sin()];
        let at = |r: f64, z: f64| p(v(o[0] * r, o[1] * r, z));
        ops.push(add(cord(cfg, &[at(2.3, -3.0), at(2.8, -3.8), at(2.8, -5.2), at(2.9, -6.2)], &[1.15, 0.8, 0.66, 0.85]), 0.25));
    }
    ops
}

/// Standing wine beaker: trumpet mouth, flanged knop, spreading foot.
fn gu_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let c = c;
    let z = |h: f64| c + v(0.0, 0.0, h);
    let prof = vec![(0.0, 1.45), (0.8, 1.2), (1.9, 0.85), (2.6, 0.95), (3.3, 0.82), (4.6, 1.05), (5.8, 1.6), (6.5, 2.1)];
    let mut ops = prof
        .iter()
        .copied()
        .zip(prof[1..].iter().copied())
        .map(|((h0, r0), (h1, r1))| add(Drum::new(z(h0), z(h1), r0, r1), 0.12))
        .collect::<Vec<_>>();
    ops.push(sub(Cone(z(5.2), z(7.4), 0.25, cfg.pick(1.95, 1.5)), 0.05));
    ops.push(add(Ring(z(2.6), v(0.0, 0.0, 1.0).unit(), 0.9, 0.3), 0.08));
    for i in 0..4 {
        let a = PI * i as f64 / 2.0 + 0.4;
        ops.push(add(
            Cuboid(
                z(2.6) + v(a.cos() * 1.1, a.sin() * 1.1, 0.0),
                v(0.45, cfg.pick(0.3, 0.52), 0.65),
                0.1,
                rot(0.0, 0.0, a.to_degrees()),
            ),
            0.05,
        ));
    }
    ops
}

/// Bronze bell (zhong), almond in section, with rows of bosses and a shank; its axis along local z.
fn bell_ops(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |q: V3| c + m * q;
    let body = Loft::new(
        &[(-3.4, 2.9, 2.2), (-1.0, 2.6, 2.0), (1.4, 2.3, 1.8), (3.0, 2.0, 1.55)]
            .into_iter()
            .map(|(z, a, b)| {
                let q0 = p(v(0.0, 0.0, z));
                [q0[0], q0[1], q0[2], a, b, b]
            })
            .collect::<Vec<_>>(),
        Some(m.0[1]),
        14,
    )
    .cap(0.25);
    let mut ops = vec![
        add(body, 0.0),
        sub(Ellipsoid(p(v(0.0, 0.0, -4.2)), cfg.choose(v(2.2, 1.55, 3.6), v(1.85, 1.2, 3.2)), m), 0.05),
        add(Cone(p(v(0.0, 0.0, 3.0)), p(v(0.0, 0.0, 6.0)), 0.75, 0.6), 0.15),
        add(Ring(p(v(0.0, 0.0, 4.4)), m.0[2], 0.75, 0.3), 0.06),
        add(Sphere(p(v(0.0, 0.0, 6.0)), 0.78), 0.08),
    ];
    for f in [-1.0, 1.0] {
        for (z, w) in [(0.2, 1.0), (1.5, 0.9), (2.7, 0.8)] {
            for x in [-1.45_f64, -0.72, 0.72, 1.45] {
                let yy = 1.86 - 0.12 * z;
                let y = yy * 0.05_f64.max(1.0 - (x * w / 2.45).powi(2)).sqrt();
                ops.push(add(
                    Cone(
                        p(v(x * w, f * (y - 0.2), z)),
                        p(v(x * w * 1.05, f * (y + 0.35), z)),
                        cfg.pick(0.32, 0.42),
                        cfg.pick(0.3, 0.4),
                    ),
                    0.04,
                ));
            }
        }
        ops.push(add(
            cord(
                cfg,
                &linspace(-2.3, 2.3, 7).map(|x| p(v(x, f * 1.98 * (1.0 - (x / 2.62).powi(2)).sqrt(), -0.75))).collect::<Vec<_>>(),
                &vec![cfg.pick(0.24, 0.32); 7],
            ),
            0.05,
        ));
    }
    ops
}

fn props(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let zz = |q: V3| v(q[0], q[1], q[2] + hh);
    let mut ops = ding_ops(cfg, zz(v(-13.6, -11.4, 3.9)), v(0.62, -0.78, -0.1).unit());
    // meat, bones and grain spilled from the ding
    ops.push(add(Ellipsoid(zz(v(-10.6, -15.0, 1.2)), v(1.9, 1.4, 1.3), rot(0.0, 0.0, 40.0)), 0.2));
    ops.push(add(Ellipsoid(zz(v(-9.6, -13.2, 1.0)), v(1.3, 1.1, 1.0), M3::ID), 0.2));
    ops.push(add(cord(cfg, &[zz(v(-10.0, -15.6, 1.3)), zz(v(-7.4, -17.8, 1.0))], &[0.6, 0.52]), 0.1));
    ops.push(add(Sphere(zz(v(-7.0, -17.7, 1.0)), 0.72), 0.1));
    ops.push(add(Sphere(zz(v(-7.6, -18.4, 0.95)), 0.7), 0.1));
    for (x, y, a, l) in [(-12.2, -18.4, 25.0, 3.0), (-8.4, -20.8, -30.0, 2.8), (19.6, 2.8, 100.0, 3.0), (-20.4, 1.0, 80.0, 3.0)] {
        ops.extend(bone(cfg, zz(v(x, y, 0.45)), a, l));
    }
    // dagger-axe (ge) dropped to the man's left
    let (a, d) = (zz(v(12.6, -19.0, 0.65)), v(0.45, 0.9, 0.0).unit());
    let n = v(-d[1], d[0], 0.0);
    ops.push(add(Cone(a - d * 1.2, a + d * 10.5, cfg.r_haft(0.5), cfg.r_haft(0.5)), 0.0));
    let b = a - d * 0.1;
    let t = cfg.pick(0.36, 0.55);
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = b - n * 1.6;
                    [q0[0], q0[1], q0[2], t, 0.65, 0.65]
                },
                [b[0], b[1], b[2], t, 0.95, 0.95],
                {
                    let q0 = b + n * 2.2;
                    [q0[0], q0[1], q0[2], t, 0.72, 0.72]
                },
                {
                    let q0 = b + n * 3.8;
                    [q0[0], q0[1], q0[2], t, 0.4, 0.4]
                },
            ],
            Some(d),
            14,
        )
        .blade(0.0),
        0.05,
    ));
    for q in [0.9, 1.5, 2.1] {
        ops.push(add(Ring(a + d * q, d.unit(), cfg.r_haft(0.5), 0.2), 0.04));
    }
    // altar: two courses of dressed stone with a moulding
    for (x, y, z, w, h, k) in
        [(15.0, 13.4, 0.8, 4.4, 1.2, 0.18), (15.0, 13.4, 3.4, 3.4, 1.6, 0.15), (15.0, 13.4, 5.4, 4.0, 0.6, 0.18)]
    {
        ops.push(add(Cuboid(zz(v(x, y, z)), v(w, w * 0.82, h), k, rot(0.0, 0.0, -42.0)), 0.05));
    }
    let m = rot(0.0, 0.0, -42.0);
    for (f, half) in [(0, 3.4), (1, 2.8), (2, 3.4), (3, 2.8)] {
        // a spiral on each face of the die
        let nn = m * rot(0.0, 0.0, 90.0 * f as f64);
        let dist = [2.8, 3.4][f % 2];
        for sx in [-1.0, 1.0] {
            let path: &[[f64; 2]] = if cfg.fdm { &SPIRAL_FDM } else { &SPIRAL };
            let q = path
                .iter()
                .map(|p| zz(v(15.0, 13.4, 3.4)) + nn * v(sx * (half * 0.48 + half * 0.8 * p[0]), -dist, 2.3 * p[1]))
                .collect::<Vec<_>>();
            ops.extend(
                q.iter()
                    .copied()
                    .zip(q[1..].iter().copied())
                    .map(|(p0, p1)| add(Cone(p0, p1, cfg.pick(0.2, 0.3), cfg.pick(0.2, 0.3)), 0.02)),
            );
        }
    }
    ops.extend(gu_ops(cfg, zz(v(15.6, 13.6, 5.9))));
    ops.push(add(Ellipsoid(zz(v(12.9, 14.6, 6.4)), v(0.9, 0.9, 0.7), M3::ID), 0.1));
    ops.push(add(Ellipsoid(zz(v(14.2, 11.4, 6.4)), v(0.9, 0.85, 0.7), M3::ID), 0.1));
    ops.extend(bell_ops(
        cfg,
        zz(v(-14.6, 12.8, 2.0)),
        M3([v(0.62, 0.78, 0.0).unit(), v(0.0, 0.0, 1.0), v(0.78, -0.62, 0.0).unit()]),
    ));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6161;
    let mut st = State::default();
    let d = DIAM;
    let (_, h, _) = base_dims(d);
    let mut f = Field::new(v(-24.4, -24.4, h - 0.9), v(24.4, 24.4, h + 30.5), cfg.vox(cfg.pick(0.125, 0.128)));
    f.apply_ops(&props(cfg, h));
    let (c, r) = (v(0.0, 0.6, h), rot(0.0, 0.0, 6.0));
    let (mass, det, skull) = head_ops(cfg, c, r);
    let mut head = f.like();
    head.apply_ops(&mass);
    let left = vec![v(7.0, 0.6, 7.6), v(11.6, 2.4, 9.0), v(15.4, 1.6, 7.8), v(16.4, -2.6, 4.6), v(16.2, -6.2, 1.9)];
    let right = vec![v(-7.0, 1.2, 7.8), v(-11.4, 3.4, 10.4), v(-15.2, 2.0, 11.6), v(-15.6, -3.4, 10.4), v(-14.8, -8.2, 8.6)];
    let mut legs = {
        let mut all: Vec<Op> = leg_ops(cfg, &left, &[2.9, 2.6, 2.3, 1.75, 1.45], h);
        all.extend(leg_ops(cfg, &right, &[2.9, 2.6, 2.3, 1.75, 1.45], h));
        all
    };
    legs.extend({
        let mut all: Vec<Op> = paw_ops(cfg, v(16.2, -7.4, h + 1.35), 8.0, &|_| 1.25);
        all.extend(paw_ops(cfg, v(-14.4, -9.6, h + 8.3), 12.0, &|i: usize| [2.6, 1.7, 1.7, 2.6][i]));
        all
    });
    head.apply_ops(&legs);
    head.apply_ops(&{
        let mut all: Vec<Op> = mane_ops(cfg, &skull);
        all.extend(stump_ops(cfg, c, r));
        all.extend(det);
        all
    });
    f.merge(&head);
    f.apply_ops(&man_ops(cfg, h));
    f.map(|p, dist| dist.max(h - 0.6 - p[2]));
    f.map(|p, dist| dist.max((p[0].powi(2) + p[1].powi(2)).sqrt() - 23.8));
    f.fill_voids();
    st.top = 18.4;
    let mut m = f.to_solid()?;
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01);
    }
    let base = textured_base(d, Style::Flagstone, seed, cfg)?;
    let out = no_specks(&base.union(&m), 400)?;
    let parts = common::largest(out);
    figure(parts, &[("top", st.top)])
}
