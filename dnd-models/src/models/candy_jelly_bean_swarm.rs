//! Jelly Bean Swarm, Medium, 25 mm base: a stampede of jelly beans on stubby legs, each no longer than a thumb, that
//! buries whatever it catches. The last traveler is somewhere under the heap. One arm is still out, the sleeve in rags,
//! beating them off with the only thing that came to hand, a soup spoon: one bean has its teeth in the sleeve, another
//! dangles from the bowl of the spoon by its own. A boot sticks out behind, laced, its nailed sole gnawed.
//!
//! No two beans are alike: kidney-shaped bodies in a sugar shell that is dimpled, cracked and, on some, chipped down to
//! the jelly; lids over mismatched eyes; a maw with two rows of teeth and a tongue, clenched teeth, or a shut mouth;
//! legs with knees and toes, in the middle of a gallop.
//!
//! Base: piped frosting with sprinkles, a button off the traveler's coat, shards of shell.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy;
use crate::kits::person::open_hand;
use crate::kits::sculpt::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 4814;

#[derive(Clone, Copy, PartialEq)]
enum Mouth {
    /// Wide open: two rows of teeth and a tongue.
    Gape,
    /// Clenched teeth, the lips drawn back.
    Grit,
    Shut,
}

/// The sugar shells: how one bean differs from the next.
struct Shell {
    glaze: Box<dyn Fn(V3) -> f64 + Send + Sync>,
    grain: Noise3,
}

impl Shell {
    /// Relief of a bean of size s round c; chip: the middle of the place where the shell has come off, and its radius.
    fn relief(self: &std::sync::Arc<Shell>, c: V3, chip: Option<(V3, f64)>) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
        let shell = std::sync::Arc::clone(self);
        move |p| {
            // offset by the place, so that no two shells crack alike
            let skin = (shell.glaze)(p + c * 3.7) + 0.05 * shell.grain.at(p * 0.45 + c);
            let Some((q, r)) = chip else { return skin };
            // a jagged edge, a step down through the shell, grainy jelly under it
            let d = (p - q).len() + 0.4 * shell.grain.at(p * 0.7) - r;
            let bare = (0.5 - d / 0.16).clamp(0.0, 1.0);
            skin * (1.0 - bare) + bare * (0.17 + 0.07 * shell.grain.at(p * 1.5))
        }
    }
}

/// One bean at c that faces fwd: bent body, four legs in stride, eyes and mouth. s: size, rng: its own features.
#[allow(clippy::too_many_arguments)]
fn bean(cfg: &Cfg, shell: &std::sync::Arc<Shell>, c: V3, fwd: V3, up: V3, s: f64, mouth: Mouth, rng: &mut Rng) -> Vec<Op> {
    let l = Local::new(c, basis(up, -fwd), s); // x: its left, y: backward, z: up
    let spine: Vec<V3> = linspace(-1.35, 1.35, 9).map(|y| l.p(0.0, y, 0.95 * (y * 0.75).cos() - 0.72)).collect();
    let girth = [1.18, 1.26, 1.26, 1.2, 1.16, 1.2, 1.27, 1.25, 1.14].map(|r| r * s);
    let chip = (rng.unit() < 0.4).then(|| {
        let (a, y) = (rng.uniform(-1.3, 1.3), rng.uniform(-0.1, 1.5));
        (l.p(1.2 * a.sin(), y, 0.1 + 1.2 * a.cos()), rng.uniform(0.6, 0.95) * s)
    });
    let mut ops = vec![add(Displace(Tube::new(&spine, &girth, true), shell.relief(c, chip), 0.2), 0.05)];

    // legs: hip, knee, ankle, foot and toes; the diagonal pairs swing together
    let (thigh, shin) = (cfg.r_feature(0.42 * s) / s, cfg.r_feature(0.31 * s) / s);
    let gait = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    for sx in [-1.0, 1.0] {
        for (y, side) in [(-0.95, 1.0), (1.05, -1.0)] {
            let swing = gait * sx * side * rng.uniform(0.25, 0.5);
            let (knee, ankle) = ([sx * 1.12, y - 0.3 + 0.5 * swing, -1.0], [sx * 1.02, y + swing, -1.6]);
            ops.push(add(l.cone([sx * 0.72, y, -0.5], knee, thigh * 1.1, thigh * 0.9), 0.12));
            ops.push(add(l.cone(knee, ankle, shin * 1.1, shin), 0.06));
            ops.push(add(l.ell([ankle[0], ankle[1] - 0.2, -1.8], [0.42, 0.5, 0.32]), 0.08));
            if !cfg.fdm {
                for t in [-0.26, 0.0, 0.26] {
                    ops.push(add(l.ell([ankle[0] + t, ankle[1] - 0.62 + 0.4 * t * t, -1.88], [0.17, 0.28, 0.2]), 0.03));
                }
            }
        }
    }

    // on the round front end of the body, `out` above the shell
    let face = |x: f64, z: f64, out: f64| {
        let (r, z0) = (1.18 + out, -0.22);
        [x, -1.35 - (r * r - x * x - (z - z0).powi(2)).max(0.0).sqrt(), z]
    };
    let anger = rng.uniform(-0.5, 0.5);
    let look = (rng.uniform(-0.14, 0.14), rng.uniform(-0.12, 0.12));
    for sx in [-1.0, 1.0] {
        let r = 0.6 * rng.uniform(0.86, 1.12);
        let e = [sx * 0.54, -2.0, 0.72];
        ops.push(add(l.sphere(e, r), 0.04));
        ops.push(sub(l.sphere([e[0] - sx * 0.04 + look.0, e[1] - r - 0.02, e[2] + look.1], 0.24), 0.03));
        // the upper lid, low over the nose or high and startled
        ops.push(add(l.ell_r([e[0], e[1] + 0.13, e[2] + 0.2], [r * 1.12, r * 1.05, r * 0.86], rot(20.0, sx * 24.0 * anger, 0.0)), 0.03));
        if !cfg.fdm {
            // a bag under the eye
            let bag = linspace(-0.4, 0.4, 5).map(|t| face(e[0] + t, e[2] - r * 0.98 + 0.5 * t * t, 0.03)).collect::<Vec<_>>();
            ops.push(add(l.tube(&bag, &[0.13]), 0.06));
        }
    }
    match mouth {
        Mouth::Gape => {
            let lips: Vec<[f64; 3]> = linspace(0.0, TAU, 17).map(|a| face(0.82 * a.cos(), -0.36 + 0.58 * a.sin(), -0.02)).collect();
            ops.push(add(l.tube(&lips, &[0.19]), 0.1));
            ops.push(sub(l.ell([0.0, -2.5, -0.36], [0.74, 0.8, 0.5]), 0.05));
            // the tongue lolls over the lower lip, to one side
            let t = rng.uniform(-0.3, 0.3);
            ops.push(add(l.tube(&[[0.0, -1.9, -0.62], [0.3 * t, -2.35, -0.66], [t, -2.62, -0.86], [1.2 * t, -2.66, -1.14]], &[0.34, 0.33, 0.3, 0.26]), 0.05));
            let (upper, lower): (&[f64], &[f64]) = if cfg.fdm { (&[-0.42, 0.42], &[]) } else { (&[-0.56, -0.2, 0.2, 0.56], &[-0.42, 0.42]) };
            // blunt: a pointed tooth is too thin to print
            let tip = cfg.tip(0.24 * s) / s;
            for &x in upper {
                let long = 0.42 - 0.3 * x * x + rng.uniform(-0.06, 0.08);
                ops.push(add(l.cone(face(x, 0.1, -0.2), face(x * 0.96, 0.1 - long, -0.12), 0.27, tip), 0.03));
            }
            for &x in lower {
                ops.push(add(l.cone(face(x, -0.82, -0.2), face(x * 0.98, -0.5, -0.14), 0.25, tip), 0.03));
            }
        }
        Mouth::Grit => {
            let slot = |x: f64, z: f64, y: f64| l.ell([0.0, -2.38, -0.36], [x, y, z]);
            ops.push(add(slot(0.98, 0.42, 0.24), 0.16));
            ops.push(sub(l.ell([0.0, -2.68, -0.36], [0.8, 0.3, 0.27]), 0.04));
            ops.push(add(l.ell([0.0, -2.2, -0.36], [0.8, 0.32, 0.3]), 0.02));
            if !cfg.fdm {
                for x in [-0.54, -0.27, 0.0, 0.27, 0.54] {
                    ops.push(sub(l.cone(face(x, -0.1, 0.02), face(x * 1.04, -0.62, 0.02), 0.06, 0.06), 0.03));
                }
                ops.push(sub(l.tube(&[-0.7, -0.35, 0.0, 0.35, 0.7].map(|x| face(x, -0.36 + 0.1 * x * x, 0.03)), &[0.06]), 0.03));
            }
        }
        Mouth::Shut => {
            let line: Vec<[f64; 3]> = linspace(-0.72, 0.72, 9).map(|x| face(x, -0.36 + 0.34 * x * x, 0.02)).collect();
            for z in [0.16, -0.16] {
                let lip: Vec<[f64; 3]> = line.iter().map(|q| face(q[0] * 0.9, q[2] + z, 0.0)).collect();
                ops.push(add(l.tube(&lip, &[0.17]), 0.1));
            }
            ops.push(sub(l.tube(&line, &[cfg.pick(0.09, 0.14)]), 0.05));
            for sx in [-1.0, 1.0] {
                ops.push(add(l.sphere(face(sx * 0.88, -0.1, -0.22), 0.36), 0.15)); // full cheeks
            }
        }
    }
    ops
}

/// The last traveler's boot, sole up, in the frame of its shaft: z toward the sole, -y to the toe.
fn boot(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut ops = vec![
        add(l.cone([0.0, 0.0, -0.5], [0.0, 0.0, 4.6], 1.45, 1.2), 0.1),
        add(l.ell([0.0, -1.2, 5.5], [1.2, 2.4, 1.05]), 0.4),
        add(l.ell([0.0, -2.75, 5.55], [1.08, 1.05, 0.88]), 0.1), // toe cap
        add(l.ell([0.0, 0.45, 5.2], [1.22, 1.05, 1.2]), 0.3),
        // welt, sole, heel
        add(l.cuboid([0.0, -1.35, 6.3], [1.22, 2.45, 0.16], 0.15), 0.04),
        add(l.cuboid([0.0, -1.95, 6.62], [1.1, 1.78, 0.26], 0.2), 0.03),
        add(l.cuboid([0.0, 0.5, 6.78], [1.06, 0.8, 0.46], 0.15), 0.03),
        add(Ring(l.p(0.0, 0.0, 1.2), l.r.0[2], 1.42, 0.38), 0.08), // cuff
    ];
    // the leather has creased where the ankle bends
    for (z, tilt) in [(3.0, 0.25), (3.75, -0.2), (4.4, 0.3)] {
        let fold: Vec<[f64; 3]> = linspace(-2.3, 2.3, 9).map(|a| [1.36 * a.sin(), -1.36 * a.cos(), z + tilt * a.sin()]).collect();
        ops.push(sub(l.tube(&fold, &[0.15]), 0.12));
    }
    // tongue and laces
    ops.push(add(l.ell([0.0, -1.25, 3.4], [0.62, 0.35, 1.7]), 0.08));
    let lace = cfg.r_feature(0.2);
    for (i, z) in [2.1, 2.9, 3.7, 4.4].into_iter().enumerate() {
        let sx = if i % 2 == 0 { 1.0 } else { -1.0 };
        ops.push(add(l.tube(&[[-0.72 * sx, -1.12, z], [0.0, -1.58, z + 0.2], [0.72 * sx, -1.12, z + 0.5]], &[lace]), 0.03));
    }
    // the gnawed edge of the sole
    for (x, y, r) in [(1.2, -2.6, 0.5), (1.3, -1.8, 0.42), (-1.1, -3.4, 0.55)] {
        ops.push(sub(l.sphere([x, y, 6.75], r), 0.05));
    }
    if !cfg.fdm {
        for (x, y) in [(-0.6, -0.9), (0.45, -0.9), (-0.65, -1.8), (0.35, -1.9), (-0.45, -2.8), (0.4, -3.1)] {
            ops.push(add(l.sphere([x, y, 6.86], 0.2), 0.02));
        }
    }
    // worn through under the ball of the foot
    ops.push(sub(l.ell([-0.1, -2.35, 7.0], [0.34, 0.5, 0.4]), 0.06));
    ops
}

/// The heap with everything in it; g: where it stands.
fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, _) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let mut own = Rng::new(SEED + 1);
    let g = h + 0.5;
    let shell = std::sync::Arc::new(Shell { glaze: Box::new(candy::glaze(SEED, 0.09)), grain: Noise3::new(0.9, SEED) });
    let mut ops = vec![add(Ellipsoid(v(0.0, 1.2, g), v(6.2, 5.6, 6.0), M3::ID), 0.0)];
    // the ones underneath: only their backs show between the others
    for i in 0..22 {
        let (a, t) = (i as f64 * 2.4, 0.15 + 0.8 * (i as f64 + 0.5) / 22.0);
        let n = v(a.cos() * (1.0 - t * t).sqrt(), a.sin() * (1.0 - t * t).sqrt(), t);
        let c = v(0.0, 1.2, g) + n.zip(v(6.0, 5.4, 5.8), |a, b| a * b);
        let d = n.cross(v((3.1 * a).sin(), (1.7 * a).cos(), 0.6)).unit();
        let back = Tube::new(&[c - d * 1.3, c + n * 0.35, c + d * 1.3], &[1.1, 1.15, 1.1], true);
        ops.push(add(Displace(back, shell.relief(c, None), 0.2), 0.03));
    }

    // the heap: rings of (radius, height, beans)
    let mut n = 0;
    for (ring, (rad, z, count)) in [(7.7, 1.75, 12), (5.9, 4.2, 10), (3.7, 6.7, 7), (0.6, 8.9, 1)].into_iter().enumerate() {
        for i in 0..count {
            let a = candy::round_angle(i as f64 + 0.5 * (ring % 2) as f64 + rng.uniform(-0.12, 0.12), count);
            if ring == 0 && (a.to_degrees() - 48.0).abs() < 20.0 {
                continue; // room for the boot
            }
            if ring == 2 && i == count - 1 {
                continue; // and for the arm
            }
            let c = v(rad * a.cos(), rad * a.sin() + 0.7, g + z + rng.uniform(-0.25, 0.25));
            let out = v(a.cos(), a.sin(), 0.0);
            let stray = v(rng.normal(0.0, 0.22), rng.normal(0.0, 0.22), rng.normal(0.0, 0.22) * 0.4);
            let climb = if (ring == 1 || ring == 2) && a.sin() < 0.0 { 0.35 } else { 0.0 };
            let fwd = v(0.0, -1.0, 0.0) + out * if ring < 3 { 0.55 } else { 0.0 } + stray + UP * climb;
            let up = UP + out * if ring == 0 || ring == 3 { 0.0 } else { 0.55 };
            let mouth = [Mouth::Gape, Mouth::Shut, Mouth::Gape, Mouth::Grit][n % 4];
            ops.extend(bean(cfg, &shell, c, fwd.unit(), up.unit(), rng.uniform(0.9, 1.05), mouth, &mut own));
            n += 1;
        }
    }
    // the two that have got hold of the traveler: one has the sleeve, the other hangs from the spoon
    let (elbow, wrist) = (v(-1.4, -0.2, g + 5.0), v(-3.4, -2.7, g + 10.6));
    let handle = v(0.72, -0.4, 0.45).unit();
    let fist = wrist + v(-0.25, -0.35, 1.25);
    let tip = fist + handle * 7.2;
    ops.extend(bean(cfg, &shell, v(-5.1, -2.2, g + 7.2), v(0.75, 0.1, 0.65).unit(), v(-0.6, -0.2, 0.75).unit(), 0.98, Mouth::Gape, &mut own));
    ops.extend(bean(cfg, &shell, tip - UP * 2.35 - v(0.0, 0.25, 0.0), v(0.0, 0.15, 1.0).unit(), v(0.75, -0.65, 0.0).unit(), 0.95, Mouth::Gape, &mut own));

    let m = rot(0.0, 32.0, 40.0);
    ops.extend(boot(cfg, &Local::new(v(5.9, 4.9, g + 1.6), m, 1.0)));

    // the arm: a sleeve in rags, folds at the elbow, the bare wrist and the fist
    let along = (wrist - elbow).unit();
    let am = basis(along, UP);
    let folds = move |p: V3| {
        let q = am.inv(p - elbow);
        0.13 * (2.6 * q[2] + 1.3 * q[1].atan2(q[0]).sin()).sin()
    };
    let cuff = elbow + (wrist - elbow) * 0.78;
    ops.push(add(Displace(Cone(elbow, cuff, 1.35, 1.2), folds, 0.15), 0.1));
    ops.push(add(Cone(cuff - along * 0.5, wrist, 0.82, 0.66), 0.05));
    for i in 0..7 {
        let a = TAU * f64::from(i) / 7.0;
        let q = cuff + (am.0[0] * a.cos() + am.0[1] * a.sin()) * 1.05;
        let long = 0.55 + 0.45 * (2.7 * f64::from(i)).sin().abs();
        ops.push(add(Cone(q - along * 0.5, q + along * long, cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.1));
    }
    ops.push(add(Cone(wrist, fist, 0.68, 0.72), 0.2));

    // the spoon: a flattened handle that widens to its end, a drop on the back of the bowl
    let b = basis(handle, v(0.1, -0.35, 1.0));
    let r = cfg.r_haft(0.45);
    let bowl = fist + handle * 5.4;
    ops.push(add(Cone(fist - handle * 2.3, bowl - handle * 1.4, r * 1.15, r), 0.05));
    ops.push(add(Ellipsoid(fist - handle * 2.6, v(0.85, 0.45, 1.3), b), 0.15));
    ops.push(add(Ellipsoid(bowl, v(1.4, 0.75, 2.0), b), 0.15));
    ops.push(sub(Ellipsoid(bowl + b.0[1] * 0.85, v(1.0, 0.75, 1.55), b), 0.08));
    ops.push(add(Ellipsoid(bowl - handle * 1.5 - b.0[1] * 0.3, v(0.55, 0.4, 0.8), b), 0.12));
    ops.extend(crate::kits::figure::grip_ops(cfg, fist, handle, (fist - elbow).perp(handle).unit(), r * 1.1, 0.92));

    // a second hand, flat against the backs of the beans, lower down on the other side
    let palm = v(6.1, -3.6, g + 6.5);
    let fwd = v(0.45, -0.5, 0.75).unit();
    ops.push(add(Cone(v(3.0, -1.2, g + 3.2), palm - fwd * 1.0, 0.95, 0.62), 0.1));
    ops.extend(open_hand(cfg, palm, fwd, v(-0.55, 0.55, 0.6), 0.95, 0.3, 0.55, true));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = candy::figure_field(cfg, &parts(cfg), h, 0.104);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (DIAM / 2.0 - 0.1)));
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.6, 1.0)];
    // the coat button, with its rim and two holes
    let c = v(2.6, -10.0, h + 0.72);
    ground.push(add(candy::marshmallow(c, v(0.15, -0.2, 1.0), 0.95, 0.28, 0.14), 0.03));
    ground.push(add(Ring(c + UP * 0.24, v(0.15, -0.2, 1.0), 0.76, 0.16), 0.03));
    ground.extend([-0.25, 0.25].map(|x| sub(Sphere(c + v(x, 0.0, 0.32), 0.16), 0.02)));
    for (x, y, e, a) in [(-2.2, -10.2, 0.62, 25.0), (-3.6, -9.5, 0.45, 80.0), (-10.0, 1.6, 0.6, 10.0), (0.4, 10.3, 0.55, 50.0)] {
        ground.push(add(Cuboid(v(x, y, h + 0.68), v(e, 0.7 * e, 0.2), 0.08, rot(14.0, -18.0, a)), 0.03));
    }
    let clear = [(0.0, 0.5, 8.6), (2.6, -10.0, 1.6), (-2.2, -10.2, 1.2), (-3.6, -9.5, 1.0)];
    ground.extend(candy::sprinkles(cfg, h, r_top, 14, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.112)?.into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn nothing_hangs_in_the_air() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
