//! The stalking lion (`detailed/lion.py`), which other great cats with their own heads are built on.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, rot, v};
use crate::kits::bones::bezier_tube;
use crate::kits::fur::catmull;
use crate::kits::place::frame;
use crate::kits::quadruped::{Stance, foreleg, front_of, hindleg, lion_stance, seg_ell, wolf_paw};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

/// The lion is modeled at 25 mm and scaled up to its 50 mm base.
pub const SCALE: f64 = 1.9;

const TAIL: [V3; 9] = [
    v(0.0, 7.3, 8.5),
    v(0.15, 8.7, 7.2),
    v(0.45, 9.7, 4.9),
    v(1.0, 10.1, 2.6),
    v(2.2, 9.9, 0.95),
    v(3.9, 9.0, 0.75),
    v(5.3, 7.6, 0.95),
    v(6.0, 6.5, 1.6),
    v(6.1, 5.8, 2.3),
];

/// Lion stalking over a rocky ledge, a forepaw raised, on the top of a 50 mm base (without the base), and the height of
/// its shoulder blades. `head(cfg, center, frame)`: the ops of the head's body and those laid over its coat. `head_r`:
/// how the head is turned.
pub fn stalking(cfg: &Cfg, seed: u64, head_r: M3, head: impl Fn(&Cfg, V3, M3) -> (Vec<Op>, Vec<Op>)) -> Result<(Manifold, f64)> {
    let cfg = &cfg.before_scaling(SCALE);
    let (_, h, _) = base_dims(25.0);
    let g = h + 0.15;
    let s = lion_stance(g);
    let hc = s.head;
    let (mut ops, mut det) = body(cfg, &s, g, None);
    // tail, tapering to the ground and lifting into a tuft scored into strands
    let (tail, tu) = catmull(&TAIL.map(|q| q + UP * g), 200);
    let r = |i: usize| cfg.r_haft(0.62 - 0.3 * tu[i]);
    ops.extend((1..tail.len()).map(|i| add(Cone(tail[i - 1], tail[i], r(i - 1), r(i)), if i > 1 { 0.15 } else { 0.6 })));
    let ta = (tail[199] - tail[194]).unit();
    let tc = tail[199] + ta * 0.35;
    let tr = frame(ta, UP);
    ops.push(add(Ellipsoid(tc, v(0.6, 0.55, 1.05), tr), 0.25));
    ops.push(add(Cone(tc + ta * 0.4, tc + ta * 1.45, 0.42, cfg.r_haft(0.12)), 0.3));
    if !cfg.fdm {
        for k in 0..7 {
            let a = 2.0 * PI * k as f64 / 7.0 + 0.3;
            let o = tr * v(a.cos(), a.sin(), 0.0);
            det.push(sub(Cone(tc - ta * 0.75 + o * 0.52, tc + ta * 1.2 + o * 0.3, 0.06, 0.04), 0.03));
        }
    }
    let (head_body, head_det) = head(cfg, hc, head_r);
    ops.extend(head_body);
    // mane: masses round the head and over the shoulders, hanging under the chest
    let p = |x: f64, y: f64, z: f64| hc + head_r * v(x, y, z);
    ops.extend([
        add(Ellipsoid(p(0.0, 1.4, 0.1), v(2.9, 2.6, 2.7), head_r), 0.8),
        add(Ellipsoid(p(0.0, 2.6, -0.5), v(2.6, 2.4, 2.4), head_r), 0.8),
        add(Ellipsoid(v(0.0, -4.0, g + 8.3), v(2.4, 2.4, 2.5), M3::ID), 0.8),
        add(Ellipsoid(v(0.0, -3.2, g + 6.2), v(1.5, 2.6, 1.2), M3::ID), 0.7),
    ]);
    let mut f = Field::from_ops(&ops, cfg.vox(cfg.pick(0.08, 0.09)), 1.4);
    let (nw, na, nc) = (Noise3::new(1.3, seed + 7), Noise3::new(0.8, seed + 8), Noise3::new(2.2, seed + 9));
    f.map(|p, d| {
        let [x, y, z] = p.0;
        if d.abs() >= 0.6 || y >= -1.0 || y <= -7.0 || z <= g + 5.0 {
            return d;
        }
        let (dx, dz) = (x - hc[0], z - hc[2] - 0.3);
        // the locks run round the head and wander back along the neck, in deeper and shallower clumps
        let ph = 11.0 * dz.atan2(dx) + 0.55 * (y - hc[1]) + 3.2 * nw.at(p);
        let amp = 0.1 + 0.07 * na.at(p);
        let clump = 0.06 * nc.at(v(x * 0.8, y * 0.4, z * 0.8));
        let up = |t: f64| t.clamp(0.0, 1.0);
        let fade = up((-1.0 - y) / 1.4) * up((y + 7.0) / 0.8) * up(z - (g + 5.0));
        d + (amp * ph.sin() + 0.04 * (2.3 * ph + 1.7).sin() - clump) * up(dz.hypot(dx) / 2.6) * fade
    });
    // pointed lock ends breaking the mane's outline
    let mut rng = Rng::new(seed + 3);
    let o = p(0.0, 1.5, 0.0);
    for k in 0..18 {
        let a = (-160.0 + 340.0 * k as f64 / 17.0 + rng.uniform(-8.0, 8.0)).to_radians();
        let d = head_r * v(a.cos(), 0.15, a.sin());
        let Some(q) = f.surface_point(o, d.unit(), 5.0).filter(|q| q[2] >= g + 4.6) else {
            continue;
        };
        let n = (q - o).unit();
        let flow = (v(0.0, 1.0, -0.45) + d * 0.2 + rng.normal3(0.0, 0.1)).unit();
        let flow = (flow - n * flow.dot(n) + n * 0.18).unit();
        det.push(add(Cone(q - n * 0.35, q + flow * rng.uniform(0.8, 1.3), 0.36, cfg.r_feature(0.06)), 0.3));
    }
    sleek_coat(cfg, &mut f, seed);
    det.iter().chain(&head_det).for_each(|op| f.apply_op(op));
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    let top = f.surface_point(v(-1.25, -2.85, g + 10.0), UP, 4.0).ok_or("no shoulder")?;
    let mut ledge = Field::from_ops(&rocky_ledge(cfg, h, seed), cfg.vox(0.08), 0.6);
    ledge.map(|p, d| d.max(h - 0.6 - p[2]));
    let fig = ledge.to_solid()?.union(&f.to_solid()?).scale(SCALE, SCALE, SCALE);
    Ok((fig.translate(0.0, 0.0, base_dims(50.0).1 - SCALE * h), (top[2] - h) * SCALE))
}

/// Trunk, neck, legs and paws of a stalking great cat (25 mm frame): the ops of the body and those laid over its coat.
/// `belly`: applied after the trunk.
pub fn body(cfg: &Cfg, s: &Stance, g: f64, belly: Option<Op>) -> (Vec<Op>, Vec<Op>) {
    // deep chest, slim loin, rump
    let mut ops = vec![
        add(Ellipsoid(v(0.0, -1.0, g + 8.5), v(2.25, 3.6, 2.4), rot(-3.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(v(0.0, -3.6, g + 7.8), v(1.9, 1.7, 2.2), M3::ID), 0.9),
        add(Ellipsoid(v(0.0, -4.5, g + 8.4), v(1.4, 1.1, 1.5), M3::ID), 0.6),
        add(Ellipsoid(v(0.0, 2.6, g + 8.9), v(1.75, 2.6, 1.75), M3::ID), 0.9),
        add(Ellipsoid(v(0.0, 5.6, g + 9.0), v(2.0, 2.0, 1.9), rot(-8.0, 0.0, 0.0)), 0.9),
    ];
    ops.extend(belly);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.4, -3.0, g + 9.4), v(0.8, 1.5, 1.8), rot(-30.0, sx * 10.0, 0.0)), 1.0)); // shoulder blade
        ops.push(add(Ellipsoid(v(sx * 1.15, -2.9, g + 10.3), v(0.55, 1.1, 0.4), rot(-20.0, 0.0, 0.0)), 0.9)); // its tip, standing up
        ops.push(add(Ellipsoid(v(sx * 1.75, -3.3, g + 7.2), v(0.9, 1.3, 1.7), rot(20.0, 0.0, 0.0)), 0.6)); // deltoid
        ops.push(add(Ellipsoid(v(sx * 1.45, 5.2, g + 7.2), v(1.15, 2.4, 2.4), rot(22.0, 0.0, 0.0)), 0.8)); // haunch
    }
    ops.push(add(Cone(v(0.0, -3.8, g + 9.2), v(0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8)); // neck
    ops.push(add(Ellipsoid(v(0.1, -5.0, g + 8.7), v(1.6, 1.6, 1.5), M3::ID), 0.7));
    for j in [s.rf, s.lf] {
        ops.extend(foreleg(cfg, &j));
        let [_, el, wr, _] = j;
        let f = front_of(el, wr);
        ops.push(add(seg_ell(el, wr, 0.3, v(1.0, 1.05, 1.5), f * 0.15, f), 0.4));
        ops.push(add(Cone(el, wr, 0.95, 0.72), 0.35));
    }
    for j in [s.lh, s.rh] {
        ops.extend(hindleg(cfg, &j));
        ops.push(add(seg_ell(j[0], j[1], 0.55, v(1.15, 1.3, 1.8), V3::default(), v(0.0, -1.0, 0.0)), 0.6));
    }
    let mut det = Vec::new();
    let mut paw = |ops: &mut Vec<Op>, c: V3, f: V3, u: V3, front: bool, side: f64, scale: f64| {
        let (b, d) = wolf_paw(cfg, c, f, u, scale, front, side, front && side > 0.0);
        ops.extend(b);
        det.extend(d);
    };
    let ahead = v(0.0, -1.0, 0.0);
    let ground = |q: V3| v(q[0], q[1] - 0.2, g - 0.1);
    paw(&mut ops, ground(s.rf[3]), ahead, UP, true, -1.0, 1.2);
    paw(&mut ops, ground(s.lh[3]), ahead, UP, false, 1.0, 1.1);
    paw(&mut ops, ground(s.rh[3]), ahead, UP, false, -1.0, 1.1);
    paw(&mut ops, s.lf[3] + v(0.0, 0.45, -0.35), v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34), true, 1.0, 1.15);
    (ops, det)
}

/// Short, sleek coat: fine streaks (resin) over a faint ripple.
pub fn sleek_coat(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (n1, n2) = (Noise3::new(1.6, seed), Noise3::new(0.45, seed + 1));
    f.map(|p, d| {
        if d.abs() >= 0.5 {
            return d;
        }
        let streak = |p: V3| 0.008 * (26.0 * (p[0] * 0.55 + p[2] * 0.85) + 2.5 * n2.at(v(p[0], p[1] * 0.3, p[2]))).sin();
        d + cfg.pick(0.035, 0.05) * n1.at(p) + if cfg.fdm { 0.0 } else { streak(p) }
    });
}

/// Three tufts of long grass (25 mm frame; h: top of the base).
pub fn grass(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let mut ops = Vec::new();
    let mut rng = Rng::new(seed);
    for (cx, cy) in [(7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)] {
        for _ in 0..9 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p = v(cx + r * a.cos(), cy + r * a.sin(), h - 0.2);
            let lean = rng.uniform(20.0, 45.0).to_radians();
            let l = rng.uniform(1.1, 1.8);
            let d = v(a.cos() * lean.sin(), a.sin() * lean.sin(), lean.cos());
            ops.extend(bezier_tube(p, p + UP * (l * 0.55) + d * l * 0.15, p + d * l, cfg.r_feature(0.3), cfg.r_feature(0.2), 4, 0.05));
        }
    }
    ops
}

/// A faceted boulder with cracks and chips, a gnawed bone, grass and pebbles.
fn rocky_ledge(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let c = v(-6.6, 6.2, h + 0.4);
    let mut ops = vec![
        add(Ellipsoid(c, v(3.2, 2.4, 2.0), rot(0.0, 8.0, 30.0)), 0.0),
        add(Ellipsoid(v(-8.2, 3.6, h + 0.2), v(1.6, 1.3, 1.1), rot(0.0, -10.0, 60.0)), 0.3),
    ];
    // flat facets: each a plane at that distance from the boulder's center
    for (n, dist) in [
        (v(0.15, 0.1, 1.0), 1.55),
        (v(0.85, -0.2, 0.55), 1.9),
        (v(-0.7, 0.45, 0.6), 2.0),
        (v(0.2, 0.9, 0.5), 1.7),
        (v(0.45, -0.85, 0.35), 1.8),
        (v(-0.85, -0.3, 0.4), 2.1),
    ] {
        let n = n.unit();
        ops.push(sub(Cuboid(c + n * (dist + 4.0), v(6.0, 6.0, 4.0), 0.0, frame(n, UP)), 0.12));
    }
    ops.push(sub(Cone(v(-9.2, 5.2, h + 2.4), v(-6.0, 7.6, h + 2.3), 0.12, 0.12), 0.04));
    ops.push(sub(Cone(v(-6.0, 7.6, h + 2.3), v(-4.4, 8.4, h + 0.6), 0.1, 0.1), 0.04));
    for (x, y, r, a) in [(-3.8, 7.4, 0.45, 20.0), (-4.2, 8.3, 0.32, 70.0), (-9.3, 2.0, 0.38, 40.0), (-2.9, 6.0, 0.3, 0.0)] {
        ops.push(add(Cuboid(v(x, y, h + r * 0.4), v(r, r * 0.75, r * 0.55), r * 0.2, rot(8.0, -6.0, a)), 0.08)); // chips
    }
    ops.extend(litter(cfg, h, seed));
    ops
}

/// A gnawed bone, grass and pebbles (25 mm frame; h: top of the base).
pub fn litter(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let mut ops = Vec::new();
    let (bc, ba) = (v(-6.2, -6.6, h + 0.55), v(1.0, -0.5, 0.0).unit());
    ops.push(add(Cone(bc - ba * 1.8, bc + ba * 1.8, cfg.r_haft(0.36), cfg.r_haft(0.32)), 0.1));
    for e in [-1.0, 1.0] {
        for o in [-1.0, 1.0] {
            ops.push(add(Sphere(bc + ba * e * 1.9 + v(-ba[1], ba[0], 0.0) * o * 0.3, cfg.r_haft(0.42)), 0.15));
        }
    }
    ops.extend(grass(cfg, h, seed));
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)] {
        ops.push(add(Ellipsoid(v(x, y, h), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    ops
}
