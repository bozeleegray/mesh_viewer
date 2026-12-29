//! What the people of the swamp share, for Rust figures (Swamp Guide, Bog Smith, Trap Fisher; no Python original): boggy ground
//! with pools, a plank deck over the water, a coil of rope, an arm that holds a rod, a firefly.
use crate::bases::base_dims;
use crate::geom::{v, V3};
use crate::kits::folk::{at, grip, ground, hoop, sleeved, Local, H};
use crate::kits::steppe_folk::reach;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Func, Op, Sphere};
use crate::Cfg;
use std::f64::consts::TAU;

/// Height of the mud and of the water over the base top.
pub const MUD: f64 = 0.55;
pub const POOL: f64 = 0.2;

/// Mud with pools (x, y, half width, half depth); rings run out over the water from the points `rings`.
pub fn mire(cfg: &Cfg, diam: f64, seed: u64, pools: &'static [[f64; 4]], rings: &'static [(f64, f64)]) -> Op {
    let (big, small) = (Noise2::new(2.4, seed), Noise2::new(0.75, seed + 1));
    let fine = cfg.pick(0.09, 0.03);
    ground(base_dims(diam).2, 1.3, move |x, y| {
        let mud = MUD + 0.17 * big.at(x, y) + fine * small.at(x, y);
        let edge = pools.iter().map(|p| ((x - p[0]) / p[2]).hypot((y - p[1]) / p[3])).fold(9.0, f64::min);
        let wave: f64 = rings
            .iter()
            .map(|&(a, b)| {
                let r = (x - a).hypot(y - b);
                0.07 * (TAU * r / 1.15).cos() * (-r / 4.5).exp()
            })
            .sum();
        let t = ((edge - 0.86) / 0.26).clamp(0.0, 1.0);
        POOL + wave + (mud - POOL - wave) * t * t * (3.0 - 2.0 * t)
    })
}

/// Deck of planks that run along y, from x0 to x1 and from `front` back to the edge of the base, its top at `top`. The planks
/// jut out over the beam under their ends; below it the deck is solid.
pub fn deck(cfg: &Cfg, diam: f64, top: f64, (x0, x1): (f64, f64), front: f64) -> Vec<Op> {
    let r = base_dims(diam).2 - 0.05;
    let n = ((x1 - x0) / 2.15).round();
    let w = (x1 - x0) / n;
    let (seam, grain) = (cfg.pick(0.24, 0.3), cfg.pick(0.045, 0.0));
    let end = move |i: f64| front + 0.4 * (2.1 * i + 0.7).sin();
    let level = move |i: f64| top + 0.07 * (2.6 * i).sin();
    let wood = move |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2] - H);
        let u = (x - x0) / w;
        let i = u.floor().clamp(0.0, n - 1.0);
        let c = (u - i - 0.5).abs(); // 0 in the middle of a plank, 0.5 at the seam
        let gap = seam * ((c - 0.5 + 0.17 / w) / (0.17 / w)).clamp(0.0, 1.0);
        let lines = grain * (9.5 * x + 0.9 * (0.55 * y + i).sin()).cos();
        let plank = smax(z - level(i) + gap + lines, end(i) - y, 0.15);
        let beam = front + 0.75 - y;
        let side = (x0 - x).max(x - x1);
        // under the planks the front and the sides stand back
        let low = z < top - 0.75;
        let d = if low { plank.max(beam).max(side + 0.4) } else { plank.max(side) };
        smax(d, x.hypot(y) - r, 0.1) * 0.75
    };
    let mut o = vec![add(Func(wood, v(x0 - 0.1, front - 0.6, H - 0.6), v(x1 + 0.1, r, H + top + 0.3)), 0.0)];
    if !cfg.fdm {
        for i in 0..n as usize {
            let (i, x) = (i as f64, x0 + (i as f64 + 0.5) * w);
            for dx in [-0.5, 0.5] {
                o.push(add(Sphere(at(x + dx, end(i) + 1.0, level(i) - 0.1), 0.25), 0.03)); // nail heads
            }
        }
    }
    o
}

/// Coil of rope round the axis z of l, `n` turns, hanging or lying, with a lashing across it at -y.
pub fn coil(cfg: &Cfg, l: &Local, r: f64, n: usize) -> Vec<Op> {
    let t = cfg.pick(0.32, 0.46);
    let step = 1.45 * t;
    let mut o = Vec::new();
    for i in 0..n {
        let z = (i as f64 - (n as f64 - 1.0) / 2.0) * step;
        o.push(add(hoop(l.p(0.0, 0.0, z), l.dir(0.12 * (i as f64 * 2.0).sin(), 0.1 * (i as f64 * 1.3).cos(), 1.0), (r + 0.12 * (i as f64 * 1.9).sin()) * l.s, t), 0.04));
    }
    let h = 0.5 * n as f64 * step + 0.1;
    o.push(add(l.cone([0.0, -r, -h], [0.0, -r, h], t + 0.22, t + 0.22), 0.06));
    o
}

/// Arm with the sleeve tied up above the elbow and the hand closed round a rod of radius rh at c. s: -1 right, +1 left; the
/// thumb lies toward `axis` * s; `pole`: where the elbow points. Returns the parts, the elbow and the wrist.
#[allow(clippy::too_many_arguments)]
pub fn rod_arm(cfg: &Cfg, s: f64, sh: V3, c: V3, axis: V3, rh: f64, pole: V3, bones: (f64, f64)) -> (Vec<Op>, V3, V3) {
    let (e, w, out) = reach(sh, c, axis, rh, pole, bones);
    let mut o = sleeved(cfg, sh, e, w, 1.0);
    o.push(add(Cone(w, c + out * (rh + 0.4), 0.64, 0.58), 0.2));
    o.extend(grip(cfg, c, axis.unit(), out, rh, 1.04, s));
    (o, e, w)
}

/// Firefly that has settled at the origin of l, head toward -y: a large lamp at the end of the body.
pub fn firefly(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, -0.35, 0.35], [0.42, 0.5, 0.4]), 0.08),
        add(l.ell([0.0, 0.7, 0.42], [0.55, 0.78, 0.5]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        // wing cases, half open
        o.push(add(l.cone([s * 0.2, -0.1, 0.7], [s * 0.85, 0.95, 1.0], cfg.pick(0.29, 0.45), cfg.pick(0.32, 0.45)), 0.05));
    }
    if !cfg.fdm {
        for y in [0.55, 0.95] {
            o.push(sub(hoop(l.p(0.0, y, 0.42), l.dir(0.0, 1.0, 0.0), 0.55 * l.s, 0.07), 0.03));
        }
    }
    o
}
