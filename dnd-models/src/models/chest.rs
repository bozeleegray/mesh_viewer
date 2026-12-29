//! `chest` (1x1): a rat has moved into an open treasure chest and made itself king of it. It sits on the hoard with a
//! crown over one ear, a fur collar and a goblet raised, one paw on a coin. In front a guard with a thimble for a helmet, a
//! needle for a spear and a coin for a shield, and a subject that bows over the cheese it has brought. The thief has gone:
//! the pick has broken off in the lock, and the bag stands full beside the chest.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::place::{Disc, Local, frame};
use crate::kits::village::{at, bx, chain, cyl, cyl_x, cylinder, diff, hull_points, place, prism_on, relief_slab, solid, sphere, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Displace, Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Half length, half depth and height of the chest, thickness of its walls. The chest and all that is in it are built in
/// its own frame: the middle of its foot at the origin, its front toward -Y.
const HL: f64 = 6.0;
const HW: f64 = 3.8;
const H: f64 = 5.2;
const WALL: f64 = 1.1;
/// Middle of the iron bands.
const BAND: f64 = HL - 1.6;
/// Angle of the open lid.
const OPEN: f64 = 100.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut chest = vec![body(cfg), lid(cfg), actor(cfg, &king(cfg))];
    chest.extend(hoard(cfg));
    let chest = union(&chest).rotate(0.0, 0.0, -6.0).translate(0.2, 1.2, PH);
    let mut parts = vec![floor(), chest, actor(cfg, &guard(cfg)), actor(cfg, &subject(cfg)), actor(cfg, &bag(cfg)), cheese(cfg)];
    parts.extend(on_the_floor(cfg));
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

fn actor(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.5))
}

/// The plate with the joints of flagstones.
fn floor() -> Manifold {
    let joint = |x0: f64, x1: f64, y0: f64, y1: f64| bx(x0 - 0.25, x1 + 0.25, y0 - 0.25, y1 + 0.25, PH - 0.3, PH + 1.0);
    let e = 0.5 * S + 1.0;
    let rows = [-e, -5.6, 1.6, 7.4, e];
    let mut joints: Vec<Manifold> = rows[1..4].iter().map(|&y| joint(-e, e, y, y)).collect();
    for (i, xs) in [[-6.8, 1.2], [-9.0, 8.8], [-7.6, 9.4], [-3.4, 5.0]].into_iter().enumerate() {
        joints.extend(xs.map(|x| joint(x, x, rows[i], rows[i + 1])));
    }
    diff(&plate(S, S), &joints)
}

/// Boards, bands, corner irons, handles and the lock with the broken pick in it.
fn body(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(48);
    // the foot reaches into the joints of the floor
    let block = bx(-HL, HL, -HW, HW, -0.4, H);
    let d = 0.25;
    let grooves = [1.75, 3.45].map(|z| {
        &bx(-HL - 1.0, HL + 1.0, -HW - 1.0, HW + 1.0, z - 0.15, z + 0.15) - &bx(-HL + d, HL - d, -HW + d, HW - d, z - 1.0, z + 1.0)
    });
    let mut parts = vec![diff(&block, &grooves)];
    parts.extend([-BAND, BAND].map(|x| bx(x - 0.6, x + 0.6, -HW - 0.35, HW + 0.35, -0.4, H)));
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let c = v(sx * (HL - 0.35), sy * (HW - 0.35), 0.0);
            parts.push(bx(c[0] - 0.65, c[0] + 0.65, c[1] - 0.65, c[1] + 0.65, -0.4, 1.2));
        }
        // handle, and the hinge behind the band
        let (x0, x1) = (sx * HL - 0.4, sx * HL + 0.4);
        parts.push(&cyl_x(0.0, 3.4, 1.4, x0, x1, seg) - &cyl_x(0.0, 3.3, 0.65, x0 - 1.0, x1 + 1.0, seg));
        parts.push(cyl_x(HW, H - 0.3, 0.8, sx * BAND - 0.9, sx * BAND + 0.9, seg));
        if !cfg.fdm {
            parts.extend([0.8, 2.6, 4.3].map(|z| at(&sphere(0.36, 16), v(sx * BAND, -HW - 0.33, z))));
        }
    }
    let lock = bx(-1.2, 1.2, -HW - 0.5, -HW + 0.1, H - 3.0, H - 0.4);
    let hole = union(&[
        at(&cylinder(1.0, 0.42, 0.42, 20).rotate(90.0, 0.0, 0.0), v(0.0, -HW - 0.1, 3.75)),
        bx(-0.22, 0.22, -HW - 1.0, -HW - 0.1, 2.75, 3.75),
    ]);
    parts.push(diff(&lock, &[hole]));
    // stub of the pick
    parts.push(chain(&[v(0.0, -HW, 3.75), v(0.15, -HW - 1.6, 3.6)], &[cfg.r_feature(0.3)], 12));
    let (x, y) = (HL - WALL, HW - WALL);
    diff(&union(&parts), &[bx(-x, x, -y, y, 4.0, H + 1.0)])
}

/// The lid, thrown back: shell of half a barrel with the bands and the hasp.
fn lid(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(64);
    let mut parts = vec![cyl_x(0.0, H, HW, -HL, HL, seg)];
    let boards: Vec<Manifold> = [35.0, 72.0, 108.0, 145.0]
        .into_iter()
        .map(|a: f64| {
            let (s, c) = a.to_radians().sin_cos();
            bx(-HL - 1.0, HL + 1.0, -0.2, 0.2, -0.2, 0.2).rotate(45.0 + a, 0.0, 0.0).translate(0.0, HW * c, H + HW * s)
        })
        .collect();
    parts[0] = diff(&parts[0], &boards);
    parts.extend([-BAND, BAND].map(|x| cyl_x(0.0, H, HW + 0.35, x - 0.6, x + 0.6, seg)));
    parts.push(bx(-0.8, 0.8, -HW - 0.45, -HW + 0.6, H - 0.5, H + 1.5));
    let half = &union(&parts) ^ &bx(-9.0, 9.0, -9.0, 9.0, H, H + 9.0);
    let inside = cyl_x(0.0, H, HW - WALL, -HL + WALL, HL - WALL, seg);
    // turned about the hinge, and set a little into the back wall
    diff(&half, &[inside]).translate(0.0, -HW, -H).rotate(-OPEN, 0.0, 0.0).translate(0.0, HW - 0.7, H - 0.5)
}

/// Height of the gold: a heap, highest at the back.
fn heap(x: f64, y: f64) -> f64 {
    4.8 + 1.7 * (1.0 - (x / 5.2).powi(2)).max(0.0) * (0.35 + 0.12 * (y + 2.7)).clamp(0.3, 1.0)
}

/// A plain coin with its middle at p and its face toward n.
fn coin(cfg: &Cfg, p: V3, n: V3) -> Manifold {
    let t = cfg.pick(0.62, 1.0);
    let m = cylinder(t, 0.85, 0.85, cfg.seg(24)).translate(0.0, 0.0, -0.5 * t);
    place(&m, frame(n, v(0.0, 1.0, 0.0)), p)
}

/// Coins, a string of pearls over the rim, a cut stone and a dagger.
fn hoard(cfg: &Cfg) -> Vec<Manifold> {
    let mut rng = Rng::new(2362);
    let n = Noise2::new(1.3, 5);
    let xs: Vec<f64> = linspace(-HL + WALL - 0.15, HL - WALL + 0.15, 60).collect();
    let ys: Vec<f64> = linspace(-HW + WALL - 0.15, HW - WALL + 0.15, 34).collect();
    let mut out = vec![relief_slab(&xs, &ys, 3.7, |x, y| heap(x, y) + (0.15 * n.at(x, y)).clamp(-0.2, 0.2))];
    for _ in 0..cfg.choose(64, 26) {
        let (x, y) = (rng.uniform(-4.2, 4.2), rng.uniform(-2.3, 2.2));
        let (tx, ty) = (rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4));
        let slope = [heap(x + 0.1, y) - heap(x - 0.1, y), heap(x, y + 0.1) - heap(x, y - 0.1)].map(|d| d / 0.2);
        out.push(coin(cfg, v(x, y, heap(x, y) + 0.1), v(tx - slope[0], ty - slope[1], 1.0)));
    }
    // pearls: from the heap over the front rim and down between lock and band
    let r = cfg.pick(0.42, 0.55);
    let line = [v(1.5, -1.9, 5.75), v(2.1, -3.0, 5.65), v(2.3, -4.0, 5.3), v(2.4, -4.05, 3.9), v(2.6, -4.05, 2.7), v(3.0, -4.05, 2.5)];
    for w in line.windows(2) {
        let k = ((w[1] - w[0]).len() / (1.5 * r)).ceil() as usize;
        out.extend((0..k).map(|i| at(&sphere(r, cfg.seg(20)), w[0].lerp(w[1], i as f64 / k as f64))));
    }
    // a cut stone, half sunk in the gold
    let stone = v(4.0, -1.5, 5.5);
    let mut pts = vec![stone - v(0.0, 0.0, 1.2)];
    for i in 0..6 {
        let (s, c) = (60.0 * f64::from(i)).to_radians().sin_cos();
        pts.extend([stone + v(c, s, 0.0), stone + v(0.6 * c, 0.6 * s, 0.6)]);
    }
    out.push(hull_points(&pts));
    // dagger, thrust into the heap
    let up = v(0.32, 0.05, 0.95).unit();
    let across = v(up[2], 0.0, -up[0]).unit();
    let p = v(3.7, 1.5, 4.6);
    let q = |k: f64| p + up * k;
    let (flat, side) = (across * 0.75, across.cross(up).unit() * cfg.pick(0.36, 0.55));
    let blade: Vec<V3> = [q(0.0), q(2.7)].into_iter().flat_map(|c| [c + flat, c - flat, c + side, c - side]).collect();
    out.push(hull_points(&blade));
    let seg = cfg.seg(16);
    out.push(chain(&[q(2.7) - across * 1.5 + up * 0.25, q(2.7), q(2.7) + across * 1.5 + up * 0.25], &[0.5], seg));
    out.push(chain(&[q(2.7), q(4.9)], &[0.55, 0.5], seg));
    out.push(at(&sphere(0.75, cfg.seg(24)), q(5.2)));
    out
}

/// Head of a rat. In its frame the skull is 1.6 wide and the snout points toward -Y; `ear` is the distance of the ears
/// from the middle.
fn head(cfg: &Cfg, h: &Local, ear: f64) -> Vec<Op> {
    let mm = |r: f64| r / h.s; // a length that does not grow with the head
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [0.8, 0.95, 0.75]), 0.25),
        add(h.cone([0.0, -0.55, -0.1], [0.0, -1.45, -0.32], 0.56, 0.35), 0.15),
        add(h.cone([0.0, -1.3, -0.5], [0.0, -1.42, -0.92], mm(cfg.r_feature(0.3)), mm(cfg.r_feature(0.3))), 0.04), // teeth
        add(h.sphere([0.0, -1.65, -0.25], mm(cfg.pick(0.32, 0.5)).max(0.24)), 0.04),
    ];
    let thin = mm(cfg.pick(0.42, 0.55));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.5 * s, -0.66, 0.3], mm(cfg.pick(0.27, 0.36)).max(0.22)), 0.03));
        o.push(add(h.ell([ear * s, 0.35, 0.45], [0.7, thin, 0.7]), 0.08));
        if !cfg.fdm {
            // hollow of the ear: 0.2 mm deep
            o.push(sub(h.ell([(ear + 0.12) * s, 0.35 - thin, 0.5], [0.4, mm(0.2), 0.42]), 0.05));
        }
    }
    o
}

/// Large coin with a rim and a rat's head on it, its middle at c and its face toward n.
fn great_coin(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let m = frame(n, v(0.0, 0.0, 1.0)); // second axis up
    let n = m.0[2];
    let half = cfg.pick(0.42, 0.55);
    let mut o = vec![add(Disc::new(c - n * half, c + n * half, r, r), 0.0)];
    if !cfg.fdm {
        o.push(sub(Disc { a: c + n * (half - 0.16), b: c + n * (half + 1.0), ra: r - 0.36, rb: r - 0.36, ease: 0.03 }, 0.03));
        for (x, y, r) in [(0.0, -0.15, 0.48), (0.45, 0.35, 0.3), (-0.45, 0.35, 0.3)] {
            let p = c + m.0[0] * x + m.0[1] * y;
            o.push(add(Disc { a: p, b: p + n * half, ra: r, rb: r, ease: 0.05 }, 0.03));
        }
    }
    o
}

/// Three toes from the end of a foot.
fn toes(cfg: &Cfg, k: &Local, from: [f64; 3], long: f64) -> Vec<Op> {
    let (r, spread) = (cfg.r_feature(0.3) / k.s, cfg.pick(0.46, 0.45));
    cfg.choose(vec![-1.0, 0.0, 1.0], vec![-1.0, 1.0])
        .into_iter()
        .map(|x| add(k.cone(from, [from[0] + spread * x, from[1] - long + 0.12 * f64::abs(x), from[2] - 0.05], r, r), 0.05))
        .collect()
}

/// Relief of a coat; FDM leaves it out.
fn fur(cfg: &Cfg, seed: u64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let n = std::sync::Arc::new(Noise3::new(0.7, seed));
    let amp = cfg.pick(0.12, 0.0);
    move |p: V3| amp * n.at(v(1.6 * p[0], 1.6 * p[1], 0.55 * p[2]))
}

/// The king on the heap (frame of the chest), turned a little toward the subject.
fn king(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-0.2, 0.8, 5.85), rot(0.0, 0.0, -12.0), 1.1);
    let coat = fur(cfg, 3);
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.0, 1.5], [1.7, 1.5, 1.65]), coat.clone(), 0.15), 0.0),
        add(Displace(k.ell([0.0, 0.1, 3.0], [1.15, 1.05, 1.2]), coat, 0.15), 0.5),
    ];
    let h = Local::new(k.p(0.0, -0.35, 4.55), k.r * rot(-6.0, 0.0, 0.0), 1.3 * k.s);
    o.extend(head(cfg, &h, 1.05));
    // fur collar
    o.push(add(Ring(k.p(0.0, -0.05, 3.65), k.dir(0.0, -0.15, 1.0), 1.0 * k.s, 0.42 * k.s), 0.05));

    // legs stretched out over the gold
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.15 * s, -0.7, 0.85], [0.75, 1.0, 0.8]), 0.2));
        o.push(add(k.cone([1.1 * s, -1.1, 0.4], [1.3 * s, -2.4, 0.15], 0.45, 0.4), 0.15));
        o.extend(toes(cfg, &k, [1.3 * s, -2.4, 0.15], 0.75));
    }

    // left paw on a coin that stands beside the knee
    o.extend(great_coin(cfg, k.p(2.2, -1.0, 1.1), k.dir(0.25, -1.0, 0.12), 1.4));
    o.push(add(k.cone([0.95, -0.1, 3.3], [1.95, 0.1, 2.75], 0.55, 0.42), 0.2));
    o.push(add(k.cone([1.95, 0.1, 2.75], [2.15, -0.8, 2.5], 0.42, 0.38), 0.08));
    o.push(add(k.ell([2.15, -0.95, 2.45], [0.5, 0.5, 0.35]), 0.08));

    // right paw with the goblet
    let (x, y) = (-2.55, -1.35);
    o.push(add(k.cone([-0.95, -0.1, 3.3], [-2.0, -0.4, 2.75], 0.55, 0.42), 0.2));
    o.push(add(k.cone([-2.0, -0.4, 2.75], [x, y + 0.2, 3.45], 0.42, 0.38), 0.08));
    let stem = cfg.r_haft(0.45) / k.s;
    o.push(add(k.disc([x, y, 2.7], [x, y, 3.1], 0.8, 0.5, 0.05), 0.0));
    o.push(add(k.cone([x, y, 2.9], [x, y, 4.1], stem, stem), 0.08));
    o.push(add(k.sphere([x, y + 0.08, 3.5], 0.55), 0.06)); // the paw round the stem
    o.push(add(k.disc([x, y, 3.95], [x, y, 5.15], 0.55, 0.95, 0.05), 0.05));
    o.push(sub(k.ell([x, y, 5.2], [0.4, 0.4, 0.4]), 0.04));

    // crown, over the left ear
    let c = Local::new(h.p(0.12, 0.1, 0.56), h.r * rot(-6.0, 14.0, 0.0), h.s);
    o.push(add(c.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.55], 0.8, 0.86, 0.03), 0.0));
    let points = cfg.choose(5, 4);
    let r = cfg.r_feature(0.34) / c.s;
    for i in 0..points {
        let (s, co) = (360.0 / f64::from(points) * f64::from(i) - 90.0).to_radians().sin_cos();
        o.push(add(c.cone([0.58 * co, 0.58 * s, 0.4], [0.68 * co, 0.68 * s, 1.1], r, r), 0.03));
        o.push(add(c.sphere([0.86 * co, 0.86 * s, 0.28], cfg.pick(0.22, 0.3)), 0.02)); // stones
    }

    // tail: round the heap, over the front rim and down beside the lock
    let tail = [
        v(-0.3, 2.0, 6.6),
        v(-1.7, 2.2, 6.4),
        v(-3.0, 1.2, 6.1),
        v(-3.2, -0.6, 5.75),
        v(-2.7, -2.4, 5.65),
        v(-2.5, -3.75, 5.5),
        v(-2.4, -4.1, 4.5),
        v(-2.7, -4.05, 3.3),
        v(-2.3, -4.05, 2.2),
        v(-1.7, -4.05, 2.0),
    ];
    let thick = [0.65, 0.62, 0.6, 0.57, 0.54, 0.52, 0.5, 0.48, 0.46, 0.45].map(|r| cfg.r_haft(r));
    o.push(add(crate::kits::sculpt::vine(&tail, &thick), 0.1));
    o
}

/// The guard in front of the chest.
fn guard(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(4.9, -7.2, PH), rot(0.0, 0.0, -18.0), 1.0);
    let coat = fur(cfg, 8);
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.1, 1.9], [1.1, 1.0, 1.3]), coat.clone(), 0.15), 0.0),
        add(Displace(k.ell([0.0, 0.0, 3.2], [0.9, 0.8, 1.0]), coat, 0.15), 0.4),
    ];
    let h = Local::new(k.p(0.0, -0.3, 4.5), k.r, 1.0);
    o.extend(head(cfg, &h, 1.2));
    // thimble
    let (z0, z1) = (0.62, 1.95);
    o.push(add(h.disc([0.0, 0.08, z0], [0.0, 0.22, z1], 0.96, 0.72, 0.12), 0.0));
    o.push(add(Ring(h.p(0.0, 0.08, z0 + 0.1), h.dir(0.0, 0.1, 1.0), 0.88, 0.32), 0.02));
    if !cfg.fdm {
        for (row, z) in [z0 + 0.55, z0 + 0.95].into_iter().enumerate() {
            let r = 0.96 - 0.24 * (z - z0) / (z1 - z0);
            for i in 0..8 {
                let (s, c) = (45.0 * (f64::from(i) + 0.5 * row as f64)).to_radians().sin_cos();
                let y = 0.08 + 0.1 * (z - z0);
                o.push(sub(h.sphere([(r + 0.08) * c, y + (r + 0.08) * s, z], 0.2), 0.02));
            }
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.75 * s, 0.0, 1.1], [0.6, 0.75, 0.9]), 0.2));
        o.push(add(k.cone([0.85 * s, 0.3, 0.38], [0.95 * s, -1.05, 0.34], 0.45, 0.4), 0.15));
        o.extend(toes(cfg, &k, [0.95 * s, -1.05, 0.34], 0.7));
    }
    // right paw: the needle, its eye on the ground
    let (x, y) = (-2.3, -0.5);
    let thick = cfg.r_haft(0.45);
    o.push(add(k.cone([-0.7, -0.05, 3.6], [-1.5, 0.1, 2.9], 0.48, 0.42), 0.15));
    o.push(add(k.cone([-1.5, 0.1, 2.9], [x, y, 3.3], 0.42, 0.4), 0.08));
    o.push(add(Ring(k.p(x, y, 1.0), k.dir(0.0, 1.0, 0.0), cfg.pick(0.72, 0.85), cfg.r_feature(0.36)), 0.0));
    o.push(add(k.cone([x, y, 1.75], [x, y, 6.2], thick, thick), 0.1));
    o.push(add(k.cone([x, y, 6.2], [x, y, 7.6], thick, cfg.r_feature(0.3)), 0.0));
    o.push(add(k.sphere([x, y, 3.3], 0.62), 0.06));
    // left paw: the shield
    o.push(add(k.cone([0.7, -0.05, 3.6], [1.5, -0.05, 3.0], 0.48, 0.42), 0.15));
    o.push(add(k.cone([1.5, -0.05, 3.0], [1.6, -0.75, 2.75], 0.42, 0.42), 0.08));
    o.extend(great_coin(cfg, k.p(1.65, -1.1, 2.7), k.dir(0.15, -1.0, 0.1), 1.4));
    let tail = [[0.0, 0.8, 1.0], [0.3, 1.7, 0.55], [1.2, 2.4, 0.4], [2.4, 2.2, 0.4], [3.1, 1.3, 0.4]];
    o.push(add(k.vine(&tail, &[0.55, 0.5, 0.48, cfg.r_haft(0.45), cfg.r_haft(0.45)]), 0.15));
    o
}

/// The subject on the left, nose to the ground, facing the chest.
fn subject(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-6.0, -7.7, PH), rot(0.0, 0.0, 135.0), 0.95);
    let coat = fur(cfg, 21);
    let mut o = vec![
        add(Displace(k.ell([0.0, 1.3, 1.3], [1.25, 1.4, 1.25]), coat.clone(), 0.15), 0.0),
        add(Displace(k.ell([0.0, -0.4, 1.0], [0.95, 1.25, 0.9]), coat, 0.15), 0.5),
    ];
    let h = Local::new(k.p(0.0, -1.75, 1.05), k.r * rot(12.0, 0.0, 0.0), k.s);
    o.extend(head(cfg, &h, 0.95));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.05 * s, 1.2, 0.8], [0.6, 1.0, 0.8]), 0.2));
        o.push(add(k.cone([1.1 * s, 1.2, 0.35], [1.25 * s, 0.0, 0.32], 0.45, 0.4), 0.12));
        o.extend(toes(cfg, &k, [1.25 * s, 0.0, 0.32], 0.65));
        // forepaws laid flat beside the head
        o.push(add(k.cone([0.7 * s, -0.5, 0.75], [1.3 * s, -1.7, 0.35], 0.48, 0.4), 0.15));
        o.extend(toes(cfg, &k, [1.3 * s, -1.7, 0.34], 0.6));
    }
    let tail = [[0.0, 2.3, 0.9], [0.4, 3.3, 0.45], [1.4, 3.8, 0.4], [2.5, 3.3, 0.4], [2.9, 2.3, 0.4]];
    o.push(add(k.vine(&tail, &[0.6, 0.5, 0.48, 0.48, 0.48]), 0.15));
    o
}

/// The thief's bag on the right of the chest, full and tied.
fn bag(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(8.9, 3.2, PH), M3::ID, 1.0);
    let n = Noise3::new(1.1, 31);
    let lumps = move |p: V3| 0.18 * n.at(p);
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.0, 1.5], [1.75, 2.0, 1.75]), lumps, 0.25), 0.0),
        add(k.cone([0.0, 0.0, 2.6], [0.1, -0.2, 3.8], 1.2, 0.65), 0.5),
        add(k.cone([0.1, -0.2, 3.8], [0.15, -0.3, 4.7], 0.6, 0.95), 0.15),
    ];
    // folds of the mouth
    for i in 0..cfg.choose(6, 4) {
        let (s, c) = (360.0 / cfg.pick(6.0, 4.0) * f64::from(i)).to_radians().sin_cos();
        o.push(add(k.cone([0.1, -0.2, 3.9], [0.15 + 1.0 * c, -0.3 + 1.0 * s, 5.0], 0.4, 0.4), 0.15));
    }
    let cord = cfg.r_feature(0.34);
    o.push(add(Ring(k.p(0.1, -0.2, 3.75), k.dir(0.05, -0.1, 1.0), 0.72, cord), 0.03));
    o.push(add(k.vine(&[[0.2, -0.9, 3.75], [0.5, -1.45, 3.1], [0.45, -1.85, 2.2]], &[cord; 3]), 0.05));
    o
}

/// The wedge of cheese in front of the subject.
fn cheese(cfg: &Cfg) -> Manifold {
    let wedge = prism_on(&[[0.0, 0.0], [2.9, -1.05], [2.9, 1.05]], -0.4, 1.5, M3::ID, V3::splat(0.0));
    let seg = cfg.seg(24);
    // holes in the side toward the viewer, the top and the rind end
    let holes = [(1.5, -0.75, 0.75, 0.42), (2.4, -1.1, 1.05, 0.42), (2.2, 0.1, 1.7, 0.5), (1.2, 0.05, 1.6, 0.35), (3.05, 0.3, 0.7, 0.4)]
        .map(|(x, y, z, r)| at(&sphere(r, seg), v(x, y, z)));
    diff(&wedge, &holes).rotate(0.0, 0.0, 12.0).translate(-2.9, -5.3, PH)
}

/// Stacks and loose coins, and the other half of the pick.
fn on_the_floor(cfg: &Cfg) -> Vec<Manifold> {
    let seg = cfg.seg(28);
    let mut out = Vec::new();
    // counted: each coin of a stack a little out of line
    let t = cfg.pick(0.62, 1.0);
    for (x, y, high) in [(-8.7, -0.6, 3.8), (-9.4, 1.8, 2.5), (-8.0, 7.6, 1.9)] {
        for i in 0..(high / t) as usize {
            let a = 2.4 * i as f64;
            out.push(cyl(x + 0.16 * a.cos(), y + 0.16 * a.sin(), PH - 0.4 + t * i as f64, 1.0, t + 0.05, seg));
        }
    }
    for (x, y) in [(0.6, -8.9), (-1.0, -10.0), (8.9, -9.2), (9.7, -5.0), (8.6, -2.4), (-9.9, -3.2)] {
        out.push(cyl(x, y, PH - 0.4, 0.85, cfg.pick(0.95, 1.1), seg));
    }
    // one more on the edge of another
    out.push(coin(cfg, v(1.3, -9.4, PH + 0.6), v(0.45, -0.3, 1.0)));
    let r = cfg.r_feature(0.32);
    let pick = [v(0.4, -6.9, PH + 0.15), v(-1.9, -7.7, PH + 0.15), v(-2.3, -7.4, PH + 0.15)];
    out.push(chain(&pick, &[r], 12));
    out
}
