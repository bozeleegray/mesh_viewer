//! Barbegazi (#2741), Small, 25 mm base: the "frozen beard" of the French and Swiss Alps, a white-furred mountain spirit with a beard of
//! icicles and enormous feet, on which it skis. It comes out with the first heavy snow and brings lost sheep home.
//! This one skis downhill with its arms flung wide and a lost lamb on its shoulders. The lamb wears its hat and holds on by its eyebrows.
//! Beside them a human skier has passed a fir on both sides at once and stands head first in the snow; a marmot holds up a board: 10.
//! The slope falls toward the viewer (-y). The fir and the skier are at x > 0, the marmot at x < 0.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::dragon_peaks::{fir, icicle};
use crate::kits::legends::{eye, fur, hide};
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::sculpt::finish;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 2741;
/// The slope: height of the snow at y = 0, and its angle.
const SNOW: f64 = 4.6;
const TILT: f64 = 20.0;
const HEAD: V3 = v(0.0, -2.6, 17.3);
const FORWARD: V3 = v(0.0, -1.0, -0.06);
/// Left shoulder, hand, hip and ankle; the right ones are mirrored.
const SHOULDER: V3 = v(2.9, -0.8, 15.0);
const HAND: V3 = v(8.5, -2.2, 15.8);
const HIP: V3 = v(1.6, 0.5, 9.9);
const ANKLE: V3 = v(3.0, -0.3, 6.2);
const ARM: [f64; 2] = [3.3, 3.2];
const LEG: [f64; 2] = [3.0, 2.6];
const LAMB_HEAD: V3 = v(0.0, -2.1, 24.2);
const FIR: V3 = v(6.4, 5.6, 0.0);
const SKIER: V3 = v(7.7, 0.5, 0.0);
const MARMOT: V3 = v(-7.6, -3.6, 0.0);
/// Middle of the marmot's board.
const BOARD: V3 = v(-7.7, -4.3, 9.1);
/// Highest point: the pompom of the hat.
const TOP: f64 = 28.7;

/// Height of the even slope over the top of the base.
fn slope(y: f64) -> f64 {
    SNOW + y * TILT.to_radians().tan()
}

/// The place q on the slope, its z counted from the snow.
fn on_snow(q: V3) -> V3 {
    q + UP * slope(q[1])
}

/// Frame on the slope: y up the hill, z out of the snow.
fn hill(at: &Local) -> Local {
    Local::new(at.p(0.0, 0.0, SNOW), rot(TILT, 0.0, 0.0), 1.0)
}

fn head_frame(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0)
}

fn lamb_frame(at: &Local) -> Local {
    Local::new(at.at(LAMB_HEAD), facing(v(0.12, -1.0, -0.12), UP), 1.0)
}

fn board_frame(at: &Local) -> Local {
    Local::new(at.at(BOARD), rot(-8.0, 6.0, 10.0), 1.0)
}

fn mirror(q: V3, s: f64) -> V3 {
    v(q[0] * s, q[1], q[2])
}

/// The snow of the slope, cut off steeply at the back, with rock in the cut.
fn snow(o: &mut Vec<Op>, at: &Local) {
    let (_, h, r_top) = base_dims(DIAM);
    let (drift, ripple) = (Noise3::new(4.5, SEED), Noise3::new(1.5, SEED + 1));
    let r = r_top - 0.25;
    let f = move |p: V3| {
        let z = slope(p[1]) + 0.22 * drift.at(v(p[0], 1.6 * p[1], 0.0)) + 0.07 * ripple.at(v(0.5 * p[0], 1.7 * p[1], 4.0));
        smax(0.85 * (p[2] - h - z), p[0].hypot(p[1]) - r, 0.9)
    };
    o.push(add(Func(f, v(-r, -r, h - 0.6), v(r, r, h + slope(r) + 0.6)), 0.0));
    for (i, (x, y, z, e)) in [(-4.6, 9.0, 3.0, [2.6, 2.0, 2.6]), (1.2, 9.9, 1.6, [2.4, 1.6, 2.0]), (-9.3, 4.6, 1.8, [1.8, 2.4, 2.4])].into_iter().enumerate() {
        o.push(add(crate::kits::sculpt::Boulder::new(at.p(x, y, z), V3(e), rot(0.0, 0.0, 40.0 * i as f64), SEED + 20 + i as u64, 12, 0.3), 0.1));
    }
}

/// Tracks: two broad ones of the feet, and two thin ones, which part before the fir.
fn tracks(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let g = hill(at);
    for s in [-1.0, 1.0] {
        o.push(sub(g.cone([2.8 * s, 1.5, 1.05], [2.5 * s, 14.0, 1.05], 1.45, 1.35), 0.12));
    }
    let r = cfg.pick(0.32, 0.42);
    for line in [[[5.4, 11.0], [4.7, 7.6], [4.9, 4.4], [6.6, 1.6]], [[6.4, 11.0], [8.0, 8.0], [8.9, 4.6], [8.3, 1.6]]] {
        o.push(sub(g.vine(&line.map(|[x, y]| [x, y, 0.12]), &[r]), 0.06));
    }
}

/// The great feet, flat on the snow with their toes curled up, and the snow they throw to the side.
fn feet(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let g = hill(at);
    for s in [-1.0, 1.0] {
        o.push(add(g.ell([2.9 * s, -0.2, 0.7], [1.55, 1.9, 1.5]), 0.3));
        o.push(add(g.ell([3.1 * s, -3.4, 0.55], [1.7, 4.4, 1.2]), 0.6));
        o.push(add(g.ell([3.35 * s, -6.7, 0.5], [2.2, 2.3, 0.95]), 0.6));
        // the big toe inside
        for (x, y, r) in [(1.85, -8.6, 0.88), (3.0, -8.8, 0.66), (3.95, -8.5, 0.6), (4.75, -8.0, 0.56), (5.4, -7.3, 0.54)] {
            let line = [[x * s, y + 1.5, 0.55], [x * s, y, 0.65], [x * s, y - 0.75, 1.75]];
            o.push(add(g.vine(&line, &[r, r, 0.95 * r]), 0.12));
            let nail = [x * s, y - 0.75 - 0.75 * r, 1.75 + 0.35 * r];
            o.push(add(g.ell(nail, [0.62 * r, cfg.pick(0.3, 0.42), 0.55 * r]), 0.05));
        }
        for (a, b, c) in [([4.9, -7.0], [6.2, -6.6, 1.3], [6.9, -5.9, 2.4]), ([4.7, -5.4], [6.2, -5.0, 1.4], [6.8, -4.0, 2.6])] {
            let line = [[a[0] * s, a[1], 0.1], [b[0] * s, b[1], b[2]], [c[0] * s, c[1], c[2]]];
            o.push(add(g.vine(&line, &[0.95, 0.75, cfg.pick(0.4, 0.52)]), 0.3));
            o.push(add(g.sphere([(b[0] + 0.3) * s, b[1] - 0.4, b[2] - 0.5], 0.7), 0.2));
        }
        o.push(add(g.ell([5.2 * s, -6.0, 0.0], [1.0, 2.2, 0.6]), 0.4));
    }
}

/// Trunk, arms and legs, which the fur covers, and the lines along which it grows.
fn body(at: &Local) -> (Vec<Op>, Vec<(V3, V3)>) {
    let mut o = vec![
        add(at.ell([0.0, 0.5, 10.2], [3.0, 2.6, 2.2]), 0.4),
        add(at.ell([0.0, -0.4, 11.7], [3.5, 3.1, 3.2]), 0.8),
        add(at.ell([0.0, -0.8, 14.4], [3.1, 2.5, 2.4]), 0.8),
        add(at.cone([0.0, -1.0, 15.2], [0.0, -2.1, 16.8], 2.0, 1.8), 0.5),
    ];
    let mut lines = vec![(at.p(0.0, 0.3, 8.6), at.p(0.0, -0.8, 16.0))];
    for s in [-1.0, 1.0] {
        let sh = at.at(mirror(SHOULDER, s));
        let (e, w) = two_bone(sh, at.at(mirror(HAND, s)), ARM[0], ARM[1], v(0.2 * s, 0.3, -1.0));
        o.push(add(Cone(sh, e, 1.35, 1.1), 0.5));
        o.push(add(Cone(e, w, 1.1, 0.85), 0.3));
        let hip = at.at(mirror(HIP, s));
        let (k, a) = two_bone(hip, at.at(mirror(ANKLE, s)), LEG[0], LEG[1], v(0.6 * s, -1.0, 0.0));
        o.push(add(Cone(hip, k, 1.75, 1.35), 0.6));
        o.push(add(Cone(k, a, 1.3, 1.1), 0.3));
        lines.extend([(sh, e), (e, w), (hip, k), (k, a)]);
    }
    (o, lines)
}

/// Hands with the fingers spread, thumbs up, and icicles under the forearms.
fn hands(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let r = cfg.pick(0.46, 0.56);
    for s in [-1.0, 1.0] {
        let sh = at.at(mirror(SHOULDER, s));
        let (e, c) = two_bone(sh, at.at(mirror(HAND, s)), ARM[0], ARM[1], v(0.2 * s, 0.3, -1.0));
        let d = v(s, -0.35, 0.25).unit();
        let up = UP.perp(d).unit();
        let front = v(0.0, -1.0, 0.0).perp(d).perp(up).unit();
        o.push(add(Ellipsoid(c + d * 0.3, v(1.1, 0.65, 1.05), M3([up, front, d])), 0.2));
        for (deg, len) in [(-48.0_f64, 1.75), (-14.0, 2.05), (18.0, 2.0), (74.0, 1.65)] {
            let (sn, cs) = deg.to_radians().sin_cos();
            let q = d * cs + up * sn;
            let root = c + d * 0.3;
            o.push(add(crate::kits::sculpt::vine(&[root + q * 0.3, root + q * (0.6 * len) + front * 0.1, root + q * len], &[1.1 * r, r, 0.92 * r]), 0.1));
        }
        // shorter over the ski on the left
        for (t, len) in if s > 0.0 { [(0.3, 1.5), (0.62, 1.0)] } else { [(0.3, 1.7), (0.62, 2.3)] } {
            o.extend(icicle(cfg, e.lerp(c, t) - UP * 0.75, len, 0.42));
        }
    }
}

/// The happy face, ears and hair.
fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = head_frame(at);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.6, 2.4, 2.5]), 0.5));
    o.push(add(l.ell([0.0, -1.3, -1.35], [1.75, 1.3, 1.15]), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.5 * s, -1.75, -0.05], [0.85, 0.7, 0.65]), 0.3));
        // ears, laid back by the wind
        o.push(add(l.vine(&[[2.2 * s, 0.0, 0.1], [3.4 * s, 0.5, 0.6], [4.5 * s, 1.4, 1.3]], &[0.7, 1.0, cfg.pick(0.35, 0.5)]), 0.2));
        o.push(sub(l.vine(&[[2.9 * s, -0.55, 0.4], [3.5 * s, -0.25, 0.7], [4.0 * s, 0.25, 1.0]], &[0.25, 0.42, 0.2]), 0.1));
    }
    // open mouth with the upper teeth
    o.push(sub(l.ell([0.0, -2.75, -1.25], [1.15, 0.95, 0.62]), 0.08));
    o.push(add(l.cuboid([0.0, -2.2, -0.95], [0.8, 0.42, 0.24], 0.08), 0.04));
    o.push(sub(l.cone([0.0, -2.7, -1.2], [0.0, -2.7, -0.7], cfg.pick(0.08, 0.13), cfg.pick(0.08, 0.13)), 0.02));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [1.0 * s, -1.95, 1.0], 0.76, [0.0, -1.0, -0.05], [0.42, 0.46]));
        // moustache, blown to the side, with ice in it
        let m = [[0.05 * s, -2.7, -0.4], [1.5 * s, -2.55, -0.55], [3.0 * s, -1.7, 0.0], [4.2 * s, -0.7, 0.75]];
        o.push(add(l.vine(&m, &[0.5, 0.62, 0.52, cfg.pick(0.28, 0.45)]), 0.12));
        o.extend(icicle(cfg, l.p(2.5 * s, -2.0, -0.3), 1.6, 0.4));
        // brows, which the lamb holds
        let b = cfg.pick(0.42, 0.52);
        o.push(add(l.vine(&[[0.35 * s, -2.45, 1.85], [1.2 * s, -2.2, 2.35], [2.0 * s, -1.5, 2.75], [2.7 * s, -1.0, 2.9]], &[b, 1.35 * b, 1.3 * b, b]), 0.12));
    }
    o.push(add(l.ell([0.0, -2.95, 0.3], [0.88, 0.9, 0.78]), 0.15));

    let mut g = Rng::new(SEED + 2);
    let end = cfg.pick(0.26, 0.45);
    for el in [48.0_f64, 18.0, -12.0] {
        let n = cfg.choose(8, 6);
        for i in 0..n {
            // from one ear round the back to the other
            let a = (-92.0 + 184.0 * i as f64 / (n - 1) as f64 + g.uniform(-5.0, 5.0)).to_radians();
            let el = el.to_radians();
            let out = v(a.sin() * el.cos(), a.cos() * el.cos(), el.sin());
            let q = out.zip(v(2.6, 2.4, 2.5), |a, b| a * b);
            let flow = v(0.5 * a.sin(), 1.0, 0.1).perp(out) * 0.7 + out * 0.35 - UP * 0.25;
            let len = g.uniform(1.4, 2.1);
            o.push(add(l.vine(&[(q - out * 0.5).0, (q + flow * (0.5 * len)).0, (q + flow * len + UP * 0.2).0], &[0.65, 0.55, end]), 0.14));
        }
    }
}

/// The frozen beard: strands from the chin over the belly, the outer ones blown to the side, each with a tip of ice.
fn beard(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let u = -1.0 + 2.0 * i as f64 / (n - 1) as f64;
        let w = u * u;
        let odd = 0.7 * f64::from(i as u8 % 2);
        let line = [
            [1.5 * u, -4.2 + 0.7 * w, 14.5 + 0.3 * w],
            [2.4 * u, -4.5 + 1.2 * w, 13.1 + 0.4 * w],
            [3.4 * u, -4.2 + 1.5 * w, 11.6 + 1.1 * w + 0.5 * odd],
            [4.7 * u, -3.9 + 1.7 * w, 9.9 + 2.3 * w + odd],
        ];
        o.push(add(at.vine(&line, &[0.85, 0.85, 0.72, 0.5]), 0.14));
        let (a, b) = (line[2], line[3]);
        let d = (V3(b) - V3(a)).unit();
        o.push(add(at.cone(b, (V3(b) + d * 1.5).0, cfg.pick(0.5, 0.55), cfg.pick(0.16, 0.42)), 0.06));
    }
}

/// The lamb on the shoulders, in the hat.
fn lamb(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let (c, r) = (v(0.0, 0.7, 21.1), v(2.0, 2.8, 1.9));
    o.push(add(at.ell(c.0, r.0), 0.2));
    // curls of wool
    let n = cfg.choose(54, 30);
    let curl = cfg.pick(0.62, 0.85);
    for i in 0..n {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let k = (1.0 - z * z).sqrt();
        let q = c + v(k * a.cos(), k * a.sin(), z).zip(r, |a, b| a * b);
        o.push(add(at.sphere(q.0, curl), 0.06));
    }
    o.push(add(at.sphere([0.1, 3.9, 21.9], 0.9), 0.15)); // tail
    o.push(add(at.cone([0.0, -1.2, 22.0], [0.0, -1.9, 23.6], 1.4, 1.15), 0.3));
    let leg = cfg.pick(0.55, 0.62);
    for s in [-1.0, 1.0] {
        o.push(add(at.vine(&[[1.1 * s, -0.7, 21.0], [1.95 * s, -2.4, 21.6], [2.0 * s, -3.75, 20.5]], &[0.75, leg, leg]), 0.15));
        o.push(add(at.cone([2.0 * s, -3.7, 20.6], [2.0 * s, -4.1, 20.0], 0.62, 0.72), 0.05));
        o.push(add(at.vine(&[[1.5 * s, 1.0, 20.4], [3.0 * s, 0.9, 18.6], [3.6 * s, -1.2, 16.6], [3.5 * s, -3.0, 15.4]], &[1.0, 0.75, leg, leg]), 0.15));
        o.push(add(at.cone([3.5 * s, -3.0, 15.4], [3.5 * s, -3.6, 14.9], 0.62, 0.72), 0.05));
    }

    let l = lamb_frame(at);
    o.push(add(l.ell([0.0, 0.0, 0.0], [1.35, 1.5, 1.35]), 0.2));
    o.push(add(l.cone([0.0, -0.7, -0.25], [0.0, -2.0, -0.45], 1.0, 0.75), 0.25));
    // it bleats for joy, its tongue flies
    o.push(sub(l.ell([0.0, -2.5, -0.9], [0.55, 0.9, 0.32]), 0.06));
    o.push(add(l.cone([0.0, -0.9, -1.2], [0.0, -2.0, -1.5], 0.55, 0.42), 0.12));
    let t = cfg.pick(0.32, 0.5);
    o.push(add(l.vine(&[[0.1, -1.5, -1.1], [0.55, -2.35, -1.1], [1.3, -2.1, -1.0]], &[t, 1.15 * t, t]), 0.06));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [0.88 * s, -0.95, 0.35], 0.56, [0.25 * s, -1.0, -0.05], [0.45, 0.5]));
        o.push(sub(l.sphere([0.3 * s, -2.72, -0.2], cfg.pick(0.13, 0.2)), 0.04));
        o.push(add(l.vine(&[[1.0 * s, 0.2, 0.2], [2.0 * s, 0.6, 0.45], [3.0 * s, 1.3, 0.8]], &[0.5, 0.75, cfg.pick(0.35, 0.5)]), 0.12));
    }

    // knitted hat, too big for it, with a pompom that flies behind
    let axis = l.dir(0.0, 0.35, 1.0);
    o.push(add(Ring(l.p(0.0, 0.1, 0.95), axis, 1.15, 0.5), 0.05));
    let (ridges, deep) = (cfg.choose(14.0, 9.0), cfg.pick(0.09, 0.13));
    let knit = move |p: V3| {
        let q = l.local(p);
        deep * (ridges * q[0].atan2(q[2] - 0.6)).sin()
    };
    let cap = l.vine(&[[0.0, 0.2, 0.9], [0.0, 0.8, 1.9], [0.3, 2.2, 2.6], [0.7, 3.9, 2.9]], &[1.35, 1.2, 0.85, 0.55]);
    o.push(add(crate::sdf::Displace(cap, knit, deep), 0.08));
    o.push(add(hide(l.sphere([0.8, 4.6, 2.9], 1.0), 0.5, 0.15, SEED + 3), 0.05));
}

/// The fir, and the skier who met it: boots in the air, one ski still on, broken off behind the boot.
fn skier(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.extend(fir(cfg, at.at(on_snow(FIR)), 9.0, v(-0.4, 0.0, 0.0), true, SEED + 4));
    let c = on_snow(SKIER);
    o.push(add(hide(at.ell((c - UP * 0.1).0, [2.1, 1.9, 0.8]), 0.9, 0.15, SEED + 5), 0.4));
    let boot = |o: &mut Vec<Op>, knee: V3, heel: V3, toe: V3| {
        let d = (toe - heel).unit();
        let leg = (heel - knee).unit();
        o.push(add(at.cone(knee.0, heel.0, 1.05, 0.8), 0.2));
        // cuff of the boot, then the boot
        let q = knee.lerp(heel, 0.52);
        o.push(add(Ring(at.at(q), leg, 0.75, cfg.pick(0.38, 0.46)), 0.05));
        o.push(add(at.cone(heel.0, (heel + d * 1.9).0, 0.92, 0.82), 0.15));
        let m = basis(d, leg);
        o.push(add(crate::sdf::Cuboid(at.at(heel + d * 0.9 + leg * 0.62), v(0.72, 0.3, 1.7), 0.15, M3([m.0[0], leg.perp(d).unit(), d])), 0.05));
        (d, leg.perp(d).unit())
    };
    // left leg straight up with the ski, right leg bent to the side
    let (d, up) = boot(o, c + v(0.6, 0.2, -0.6), c + v(0.9, 0.6, 5.1), c + v(1.1, -1.4, 5.3));
    boot(o, c + v(-0.7, 0.2, -0.6), c + v(-1.0, 0.8, 3.7), c + v(-1.1, -1.1, 4.4));
    let l = Local::new(at.at(c + v(0.98, -0.2, 5.2) + up * 1.15), M3([d.cross(up), d, up]), 1.0);
    let t = cfg.pick(0.32, 0.5);
    o.push(add(l.cuboid([0.0, 0.8, 0.0], [0.72, 3.0, t], 0.1), 0.05));
    o.push(add(l.vine(&[[0.0, 3.4, 0.0], [0.0, 4.3, 0.15], [0.0, 4.9, 0.8]], &[0.6, 0.55, cfg.pick(0.35, 0.5)]), 0.1));
    for x in [-0.4, 0.05, 0.45] {
        o.push(add(l.cone([x, -1.9, 0.0], [x + 0.1, -2.75 - 0.7 * x, 0.0], 0.36, cfg.pick(0.2, 0.42)), 0.04));
    }
}

/// The marmot in the snow with its board.
fn marmot(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let c = on_snow(MARMOT);
    let l = Local::new(at.at(c), rot(0.0, 0.0, 10.0), 1.0);
    o.push(add(hide(l.ell([0.0, 0.0, 0.0], [1.9, 1.8, 0.7]), 0.8, 0.15, SEED + 6), 0.3)); // the snow it dug out
    o.push(add(l.ell([0.0, 0.0, 1.0], [1.3, 1.2, 1.7]), 0.2));
    o.push(add(l.ell([0.0, -0.2, 3.0], [0.98, 1.05, 0.92]), 0.25));
    o.push(add(l.ell([0.0, -1.05, 2.75], [0.62, 0.6, 0.5]), 0.12));
    o.push(add(l.sphere([0.0, -1.6, 2.95], cfg.pick(0.24, 0.3)), 0.04));
    let w = cfg.pick(0.2, 0.26);
    o.push(add(l.cuboid([0.0, -1.45, 2.3], [w, cfg.pick(0.2, 0.26), 0.3], 0.05), 0.04)); // its two teeth
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.5 * s, -0.95, 3.3], cfg.pick(0.24, 0.3)), 0.03));
        o.push(add(l.sphere([0.78 * s, 0.1, 3.75], 0.4), 0.1));
        // arms up to the edge of the board
        let hand = l.local(board_frame(at).p(1.2 * s, 0.0, -1.35));
        let a = cfg.pick(0.46, 0.52);
        o.push(add(l.vine(&[[0.95 * s, -0.3, 1.7], [1.65 * s, -0.6, 2.8], hand.0], &[0.6, a, a]), 0.12));
        o.push(add(l.sphere(hand.0, 0.58), 0.05));
    }
    let b = board_frame(at);
    let t = cfg.pick(0.42, 0.55);
    o.push(add(b.cuboid([0.0, 0.0, 0.0], [2.1, t, 1.45], 0.12), 0.04));
    let r = cfg.pick(0.17, 0.25);
    let mut stroke = |p: &[[f64; 2]]| {
        for q in p.windows(2) {
            o.push(sub(b.cone([q[0][0], -t, q[0][1]], [q[1][0], -t, q[1][1]], r, r), 0.02));
        }
    };
    stroke(&[[-1.25, 0.4], [-0.8, 0.85], [-0.8, -0.85]]);
    let ring: Vec<[f64; 2]> = linspace(0.0, std::f64::consts::TAU, 17).map(|a| [0.7 + 0.62 * a.sin(), 0.85 * a.cos()]).collect();
    stroke(&ring);
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0);
    let mut o = Vec::new();
    snow(&mut o, &at);
    tracks(&mut o, &at, cfg);
    feet(&mut o, &at, cfg);
    let (skin, lines) = body(&at);
    let wrists = [-1.0, 1.0].map(|s| at.at(mirror(HAND, s)));
    let face = at.at(HEAD);
    let coat = fur(cfg, &skin, &lines, 1.1, (0.38, 1.6), SEED + 10, |q| {
        (q - face).len() > 3.0 && wrists.iter().all(|w| (q - *w).len() > 1.2) && q[2] > at.at(ANKLE)[2] - 0.4
    });
    o.extend(skin);
    o.extend(coat);
    head(&mut o, &at, cfg);
    beard(&mut o, &at, cfg);
    hands(&mut o, &at, cfg);
    lamb(&mut o, &at, cfg);
    skier(&mut o, &at, cfg);
    marmot(&mut o, &at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Local {
        Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
    }

    /// Distance from p to the nearest of these added parts.
    fn near(o: &[Op], p: V3) -> f64 {
        o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min)
    }

    /// Whether p is inside the figure, with what was cut out of it.
    fn inside(o: &[Op], p: V3) -> bool {
        o.iter().fold(false, |was, q| if q.prim.at(p) < 0.0 { !q.cut } else { was })
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn limbs_reach_the_hands_and_the_feet() {
        assert!((SHOULDER - HAND).len() < 0.98 * (ARM[0] + ARM[1]));
        assert!((HIP - ANKLE).len() < 0.98 * (LEG[0] + LEG[1]));
        let mut o = Vec::new();
        feet(&mut o, &frame(), &Cfg::default());
        assert!(near(&o, frame().at(ANKLE)) < -0.3);
    }

    #[test]
    fn everything_stays_on_the_base() {
        // the middle of the thin end of a part may not lie outside what `finish` keeps
        let g = hill(&frame());
        for q in [g.p(1.85, -10.2, 1.75), g.p(5.4, -8.5, 1.75), g.p(6.9, -5.9, 2.4), board_frame(&frame()).p(-2.1, -0.5, 1.4)] {
            assert!(q[0].hypot(q[1]) < DIAM / 2.0 - 0.3, "{q:?}");
        }
    }

    #[test]
    fn nothing_covers_the_eyes_and_the_board() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (l, k, b) = (head_frame(&frame()), lamb_frame(&frame()), board_frame(&frame()));
        for fdm in [false, true] {
            let o = parts(&Cfg { fdm, ..Cfg::default() });
            let points = [l.p(-1.0, -2.85, 1.0), l.p(1.0, -2.85, 1.0), k.p(-1.02, -1.6, 0.35), k.p(1.02, -1.6, 0.35), b.p(-0.8, -0.7, 0.0), b.p(0.7, -0.7, 0.0)];
            for (i, q) in points.into_iter().enumerate() {
                for t in linspace(0.3, 14.0, 90) {
                    assert!(near(&o, q + view * t) > 0.0, "fdm {fdm}: point {i} is covered {t:.1} mm before it");
                }
            }
        }
    }

    #[test]
    fn the_scene_leaves_the_barbegazi_free() {
        // skier, fir and marmot do not touch its arms, body and hands
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let at = frame();
            let (mut a, _) = body(&at);
            hands(&mut a, &at, &cfg);
            let mut b = Vec::new();
            skier(&mut b, &at, &cfg);
            marmot(&mut b, &at, &cfg);
            for x in linspace(-12.0, 12.0, 65) {
                for y in linspace(-9.0, 9.0, 49) {
                    for z in linspace(9.0, 20.0, 31) {
                        let p = v(x, y, z);
                        assert!(near(&a, p).max(near(&b, p)) > 0.2, "fdm {fdm}: contact at {p:.1?}");
                    }
                }
            }
        }
    }

    #[test]
    fn mouths_and_digits_are_open_and_the_lamb_holds_the_brows() {
        let (l, k, b) = (head_frame(&frame()), lamb_frame(&frame()), board_frame(&frame()));
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let o = parts(&cfg);
            let t = cfg.pick(0.42, 0.55) - 0.08;
            let open = [l.p(0.5, -2.6, -1.5), l.p(-0.5, -2.6, -1.5), k.p(-0.3, -2.3, -0.9), b.p(-0.8, -t, 0.0), b.p(1.32, -t, 0.0)];
            for (i, q) in open.into_iter().enumerate() {
                assert!(!inside(&o, q), "fdm {fdm}: {i} is closed");
            }
            assert!(inside(&o, b.p(0.7, -t, 0.0)) && inside(&o, l.p(0.4, -2.45, -1.0)), "fdm {fdm}: board or teeth");
            let mut brows = Vec::new();
            head(&mut brows, &frame(), &cfg);
            for s in [-1.0, 1.0] {
                assert!(near(&brows, frame().p(2.0 * s, -4.1, 20.0)) < 0.4, "fdm {fdm}: side {s}");
            }
        }
    }

    #[test]
    fn the_pompom_is_the_top() {
        let o = parts(&Cfg::default());
        let c = lamb_frame(&frame()).p(0.8, 4.6, 2.9);
        let h = base_dims(DIAM).1;
        let mut top: f64 = 0.0;
        for x in linspace(-1.0, 1.0, 21) {
            for y in linspace(-1.0, 1.0, 21) {
                for z in linspace(0.5, 1.5, 51) {
                    let p = c + v(x, y, z);
                    if inside(&o, p) {
                        top = top.max(p[2] - h);
                    }
                }
            }
        }
        assert!((top - TOP).abs() < 0.06, "{top:.2}");
        let above = |q: &&Op| !q.cut && q.prim.bbox().1[2] - h > TOP + 0.2;
        assert_eq!(o.iter().filter(above).count(), 0);
    }
}
