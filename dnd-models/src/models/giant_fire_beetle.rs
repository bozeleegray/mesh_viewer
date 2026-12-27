//! Giant Fire Beetle, Small, 25 mm base: it has taken a miner's lantern for a mate. Reared up in front of it with the
//! wing cases thrown open, it hugs the lantern on its hook and bends its antennae to a heart.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::common::{mushroom, whole};
use crate::kits::place::{two_bone, Disc, Local};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 2058;
/// Top of the base.
const H: f64 = 3.2;
/// The way the beetle faces, and its near side (toward the viewer).
const AHEAD: V3 = v(0.8, -0.6, 0.0);
const NEAR: V3 = v(-0.6, -0.8, 0.0);
/// Distance of the lantern's axis in front of the beetle's middle, and its radius.
const LAMP: f64 = 5.7;
const LAMP_R: f64 = 2.25;

/// A point by its distance ahead of the beetle's middle, to its near side and above the base.
fn at(ahead: f64, near: f64, z: f64) -> V3 {
    v(-2.5, 1.9, H + z) + AHEAD * ahead + NEAR * near
}

/// The body's frame: x to the near side, y along the body to the head, z out of the back.
fn trunk() -> Local {
    let (s, c) = 58f64.to_radians().sin_cos();
    Local::new(at(0.0, 0.0, 10.6), M3([NEAR, AHEAD * c + UP * s, UP * c - AHEAD * s]), 1.0)
}

/// The head's frame, bent down over the lantern.
fn head() -> Local {
    let (s, c) = (-14f64).to_radians().sin_cos();
    Local::new(trunk().p(0.0, 5.3, 0.1), M3([NEAR, AHEAD * c + UP * s, UP * c - AHEAD * s]), 1.0)
}

/// Glowing gland: a dome cut to flat facets, in a raised rim.
fn gland(cfg: &Cfg, f: &mut Field, c: V3, out: V3, r: f64) {
    let n = 38;
    let m = basis(out, UP);
    let faces: Vec<V3> = (0..n)
        .map(|i| {
            let z = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n);
            let t = PI * (1.0 + 5f64.sqrt()) * f64::from(i);
            m * v(t.cos() * (1.0 - z * z).sqrt(), t.sin() * (1.0 - z * z).sqrt(), z)
        })
        .collect();
    f.add(Ring(c + out * (0.12 * r), out, r * 1.02, cfg.pick(0.34, 0.5)), 0.2);
    if !cfg.fdm {
        f.sub(Ring(c + out * (0.42 * r), out, r * 1.02, 0.14), 0.03);
    }
    let e = V3::splat(r * 1.3);
    f.add(Func(move |p: V3| faces.iter().map(|n| n.dot(p - c)).fold(-9.0, f64::max) - r, c - e, c + e), 0.02);
}

/// Abdomen, thorax and head, without the cases and wings.
fn body(cfg: &Cfg) -> Vec<Op> {
    let k = trunk();
    let h = head();
    let mut o = vec![
        add(k.ell([0.0, -4.6, -0.1], [3.4, 5.6, 2.5]), 0.0),
        add(k.ell([0.0, 0.2, -0.1], [3.1, 2.6, 2.3]), 0.7),
        // neck shield: broad, arched, with a rim behind and pointed corners
        add(k.ell_r([0.0, 3.0, 0.35], [3.8, 1.9, 2.0], rot(-14.0, 0.0, 0.0)), 0.25),
        add(k.ell([0.0, 4.3, -0.1], [2.0, 1.6, 1.5]), 0.4),
        add(h.ell([0.0, 0.5, 0.0], [2.15, 1.8, 1.45]), 0.3),
        add(h.ell([0.0, 2.0, -0.25], [1.4, 0.95, 0.8]), 0.25), // face plate
        add(h.ell([0.0, 2.75, -0.5], [0.95, 0.55, 0.5]), 0.12), // lip
    ];
    let rim: Vec<V3> = linspace(-1.0, 1.0, 15).map(|t: f64| k.p(3.75 * t, 1.6 + 0.4 * t * t, 0.5 + 1.95 * (1.0 - t * t).max(0.0).sqrt() - 0.25)).collect();
    o.push(add(even(&rim, cfg.pick(0.34, 0.5)), 0.15));
    // and a bead along its sides and front
    let edge: Vec<V3> = linspace(-1.0, 1.0, 25)
        .map(|t: f64| {
            let (y, x) = (t * 0.5 * PI).sin_cos();
            k.p(3.85 * y, 1.5 + 2.75 * x.powf(0.7), 0.35 + 1.15 * (1.0 - y * y))
        })
        .collect();
    o.push(add(even(&edge, cfg.pick(0.42, 0.55)), 0.18));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([s * 3.1, 2.2, 0.3], [s * 4.3, 1.2, 0.3], 0.75, cfg.pick(0.32, 0.5)), 0.3));
        // jaws, open round the lantern's ring
        let jaw = [[s * 0.85, 2.2, -0.55], [s * 1.75, 3.1, -0.6], [s * 1.75, 4.2, -0.65], [s * 0.95, 5.0, -0.7]];
        o.push(add(h.vine(&jaw, &[0.75, 0.72, 0.58, cfg.pick(0.26, 0.5)]), 0.12));
        o.push(add(h.cone([s * 1.65, 3.7, -0.62], [s * 1.0, 3.85, -0.64], 0.45, cfg.pick(0.24, 0.5)), 0.08));
        // feelers of the mouth
        o.push(add(h.vine(&[[s * 0.6, 2.4, -0.8], [s * 0.95, 3.0, -1.5], [s * 0.8, 3.4, -2.2]], &[0.36, cfg.pick(0.34, 0.5), cfg.pick(0.42, 0.55)]), 0.1));
    }
    o
}

/// Rings of the abdomen, the line down the neck shield and its pits.
fn carve(cfg: &Cfg, f: &mut Field) {
    let k = trunk();
    let deep = cfg.pick(0.2, 0.17);
    f.ripple(1.0, |p| {
        let q = k.local(p);
        let ring = ((q[1] + 0.12 * q[0].abs()) * TAU / 1.75).sin();
        let on = smoothstep(-0.9, -1.8, q[1]) * smoothstep(-10.0, -9.0, q[1]);
        // each plate rises to its rear edge and drops there
        let plate = on * deep * smoothstep(0.55, 0.95, ring);
        let mid = 0.15 * smoothstep(0.28, 0.1, q[0].abs()) * smoothstep(1.9, 2.3, q[1]) * smoothstep(4.4, 3.8, q[1]) * smoothstep(0.8, 1.4, q[2]);
        plate + mid
    });
    if !cfg.fdm {
        for (x, y) in [(1.3, 2.6), (2.1, 3.1), (1.1, 3.6), (1.9, 2.3), (2.6, 2.7), (0.7, 3.0), (1.7, 3.9)] {
            for s in [-1.0, 1.0] {
                if let Some(p) = f.surface_point(k.p(s * x * 0.6, y, 0.0), k.dir(s * x * 0.22, 0.0, 1.0), 4.0) {
                    f.sub(Sphere(p, 0.17), 0.05);
                }
            }
        }
    }
}

/// Frame of a wing or its case, hinged at the shoulder of side s: x along it, y outward, z its upper face. It is raised by
/// `lift` degrees from the back and spread by `spread`.
fn hinged(s: f64, hinge: V3, lift: f64, spread: f64) -> Local {
    let m = trunk().r;
    let ((ls, lc), (ss, sc)) = (lift.to_radians().sin_cos(), spread.to_radians().sin_cos());
    let (long, face, side) = (m.0[2] * ls - m.0[1] * lc, m.0[2] * lc + m.0[1] * ls, m.0[0] * s);
    Local::new(trunk().p(s * hinge[0], hinge[1], hinge[2]), M3([long * sc + side * ss, side * sc - long * ss, face]), 1.0)
}

/// Wing case: a hollow half shell with grooves and rows of pits, a bead round its edge.
fn case(cfg: &Cfg, s: f64) -> Vec<Op> {
    let l = hinged(s, v(0.9, 1.1, 1.9), 112.0, 30.0);
    let (t, amp) = (cfg.pick(0.8, 1.34), cfg.pick(0.17, 0.12));
    let c = v(5.0, -0.3, -1.4);
    let (outer, inner) = (v(5.5, 4.0, 2.8), v(5.5 - t, 4.0 - t, 2.8 - t));
    let lines = cfg.pick(5.0, 4.0);
    let pits = cfg.pick(0.08, 0.0);
    let shell = move |p: V3| {
        let q = l.local(p);
        let e = q - c;
        let (a, b) = (Ellipsoid(V3::default(), outer, M3::ID).at(e), Ellipsoid(V3::default(), inner, M3::ID).at(e));
        let w = (1.0 - (e[0] / outer[0]).powi(2)).max(0.03).sqrt();
        let turn = (e[1] / (outer[1] * w)).clamp(-1.0, 1.0).asin() / (0.5 * PI); // 0 on the seam, 1 at the margin
        let ends = smoothstep(0.3, 0.65, w) * smoothstep(0.06, 0.12, turn) * smoothstep(0.98, 0.9, turn);
        let g = (turn * lines * PI).cos().abs();
        let groove = smoothstep(0.45, 0.05, g) * ends;
        let pit = groove * (0.5 + 0.5 * (e[0] * TAU / 0.75).cos());
        let top = a + (amp * groove + pits * pit) * smoothstep(-0.5, 0.0, a + 0.4);
        smax(smax(top, -b, 0.08), (-q[1]).max(-e[2] + 0.25), 0.12)
    };
    let e = V3::splat(9.0);
    let mid = l.at(v(5.0, 1.5, 0.0));
    let r = cfg.pick(0.38, 0.55);
    let arc = |end: f64, edge: bool| -> Vec<V3> {
        linspace(0.12, end, 22)
            .map(|t| {
                let (x, y) = (-(t * PI).cos(), (t * PI).sin());
                // the seam runs over the ridge of the shell, the margin round its rim
                if edge { l.at(c + v(5.2 * x, 3.7 * y, 0.3)) } else { l.at(v(c[0] + 5.2 * x, 0.12, c[2] + 2.55 * y)) }
            })
            .collect()
    };
    vec![
        add(Func(shell, mid - e, mid + e), 0.0),
        add(even(&arc(0.97, true), r), 0.12),
        add(even(&arc(0.97, false), r), 0.12),
        add(Tube::new(&[trunk().p(s * 1.0, 0.6, 1.2), l.at(v(0.3, 0.5, -0.4)), l.at(v(1.7, 1.0, 0.3))], &[1.0, 0.9, 0.55], false), 0.3),
    ]
}

/// Hind wing: a creased skin with veins, half unfolded.
fn wing(cfg: &Cfg, s: f64) -> Vec<Op> {
    let l = hinged(s, v(1.7, 0.2, 1.3), 88.0, 47.0);
    let (len, half) = (9.1, cfg.pick(0.38, 0.66));
    let sag = |x: f64, y: f64| 0.022 * x * x - 0.06 * y * y;
    let skin = move |p: V3| {
        let q = l.local(p);
        let u = (q[0] / len).clamp(0.0, 1.0);
        let wide = 2.7 * (PI * (0.04 + 0.94 * u.powf(0.85))).sin().max(0.0).powf(0.6);
        let (lo, hi) = (-1.35 * wide * (1.0 + 0.06 * (q[0] * 2.6).sin()), 0.62 * wide);
        let edge = (lo - q[1]).max(q[1] - hi).max(-q[0]).max(q[0] - len);
        // veins run out from the hinge
        let fan = (q[1] - 0.4).atan2(q[0] + 3.0);
        let vein = [-0.62f64, -0.38, -0.16, 0.05].iter().map(|a| ((fan - a) * (q[0] + 3.0)).abs()).fold(9.0, f64::min);
        let ridge = 0.17 * smoothstep(0.34, 0.08, vein);
        let crease = 0.16 * (fan * 26.0).sin() * smoothstep(1.0, 4.0, q[0]);
        smax((q[2] - sag(q[0], q[1]) - crease).abs() - half - ridge, edge, 0.2) * 0.82
    };
    let mid = l.at(v(5.3, -0.6, 0.5));
    let e = V3::splat(7.6);
    let front: Vec<V3> = linspace(-0.12, 0.97, 16)
        .map(|u: f64| {
            let x = u.max(0.0);
            let y = 0.62 * 2.7 * (PI * (0.04 + 0.94 * x.powf(0.85))).sin().max(0.0).powf(0.6) - 0.15;
            l.at(v(u * len, y, sag(x * len, y)))
        })
        .collect();
    vec![add(Func(skin, mid - e, mid + e), 0.0), add(taper(&front, 0.72, cfg.pick(0.4, 0.55)), 0.15)]
}

/// A leg: hip, knee and ankle, then the foot through `toes`. `out` is the side the spines of the shin point to.
fn leg(cfg: &Cfg, hip: V3, ankle: V3, pole: V3, l1: f64, l2: f64, toes: &[V3], out: V3) -> Vec<Op> {
    let (knee, ankle) = two_bone(hip, ankle, l1, l2, pole);
    let mid = hip.lerp(knee, 0.45) + (pole - (knee - hip).unit() * pole.dot((knee - hip).unit())).unit() * 0.25;
    let mut o = vec![
        add(Sphere(hip, 1.15), 0.4),
        add(Tube::new(&spline(&[hip, mid, knee], 6), &[0.75, 0.8, 0.9, 1.0, 1.08, 1.12, 1.1, 1.02, 0.95, 0.85, 0.76, 0.7, 0.68], true), 0.25),
        add(Tube::new(&[knee, knee.lerp(ankle, 0.35), ankle], &[0.52, 0.6, 0.78], true), 0.1),
    ];
    let d = (ankle - knee).unit();
    let n = out.perp(d).unit();
    for i in 0..cfg.choose(4, 2) {
        let q = knee.lerp(ankle, 0.35 + cfg.pick(0.19, 0.4) * f64::from(i));
        o.push(add(Cone(q + n * 0.35, q + n * 1.05 + d * 0.45, 0.42, cfg.pick(0.3, 0.55)), 0.1));
    }
    // foot of short flared joints, two claws
    let mut line = vec![ankle];
    line.extend(toes);
    let line = spline(&line, 4);
    let r = cfg.pick(0.4, 0.55);
    o.push(add(even(&line, r * 0.9), 0.08));
    for q in line.windows(2).skip(1).step_by(2) {
        let w = (q[1] - q[0]).unit();
        o.push(add(Cone(q[0] - w * 0.3, q[0] + w * 0.35, r * 0.95, r * 1.4), 0.05));
    }
    let (e, w) = (line[line.len() - 1], (line[line.len() - 1] - line[line.len() - 2]).unit());
    let side = w.cross(out).unit();
    for s in [-1.0, 1.0] {
        o.push(add(Cone(e, e + w * 0.95 + side * (0.62 * s), r, cfg.pick(0.32, 0.6)), 0.08));
    }
    o
}

/// A point on the lantern's glass, `turn` degrees round from the side the beetle is on.
fn glass(turn: f64, r: f64, z: f64) -> V3 {
    let (s, c) = turn.to_radians().sin_cos();
    at(LAMP - r * c, r * s, z)
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let k = trunk();
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        // round the lantern
        let r = LAMP_R + 0.45;
        let z = 9.2 + 0.9 * s;
        o.extend(leg(cfg, k.p(s * 2.2, 2.4, -1.4), glass(s * 78.0, r + 0.5, z), NEAR * s + UP * 0.5, 4.0, 4.3, &[glass(s * 112.0, r, z - 0.1), glass(s * 146.0, r, z - 0.4)], NEAR * s + UP * 0.6));
        // under it
        let z = 5.7 - 0.3 * s;
        o.extend(leg(cfg, k.p(s * 2.2, -0.6, -1.8), glass(s * 72.0, r + 0.6, z), NEAR * s - UP * 0.5, 3.9, 4.2, &[glass(s * 100.0, r, z + 0.3), glass(s * 128.0, r, z + 0.5)], NEAR * s - UP * 0.6));
        // on tiptoe
        let foot = at(-0.6 - 0.8 * s, s * 6.4, 1.6);
        o.extend(leg(cfg, k.p(s * 1.9, -3.2, -1.7), foot, NEAR * s + UP * 0.9 + AHEAD * 0.5, 4.6, 5.0, &[foot + AHEAD * 1.1 + NEAR * (0.5 * s) - UP * 0.95, foot + AHEAD * 2.6 + NEAR * (0.8 * s) - UP * 1.1], NEAR * s - AHEAD));
    }
    o
}

/// Antennae bent to a heart over the lantern, their clubs side by side.
fn antennae(cfg: &Cfg, o: &mut Vec<Op>) {
    let r = cfg.pick(0.4, 0.57);
    for s in [-1.0, 1.0] {
        let p = |ahead: f64, near: f64, z: f64| at(ahead, s * near, z);
        let line = spline(&[head().p(s * 0.7, 1.9, 0.2), p(5.0, 2.3, 16.6), p(4.4, 3.7, 18.8), p(3.7, 3.7, 20.9), p(3.5, 2.4, 22.2), p(3.4, 1.0, 21.6), p(3.4, 0.42, 20.2)], 5);
        o.push(add(even(&line, r), 0.12));
        for i in (3..line.len() - 7).step_by(3) {
            let w = (line[i + 1] - line[i]).unit();
            o.push(add(Cone(line[i] - w * 0.35, line[i] + w * 0.3, r, r + cfg.pick(0.17, 0.12)), 0.05));
        }
        let n = line.len();
        for i in [n - 8, n - 5, n - 2] {
            let w = (line[i + 1] - line[i]).unit();
            o.push(add(Ellipsoid(line[i], v(0.72, 0.72, 0.5), basis(w, AHEAD)), 0.05));
        }
    }
}

/// Points of the prop: `out` from the lantern's axis toward the post, z above the base. It stands on the far side, so that
/// the lantern is open to the viewer.
fn prop(out: f64, z: f64) -> V3 {
    at(LAMP, 0.0, z) + v(0.93, 0.37, 0.0) * out
}
const POST: f64 = 6.7;

/// Mine prop with its arm and brace, and the lantern on its hook.
fn gallows(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let grain = cfg.pick(0.09, 0.0);
    let mut beam = |a: V3, b: V3, w: f64, seed: u64| {
        let m = basis((b - a).unit(), v(0.37, -0.93, 0.0));
        let c = Cuboid((a + b) * 0.5, v(w, w, 0.5 * (b - a).len()), 0.18, m);
        let (lo, hi) = c.bbox();
        let g = Noise3::new(0.42, SEED + seed);
        let f = move |p: V3| {
            let q = m.inv(p - a);
            c.at(p) + grain * g.at(v(q[0] * 1.5, q[1] * 1.5, q[2] * 0.16))
        };
        o.push(add(Func(f, lo - V3::splat(0.1), hi + V3::splat(0.1)), 0.04));
    };
    beam(prop(POST, -0.4), prop(POST - 0.2, 21.0), 1.1, 1);
    beam(prop(POST + 1.6, 19.0), prop(-1.0, 19.0), 0.85, 2);
    beam(prop(POST - 0.5, 13.4), prop(2.0, 18.6), 0.65, 3);
    // iron strap with bolts, wedges at the foot
    for z in [18.0, 20.0] {
        for s in [-1.0, 1.0] {
            let n = v(0.37 * s, -0.93 * s, 0.0);
            let q = prop(POST - 0.2, z) + n * 1.05;
            o.push(add(Disc::new(q, q + n * 0.45, 0.5, 0.42), 0.04));
        }
    }
    for t in 0..3 {
        let d = AHEAD * (2.1 * f64::from(t)).cos() + NEAR * (2.1 * f64::from(t)).sin();
        o.push(add(Ellipsoid(prop(POST, 0.2) + d * 1.3, v(1.1, 0.9, 0.9), rot(20.0, 10.0, 70.0 * f64::from(t))), 0.1));
    }

    let r = cfg.pick(0.42, 0.55);
    let q = |z: f64| at(LAMP, 0.0, z);
    // hook and ring
    o.push(add(even(&[q(18.6), q(16.6)], r), 0.2));
    o.push(add(Ring(q(15.3), NEAR, 1.25, r), 0.05));
    // cap in tiers with vents, body, foot
    for (a, b, ra, rb) in [(5.2, 5.9, 2.75, 2.75), (5.8, 6.4, 2.5, 2.15), (11.4, 12.0, 2.6, 2.6), (11.9, 13.1, 2.4, 1.2), (13.0, 13.7, 1.35, 1.35), (13.6, 14.2, 1.1, 0.6)] {
        o.push(add(Disc { a: q(a), b: q(b), ra, rb, ease: 0.12 }, 0.05));
    }
    o.push(add(Disc::new(q(5.6), q(11.8), 1.8, 1.8), 0.05));
    for i in 0..6 {
        let t = 30.0 + 60.0 * f64::from(i);
        o.push(add(rod(glass(t, LAMP_R - 0.05, 5.9), glass(t, LAMP_R - 0.05, 11.7), cfg.pick(0.33, 0.5)), 0.05));
    }
    // the flame, raised on the glass between the bars
    for t in [60.0, 0.0, -60.0, 120.0, 180.0] {
        let line: Vec<V3> = [(0.0, 7.0), (0.12, 7.8), (-0.1, 8.7), (0.08, 9.9)].map(|(x, z)| glass(t + 26.0 * x, 1.75, z)).to_vec();
        o.push(add(Tube::new(&line, &[0.42, 0.58, 0.45, cfg.pick(0.24, 0.45)], true), 0.08));
    }
    o
}

/// What the miner left on the way out: a boot, his helmet with the candle on it, his pick; ore and mushrooms.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // boot, lying on its side toward the viewer
    let l = Local::new(v(1.6, -8.6, H + 1.35), rot(0.0, 0.0, 62.0) * rot(0.0, 14.0, 0.0), 1.0);
    o.push(add(l.vine(&[[0.0, 0.7, -0.1], [0.0, 0.8, 1.4], [0.15, 0.95, 2.9]], &[1.05, 1.1, 1.35]), 0.0));
    o.push(add(l.ell([0.0, -0.9, -0.45], [1.05, 1.9, 0.85]), 0.4));
    o.push(add(l.ell([0.0, -1.9, -0.45], [1.05, 1.0, 0.85]), 0.2));
    o.push(add(l.cuboid([0.0, -0.55, -1.1], [1.2, 2.4, 0.42], 0.25), 0.05));
    o.push(add(l.cuboid([0.0, 1.0, -1.5], [1.05, 0.8, 0.4], 0.15), 0.05));
    o.push(sub(l.cone([0.2, 0.95, 4.6], [0.05, 0.85, 2.3], 0.72, cfg.pick(0.5, 0.35)), 0.08));
    o.push(add(Ring(l.p(0.15, 0.95, 3.6), l.dir(0.08, 0.1, 1.0), 1.12, cfg.pick(0.32, 0.5)), 0.08));
    for i in 0..cfg.choose(3, 2) {
        let z = 0.5 + 0.75 * f64::from(i);
        o.push(add(l.cone([-0.55, -0.42 + 0.1 * z, z], [0.55, -0.42 + 0.1 * z, z + 0.25], cfg.pick(0.22, 0.42), cfg.pick(0.22, 0.42)), 0.04));
    }
    // helmet, tipped over on the near side
    let l = Local::new(v(-7.6, -5.4, H + 0.9), rot(-24.0, 14.0, -30.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.3], [2.1, 2.3, 1.9]), 0.0));
    o.push(sub(l.cuboid([0.0, 0.0, -2.0], [3.2, 3.2, 1.8], 0.1), 0.05));
    o.push(add(l.disc([0.0, 0.0, -0.35 - cfg.pick(0.1, 0.6)], [0.0, 0.0, 0.25], 2.75, 2.7, 0.15), 0.12));
    o.push(add(l.vine(&[[0.0, -2.2, 0.6], [0.0, -1.2, 1.95], [0.0, 0.2, 2.25], [0.0, 1.5, 1.85], [0.0, 2.3, 0.6]], &[cfg.pick(0.3, 0.45)]), 0.1));
    o.push(add(l.disc([0.0, -1.75, 1.1], [0.0, -2.5, 1.6], 0.75, 0.75, 0.1), 0.05));
    o.push(add(l.cone([0.0, -2.2, 1.4], [0.0, -2.3, 3.1], 0.55, 0.5), 0.08));
    o.push(add(l.vine(&[[0.0, -2.3, 3.0], [0.1, -2.35, 3.6], [0.0, -2.4, 4.3]], &[cfg.pick(0.36, 0.5), cfg.pick(0.46, 0.56), cfg.pick(0.24, 0.5)]), 0.05));
    // pick, dropped behind: haft across the stones
    let (a, b) = (v(6.0, 6.5, H + 0.9), v(-2.2, 9.1, H + 0.6));
    o.push(add(rod(a, b, cfg.r_haft(0.55)), 0.0));
    let d = (b - a).unit();
    let n = d.cross(UP).unit();
    let up = (UP + n * 0.45).unit();
    let c = a - d * 0.1;
    let irons = [c - n * 3.0 + d * 0.9 + up * -0.1, c - n * 1.6 + d * 0.2 + up * 0.35, c + up * 0.45, c + n * 1.6 + d * 0.2 + up * 0.35, c + n * 3.0 + d * 0.9];
    o.push(add(Tube::new(&spline(&irons, 4), &[0.3, 0.4, 0.5, 0.56, 0.6, 0.64, 0.7, 0.76, 0.8, 0.76, 0.7, 0.64, 0.6, 0.56, 0.5, 0.4, 0.3].map(|r: f64| cfg.r_feature(r)), true), 0.08));
    // lumps of ore with flat faces
    for (x, y, r, t) in [(6.6, -7.2, 1.35, 10.0), (8.4, -5.6, 1.0, 50.0), (9.7, -3.4, 0.8, 80.0), (-3.2, -9.7, 1.0, 35.0), (-4.9, -9.0, 0.7, 5.0), (-9.6, 2.6, 1.1, 60.0), (-7.8, 6.0, 1.2, 25.0)] {
        for (i, e) in [1.0, 0.92].into_iter().enumerate() {
            let turn = rot(25.0 + 40.0 * i as f64, 30.0 - 15.0 * i as f64, t);
            o.push(add(Cuboid(v(x, y, H + 0.45 * r), v(r, 0.8 * r, 0.85 * r) * e, 0.08, turn), 0.03));
        }
    }
    for (x, y, s, lx) in [(-10.0, -1.4, 1.35, -0.2), (-9.4, 0.4, 0.95, 0.2), (9.9, 3.9, 1.1, 0.1)] {
        o.extend(mushroom(cfg, v(x, y, H - 0.1), v(lx, 0.1, 1.0), s));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let vox = cfg.vox(0.11);
    let (lo, hi) = (v(-14.5, -13.5, H - 0.7), v(12.5, 13.5, H + 24.0));

    // the beetle on its own grid, so that it does not melt into the lantern
    let mut beast = Field::new(lo, hi, vox);
    beast.apply_ops(&body(cfg));
    carve(cfg, &mut beast);
    let (k, h) = (trunk(), head());
    for s in [-1.0, 1.0] {
        // eye, and the gland over it
        beast.add(h.ell([s * 1.95, 0.9, -0.1], [0.75, 0.95, 0.85]), 0.05);
        gland(cfg, &mut beast, h.p(s * 1.2, 0.35, 0.95), h.dir(s * 0.6, 0.45, 1.0), 1.12);
    }
    gland(cfg, &mut beast, k.p(0.0, -7.3, 1.75), k.dir(0.0, -0.5, 1.0), 1.5);
    let mut o = legs(cfg);
    antennae(cfg, &mut o);
    beast.apply_ops(&o);
    for s in [-1.0, 1.0] {
        for part in [case(cfg, s), wing(cfg, s)] {
            let mut f = Field::new(lo, hi, vox);
            f.apply_ops(&part);
            beast.d.iter_mut().zip(&f.d).for_each(|(a, b)| *a = a.min(*b));
        }
    }

    let mut scene = Field::new(lo, hi, vox);
    scene.apply_ops(&gallows(cfg));
    scene.apply_ops(&floor(cfg));
    scene.d.iter_mut().zip(&beast.d).for_each(|(a, b)| *a = a.min(*b));
    drop(beast);
    // things on the floor end at the edge of the base; what is above may stand out over it
    scene.map(|p, d| {
        let d = d.max(H - 0.6 - p[2]);
        if p[2] < H + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d }
    });
    scene.fill_voids();
    let solid = textured_base(DIAM, Style::Cobblestone, SEED, cfg)?.union(&scene.to_solid()?);
    figure(whole(solid), &[("height", h.p(0.0, 0.0, 2.2)[2] - H)])
}
