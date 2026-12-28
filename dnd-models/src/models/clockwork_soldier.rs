//! Clockwork Soldier, Medium, 25 mm base: a wind-up guardsman on the march, a halberd leaning on its
//! shoulder, one boot planted on the head of another automaton, its winding key turning in its back.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, frame, linspace, modulo, rot, v};
use crate::kits::insect::polygon;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::ops::Range;

const HELM_TOP: f64 = 25.7;
/// The profile (radius, height) turned about local z of the rotation; `oval` = (x, y) scale of the section.
struct Lathe {
    c: V3,
    r: M3,
    profile: Vec<[f64; 2]>,
    oval: [f64; 2],
}

fn lathe(c: V3, r: M3, profile: &[[f64; 2]], oval: [f64; 2]) -> Lathe {
    let mut p = ease(profile);
    let wide = p.iter().map(|q| q[0]).fold(0.0, f64::max);
    p.insert(0, [-wide, p[0][1]]);
    p.push([-wide, p[p.len() - 1][1]]);
    Lathe { c, r, profile: p, oval }
}

/// The box around the local box lo..hi at c, turned by r.
fn turned_box(c: V3, r: M3, lo: V3, hi: V3) -> (V3, V3) {
    let m = c + r * ((lo + hi) / 2.0);
    let e = r.extent((hi - lo) / 2.0);
    (m - e, m + e)
}

impl Prim for Lathe {
    fn bbox(&self) -> (V3, V3) {
        let [a, b] = [f64::min, f64::max].map(|f| {
            let at = |k: usize| self.profile.iter().map(|q| q[k]).reduce(f).unwrap_or(0.0);
            [at(0), at(1)]
        });
        let [x, y] = self.oval.map(|s| s * a[0].abs());
        turned_box(self.c, self.r, v(-x, -y, a[1]), v(x, y, b[1]))
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.r.inv(p - self.c);
        polygon([(q[0] / self.oval[0]).hypot(q[1] / self.oval[1]), q[2]], &self.profile) * self.oval[0].min(self.oval[1])
    }
}

/// The outline (local x, y) cut from a plate of half-thickness t, with holes (x, y, radius). A `bevel` > 0
/// grinds both faces down to the half-thickness `edge` at the outline over a slope of `bevel`.
struct Plate {
    c: V3,
    r: M3,
    outline: Vec<[f64; 2]>,
    t: f64,
    holes: Vec<[f64; 3]>,
    bevel: f64,
    edge: f64,
}

fn plate(c: V3, r: M3, outline: &[[f64; 2]], t: f64, holes: &[[f64; 3]]) -> Plate {
    Plate { c, r, outline: outline.to_vec(), t, holes: holes.to_vec(), bevel: 0.0, edge: 0.3 }
}

impl Prim for Plate {
    fn bbox(&self) -> (V3, V3) {
        let [a, b] = [f64::min, f64::max].map(|f| {
            let at = |k: usize| self.outline.iter().map(|q| q[k]).reduce(f).unwrap_or(0.0);
            [at(0), at(1)]
        });
        turned_box(self.c, self.r, v(a[0], a[1], -self.t), v(b[0], b[1], self.t))
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.r.inv(p - self.c);
        let d = polygon([q[0], q[1]], &self.outline);
        let t = if self.bevel > 0.0 { self.t.min(self.edge - d * self.bevel) } else { self.t };
        let d = self.holes.iter().fold(d, |d, &[x, y, r]| d.max(r - (q[0] - x).hypot(q[1] - y)));
        d.max(q[2].abs() - t)
    }
}

/// Slope the square steps of a turned profile to 45 degrees, so a band is not a thin free ridge.
fn ease(prof: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut pp = prof.to_vec();
    for i in 1..prof.len() {
        let ([r0, z0], [r1, z1]) = (prof[i - 1], prof[i]);
        let (dr, dz) = ((r1 - r0).abs(), z1 - z0);
        if !(0.05..=0.5).contains(&dr) || dz < 0.0 || dz >= dr {
            continue;
        }
        // move the lower point away from the ridge
        let (j, o, side) = if r0 < r1 { (i - 1, i.checked_sub(2), -1.0) } else { (i, Some(i + 1), 1.0) };
        if let Some(next) = o.and_then(|o| prof.get(o)) {
            pp[j][1] += side * (dr - dz).min(0.7 * (next[1] - prof[j][1]).abs());
        }
    }
    pp
}

fn axis(w: V3, up: V3) -> M3 {
    let (x, y, z) = frame(w, up);
    M3([x, y, z])
}

fn arc(cx: f64, cy: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<[f64; 2]> {
    linspace(a0, a1, n).map(|a| [cx + r * a.to_radians().cos(), cy + r * a.to_radians().sin()]).collect::<Vec<_>>()
}

/// A Catmull-Rom curve through the profile points P.
fn smooth(pp: &[[f64; 2]], n: usize) -> Vec<[f64; 2]> {
    let q = [&pp[..1], pp, &pp[pp.len() - 1..]].concat();
    let mut out = Vec::new();
    for w in q.windows(4) {
        out.extend(linspace(0.0, 1.0, n + 1).take(n).map(|t| {
            [0, 1].map(|k| {
                let (a, b, c, d) = (w[0][k], w[1][k], w[2][k], w[3][k]);
                let (t2, t3) = (t * t, t * t * t);
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3)
            })
        }));
    }
    out.push(pp[pp.len() - 1]);
    out
}

fn gear_outline(r: f64, n: usize, depth: f64, phase: f64) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for i in 0..n {
        for (da, q) in [(-0.32, r - depth), (-0.2, r), (0.2, r), (0.32, r - depth)] {
            let a = 2.0 * PI * (i as f64 + da + phase) / n as f64;
            out.push([q * a.cos(), q * a.sin()]);
        }
    }
    out
}

/// A toothed wheel: rim, lightening holes between the spokes, a raised hub with a pin.
fn gear(cfg: &Cfg, f: &mut Field, c: V3, rrr: M3, r: f64, n: usize, t: f64, phase: f64, spokes: usize, hub: f64) {
    let depth = cfg.pick(0.34, 0.42);
    let rr = (r - depth + hub) / 2.0;
    let spokes = if cfg.fdm { 0 } else { spokes };
    let hole = |i: usize| {
        let a = 2.0 * PI * i as f64 / spokes as f64;
        [rr * a.cos(), rr * a.sin(), 0.27 * (r - depth - hub)]
    };
    let holes = (0..spokes).map(hole).collect::<Vec<_>>();
    f.add(plate(c, rrr, &gear_outline(r, n, depth, phase), t, &holes), 0.0);
    f.add(lathe(c, rrr, &[[hub, -t], [hub, t + 0.16], [hub * 0.55, t + 0.16], [hub * 0.55, t + 0.32]], [1.0, 1.0]), 0.0);
}

fn rivets(cfg: &Cfg, f: &mut Field, c: V3, rr: M3, r: f64, n: usize, z: f64, oval: [f64; 2], a0: f64, skip: Range<f64>) {
    let r = r - 0.13; // low domes: a wide sphere sunk below the surface
    for i in 0..n {
        let a = a0 + 2.0 * PI * i as f64 / n as f64;
        if skip.contains(&modulo(a.to_degrees(), 360.0)) {
            continue;
        }
        let q = v(r * oval[0] * a.cos(), r * oval[1] * a.sin(), z);
        f.add(Sphere(c + rr * q, cfg.pick(0.31, 0.36)), 0.02);
    }
}

/// A pinned joint: a drum across the limb with a rim and a slotted bolt head on each end.
fn hinge(f: &mut Field, c: V3, ax: V3, r: f64, w: f64) {
    let ax = ax / ax.len();
    let rr = axis(ax, v(0.0, 0.0, 1.0));
    f.add(
        lathe(
            c,
            rr,
            &[
                [r - 0.14, -w],
                [r, -w + 0.14],
                [r, -w + 0.4],
                [r - 0.2, -w + 0.5],
                [r - 0.2, w - 0.5],
                [r, w - 0.4],
                [r, w - 0.14],
                [r - 0.14, w],
            ],
            [1.0, 1.0],
        ),
        0.0,
    );
    for s in [-1.0, 1.0] {
        let e = c + ax * s * w;
        f.add(lathe(e, axis(ax * s, v(0.0, 0.0, 1.0)), &[[r * 0.55, -0.3], [r * 0.55, 0.14], [r * 0.4, 0.26]], [1.0, 1.0]), 0.0);
        f.sub(Cuboid(e + ax * s * 0.3, v(r * 0.7, 0.11, 0.18), 0.0, axis(ax * s, v(0.0, 0.0, 1.0)) * rot(0.0, 0.0, 35.0)), 0.0);
    }
}

/// A turned sleeve between two joints; the profile heights are fractions of the length.
fn limb(f: &mut Field, a: V3, b: V3, prof: &[[f64; 2]], up: V3) {
    let ll = (b - a).len();
    f.add(lathe(a, axis(b - a, up), &prof.iter().map(|&[r, t]| [r, t * ll]).collect::<Vec<_>>(), [1.0, 1.0]), 0.0);
}

/// The head: c is the middle of the lower rim, local z up the helm, local -y the face.
fn helm(cfg: &Cfg, f: &mut Field, c: V3, rr: M3, crest: bool) {
    let pp = |qq: V3| c + rr * qq;
    let dome = linspace(0.0, 1.5, 12).map(|t| [1.98 * t.cos(), 3.15 + 1.55 * t.sin()]).collect::<Vec<_>>();
    f.add(
        lathe(
            c,
            rr,
            &[
                vec![[1.6, 0.0], [2.12, 0.05], [2.12, 0.42], [1.9, 0.6], [1.9, 2.75], [2.14, 2.82], [2.14, 3.3], [1.98, 3.38]],
                dome[2..].to_vec(),
            ]
            .concat(),
            [1.0, 1.0],
        ),
        0.0,
    );
    rivets(cfg, f, c, rr, 2.14, 14, 3.06, [1.0, 1.0], PI / 14.0, 0.0..0.0);
    // face: a shallow plate recess, ringed lenses, nasal, moustache, hinged jaw with teeth
    for s in [-1.0, 1.0] {
        let e = pp(v(s * 0.86, -1.7, 2.12));
        let re = rr * rot(0.0, 0.0, s * 24.0) * rot(90.0, 0.0, 0.0);
        f.add(lathe(e, re, &[[0.84, -0.8], [0.8, 0.3], [0.66, 0.46], [0.56, 0.46], [0.42, 0.18]], [1.0, 1.0]), 0.0);
        f.add(Ellipsoid(e + re * v(0.0, 0.0, 0.1), v(0.46, 0.46, 0.28), re), 0.0);
        // moustache: two tapering lobes that turn up at the tips
        let m = vec![
            pp(v(s * 0.05, -2.12, 1.28)),
            pp(v(s * 0.6, -2.12, 1.1)),
            pp(v(s * 1.2, -1.86, 1.08)),
            pp(v(s * 1.72, -1.5, 1.42)),
            pp(v(s * 1.9, -1.4, 1.78)),
        ];
        f.add(Tube::new(&m, &[0.3, 0.38, 0.34, 0.3, 0.26], false), 0.06);
        // jaw hinge
        f.add(
            lathe(
                pp(v(s * 1.8, -0.1, 1.1)),
                axis(rr * v(s, 0.0, 0.0), v(0.0, 0.0, 1.0)),
                &[[0.62, -0.4], [0.62, 0.3], [0.48, 0.42], [0.24, 0.42], [0.24, 0.56]],
                [1.0, 1.0],
            ),
            0.0,
        );
    }
    f.add(Cone(pp(v(0.0, -2.0, 2.8)), pp(v(0.0, -2.3, 1.55)), 0.24, 0.34), 0.05); // nasal
    f.add(Cuboid(pp(v(0.0, -1.72, 0.45)), v(1.0, 0.62, 0.5), 0.12, rr), 0.0); // jaw block
    f.sub(Cuboid(pp(v(0.0, -2.36, 0.72)), v(0.82, 0.2, 0.2), 0.0, rr), 0.0);
    for i in 0..4 {
        // teeth, proud of the slot's floor
        f.add(Cuboid(pp(v(-0.6 + 0.4 * i as f64, -2.12, 0.72)), v(0.14, 0.18, 0.22), 0.04, rr), 0.0);
    }
    // breaths punched in the side of the helm
    for s in [-1.0, 1.0] {
        for i in 0..3 {
            let a = (s * (112.0 + 15.0 * i as f64) - 90.0).to_radians();
            f.sub(Cone(pp(v(1.75 * a.cos(), 1.75 * a.sin(), 1.2)), pp(v(2.3 * a.cos(), 2.3 * a.sin(), 1.2)), 0.13, 0.13), 0.0);
        }
    }
    if crest {
        let rc = rr * M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)]); // local x = +y (back), local y = up
        let out =
            [[arc(0.15, 2.9, 3.55, 122.0, 2.0, 26), vec![[3.0, 2.2], [2.1, 2.6]]].concat(), arc(0.0, 3.1, 1.7, 10.0, 118.0, 12)]
                .concat();
        let t = cfg.pick(0.42, 0.55);
        f.add(plate(c, rc, &out, t, &[]), 0.0);
        for i in 0..17 {
            // bristle grooves
            let a = (6.0 + 7.0 * i as f64).to_radians();
            let d = vec![a.cos(), a.sin()];
            for s in [-1.0, 1.0] {
                let p =
                    [2.45, 3.7].into_iter().map(|q| pp(v(s * (t + 0.05), 0.15 + d[0] * q, 2.9 + d[1] * q))).collect::<Vec<_>>();
                f.sub(Cone(p[0], p[1], 0.12, 0.12), 0.0);
            }
        }
        // crest holder
        f.add(
            plate(c, rc, &[arc(0.0, 3.1, 2.12, 6.0, 120.0, 14), arc(0.0, 3.1, 1.4, 120.0, 6.0, 14)].concat(), t + 0.2, &[]),
            0.0,
        );
    }
}

/// A laminated boot on a sole with a heel; `an` the ankle, 1.75 above the ground, local -y the toe.
fn boot(cfg: &Cfg, f: &mut Field, an: V3, rb: M3) {
    let pp = |qq: V3| an + rb * qq;
    let rs = rb * M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)]);
    f.add(
        plate(
            pp(v(0.0, 0.0, 0.0)),
            rs,
            &[
                [1.05, -1.45],
                [1.05, -0.2],
                [0.7, 0.3],
                [-0.6, 0.3],
                [-1.1, -0.15],
                [-2.0, -0.55],
                [-2.7, -0.85],
                [-3.0, -1.2],
                [-3.0, -1.45],
            ],
            0.92,
            &[],
        ),
        0.0,
    );
    f.add(Ellipsoid(pp(v(0.0, -1.9, -1.25)), v(1.16, 1.3, 0.72), rb), 0.12);
    f.sub(Cuboid(pp(v(0.0, -1.0, -2.55)), v(3.0, 4.0, 0.8), 0.0, rb), 0.0); // flat underside
    for (y, z) in [(-0.95, -0.02), (-1.55, -0.3), (-2.15, -0.52)] {
        let q = vec![
            pp(v(-1.3, y - 0.1, z - 1.0)),
            pp(v(-0.8, y, z - 0.05)),
            pp(v(0.0, y, z + 0.08)),
            pp(v(0.8, y, z - 0.05)),
            pp(v(1.3, y - 0.1, z - 1.0)),
        ];
        f.sub(Tube::new(&q, &vec![0.12; 5], false), 0.0); // lame edges
    }
    let sole = [
        [
            vec![[-0.95, 1.25], [0.95, 1.25], [1.0, -0.4]],
            linspace(0.0, PI, 12).map(|t| [1.22 * t.cos(), -1.9 - 1.4 * t.sin()]).collect::<Vec<_>>(),
        ]
        .concat(),
        vec![[-1.0, -0.4]],
    ]
    .concat();
    f.add(plate(pp(v(0.0, 0.0, -1.55)), rb, &sole, cfg.pick(0.22, 0.3), &[]), 0.0);
    f.add(Cuboid(pp(v(0.0, 0.65, -1.5)), v(0.9, 0.6, 0.3), 0.05, rb), 0.0); // heel
}

fn leg(cfg: &Cfg, f: &mut Field, hip: V3, kn: V3, an: V3, rb: M3) {
    limb(
        f,
        hip,
        kn,
        &[
            [0.7, 0.0],
            [0.7, 0.16],
            [1.18, 0.2],
            [1.24, 0.28],
            [1.24, 0.34],
            [1.12, 0.38],
            [1.02, 0.66],
            [1.14, 0.7],
            [1.14, 0.8],
            [0.7, 0.86],
            [0.7, 1.0],
        ],
        v(1.0, 0.0, 0.0),
    );
    hinge(f, kn, v(1.0, 0.0, 0.0), 0.98, 1.12);
    // knee cop: a dome over the front of the hinge
    let (d1, d2) = ((kn - hip) / (kn - hip).len(), (kn - an) / (kn - an).len());
    let mut out = (d1 + d2) / (d1 + d2).len();
    if out[1] > 0.0 {
        out = -out;
    }
    f.add(
        lathe(kn, axis(out, v(1.0, 0.0, 0.0)), &[[0.92, 0.35], [1.0, 0.75], [0.84, 1.1], [0.42, 1.36], [0.2, 1.4]], [1.0, 1.0]),
        0.0,
    );
    f.add(Sphere(kn + out * 1.38, 0.3), 0.03);
    // greave: a turned shin that flares to the knee, and a piston behind it
    limb(
        f,
        kn,
        an,
        &[
            [0.66, 0.0],
            [0.66, 0.18],
            [1.22, 0.2],
            [1.3, 0.26],
            [1.18, 0.33],
            [1.12, 0.5],
            [0.86, 0.8],
            [1.02, 0.84],
            [1.02, 0.93],
            [0.7, 0.96],
            [0.7, 1.0],
        ],
        v(1.0, 0.0, 0.0),
    );
    let w = (an - kn) / (an - kn).len();
    let mut back = v(0.0, 1.0, 0.0) - w * w[1];
    back = back / back.len();
    let (a, b) = (kn + w * 1.2 + back * 1.35, an - w * 0.1 + back * 0.95);
    f.add(Cone(a, b, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.0);
    limb(
        f,
        a - w * 0.2,
        a + (b - a) * 0.55,
        &[[0.44, 0.0], [0.52, 0.06], [0.52, 0.16], [0.44, 0.2], [0.44, 0.82], [0.52, 0.86], [0.52, 1.0]],
        v(1.0, 0.0, 0.0),
    );
    hinge(f, an, rb * v(1.0, 0.0, 0.0), 0.78, 1.0);
    boot(cfg, f, an, rb);
}

fn arm(f: &mut Field, sh: V3, el: V3, wr: V3, pin: V3) {
    limb(
        f,
        sh,
        el,
        &[[0.6, 0.0], [0.6, 0.3], [0.92, 0.36], [0.98, 0.42], [0.98, 0.5], [0.86, 0.54], [0.82, 0.76], [0.58, 0.8], [0.58, 1.0]],
        v(1.0, 0.0, 0.0),
    );
    hinge(f, el, pin, 0.82, 0.9);
    limb(
        f,
        el,
        wr,
        &[[0.55, 0.0], [0.55, 0.2], [0.74, 0.24], [0.8, 0.5], [0.92, 0.72], [1.1, 0.84], [1.1, 0.92], [0.6, 0.94], [0.6, 1.05]],
        v(1.0, 0.0, 0.0),
    );
}

fn pauldron(cfg: &Cfg, f: &mut Field, sh: V3, s: f64) {
    let ax = v(s * 0.62, 0.0, 0.78);
    let rr = axis(ax, v(0.0, 1.0, 0.0));
    let c = sh;
    f.add(Sphere(c, 1.05), 0.0);
    f.add(
        lathe(
            c,
            rr,
            &[
                [1.3, -0.75],
                [1.86, -0.75],
                [1.94, -0.6],
                [1.78, 0.0],
                [1.55, 0.0],
                [1.66, 0.05],
                [1.62, 0.2],
                [1.4, 0.62],
                [1.24, 0.62],
                [1.3, 0.68],
                [1.24, 0.85],
                [0.8, 1.2],
                [0.3, 1.32],
            ],
            [1.0, 1.0],
        ),
        0.0,
    );
    f.add(lathe(c, rr, &[[0.46, 1.0], [0.46, 1.42], [0.3, 1.56]], [1.0, 1.0]), 0.0);
    rivets(cfg, f, c, rr, 1.86, 12, -0.42, [1.0, 1.0], 0.0, 0.0..0.0);
}

/// A palm block, three jointed fingers and a thumb. fd: along the forearm; pal: out of the palm; side: to the
/// thumb. With `grip` (a point and an axis) the fingers wrap the shaft.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, fd: V3, pal: V3, side: V3, grip: Option<(V3, V3)>) {
    let [fd, pal, side] = [fd, pal, side].map(|vv| vv / vv.len());
    let rr = cfg.r_feature(0.3);
    if let Some((g, ax)) = grip {
        let mut b = fd - ax * fd.dot(ax); // from the wrist to the shaft
        b = b / b.len();
        let o = ax.cross(b);
        f.add(Cuboid(g - b * 0.78, v(0.8, 0.45, 1.05), 0.14, M3([o, b, ax])), 0.0);
        for i in 0..3 {
            let q = g + ax * (0.72 - 0.72 * i as f64);
            let pts = [-40.0_f64, 5.0, 50.0, 95.0, 140.0, 175.0]
                .into_iter()
                .map(f64::to_radians)
                .map(|t| q + o * (0.82 * t.cos()) + b * (0.82 * t.sin()))
                .collect::<Vec<_>>();
            f.add(Tube::new(&pts, &vec![rr; 6], false), 0.0);
            for j in [1, 3] {
                f.add(Sphere(pts[j], rr + 0.09), 0.0);
            }
        }
        let t0 = g - o * 0.8 - b * 0.6 + ax * 0.5;
        f.add(Tube::new(&[t0, g - o * 0.86 + ax * 0.95, g - o * 0.3 + b * 0.7 + ax * 1.3], &[rr + 0.05, rr, rr], false), 0.0);
        return;
    }
    let mm = M3([side, pal, fd]);
    f.add(Cuboid(wr + fd * 0.55, v(0.85, 0.42, 0.62), 0.14, mm), 0.0);
    for i in 0..3 {
        let k0 = wr + fd * 1.15 + side * (0.62 - 0.62 * i as f64);
        let k1 = k0 + fd * 0.8 + pal * 0.25;
        let k2 = k1 + fd * 0.45 + pal * 0.65;
        f.add(Tube::new(&[k0, k1, k2], &[rr, rr, rr], false), 0.0);
        f.add(Sphere(k0, rr + 0.09), 0.0);
        f.add(Sphere(k1, rr + 0.07), 0.0);
    }
    let t0 = wr + fd * 0.35 + side * 0.85;
    f.add(
        Tube::new(
            &[t0, t0 + fd * 0.6 + side * 0.45 + pal * 0.3, t0 + fd * 1.2 + side * 0.3 + pal * 0.75],
            &[rr + 0.05, rr, rr],
            false,
        ),
        0.0,
    );
}

/// The cuirass, gear window, gauge, fauld, hips, ratchet and key. c: the axis at the floor.
fn torso(cfg: &Cfg, f: &mut Field, c: V3) {
    let ii = M3::ID;
    let ov = [1.0, 0.88];
    let pp = |q: V3| c + q;
    let chest = smooth(&[[2.38, 13.5], [2.55, 14.1], [2.95, 15.0], [3.22, 16.0], [3.34, 17.0], [3.3, 17.94]], 5);
    let yoke = smooth(&[[3.24, 18.48], [3.12, 18.85], [2.75, 19.35], [2.2, 19.75], [1.9, 19.88]], 5);
    f.add(
        lathe(
            c,
            ii,
            &[
                [
                    [
                        [vec![[2.3, 12.9], [2.62, 13.0], [2.62, 13.35], [2.38, 13.5]], chest].concat(),
                        vec![[3.42, 17.95], [3.4, 18.45]],
                    ]
                    .concat(),
                    yoke,
                ]
                .concat(),
                vec![[1.75, 19.92], [1.75, 20.35], [1.5, 20.45], [1.0, 20.45]],
            ]
            .concat(),
            ov,
        ),
        0.0,
    );
    rivets(cfg, f, c, ii, 3.42, 20, 18.2, ov, PI / 20.0, 0.0..0.0);
    rivets(cfg, f, c, ii, 2.62, 16, 13.18, ov, 0.0, 235.0..305.0);
    for s in [-1.0, 1.0] {
        // side seams
        f.sub(
            Tube::new(
                &[[2.4, 13.7], [2.95, 15.0], [3.22, 16.0], [3.36, 17.0], [3.34, 17.8]]
                    .into_iter()
                    .map(|[r, z]| pp(v(s * 68.0_f64.to_radians().sin() * r, -68.0_f64.to_radians().cos() * r * 0.88, z)))
                    .collect::<Vec<_>>(),
                &vec![0.12; 5],
                false,
            ),
            0.0,
        );
    }
    // neck bellows
    f.add(
        lathe(
            pp(v(0.0, 0.0, 0.0)),
            ii,
            &[[1.0, 20.2], [1.0, 20.5], [1.3, 20.65], [1.0, 20.8], [1.3, 20.95], [1.0, 21.1], [1.0, 21.6]],
            [1.0, 1.0],
        ),
        0.0,
    );
    // gear window: bezel, bolts, a well cut through it and the train on its floor
    let w = pp(v(0.0, -2.72, 16.1));
    let rw = rot(90.0 - 8.0, 0.0, 0.0);
    let deep = cfg.pick(0.6, 0.4);
    f.add(lathe(w, rw, &[[2.45, -1.0], [2.3, 0.3], [2.14, 0.46], [1.0, 0.46]], [1.0, 1.0]), 0.0);
    f.sub(lathe(w, rw, &[[1.62, -deep], [1.62, 0.0], [1.74, 1.0]], [1.0, 1.0]), 0.0);
    for i in 0..8 {
        // bezel bolts
        let a = PI * (i as f64 + 0.5) / 4.0;
        f.add(Sphere(w + rw * v(1.95 * a.cos(), 1.95 * a.sin(), 0.33), cfg.pick(0.31, 0.36)), 0.0);
    }
    // the wheels are solid down to the floor of the well: a big one, its pinion, and a small one behind their mesh
    for (x, y, r, n, ph, top) in
        [(-0.4, 0.34, 1.12, 9, 0.0, 0.0), (0.82, -0.7, 0.74, 6, 0.3, 0.0), (-0.6, -1.14, 0.48, 5, 0.2, -0.25)]
            .into_iter()
            .take(cfg.choose(3, 2))
    {
        gear(cfg, f, w + rw * v(x, y, top - 0.5), rw, r, n, 0.5, ph, 0, if r > 0.6 { 0.36 } else { 0.22 });
    }
    // belt-buckle gauge
    let g = pp(v(0.0, -2.25, 13.15));
    f.add(lathe(g, rot(90.0, 0.0, 0.0), &[[0.86, -0.5], [0.9, 0.34], [0.78, 0.46], [0.68, 0.46], [0.54, 0.28]], [1.0, 1.0]), 0.0);
    f.add(Cone(g + v(-0.12, -0.24, -0.12), g + v(0.3, -0.24, 0.3), 0.13, 0.13), 0.0); // needle
    // fauld of two lames, pelvis block, hip drums
    f.add(
        lathe(
            c,
            ii,
            &[[2.0, 11.6], [2.86, 11.72], [2.94, 11.85], [2.72, 12.38], [2.55, 12.38], [2.78, 12.42], [2.76, 12.55], [2.5, 13.0]],
            ov,
        ),
        0.0,
    );
    f.add(Cuboid(pp(v(0.0, 0.0, 11.0)), v(1.15, 1.2, 1.1), 0.3, M3::ID), 0.0);
    // vents under the ratchet
    for i in 0..2 {
        f.sub(Cuboid(pp(v(0.0, 2.45, 13.95 + 0.8 * i as f64)), v(1.0, 0.6, 0.12), 0.0, M3::ID), 0.0);
    }
    // ratchet wheel, pawl, winding key turned part way round
    let b = pp(v(0.0, 2.7, 17.0));
    let rk = M3([v(-1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]); // local z = +y (out of the back)
    f.add(lathe(b, rk, &[[1.95, -0.8], [1.95, 0.12], [1.8, 0.24], [0.5, 0.24]], [1.0, 1.0]), 0.0);
    let (n, mut saw) = (14, Vec::new());
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64;
        saw.push([1.3 * a.cos(), 1.3 * a.sin()]);
        saw.push([1.68 * (a + 0.05).cos(), 1.68 * (a + 0.05).sin()]);
    }
    f.add(plate(b + v(0.0, 0.45, 0.0), rk, &saw, 0.3, &[]), 0.0);
    f.add(Tube::new(&[b + v(1.75, 0.5, 1.35), b + v(1.25, 0.5, 1.4), b + v(0.75, 0.5, 1.42)], &[0.42, 0.32, 0.26], false), 0.0);
    f.add(
        lathe(
            b,
            rk,
            &[[0.8, 0.5], [0.8, 1.05], [0.62, 1.2], [0.5, 1.2], [0.5, 2.0], [0.72, 2.1], [0.72, 2.35], [0.5, 2.45], [0.5, 3.2]],
            [1.0, 1.0],
        ),
        0.0,
    );
    let (mut bow, hole) = (Vec::new(), cfg.pick(0.7, 0.55));
    for s in [1.0, -1.0] {
        let half = [vec![[0.55, -0.62]], arc(1.95, 0.0, 1.35, 215.0, 505.0, 22), vec![[0.55, 0.62]]].concat();
        bow.extend(half.iter().map(|q| q.map(|x| x * s)));
    }
    let rb = rk * rot(0.0, 0.0, 28.0);
    f.add(plate(b + v(0.0, 3.2, 0.0), rb, &bow, cfg.pick(0.42, 0.55), &[[1.98, 0.0, hole], [-1.98, 0.0, hole]]), 0.0);
    f.add(lathe(b + v(0.0, 3.2, 0.0), rk, &[[0.62, -0.6], [0.62, 0.52], [0.4, 0.68]], [1.0, 1.0]), 0.0);
}

/// g: the grip; ax: up the haft; the blade faces -x.
fn halberd(cfg: &Cfg, f: &mut Field, g: V3, ax: V3, l0: f64, l1: f64) {
    let ax = ax / ax.len();
    let r = cfg.r_haft(0.45);
    let mut rr = M3([v(1.0, 0.0, 0.0) - ax * ax[0], V3::default(), ax]);
    rr.0[0] = rr.0[0] / rr.0[0].len();
    rr.0[1] = ax.cross(rr.0[0]);
    let top = g + ax * l1;
    f.add(
        lathe(
            g,
            rr,
            &[
                [0.3, -l0 - 0.55],
                [r + 0.16, -l0 + 0.1],
                [r + 0.16, -l0 + 0.9],
                [r, -l0 + 1.0],
                [r, l1 - 2.6],
                [r + 0.17, l1 - 2.5],
                [r + 0.17, l1 - 2.2],
                [r + 0.06, l1 - 2.1],
                [r + 0.06, l1 + 1.0],
                [r + 0.2, l1 + 1.1],
                [r + 0.2, l1 + 1.35],
                [r, l1 + 1.45],
            ],
            [1.0, 1.0],
        ),
        0.0,
    );
    // local x is away from the blade: blade on -x, fluke on +x, y up the haft
    let rp = M3([rr.0[0], ax, -rr.0[1]]);
    let (e, t) = (cfg.pick(0.29, 0.48), cfg.pick(0.44, 0.58));
    let blade = [
        [vec![[0.2, 0.75], [-0.9, 0.62], [-1.7, 1.0], [-2.2, 1.75]], arc(-0.55, -0.1, 2.75, 134.0, 232.0, 14)].concat(),
        vec![[-1.55, -1.35], [-0.9, -0.85], [0.2, -0.85]],
    ]
    .concat();
    f.add(Plate { bevel: 0.28, edge: e, ..plate(top, rp, &blade, t, &[[-1.35, -0.08, 0.27]]) }, 0.0);
    let fluke = vec![[-0.2, 0.62], [0.8, 0.55], [1.6, 0.2], [2.25, -0.75], [1.5, -0.42], [0.85, -0.5], [-0.2, -0.75]];
    f.add(Plate { bevel: 0.35, edge: e, ..plate(top, rp, &fluke, t + 0.05, &[]) }, 0.0);
    let tip = cfg.pick(0.3, 0.42);
    f.add(
        lathe(
            top + ax * 1.3,
            rr,
            &[smooth(&[[0.45, 0.0], [0.66, 0.9], [0.52, 2.0], [tip, 3.2]], 5), vec![[tip * 0.6, 3.45]]].concat(),
            [1.0, 0.85],
        ),
        0.0,
    );
    for s in [-1.0, 1.0] {
        // langets
        f.add(Cuboid(top - ax * 2.9 + rr.0[1] * s * (r + 0.02), v(0.22, 0.13, 1.5), 0.03, rr), 0.0);
        for q in [-3.9, -3.2] {
            f.add(Sphere(top + ax * q + rr.0[1] * s * (r + 0.14), 0.16), 0.0);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1885;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 34.0), cfg.vox(0.08));
    let c = v(0.0, 0.4, 0.0);
    // the trailing leg is planted flat; the leading boot stands on the fallen head
    for s in [-1.0, 1.0] {
        f.add(
            lathe(
                v(s * 1.1, 0.4, 11.15),
                axis(v(s, 0.0, 0.0), v(0.0, 0.0, 1.0)),
                &[[1.25, -0.3], [1.25, 0.2], [1.05, 0.3], [0.5, 0.3]],
                [1.0, 1.0],
            ),
            0.0,
        );
    }
    leg(cfg, &mut f, v(-1.95, 0.4, 11.0), v(-2.15, -0.15, 6.5), v(-2.3, 1.5, 1.95), rot(0.0, 0.0, -8.0));
    leg(cfg, &mut f, v(1.95, 0.2, 11.1), v(2.25, -4.0, 9.9), v(2.4, -4.6, 5.65), rot(3.0, 0.0, 8.0));
    for (s, y) in [(-1.0, 0.4), (1.0, 0.3)] {
        hinge(&mut f, v(s * 1.95, y, 11.05), v(1.0, 0.0, 0.0), 1.15, 1.1);
    }
    torso(cfg, &mut f, c);
    // the head turns a little to its left
    helm(cfg, &mut f, c + v(0.0, -0.1, 21.05), rot(0.0, 0.0, 14.0), true);
    // right arm: elbow back, the hand in front holding the halberd against the pauldron
    let (shr, elr) = (v(-4.15, 0.4, 18.5), v(-5.4, 1.3, 14.4));
    let (grip, hax) = (v(-4.75, -3.2, 15.4), v(0.0, 0.445, 0.896));
    let fd = (grip - elr) / (grip - elr).len();
    let wrr = grip - fd * 1.15;
    arm(&mut f, shr, elr, wrr, v(1.0, 0.25, 0.1));
    pauldron(cfg, &mut f, shr, -1.0);
    halberd(cfg, &mut f, grip, hax, 5.4, 12.2);
    hand(cfg, &mut f, wrr, fd, v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), Some((grip, hax / hax.len())));
    // left arm swings back
    let (shl, ell, wrl) = (v(4.15, 0.4, 18.5), v(5.35, 2.0, 14.6), v(6.0, 0.9, 11.1));
    arm(&mut f, shl, ell, wrl, v(1.0, 0.1, 0.3));
    pauldron(cfg, &mut f, shl, 1.0);
    hand(cfg, &mut f, wrl, wrl - ell, v(-0.9, -0.25, -0.1), v(-0.25, -0.95, 0.1), None);
    // the fallen head: on its side under the boot, face to the front and a little up
    let rh = M3([v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0), v(-1.0, 0.0, 0.0)]); // local z -> -x, local x -> up
    let rh = rot(0.0, 0.0, 10.0) * rot(-22.0, 0.0, 0.0) * rh;
    let n0 = v(4.6, -5.0, 1.98);
    helm(cfg, &mut f, n0, rh, false);
    let ax = -rh.0[2];
    let (u, vv) = (rh.0[0], rh.0[1]);
    f.add(lathe(n0, axis(ax, v(0.0, 0.0, 1.0)), &[[1.2, -0.3], [1.2, 0.35], [1.0, 0.5], [0.4, 0.5]], [1.0, 1.0]), 0.0);
    let tt = linspace(0.0, 5.0 * PI, 50).collect::<Vec<_>>(); // neck spring, drooping to the floor
    let rs = cfg.r_feature(0.3);
    let sp = tt
        .iter()
        .copied()
        .map(|t| n0 + ax * (0.3 + 0.2 * t) + (u * t.cos() + vv * t.sin()) * 0.8 - v(0.0, 0.0, 0.045 * t))
        .collect::<Vec<_>>();
    let sp =
        sp.iter().copied().filter(|&p| p[0].hypot(p[1]) < r_top - 0.7).map(|p| v(p[0], p[1], p[2].max(0.2))).collect::<Vec<_>>();
    f.add(Tube::new(&sp, &vec![rs; sp.len()], false), 0.0);
    // workshop litter, bedded into the flags
    let lay = |x: f64, y: f64, z: f64| v(x, y, z);
    gear(cfg, &mut f, lay(-6.6, -5.4, 0.45), rot(4.0, -5.0, 0.0), 2.2, 10, 0.48, 0.2, 5, 0.62);
    gear(cfg, &mut f, lay(-3.7, -8.2, 0.5), rot(-5.0, 6.0, 0.0), 1.3, 6, 0.48, 0.0, 0, 0.4);
    gear(cfg, &mut f, lay(6.2, 6.0, 0.8), rot(14.0, -12.0, 0.0), 1.9, 9, 0.48, 0.0, 4, 0.5);
    let rn = rot(0.0, 0.0, 20.0);
    // hex nut
    f.add(plate(lay(8.6, 2.6, 0.45), rn, &arc(0.0, 0.0, 1.25, 0.0, 300.0, 6), 0.45, &[[0.0, 0.0, 0.44]]), 0.0);
    // open-ended spanner
    let jaw = [arc(0.0, 0.0, 1.35, 48.0, 312.0, 20), vec![[0.3, -0.52], [-0.35, -0.52], [-0.35, 0.52], [0.3, 0.52]]].concat();
    let (a, rj) = (lay(-8.0, 4.0, 0.5), rot(0.0, 0.0, 222.0));
    f.add(plate(a, rj, &jaw, 0.4, &[]), 0.0);
    let e = a + rj * v(-5.6, 0.0, 0.0);
    f.add(Cuboid((a + e) / 2.0 + rj * v(-0.35, 0.0, 0.0), v(2.2, 0.44, 0.3), 0.08, rj), 0.0);
    f.add(plate(e, rj, &arc(0.0, 0.0, 1.12, 0.0, 345.0, 24), 0.4, &[[0.0, 0.0, 0.42]]), 0.0);
    // slotted screw
    let (s0, sd) = (v(1.5, 8.6, 0.5), v(0.9, -0.42, 0.0));
    let rq = axis(sd, v(0.0, 0.0, 1.0));
    f.add(
        lathe(
            s0,
            rq,
            &[
                [
                    vec![[0.72, -0.45], [0.72, 0.0], [0.36, 0.2]],
                    (0..11).map(|i| [0.34 + 0.13 * (i % 2) as f64, 0.35 + 0.2 * i as f64]).collect::<Vec<_>>(),
                ]
                .concat(),
                vec![[0.1, 2.9]],
            ]
            .concat(),
            [1.0, 1.0],
        ),
        0.0,
    );
    f.sub(Cuboid(s0 - rq.0[2] * 0.5, v(0.8, 0.12, 0.2), 0.0, rq), 0.0);
    f.map(|_, d| d - cfg.pick(0.045, 0.13)); // the whole figure a little fuller
    f.floor(-0.6);
    f.within(r_top - 0.25);
    f.fill_voids();
    let fig = f.to_solid()?.translate(0.0, 0.0, hh);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&fig), &[("head_top", HELM_TOP)])
}
