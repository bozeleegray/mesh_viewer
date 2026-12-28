//! Lighthouse Keeper (#1693), Medium NPC, 25 mm base: an old woman on the gallery of her lighthouse, braced against a
//! gale, a storm lantern held high in her right hand, the left cupped at her mouth as she calls out to a ship.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::figure;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::prims::Diff;
use crate::kits::townsfolk;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const WIND: V3 = v(0.8, 0.6, 0.0);
/// stone tops above the base top
const DECK: f64 = 0.45;
const COAT: [[f64; 5]; 8] = [
    [5.4, 4.7, 4.1, 0.95, 1.1],
    [8.5, 4.15, 3.6, 0.55, 0.85],
    [12.4, 3.1, 2.6, 0.0, 0.45],
    [14.6, 3.2, 2.65, -0.25, 0.2],
    [17.3, 3.55, 2.9, -0.55, -0.2],
    [19.3, 3.4, 2.75, -0.75, -0.55],
    [21.0, 2.5, 2.2, -0.85, -0.9],
    [22.2, 1.7, 1.7, -0.9, -1.2],
];
const HEAD_C: V3 = v(-1.15, -2.2, 26.9);
/// chin up
const HEAD_R: M3 = M3([
    v(0.9878558254968149, 0.1388340822809423, -0.0697564737441253),
    v(-0.14826576788044205, 0.9765575246124217, -0.15605339854576158),
    v(0.046455678951331444, 0.1645007559863114, 0.9852823814384903),
]);
const HS: f64 = 1.04;
const LANTERN_HAND: V3 = v(-9.6, -2.4, 28.599999999999998);
const RAIL_R: f64 = 9.35;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    arms: Pair<(V3, V3, V3, V3)>,
    crown: f64,
}

fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Solid storm coat; `grow` offsets the surface (the belt is cut from a grown copy).
struct Coat {
    g: f64,
    f: Vec<Pchip>,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Coat {
    fn new(cfg: &Cfg, grow: f64) -> Coat {
        let g_ = grow;
        let f_ = (1..5)
            .map(|i| Pchip::new(COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), COAT.iter().map(|r| r[i]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        Coat { g: g_, f: f_, lo: at(-5.4, -5.0, 4.6), hi: at(7.6, 7.2, 22.6), cfg: *cfg }
    }
}

impl Prim for Coat {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(COAT[0][0], COAT[COAT.len() - 1][0]);
        let [rx, ry, cx, cy]: [f64; 4] = std::array::from_fn(|i| {
            let p2 = &self.f[i];
            p2.at(z)
        });
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let low = ((12.4 - z) / 7.0).clamp(0.0, 1.0);
        let lee = 0.5 + 0.5 * (th - 127.0_f64.to_radians()).cos(); // 1 on the lee side, 0 to windward
        let t = th + 0.1 * (2.0 * th + 0.4).sin() + 0.25 * low * lee; // folds sweep round with the wind
        let w = (9.0 * t + 0.6).sin() + 0.45 * (6.0 * t + 2.1).sin() + 0.2 * (14.0 * t).sin();
        let rc = rc + (0.16 + 0.34 * lee) * low.powf(0.8) * (if w > 0.0 { w } else { 1.1 * w }) + 0.55 * low * lee.powi(2);
        let rc = rc + self.cfg.pick(0.3, 0.0) * ((th + 0.08) / 0.08).clamp(0.0, 1.0) * (1.0 - (th - 0.2) / 0.7).clamp(0.0, 1.0);
        let zb = COAT[0][0] + (0.9 * lee.powi(2) + 0.18 * (4.0 * th + 0.5).sin()) * (r / 2.5 - 0.4).clamp(0.0, 1.0); // hem lifted to leeward
        let rc = rc + self.cfg.pick(0.14, 0.08) * ((zb + 0.7 - z) / 0.1).clamp(0.0, 1.0);
        let side = 0.82 * (r - rc - self.g);
        let ends = (zb + H - p[2]).max(p[2] - H - COAT[COAT.len() - 1][0]);
        smax(side, ends, 0.25)
    }
}

/// A loose panel of cloth flying along `d` (horizontal) from p0: a rippling sheet whose lower and upper edges
/// rise with the wind and whose free edge is ragged with ripples.
struct Flap {
    p0: V3,
    d: V3,
    s: V3,
    ll: f64,
    z0: f64,
    z1: f64,
    lift: f64,
    wave: f64,
    ph: f64,
    t: f64,
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Flap {
    fn new(cfg: &Cfg, p0: V3, d: V3, length: f64, z0: f64, z1: f64, lift: f64, wave: f64, ph: f64, t: f64) -> Flap {
        let p0_ = p0;
        let d_ = d.unit();
        let s_ = UP.cross(d_);
        let ll_ = length;
        let z0_ = z0;
        let z1_ = z1;
        let lift_ = lift;
        let wave_ = wave * cfg.pick(0.9, 0.62);
        let ph_ = ph;
        let t_ = cfg.pick(t, 1.1);
        let e = p0_ + d_ * (length + 1.2);
        let (mut lo, mut hi) = (p0_.min(e) - V3::splat(2.0), p0_.max(e) + V3::splat(2.0));
        let (new0, new1) = (H + z0 - 1.5, H + z1 + lift + 1.5);
        lo[2] = new0;
        hi[2] = new1;
        Flap {
            p0: p0_,
            d: d_,
            s: s_,
            ll: ll_,
            z0: z0_,
            z1: z1_,
            lift: lift_,
            wave: wave_,
            ph: ph_,
            t: t_,
            lo: lo,
            hi: hi,
            cfg: *cfg,
        }
    }
}

impl Prim for Flap {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (dx, dy) = (p[0] - self.p0[0], p[1] - self.p0[1]);
        let u = dx * self.d[0] + dy * self.d[1];
        let vv = dx * self.s[0] + dy * self.s[1];
        let z = p[2] - H;
        let q = (u / self.ll).clamp(0.0, 1.2);
        let c =
            self.wave * (q * 1.6).clamp(0.0, 1.0) * ((1.55 * u - 0.32 * z + self.ph).sin() + 0.3 * (0.6 * u + 0.75 * z).sin());
        let zb = self.z0 + self.lift * q.powf(1.4) + 0.3 * (1.5 * u + self.ph).sin();
        let zt = self.z1 + (0.55 * self.lift - 0.35 * (self.z1 - self.z0)) * q.powf(1.3);
        let ue = self.ll + 0.45 * (1.1 * z + self.ph).sin() + 0.12 * (z - self.z0);
        let edge = smax(smax(zb - z, z - zt, 0.8), smax(u - ue, -u - 1.0, 0.2), 1.0) * 0.8;
        let low = smax(zb - z, u - ue, 0.3) * 0.8; // stitched hem along the lower and free edges only
        let hem = self.cfg.pick(0.09, 0.0) * ((low + 0.6) / 0.12).clamp(0.0, 1.0);
        smax(((vv - c).abs() - self.t - hem) * 0.68, edge, 0.3)
    }
}

/// Flat-ended round section of a turned part, from a to b with radii ra and rb and slightly eased edges.
struct Disc {
    a: V3,
    b: V3,
    ra: f64,
    rb: f64,
    e: f64,
    ll: f64,
    u: V3,
    lo: V3,
    hi: V3,
}

impl Disc {
    fn new(a: V3, b: V3, ra: f64, rb: f64, ease: f64) -> Disc {
        let a_ = a;
        let b_ = b;
        let ra_ = ra;
        let rb_ = rb;
        let e_ = ease;
        let ll_ = (b_ - a_).len();
        let u_ = (b_ - a_) / ll_;
        let m = ra_.max(rb_);
        Disc {
            a: a_,
            b: b_,
            ra: ra_,
            rb: rb_,
            e: e_,
            ll: ll_,
            u: u_,
            lo: a_.min(b_) - V3::splat(m),
            hi: a_.max(b_) + V3::splat(m),
        }
    }
}

impl Prim for Disc {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (dx, dy, dz) = (p[0] - self.a[0], p[1] - self.a[1], p[2] - self.a[2]);
        let t = dx * self.u[0] + dy * self.u[1] + dz * self.u[2];
        let r = (dx * dx + dy * dy + dz * dz - t * t).max(0.0).sqrt();
        let k = (self.rb - self.ra) / self.ll;
        let side = (r - self.ra - k * t.clamp(0.0, self.ll)) / (1.0 + k * k).sqrt();
        smax(side, (-t).max(t - self.ll), self.e)
    }
}

/// Discs along the z axis of L: rows of (z0, z1, r0, r1).
fn turned(
    l: Local,
    rows: &[(f64, f64, f64, f64)],
) -> Vec<Box<dyn Prim>> {
    rows.iter()
        .copied()
        .map(|(a, b, ra, rb)| {
            Box::new(Disc::new(l.p(v(0.0, 0.0, a)), l.p(v(0.0, 0.0, b)), ra * l.s, rb * l.s, 0.1)) as Box<dyn Prim>
        })
        .collect::<Vec<_>>()
}

fn axis_at(z: f64) -> V3 {
    at(
        interp(z, &COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), &COAT.iter().map(|r| r[3]).collect::<Vec<_>>()),
        interp(z, &COAT.iter().map(|r| r[0]).collect::<Vec<_>>(), &COAT.iter().map(|r| r[4]).collect::<Vec<_>>()),
        z,
    )
}

/// Surface point and outward normal at height z, deg from the front toward her left.
fn on_coat(f: &Field, z: f64, deg: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let q = f.surface_point(axis_at(z), v(a.sin(), -a.cos(), 0.0), 4.6).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

/// Local frame on a surface: x along it, y outward, z up.
fn tangent_frame(q: V3, n: V3) -> Local {
    let n = n.unit();
    let t = UP.cross(n).unit();
    Local { c: q, r: M3([-t, n, (-t).cross(n)]), s: 1.0 }
}

/// Trousers in sea boots, feet wide apart: the right one forward into the wind, the left braced behind.
fn legs(cfg: &Cfg, f: &mut Field) {
    for (hip, knee, ankle, yaw) in [
        (at(-1.4, 0.3, 11.5), at(-2.6, -1.5, 6.9), at(-2.9, -1.7, 2.0 + DECK), -24.0),
        (at(1.6, 0.8, 11.5), at(2.5, 0.8, 6.8), at(3.3, 2.0, 2.0 + DECK), 30.0),
    ] {
        f.add(Union(vec![Box::new(Cone(hip, knee, 2.0, 1.55)), Box::new(Cone(knee, ankle + UP * 3.0, 1.55, 1.35))], 0.4), 0.2);
        let l = Local { c: v(ankle[0], ankle[1], H + DECK - 0.05), r: rot(0.0, 0.0, yaw), s: 1.0 };
        let k = (knee - ankle).zip(v(1.0, 1.0, 0.0), |a, b| a * b) / (knee[2] - ankle[2]);
        let top = Local { c: l.c + k * 3.6, r: l.r, s: 1.0 };
        f.add(
            Union(
                vec![
                    Box::new(Cone(l.p(v(0.0, 0.1, 1.3)), top.p(v(0.0, 0.1, 5.0)), 1.12, 1.42)),
                    Box::new(l.ball(v(0.0, -1.05, 0.95), v(1.05, 1.75, 0.92))),
                    Box::new(l.ball(v(0.0, -2.1, 0.8), v(1.0, 1.0, 0.76))),
                ],
                0.45,
            ),
            0.05,
        );
        f.add(l.cuboid(v(0.0, -1.1, 0.25), v(1.1, 2.05, cfg.pick(0.3, 0.5)), 0.28, M3::ID), 0.05); // sole
        f.add(l.cuboid(v(0.0, 0.95, 0.35), v(0.92, 0.55, 0.4), 0.2, M3::ID), 0.05); // heel
        f.add(Ring(top.p(v(0.0, 0.1, 5.0)), UP, 1.42, cfg.pick(0.36, 0.44)), 0.05); // boot top
        for z in (if cfg.fdm { vec![] } else { vec![1.8, 2.45, 3.2] }).into_iter() {
            f.sub(l.cone(v(-1.4, -0.72 + 0.25 * (z - 1.9), z), v(1.4, -0.72 + 0.25 * (z - 1.9), z + 0.1), 0.12, 0.12), 0.12);
        }
    }
}

fn arms(st: &mut State, f: &mut Field) {
    let mouth = Local { c: HEAD_C, r: HEAD_R, s: HS };
    for (sx, s, hand, pole) in [
        (-1.0, at(-4.0, -0.5, 19.0), LANTERN_HAND, v(0.1, 0.8, -0.6)),
        (1.0, at(2.4, -0.5, 18.9), mouth.p(v(2.2, -2.35, -2.35)), v(1.0, -0.25, -0.75)),
    ] {
        let (e, w) = place::two_bone(s, hand, 4.9, 4.8, pole);
        let d = (w - e).unit();
        let w = w - d * 1.05;
        st.arms[sx] = (s, e, w, hand);
        let cuff = e + d * 2.3;
        let lee = WIND * 0.35 - UP * 0.2; // the sleeve bellies to leeward
        f.add(
            Union(
                vec![
                    Box::new(Cone(s, e, 1.6, 1.12)),
                    Box::new(Cone(e, cuff, 1.12, 1.2)),
                    Box::new(Cone(e + lee + d * 0.4, cuff + lee * 0.7, 1.0, 1.1)),
                    Box::new(Cone(s + d * 0.2 + lee * 0.3, (s + e) / 2.0 + lee, 1.4, 1.2)),
                ],
                0.5,
            ),
            0.4,
        );
        let inn = ((s - e).unit() + d).unit();
        let u = d.cross(inn).unit();
        for (ax, t, r) in
            [(d, 0.6, 0.3), (d, 1.3, 0.24), ((s - e).unit(), 0.6, 0.32), ((s - e).unit(), 1.5, 0.28), ((s - e).unit(), 2.4, 0.24)]
        {
            let m = (inn - ax * inn.dot(ax)).unit();
            let aa = linspace(-1.5, 1.5, 11).collect::<Vec<_>>();
            townsfolk::fold_path(
                f,
                &aa.iter().copied().map(|a| e + ax * (t + 0.25 * a * a)).collect::<Vec<_>>(),
                &aa.iter().copied().map(|a| m * a.cos() + u * a.sin()).collect::<Vec<_>>(),
                r,
                r * 0.8,
                0.2,
                true,
                0.0,
                2.8,
                1.6,
            );
        }
        f.add(Disc::new(cuff - d * 0.8, cuff + d * 0.75, 1.42, 1.62, 0.25), 0.05); // turned-back cuff
        f.add(Cone(e + d * 1.5, w, 0.9, 0.62), 0.06); // forearm
        f.add(Cone(w, hand - d * 0.4, 0.62, 0.68), 0.15);
    }
}

/// Buttons, belt, pocket flap, spyglass and collar.
fn dress(cfg: &Cfg, f: &mut Field) -> Result<()> {
    for z in (if cfg.fdm { vec![18.6, 16.9, 15.2] } else { vec![18.6, 16.9, 15.2, 10.7, 9.1] }).into_iter() {
        let (q, n) = on_coat(f, z, 3.0)?;
        f.add(tangent_frame(q, n).ball(v(0.0, 0.05, 0.0), v(0.42, 0.28, 0.42)), 0.03);
    }
    let shell = Coat::new(cfg, cfg.pick(0.42, 0.52));
    f.add(
        Func(|p: V3| shell.at(p).max((p[2] - H - 12.5 + 0.06 * p[0]).abs() - 0.6), at(-5.0, -4.0, 11.3), at(5.0, 5.0, 13.9)),
        0.05,
    );
    let (q, n) = on_coat(f, 12.5, 0.0)?;
    let l = tangent_frame(q, n.zip(v(1.0, 1.0, 0.0), |a, b| a * b));
    f.add(
        Diff(
            l.cuboid(v(0.0, 0.05, 0.0), v(0.95, 0.32, 0.9), 0.15, M3::ID),
            l.cuboid(v(0.0, 0.5, 0.0), v(0.55, cfg.pick(0.4, 0.25), 0.48), 0.08, M3::ID),
            0.03,
        ),
        0.04,
    );
    // brass spyglass pushed through the belt at the right front: eyepiece up, three draws, a bell at the lens
    let (mut q, n) = on_coat(f, 12.4, -50.0)?;
    let mut n = n.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let l = tangent_frame(q + n * 0.62, n);
    let g = Local { c: l.p(v(0.0, 0.0, 0.0)), r: l.r * rot(-6.0, -24.0, 0.0), s: 1.0 };
    let e = cfg.pick(0.52, 0.68);
    for d in turned(
        g,
        &[
            (-3.4, 1.0, 0.82, 0.82),
            (0.9, 2.5, 0.66, 0.66),
            (2.4, 4.0, e, e),
            (-3.7, -3.1, 1.02, 0.98),
            (-1.15, -0.8, 0.96, 0.96),
            (0.8, 1.2, 0.94, 0.94),
            (2.3, 2.7, 0.8, 0.8),
            (3.7, 4.15, 0.78, 0.7),
        ],
    )
    .into_iter()
    {
        f.add(d, 0.03);
    }
    if !cfg.fdm {
        f.sub(g.cone(v(0.0, 0.0, -4.6), v(0.0, 0.0, -3.95), 0.62, 0.62), 0.05); // lens
    }
    f.add(l.cuboid(v(0.0, 0.7, 0.0), v(1.5, cfg.pick(0.34, 0.5), 0.6), 0.25, M3::ID), 0.15); // the belt over it
    // drag folds: gathered above the belt and drawn across the chest and back toward the raised arm
    for (a, z0, z1, da) in [
        (-28.0, 13.5, 16.2, -14.0),
        (24.0, 13.5, 15.8, 8.0),
        (48.0, 13.4, 17.0, 6.0),
        (78.0, 13.4, 16.0, 10.0),
        (112.0, 13.4, 17.2, 4.0),
        (145.0, 13.4, 16.4, 14.0),
        (178.0, 13.4, 17.4, 16.0),
        (212.0, 13.4, 16.6, 18.0),
        (246.0, 13.5, 17.2, 10.0),
        (-34.0, 17.6, 19.0, -28.0),
        (150.0, 19.6, 18.6, 60.0),
        (165.0, 18.0, 17.6, 55.0),
    ] {
        let s = linspace(0.0, 1.0, 9).collect::<Vec<_>>();
        let aa = s.iter().copied().map(|t| (a + da * t + 3.0 * (4.0 * t).sin()).to_radians()).collect::<Vec<_>>();
        townsfolk::fold_path(
            f,
            &s.iter().copied().map(|t| z0 + (z1 - z0) * t).map(|z| axis_at(z)).collect::<Vec<_>>(),
            &aa.iter().copied().map(|b| v(b.sin(), -b.cos(), 0.0)).collect::<Vec<_>>(),
            0.42,
            0.22,
            0.25,
            true,
            0.0,
            4.6,
            1.6,
        );
    }
    for deg in [-88.0, 62.0] {
        // pocket flaps
        (q, n) = on_coat(f, 9.8, deg)?;
        f.add(tangent_frame(q, n).cuboid(v(0.0, 0.0, 0.0), v(1.2, cfg.pick(0.32, 0.45), 0.55), 0.18, M3::ID), 0.05);
    }
    // collar turned up against the wind, open at the throat
    let c = at(-0.9, -1.0, 21.6);
    let t = cfg.pick(0.36, 0.55);
    let collar = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let a = x.atan2(-y);
        let r = ((x / 1.08).powi(2) + y * y).sqrt();
        let rc = 2.0 + 0.24 * (z + 0.8) + 0.12 * (4.0 * a + 1.0).sin();
        let top = 1.35 - 0.35 * a.cos() + 0.15 * (3.0 * a).sin();
        smax(smax((r - rc).abs() - t, (z - top).max(-1.4 - z), 0.3) * 0.85, (0.62 - a.abs()) * r * 0.8, 0.3)
    };
    f.add(Func(collar, c - V3::splat(3.6), c + V3::splat(3.6)), 0.12);
    Ok(())
}

/// The panels the wind has torn loose: the left front of the coat and the back vent.
fn flying_cloth(cfg: &Cfg, f: &mut Field) {
    f.add(Flap::new(cfg, at(3.6, -2.3, 0.0), v(0.93, 0.36, 0.0), 6.0, 5.3, 11.9, 2.7, 0.8, 0.4, 0.58), 0.5);
    f.add(Flap::new(cfg, at(2.0, 3.6, 0.0), v(0.7, 0.71, 0.0), 5.4, 5.2, 11.8, 2.4, 0.8, 2.2, 0.58), 0.5);
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    let jj = Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() };
    f.add(Cone(at(-0.9, -0.9, 20.5), l.p(v(0.0, 0.4, -1.2)), 1.5, 1.3), 0.4); // neck
    let (body, det) = bandit::head_ops(cfg, &jj, false, false, 0.9, 1.0, true);
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    // shouting: the jaw dropped, lips drawn round an open mouth
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, -1.75, -2.45), v(0.72, 0.6, 0.5))),
                Box::new(l.ball(v(0.0, -1.3, -2.1), v(1.05, 0.9, 0.7))),
            ],
            0.3,
        ),
        0.25,
    );
    f.add(l.ball(v(0.0, -2.08, -1.7), v(0.78, 0.36, 0.88)), 0.2);
    f.sub(l.ball(v(0.0, -2.5, -1.7), v(cfg.pick(0.5, 0.48), 0.72, cfg.pick(0.62, 0.5))), 0.1);
    if !cfg.fdm {
        f.add(l.ball(v(0.0, -1.95, -2.12), v(0.3, 0.32, 0.14)), 0.05); // tongue
        f.add(l.cuboid(v(0.0, -2.12, -1.24), v(0.36, 0.12, 0.12), 0.05, M3::ID), 0.03); // upper teeth
        for sx in [-1.0, 1.0] {
            // sunken cheeks, folds and brow lines
            let qq = undead::spline(
                &[l.p(v(sx * 0.5, -2.36, -0.85)), l.p(v(sx * 0.95, -2.05, -1.3)), l.p(v(sx * 0.98, -1.8, -2.0))],
                5,
            );
            f.sub(Tube::new(&qq, &linspace(0.1, 0.07, qq.len()).collect::<Vec<_>>(), false), 0.07);
            f.sub(l.ball(v(sx * 1.38, -1.25, -1.25), v(0.22, 0.42, 0.4)), 0.35);
        }
    }
    f.add(l.ball(v(0.0, -2.72, -0.72), v(0.27, 0.3, 0.27)), 0.12); // sharp old nose
    for sx in [-1.0, 1.0] {
        // brows raised
        let qq = undead::spline(&[l.p(v(sx * 0.25, -2.28, 0.5)), l.p(v(sx * 0.7, -2.2, 0.72)), l.p(v(sx * 1.22, -1.8, 0.45))], 4);
        f.add(Tube::new(&qq, &linspace(cfg.r_feature(0.24), cfg.r_feature(0.18), qq.len()).collect::<Vec<_>>(), false), 0.08);
    }
    // grey hair: a mass at the nape, wisps blown back from under the cap, a braid whipping to leeward
    f.add(l.ball(v(0.0, 1.15, -0.5), v(1.65, 1.35, 1.6)), 0.3);
    let w = HEAD_R.inv(WIND);
    let mut rng = Rng::new(1693);
    for a in linspace(-118.0, 118.0, 15) {
        let t = a.to_radians();
        let d = v(t.sin(), t.cos(), 0.0);
        let p = v(0.0, 0.3, 0.75) + d.zip(v(1.78, 2.05, 0.0), |a, b| a * b);
        let e = p + (w - d * w.dot(d).min(0.0)).unit() * 1.1 + d * 0.2 + v(0.0, 0.2, -1.5 - rng.uniform(0.0, 0.5));
        f.add(
            Tube::new(
                &undead::spline(&[l.p(p), l.p((p + e) / 2.0 + d * 0.2), l.p(e)], 4),
                &linspace(0.0, 1.0, 9)
                    .map(|q| interp(q, &[0.0, 0.5, 1.0], &[0.48, 0.44, cfg.r_feature(0.2)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.1, 0.35),
        );
    }
    let b0 = l.p(v(0.7, 2.1, -0.9));
    let b = undead::spline(
        &[b0, b0 + WIND * 1.7 + UP * 0.35, b0 + WIND * 3.6 - UP * 0.45, b0 + WIND * 5.4 + UP * 0.5, b0 + WIND * 6.9 + UP * 1.3],
        8,
    );
    let s = linspace(0.0, 1.0, b.len()).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &b,
            &s.iter().copied().map(|q| interp(q, &[0.0, 0.8, 1.0], &[0.62, 0.46, 0.4]) + cfg.pick(0.0, 0.08)).collect::<Vec<_>>(),
            false,
        ),
        0.3,
    );
    let side = UP.cross(WIND);
    let _tot: f64 = 6.9;
    for i in 0..13 {
        // the plaits: lobes that cross alternately over the core
        let t = (i as f64 + 0.4) / 13.2;
        let c = V3(std::array::from_fn(|j| interp(t, &s, &b.iter().map(|r| r[j]).collect::<Vec<_>>())));
        for q in [side, -side] {
            let sg = if i % 2 != 0 { 1.0 } else { -1.0 };
            let r = 0.74 - 0.22 * t;
            f.add(
                Ellipsoid(
                    c + UP * sg * 0.36 * (1.0 - 0.3 * t) + q * 0.2,
                    v(r * 0.75, r * 1.05, r * 0.7),
                    M3([side, (WIND + UP * -sg * 0.7).unit(), side.cross((WIND + UP * -sg * 0.7).unit()).unit()]),
                ),
                0.05,
            );
        }
    }
    f.add(Ring(b[b.len() - 5], (b[b.len() - 1] - b[b.len() - 5]).unit(), 0.45, 0.24), 0.04); // tie
    for k in 0..3 {
        // loose end
        let e = b[b.len() - 1] + WIND * 1.0 + UP * (0.55 * (k as f64 - 1.0) + 0.2) + side * 0.25 * (k as f64 - 1.0);
        f.add(Cone(b[b.len() - 3], e, 0.45, cfg.r_feature(0.26)), 0.1);
    }
    // knitted cap pulled down over the ears: ribs up the crown, a rolled edge
    let kk = Local { c: l.p(v(0.0, 0.28, 0.85)), r: HEAD_R * rot(-10.0, 0.0, 0.0), s: HS };
    let c = *cfg;
    let cap = move |p: V3| {
        let V3([x, y, z]) = kk.r.inv(p - kk.c) / HS;
        let a = x.atan2(-y);
        let rho = ((x / 2.12).powi(2) + (y / 2.42).powi(2) + (z.max(0.0) / 2.25).powi(2)).sqrt();
        let rib = c.pick(0.1, 0.0) * (24.0 * a).cos() * ((x.hypot(y) - 0.7) / 0.8).clamp(0.0, 1.0);
        smax((rho - 1.0) * 2.05 - rib, -0.3 - z, 0.1) * 0.8
    };
    f.add(Func(cap, kk.c - V3::splat(2.9), kk.c + V3::splat(2.9)), 0.06);
    let aa = linspace(0.0, 2.0 * PI, 97).collect::<Vec<_>>();
    let roll = aa.iter().copied().map(|a| kk.p(v(2.1 * a.sin(), -2.4 * a.cos(), 0.12))).collect::<Vec<_>>();
    f.add(
        Tube::new(&roll, &aa.iter().copied().map(|h| 0.5 + cfg.pick(0.07, 0.0) * (24.0 * h).sin()).collect::<Vec<_>>(), false),
        0.05,
    );
    f.add(kk.ball(v(0.0, 0.1, 2.3), v(0.5, 0.5, 0.35)), 0.15); // gathered top
    st.crown = kk.p(v(0.0, 0.1, 2.65))[2] - H;
}

/// Left hand cupped beside the mouth, fingers together, thumb along the jaw.
fn calling_hand(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let (_s, _e, _w, hand) = st.arms[1.0];
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    let fwd = l.r * v(-0.05, -0.55, 0.85).unit();
    let palm = l.r * v(-1.0, 0.15, 0.1).unit();
    f.apply_ops(&figure::open_hand_ops(cfg, hand, fwd, palm, 1.2, 0.5, 0.0));
    let m = M3([palm.cross(fwd), palm, fwd]);
    f.add(Ellipsoid(hand + fwd * 1.25 + palm * 0.12, v(0.78, cfg.pick(0.27, 0.6), 0.9), m), 0.1); // closes the gaps between the fingers
}

fn lantern(cfg: &Cfg, st: &mut State, f: &mut Field) -> Local {
    let (_s, _e, w, hand) = st.arms[-1.0];
    let ax = (UP - WIND * 0.2).unit(); // swung to leeward on its bail
    let a = ax.cross(v(0.35, -1.0, 0.0)).unit();
    let r = cfg.r_haft(0.45);
    let c = hand - ax * 5.7;
    let l = Local { c, r: M3([a, ax.cross(a), ax]), s: 1.0 };
    let bail = undead::spline(
        &[(-1.75, 0.0, 1.6), (-1.95, 0.0, 3.4), (-1.5, 0.0, 5.2), (0.0, 0.0, 5.7), (1.5, 0.0, 5.2), (1.95, 0.0, 3.4), (1.75, 0.0, 1.6)]
            .into_iter()
            .map(|q| l.p(v(q.0, q.1, q.2)))
            .collect::<Vec<_>>(),
        6,
    );
    f.add(Tube::new(&bail, &vec![r; bail.len()], false), 0.05);
    let cap = cfg.pick(0.5, 0.75);
    for dd in turned(
        l,
        &[
            (-cfg.pick(3.55, 3.75), -3.1, 1.75, 1.75),
            (-3.15, -2.2, 1.55, 1.5),
            (-2.25, -1.85, 1.62, 1.1),
            (-1.9, -1.45, 0.98, 0.98),
            (1.6 - cap, 1.6, 1.25, 1.25),
            (1.45, 2.45, 0.92, 0.82),
            (2.35, 2.35 + cap, 1.3, 1.25),
            (2.3 + cap, 2.8 + cap, 1.15, 0.6),
        ],
    )
    .into_iter()
    {
        f.add(dd, 0.05); // foot, fount, burner; gallery, chimney and cap
    }
    f.add(l.cone(v(1.05, -0.75, -2.0), v(1.05, -0.75, -1.75), 0.4, 0.4), 0.05); // filler cap
    f.add(l.ball(v(0.0, 0.0, -0.1), v(1.35, 1.35, 1.6)), 0.05); // globe
    if !cfg.fdm {
        for k in 0..8 {
            // vents
            let t = k as f64 * PI / 4.0;
            f.sub(l.ball(v(0.92 * t.cos(), 0.92 * t.sin(), 2.0), v(0.17, 0.17, 0.24)), 0.03);
        }
    }
    let p = cfg.pick(0.36, 0.52);
    for sx in [-1.0, 1.0] {
        // side tubes
        let qq = undead::spline(
            &[(sx * 1.2, 0.0, -2.2), (sx * 1.85, 0.0, -1.5), (sx * 1.9, 0.0, 0.6), (sx * 1.6, 0.0, 1.6), (sx * 0.7, 0.0, 2.1)]
                .into_iter()
                .map(|q| l.p(v(q.0, q.1, q.2)))
                .collect::<Vec<_>>(),
            5,
        );
        f.add(Tube::new(&qq, &vec![p; qq.len()], false), 0.06);
    }
    for sy in [-1.0, 1.0] {
        // flame seen through the glass, front and back
        let fl = undead::spline(
            &[(0.0, sy * 1.12, -0.95), (0.08, sy * 1.28, -0.35), (-0.05, sy * 1.28, 0.2), (0.05, sy * 1.06, 0.95)]
                .into_iter()
                .map(|q| l.p(v(q.0, q.1, q.2)))
                .collect::<Vec<_>>(),
            4,
        );
        f.add(
            Tube::new(
                &fl,
                &linspace(0.0, 1.0, fl.len())
                    .map(|q| interp(q, &[0.0, 0.3, 0.65, 1.0], &[0.26, 0.42, 0.3, 0.16]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.05,
        );
    }
    f.add(Ring(l.p(v(0.0, 0.0, -0.1)), ax.unit(), 1.3, cfg.pick(0.22, 0.32)), 0.04); // guard wire round the globe
    let _d = (hand - w).unit();
    f.apply_ops(&human::grip_ops(cfg, hand, a, (UP * 0.35 - (w - hand) * -0.9).unit(), r, 1.08, 1.0, 245.0, true));
    l
}

/// Gallery floor: a round middle stone and two rings of wedge-shaped slabs with worn joints.
fn deck_ops(cfg: &Cfg, r_top: f64, seed: u64) -> Vec<Op> {
    let (n1, n2) = (Noise2::new(3.2, seed), Noise2::new(0.8, seed + 1));
    let rings = [(0.0, 2.9, 1.0, 0.0), (2.9, 7.0, 8.0, 0.25), (7.0, 13.0, 14.0, 0.1)];
    let tilt = Rng::new(seed).uniforms(-0.1, 0.1, 40);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let (r, a) = ((p[0] * p[0] + p[1] * p[1]).sqrt(), p[1].atan2(p[0]));
            let (mut gap, mut lev) = (9.0, 0.0);
            let mut k0 = 0;
            for (r0, r1, n, ph) in rings {
                let m = r >= r0 && r < r1;
                let mut g = (if r0 != 0.0 { r - r0 } else { 9.0 }).min(r1 - r);
                let s = (a + ph) * n / (2.0 * PI);
                if n > 1.0 {
                    g = g.min((s - s.round_ties_even()).abs() * 2.0 * PI / n * r);
                }
                gap = if m { g } else { gap };
                lev = if m { tilt[k0 + modulo(s.floor(), n) as usize] } else { lev };
                k0 += n as usize;
            }
            let e = (gap / 0.42).clamp(0.0, 1.0);
            let top = H + DECK - 0.42 * (1.0 - e).powi(2)
                + (lev + 0.06 * n1.at(p[0], p[1]) + cfg.pick(0.05, 0.0) * n2.at(p[0], p[1])) * e;
            let top = top - 0.6 * ((r - r_top + 1.1) / 0.9).clamp(0.0, 1.0).powi(2); // worn down to the rim
            (0.7 * (p[2] - top)).max(r - r_top - 1.0)
        }
    };
    vec![add(Func(fnfn, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.0)), 0.0)]
}

/// Point of the railing at the angle deg, z above the base.
fn rail(deg: f64, z: f64) -> V3 {
    at(RAIL_R * deg.to_radians().cos(), RAIL_R * deg.to_radians().sin(), z)
}

/// Curved iron railing behind her: posts with ball finials on flanged feet, two rails and thin bars.
fn railing_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let rr = cfg.pick(0.42, 0.52);
    let (a0, a1) = (97.0, 193.0);
    for (z, r) in [(7.6, rr + 0.08), (4.3, rr)] {
        let q = linspace(a0, a1, 30).map(|a| rail(a, z)).collect::<Vec<_>>();
        ops.push(add(Tube::new(&q, &vec![r; q.len()], false), 0.05));
    }
    for a in linspace(a0, a1, 4) {
        ops.push(add(Cone(rail(a, 0.0), rail(a, 8.1), 0.62, 0.56), 0.08));
        ops.push(add(Ellipsoid(rail(a, 8.75), v(0.88, 0.88, 0.88), M3::ID), 0.12));
        ops.push(add(Cone(rail(a, 0.2), rail(a, DECK + 0.45), 1.15, 1.0), 0.1));
        ops.push(add(Ring(rail(a, 7.6), UP, 0.6, 0.28), 0.05));
        ops.push(add(Ring(rail(a, 4.3), UP, 0.58, 0.26), 0.05));
    }
    for a in linspace(a0, a1, 10) {
        // bars below the middle rail
        if linspace(a0, a1, 4).map(|b| (a - b).abs()).fold(f64::INFINITY, f64::min) > 4.0 {
            ops.push(add(Cone(rail(a, 0.1), rail(a, 4.3), cfg.pick(0.34, 0.52), cfg.pick(0.34, 0.52)), 0.06));
        }
    }
    ops
}

/// Herring gull on the top rail, leaning into the wind with its wings half raised to keep its footing.
fn gull_ops(cfg: &Cfg) -> Vec<Op> {
    let foot = rail(145.0, 8.0);
    // frame: -y is its front (faces the wind)
    let yaw = (-WIND[0]).atan2(WIND[1]).to_degrees() + 0.0;
    let l = Local { c: foot, r: rot(0.0, 0.0, yaw) * rot(10.0, 0.0, 0.0), s: 1.12 };
    let t = cfg.pick(0.48, 0.76);
    let mut ops = vec![
        add(l.ell(v(0.0, 0.15, 1.55), v(0.9, 1.65, 0.88), rot(-6.0, 0.0, 0.0)), 0.0),
        add(l.ball(v(0.0, -1.35, 2.35), v(0.58, 0.72, 0.6)), 0.45),
        add(Cone(l.p(v(0.0, -1.8, 2.35)), l.p(v(0.0, -2.8, 2.15)), 0.33, cfg.r_feature(0.18)), 0.08),
        add(l.sphere(v(0.0, -2.65, 2.02), cfg.pick(0.18, 0.28)), 0.05),
        add(l.cuboid(v(0.0, 2.1, 1.35), v(0.55, 0.9, t), t * 0.6, rot(4.0, 0.0, 0.0)), 0.15),
    ];
    for s in [-1.0, 1.0] {
        // wing: an arm rising out from the shoulder, the hand swept back, with overlapping flight feathers
        let (a, b, c) = (v(s * 0.6, -0.5, 1.9), v(s * 1.65, -0.8, 3.5), v(s * 2.0, 1.0, 4.6));
        ops.push(add(Cone(l.p(a), l.p(b), 0.52, 0.42), 0.2));
        ops.push(add(Cone(l.p(b), l.p(c), 0.42, cfg.pick(0.4, 0.58)), 0.12));
        for (_i, q) in linspace(0.0, 1.0, 7).enumerate() {
            let root = a + (b - a) * 1.0_f64.min(q * 1.7) + (c - b) * 0.0_f64.max((q * 1.7 - 1.0) / 0.7) * 0.75;
            let tip = root + v(s * (0.1 + 0.35 * q), 1.8 + 0.3 * q, -0.1 + 0.5 * q);
            let f1 = Tube::new(
                &[l.p(root), l.p((root + tip) / 2.0 + v(0.0, 0.0, 0.1)), l.p(tip)],
                &[t * 1.15, t * 1.2, cfg.pick(0.42, 0.68)],
                false,
            );
            ops.push(add(f1, cfg.pick(0.1, 0.4)));
        }
        ops.push(add(l.sphere(v(s * 0.47, -1.55, 2.52), 0.15), 0.03));
        ops.push(add(
            Cone(
                l.p(v(s * 0.4, 0.1, 0.95)),
                foot + (l.p(v(s * 0.45, 0.0, 0.0)) - foot),
                cfg.pick(0.32, 0.5),
                cfg.pick(0.32, 0.5),
            ),
            0.1,
        ));
        ops.push(add(l.ball(v(s * 0.45, -0.3, 0.0), v(0.42, 0.62, 0.24)), 0.08));
    }
    ops
}

/// A coil of rope: stacked turns and the loose end across the stones.
fn coil_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let rr = cfg.pick(0.52, 0.66);
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(0.0, 2.6 * 2.0 * PI, 120) {
        pts.push(c + v(2.0 * a.cos(), 2.0 * a.sin(), rr * 0.8 + 1.5 * rr * a / (2.0 * PI)));
    }
    let e = pts[pts.len() - 1] - c;
    pts.extend(
        undead::spline(
            &[pts[pts.len() - 1], c + v(-2.6, -1.9, e[2] - 0.6), c + v(-3.5, -2.2, rr * 0.8), c + v(-5.0, -1.6, rr * 0.7)],
            6,
        )[1..]
            .to_vec(),
    );
    let ops = vec![add(Tube::new(&pts, &vec![rr; pts.len()], false), 0.04), add(Cone(c - UP * 0.3, c + UP * 0.3, 1.6, 1.6), 0.1)];
    if cfg.fdm {
        ops
    } else {
        {
            let mut all: Vec<Op> = ops;
            all.extend(parts::rope(&pts, rr * 0.98));
            all
        }
    }
}

/// Conical oil can with a long spout, a strap handle and a screw cap.
fn oil_can_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let l = Local { c, r: rot(0.0, 0.0, -35.0), s: 1.0 };
    let rh = cfg.pick(0.36, 0.52);
    let mut ops = turned(l, &[(-0.3, 0.35, 1.75, 1.75), (0.3, 1.8, 1.6, 1.6), (1.75, 2.95, 1.55, 0.62), (2.9, 3.35, 0.85, 0.85)])
        .into_iter()
        .map(|d| add(d, 0.05))
        .collect::<Vec<_>>();
    ops.push(add(Ring(l.p(v(0.0, 0.0, 1.75)), UP, 1.55, 0.24), 0.04));
    let sp =
        undead::spline(&[l.p(v(-1.1, 0.0, 1.0)), l.p(v(-2.0, 0.0, 1.9)), l.p(v(-2.35, 0.0, 3.0)), l.p(v(-2.95, 0.0, 3.6))], 5);
    ops.push(add(Tube::new(&sp, &linspace(0.55, cfg.pick(0.33, 0.52), sp.len()).collect::<Vec<_>>(), false), 0.1));
    let hd = undead::spline(&[l.p(v(1.4, 0.0, 0.9)), l.p(v(2.4, 0.0, 1.5)), l.p(v(2.2, 0.0, 3.0)), l.p(v(0.6, 0.0, 3.0))], 5);
    ops.push(add(Tube::new(&hd, &vec![rh; hd.len()], false), 0.08));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1693;
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 30.5), cfg.vox(0.112));
    legs(cfg, &mut f);
    let flap = Func(
        {
            let cfg = *cfg;
            move |p: V3| {
                (0.8 * ((p[0] - 0.5).abs() - 1.15 * ((H + 10.0 - p[2]) / 3.6).clamp(0.0, 1.0)))
                    .max((p[1] + cfg.pick(1.0, 2.0)).max(p[2] - H - 10.0))
            }
        },
        at(-1.6, -6.0, 4.5),
        at(2.6, -0.7, 10.2),
    );
    f.add(Diff(Coat::new(cfg, 0.0), flap, cfg.pick(0.25, 0.9)), 0.05);
    dress(cfg, &mut f)?;
    flying_cloth(cfg, &mut f);
    arms(&mut st, &mut f);
    head(cfg, &mut st, &mut f);
    calling_hand(cfg, &mut st, &mut f);
    lantern(cfg, &mut st, &mut f);
    let noise = Noise3::new(0.9, seed);
    f.map(|p, d| {
        let band = d.abs() < 0.35;
        let w = (H + 20.0 - p[2]).clamp(0.0, 1.0) * f64::from(p[0] > -4.5);
        if band { d + cfg.pick(0.045, 0.02) * w * noise.at(p) } else { d }
    });
    f.map(|p, d| d.max(H - 0.6 - p[2]));
    f.fill_voids();
    let m = f.to_solid()?;
    let rails = railing_ops(cfg);
    let gops = {
        let mut all: Vec<Op> = deck_ops(cfg, r_top, seed);
        all.extend(rails);
        all.extend(gull_ops(cfg));
        all.extend(coil_ops(cfg, at(5.6, -5.7, DECK)));
        all.extend(oil_can_ops(cfg, at(-7.0, -5.6, DECK)));
        all
    };
    let mut ground = Field::from_ops(&gops, cfg.vox(0.112), 0.6);
    ground.map(|p, d| d.max(H - 0.6 - p[2]));
    ground.map(|p, d| {
        let rim = (p[0].powi(2) + p[1].powi(2)).sqrt() - (if p[2] < H + 1.2 { r_top - 0.2 } else { r - 0.1 });
        d.max(rim)
    });
    ground.fill_voids();
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&m);
    let out = largest(out);
    figure(out, &[("crown", st.crown)])
}
