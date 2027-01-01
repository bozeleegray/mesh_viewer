//! Nuno sa punso (#173), Small, 25 mm base: the old man of the mound of Philippine folklore. He lives in a termite mound, and
//! somebody has kicked it: there is a dent in its side, and the slipper has stayed behind. He sits on the top with the evidence in his
//! right hand, his lips pursed to spit the curse, and will not be bought off with the bananas that lie at his door.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::folklore::{bare_foot, earth};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::temple_folk::{bare_arm, bare_leg};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.64;
/// Height and foot radius of the mound; it stands a little behind the middle.
const TALL: f64 = 8.4;
const WIDE: f64 = 9.0;
const BACK: f64 = 1.0;
const STAFF: V3 = v(4.7, -2.6, H);

/// Height of the mound over (x, y), without its lumps.
fn mound(x: f64, y: f64) -> f64 {
    let q = x.hypot(y - BACK) / WIDE;
    TALL * (1.0 - q.powf(1.7)).max(0.0)
}

fn joints() -> Joints {
    let foot = |x: f64, y: f64| at(x, y, mound(x, y) + 0.62);
    Pose {
        scale: S,
        pelvis: at(0.0, 1.3, TALL + 1.25),
        pelvis_rot: v(-4.0, 0.0, 0.0),
        chest_rot: v(16.0, 0.0, -8.0),
        head_rot: v(-8.0, 0.0, -6.0),
        head_scale: 1.6,
        torso_mul: 0.86,
        leg_mul: 0.78,
        ankle: Sides(foot(-1.9, -3.5), foot(2.0, -3.8)),
        knee_pole: Sides(v(-0.5, -0.8, 0.9), v(0.5, -0.8, 0.9)),
        hand: Sides(at(-5.1, -2.2, TALL + 7.6), STAFF + UP * (TALL + 3.4)),
        elbow_pole: Sides(v(-0.8, 0.3, -0.8), v(0.9, 0.5, -0.6)),
        ..Pose::default()
    }
    .solve()
}

/// The mound with its passages, the door, and the dent of the kick.
fn home(cfg: &Cfg) -> Vec<Op> {
    let r_top = base_dims(DIAM).2;
    let (big, small) = (Noise3::new(2.4, 1733), Noise3::new(0.75, 1734));
    let fine = cfg.pick(0.11, 0.05);
    let heap = move |p: V3| {
        // runs of earth that the builders let down the sides
        let a = p[0].atan2(p[1] - BACK);
        let rib = 0.28 * (9.0 * a + 1.5 * big.at(v(0.0, 0.0, 0.6 * p[2]))).sin();
        (0.6 * (p[2] - H - mound(p[0], p[1])) - 0.45 * big.at(p) - fine * small.at(p) - rib).max(p[0].hypot(p[1]) - r_top)
    };
    let mut o = vec![
        ground(r_top, 1.2, earth(cfg, 1735)),
        add(Func(heap, v(-r_top, BACK - WIDE - 1.5, H - 0.7), v(r_top, r_top, H + TALL + 1.4)), 0.3),
        // a level place to sit
        add(Ellipsoid(at(0.0, 1.4, TALL - 0.4), v(2.6, 2.4, 1.1), M3::ID), 0.4),
    ];
    for (x, y, r) in [(5.8, 1.6, 0.62), (4.4, 5.0, 0.55), (-3.6, 6.0, 0.62), (6.2, -1.8, 0.5), (-5.4, 3.6, 0.5), (0.6, 7.0, 0.55)] {
        let c = at(x, y, mound(x, y));
        let n = v(x, y - BACK, 4.0).unit();
        o.push(add(hoop(c + n * 0.25, n, r + 0.3, cfg.pick(0.34, 0.45)), 0.2));
        o.push(sub(Cone(c + n, c - n * 0.8, r, r * 0.8), 0.1));
    }
    // his door at the foot, ajar, with a mat before it
    let l = Local(at(1.6, -6.9, 0.4), rot(0.0, 0.0, 8.0), 1.0);
    o.push(add(l.ell([0.0, 0.8, 1.1], [1.9, 1.5, 2.1]), 0.35));
    o.push(sub(union![0.1; l.cuboid([0.0, -0.6, 0.9], [0.85, 1.0, 1.0], 0.1), l.cone([0.0, -1.6, 1.8], [0.0, 0.4, 1.8], 0.85, 0.85)], 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.05, -0.62, -0.3], [s * 1.0, -0.62, 1.9], cfg.pick(0.34, 0.46), cfg.pick(0.34, 0.46)), 0.05));
    }
    o.push(add(l.cone([-1.4, -0.65, 2.55], [1.4, -0.65, 2.7], cfg.pick(0.4, 0.5), cfg.pick(0.4, 0.5)), 0.05));
    o.push(add(l.cuboid([0.0, -2.0, 0.05], [1.2, 0.7, 0.35], 0.1), 0.03));
    // the kick
    o.push(sub(Ellipsoid(at(-5.9, -2.6, 3.4), v(2.1, 2.3, 1.7), rot(0.0, -20.0, 35.0)), 0.35));
    for (x, y, r) in [(-7.6, -5.6, 0.8), (-6.2, -7.2, 0.6), (-8.9, -4.0, 0.6), (-5.0, -8.3, 0.5)] {
        o.push(add(boulder(at(x, y, 0.45), v(r, r, 0.8 * r), M3::ID, (100.0 * r - x) as u64), 0.12));
    }
    o
}

/// Slipper with a strap in the frame l: 4 units long, the toe at -y, its sole at z = 0.
fn slipper(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = cfg.pick(0.34, 0.5);
    let mut o = vec![add(union![0.4; l.ell([0.0, -0.95, 0.0], [0.98, 1.2, t]), l.ell([0.0, 0.95, 0.0], [0.8, 1.1, t])], 0.04)];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[0.0, -1.5, 0.3], [s * 0.5, -0.65, 0.85], [s * 0.78, 0.25, 0.2]], &[cfg.pick(0.28, 0.45)]), 0.05));
    }
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 1.1, 0.88);
    for s in [-1.0, 1.0] {
        o.extend(bare_leg([j.hip[s], j.knee[s], j.ankle[s]], v(0.0, 1.0, 0.0), S));
        bare_foot(cfg, &mut o, j.ankle[s], v(0.3 * s, -1.0, -0.55), v(0.0, -0.45, 1.0), s, S * 1.2, 0.0);
        o.extend(bare_arm(cfg, [j.sh[s], j.elbow[s], j.wrist[s]], S * 1.05, 1.0));
    }
    // loincloth: a roll at the waist and the end that hangs over the edge
    let w = j.pelvis + j.rp * (UP * (1.2 * S));
    o.push(add(Ellipsoid(w, v(3.1, 2.5, 0.75) * S, j.rp), 0.12));
    let f = [w + v(0.0, -1.5, 0.0), w + v(0.0, -2.3, -0.9), w + v(0.0, -2.9, -2.3)];
    for x in [-0.45, 0.0, 0.45] {
        o.push(add(curve(&f.map(|q| q + v(x, 0.0, 0.0)), &[0.36, 0.42, cfg.pick(0.34, 0.5)]), 0.08));
    }
    // left fist round the staff, a crooked root
    let (h, r) = (j.hand[1.0], cfg.r_haft(0.45));
    o.push(add(Cone(j.wrist[1.0], h + (j.wrist[1.0] - h).perp(UP) * 0.7, cfg.tip(0.42), cfg.tip(0.42)), 0.15));
    o.extend(grip(cfg, h, UP, (j.elbow[1.0] - h).perp(UP), r, 0.72, 1.0));
    let q = |x: f64, y: f64, z: f64| v(STAFF[0] + x, STAFF[1] + y, H + z);
    let hz = h[2] - H;
    let line = [q(0.3, 0.0, mound(STAFF[0], STAFF[1]) - 0.8), q(-0.1, 0.1, 0.55 * hz), q(0.0, 0.0, hz), q(0.1, 0.0, hz + 1.8), q(0.6, -0.3, hz + 3.2), q(0.1, -0.6, hz + 4.0), q(-0.4, -0.3, hz + 3.4)];
    o.push(add(curve(&line, &[r + 0.12, r, r, r, r + 0.05, r + 0.05, r]), 0.05));
    // right hand: the slipper by its heel, sole to the front
    let h = j.hand[-1.0];
    let up = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0), v(0.0, 1.0, 0.0)]); // toe up, strap behind
    o.extend(slipper(cfg, &Local(h + v(-0.1, -0.35, 1.7), rot(0.0, 10.0, 0.0) * up, 1.0)));
    o.push(add(Cone(j.wrist[-1.0], h, cfg.tip(0.42), 0.5), 0.12));
    o.push(add(Ellipsoid(h + UP * 0.2, v(0.72, 0.62, 0.72), M3::ID), 0.12));
    for x in cfg.choose(vec![-0.55, -0.18, 0.18, 0.55], vec![-0.5, 0.5]) {
        // fingers over the sole, thumb behind
        let r = cfg.pick(0.28, 0.5);
        o.push(add(curve(&[h + v(x, -0.4, 0.1), h + v(x, -0.95, 0.65), h + v(x * 0.9, -0.85, 1.3)], &[r]), 0.06));
    }
    o.push(add(Cone(h + v(0.35, 0.3, 0.2), h + v(0.25, 0.25, 1.1), cfg.pick(0.3, 0.5), cfg.pick(0.28, 0.5)), 0.08));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.chest + j.rc * v(0.0, 0.2, 1.2), l.p(0.0, 0.3, -1.2), 0.85, 0.9), 0.3)];
    o.extend(face(cfg, &l, Mouth::Purse, (-0.12, 0.05), (0.7, 0.55), 0.7));
    for s in [-1.0, 1.0] {
        // bushy brows drawn down over the nose
        let brow = [[s * 0.18, -2.15, 0.35], [s * 0.7, -2.2, 0.66], [s * 1.3, -1.85, 0.95], [s * 1.75, -1.5, 0.9]];
        o.push(add(l.tube(&brow, &[cfg.pick(0.3, 0.4), 0.36, cfg.pick(0.26, 0.4)]), 0.08));
        // large ears, and what hair there is over them
        o.push(add(l.ell_r([s * 2.25, 0.3, 0.05], [cfg.pick(0.34, 0.5), 0.75, 1.05], rot(-14.0, 0.0, s * 28.0)), 0.12));
        o.extend(lock(cfg, &l, &[[s * 1.55, 0.9, 0.9], [s * 2.1, 1.4, -0.1], [s * 2.25, 1.5, -1.5], [s * 2.5, 1.2, -2.6]], [0.0, 1.0, 0.0], 0.5, 4, (0.34, 0.27), 0.1));
        // moustache
        o.extend(lock(cfg, &l, &[[s * 0.2, -2.25, -0.98], [s * 1.0, -2.1, -1.35], [s * 1.5, -1.9, -2.4]], [0.0, 0.0, 1.0], 0.2, 2, (0.32, 0.27), 0.08));
    }
    o.push(add(l.ell([0.0, 1.2, 0.0], [1.75, 1.15, 1.5]), 0.2));
    // wrinkles over the forehead
    if !cfg.fdm {
        for z in [1.15, 1.6] {
            o.push(sub(l.tube(&linspace(-0.9, 0.9, 7).map(|x| [x, -1.88 + 0.32 * x * x - 0.62 * (z - 1.0), z + 0.08 * (5.0 * x).cos()]).collect::<Vec<_>>(), &[0.09]), 0.04));
        }
    }
    // a beard down to his lap
    o.push(add(l.ell([0.0, -1.3, -2.3], [1.35, 0.8, 1.0]), 0.25));
    for x in [-1.15, -0.55, 0.0, 0.55, 1.15_f64] {
        let end = -6.6 + 1.1 * x.abs();
        o.extend(lock(cfg, &l, &[[x, -1.65, -1.75], [x * 1.1, -2.2, -3.2], [x * 0.85, -2.0, -4.8], [x * 0.5, -2.3, end]], [1.0, 0.0, 0.0], 0.38, 3, (0.36, 0.28), 0.12));
    }
    o
}

/// Offering on a leaf: three bananas and an egg. And the ants, who have come out to look at the damage.
fn offering(cfg: &Cfg) -> Vec<Op> {
    let c = at(6.4, -7.0, 0.6);
    let mut o = vec![add(Ellipsoid(c, v(2.6, 1.9, cfg.pick(0.45, 0.6)), rot(0.0, 0.0, 30.0)), 0.06)];
    for i in 0..3 {
        let d = v(0.0, 0.62 * i as f64 - 0.7, 0.0);
        o.push(add(curve(&[c + d + v(-1.4, 0.2, 0.75), c + d + v(-0.4, -0.35, 0.65), c + d + v(0.7, -0.2, 0.75), c + d + v(1.4, 0.35, 1.2)], &[cfg.pick(0.3, 0.45), 0.5, 0.5, cfg.pick(0.27, 0.45)]), 0.04));
    }
    o.push(add(Ellipsoid(c + v(0.6, 1.25, 0.7), v(0.7, 0.55, 0.55), M3::ID), 0.04));
    for (x, y, a) in [(-3.6, -4.8, 40.0), (-4.4, -0.2, 120.0), (-2.6, -6.4, -20.0), (-6.9, 0.6, 80.0)] {
        let l = Local(at(x, y, mound(x, y).max(0.55) + 0.32), rot(0.0, 0.0, a), 1.0);
        o.push(add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, -1.3], 0.3, 0.4), 0.05)); // stands on uneven ground
        for (y, r) in [(-0.62, 0.32), (0.0, 0.3), (0.62, 0.4)] {
            o.push(add(l.sphere([0.0, y, 0.0], cfg.pick(r, r + 0.1)), 0.06));
        }
        for s in [-1.0, 1.0] {
            for y in [-0.3, 0.3] {
                o.push(add(l.cone([0.0, 0.0, 0.0], [s * 0.75, 2.0 * y, -0.5], cfg.pick(0.22, 0.4), cfg.pick(0.2, 0.4)), 0.03));
            }
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = home(cfg);
    ops.extend(offering(cfg));
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    figure(finish(cfg, field(cfg, &ops, 0.1), DIAM)?, &[("top", j.crown[2] - H)])
}
