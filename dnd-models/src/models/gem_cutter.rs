//! Gem Cutter (#1700), Small NPC, 25 mm base: a gnome standing on a crate, up on one toe, holding a cut stone nearly
//! the size of his fist to the loupe strapped over his left eye, the other eye screwed shut under a bristling brow. In
//! his right hand the tweezers hold a chip. Waistcoat with six pockets, neckerchief, rolled sleeves, gem pouch.
//! Base: plank floor with stone chips, the crate, a treadle cutting wheel in its trough, a tray of cut stones with a
//! jackdaw on the rim that has already picked one, an iron-bound casket left ajar and a sack of rough crystals.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::person::grip;
use crate::kits::sculpt::*;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const FLOOR: f64 = 0.35;
const CRATE: f64 = 4.4; // top of the crate over the base top
const ID: M3 = M3::ID;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Where the loupe sits on the head, and where it points (in the frame of the head).
const EYE: V3 = v(0.78, -1.55, 0.1);
const LOOK: V3 = v(0.24, -1.0, -0.3);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![floor(h, r_top)];
    chips(cfg, h, &mut o);
    crate_box(cfg, h, &mut o);
    casket(cfg, h, &mut o);
    tray(cfg, h, &mut o);
    wheel(cfg, h, &mut o);
    sack(cfg, h, &mut o);
    gnome(cfg, h, &mut o);
    Ok(finish(cfg, DIAM, 0.105, cfg.pick(0.04, 0.125), &o)?.into())
}

// ---------------------------------------------------------------- base
/// Worn planks with grain, butt joints and nail heads.
fn floor(h: f64, r_top: f64) -> Op {
    let (n1, n2) = (Noise2::new(1.0, 1700), Noise2::new(3.0, 1701));
    let (sn, cs) = 14f64.to_radians().sin_cos();
    ground(h, r_top, 0.9, move |x, y| {
        let (a, b) = (x * cs + y * sn, -x * sn + y * cs + 0.4);
        const W: f64 = 2.7;
        let i = (b / W).floor();
        let b0 = b - (i + 0.5) * W;
        let shift = 4.1 * (i * 2.4).sin();
        let a0 = crate::geom::modulo(a + shift, 11.0) - 5.5;
        let gap = (W / 2.0 - b0.abs()).min(5.5 - a0.abs());
        let level = 0.07 * (i * 5.1).sin() + 0.02 * b0 * (i * 3.3).cos();
        let grain = 0.05 * n1.at(a * 0.35 + i * 7.0, b * 3.2) + 0.03 * (b0 * 9.0 + 1.6 * n2.at(a * 0.6, i * 4.0)).sin();
        let nail = bump((5.5 - a0.abs() - 0.55).hypot(b0.abs() - 0.75), 0.42) * 0.17;
        FLOOR + level + grain + nail - 0.42 * bump(gap, 0.34)
    })
}

/// Splinters of stone knocked off at the wheel, and one good stone that rolled away.
fn chips(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let mut rng = Rng::new(1702);
    for (x, y) in [(1.3, -8.6), (2.6, -6.6), (3.2, -9.0), (0.3, -6.9), (4.6, -9.3), (9.6, -1.2), (9.9, 0.9), (2.0, -4.3), (-0.7, -9.6), (8.6, 1.0)] {
        let s = rng.uniform(0.42, 0.68);
        let m = rot(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 180.0));
        o.push(add(Cuboid(v(x, y, h + FLOOR + 0.12), v(s, s * 0.62, cfg.pick(0.3, 0.5)), 0.04, m), 0.02));
    }
    o.push(add(brilliant(v(0.9, -7.7, h + FLOOR + 0.42), rot(-24.0, 12.0, 20.0), cfg.pick(0.85, 0.95), 6), 0.02));
}

/// Nailed crate: planks between corner posts, a brace on every side, a cut-stone mark burnt into the back and front.
fn crate_box(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Place::new(v(0.8, 3.0, h), rot(0.0, 0.0, 9.0), 1.0);
    let (ex, ey) = (3.75, 3.1);
    let top = CRATE;
    o.push(add(l.cuboid([0.0, 0.0, top / 2.0], [ex - 0.42, ey - 0.42, top / 2.0 - 0.12], 0.05, ID), 0.0));
    let ph = (top - 0.55) / 3.0;
    for j in 0..3 {
        let z = 0.45 + ph * (j as f64 + 0.5);
        for s in SIDES {
            let warp = 0.05 * (j as f64 * 2.0 + s).sin();
            o.push(add(l.cuboid([0.0, s * (ey - 0.3 + warp), z], [ex - 0.15, 0.24, ph / 2.0 - 0.1], 0.07, ID), 0.02));
            o.push(add(l.cuboid([s * (ex - 0.3 + warp), 0.0, z], [0.24, ey - 0.15, ph / 2.0 - 0.1], 0.07, ID), 0.02));
        }
    }
    for sx in SIDES {
        for sy in SIDES {
            o.push(add(l.cuboid([sx * (ex - 0.42), sy * (ey - 0.42), top / 2.0 - 0.1], [0.55, 0.55, top / 2.0 - 0.1], 0.08, ID), 0.02));
            for z in [1.0, 3.4] {
                o.push(add(l.ball([sx * (ex - 0.42), sy * (ey + 0.1), z], cfg.pick(0.17, 0.24)), 0.03)); // nails
                o.push(add(l.ball([sx * (ex + 0.1), sy * (ey - 0.42), z], cfg.pick(0.17, 0.24)), 0.03));
            }
        }
    }
    let (sl, len) = (((top - 1.2) / (2.0 * ex - 1.6)).atan().to_degrees(), (ex - 0.9).hypot(top / 2.0 - 0.6));
    o.push(add(l.cuboid([-ex + 0.05, 0.0, top / 2.0], [0.24, 0.42, 2.5], 0.07, rot(48.0, 0.0, 0.0)), 0.02));
    o.push(add(l.cuboid([ex - 0.05, 0.0, top / 2.0], [0.24, 0.42, 2.5], 0.07, rot(-48.0, 0.0, 0.0)), 0.02));
    o.push(add(l.cuboid([0.0, ey - 0.05, top / 2.0], [len, 0.24, 0.42], 0.07, rot(0.0, sl, 0.0)), 0.02));
    // lid boards, one of them split
    for (j, y) in linspace(-ey + 0.72, ey - 0.72, 4).enumerate() {
        let d = 0.04 * (j as f64 * 1.9).cos();
        o.push(add(l.cuboid([0.12 * (j as f64 * 2.3).sin(), y, top - 0.22 + d], [ex + 0.12, 0.7, 0.26], 0.08, ID), 0.02));
        for s in SIDES {
            o.push(add(l.ball([s * (ex - 0.45), y, top + d], cfg.pick(0.18, 0.24)), 0.03));
        }
    }
    if !cfg.fdm {
        o.push(sub(l.vine(&[[-3.9, 1.0, top + 0.12], [-2.8, 0.85, top + 0.1], [-1.6, 1.05, top + 0.14]], &[0.14, 0.1, 0.05]), 0.03));
        // the mark: a cut stone in outline, on the front
        let y = -ey - 0.06;
        let g = [[-0.95, y, 2.75], [-0.5, y, 3.25], [0.5, y, 3.25], [0.95, y, 2.75], [0.0, y, 1.55], [-0.95, y, 2.75], [0.95, y, 2.75]];
        for w in g.windows(2) {
            o.push(sub(l.cone(w[0], w[1], 0.17, 0.17), 0.03));
        }
    }
}

/// Iron-bound casket, the barrel lid ajar on the stones inside.
fn casket(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Place::new(v(-6.7, 3.5, h + FLOOR - 0.1), rot(0.0, 0.0, -32.0), 1.0);
    let (ex, ey, hz) = (2.25, 1.55, 2.3);
    o.push(add(l.cuboid([0.0, 0.0, hz / 2.0], [ex, ey, hz / 2.0], 0.12, ID), 0.02));
    if !cfg.fdm {
        for z in [0.75, 1.5] {
            for s in SIDES {
                o.push(sub(l.cone([-ex, s * ey, z], [ex, s * ey, z], 0.17, 0.17), 0.02));
                o.push(sub(l.cone([s * ex, -ey, z], [s * ex, ey, z], 0.17, 0.17), 0.02));
            }
        }
    }
    let band = cfg.pick(0.14, 0.2);
    for x in [-1.5, 1.5] {
        o.push(add(l.cuboid([x, 0.0, hz / 2.0], [0.36, ey + band, hz / 2.0], 0.05, ID), 0.02));
        for z in [0.5, 1.75] {
            o.push(add(l.ball([x, -ey - band, z], cfg.pick(0.17, 0.22)), 0.02));
            o.push(add(l.ball([x, ey + band, z], cfg.pick(0.17, 0.22)), 0.02));
        }
    }
    o.push(add(l.cuboid([0.0, 0.0, 0.2], [ex + band, ey + band, 0.24], 0.05, ID), 0.02));
    // heap of stones over the rim
    let mut rng = Rng::new(1703);
    o.push(add(l.ell([0.0, -0.1, hz - 0.2], [ex - 0.35, ey - 0.3, 0.75], ID), 0.02));
    for (x, y, z) in [(-1.35, -0.8, 0.25), (-0.45, -0.95, 0.3), (0.5, -0.9, 0.32), (1.35, -0.75, 0.22), (-0.9, -0.05, 0.6), (0.1, -0.15, 0.7), (1.0, 0.0, 0.55)] {
        let m = rot(rng.uniform(-35.0, 35.0), rng.uniform(-35.0, 35.0), rng.uniform(0.0, 90.0));
        o.push(add(brilliant(l.p(x, y, hz + z - 0.1), l.r * m, rng.uniform(0.55, 0.68), 6), 0.02));
    }
    // lid, hinged at the back edge and swung up
    let q = Place::new(l.p(0.0, ey - 0.1, hz + 0.05), l.r * rot(-62.0, 0.0, 0.0), 1.0);
    let half = move |grow: f64, x0: f64, x1: f64| {
        let q = q;
        Func(
            move |p: V3| {
                let p = q.local(p);
                let (y, z) = (p[1] + ey - 0.1, p[2]);
                let e = ((y / (ey + grow)).hypot(z / (1.35 + grow)) - 1.0) * 1.35;
                smax(e.max(-z), (p[0] - (x0 + x1) / 2.0).abs() - (x1 - x0) / 2.0, 0.08)
            },
            q.c - V3::splat(4.6),
            q.c + V3::splat(4.6),
        )
    };
    o.push(add(half(0.0, -ex, ex), 0.02));
    for x in [-1.5, 1.5] {
        o.push(add(half(band, x - 0.36, x + 0.36), 0.02));
    }
    if !cfg.fdm {
        for a in [38.0f64, 72.0, 108.0, 142.0] {
            let (y, z) = (-(ey) + 0.1 + (ey + 0.02) * a.to_radians().cos(), 1.37 * a.to_radians().sin());
            o.push(sub(q.cone([-ex, y, z], [ex, y, z], 0.17, 0.17), 0.02));
        }
        o.push(sub(q.cuboid([0.0, -ey + 0.1, 0.0], [ex - 0.65, ey - 0.65, 0.3], 0.1, ID), 0.05)); // lining
    }
    // lock plate with its keyhole, the hasp hanging from the lid
    o.push(add(l.cuboid([0.0, -ey - 0.1, 1.6], [0.55, 0.2, 0.6], 0.1, ID), 0.02));
    o.push(sub(l.ball([0.0, -ey - 0.35, 1.7], 0.2), 0.02));
    o.push(sub(l.cone([0.0, -ey - 0.35, 1.6], [0.0, -ey - 0.35, 1.3], 0.1, 0.13), 0.02));
}

/// Tray of cut stones, one place empty; the jackdaw that emptied it sits on the rim.
fn tray(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Place::new(v(-4.9, -5.6, h + FLOOR - 0.1), rot(0.0, 0.0, 17.0), 1.0);
    let (ex, ey) = (2.85, 1.95);
    o.push(add(l.cuboid([0.0, 0.0, 0.3], [ex, ey, 0.35], 0.06, ID), 0.02));
    let t = cfg.pick(0.32, 0.45);
    for s in SIDES {
        o.push(add(l.cuboid([0.0, s * (ey - t), 0.65], [ex, t, 0.6], 0.08, ID), 0.02));
        o.push(add(l.cuboid([s * (ex - t), 0.0, 0.65], [t, ey, 0.6], 0.08, ID), 0.02));
    }
    o.push(add(l.cuboid([0.0, 0.0, 0.55], [ex - 0.2, cfg.pick(0.3, 0.4), 0.3], 0.06, ID), 0.02));
    for x in [-0.87, 0.87] {
        o.push(add(l.cuboid([x, 0.0, 0.55], [cfg.pick(0.3, 0.4), ey - 0.2, 0.3], 0.06, ID), 0.02));
    }
    let z = 1.12;
    for (x, y, sides, r) in [(0.0, -0.92, 6, 0.6), (1.75, -0.92, 4, 0.66), (-1.75, 0.92, 5, 0.62), (0.0, 0.92, 8, 0.6), (1.75, 0.92, 6, 0.62)] {
        o.push(add(brilliant(l.p(x, y, z), l.r * rot(8.0 * x, -7.0 * y, 15.0 * x), r * cfg.pick(1.0, 1.08), sides), 0.02));
    }
    // the jackdaw
    let b = Place::new(l.p(-ex + 0.35, 0.35, 2.55), rot(0.0, 0.0, 38.0), 1.0);
    let body = Blend(vec![
        Box::new(b.ell([0.0, 0.1, 0.0], [0.95, 1.45, 1.0], rot(24.0, 0.0, 0.0))),
        Box::new(b.cone([0.0, -0.7, 0.5], [0.0, -0.95, 1.15], 0.75, 0.66)),
        Box::new(b.ell([0.0, -1.05, 1.35], [0.68, 0.8, 0.68], ID)),
    ], 0.3);
    o.push(add(body, 0.05));
    for s in SIDES {
        o.push(add(b.ell([s * 0.72, 0.5, 0.02], [0.38, 1.45, 0.7], rot(26.0, 0.0, -s * 5.0)), 0.1)); // folded wing
        for (k, y) in [0.9, 1.45, 2.0].into_iter().enumerate() {
            if !cfg.fdm {
                o.push(sub(b.cone([s * 1.02, y - 1.15, 0.3 - 0.3 * k as f64], [s * 0.9, y - 0.1, -0.35 - 0.2 * k as f64], 0.17, 0.13), 0.03));
            }
        }
        o.push(add(b.cone([s * 0.4, 0.05, -0.7], [s * 0.45, -0.05, -1.5], 0.3, 0.3), 0.06)); // leg
        o.push(add(b.ell([s * 0.45, -0.25, -1.42], [0.36, 0.62, 0.26], ID), 0.05));
        o.push(add(b.ball([s * 0.52, -1.42, 1.5], 0.2), 0.02)); // bright eye
        if !cfg.fdm {
            o.push(sub(b.ball([s * 0.69, -1.52, 1.53], 0.13), 0.01));
        }
    }
    o.push(add(b.cuboid([0.0, 2.1, -0.75], [0.48, 1.0, cfg.pick(0.32, 0.45)], 0.12, rot(-26.0, 0.0, 0.0)), 0.12)); // tail
    let tip = b.p(0.0, -2.5, 1.22);
    o.push(add(Cone(b.p(0.0, -1.6, 1.36), tip, 0.38, cfg.pick(0.2, 0.42)), 0.05));
    if !cfg.fdm {
        for s in SIDES {
            o.push(sub(b.cone([s * 0.3, -1.75, 1.3], [s * 0.2, -2.4, 1.2], 0.12, 0.1), 0.02)); // the bill parted
        }
    }
    o.push(add(brilliant(tip + b.dir(0.0, -1.0, 0.1) * 0.35, b.r * rot(60.0, 25.0, 0.0), cfg.pick(0.6, 0.72), 6), 0.02));
}

/// Cutting wheel: stone on a crank axle between two trestles, over a water trough, with a treadle and its rod.
fn wheel(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Place::new(v(6.6, -4.3, h + FLOOR - 0.1), rot(0.0, 0.0, 24.0), 1.0);
    let zc = 4.6;
    let r = 2.45;
    let rl = cfg.r_haft(0.42);
    // trough with water
    o.push(add(l.cuboid([0.0, 0.0, 0.75], [1.05, 2.3, 0.75], 0.1, ID), 0.02));
    o.push(sub(l.cuboid([0.0, 0.0, 1.55], [0.62, 1.85, 0.4], 0.08, ID), 0.03));
    // stone
    o.push(add(l.disc([-0.52, 0.0, zc], [0.52, 0.0, zc], r, r, 0.14), 0.02));
    for s in SIDES {
        o.push(sub(Ring(l.p(s * 0.55, 0.0, zc), l.r.0[0], 1.65, 0.17), 0.05)); // worn rings
        o.push(add(l.disc([s * 0.4, 0.0, zc], [s * 0.85, 0.0, zc], 0.85, 0.7, 0.1), 0.03)); // flange
    }
    if !cfg.fdm {
        for (a, b) in [(20.0f64, -0.42), (140.0, 0.45), (265.0, -0.45), (320.0, 0.42)] {
            let (sn, cs) = a.to_radians().sin_cos();
            o.push(sub(l.ell([b, (r + 0.06) * cs, zc + (r + 0.06) * sn], [0.24, 0.12, 0.34], rot(a, 0.0, 0.0)), 0.06)); // nicks in the rim
        }
    }
    o.push(add(l.disc([-1.95, 0.0, zc], [1.75, 0.0, zc], 0.42, 0.42, 0.06), 0.02)); // axle
    // trestles
    for s in SIDES {
        let x = s * 1.42;
        for y in SIDES {
            o.push(add(l.cone([x, y * 1.85, 0.0], [x, y * 0.12, zc - 0.1], rl, rl), 0.05));
        }
        o.push(add(l.cuboid([x, 0.0, zc], [0.4, 0.62, 0.55], 0.12, ID), 0.05)); // bearing
        o.push(add(l.cuboid([x, 0.0, 0.35], [0.38, 2.35, 0.32], 0.08, ID), 0.03)); // sill
        o.push(add(l.cone([x, -1.25, 1.75], [x, 1.25, 1.75], rl * 0.95, rl * 0.95), 0.05));
        o.push(add(l.disc([s * 1.7, 0.0, zc], [s * 2.0, 0.0, zc], 0.5, 0.42, 0.06), 0.02));
    }
    // crank, rod and treadle on the outer side
    let (c0, c1) = ([2.12, 0.0, zc], [2.12, -1.0, zc - 0.85]);
    o.push(add(l.cone(c0, c1, 0.45, 0.42), 0.04));
    o.push(add(l.cone(c1, [2.25, -1.55, 0.85], rl, rl), 0.05));
    o.push(add(l.cuboid([2.1, -0.6, 0.62], [0.8, 2.0, cfg.pick(0.28, 0.42)], 0.08, rot(-7.0, 0.0, 0.0)), 0.03));
    o.push(add(l.cone([1.4, 1.2, 0.42], [2.85, 1.2, 0.42], 0.4, 0.4), 0.04));
    if !cfg.fdm {
        for y in [-1.9, -1.3, -0.7] {
            o.push(add(l.cone([1.5, y, 0.95 + 0.12 * y + 0.08], [2.7, y, 0.95 + 0.12 * y + 0.08], 0.16, 0.16), 0.03)); // cleats
        }
    }
    // drip can on a bent bracket over the stone
    let top = l.p(0.0, 0.5, zc + r + 1.35);
    o.push(add(Tube::new(&spline(&[l.p(-1.42, 0.3, zc), l.p(-1.5, 0.9, zc + 1.5), l.p(-1.35, 0.9, zc + 2.9), l.p(-0.2, 0.55, zc + 3.6)], 6), &[rl; 19], false), 0.05));
    o.push(add(Disc(top - UP * 0.75, top + UP * 0.65, 0.55, 0.9, 0.1), 0.03));
    o.push(sub(Disc(top + UP * cfg.pick(0.4, 0.55), top + UP * 0.9, 0.4, 0.46, 0.05), 0.03));
    o.push(add(Cone(top - UP * 0.6, top - UP * 1.4, 0.36, cfg.pick(0.3, 0.45)), 0.05)); // spout, a drop on the stone
}

/// Sack of rough crystals, its neck rolled down.
fn sack(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let c = v(7.0, 4.3, h + FLOOR);
    let n = Noise2::new(1.0, 1705);
    let f = move |p: V3| {
        let q = p - c;
        let (z, a) = (q[2], q[0].atan2(q[1]));
        let r = 1.95 * (1.0 - ((z - 1.2) / 2.3).powi(2)).max(0.12).sqrt() - 0.25 * step(1.9, 2.7, z);
        let fold = 0.16 * step(0.8, 2.8, z) * (7.0 * a + 0.8 * z).sin() + 0.09 * (3.0 * a + 1.0).sin() + 0.06 * n.at(a * 1.6, z);
        smax((q[0].hypot(q[1] * 1.08) - r - fold) * 0.8, (z - 2.9).max(-z - 0.3), 0.25)
    };
    o.push(add(Func(f, c - v(2.6, 2.6, 0.4), c + v(2.6, 2.6, 3.2)), 0.05));
    let rim: Vec<V3> = linspace(0.0, TAU, 33).map(|a| c + v(1.42 * a.cos(), 1.34 * a.sin(), 2.75 + 0.16 * (3.0 * a).sin())).collect();
    o.push(add(Tube::new(&rim, &linspace(0.0, TAU, 33).map(|a| 0.36 + 0.06 * (5.0 * a).sin()).collect::<Vec<_>>(), false), 0.08));
    let mut rng = Rng::new(1706);
    for (x, y, len) in [(0.0, 0.1, 1.75), (-0.75, -0.35, 1.2), (0.7, -0.45, 1.35), (0.45, 0.7, 1.1), (-0.55, 0.65, 1.4)] {
        let d = v(x * 0.55 + rng.uniform(-0.12, 0.12), y * 0.55, 1.0).unit();
        crystal(c + v(x, y, 2.35), d, len, cfg.pick(0.44, 0.55), rng.uniform(0.0, 60.0), o);
    }
    crystal(c + v(-2.3, -1.3, 0.1), v(-0.8, -0.5, 0.35).unit(), 0.9, 0.5, 10.0, o);
    // stitched patch
    let q = Place::new(c + v(0.5, 1.82, 1.25), rot(8.0, 0.0, 195.0), 1.0);
    o.push(add(q.cuboid([0.0, 0.05, 0.0], [0.62, 0.2, 0.58], 0.06, rot(0.0, 9.0, 0.0)), 0.04));
}

/// Six-sided crystal from a along d, with a chisel point.
fn crystal(a: V3, d: V3, len: f64, r: f64, turn: f64, o: &mut Vec<Op>) {
    let m = basis(d, if d[2].abs() > 0.9 { v(0.0, 1.0, 0.0) } else { UP });
    let f = (0..6).flat_map(|i| {
        let t = (turn + 60.0 * i as f64).to_radians();
        let side = m.0[0] * t.cos() + m.0[1] * t.sin();
        [(side, r * if i % 2 == 0 { 1.0 } else { 0.86 }), ((side * 0.8 + d * 0.6).unit(), 0.6 * len + 0.8 * r * 0.35)]
    });
    let mut f: Vec<(V3, f64)> = f.collect();
    f.push((-d, 0.6));
    o.push(add(Facets(a, f, len + r), 0.02));
}

// ---------------------------------------------------------------- the gnome
fn gnome(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let z0 = h + CRATE;
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    let rows = [
        (3.2, 2.35, 2.2, 0.75, 2.75), (4.4, 2.72, 2.55, 0.72, 2.6), (5.6, 2.72, 2.62, 0.75, 2.4), (7.0, 2.42, 2.2, 0.85, 2.1),
        (8.3, 2.2, 1.75, 0.98, 1.8), (9.2, 1.7, 1.35, 1.05, 1.6), (10.0, 0.95, 0.95, 1.1, 1.45),
    ];
    let shape = Profile(rows.iter().map(|&(z, a, b, x, y)| [z0 + z, a, b, x, y]).collect());

    // body: shirt, then everything that has to be found again by its surface
    let mut b: Vec<Op> = Vec::new();
    let (lo, hi) = shape.bbox(1.2);
    let s = shape.clone();
    let shirt = move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        let crease = 0.07 * step(7.6, 9.0, z) * (9.0 * a + 2.0 * z).sin() * step(0.4, 1.0, r);
        smax((r - rc - crease) * 0.85, (3.0 - z).max(z - 10.1), 0.3)
    };
    b.push(add(Func(shirt, lo, hi), 0.0));
    legs(cfg, z0, &mut b);
    let s = shape.clone();
    let vest = cfg.pick(0.3, 0.36);
    let waistcoat = move |p: V3| {
        let (a, r, rc) = s.polar(p[0], p[1], p[2]);
        let z = p[2] - z0;
        let t = a.abs();
        // two points in front, a notch behind, a deep V at the throat, the armholes
        let hem = 3.75 - 1.15 * bump(t - 0.42, 0.45) + 0.9 * bump(a, 0.2) + 0.55 * bump(PI - t, 0.28);
        let v_neck = 9.75 - 2.5 * bump(a, 1.0).powf(0.7);
        let arm = 0.95 - (t - 1.57).hypot((z - 8.75) / 1.75) * 0.95;
        let top = z - (9.75 - 0.5 * bump(t - 1.57, 0.6));
        let flare = 0.16 * step(5.2, 3.2, z) * (5.0 * a + 0.6).sin();
        let over = 0.13 * step(-0.02, 0.06, a) * step(0.5, 0.3, a); // left front over the right
        let cut = (hem - z).max((z - v_neck) * 0.7).max(top).max(arm);
        smax((r - rc - vest - flare - over) * 0.85, cut * 0.75, 0.14)
    };
    b.push(add(Func(waistcoat, lo, hi), 0.03));
    let probe = Field::from_ops(&b, cfg.vox(0.16), 0.8);
    let spot = |deg: f64, z: f64| {
        let (c, d) = shape.ray(deg, z0 + z);
        on(&probe, c, d, 5.0).map(|(p, n)| Place::new(p, basis(UP, -n), 1.0)) // local -Y: outward
    };
    o.extend(b);
    let nail = cfg.pick(0.2, 0.3);

    // seams, buttons, pockets with what is kept in them
    if !cfg.fdm {
        let p: Vec<V3> = linspace(4.3, 9.0, 16).filter_map(|z| spot(180.0, z).map(|l| l.c)).collect();
        o.push(sub(Tube::new(&p, &vec![0.17; p.len()], false), 0.05));
        for l in linspace(4.6, 8.8, 9).filter_map(|z| spot(180.0, z)) {
            o.push(sub(l.cone([-0.32, 0.0, 0.0], [-0.12, 0.0, 0.0], 0.12, 0.12), 0.02)); // stitches
        }
    }
    for l in [4.6, 5.55, 6.5, 7.35].iter().filter_map(|&z| spot(9.0, z)) {
        o.push(add(l.disc([0.0, 0.1, 0.0], [0.0, -0.14, 0.0], 0.32, 0.27, 0.06), 0.02));
    }
    for (deg, z, w, tall) in [(-33.0, 4.95, 0.78, 0.62), (43.0, 4.95, 0.78, 0.62), (-31.0, 7.15, 0.62, 0.5), (39.0, 7.15, 0.62, 0.5), (-80.0, 5.4, 0.7, 0.75), (92.0, 5.4, 0.7, 0.75)] {
        let Some(l) = spot(deg, z) else { continue };
        o.push(add(l.cuboid([0.0, 0.0, 0.0], [w, 0.26, tall], 0.12, ID), 0.05));
        o.push(add(l.cuboid([0.0, -0.1, tall - 0.06], [w + 0.08, 0.28, 0.24], 0.1, ID), 0.03)); // flap
        o.push(add(l.ball([0.0, -0.4, tall - 0.12], nail), 0.02));
    }
    if let Some(l) = spot(39.0, 7.15) {
        for (x, len) in [(-0.3, 1.45), (0.3, 1.15)] {
            o.push(add(l.cone([x, -0.05, 0.3], [x * 1.4, -0.12, len], cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.03)); // files
        }
    }
    if let Some(l) = spot(-31.0, 7.15) {
        o.push(add(l.cuboid([0.0, -0.05, 0.75], [0.42, 0.24, 0.55], 0.05, rot(0.0, 12.0, 0.0)), 0.03)); // folded bill
    }
    // watch chain from a button to the pocket, a cinch with its buckle across the back
    let chain: Vec<V3> = linspace(9.0, 38.0, 12)
        .filter_map(|a| spot(a, 6.35 - 0.75 * (PI * (a - 9.0) / 29.0).sin()).map(|l| l.p(0.0, -0.08, 0.0)))
        .collect();
    let links = spline(&chain, 4);
    let r: Vec<f64> = (0..links.len()).map(|i| cfg.pick(0.19 + 0.055 * (i as f64 * PI / 2.0).cos(), 0.3)).collect();
    o.push(add(Tube::new(&links, &r, false), 0.03));
    for (z, r) in [(5.95, 0.26), (6.2, 0.26)] {
        let p: Vec<V3> = linspace(128.0, 232.0, 21).filter_map(|a| spot(a, z).map(|l| l.p(0.0, 0.05, 0.0))).collect();
        o.push(add(Tube::new(&p, &vec![r; p.len()], false), 0.05));
    }
    if let Some(l) = spot(180.0, 6.07) {
        o.push(add(l.cuboid([0.0, -0.12, 0.0], [0.62, 0.26, 0.5], 0.12, ID), 0.02));
        o.push(sub(l.cuboid([0.0, -0.4, 0.0], [0.34, 0.2, 0.25], 0.05, ID), 0.02));
        o.push(add(l.cone([-0.3, -0.24, 0.0], [0.35, -0.24, 0.0], 0.13, 0.13), 0.02));
    }
    // gem pouch at the right hip, drawstring and one stone showing
    if let Some(l) = spot(-112.0, 3.75) {
        o.push(add(l.ell([0.0, -0.5, -0.35], [0.95, 0.72, 1.0], ID), 0.1));
        o.push(add(l.cone([0.0, -0.45, 0.4], [0.0, -0.5, 0.95], 0.42, 0.62), 0.12));
        o.push(add(Ring(l.p(0.0, -0.45, 0.48), UP, 0.45, cfg.pick(0.2, 0.28)), 0.03));
        o.push(add(brilliant(l.p(0.0, -0.55, 1.2), l.r, cfg.pick(0.55, 0.65), 6), 0.02));
        for s in SIDES {
            o.push(add(l.vine(&[[s * 0.15, -0.95, 0.45], [s * 0.4, -1.2, 0.05], [s * 0.35, -1.27, -0.45]], &[cfg.pick(0.18, 0.28)]), 0.04));
        }
    }
    let head = Place::new(at(1.3, 0.75, 11.75), rot(9.0, 6.0, 15.0), 1.06);
    neck(cfg, &at, &head, o);
    face(cfg, &head, o);
    let gem = head.c + head.r * (EYE + LOOK * (5.0 / LOOK.len())) * head.s;
    arms(cfg, &at, gem, head.r * LOOK.unit(), o);
}

/// Baggy trousers tucked into stockings; buckled shoes, the left heel up.
fn legs(cfg: &Cfg, z0: f64, o: &mut Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, z0 + z);
    o.push(add(Ellipsoid(at(0.75, 2.8, 3.55), v(2.25, 2.05, 1.35), ID), 0.4));
    for (sx, hip, knee, ankle, dir, lift) in [
        (-1.0, at(-0.35, 2.8, 3.3), at(-0.85, 2.25, 1.95), at(-0.95, 2.75, 0.95), v(-0.35, -1.0, 0.0), 0.0),
        (1.0, at(1.9, 2.7, 3.3), at(2.65, 1.45, 2.3), at(2.7, 2.35, 1.25), v(0.35, -1.0, 0.0), 28.0),
    ] {
        o.push(add(Blend(vec![Box::new(Cone(hip, knee, 1.35, 1.12)), Box::new(Cone(knee, knee + (ankle - knee) * 0.35, 1.12, 0.95))], 0.4), 0.35));
        let d = (ankle - knee).unit();
        o.push(add(Ring(knee + (ankle - knee) * 0.42, d, 0.72, 0.3), 0.08)); // knee band
        o.push(add(Cone(knee + (ankle - knee) * 0.4, ankle, 0.78, 0.6), 0.08));
        if !cfg.fdm {
            for a in [30.0, 200.0, 290.0] {
                let q = basis(d, v(0.0, -1.0, 0.0));
                let e = q.0[0] * f64::to_radians(a).sin() + q.0[1] * f64::to_radians(a).cos();
                let a = hip + (knee - hip) * 0.35;
                o.push(sub(vine(&[a + e * 1.36, knee - (knee - hip) * 0.2 + e * 1.24, knee + e * 1.2], &[0.04, 0.1, 0.04]), 0.2));
            }
        }
        // shoe: sole, upper, turned-up toe, tongue and buckle
        let f = Place::new(v(ankle[0], ankle[1], ankle[2] - 0.55), basis(UP, -dir) * rot(-lift, 0.0, 0.0), 1.0);
        o.push(add(f.ell([0.0, -0.75, 0.05], [0.8, 1.55, 0.62], ID), 0.15));
        o.push(add(f.ell([0.0, 0.1, 0.25], [0.72, 0.75, 0.7], ID), 0.15));
        o.push(add(f.vine(&[[0.0, -1.7, 0.0], [0.0, -2.45, 0.15], [0.0, -2.75, 0.65]], &[0.55, 0.4, cfg.pick(0.32, 0.46)]), 0.12));
        o.push(add(f.cuboid([0.0, -0.8, -0.42], [0.74, 1.5, 0.2], 0.1, ID), 0.06));
        o.push(add(f.cuboid([0.0, 0.3, -0.5], [0.6, 0.5, 0.26], 0.08, ID), 0.05));
        o.push(add(f.cuboid([0.0, -0.85, 0.62], [0.42, 0.34, 0.16], 0.06, rot(22.0, 0.0, 0.0)), 0.03));
        if !cfg.fdm {
            o.push(sub(f.cuboid([0.0, -0.9, 0.8], [0.2, 0.15, 0.15], 0.03, rot(22.0, 0.0, 0.0)), 0.02));
        }
        let _ = sx;
    }
}

fn neck(cfg: &Cfg, at: &impl Fn(f64, f64, f64) -> V3, head: &Place, o: &mut Vec<Op>) {
    let a = at(1.1, 1.5, 9.6);
    o.push(add(Cone(a, head.p(0.0, 0.5, -1.3), 0.95, 0.9), 0.2));
    let up = (head.c - a).unit();
    let k = Place::new(at(1.12, 1.4, 9.9), basis(up, v(0.35, -1.0, 0.0)), 1.0); // b: front
    for (r, dz) in [(1.12, 0.0), (1.02, 0.42)] {
        let p: Vec<V3> = linspace(0.0, TAU, 29).map(|t| k.p(r * t.sin(), r * t.cos(), dz + 0.12 * (3.0 * t).sin())).collect();
        o.push(add(Tube::new(&p, &[0.36; 29], false), 0.1));
    }
    let q = k.p(0.0, 1.35, 0.0);
    o.push(add(Sphere(q, 0.46), 0.08));
    for s in SIDES {
        let w = |x: f64, y: f64, z: f64| q + v(x, y, z);
        o.push(add(vine(&[w(s * 0.2, -0.1, -0.1), w(s * 0.6, -0.42, -0.7), w(s * 0.75, -0.42, -1.45)], &[0.3, 0.42, cfg.pick(0.34, 0.48)]), 0.06));
    }
}

fn face(cfg: &Cfg, l: &Place, o: &mut Vec<Op>) {
    let t = |r: f64| cfg.r_feature(r * l.s) / l.s;
    let mut b: Vec<Op> = vec![
        add(l.ell([0.0, 0.35, 0.25], [1.9, 2.1, 2.0], ID), 0.05),
        add(l.ell([0.0, -0.75, -0.75], [1.5, 1.35, 1.3], ID), 0.6),
        add(l.ell([0.0, -1.55, -1.75], [0.72, 0.6, 0.55], ID), 0.35), // chin
        add(l.ell([0.0, -1.75, 0.55], [1.35, 0.4, 0.34], ID), 0.3),   // brow ridge
    ];
    for s in SIDES {
        b.push(add(l.ell([s * 1.05, -1.5, -0.6], [0.66, 0.6, 0.55], ID), 0.25)); // cheek pushed up by the grin
        b.push(add(l.cone([s * 1.3, 0.0, -0.95], [s * 0.8, -1.2, -1.75], 0.5, 0.45), 0.35));
        // long ear, folded rim
        b.push(add(l.cone([s * 1.7, 0.25, -0.2], [s * 3.15, 0.95, 0.75], 0.68, t(0.34)), 0.15));
        b.push(add(l.ball([s * 1.85, 0.05, -0.75], 0.36), 0.12));
        if !cfg.fdm {
            b.push(sub(l.cone([s * 2.0, -0.42, -0.2], [s * 2.8, 0.38, 0.45], 0.3, 0.14), 0.1));
        }
    }
    let probe = Field::from_ops(&b, cfg.vox(0.15), 0.6);
    o.extend(b);
    // nose: a great bulb
    o.push(add(l.cone([0.0, -2.0, 0.25], [0.0, -2.75, -0.55], 0.32, 0.58), 0.15));
    for s in SIDES {
        o.push(add(l.ball([s * 0.5, -2.35, -0.72], 0.33), 0.12));
        o.push(sub(l.ball([s * 0.28, -2.72, -1.08], 0.14), 0.05));
    }
    // grin under the moustache, lower lip, dimples
    o.push(sub(l.vine(&[[-0.95, -1.75, -1.0], [-0.5, -2.05, -1.38], [0.0, -2.15, -1.5], [0.5, -2.05, -1.38], [0.95, -1.75, -1.0]], &[0.1, 0.24, 0.3, 0.24, 0.1]), 0.06));
    o.push(add(l.cone([-0.4, -2.0, -1.72], [0.4, -2.0, -1.72], 0.2, 0.2), 0.08));
    if !cfg.fdm {
        o.push(add(l.cuboid([0.0, -1.88, -1.36], [0.5, 0.2, 0.12], 0.05, ID), 0.03)); // upper teeth
        o.push(sub(l.cone([0.0, -2.15, -1.25], [0.0, -2.15, -1.5], 0.05, 0.05), 0.02));
    }
    for s in SIDES {
        // moustache curled up at the ends
        let w = [[s * 0.05, -2.42, -1.12], [s * 0.6, -2.4, -1.28], [s * 1.25, -2.05, -1.15], [s * 1.75, -1.85, -0.72], [s * 1.62, -1.98, -0.32]];
        o.push(add(l.vine(&w, &[0.26, 0.36, 0.33, t(0.28), t(0.24)]), 0.06));
        if !cfg.fdm {
            let g = [[s * 0.2, -2.72, -1.1], [s * 0.7, -2.72, -1.22], [s * 1.25, -2.38, -1.1]];
            o.push(sub(l.vine(&g, &[0.12, 0.15, 0.1]), 0.03));
        }
        // side whiskers
        for (y, z, k) in [(-0.35, -0.55, 0.5), (-0.55, -1.1, 0.55), (-0.85, -1.6, 0.5)] {
            let a = [s * 1.45, y, z];
            o.push(add(l.vine(&[a, [s * (1.75 + 0.1 * k), y - 0.15, z - 0.35], [s * 1.95, y + 0.1, z - 0.95]], &[0.45, 0.4, t(0.24)]), 0.08));
        }
    }
    // short pointed beard, combed in three locks
    for (x, k) in [(-0.42, 0.85), (0.42, 0.85), (0.0, 1.15)] {
        o.push(add(l.vine(&[[x, -1.75, -1.95], [x * 1.1, -2.1, -2.4], [x * 0.7, -2.15, -2.45 - 0.75 * k]], &[0.42, 0.42, t(0.25)]), 0.06));
    }
    // right eye screwed shut: a crease under a puckered lid, crow's feet
    o.push(sub(l.ell([-0.72, -2.05, 0.08], [0.55, 0.3, 0.32], ID), 0.12));
    o.push(add(l.ell([-0.72, -1.86, 0.2], [0.52, 0.3, 0.26], rot(0.0, 14.0, 0.0)), 0.06));
    o.push(add(l.ell([-0.74, -1.86, -0.16], [0.5, 0.3, 0.2], rot(0.0, -8.0, 0.0)), 0.06));
    if !cfg.fdm {
        for (dz, dx) in [(0.3, 0.42), (0.0, 0.5), (-0.28, 0.4)] {
            o.push(sub(l.cone([-1.25, -1.72, 0.02 + 0.3 * dz], [-1.25 - dx, -1.42, 0.02 + 1.2 * dz], 0.14, 0.1), 0.03));
        }
        for z in [1.15, 1.5] {
            let p = [[-0.95, -1.78, z - 0.12], [-0.2, -2.0, z], [0.7, -1.9, z + 0.16]];
            o.push(sub(l.vine(&p, &[0.05, 0.1, 0.05]), 0.05)); // furrowed forehead
        }
    }
    loupe(cfg, l, &probe, o);
    hair(cfg, l, o);
}

/// Jeweler's loupe on a head strap, a second lens swung up on its arm.
fn loupe(cfg: &Cfg, l: &Place, probe: &Field, o: &mut Vec<Op>) {
    let d = LOOK.unit();
    let q = |k: f64| {
        let p = EYE + d * k;
        [p[0], p[1], p[2]]
    };
    let axis = l.r * d;
    let ring = |k: f64, r: f64, w: f64| Ring(l.p(q(k)[0], q(k)[1], q(k)[2]), axis, r * l.s, w * l.s);
    let w = cfg.pick(0.17, 0.24);
    o.push(add(l.disc(q(0.0), q(0.85), 0.98, 0.86, 0.08), 0.04)); // leather cup
    o.push(add(ring(0.72, 0.84, w), 0.03));
    o.push(add(l.disc(q(0.7), q(1.7), 0.72, 0.72, 0.05), 0.02));
    if !cfg.fdm {
        for i in 0..12 {
            let a = TAU * i as f64 / 12.0;
            let m = basis(axis, l.dir(0.0, 0.0, 1.0));
            let c = l.p(q(1.2)[0], q(1.2)[1], q(1.2)[2]) + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.74 * l.s);
            o.push(add(Cone(c - axis * 0.28, c + axis * 0.28, 0.11, 0.11), 0.02)); // milled grip
        }
    }
    o.push(add(l.disc(q(1.65), q(2.25), 0.92, 1.04, 0.06), 0.02));
    o.push(add(ring(2.22, 0.94, w), 0.02));
    o.push(sub(l.disc(q(cfg.pick(1.95, 2.15)), q(2.6), 0.52, 0.58, 0.04), 0.03));
    let g = q(1.6);
    o.push(add(l.ball(g, 0.72), 0.02)); // bulge of the lens
    // spare lens on a hinged arm
    let (a, b) = ([1.55, -2.35, 0.55], [2.1, -2.75, 1.75]);
    o.push(add(l.vine(&[[1.35, -2.35, 0.25], a, b], &[t_arm(cfg)]), 0.05));
    let c = Place::new(l.p(2.35, -2.8, 2.35), l.r * rot(-12.0, 0.0, 20.0), l.s);
    o.push(add(c.disc([0.0, 0.3, 0.0], [0.0, -0.3, 0.0], 0.74, 0.74, 0.06), 0.03));
    o.push(sub(c.ell([0.0, -0.5, 0.0], [0.46, 0.3, 0.46], ID), 0.02));
    // strap round the head, found on the bare skull so that the hair lies over it
    let strap: Vec<V3> = linspace(40.0, 338.0, 40)
        .filter_map(|a| {
            let (s, c) = f64::to_radians(a).sin_cos();
            let from = l.p(0.0, 0.2, 0.35 + 0.35 * bump(a - 185.0, 150.0));
            probe.surface_point(from, l.dir(s, -c, 0.0), 2.4 * l.s)
        })
        .collect();
    let up = l.dir(0.0, 0.0, 1.0);
    for dz in [-0.2, 0.2] {
        let p: Vec<V3> = strap.iter().map(|p| *p + up * dz).collect();
        o.push(add(Tube::new(&p, &vec![cfg.pick(0.28, 0.36); p.len()], false), 0.06));
    }
}

fn t_arm(cfg: &Cfg) -> f64 {
    cfg.pick(0.32, 0.47)
}

/// Bald on top, wild at the sides; eyebrows like two startled hedgehogs.
fn hair(cfg: &Cfg, l: &Place, o: &mut Vec<Op>) {
    let mut rng = Rng::new(1707);
    let n = if cfg.fdm { 34 } else { 105 };
    for i in 0..n {
        let z = 0.75 - 1.75 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let q = v((1.0 - z * z).max(0.0).sqrt() * a.cos(), (1.0 - z * z).max(0.0).sqrt() * a.sin(), z);
        if q[1] < 0.05 && q[0].abs() < 0.9 || q[1] < -0.1 || q[0].abs() > 0.8 && q[2] < -0.05 && q[1] < 0.45 || q[2] > 0.5 && q[1] < 0.35 {
            continue;
        }
        let p = v(0.0, 0.35, 0.25) + q.zip(v(1.85, 2.05, 1.95), |a, b| a * b);
        let k = rng.uniform(0.75, 1.4);
        let d1 = (q + v(0.0, 0.25, 0.1) + v(rng.normal(0.0, 0.18), rng.normal(0.0, 0.18), rng.normal(0.0, 0.18))).unit();
        let d2 = (d1 + v(q[0] * 0.3, 0.35, 0.55 * q[2] + rng.uniform(-0.35, 0.45))).unit();
        let e = [p - q * 0.3, p + d1 * (0.7 * k), p + d1 * (0.7 * k) + d2 * (0.8 * k)].map(|p| p.0);
        o.push(add(l.vine(&e, &[cfg.pick(0.56, 0.66), cfg.pick(0.43, 0.56), cfg.pick(0.24, 0.42)]), cfg.pick(0.08, 0.14)));
    }
    // three hairs still standing on the crown
    for (x, k) in [(-0.3, 1.0), (0.25, 1.25)] {
        o.push(add(l.vine(&[[x, 0.4, 2.05], [x * 1.3, 0.3, 2.6], [x * 3.2, 0.7, 2.6 + 0.7 * k]], &[0.46, cfg.pick(0.36, 0.46), cfg.pick(0.22, 0.42)]), 0.08));
    }
    let brows: &[(f64, f64, [f64; 2])] = &[(0.2, 0.62, [0.0, 0.6]), (0.52, 0.72, [0.25, 0.75]), (0.85, 0.72, [0.5, 0.75]), (1.15, 0.62, [0.8, 0.6]), (1.38, 0.45, [1.05, 0.35])];
    for s in SIDES {
        // the left brow is shot up over the loupe, the right one is down on the shut eye
        let (z0, up) = if s > 0.0 { (0.72, 0.35) } else { (0.0, -0.1) };
        for (i, &(x, z, d)) in brows.iter().enumerate() {
            if cfg.fdm && i % 2 == 1 {
                continue;
            }
            let y = -2.02 + 0.32 * x * x;
            let a = [s * x, y + 0.2, z + z0];
            let m = [s * (x + 0.3 * d[0]), y - 0.42, z + z0 + 0.32 + 0.4 * up];
            let e = [s * (x + 0.85 * d[0] + 0.1), y - 0.62, z + z0 + 0.45 + d[1] + up];
            o.push(add(l.vine(&[a, m, e], &[cfg.pick(0.42, 0.52), cfg.pick(0.38, 0.5), cfg.pick(0.27, 0.44)]), 0.05));
        }
    }
}

/// Left hand under the stone, fingertips round its girdle; right hand with the tweezers.
fn arms(cfg: &Cfg, at: &impl Fn(f64, f64, f64) -> V3, gem: V3, look: V3, o: &mut Vec<Op>) {
    let r = 1.5;
    let up = basis(UP, -look); // the stone stands on its point, table up and tipped to the loupe
    o.push(add(brilliant(gem, up * rot(16.0, 0.0, 22.5), r, 8), 0.0));
    // palm below, wrist from behind and outside
    let palm = gem + v(0.35, 0.35, -1.75);
    let wrist = palm + v(0.35, 0.55, -0.75);
    let sleeve = |s0: V3, e: V3, w: V3, o: &mut Vec<Op>| {
        let (u, f) = ((e - s0).unit(), (w - e).unit());
        o.push(add(Blend(vec![Box::new(Sphere(s0, 1.22)), Box::new(Cone(s0, s0 + (e - s0) * 0.55, 1.2, 1.3)), Box::new(Cone(s0 + (e - s0) * 0.55, e, 1.25, 1.0))], 0.3), 0.3));
        for (k, r, w) in [(0.45, 1.22, 0.2), (0.75, 1.13, 0.16)] {
            o.push(sub(Ring(s0 + (e - s0) * k, (u + f * 0.3).unit(), r + 0.05, w), 0.15)); // creases
        }
        o.push(add(Ring(s0 + (e - s0) * 0.62, u, 1.05, cfg.pick(0.3, 0.36)), 0.04)); // sleeve garter
        let c = e + f * 0.35;
        o.push(add(Disc(c - f * 0.45, c + f * 0.3, 1.1, 1.08, 0.2), 0.06)); // rolled cuff
        o.push(add(Ring(c + f * 0.25, f, 0.92, 0.28), 0.04));
        o.push(add(Cone(e, e + (w - e) * 0.45, 0.72, 0.74), 0.1));
        o.push(add(Cone(e + (w - e) * 0.45, w, 0.74, 0.5), 0.12));
    };
    let s0 = at(2.75, 1.7, 8.75);
    let (e, w) = two_bone(s0, wrist, 3.0, 3.1, v(0.9, 0.35, -0.9));
    sleeve(s0, e, w, o);
    o.push(add(Cone(w, palm, 0.55, 0.62), 0.12));
    let p = Place::new(palm, basis(UP, v(-0.3, -1.0, 0.0)), 1.0);
    o.push(add(p.ell([0.0, 0.0, 0.05], [0.95, 0.9, 0.5], ID), 0.2));
    let rf = cfg.pick(0.3, 0.46);
    let fingers: &[f64] = if cfg.fdm { &[-20.0, 60.0, 140.0, 235.0] } else { &[-48.0, 0.0, 47.0, 95.0, 212.0] };
    for (i, a) in fingers.iter().enumerate() {
        let (sn, cs) = a.to_radians().sin_cos();
        let q = |k: f64, z: f64| {
            let c = p.p(k * sn, k * cs, z);
            let g = v(gem[0], gem[1], c[2]);
            c + (g - v(palm[0], palm[1], c[2])) * step(0.2, 1.6, z)
        };
        let k = if i + 1 == fingers.len() { 0.9 } else { 1.0 };
        let j = [q(0.7, 0.0), q(1.42, 0.42 * k), q(1.68, 1.15 * k), q(1.45, 1.85 * k)];
        for w in j.windows(2) {
            o.push(add(Cone(w[0], w[1], rf * 1.05, rf), 0.06));
        }
        for c in &j[1..3] {
            o.push(add(Sphere(*c, rf * 1.13), 0.03));
        }
    }

    // tweezers, held out over the tray with a chip in the points
    let hand = at(-3.35, -2.7, 6.1);
    let d = v(-0.42, -0.78, -0.42).unit();
    let m = basis(d, v(-0.75, 0.25, 0.6));
    let s0 = at(-0.95, 1.85, 8.6);
    let (e, w) = two_bone(s0, hand - d * 0.2 + m.0[1] * 0.95 + v(0.3, 0.6, 0.1), 3.0, 3.1, v(-1.0, 0.5, -0.55));
    sleeve(s0, e, w, o);
    o.push(add(Cone(w, hand + m.0[1] * 0.85, 0.52, 0.55), 0.15));
    o.extend(grip(cfg, hand, d, m.0[1], 0.5, 0.92, 1.0));
    let side = m.0[0];
    let ra = cfg.pick(0.33, 0.47);
    for s in SIDES {
        let q = |k: f64, w: f64| hand + d * k + side * (s * w);
        o.push(add(vine(&[q(-1.9, 0.08), q(-0.8, 0.38), q(1.0, 0.5), q(2.3, 0.42), q(3.15, 0.18)], &[ra, ra, ra, ra, cfg.pick(0.3, 0.45)]), 0.04));
    }
    o.push(add(Sphere(hand - d * 1.9, cfg.pick(0.42, 0.52)), 0.05));
    o.push(add(brilliant(hand + d * 3.45, basis(d, UP), cfg.pick(0.62, 0.72), 6), 0.02));
}
