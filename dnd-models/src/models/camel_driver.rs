//! Camel Driver (#1695), human, Medium NPC, 25 mm base: he hangs on the halter with all his weight. The camel does not get up.
//! It has the other end of his turban between its teeth, and is hauling too.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::city::brows;
use crate::kits::desert_folk::{saddlebag, sash, turban, wide_arm};
use crate::kits::folk::*;
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::boot_leg;
use crate::kits::temple_folk::strip;
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SAND: f64 = 0.7;
const SIDES: [f64; 2] = [-1.0, 1.0];

// ---------------------------------------------------------------- frames

/// Where he stands, turned to the camel (at his left front, the viewer's right).
fn stand() -> Local {
    Local(at(-3.4, 1.3, 0.0), rot(0.0, 0.0, 50.0), 1.0)
}
/// Trunk from the pelvis up, leaning back on the rope.
fn trunk() -> Local {
    Local(stand().p(0.0, 0.0, 9.3), stand().r * rot(-16.0, 0.0, 0.0), 1.0)
}
/// The pull on the turban has turned his face half to the viewer and tilted it.
fn head_frame() -> Local {
    Local(trunk().p(0.1, -0.35, 11.2), rot(0.0, 0.0, 32.0) * rot(-4.0, 9.0, 0.0), 1.03)
}
/// His right fist on the rope, the left one on the driving stick, and the way that points.
fn rope_hand() -> V3 {
    at(-1.7, -2.3, 13.4)
}
fn stick() -> (V3, V3) {
    (at(0.7, 5.2, 18.2), v(0.3, 0.25, 0.92).unit())
}
/// The camel's head: origin in the skull, the muzzle along -y of the frame, nose at -5.4.
fn camel_head() -> Local {
    Local(at(7.6, -3.1, 14.9), rot(0.0, 0.0, -72.0) * rot(-7.0, -5.0, 0.0), 1.0)
}

// ---------------------------------------------------------------- base

/// Sand in wind ripples, thrown up where the heels have dug in.
fn sand(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.4, 1695), Noise2::new(0.7, 1696));
    let (wave, fine) = (cfg.pick(0.17, 0.2), cfg.pick(0.05, 0.0));
    let k = cfg.pick(3.7, 3.0);
    ground(base_dims(DIAM).2, 1.7, move |x, y| {
        let u = 0.45 * x + 0.9 * y + 0.7 * big.at(x, y);
        SAND + 0.22 * big.at(y, x) + wave * (k * u).sin() + fine * small.at(x, y)
    })
}

/// Saddlebag that has slid off, a waterskin beside it.
fn baggage(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(1.9, -8.7, SAND - 0.15), rot(0.0, 0.0, -16.0), 1.0);
    let mut o = saddlebag(cfg, &l, 2.0, 3.3, false);
    // blanket rolled on top
    let (a, b) = (l.p(-2.3, 0.35, 3.9), l.p(2.3, 0.35, 3.9));
    o.push(add(Disc(a, b, 0.95, 0.15), 0.1));
    for t in [0.2, 0.8] {
        o.push(add(hoop(mix(a, b, t), b - a, 0.92, cfg.pick(0.27, 0.4)), 0.05));
    }
    for (e, n) in [(a, a - b), (b, b - a)] {
        o.push(sub(hoop(e, n, 0.5, cfg.pick(0.13, 0.18)), 0.04));
    }
    o
}

// ---------------------------------------------------------------- the camel

/// Couched at the edge of the base, which cuts off all but breast, forelegs, neck and head.
fn camel(cfg: &Cfg) -> Vec<Op> {
    let neck = [at(11.4, 2.6, 4.6), at(9.7, 0.5, 4.3), at(8.4, -1.5, 6.4), at(8.2, -2.3, 9.6), at(8.3, -2.5, 12.6), at(7.9, -2.9, 14.6)];
    let mut o = vec![
        add(union![1.0; Ellipsoid(at(10.6, 3.0, 3.0), v(3.0, 3.4, 3.2), rot(0.0, 0.0, -42.0)), curve(&neck, &[2.9, 2.35, 1.75, 1.45, 1.35, 1.25])], 0.15),
        add(Ellipsoid(at(8.7, 0.9, 1.7), v(1.5, 1.3, 1.3), M3::ID), 0.4), // pad of the breastbone
    ];
    // forelegs folded under, knees forward
    for (hip, knee, heel) in [(at(8.7, 5.0, 3.6), at(5.5, 2.5, SAND + 0.75), at(8.6, 5.6, SAND + 0.5)), (at(11.3, 0.4, 3.4), at(9.2, -3.9, SAND + 0.75), at(11.6, 0.0, SAND + 0.5))] {
        o.push(add(union![0.4; Cone(hip, knee, 1.7, 0.92), Ellipsoid(knee, v(1.1, 1.1, 0.95), M3::ID), Cone(knee, heel, 0.8, 0.72)], 0.2));
    }
    // shaggy beard down the front of the neck, tufts on the crest
    let line = spline(&neck[1..], 6);
    let n = line.len();
    let step = cfg.choose(2, 4);
    for i in (3..n - 1).step_by(step) {
        let d = (line[i + 1] - line[i - 1]).unit();
        let front = v(-0.75, -0.66, 0.0).perp(d).unit();
        let r = interp(i as f64 / (n - 1) as f64, &[(0.0, 2.35), (0.25, 1.75), (0.5, 1.45), (1.0, 1.25)]);
        for (s, j) in cfg.choose(vec![(-0.6, 0.0), (0.0, 0.3), (0.6, 0.1)], vec![(-0.4, 0.0), (0.4, 0.2)]) {
            let side = d.cross(front) * s;
            let a = line[i] + front * (r - 0.25) + side;
            o.push(add(curve(&[a, a + front * 0.42 - UP * (0.7 + j), a + front * 0.3 - UP * (1.5 + j)], &[cfg.pick(0.4, 0.52), cfg.pick(0.4, 0.5), cfg.pick(0.26, 0.48)]), cfg.pick(0.12, 0.25)));
        }
        let back = line[i] - front * (r - 0.2);
        o.push(add(curve(&[back, back - front * 0.35 - UP * 0.5, back - front * 0.3 - UP * 1.2], &[cfg.pick(0.38, 0.5), cfg.pick(0.36, 0.5), cfg.pick(0.26, 0.48)]), cfg.pick(0.12, 0.25)));
    }
    o.extend(camel_face(cfg));
    o.extend(halter(cfg));
    o
}

/// Lids half down, lips drawn back from the teeth on the cloth.
fn camel_face(cfg: &Cfg) -> Vec<Op> {
    let h = camel_head();
    let mut o = vec![
        add(union![0.6; h.ell([0.0, 0.1, 0.15], [1.3, 1.6, 1.3]), h.cone([0.0, -1.0, 0.0], [0.0, -3.9, -0.45], 1.0, 0.78), h.ell([0.0, -4.5, -0.42], [0.82, 0.85, 0.68])], 0.3),
        // lower jaw and its lip
        add(union![0.4; h.cone([0.0, -0.6, -0.95], [0.0, -3.7, -1.6], 0.8, 0.55), h.ell([0.0, -4.2, -1.7], [0.62, 0.65, 0.42])], 0.15),
        // tuft between the ears
        add(h.tube(&[[0.0, 0.9, 1.3], [0.1, 0.3, 1.85], [0.15, -0.6, 1.7]], &[0.6, 0.62, cfg.pick(0.32, 0.5)]), 0.12),
        // the split upper lip
        sub(h.tube(&[[0.0, -5.4, -0.2], [0.0, -5.4, -0.95]], &[cfg.pick(0.13, 0.18)]), 0.05),
    ];
    for s in SIDES {
        o.push(add(h.ell([s * 0.98, -0.85, 0.5], [0.45, 0.62, 0.55]), 0.12)); // eye under its brow
        o.push(sub(h.tube(&[[s * 1.25, -1.4, 0.38], [s * 1.46, -0.85, 0.28], [s * 1.36, -0.35, 0.42]], &[cfg.pick(0.12, 0.17)]), 0.04));
        if !cfg.fdm {
            for y in [-1.3, -1.0, -0.7] {
                o.push(add(h.cone([s * 1.36, y, 0.42], [s * 1.62, y - 0.12, 0.12], 0.17, 0.12), 0.04)); // lashes
            }
        }
        o.push(sub(h.tube(&[[s * 0.35, -5.2, 0.05], [s * 0.62, -4.9, 0.12], [s * 0.78, -4.5, 0.0]], &[cfg.pick(0.15, 0.2)]), 0.05)); // nostril
        o.push(add(h.cone([s * 0.95, 0.75, 0.9], [s * 1.75, 1.15, 1.75], 0.48, cfg.pick(0.3, 0.45)), 0.1));
        if !cfg.fdm {
            for y in [-4.7, -4.3, -3.9] {
                o.push(add(h.ell([s * 0.5, y, -1.18], [0.16, 0.17, 0.26]), 0.03)); // teeth
            }
        }
    }
    o
}

/// Where the rope is tied, under the jaw.
fn halter_ring() -> V3 {
    camel_head().p(-0.2, -2.6, -2.15)
}

/// Halter with tassels, and the rope to his fist.
fn halter(cfg: &Cfg) -> Vec<Op> {
    let h = camel_head();
    let r = cfg.pick(0.3, 0.44);
    let loops = |y: f64, lean: f64, rx: f64, up: f64, down: f64| -> Vec<[f64; 3]> {
        linspace(0.0, std::f64::consts::TAU, 17)
            .map(|a| {
                let (s, c) = a.sin_cos();
                let z = if c > 0.0 { up * c } else { down * c };
                [rx * s, y + lean * z, z]
            })
            .collect()
    };
    let mut o = vec![add(h.tube(&loops(-2.6, 0.12, 1.12, 0.75, 1.95), &[r]), 0.06), add(h.tube(&loops(0.6, -0.1, 1.45, 1.6, 1.4), &[r]), 0.06)];
    for s in SIDES {
        o.push(add(h.tube(&[[s * 1.12, -2.6, -0.3], [s * 1.25, -1.2, -0.45], [s * 1.45, 0.6, -0.3]], &[r]), 0.06));
        // tassel at the cheek
        let k = h.p(s * 1.35, -0.6, -0.5);
        o.push(add(Sphere(k, cfg.pick(0.44, 0.52)), 0.05));
        o.push(add(Cone(k, k - UP * 1.7, cfg.pick(0.3, 0.45), cfg.pick(0.46, 0.56)), 0.05));
    }
    let (a, b) = (halter_ring(), rope_hand());
    let t = cfg.pick(0.36, 0.48);
    o.push(add(hoop(a, h.dir(1.0, 0.0, 0.0), 0.52, r), 0.06));
    o.push(add(Cone(a, b, t, t), 0.06));
    if !cfg.fdm {
        // lay of the rope
        let n = 16;
        for i in 0..n {
            o.push(sub(hoop(mix(a, b, (i as f64 + 1.0) / (n as f64 + 2.0)), b - a + v(0.0, 2.0, 3.0), t + 0.05, 0.09), 0.04));
        }
    }
    // a turn round the fist, and the end down to the sand
    for z in [-1.35, 1.35] {
        o.push(add(Sphere(b + UP * z, t + 0.12), 0.08));
    }
    o.push(add(Cone(b - UP * 1.4, b + UP * 1.4, t, t), 0.05));
    let foot = at(-4.9, -7.2, SAND + 0.2);
    o.push(add(curve(&[b - UP * 1.4, b + v(-0.5, -1.0, -4.0), b + v(-1.7, -2.9, -8.5), foot, foot + v(-1.9, 1.3, 0.0), foot + v(-2.2, 3.0, 0.05), foot + v(-0.9, 2.9, 0.1)], &[t]), 0.06));
    o
}

/// The end of the turban, taut from his head to the camel's teeth, and what already hangs out on the far side.
fn contested(cfg: &Cfg) -> Vec<Op> {
    let (l, h) = (head_frame(), camel_head());
    let (a, b) = (l.p(1.7, -1.1, 1.9), h.p(0.0, -4.35, -1.12));
    let (w, t) = (cfg.pick(0.85, 0.95), cfg.pick(0.3, 0.45));
    let sag = |u: f64| mix(a, b, u) - UP * (1.6 * u * (1.0 - u));
    let side = v(0.35, 0.8, 0.5);
    let mut o = strip(&linspace(-0.04, 1.0, 8).map(sag).collect::<Vec<_>>(), side, w, t);
    // folds along the pull
    for x in cfg.choose(vec![-0.4, 0.1, 0.5], vec![-0.35, 0.35]) {
        let d = side.perp((b - a).unit()).unit() * x;
        let n = (b - a).unit().cross(d.unit()) * t;
        o.push(add(curve(&linspace(0.0, 0.96, 6).map(|u| sag(u) + d + n).collect::<Vec<_>>(), &[cfg.pick(0.17, 0.26)]), 0.08));
    }
    o.extend(strip(&[b, h.p(0.6, -4.6, -1.35), h.p(1.05, -4.7, -2.3), h.p(1.0, -4.6, -3.6), h.p(1.25, -4.6, -4.6)], h.dir(0.0, 1.0, 0.0), w, t));
    o
}

// ---------------------------------------------------------------- the driver

type Cloth = Gown<fn(f64, f64) -> f64>;

/// Tunic to the shins.
fn tunic() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.24 * (7.0 * a + 0.6 * (2.0 * a).sin()).cos() * ((1.0 - z) / 5.0).clamp(0.0, 1.0)
    }
    let rows = vec![[-4.8, 3.75, 3.85, 0.0, -0.2], [-2.2, 3.35, 3.2, 0.0, -0.1], [0.4, 2.9, 2.45, 0.0, 0.0], [2.6, 2.85, 2.3, 0.0, 0.0], [5.4, 3.05, 2.25, 0.0, 0.05], [7.1, 2.6, 1.9, 0.0, 0.15], [8.5, 1.55, 1.4, 0.0, 0.1]];
    Gown { rows, folds, frame: trunk() }
}
/// Sleeveless coat over it, open in front.
fn overcoat() -> Cloth {
    let mut g = tunic();
    g.rows[0] = [-3.9, 4.35, 4.3, 0.0, 0.25];
    for r in &mut g.rows[1..] {
        r[1] += 0.5;
        r[2] += 0.5;
    }
    g
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let mut o = Vec::new();
    // both heels dug in before him
    for (s, x, y) in [(-1.0, -1.6, -3.3), (1.0, 1.7, -1.7)] {
        let a = b.p(x, y, SAND + 1.05);
        o.extend(boot_leg(cfg, t.p(1.3 * s, 0.1, -0.4), a, b.dir(0.25 * s, -1.0, 0.0), b.dir(0.3 * s, -1.0, 0.6), (4.35, 4.2)));
        o.push(add(Ellipsoid(b.p(x + 0.4 * s, y - 3.1, SAND), v(1.5, 0.95, 0.95), b.r), 0.35));
    }
    let g = tunic();
    let edge = cfg.pick(0.32, 0.46);
    let mut trim = vec![add(g.band(0.0, 360.0, -4.45, -0.02, edge), 0.07)];
    trim.extend(sash(cfg, &g, 0.2, 2.2, -36.0, 4.4));
    // curved knife in the sash
    let k = g.on(20.0, 2.6, 0.95).0;
    let (x, z) = (t.dir(1.0, 0.0, 0.0), t.dir(0.0, -0.12, 1.0));
    trim.push(add(curve(&[k + z * 0.3, k - z * 1.2 + x * 0.1, k - z * 2.4 + x * 0.8, k - z * 2.8 + x * 2.0], &[0.55, 0.62, 0.56, cfg.pick(0.36, 0.5)]), 0.06));
    trim.push(add(Cone(k + z * 0.3, k + z * 1.8, cfg.pick(0.36, 0.48), cfg.pick(0.36, 0.48)), 0.05));
    trim.push(add(Sphere(k + z * 1.95, 0.56), 0.06));
    trim.push(add(Cone(k + z * 0.35 - x * 0.6, k + z * 0.35 + x * 0.6, cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.05));
    o.push(add(Cone(t.p(0.0, 0.2, 7.6), l.p(0.0, 0.4, -1.3), 1.5, 1.4), 0.4));
    o.push(add(t.cone([-2.6, 0.1, 6.7], [2.6, 0.1, 6.7], 1.45, 1.45), 0.5));
    o.push(add(g, 0.15));
    let c = overcoat();
    // the coat, its bound edges and stripes
    let open = |z: f64| 24.0 - 1.4 * z;
    for s in SIDES {
        let line: Vec<(f64, f64)> = linspace(-3.6, 7.2, 9).map(|z| (s * open(z), z)).collect();
        trim.push(add(curve(&c.line(&line, -0.15), &[edge]), 0.07));
    }
    trim.push(add(c.band(open(-3.5), 360.0 - open(-3.5), -3.5, -0.1, edge), 0.07));
    if !cfg.fdm {
        for a in [55.0, 85.0, 115.0, 145.0, 180.0, 215.0, 245.0, 275.0, 305.0] {
            trim.push(add(curve(&c.line(&[(a, -3.2), (a, -0.6), (a, 1.8), (a, 4.2)], 0.0), &[0.17]), 0.05));
        }
    }
    // waterskin at the right hip, on a strap over the left shoulder
    let (p, n) = c.on(-98.0, -0.6, 0.75);
    trim.push(add(union![0.4; Ellipsoid(p, v(1.25, 0.9, 1.7), M3([n.cross(UP).unit(), n, UP])), Cone(p + UP * 1.2, p + UP * 2.3, 0.6, 0.42)], 0.08));
    trim.push(add(Sphere(p + UP * 2.6, 0.5), 0.05));
    trim.push(add(curve(&c.line(&[(-96.0, 1.6), (-60.0, 3.2), (-20.0, 5.0), (24.0, 6.8), (62.0, 7.8)], 0.15), &[cfg.pick(0.32, 0.46)]), 0.06));
    trim.push(add(curve(&c.line(&[(-100.0, 1.6), (-140.0, 3.4), (-180.0, 5.2), (-230.0, 7.0), (-298.0, 7.8)], 0.15), &[cfg.pick(0.32, 0.46)]), 0.06));
    o.push(add(shell(c, cfg.pick(0.6, 0.8), move |q| {
        let half = 3.3 * f64::to_radians(open(q[2])).tan() * 0.95;
        (half - q[0].abs()).min(-q[1])
    }), 0.05));
    o.extend(trim);
    // the veil, pulled down round the neck
    for (z, r, k) in cfg.choose(vec![(8.0, 1.95, 0.62), (8.75, 1.7, 0.56), (9.35, 1.6, 0.5)], vec![(8.2, 1.85, 0.7), (9.1, 1.65, 0.62)]) {
        let ring: Vec<[f64; 3]> = linspace(0.0, 360.0, 17).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [r * s, 0.05 - 1.02 * r * c, z - 0.45 * c + 0.12 * (2.0 * a.to_radians() + z).sin()] }).collect();
        o.push(add(t.tube(&ring, &[k]), 0.1));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let hold = Hold { c: rope_hand(), axis: UP, rh: cfg.pick(0.36, 0.48), out: v(-1.0, 0.45, 0.0), thumb: 1.0 };
    let mut o = wide_arm(cfg, t.p(-2.95, 0.1, 6.7), hold, v(-0.4, -0.8, -0.7), 1.08, 0.55, 1.5).0;
    let (c, d) = stick();
    let r = cfg.r_haft(0.45);
    let hold = Hold { c, axis: d, rh: r, out: v(-1.0, -0.1, -0.35), thumb: 1.0 };
    o.extend(wide_arm(cfg, t.p(2.95, 0.1, 6.7), hold, v(0.2, 0.9, -0.8), 1.08, 0.55, 1.5).0);
    // driving stick: a knobby branch with a crook
    let e = c + d * 5.4;
    o.push(add(curve(&[c - d * 2.6, c, c + d * 2.8 + v(0.12, 0.0, 0.0), e, e + d * 0.8 + v(0.55, -0.35, 0.0), e + v(1.2, -0.75, 0.1)], &[r]), 0.05));
    for (u, x) in [(1.8, 0.2), (3.4, -0.2), (-1.8, 0.15)] {
        o.push(add(Sphere(c + d * u + v(x, -x, 0.0), r + 0.1), 0.08));
    }
    o
}

/// Teeth bared, one eye on the camel; short beard.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.16, -0.06), (0.62, 0.46), 0.3);
    o.extend(brows(cfg, &l, [(0.38, 0.66), (0.34, 0.74)], 0.26));
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.2, -2.32, -0.88], [s * 0.8, -2.18, -0.92], [s * 1.2, -1.85, -1.4]], &[thin(0.24, 0.36), thin(0.28, 0.4), thin(0.2, 0.36)]), 0.06));
        // beard along the jaw
        for (x, y, z) in cfg.choose(vec![(1.65, -0.5, -1.0), (1.5, -0.95, -1.6), (1.15, -1.4, -2.0), (0.7, -1.75, -2.2)], vec![(1.55, -0.7, -1.3), (0.95, -1.5, -2.1)]) {
            o.push(add(l.tube(&[[s * x, y, z + 0.35], [s * x, y - 0.25, z - 0.25], [s * 0.85 * x, y - 0.2, z - 0.9]], &[thin(0.42, 0.52), thin(0.4, 0.5), thin(0.26, 0.46)]), 0.12));
        }
    }
    o.push(add(l.tube(&[[0.0, -1.85, -1.95], [0.0, -2.15, -2.6], [0.0, -1.95, -3.4]], &[0.45, thin(0.44, 0.52), thin(0.27, 0.46)]), 0.12));
    o.extend(turban(cfg, &l));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![sand(cfg)];
    ops.extend(baggage(cfg));
    ops.extend(camel(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(contested(cfg));
    let crown = head_frame().p(0.0, 0.2, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
