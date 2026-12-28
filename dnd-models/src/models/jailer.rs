//! Jailer (#1690), Medium NPC, 25 mm base: a thickset half-orc on the night round, robbed while he looks for the right key.
use crate::figure;
use crate::bases::heightfield;
use crate::bases::Style;
use crate::geom::modulo;
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::figure;
use crate::kits::human;
use crate::kits::human::Pchip;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::undead;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const H: f64 = 3.2;
const HEAD_C: V3 = v(0.55, -2.0, 22.099999999999998);
const HS: f64 = 1.12;
const HEAD_R: M3 = M3([
    v(0.896604629175613, -0.437303296707956, 0.0697564737441253),
    v(0.3904905963571605, 0.8550488439647128, 0.3411869994463997),
    v(-0.20884739188577534, -0.2786705960860632, 0.9374035767904598),
]);
const LAMP_HAND: V3 = v(7.7, -4.0, 22.8);
const KEY_HAND: V3 = v(-4.3, -6.5, 16.6);
/// the ring runs through the fist along this axis
const KEY_AX: V3 = v(0.9467393641215709, -0.29897032551207503, 0.11958813020483);
const RING_R: f64 = 2.05;
const DOOR_Y: f64 = 7.0;
const BARS: [f64; 5] = [-5.9, -3.7, -1.5, 0.7, 2.9];
/// prisoner's hand, round the spare key
const THIEF_HAND: V3 = v(-0.5, 4.0, 9.7);
const PHEAD: V3 = v(-2.6, 8.55, 12.5);
const PHS: f64 = 0.8;
const ROWS: [[f64; 5]; 9] = [
    [4.3, 3.75, 3.3, 1.0, -0.2],
    [6.0, 3.65, 3.2, 1.0, -0.25],
    [7.6, 3.6, 3.2, 1.0, -0.35],
    [9.4, 3.85, 3.55, 1.0, -0.65],
    [11.2, 3.8, 3.4, 0.95, -0.7],
    [13.0, 3.7, 2.85, 0.9, -0.6],
    [14.8, 3.4, 2.35, 0.85, -0.6],
    [16.0, 2.3, 1.8, 0.75, -0.7],
    [16.9, 1.3, 1.3, 0.7, -0.9],
];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[1]).collect::<Vec<_>>()));
static RY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[2]).collect::<Vec<_>>()));
static CX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[3]).collect::<Vec<_>>()));
static CY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ROWS.iter().map(|r| r[0]).collect::<Vec<_>>(), ROWS.iter().map(|r| r[4]).collect::<Vec<_>>()));
const SH: Pair<V3> = Pair([v(-2.8, -0.9, 17.9), v(4.55, -0.9, 18.1)]);
const BELT: f64 = 7.7;
/// of the jerkin
const HEM: f64 = 6.0;
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Mail relief: staggered rings (domes on FDM) over the surface coordinates u (round) and v (along), in mm.
fn rings(cfg: &Cfg, u: f64, vv: f64) -> f64 {
    let p = cfg.pick(0.95, 1.7);
    let q = p * 0.8;
    let row = (vv / q).floor();
    let du = modulo(u / p + 0.5 * modulo(row, 2.0), 1.0) - 0.5;
    let dv = modulo(vv / q, 1.0) - 0.5;
    let r = (du * p).hypot(dv * q);
    if cfg.fdm {
        return 0.24 * (1.0 - (r / 0.8).powi(2)).clamp(0.0, 1.0);
    }
    0.17 * (-((r - 0.27) / 0.13).powi(2)).exp()
}

/// Tapered sleeve of mail from a to b, flat-ended at b.
struct MailCone {
    cfg: Cfg,
    a: V3,
    b: V3,
    ra: f64,
    rb: f64,
    axes: (V3, V3, V3),
}

impl MailCone {
    fn new(cfg: &Cfg, a: V3, b: V3, ra: f64, rb: f64) -> MailCone {
        MailCone { cfg: *cfg, a, b, ra, rb, axes: frame(b - a, UP) }
    }
}

impl Prim for MailCone {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.ra.max(self.rb) + 0.3);
        (self.a.min(self.b) - m, self.a.max(self.b) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let (d, l, pitch) = (p - self.a, (self.b - self.a).len(), self.cfg.pick(0.95, 1.7));
        let (x, y, z) = (d.dot(self.axes.0), d.dot(self.axes.1), d.dot(self.axes.2));
        let (r, th) = (x.hypot(y), y.atan2(x));
        let rc = self.ra + (self.rb - self.ra) * (z / l).clamp(0.0, 1.0);
        let n = (2.0 * PI * self.rb / pitch).round_ties_even().max(6.0);
        let d = r - rc - rings(&self.cfg, th / (2.0 * PI) * n * pitch, z);
        smax(d * 0.85, (-z - 0.6).max(z - l), 0.15)
    }
}

/// Half-angle of the open neck of the jerkin.
fn neck_edge(z: f64) -> f64 {
    interp(z, &[12.6, 13.4, 15.0, 16.2], &[0.0, 0.2, 0.62, 1.0])
}

struct Body {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Body {
    fn new(cfg: &Cfg) -> Body {
        Body { lo: at(-4.2, -5.2, 3.6), hi: at(6.2, 4.2, 17.3), cfg: *cfg }
    }
}

impl Prim for Body {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z = (p[2] - H).clamp(ROWS[0][0], ROWS[ROWS.len() - 1][0]);
        let (rx, ry) = (RX.at(z), RY.at(z));
        let (x, y) = (p[0] - CX.at(z), p[1] - CY.at(z));
        let (th, r) = (x.atan2(-y), (x * x + y * y).sqrt());
        let rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let a = th.abs();
        let slit = ((0.13 + 0.05 * (HEM - z) - a) * 3.4 / 0.3).clamp(0.0, 1.0) * ((BELT - 0.4 - z) / 0.3).clamp(0.0, 1.0); // split up the front of the skirts
        let on = ((a - neck_edge(z)) * 3.2 / 0.3).clamp(0.0, 1.0)
            * ((z - HEM - 0.2 * (5.0 * th).sin()) / 0.25).clamp(0.0, 1.0)
            * (1.0 - slit);
        let fold = ((12.5 - z) / 5.0).clamp(0.0, 1.0) * 0.1 * (11.0 * th + 0.5).cos() * ((z - HEM + 2.0) / 2.0).clamp(0.0, 1.0);
        let nr = self.cfg.choose(24, 14) as f64;
        let p2 = self.cfg.pick(0.95, 1.7);
        let low = ((HEM + 0.3 - z) / 0.3).clamp(0.0, 1.0);
        let fl = low * 0.16 * (6.0 * th + 0.4).cos() * ((HEM - z) / 1.5).clamp(0.0, 1.0);
        let rc = rc + on * (0.45 + fold) + (1.0 - on) * (rings(&self.cfg, th / (2.0 * PI) * nr * p2, z) + fl);
        let rc = if r < 0.6 { 1.0 } else { rc };
        let hem = ROWS[0][0] + H + 0.2 * (7.0 * th).sin() + slit * 1.1;
        smax(0.8 * (r - rc), (hem - p[2]).max(p[2] - H - ROWS[ROWS.len() - 1][0]), 0.3)
    }
}

fn on_body(f: &Field, th: f64, z: f64, t_max: f64) -> Result<(V3, V3)> {
    let n = v(th.sin(), -th.cos(), 0.0);
    let q = f.surface_point(at(CX.at(z), CY.at(z), z), n, t_max).ok_or("no surface here")?;
    Ok((q, human::grad(f, q)))
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (sx, hip, knee, ankle, fwd) in [
        (-1.0, at(-0.6, 0.0, 5.6), at(-1.5, -1.3, 4.0), at(-1.7, -0.9, 1.8), (-0.45, -1.0)),
        (1.0, at(2.5, 0.0, 5.6), at(3.4, 0.0, 4.0), at(3.5, 1.0, 1.8), (0.5, -1.0)),
    ] {
        let top = ankle + UP * 1.0;
        f.add(Union(vec![Box::new(Cone(hip, knee, 1.75, 1.5)), Box::new(Cone(knee, top, 1.5, 1.35))], 0.4), 0.3);
        let (body, det) = figure::boot_ops(ankle, [fwd.0, fwd.1], 1.05, H + 0.2);
        f.apply_ops(&body);
        f.apply_ops(&det);
        // boot strap and buckle
        let (c, fw) = (ankle + UP * 0.9, v(fwd.0, fwd.1, 0.0).unit());
        f.add(Ring(c, UP, 1.28, cfg.pick(0.24, 0.32)), 0.05);
        f.add(Cuboid(c + (fw + v(sx * 0.9, 0.0, 0.0)).unit() * 1.35, v(0.38, 0.38, 0.42), 0.1, M3::ID), 0.05);
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    f.add(Body::new(cfg), 0.15);
    // seam and laces down the front, below the open neck
    let zs = linspace(12.4, 8.8, 13).collect::<Vec<_>>();
    let p = {
        let mut list = Vec::new();
        for z in zs.iter().copied() {
            list.push(on_body(f, 0.0, z, 6.0)?);
        }
        list
    };
    if !cfg.fdm {
        f.sub(Tube::new(&p.iter().copied().map(|(q, _)| q).collect::<Vec<_>>(), &vec![0.17; p.len()], false), 0.05);
    }
    for z in linspace(12.0, 9.2, cfg.choose(5, 3)) {
        for g in (if !cfg.fdm { vec![-1.0, 1.0] } else { vec![1.0] }).into_iter() {
            let ((a, na), (b, nb)) = (on_body(f, -0.17 * g, z - 0.28, 6.0)?, on_body(f, 0.17 * g, z + 0.28, 6.0)?);
            f.add(Cone(a + na * 0.05, b + nb * 0.05, cfg.pick(0.17, 0.45), cfg.pick(0.17, 0.45)), 0.03);
        }
    }
    // rolled edge round the neck opening
    let mut qq: Vec<V3> = Vec::new();
    for z in linspace(16.0, 12.7, 9) {
        qq.push(on_body(f, -neck_edge(z) - 0.04, z, 6.0)?.0);
    }
    for z in linspace(12.7, 16.0, 9) {
        qq.push(on_body(f, neck_edge(z) + 0.04, z, 6.0)?.0);
    }
    f.add(Tube::new(&qq, &vec![cfg.pick(0.24, 0.42); qq.len()], false), 0.06);
    // studs over the shoulders and down the chest
    for (z, ths) in [(13.6, (0.75, 1.15)), (12.0, (0.6, 1.05)), (10.4, (0.55, 1.0))] {
        for th in [ths.0, ths.1] {
            for g in [-1.0, 1.0] {
                let (q, n) = on_body(f, g * th, z, 6.0)?;
                f.add(Sphere(q + n * 0.02, cfg.pick(0.3, 0.42)), 0.04);
            }
        }
    }
    // belt and buckle
    let ring = {
        let mut list = Vec::new();
        for t in linspace(0.0, 2.0 * PI, 37).collect::<Vec<_>>()[..linspace(0.0, 2.0 * PI, 37).collect::<Vec<_>>().len() - 1]
            .iter()
            .copied()
        {
            list.push(on_body(f, t, BELT, 6.0)?);
        }
        list
    };
    biped::strap(
        cfg,
        f,
        &ring.iter().copied().map(|(q, n)| (q + n * 0.05, n)).collect::<Vec<_>>(),
        1.35,
        cfg.pick(0.5, 0.6),
        0.05,
        true,
        0,
        0.28,
    );
    let (q, n) = on_body(f, 0.0, BELT, 6.0)?;
    let bb = Local { c: q + n * 0.1, r: M3([UP.cross(n), n, UP]), s: 1.0 };
    f.add(bb.cuboid(v(0.0, 0.0, 0.0), v(1.15, 0.4, 1.0), 0.2, M3::ID), 0.04);
    if !cfg.fdm {
        f.sub(bb.cuboid(v(0.0, 0.45, 0.0), v(0.7, 0.3, 0.55), 0.1, M3::ID), 0.04);
        f.add(bb.cone(v(-0.75, 0.32, 0.0), v(0.7, 0.32, 0.0), 0.19, 0.19), 0.03);
    }
    // back seam
    if !cfg.fdm {
        f.sub(
            Tube::new(
                &{
                    let mut list = Vec::new();
                    for z in linspace(15.2, 9.2, 14) {
                        list.push(on_body(f, PI, z, 6.0)?.0);
                    }
                    list
                },
                &vec![0.14; 14],
                false,
            ),
            0.05,
        );
    }
    Ok(())
}

/// Knobbed cudgel through a loop at his right hip.
fn cudgel(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let (q, n) = on_body(f, -1.75, BELT, 6.0)?;
    let d = v(-0.1, 0.28, -1.0).unit();
    let c = q + n * 0.7;
    f.add(Tube::new(&[c - d * 2.6, c - d * 0.6, c + d * 2.0, c + d * 4.4], &[0.55, 0.55, 0.72, 0.98], false), 0.08);
    f.add(Sphere(c - d * 2.8, 0.72), 0.08);
    f.add(Ring(c, d.unit(), 0.68, cfg.pick(0.3, 0.42)), 0.08);
    let (u, vv, _) = frame(d, UP);
    for (i, a) in (0..cfg.choose(9, 6)).map(|i| (2.0 * PI) * i as f64 / (cfg.choose(9, 6)) as f64).enumerate() {
        // iron studs
        let e = u * a.cos() + vv * a.sin();
        f.add(Sphere(c + d * (2.9 + 0.85 * (i % 2) as f64) + e * (0.86 + 0.07 * (i % 2) as f64), cfg.pick(0.27, 0.38)), 0.04);
    }
    Ok(())
}

/// Key hanging from p along d; its bow and bit lie in the plane of d and flat.
fn key(cfg: &Cfg, f: &mut Field, p: V3, d: V3, flat: V3, ln: f64, s: f64, bow: bool) {
    let d = d.unit();
    let e = (flat - d * flat.dot(d)).unit();
    let n = d.cross(e);
    let r = cfg.pick(0.34, 0.52);
    if bow {
        f.add(Ring(p + d * 0.75 * s, n.unit(), 0.72 * s, cfg.pick(0.31, 0.5)), 0.04);
    }
    let (a, b) = (p + d * 1.5 * s, p + d * (1.4 * s + ln));
    f.add(Cone(a, b, r, r), 0.05);
    f.add(Sphere(a + d * 0.2, r + 0.13), 0.05);
    let m = M3([e, n, d]);
    f.add(Cuboid(b - d * 0.55 + e * 0.7, v(0.75, cfg.pick(0.33, 0.5), 0.72), 0.1, m), 0.04);
    if !cfg.fdm {
        f.sub(Cuboid(b - d * 0.55 + e * 1.2, v(0.45, 0.6, 0.16), 0.03, m), 0.03);
    }
}

fn key_ring(cfg: &Cfg, f: &mut Field) {
    let dn = (-UP - KEY_AX * (-UP).dot(KEY_AX)).unit();
    let c = KEY_HAND + dn * RING_R;
    let n = KEY_AX.cross(dn);
    f.add(Ring(c, n.unit(), RING_R, cfg.pick(0.36, 0.52)), 0.05);
    for (i, a) in cfg.choose(vec![-62.0_f64, -22.0, 20.0, 60.0], vec![-52.0, 0.0, 52.0]).into_iter().enumerate() {
        let t = a.to_radians();
        let e = dn * t.cos() + KEY_AX * t.sin();
        let d = (-UP + KEY_AX * t.sin() * 0.75 + n * 0.22 * (-1.0_f64).powf(i as f64)).unit();
        key(
            cfg,
            f,
            c + e * (RING_R - 0.25),
            d,
            (if a > 0.0 { KEY_AX } else { -KEY_AX }) + n * 0.3,
            [2.5, 2.1, 2.7, 2.2][i],
            0.95,
            true,
        );
    }
    // the key he is looking at, thumbed up out of the fist
    key(cfg, f, KEY_HAND + UP * 0.7, UP + v(0.05, -0.12, 0.0), KEY_AX, 2.9, 1.0, true);
}

fn lantern(cfg: &Cfg, f: &mut Field) {
    let c = LAMP_HAND - UP * 5.0;
    let l = Local { c, r: rot(3.0, 4.0, 20.0), s: 1.0 };
    f.add(Ring(l.p(v(0.0, 0.0, 3.35)) + UP * 0.35, v(0.35, 1.0, 0.0).unit(), 1.25, cfg.pick(0.34, 0.5)), 0.05); // bail through the fist
    f.add(sculpt::disc(l.p(v(0.0, 0.0, -2.3)), l.p(v(0.0, 0.0, -1.75)), 1.75, 1.75, 0.15), 0.04);
    f.add(sculpt::disc(l.p(v(0.0, 0.0, -1.8)), l.p(v(0.0, 0.0, -1.45)), 1.5, 1.35, 0.1), 0.04);
    f.add(sculpt::disc(l.p(v(0.0, 0.0, 1.2)), l.p(v(0.0, 0.0, 1.65)), 1.75, 1.75, 0.15), 0.04);
    f.add(sculpt::disc(l.p(v(0.0, 0.0, 1.6)), l.p(v(0.0, 0.0, 2.75)), 1.6, 0.65, 0.12), 0.05);
    f.add(sculpt::disc(l.p(v(0.0, 0.0, 2.6)), l.p(v(0.0, 0.0, 3.15)), 0.8, 0.7, 0.12), 0.05);
    f.add(sculpt::disc(l.p(v(0.0, 0.0, -1.7)), l.p(v(0.0, 0.0, 1.4)), 1.12, 1.12, 0.1), 0.04); // glass, solid
    let m = cfg.choose(6, 5);
    for i in 0..m {
        let a = 2.0 * PI * i as f64 / m as f64 + 0.3;
        let e = v(a.cos(), a.sin(), 0.0) * 1.42;
        f.add(l.cone(e + v(0.0, 0.0, -1.8), e + v(0.0, 0.0, 1.4), cfg.pick(0.31, 0.42), cfg.pick(0.31, 0.42)), 0.05);
    }
    f.add(Ring(l.p(v(0.0, 0.0, -0.1)), l.r.0[2].unit(), 1.4, cfg.pick(0.27, 0.36)), 0.05);
    if !cfg.fdm {
        // flame behind the glass, on the panes toward the front
        for i in 0..m {
            let a = 2.0 * PI * (i as f64 + 0.5) / m as f64 + 0.3;
            let e = v(a.cos(), a.sin(), 0.0) * 1.08;
            f.add(
                Tube::new(
                    &[l.p(e + v(0.0, 0.0, -1.2)), l.p(e + v(0.0, 0.0, -0.75)), l.p(e * 1.02 + v(0.0, 0.0, 0.75))],
                    &[0.22, 0.3, 0.1],
                    false,
                ),
                0.05,
            );
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let mut j = Joints { s: 1.18, ..Joints::default() };
    let out = Pair([v(-0.55, -0.75, 0.5).unit(), v(0.3, 1.0, -0.15).unit()]);
    let tgt = Pair([KEY_HAND + v(-0.5, 1.0, -0.1), LAMP_HAND + v(0.1, 1.2, -0.5)]);
    for (sx, l1, l2, pole) in [(-1.0, 4.6, 4.6, v(-1.0, 0.1, -0.5)), (1.0, 4.4, 4.6, v(0.75, 0.3, -1.0))] {
        let (e, w) = place::two_bone(SH[sx], tgt[sx], l1, l2, pole);
        let (d, b) = ((w - e).unit(), (e - SH[sx]).unit());
        let (new0, new1, new2) = (SH[sx], e, w - d * 0.6);
        j.sh[sx] = new0;
        j.elbow[sx] = new1;
        j.wrist[sx] = new2;
        f.add(Sphere(SH[sx] + v(-sx * 0.4, 0.0, 0.0), 1.7), 0.5);
        f.apply_ops(&bandit::arm_ops(&j, sx, 1.0, true));
        f.add(MailCone::new(cfg, SH[sx] + b * 0.5, SH[sx] + b * (l1 - 0.9), 1.5, 1.45), 0.1);
        // shoulder of the jerkin: a stitched cap over the mail
        f.add(Ellipsoid(SH[sx] + b * 0.15 - v(sx * 0.1, 0.0, 0.0), v(1.85, 1.85, 1.45), place::frame(b, UP)), 0.15);
        f.add(Ring(SH[sx] + b * 0.85, b.unit(), 1.6, cfg.pick(0.27, 0.36)), 0.06);
        // bracer laced over the forearm
        let (a, bb) = (e + (w - e) * 0.36, e + (w - e) * 0.74);
        f.add(Cone(a, bb, 1.02, 0.85), 0.05);
        for (q, r) in [(a, 1.02), ((a + bb) / 2.0, 0.98), (bb, 0.86)] {
            f.add(Ring(q, d.unit(), r, cfg.pick(0.21, 0.32)), 0.05);
        }
    }
    f.apply_ops(&human::grip_ops(cfg, KEY_HAND, KEY_AX, v(-0.35, 0.75, 0.35).unit(), 0.42, 1.28, 1.0, 245.0, true));
    f.apply_ops(&human::grip_ops(
        cfg,
        LAMP_HAND,
        v(1.0, -0.35, 0.0).unit(),
        out[1.0],
        cfg.pick(0.4, 0.5),
        1.28,
        -1.0,
        245.0,
        true,
    ));
}

fn head(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(at(0.75, -0.7, 15.6), l.p(v(0.0, 0.4, -1.3)), 1.8, 1.65), 0.5);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.45, 0.0, false);
    f.apply_ops(&body);
    for sx in [-1.0, 1.0] {
        // heavy jowls
        f.add(l.ball(v(sx * 1.15, -1.0, -1.75), v(0.75, 0.9, 0.85)), 0.3);
    }
    f.add(l.ball(v(0.0, -1.85, -2.05), v(1.2, 0.85, 0.65)), 0.3);
    f.apply_ops(&det);
    f.add(l.ball(v(0.0, -2.35, -0.72), v(0.72, 0.5, 0.42)), 0.15); // broad flat nose
    for sx in [-1.0, 1.0] {
        f.add(l.sphere(v(sx * 0.52, -2.35, -0.8), 0.34), 0.1);
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.27, -2.75, -0.98), 0.15), 0.05);
        }
        let up = if sx > 0.0 { 0.32 } else { 0.0 }; // one brow up, the other eye screwed small
        f.sub(l.ell(v(sx * 0.72, -2.2, 0.06), v(0.52, 0.36, 0.3 + 0.35 * up), rot(0.0, -sx * 8.0, 0.0)), 0.08);
        f.add(l.sphere(v(sx * 0.7, -1.82, 0.05), 0.42), 0.03);
        if !cfg.fdm {
            f.sub(l.sphere(v(sx * 0.68 - 0.06, -2.24, -0.05), 0.13), 0.03);
            if sx < 0.0 {
                f.add(l.ball(v(sx * 0.7, -2.1, -0.28), v(0.5, 0.24, 0.17)), 0.06); // squeezed lower lid
            }
        }
        let q = vec![
            l.p(v(sx * 0.3, -2.33, 0.42 + up * 0.8)),
            l.p(v(sx * 0.85, -2.2, 0.55 + up * 1.4)),
            l.p(v(sx * 1.45, -1.65, 0.5 + up)),
        ];
        f.add(Tube::new(&q, &[cfg.pick(0.32, 0.55), cfg.pick(0.36, 0.58), cfg.pick(0.3, 0.55)], false), 0.08);
        // pointed ears: the right one torn short, the left one ringed
        let tip = v(sx * 2.8, 0.95, 0.2);
        f.add(l.cone(v(sx * 1.6, 0.25, -0.45), tip, 0.74, cfg.r_feature(0.3)), 0.2);
        if !cfg.fdm {
            f.sub(l.cone(v(sx * 1.95, -0.4, -0.35), v(sx * 2.45, 0.3, 0.0), 0.3, 0.14), 0.12);
        }
        // sideburns: stiff locks down the jaw
        for i in 0..cfg.choose(5, 3) {
            let t = i as f64 / cfg.choose(4, 2) as f64;
            let a = l.p(v(sx * (1.72 - 0.1 * t), -0.35 - 0.75 * t, -0.75 - 0.75 * t));
            f.add(
                Tube::new(
                    &[
                        a,
                        l.p(v(sx * (1.98 - 0.1 * t), -0.75 - 0.75 * t, -1.5 - 0.7 * t)),
                        l.p(v(sx * (1.85 - 0.12 * t), -1.05 - 0.7 * t, -2.2 - 0.6 * t)),
                    ],
                    &[cfg.pick(0.4, 0.55), cfg.pick(0.42, 0.55), cfg.pick(0.24, 0.5)],
                    false,
                ),
                0.07,
            );
        }
    }
    f.sub(l.ell(v(-2.45, 0.6, 0.45), v(0.5, 1.0, 0.4), rot(0.0, 40.0, 0.0)), 0.05); // the bite out of the torn ear
    f.add(Ring(l.p(v(2.35, 0.5, -0.75)), (HEAD_R * v(0.3, 1.0, 0.0)).unit(), cfg.pick(0.5, 0.6), cfg.pick(0.3, 0.52)), 0.05);
    // mouth pushed out in thought, tusks over the upper lip
    f.add(
        Tube::new(
            &linspace(-1.0, 1.0, 9).map(|x| l.p(v(x, -2.62 + 0.4 * x * x, -1.72 - 0.1 * x))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.5); 9],
            false,
        ),
        0.1,
    );
    if !cfg.fdm {
        f.sub(
            Tube::new(
                &linspace(-1.0, 1.0, 9).map(|x| l.p(v(x, -2.72 + 0.42 * x * x, -1.42 - 0.1 * x))).collect::<Vec<_>>(),
                &vec![0.13; 9],
                false,
            ),
            0.05,
        );
    }
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[l.p(v(sx * 0.8, -2.3, -1.8)), l.p(v(sx * 1.0, -2.5, -1.3)), l.p(v(sx * 1.08, -2.42, -0.65))],
                &[cfg.pick(0.38, 0.5), cfg.pick(0.35, 0.52), cfg.pick(0.2, 0.5)],
                false,
            ),
            0.05,
        );
    }
    // shaved head, a bound topknot falling back
    f.add(l.ball(v(0.0, 1.0, 2.0), v(0.95, 0.95, 0.5)), 0.15);
    f.add(Ring(l.p(v(0.0, 1.25, 2.6)), (HEAD_R * v(0.0, 0.35, 1.0).unit()).unit(), 0.45, cfg.pick(0.3, 0.42)), 0.06);
    for (i, (ox, oy)) in [(0.0, 0.0), (-0.32, 0.12), (0.32, 0.12), (0.0, 0.35)].into_iter().enumerate() {
        let q = undead::spline(
            &[
                l.p(v(ox * 0.8, 1.15 + oy, 2.1)),
                l.p(v(ox, 1.55 + oy, 3.2)),
                l.p(v(ox * 1.5, 2.6 + oy, 3.0)),
                l.p(v(ox * 1.8, 3.1 + 0.6 * oy, 1.6)),
                l.p(v(ox * 1.3, 3.0, 0.3 - 0.35 * i as f64)),
            ],
            4,
        );
        f.add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|w| interp(w, &[0.0, 0.5, 1.0], &[0.38, cfg.pick(0.42, 0.52), cfg.pick(0.25, 0.48)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.06, 0.2),
        );
    }
    if !cfg.fdm {
        // wrinkled brow, scar over the scalp
        for z in [1.15, 1.5] {
            f.sub(
                Tube::new(
                    &{
                        let mut list = Vec::new();
                        for a in linspace(-0.55, 0.55, 8) {
                            list.push(
                                f.surface_point(l.p(v(0.0, 0.0, z)), HEAD_R * v(a.sin(), -a.cos(), 0.05), 3.5)
                                    .ok_or("no surface here")?,
                            );
                        }
                        list
                    },
                    &vec![0.12; 8],
                    false,
                ),
                0.05,
            );
        }
    }
    Ok(())
}

fn stone(f: &mut Field, c: V3, e: V3, seed: u64, tilt: V3) {
    let b = Cuboid(c, e, 0.3, rot(tilt[0], tilt[1], tilt[2]));
    let n = Noise3::new(1.1, seed);
    f.add(Func(|p: V3| b.at(p) + 0.12 * n.at(p), b.bbox().0, b.bbox().1), 0.03);
}

fn door(cfg: &Cfg, f: &mut Field) {
    // jamb: four rough courses, the top one broken off
    f.add(Cuboid(at(-7.6, 6.3, 6.6), v(0.95, 0.95, 7.2), 0.2, M3::ID), 0.0);
    for (i, (z, h)) in [(1.6, 1.75), (5.2, 1.7), (8.8, 1.7), (12.4, 1.7)].into_iter().enumerate() {
        stone(
            f,
            at(-7.6 + 0.08 * (-1.0_f64).powf(i as f64), 6.35, z),
            v(1.2, 1.2, h),
            (30 + i) as u64,
            v(0.0, 0.0, 3.0 * (-1.0_f64).powf(i as f64)),
        );
    }
    f.add(Cuboid(at(-7.6, 6.4, 13.8), v(0.9, 0.95, 1.1), 0.3, rot(8.0, -24.0, 10.0)), 0.15);
    let r = cfg.pick(0.5, 0.6);
    let top: f64 = 13.4;
    for (i, x) in BARS.into_iter().enumerate() {
        let e = [0, BARS.len() - 1].contains(&i);
        f.add(
            Cone(
                at(x, DOOR_Y, -0.2),
                at(x, DOOR_Y, top + 0.4),
                r + (if e { 0.14 } else { 0.0 }),
                r + (if e { 0.14 } else { 0.0 }),
            ),
            0.04,
        );
        f.add(
            Tube::new(
                &[at(x, DOOR_Y, top + 0.6), at(x, DOOR_Y, top + 1.3), at(x, DOOR_Y, top + 2.5)],
                &[r, r + 0.25, cfg.pick(0.3, 0.5)],
                false,
            ),
            0.05,
        );
    }
    for z in [1.1, 4.3, top] {
        f.add(Cuboid(at(-1.5, DOOR_Y, z), v(4.9, cfg.pick(0.62, 0.7), 0.62), 0.12, M3::ID), 0.04);
        for x in BARS {
            for g in [-1.0, 1.0] {
                f.add(Sphere(at(x, DOOR_Y + g * cfg.pick(0.62, 0.7), z), cfg.pick(0.32, 0.4)), 0.03);
            }
        }
    }
    for z in [4.3, top - 1.2] {
        // strap hinges into the jamb
        f.add(Cone(at(-7.2, DOOR_Y - 0.35, z), at(-5.6, DOOR_Y, z), 0.6, 0.6), 0.06);
    }
    // lock box with a keyhole
    f.add(Cuboid(at(2.4, DOOR_Y - 0.1, 8.2), v(1.35, 0.95, 1.6), 0.2, M3::ID), 0.05);
    f.add(Sphere(at(2.4, DOOR_Y - 1.0, 8.6), 0.62), 0.05);
    f.sub(
        Union(
            vec![
                Box::new(Sphere(at(2.4, DOOR_Y - 1.5, 8.65), 0.36)),
                Box::new(Cone(at(2.4, DOOR_Y - 1.35, 8.5), at(2.4, DOOR_Y - 1.1, 7.6), 0.2, 0.26)),
            ],
            0.0,
        ),
        0.03,
    );
    // shackle on two links from a staple in the jamb
    let p = at(-8.1, 5.0, 10.8);
    f.add(Ring(p, v(1.0, 0.0, 0.0).unit(), 0.6, cfg.pick(0.32, 0.5)), 0.05);
    let m = cfg.choose(4, 3);
    for i in 0..m {
        let c = p - UP * (0.95 + 0.98 * i as f64) + v(0.0, -0.1, 0.0);
        f.add(
            if cfg.fdm {
                Box::new(Ellipsoid(c, v(cfg.pick(0.55, 0.6), cfg.pick(0.42, 0.58), 0.72), M3::ID)) as Box<dyn Prim>
            } else {
                Box::new(Ring(c, (if i % 2 == 0 { v(0.0, 1.0, 0.0) } else { v(1.0, 0.0, 0.0) }).unit(), 0.46, 0.31))
            },
            0.05,
        );
    }
    f.add(Ring(p - UP * (1.6 + 0.98 * m as f64) + v(0.0, -0.1, 0.0), v(0.3, 1.0, 0.0).unit(), 1.0, cfg.pick(0.4, 0.52)), 0.05);
}

/// Kneeling behind the door, face between two bars, right arm out through the next gap.
fn prisoner(cfg: &Cfg, f: &mut Field) -> Result<()> {
    // spare key on a loop at the back of the jailer's belt
    let (q, n) = on_body(f, PI + 0.36, BELT, 6.0)?;
    let k0 = q + n * 0.25 - UP * 0.35;
    f.add(Ring(k0, v(1.0, 0.2, 0.0).unit(), 0.55, cfg.pick(0.31, 0.48)), 0.06);
    let end = THIEF_HAND - UP * 2.2 + v(0.0, 0.1, 0.0);
    let d = (end - k0).unit();
    key(cfg, f, k0 + d * 0.3, d, v(-1.0, 0.4, 0.0), (end - k0).len() - 1.6, 0.95, true);
    let hand = k0 + d * 2.75;
    // body: bony back under a ragged shirt, sitting on his heels
    let (hip, chest) = (at(-2.3, 9.7, 2.6), at(-2.3, 9.5, 6.4));
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(hip, v(1.75, 1.45, 1.4), M3::ID)),
                Box::new(Cone(hip + UP * 0.5, chest, 1.3, 1.45)),
                Box::new(Ellipsoid(chest, v(1.95, 1.3, 1.45), rot(12.0, 0.0, 0.0))),
            ],
            0.5,
        ),
        0.1,
    );
    for g in [-1.0, 1.0] {
        let knee = at(-2.3 + g * 1.6, 8.35, 1.05);
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip + v(g * 0.7, 0.0, -0.4), knee, 1.0, 0.78)),
                    Box::new(Cone(knee, at(-2.3 + g * 1.3, 10.6, 0.75), 0.72, 0.5)),
                ],
                0.2,
            ),
            0.1,
        );
        f.add(Ellipsoid(at(-2.3 + g * 1.2, 10.75, 0.55), v(0.55, 0.6, 0.5), M3::ID), 0.1);
    }
    if !cfg.fdm {
        // spine through the shirt, folds
        for i in 0..5 {
            let z = 3.4 + 0.85 * i as f64;
            let p = f.surface_point(at(-2.3, 9.4, z), v(0.0, 1.0, 0.0), 4.0).ok_or("no surface here")?;
            f.add(Sphere(p - v(0.0, 0.05, 0.0), 0.32), 0.12);
        }
        for g in [-1.0, 1.0] {
            for z in [4.6, 5.6] {
                let qq = {
                    let mut list = Vec::new();
                    for a in linspace(0.35, 1.5, 7) {
                        list.push(
                            f.surface_point(at(-2.3, 9.4, z - 0.6 * a), v(g * a.sin(), a.cos(), 0.0), 4.0)
                                .ok_or("no surface here")?,
                        );
                    }
                    list
                };
                f.sub(
                    Tube::new(
                        &qq,
                        &vec![0.15; qq.len()],
                        false,
                    ),
                    0.08,
                );
            }
        }
    }
    let m = cfg.choose(13, 8);
    for i in 0..m {
        // ragged tails of the shirt
        let a = 2.0 * PI * i as f64 / m as f64;
        let e = v(a.sin(), a.cos(), 0.0);
        let p = f.surface_point(hip + UP * 0.3, e, 3.0).ok_or("no surface here")?;
        if p[1] > DOOR_Y + 1.0 {
            f.add(Cone(p + UP * 0.2, p + e * 0.1 - UP * (0.9 + 0.35 * (i % 3) as f64), 0.45, cfg.pick(0.3, 0.5)), 0.1);
        }
    }
    // arms: sleeves torn off at the elbow
    for (s, t, pole, ax, out) in [
        (chest + v(1.7, -0.2, 0.7), hand + v(0.15, 0.95, 0.0), v(0.6, 0.0, -0.8), d, v(0.45, 1.0, 0.1).unit()),
        (chest + v(-1.7, -0.1, 0.7), at(BARS[0] + 0.15, DOOR_Y + 1.15, 9.3), v(-0.8, 0.6, -0.6), UP, v(0.3, 1.0, 0.0).unit()),
    ] {
        let (ee, w) = place::two_bone(s, t, 3.0, 3.3, pole);
        f.add(Union(vec![Box::new(Sphere(s, 0.95)), Box::new(Cone(s, ee, 0.85, 0.68))], 0.2), 0.25);
        f.add(Ring(s + (ee - s) * 0.75, (ee - s).unit(), 0.66, cfg.pick(0.3, 0.42)), 0.08);
        f.add(Union(vec![Box::new(Cone(ee, w, 0.6, cfg.pick(0.45, 0.55))), Box::new(Sphere(ee, 0.66))], 0.1), 0.1);
        let grip = if t[1] < DOOR_Y { hand } else { at(BARS[0], DOOR_Y, 9.3) };
        f.apply_ops(&human::grip_ops(
            cfg,
            grip,
            ax,
            out,
            if t[1] < DOOR_Y { cfg.pick(0.4, 0.5) } else { cfg.pick(0.62, 0.72) },
            0.95,
            1.0,
            245.0,
            false,
        ));
    }
    // gaunt face, lank hair, long beard hanging out through the bars
    let r = rot(4.0, 0.0, 12.0);
    let l = Local { c: PHEAD, r, s: PHS };
    f.add(Cone(chest + UP * 0.8, l.p(v(0.0, 0.3, -1.2)), 0.8, 0.8), 0.25);
    let (body, mut det) =
        bandit::head_ops(cfg, &Joints { hs: PHS, head: PHEAD, rh: r, ..Joints::default() }, false, false, 0.85, 0.0, false);
    for sx in [-1.0, 1.0] {
        det.push(sub(l.ball(v(sx * 1.42, -1.35, -1.2), v(0.35, 0.6, 0.55)), 0.25));
    }
    f.apply_ops(&{
        let mut all: Vec<Op> = body;
        all.extend(det);
        all
    });
    f.add(l.cone(v(0.0, -2.3, 0.0), v(0.0, -3.0, -0.8), 0.3, 0.4), 0.1);
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            f.add(
                Tube::new(
                    &[l.p(v(sx * 0.2, -2.35, 0.5)), l.p(v(sx * 0.7, -2.25, 0.62)), l.p(v(sx * 1.3, -1.8, 0.35))],
                    &vec![0.3; 3],
                    false,
                ),
                0.06,
            );
        }
    }
    f.add(
        Tube::new(
            &undead::spline(
                &[l.p(v(0.0, -2.1, -1.9)), l.p(v(0.1, -2.7, -2.7)), l.p(v(-0.1, -2.75, -4.0)), l.p(v(0.1, -2.6, -5.0))],
                4,
            ),
            &linspace(0.0, 1.0, 13).map(|b| interp(b, &[0.0, 0.4, 1.0], &[0.75, 0.85, cfg.pick(0.35, 0.5)])).collect::<Vec<_>>(),
            false,
        ),
        0.12,
    );
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &undead::spline(
                    &[l.p(v(sx * 0.35, -2.4, -1.3)), l.p(v(sx * 0.8, -2.45, -1.9)), l.p(v(sx * 0.55, -2.8, -3.2))],
                    4,
                ),
                &linspace(cfg.pick(0.32, 0.5), cfg.pick(0.28, 0.5), 9).collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    let m = cfg.choose(13, 7);
    for (i, a) in linspace(70.0_f64.to_radians(), 290.0_f64.to_radians(), m).enumerate() {
        let o = v(a.sin() * 1.85, -a.cos() * 2.1, 0.0);
        let ll = 3.0 + 0.7 * (2.1 * i as f64).sin();
        let qq = undead::spline(
            &[
                l.p(v(0.0, 0.4, 2.25)),
                l.p(o * 0.85 + v(0.0, 0.3, 1.5)),
                l.p(o * 1.05 + v(0.0, 0.3, 0.0)),
                l.p(o * 1.08 + v(0.0, 0.35, -ll + 0.9)),
            ],
            4,
        );
        f.add(
            Tube::new(
                &qq,
                &linspace(0.0, 1.0, qq.len())
                    .map(|b| interp(b, &[0.0, 0.5, 1.0], &[0.4, cfg.pick(0.44, 0.6), cfg.pick(0.3, 0.5)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.08, 0.2),
        );
    }
    Ok(())
}

fn rat(cfg: &Cfg, f: &mut Field, x: f64, y: f64, z: f64, a: f64, s: f64) {
    let l = Local { c: at(x, y, z), r: rot(0.0, 0.0, a), s };
    f.add(
        Union(
            vec![
                Box::new(l.ball(v(0.0, 1.1, 0.85), v(0.95, 1.2, 0.95))),
                Box::new(l.ell(v(0.0, -0.1, 1.15), v(0.75, 1.0, 0.75), rot(18.0, 0.0, 0.0))),
            ],
            0.3,
        ),
        0.08,
    );
    f.add(l.cone(v(0.0, -0.95, 1.65), v(0.0, -2.1, 1.3), 0.62, 0.3), 0.12);
    f.add(l.sphere(v(0.0, -2.2, 1.32), 0.3), 0.04);
    for g in [-1.0, 1.0] {
        f.add(l.ball(v(g * 0.55, -0.7, 2.25), v(0.42, cfg.pick(0.3, 0.45), 0.46)), 0.05);
        f.add(l.sphere(v(g * 0.42, -1.4, 1.72), 0.2), 0.02);
        f.add(l.cone(v(g * 0.45, -0.5, 0.8), v(g * 0.35, -1.6, 0.75), 0.34, cfg.pick(0.31, 0.5)), 0.06);
        f.add(l.ball(v(g * 0.85, 1.1, 0.5), v(0.45, 0.85, 0.6)), 0.08);
        f.add(l.cone(v(g * 0.95, 0.9, 0.2), v(g * 0.95, -0.1, 0.15), 0.32, 0.36), 0.06);
    }
    let q = undead::spline(&[l.p(v(0.0, 2.1, 0.5)), l.p(v(0.4, 3.2, 0.2)), l.p(v(1.5, 3.7, 0.2)), l.p(v(2.6, 3.2, 0.2))], 5);
    f.add(Tube::new(&q, &linspace(0.42, cfg.pick(0.32, 0.5), q.len()).collect::<Vec<_>>(), false), 0.08);
}

struct Floor {
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

impl Floor {
    fn new(cfg: &Cfg, r: f64) -> Floor {
        Floor { lo: at(-r, -r, -0.6), hi: at(r, r, 1.0), cfg: *cfg }
    }
    fn height(&self, x: f64, y: f64) -> f64 {
        let fade = ((11.45 - x.hypot(y)) / 0.9).clamp(0.0, 1.0);
        (heightfield(Style::Flagstone, 6)(x, y) + 0.15) * fade - 0.12
    }
}

impl Prim for Floor {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        (p[2] - H - self.height(p[0], p[1])) * 0.8
    }
}

fn base_props(cfg: &Cfg, f: &mut Field) {
    f.add(Floor::new(cfg, 12.5), 0.0);
    // bowl of gruel pushed out for the prisoner, and who got to it first
    let b = at(6.6, -6.2, 0.2);
    f.add(sculpt::disc(b, b + UP * 1.5, 1.35, 2.15, 0.2), 0.05);
    f.add(Ring(b + UP * 1.45, UP, 1.95, cfg.pick(0.3, 0.45)), 0.05);
    f.sub(Ellipsoid(b + UP * 1.75, v(1.65, 1.65, 0.62), M3::ID), 0.06);
    for (x, y, r) in [(0.5, 0.3, 0.42), (-0.5, -0.3, 0.38), (0.2, -0.7, 0.32)] {
        f.add(Sphere(b + v(x, y, 1.15), r), 0.1);
    }
    f.add(Cone(b + v(0.3, 0.6, 1.2), b + v(1.5, 2.5, 2.7), cfg.pick(0.33, 0.52), cfg.pick(0.33, 0.52)), 0.05); // spoon
    rat(cfg, f, 2.4, -7.7, 0.2, 72.0, 1.05);
    // straw drifting out under the door, a gnawed bone
    let mut rng = Rng::new(8);
    let mut n: f64 = 0.0;
    while n < cfg.choose(26, 13) as f64 {
        let (x, y) = (rng.uniform(-6.5, 6.5), rng.uniform(4.2, 10.5));
        let a = rng.uniform(0.0, PI);
        let e = v(a.cos(), a.sin(), 0.0) * rng.uniform(0.9, 1.6);
        if (x + e[0]).hypot(y + e[1]).max((x - e[0]).hypot(y - e[1])) > 10.9 {
            continue;
        }
        let r = cfg.pick(0.26, 0.45);
        f.add(Cone(at(x, y, 0.42) - e, at(x, y, 0.62) + e, r, r), 0.08);
        n += 1.0;
    }
    let (p, d) = (at(-6.6, -5.0, 0.55), v(0.8, -0.6, 0.0).unit());
    let s = UP.cross(d);
    f.add(Cone(p - d * 1.4, p + d * 1.4, 0.42, 0.42), 0.05);
    for g in [-1.0, 1.0] {
        for h in [-1.0, 1.0] {
            f.add(Sphere(p + d * g * 1.6 + s * h * 0.38, 0.5), 0.08);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (rr, _, r_top) = base_dims(DIAM);
    let h = cfg.vox(cfg.pick(0.135, 0.142));
    let lo = at(-rr, -rr, -0.7);
    let mut f = Field::new(lo, at(rr, rr, 25.0), h);
    legs(cfg, &mut f);
    clothes(cfg, &mut f)?;
    cudgel(cfg, &mut f)?;
    arms(cfg, &mut f);
    head(cfg, &mut f)?;
    key_ring(cfg, &mut f);
    lantern(cfg, &mut f);
    prisoner(cfg, &mut f)?;
    door(cfg, &mut f);
    base_props(cfg, &mut f);
    if cfg.fdm {
        // round off the thinnest edges and thicken everything a little
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.6);
        f.map(|_, d| d - 0.05);
    }
    f.map(|p, d| {
        let r = (p[0].powi(2) + p[1].powi(2)).sqrt();
        let rim = r - (if p[2] < H + 1.0 { r_top - 0.1 } else { rr - 0.1 });
        d.max(H - 0.6 - p[2]).max(rim)
    });
    f.fill_voids();
    let out = bevel_base(DIAM, cfg).union(&f.to_solid()?);
    let out = largest(out);
    figure(out, &[("crown", (HEAD_C + HEAD_R * v(0.0, 0.3, 2.35) * HS)[2] - H)])
}
