//! Bake-kani, Medium, 25 mm base: the monster crab of Japanese (Yamanashi) folklore. It haunts a ruined mountain temple in
//! the guise of a monk and puts a riddle to every priest who stays the night, killing those who cannot answer, until one
//! names it ("two big feet, eight small, walking sideways, eyes turned to the heavens") and strikes it with his tokko.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::yokai::{Cloth, merge};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static BODY: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 1.6, 11.2), r: rot(-60.0, 0.0, 8.0), s: 1.17 });
const SA: f64 = 5.5;
const SB: f64 = 4.3;
const ST: f64 = 2.5;
const SV: f64 = 1.75;
const DECK: f64 = 1.5;
const VOX: f64 = 0.082;
const SLANT: f64 = 38.0_f64.to_radians();
/// The legs of the left side, then the right: root in the body frame, knee, foot (x, y).
const LEGS: [[(V3, V3, [f64; 2]); 4]; 2] = [
    [
        (v(3.5, -1.0, -0.9), v(8.6, -2.8, 10.2), [8.4, -7.2]),
        (v(3.7, 0.5, -0.9), v(9.7, 0.9, 9.8), [11.0, -1.0]),
        (v(3.4, 1.9, -0.8), v(8.7, 4.8, 8.8), [9.7, 5.2]),
        (v(2.4, 3.1, -0.6), v(5.2, 7.2, 7.2), [5.2, 10.0]),
    ],
    [
        (v(-3.5, -1.0, -0.9), v(-8.6, -3.0, 10.0), [-9.0, -6.0]),
        (v(-3.7, 0.5, -0.9), v(-9.7, 0.6, 9.8), [-11.0, 0.4]),
        (v(-3.4, 1.9, -0.8), v(-8.6, 4.4, 9.0), [-9.8, 4.9]),
        (v(-2.4, 3.1, -0.6), v(-4.2, 7.2, 7.2), [-1.9, 10.6]),
    ],
];

/// A point in the frame of the body.
fn to_body(p: V3) -> V3 {
    BODY.r.inv(p - BODY.c) / BODY.s
}

/// Distance to the body in its own frame: -y the front edge, +z the back of the shell, -z the belly.
fn shell_d(x: f64, y: f64, z: f64, relief: f64) -> f64 {
    let xs = x / (1.0 - 0.055 * y.clamp(-4.5, 4.5));
    let c = if z > 0.0 { ST } else { SV };
    let k0 = ((xs / SA).powi(2) + (y / SB).powi(2) + (z / c).powi(2)).sqrt();
    let k1 = ((xs / SA.powi(2)).powi(2) + (y / SB.powi(2)).powi(2) + (z / c.powi(2)).powi(2)).sqrt() + 1e-06;
    let mut d = k0 * (k0 - 1.0) / k1;
    if relief != 0.0 {
        let g = |cx: f64, cy: f64, rx: f64, ry: f64| (-((x.abs() - cx) / rx).powi(2) - ((y - cy) / ry).powi(2)).exp();
        let top = (z / 0.9).clamp(0.0, 1.0);
        let h = 0.42 * g(0.0, -1.5, 1.5, 1.2)
            + 0.45 * g(2.9, 0.5, 1.4, 1.8)
            + 0.35 * g(0.0, 1.9, 1.1, 1.0)
            + 0.25 * g(2.6, -2.4, 1.0, 0.7);
        let q = ((x / 2.0).powi(2) + ((y + 1.3) / 1.75).powi(2)).sqrt();
        let h = h - (if y > -2.4 { 0.26 * (-((q - 1.0) / 0.1).powi(2)).exp() } else { 0.0 });
        let h =
            h - 0.2 * (-((x.abs() - 1.35 - 0.12 * (y - 1.9).powi(2)) / 0.17).powi(2)).exp() * ((y - 0.3) / 0.4).clamp(0.0, 1.0);
        // belly: breast plates parted by slanting grooves, and the narrow jointed flap folded up over them
        let bot = (-z / 0.6).clamp(0.0, 1.0);
        let w = (0.42 * (y + 1.5)).clamp(0.0, 1.75);
        let flap = if y > -1.5 { ((w - x.abs()) / 0.16 + 0.5).clamp(0.0, 1.0) } else { 0.0 };
        let seg = (-((modulo((y + 0.9) / 0.86, 1.0) - 0.5) / 0.13).powi(2)).exp();
        let rays = (-((modulo((y - 0.42 * x.abs()) / 1.2 + 0.2, 1.0) - 0.5) / 0.1).powi(2)).exp();
        let b = flap * (0.42 - 0.2 * seg)
            + (if y > -2.0 { if x.abs() < 4.2 { (1.0 - flap) * (-0.24 * rays) } else { 0.0 } } else { 0.0 });
        let mid = (if y <= -1.3 { (-(x / 0.13).powi(2)).exp() } else { 0.0 }) * 0.2;
        d = d - relief * (top * h + bot * (b - mid));
    }
    d * 0.8
}

fn shell() -> impl Prim {
    let (nz, fine) = (Noise3::new(1.1, 31), Noise3::new(0.45, 32));
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = to_body(p);
        shell_d(x, y, z, 1.0) * BODY.s + 0.05 * nz.at(p) + 0.025 * fine.at(p)
    };
    let r = 7.2 * BODY.s;
    Func(fn_, BODY.c - V3::splat(r), BODY.c + V3::splat(r))
}

/// Point of the surface at (x, y) of the body frame, on the back (side 1) or the belly (-1), and its normal.
fn on_shell(f: &Field, x: f64, y: f64, side: f64) -> (Option<V3>, V3) {
    let o = BODY.p(v(x * 0.8, y * 0.8, 0.0));
    let d = (BODY.p(v(
        x,
        y,
        side * (if side > 0.0 { ST } else { SV }) * (1.0 - (x / SA).powi(2) - (y / SB).powi(2)).max(0.02).sqrt(),
    )) - o)
        .unit();
    let p = f.surface_point(o, d, 8.0);
    let n = BODY.r
        * v(
            x / SA.powi(2),
            y / SB.powi(2),
            side * (1.0 - (x / SA).powi(2) - (y / SB).powi(2)).max(0.02).sqrt() / (if side > 0.0 { ST } else { SV }),
        )
        .unit();
    (p, n)
}

fn body(cfg: &Cfg, f: &mut Field) {
    f.add(shell(), 0.0);
    // saw-toothed margin, the points swept forward
    for s in [-1.0, 1.0] {
        for (i, y) in linspace(-3.1, 1.6, cfg.choose(8, 6)).enumerate() {
            let w = (1.0 - 0.055 * y) * SA * (1.0 - (y / SB).powi(2)).sqrt();
            let o = v(s * w / SA.powi(2) * 3.0, y / SB.powi(2) - 0.075, 0.05).unit();
            let p = v(s * w, y, 0.05);
            let ln = [1.0, 0.95, 1.0, 1.05, 1.2, 1.0, 0.8, 0.6][i];
            f.add(
                limb(
                    &[BODY.p(p - o * 0.5), BODY.p(p + o * ln * 0.5), BODY.p(p + o * ln + v(0.0, -0.28, 0.12))],
                    &[0.62, 0.46, cfg.pick(0.32, 0.55)],
                    4,
                ),
                0.12,
            );
        }
    }
    for [x, ln] in [[-0.55, 0.75], [0.55, 0.75], [0.0, 1.05]] {
        // brow between the eyes
        f.add(
            limb(
                &[BODY.p(v(x, -3.7, 0.35)), BODY.p(v(x * 1.1, -4.2 - ln * 0.4, 0.4)), BODY.p(v(x * 1.25, -4.2 - ln, 0.55))],
                &[0.55, 0.42, cfg.pick(0.32, 0.55)],
                4,
            ),
            0.12,
        );
    }
}

fn face(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // mouth frame, outer mouthparts closed like shutters, palps folded over them
    f.sub(BODY.ell(v(0.0, -3.0, -1.55), v(1.95, 1.05, 0.7), M3::ID), 0.15);
    for s in [-1.0, 1.0] {
        f.add(BODY.cuboid(v(s * 0.72, -2.75, -1.42), v(0.6, 1.0, 0.42), 0.25, rot(-22.0, 0.0, s * 7.0)), 0.05);
        f.add(BODY.cuboid(v(s * 0.68, -3.72, -0.98), v(0.52, 0.42, 0.4), 0.25, rot(-40.0, 0.0, s * 12.0)), 0.05);
        f.add(
            limb(
                &[v(s * 1.45, -3.45, -1.0), v(s * 1.35, -3.9, -1.35), v(s * 0.85, -3.75, -1.75), v(s * 0.5, -3.1, -2.0)]
                    .into_iter()
                    .map(|q| BODY.p(q))
                    .collect::<Vec<_>>(),
                &[0.46, 0.4, 0.34, cfg.pick(0.32, 0.55)],
                5,
            ),
            0.05,
        );
        if !cfg.fdm {
            f.sub(limb(&[BODY.p(v(s * 0.95, -3.4, -1.75)), BODY.p(v(s * 0.8, -1.95, -2.05))], &[0.1, 0.1], 6), 0.06);
        }
        // eyes on stalks, rolled up to the heavens
        let up = v(s * 0.28, -0.12, 1.0).unit();
        let b = BODY.p(v(s * 1.75, -3.55, 0.3));
        f.sub(BODY.ell(v(s * 1.75, -4.05, 0.3), v(0.8, 0.5, 0.55), M3::ID), 0.15);
        let e = b + up * 3.0;
        f.add(limb(&[b, b + up * 0.9 + v(s * 0.18, 0.0, 0.0), e], &[0.72, 0.5, 0.56], 5), 0.12);
        f.add(Ring(b + up * 1.15 + v(s * 0.1, 0.0, 0.0), up.unit(), 0.48, cfg.pick(0.2, 0.3)), 0.05);
        f.add(Ellipsoid(e + up * 0.35, v(0.92, 0.92, 1.05), M3::ID), 0.05);
        let look = v(s * 0.15, -0.62, 0.78).unit();
        let c = e + up * 0.35;
        f.sub(Sphere(c + look * 1.27, 0.56), 0.05);
        // feelers
        f.add(
            limb(
                &[
                    BODY.p(v(s * 0.75, -3.95, -0.1)),
                    BODY.p(v(s * 0.95, -4.7, -0.75)),
                    BODY.p(v(s * 1.5, -5.7, -1.1)),
                    BODY.p(v(s * 1.75, -6.8, -0.8)),
                    BODY.p(v(s * 2.5, -7.6, -0.5)),
                ],
                &[0.42, cfg.pick(0.36, 0.55), cfg.pick(0.33, 0.55), cfg.pick(0.32, 0.55), cfg.pick(0.32, 0.55)],
                6,
            ),
            0.06,
        );
    }
    // froth
    let n = cfg.choose(46, 7);
    for i in 0..n {
        let q = i as f64 / n as f64;
        let r = if !cfg.fdm { rng.uniform(0.24, 0.5) } else { rng.uniform(0.6, 0.75) };
        let a = rng.uniform(-1.0, 1.0);
        let (x, y) = (-0.55 * q + a * (1.9 - 1.3 * q.powf(0.7)), -2.0 + 2.6 * q.powf(1.6) + 0.5 * a.abs() * (1.0 - q) * -1.0);
        let (p, nn) = on_shell(f, x, y, -1.0);
        if let Some(p) = p {
            f.add(Sphere(p + nn * r * 0.25, r), 0.03);
        }
    }
}

/// The tokko, driven into the shell beside the brow, and the cracks running out from it.
fn cracks(cfg: &Cfg, f: &mut Field, rng: &mut Rng) -> Vec<V3> {
    let (x0, y0) = (-1.9, -1.9);
    let (p, n) = on_shell(f, x0, y0, 1.0);
    let p = p.expect("the back of the shell");
    let mut seen = vec![p];
    for [a, ln] in [[20.0_f64, 4.0], [72.0, 5.6], [118.0, 5.2], [165.0, 3.4], [240.0, 1.9], [310.0, 2.2]] {
        let t = a.to_radians();
        let (mut q, mut pp) = ([x0, y0], Vec::new());
        for i in 0..8 {
            let (r, nn) = on_shell(f, q[0], q[1], 1.0);
            let Some(r) = r else { break };
            if (q[0] / SA).powi(2) + (q[1] / SB).powi(2) > 0.92 {
                break;
            }
            pp.push(r + nn * 0.02);
            let t2 = t + [1.0, -1.0][i % 2] * rng.uniform(0.3, 0.7);
            q = [q[0] + t2.cos() * ln / 7.0, q[1] + t2.sin() * ln / 7.0];
        }
        if pp.len() > 1 {
            let w = linspace(0.38, 0.16, pp.len()).collect::<Vec<_>>();
            seen.extend(&pp);
            for i in 0..pp.len() - 1 {
                f.sub(Cone(pp[i], pp[i + 1], w[i], w[i + 1]), 0.03);
            }
        }
    }
    f.sub(Sphere(p + n * 0.25, 0.95), 0.1);
    for i in 0..cfg.choose(5, 4) {
        // shards of shell stove up round the hole
        let a = 2.0 * PI * i as f64 / cfg.pick(5.0, 4.0) + 0.75;
        let (q, nn) = on_shell(f, x0 + 0.95 * a.cos(), y0 + 0.95 * a.sin(), 1.0);
        if let Some(q) = q {
            let o = (q - p).unit();
            f.add(
                Cuboid(
                    q + nn * 0.2,
                    v(0.62, 0.5, cfg.pick(0.32, 0.55)),
                    0.05,
                    M3([(o + nn * 0.9).unit(), (nn - o * 0.9).unit().cross((o + nn * 0.9).unit()), (nn - o * 0.9).unit()])
                        * rot(0.0, 0.0, 40.0 * i as f64),
                ),
                0.04,
            );
        }
    }
    let d = (n * 0.75 + v(-0.12, 0.0, 0.75)).unit();
    let tt =
        Local { c: p + d * 0.2, r: M3([v(0.0, 1.0, 0.0).cross(d).unit(), d.cross(v(0.0, 1.0, 0.0).cross(d).unit()), d]), s: 1.1 };
    f.add(tt.cone(v(0.0, 0.0, -0.9), v(0.0, 0.0, 0.9), cfg.pick(0.4, 0.55), 0.62), 0.04);
    f.add(tt.ell(v(0.0, 0.0, 0.95), v(0.8, 0.8, 0.34), M3::ID), 0.04);
    f.add(tt.cone(v(0.0, 0.0, 0.9), v(0.0, 0.0, 2.9), 0.48, 0.48), 0.04);
    f.add(tt.ell(v(0.0, 0.0, 1.9), v(0.72, 0.72, 0.5), M3::ID), 0.06);
    for z in [1.35, 2.45] {
        f.add(Ring(tt.p(v(0.0, 0.0, z)), d.unit(), 0.52, cfg.pick(0.17, 0.25)), 0.03);
    }
    f.add(tt.ell(v(0.0, 0.0, 2.85), v(0.8, 0.8, 0.34), M3::ID), 0.04);
    f.add(
        limb(&[tt.p(v(0.0, 0.0, 2.8)), tt.p(v(0.0, 0.0, 3.6)), tt.p(v(0.0, 0.0, 4.7))], &[0.52, 0.6, cfg.pick(0.32, 0.55)], 5),
        0.04,
    );
    seen
}

fn tubercles(cfg: &Cfg, f: &mut Field, rng: &mut Rng, cracks: &[V3]) {
    // tubercles over the back of the shell
    for _ in 0..cfg.choose(130, 0) {
        let (x, y) = (rng.uniform(-4.6, 4.6), rng.uniform(-3.7, 3.6));
        if (x / SA).powi(2) + (y / SB).powi(2) > 0.8 || ((x / 2.0).hypot((y + 1.3) / 1.75) - 1.0).abs() < 0.16 {
            continue;
        }
        let (p, n) = on_shell(f, x, y, 1.0);
        if let Some(p) = p.filter(|&p| cracks.iter().all(|&c| (c - p).len() > 0.75)) {
            let r = rng.uniform(0.18, 0.38);
            f.add(Sphere(p - n * r * 0.35, r), 0.07);
        }
    }
}

/// Limb joint from a to b: half depth prof along it, half thickness flat times that, `up` across the depth.
fn blade(a: V3, b: V3, prof: &[f64], flat: f64, up: V3, keel: f64) -> impl Prim {
    let d = (b - a).unit();
    let ll = (b - a).len();
    let vv = (up - d * up.dot(d)).unit();
    let s = d.cross(vv);
    let (tt, m) = (linspace(0.0, 1.0, prof.len()).collect::<Vec<_>>(), prof.iter().copied().fold(f64::MIN, f64::max) + 0.1);
    let prof = prof.to_vec();
    let fn_ = move |p: V3| {
        let q = p - a;
        let (t, y, x) = (d.dot(q), vv.dot(q), s.dot(q));
        let u = t.clamp(0.0, ll);
        let r = interp(u / ll, &tt, &prof);
        let k = (y * y + (x / flat).powi(2) + (t - u).powi(2)).sqrt() - r;
        (k + keel * (-((y - 0.25 * r) / 0.13).powi(2)).exp()) * (0.5 + 0.5 * flat)
    };

    Func(fn_, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))
}

/// Walking leg: long keeled merus up to a high knee, carpus, propodus, and a hooked dactyl standing on its point.
fn leg(cfg: &Cfg, f: &mut Field, root: V3, knee: V3, foot: V3, r0: f64) {
    let o = v(foot[0] - knee[0], foot[1] - knee[1], 0.0).unit();
    let carp = knee + o * 1.35 + v(0.0, 0.0, -0.75);
    let ank = carp + (foot - carp) * 0.52 + o * 0.35;
    let fl = cfg.pick(0.62, 0.8);
    let up = UP;
    let kl = cfg.pick(0.09, 0.0);
    f.add(blade(root, knee, &[r0 * 0.8, r0 * 1.12, r0 * 1.12, r0 * 1.0, r0 * 0.78], fl, up, kl), 0.12);
    f.add(Sphere(knee, r0 * 0.72), 0.08);
    f.add(blade(knee, carp, &[r0 * 0.66, r0 * 0.9, r0 * 0.85], cfg.pick(0.75, 0.88), up + o * 0.5, 0.0), 0.06);
    f.add(blade(carp, ank, &[r0 * 0.62, r0 * 0.86, r0 * 0.8, r0 * 0.62], fl, o, kl), 0.06);
    f.add(Sphere(ank, r0 * 0.62), 0.05);
    let m = ank * 0.45 + foot * 0.55 + o * 0.4;
    f.add(
        limb(
            &[ank, m, foot + v(0.0, 0.0, 0.15), foot + v(0.0, 0.0, -0.3)],
            &[r0 * 0.6, (r0 * 0.5).max(cfg.pick(0.45, 0.55)), cfg.pick(0.36, 0.55), cfg.pick(0.34, 0.55)],
            6,
        ),
        0.05,
    );
    let d = (knee - root).unit();
    let vv = (up - d * d[2]).unit();
    for t in [0.42, 0.66, 0.88] {
        // thorns along the upper edge
        let p = root + (knee - root) * t + vv * r0 * 0.85;
        f.add(Cone(p - vv * 0.2, p + vv * 0.42 + d * 0.5, 0.38, cfg.pick(0.32, 0.55)), 0.06);
    }
    let p = knee + o * 0.6 + v(0.0, 0.0, 0.35);
    f.add(Cone(p, p + o * 0.35 + v(0.0, 0.0, 0.75), 0.4, cfg.pick(0.32, 0.55)), 0.06);
}

/// Chela from the wrist along d, its movable finger on the side of u; frame: x across the hand, y = u, z = d.
fn claw(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, u: V3, ss: f64, opened: f64, rng: &mut Rng) -> Local {
    let d = d.unit();
    let u = (u - d * u.dot(d)).unit();
    let cc = Local { c: wr, r: M3([u.cross(d), u, d]), s: ss };
    f.add(cc.ell(v(0.0, 0.0, 0.25), v(1.0, 1.15, 0.85), M3::ID), 0.1);
    f.add(Ring(cc.p(v(0.0, 0.0, 0.55)), d.unit(), 1.0 * ss, cfg.pick(0.22, 0.3)), 0.08);
    f.add(cc.ell(v(0.0, -0.1, 2.45), v(1.42, 2.1, 2.15), M3::ID), 0.2);
    f.add(cc.ell(v(0.0, 0.75, 2.7), v(1.3, 1.45, 1.6), M3::ID), 0.4);
    let lo = [v(0.0, -0.95, 3.2), v(0.0, -1.6, 4.8), v(0.0, -1.75, 6.1), v(0.0, -1.35, 7.2), v(0.0, -0.7, 7.9)];
    let a = opened.to_radians();
    let turn = |q: V3| v(q[0], 1.0 + q[1] * a.cos() + q[2] * a.sin(), 3.9 - q[1] * a.sin() + q[2] * a.cos());
    let hi = [v(0.0, 0.0, 0.0), v(0.0, 0.65, 1.2), v(0.0, 0.8, 2.4), v(0.0, 0.4, 3.5), v(0.0, -0.35, 4.3)].map(turn);
    for (pp, r, s) in
        [(lo, [1.35, 1.12, 0.88, 0.6, cfg.pick(0.32, 0.55)], 1.0), (hi, [1.05, 1.0, 0.8, 0.55, cfg.pick(0.32, 0.55)], -1.0)]
    {
        f.add(
            limb(
                &pp.iter().copied().map(|q| cc.p(q)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x * ss).collect::<Vec<_>>(),
                8,
            ),
            if s > 0.0 { 0.25 } else { 0.08 },
        );
        let qq = spline(&pp, 10);
        let rr =
            linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &linspace(0.0, 1.0, 5).collect::<Vec<_>>(), &r)).collect::<Vec<_>>();
        let m = cfg.choose(8, 5);
        for i in 0..m {
            // crushing teeth, large and blunt behind, sharper toward the tip
            let t = 0.24 + 0.62 * i as f64 / (m as f64 - 1.0);
            let j = (t * (qq.len() as f64 - 1.0)) as usize;
            let tg = (qq[(j + 1).min(qq.len() - 1)] - qq[j - 1]).unit();
            let e = v(1.0, 0.0, 0.0).cross(tg).unit() * -s;
            let e = if e[1] * s > 0.0 { e } else { -e };
            let b = qq[j] + e * rr[j] * 0.8;
            let h = [0.62, 0.42][i % 2] * (1.1 - 0.5 * t);
            f.add(
                cc.cone(b, b + e * h + tg * 0.08, if !cfg.fdm { 0.42 * (1.15 - 0.5 * t) } else { 0.52 }, cfg.pick(0.32, 0.55)),
                0.04,
            );
        }
        if !cfg.fdm {
            // lengthwise grooves on both faces of the finger
            for q in [-1.0, 1.0] {
                for e in [-0.32, 0.3] {
                    let gg = (9..qq.len() - 6)
                        .step_by(4)
                        .map(|j| cc.p(qq[j] + v(q * rr[j] * 0.95, e * rr[j], 0.0)))
                        .collect::<Vec<_>>();
                    f.sub(limb(&gg, &[vec![0.07], vec![0.13; gg.len() - 2], vec![0.06]].concat(), 3), 0.08);
                }
            }
        }
    }
    for q in [-1.0, 1.0] {
        // hinge
        f.add(cc.sphere(v(q * 0.72, 1.0, 3.9), 0.62), 0.05);
    }
    for i in 0..cfg.choose(5, 3) {
        // crest of spines on the upper edge
        let t = (-52.0 + 82.0 * i as f64 / (cfg.pick(5.0, 3.0) - 1.0)).to_radians();
        let p = v(0.0, 0.25 + 1.95 * t.cos(), 2.35 + 1.95 * t.sin());
        let o = v(0.0, t.cos(), t.sin());
        f.add(cc.cone(p - o * 0.3, p + o * 0.72 + v(0.0, 0.0, 0.15), 0.46, cfg.pick(0.32, 0.55)), 0.08);
    }
    for i in 0..cfg.choose(70, 0) {
        // tubercles over the palm, thick on its outer edge
        let (z, t) = (-0.7 + 1.45 * (i as f64 + 0.5) / 70.0, i as f64 * 2.39996 + rng.uniform(-0.3, 0.3));
        let q = (1.0 - z * z).sqrt();
        let o = v(1.42 * q * t.cos(), 2.1 * q * t.sin(), 2.15 * z);
        let p = f.surface_point(cc.p(v(0.0, -0.1, 2.45) + o * 0.4), cc.r * o.unit(), 4.0);
        let r = rng.uniform(0.17, 0.33);
        if let Some(p) = p {
            f.add(Sphere(p - cc.r * o.unit() * r * 0.35, r), 0.06);
        }
    }
    cc
}

fn arm(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, wr: V3, ss: f64, rng: &mut Rng) {
    f.add(blade(sh, el, &[0.95 * ss, 1.25 * ss, 1.42 * ss, 1.2 * ss], 0.72, UP, cfg.pick(0.1, 0.0)), 0.2);
    let c = el * 0.45 + wr * 0.55;
    f.add(Ellipsoid(c, v(1.35, 1.35, 1.35) * ss, M3::ID), 0.1);
    f.add(limb(&[el, c, wr], &[0.95 * ss, 1.2 * ss, 0.9 * ss], 4), 0.08);
    let d = (el - sh).unit();
    for i in 0..cfg.choose(44, 0) {
        // tubercles
        let (a, t) = (i as f64 * 2.39996, 0.25 + 0.75 * i as f64 / 44.0);
        let o = (v(0.0, a.cos(), a.sin()) + d * 0.2).unit();
        let q = if i % 2 == 1 { sh + (el - sh) * t } else { c };
        let vv = if i % 2 == 1 { o } else { v(a.cos() * 1.2, a.sin(), 1.2 - 2.0 * t).unit() };
        if let Some(p) = f.surface_point(q, vv, 2.2 * ss) {
            f.add(Sphere(p - vv * 0.08, rng.uniform(0.18, 0.3)), 0.06);
        }
    }
    for t in [0.45, 0.75] {
        let p = sh + (el - sh) * t + v(0.0, 0.0, 1.05 * ss);
        f.add(Cone(p - v(0.0, 0.0, 0.3), p + d * 0.4 + v(0.0, 0.0, 0.75), 0.45, cfg.pick(0.32, 0.55)), 0.08);
    }
    let o = (c - sh * 0.5 - wr * 0.5).unit();
    for q in [v(0.0, 0.0, 0.0), v(0.0, 0.75, 0.3), v(0.0, -0.75, 0.25)] {
        let vv = (o + q).unit();
        f.add(Cone(c + vv * 1.1 * ss, c + vv * (1.3 * ss + 0.75), 0.48, cfg.pick(0.32, 0.55)), 0.08);
    }
}

/// Relief of patchwork: strips of width w across s, each cut into panels of length h, seams sunk, some panels proud.
fn patches(seam: f64, s: f64, t: f64, w: f64, h: f64) -> f64 {
    let col = (s / w).floor();
    let tt = t + h * 0.45 * modulo(col, 2.0);
    let tt = tt + 0.24 * h * (PI * tt / h).sin(); // long and short by turns
    let row = (tt / h).floor();
    let e = (w / 2.0 - (s - (col + 0.5) * w).abs()).min(h / 2.0 - (tt - (row + 0.5) * h).abs());
    0.13 * (-(e / seam).powi(2)).exp() - (if modulo(2.0 * col + row, 3.0) == 0.0 { 0.05 } else { 0.0 })
}

/// Patchwork stole over the left shoulder and slantwise round the body, its torn end hanging behind.
fn kesa(cfg: &Cfg, f: &mut Field) {
    let (ca, sa) = (SLANT.cos(), SLANT.sin());
    let nz = Noise3::new(1.3, 77);
    let (th, depth, seam) = (cfg.pick(0.66, 0.9), cfg.pick(0.2, 0.14), cfg.pick(0.1, 0.14));
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = to_body(p);
        let d = shell_d(x, y, z, 0.35) * BODY.s;
        let a = x * ca + y * sa + 0.2 * nz.at(p); // across the stole
        let t = -x * sa + y * ca + 0.35 * z; // along it
        let back = (z + 0.5).clamp(0.0, 1.0);
        let (lo, hi) = (0.35 - 0.35 * back, 2.9 + 1.2 * back);
        let edge = (a - 0.5 * (lo + hi)).abs() - 0.5 * (hi - lo);
        let pleat = 1.0 - 2.0 * ((2.6 * a + 0.5 * (0.9 * t).sin()).sin().powi(2) + 0.06).sqrt();
        let folds = depth * pleat * (1.0 - back) + 0.16 * back * (1.5 * t + 1.3 * (0.9 * a).sin()).sin();
        let hem = -0.1 * (-((edge + 0.28) / 0.16).powi(2)).exp();
        let seams = patches(seam, a + 9.0, t + 20.0, 1.32, 2.9) * (-(edge + 0.45) / 0.15).clamp(0.0, 1.0) * back;
        smax(d - th + folds + hem + seams, edge * 0.8, 0.15)
    };
    let r = 7.6 * BODY.s;
    f.add(Func(fn_, BODY.c - V3::splat(r), BODY.c + V3::splat(r)), 0.08);
    // the free end, falling from the lower rim of the shell behind the legs and blown aside
    let hang = |u: f64, vv: f64| {
        let x = 0.1 + 4.1 * u;
        let y = SB * (1.0 - (x / SA).powi(2)).clamp(0.0, 1.0).sqrt() * 0.86;
        let p = BODY.p(v(x, y, 0.95));
        let ln = 5.6 + 0.7 * (7.0 * u + 1.0).sin() + cfg.pick(0.4, 0.2) * (19.0 * u).sin();
        let fold = (9.0 * u + 0.8 * vv + 0.6).sin();
        let out = 0.4 + 1.9 * vv.powf(1.3) + 0.36 * fold * vv.powf(0.6);
        p + v(0.9 * vv.powf(1.5) + 0.8 * (u - 0.4) * vv, out, 0.25 * (5.0 * vv + 4.0 * u).sin() * vv - ln * vv)
    };
    let relief = |u: f64, vv: f64| patches(seam, 4.7 * u, 5.8 * vv, 1.57, 2.9);
    f.add(Cloth::torn(hang, cfg.pick(0.43, 0.66), (7.5, 7.5), |u, w| -relief(u, w), |_, _| true), 0.25);
    // cord and ring on the breast
    let (p, n) = on_shell(f, 2.0, -0.55, -1.0);
    if let Some(p) = p {
        f.add(Ring(p + n * 0.15, n.unit(), 0.78, cfg.pick(0.32, 0.55)), 0.04);
        for q in [[-0.35, 1.0], [0.5, 0.95]] {
            let (e, ne) = on_shell(f, 2.0 + q[0], -0.55 + q[1] * 1.5, -1.0);
            if let Some(e) = e {
                f.add(
                    limb(
                        &[p + n * 0.3 + (e - p) * 0.3, p * 0.4 + e * 0.6 + n * 0.35, e + ne * 0.12],
                        &vec![cfg.pick(0.32, 0.55); 3],
                        4,
                    ),
                    0.05,
                );
            }
        }
    }
}

/// Upper half of the priest's shakujo in the claw: splintered below, with its loop and rings above.
fn staff_top(cfg: &Cfg, f: &mut Field, c: V3, d: V3) {
    let d = d.unit();
    let r = cfg.r_haft(0.47);
    let b = c + d * 3.4;
    f.add(Cone(c - d * 2.1, b, r, r), 0.03);
    let x = v(0.3, -1.0, 0.0).cross(d).unit();
    let y = d.cross(x);
    for (q, w, ln) in
        [(0.0, 0.0, 1.5), (0.27, 0.1, 0.9), (-0.25, 0.15, 1.15), (0.02, -0.28, 0.6)].into_iter().take(cfg.choose(4, 3))
    {
        // splinters
        let s = c - d * 2.0 + x * q + y * w;
        f.add(Cone(s, s - d * ln + (x * q + y * w) * 0.5, 0.34, cfg.pick(0.32, 0.55)), 0.03);
    }
    for q in [0.0, 0.7] {
        f.add(Cone(b - d * (0.5 + q), b - d * (0.2 + q), r + 0.19, r + 0.19), 0.05);
    }
    let pp =
        [[0.0, 0.0], [0.95, 0.4], [1.35, 1.35], [0.95, 2.35], [0.0, 3.1], [-0.95, 2.35], [-1.35, 1.35], [-0.95, 0.4], [0.0, 0.0]]
            .into_iter()
            .map(|[u, vv]| b + x * u + d * vv)
            .collect::<Vec<_>>();
    f.add(limb(&pp, &vec![cfg.pick(0.37, 0.6); 9], 6), 0.05);
    f.add(limb(&[b, b + d * 0.8, b + d * 1.7], &[0.5, 0.42, cfg.pick(0.32, 0.55)], 4), 0.05);
    f.add(limb(&[b + d * 2.9, b + d * 3.5, b + d * 4.1], &[0.42, 0.52, cfg.pick(0.32, 0.55)], 4), 0.05);
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(2, 1) {
            let cc = b + x * s * (1.75 - 0.05 * i as f64) + d * (0.55 + 0.95 * i as f64);
            f.add(
                Ring(
                    cc - d * 0.2,
                    (d * 0.35 + y * (0.9 - 0.4 * i as f64) + x * s * 0.3).unit(),
                    cfg.pick(0.66, 0.85),
                    cfg.pick(0.33, 0.56),
                ),
                0.02,
            );
        }
    }
}

/// Height of the ground and of the boards over it at (x, y); boards run along x after a turn.
fn deck(cfg: &Cfg, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let mut rng = Rng::new(seed);
    let (n1, n2, n3) = (Noise2::new(1.6, seed), Noise2::new(0.5, seed + 1), Noise2::new(0.33, seed + 2));
    let t = 14.0_f64.to_radians();
    let ww = 2.35;
    let lift = rng.uniforms(-0.12, 0.12, 20);
    let tilt = rng.uniforms(-0.018, 0.018, 20);
    let joint = rng.uniforms(-6.0, 6.0, 20);
    // ends of the broken boards: the boards are gone between lo and hi
    let gap = [(-20.0, 20.0), (-20.0, 20.0), (-5.6, 3.2), (-3.2, 1.2)];
    let (g3, g1, rag) = (cfg.pick(0.075, 0.0), cfg.pick(0.05, 0.03), cfg.pick(1.0, 0.5));
    move |xx: f64, yy: f64| {
        let (a, b) = (xx * t.cos() + yy * t.sin(), -xx * t.sin() + yy * t.cos());
        let mut g = 0.2 + 0.22 * n1.at(xx, yy) + 0.07 * n2.at(xx, yy);
        let k = ((b + 11.75) / ww).floor().clamp(0.0, 19.0);
        let i = k as usize;
        let e = ww / 2.0 - (b + 11.75 - (k + 0.5) * ww).abs();
        let grain = g3 * n3.at(a * 0.13 + 7.0 * k, b * 1.5) + g1 * n1.at(a * 0.5 + 5.0 * k, b * 3.0);
        let z = DECK + lift[i] + tilt[i] * a + grain;
        let e = e.min((a - joint[i]).abs());
        let mut z = z - 0.5 * (1.0 - (e - 0.05) / 0.27).clamp(0.0, 1.0);
        for s in [-1.0, 1.0] {
            // nail heads by the joints
            for q in [-0.6, 0.6] {
                let r = ((a - joint[i] - s * 0.5).powi(2) + (b + 11.75 - (k + 0.5) * ww - q).powi(2)).sqrt();
                z = z + 0.1 * ((0.3 - r) / 0.08).clamp(0.0, 1.0);
            }
        }
        let mut gone = -9.0_f64;
        for (n, (lo, hi)) in gap.into_iter().enumerate() {
            let i = n as f64;
            let jag = rag * n2.at(b * 0.6, i * 3.0);
            let row = (b + 11.75 - i * ww + (if n > 0 { 0.3 } else { 9.0 }))
                .min((i + 1.0) * ww - b - 11.75 + (if n < 3 { 0.3 } else { 0.0 }));
            gone = gone.max(row.min((a - lo - jag).min(hi + 1.3 * jag - a)));
        }
        for q in [-6.4, -0.4, 5.6] {
            // joists under the gone boards
            g = g + ((0.95 - (a - q).abs()) / 0.3).clamp(0.0, 1.0) * (0.85 + grain - g);
        }
        z + (gone / 0.3).clamp(0.0, 1.0) * (g - z)
    }
}

fn veranda(h: impl Fn(f64, f64) -> f64 + Send + Sync, rr: f64) -> impl Prim {
    let fn_ = move |p: V3| {
        let q = ((rr - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.5).clamp(0.0, 1.0);
        (p[2] - 0.03 - h(p[0], p[1]) * q) * 0.45
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 2.2))
}

fn skull(cfg: &Cfg, f: &mut Field, c: V3, yaw: f64, ss: f64) {
    let kk = Local { c: c, r: rot(-12.0, 10.0, yaw), s: ss };
    f.add(kk.ell(v(0.0, 0.35, 0.35), v(1.3, 1.6, 1.3), M3::ID), 0.03);
    f.add(kk.ell(v(0.0, -0.85, -0.45), v(0.95, 0.7, 0.85), M3::ID), 0.25);
    f.add(kk.cuboid(v(0.0, -1.1, -1.05), v(0.68, 0.45, 0.42), 0.2, M3::ID), 0.12);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[kk.p(v(s * 0.5, -1.25, -0.35)), kk.p(v(s * 1.05, -0.95, -0.45)), kk.p(v(s * 1.25, -0.1, -0.35))],
                &[0.33, 0.33, 0.3],
                4,
            ),
            0.12,
        );
        f.sub(kk.ell(v(s * 0.52, -1.3, 0.12), v(0.4, 0.5, 0.38), M3::ID), 0.08);
    }
    f.sub(kk.ell(v(0.0, -1.6, -0.42), v(0.2, 0.4, 0.3), M3::ID), 0.06);
    for i in 0..cfg.choose(5, 3) {
        let x = (i as f64 - cfg.pick(2.0, 1.0)) * cfg.pick(0.32, 0.55);
        f.sub(kk.cone(v(x + 0.13, -1.62, -1.0), v(x + 0.13, -1.55, -1.6), 0.1, 0.1), 0.06);
    }
}

fn props(cfg: &Cfg, g: &mut Field, hh: impl Fn(f64, f64) -> f64) {
    // an earlier guest
    skull(cfg, g, v(-3.6, -8.6, hh(-3.6, -8.6) + 1.2), 24.0, 1.12);
    let bb = spline(
        &[(-5.6, -7.6), (-6.7, -7.0), (-7.6, -5.4), (-6.3, -4.6), (-4.6, -5.0), (-3.2, -5.6)].map(|(x, y)| v(x, y, 0.0)),
        30,
    );
    let mut q: Vec<V3> = Vec::new();
    for p in bb.iter().copied() {
        if q.last().is_none_or(|&last| (p - last).len() > cfg.pick(0.74, 1.1)) {
            q.push(p);
        }
    }
    for (i, p) in q.iter().copied().enumerate() {
        let r = if i % 6 > 0 { cfg.pick(0.46, 0.66) } else { cfg.pick(0.6, 0.8) };
        g.add(Sphere(v(p[0], p[1], hh(p[0], p[1]) + r * 0.6), r), 0.04);
    }
    // butt of the staff
    let (a, b) = (v(0.2, -10.2, hh(0.2, -10.2) + 0.45), v(5.6, -8.6, hh(5.6, -8.6) + 0.5));
    let d = (b - a).unit();
    g.add(Cone(a, b, cfg.r_haft(0.47), cfg.r_haft(0.47)), 0.05);
    g.add(Cone(a, a + d * 0.9, 0.66, 0.6), 0.04);
    for (i, (y, z, ln)) in [(0.0, 0.1, 1.2), (0.25, 0.0, 0.7), (-0.25, 0.1, 0.9)].into_iter().enumerate() {
        let s = b - d * 0.1 + v(-d[1], d[0], 0.0) * y + v(0.0, 0.0, z);
        g.add(Cone(s, s + d * ln + v(0.0, 0.0, 0.12 * i as f64), 0.34, cfg.pick(0.32, 0.55)), 0.03);
    }
    // fallen candle stand
    let e = v(-0.96, 0.02, 0.0).unit();
    let base = v(6.9, -3.0, hh(6.9, -3.0) + 0.72);
    let half = cfg.pick(0.32, 0.55);
    let foot = move |p: V3| {
        let q = p - base;
        let along = q[0] * e[0] + q[1] * e[1];
        smax((q.dot(q) - along * along).max(0.0).sqrt() - 1.0, along.abs() - half, 0.1)
    };
    g.add(Func(foot, base - V3::splat(1.2), base + V3::splat(1.2)), 0.04);
    g.add(
        limb(
            &[base, base + e * 1.6 + v(0.0, 0.0, -0.1), base + e * 3.4 + v(0.0, 0.0, -0.2)],
            &[0.5, cfg.pick(0.4, 0.55), 0.42],
            5,
        ),
        0.05,
    );
    g.add(Sphere(base + e * 1.6 + v(0.0, 0.0, -0.1), 0.6), 0.05);
    let c = base + e * 3.5 + v(0.0, 0.0, -0.1);
    g.add(Cone(c, c + e * 0.3, 0.8, 0.8), 0.04);
    g.add(Cone(c + e * 0.3, c + e * 2.0, 0.48, 0.44), 0.04);
    // broken shoji leaning over the rubble at the back
    let ff = Local { c: v(-5.5, 6.5, DECK + 0.95), r: rot(13.0, 7.0, 38.0), s: 1.0 };
    g.add(ff.cuboid(v(0.0, 0.0, -0.05), v(2.7, 2.1, cfg.pick(0.32, 0.55)), 0.05, M3::ID), 0.0);
    let w = cfg.pick(0.33, 0.55);
    for s in [-1.0, 1.0] {
        g.add(ff.cuboid(v(s * 2.5, 0.0, 0.1), v(0.42, 2.5, 0.5), 0.08, M3::ID), 0.02);
        g.add(ff.cuboid(v(0.0, s * 2.1, 0.1), v(2.9, 0.42, 0.5), 0.08, M3::ID), 0.02);
    }
    for &x in cfg.choose(&[-1.25, 0.0, 1.25][..], &[-0.8, 0.8]) {
        g.add(ff.cuboid(v(x, 0.0, 0.2), v(w * 0.75, 2.1, 0.34), 0.05, M3::ID), 0.02);
    }
    for &y in cfg.choose(&[-0.7, 0.7][..], &[0.0]) {
        g.add(ff.cuboid(v(0.0, y, 0.2), v(2.6, w * 0.75, 0.34), 0.05, M3::ID), 0.02);
    }
    for [x, y, a, ln] in [[-0.2, 1.3, 6.0, 3.6], [0.4, -0.2, -14.0, 3.2], [0.0, 0.5, 80.0, 2.6]] {
        // fallen rafters that carry it
        let c = ff.p(v(x, y, 0.0));
        let c = v(c[0], c[1], DECK + 0.2);
        g.add(Cuboid(c, v(ln, 0.72, 0.75), 0.12, rot(0.0, 0.0, 38.0 + a)), 0.04);
    }
    g.sub(ff.ell(v(0.65, 1.3, 0.15), v(0.52, 0.5, 0.55), M3::ID), 0.03);
    g.sub(ff.ell(v(-0.6, -0.05, 0.2), v(0.45, 0.55, 0.5), M3::ID), 0.03);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7777;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 28.5), cfg.vox(VOX));
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 6.0), f.h);
    let h = deck(cfg, seed);
    g.add(veranda(&h, r_top), 0.0);
    props(cfg, &mut g, &h);
    // the crab
    body(cfg, &mut f);
    for side in LEGS {
        for (i, (root, knee, [x, y])) in side.into_iter().enumerate() {
            let p = g.surface_point(v(x, y, -0.4), UP, 6.0);
            leg(cfg, &mut f, BODY.p(root), knee, v(x, y, p.map_or(DECK, |p| p[2])), 1.02 - 0.06 * i as f64);
        }
    }
    let seen = cracks(cfg, &mut f, &mut rng);
    tubercles(cfg, &mut f, &mut rng, &seen);
    kesa(cfg, &mut f);
    face(cfg, &mut f, &mut rng);
    // crusher, thrown up and open
    let wr = v(7.9, -2.4, 16.8);
    arm(cfg, &mut f, BODY.p(v(3.9, -2.3, -0.7)), v(8.8, -0.4, 14.6), wr, 1.05, &mut rng);
    claw(cfg, &mut f, wr, v(-0.05, -0.12, 1.0), v(-0.92, -0.35, 0.0), 1.08, 34.0, &mut rng);
    // cutter, closed on the staff
    let wr = v(-8.9, -2.3, 14.4);
    arm(cfg, &mut f, BODY.p(v(-3.9, -2.3, -0.7)), v(-9.2, 0.4, 13.8), wr, 1.0, &mut rng);
    let cc = claw(cfg, &mut f, wr, v(0.36, -0.92, 0.18), v(-1.0, -0.3, 0.0), 0.94, 3.0, &mut rng);
    staff_top(
        cfg,
        &mut f,
        cc.p(v(0.0, -0.25, 5.7)),
        cc.r.0[0] * (if cc.r.0[0][2] > 0.0 { 1.0 } else { -1.0 }) + v(-0.12, 0.0, 0.0),
    );
    merge(&mut f, &g, 0.06);
    // trim to the base
    f.floor(-0.55);
    f.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.12 + (rr - r_top) * ((p[2] - 0.4) / 2.0).clamp(0.0, 1.0)), 0.12));
    f.fill_voids();
    let m = bevel_base(25.0, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh));
    let head_top = m.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(largest(m).simplify(cfg.vox(0.006)), &[("head_top", head_top)])
}
