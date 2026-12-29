//! Jungle Watch Platform (#137), 1x1. Pieces: tower (plate, four poles with X braces and vine lashings, plank deck,
//! railing, ladder, signal drum), roof (square palm thatch resting on the pole tops). The lookout searches the jungle for
//! the jaguar, a hand over his eyes. It sits behind him and does the same. A monkey beats the alarm on the drum.
use crate::geom::{V3, rot, v};
use crate::kits::jungle::{Surface, broadleaf, fern, jungle_plate, leaf, litter, palm_thatch, vine};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::kits::underdark::{PH, ball, filled, lathe, polar, up};
use crate::kits::village::{CLEAR, arange, bx, cyl, cyl_x, cyl_y, rod, solid, sphere, union};
use crate::kits::village_props::{cross_brace, plank_platform, stilts_lashing};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 137;
    let mut rng = Rng::new(seed as u64);
    let h = 12.65;
    // deck underside
    let zd = 24.0;
    let plate = jungle_plate(cfg, 1.0, 1.0, seed, &[], Vec::new(), 0.8, 0.2, &[], 0.3);
    // pole tops stand at the rim of the roof's 45-degree hollow
    let pp = 9.0 + (-1.0 + 1.4 + CLEAR + 0.1) / 2.0_f64.sqrt();
    let rpo = cfg.r_haft(1.1);
    let p = [-1.0, 1.0].into_iter().flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| [sx * pp, sy * pp])).collect::<Vec<_>>();
    let (mut deck, zt) = plank_platform(cfg, 22.6, 22.6, zd, &mut rng, &[-pp, 0.0, pp], &[], cfg.pick(3.0, 3.75), 0.0, 0.0);
    // fill the deck-layer seam line on the sides: too fine for FDM
    if cfg.fdm {
        let jh = zt - zd - 1.8;
        deck = union(&[deck.clone(), bx(-11.3, 11.3, -11.3, 11.3, zd + jh - 0.35, zd + jh + 0.35)]);
    }
    let zw = zt + 28.0;
    let poles = p.iter().copied().map(|[x, y]| cyl(x, y, PH - 0.6, rpo, zw - PH + 0.6, 16)).collect::<Vec<_>>();
    let br = [(0, 2), (1, 3), (0, 1), (2, 3)]
        .into_iter()
        .map(|(a, b)| cross_brace(cfg, p[a as usize], p[b as usize], PH + 3.0, zd - 1.4, rpo, true))
        .collect::<Vec<_>>();
    let lash = {
        let mut list = Vec::new();
        for [x, y] in p.iter().copied() {
            for z in [zd - 2.6, zt + 6.0] {
                list.push(stilts_lashing(cfg, x, y, z, rpo, 2));
            }
        }
        list
    };
    // vine lashings: a leaf tucked into each lashing at the deck
    let mut lv = Vec::new();
    for [x, y] in p.iter().copied() {
        let n = v(x, y, 0.0) / x.hypot(y);
        lv.push(leaf(cfg, v(x + n[0] * (rpo + 0.5), y + n[1] * (rpo + 0.5), zd - 2.0), n, v(-n[1], n[0], -0.5), 3.0, 1.8));
    }
    // railing on the sides and back, split at the front for the ladder
    let rl = cfg.r_haft(0.7);
    let xl = 0.0;
    let mut rail = [
        [-1.0, 1.0].into_iter().map(|s| cyl_y(s * pp, zt + 6.6, rl, -pp, pp, 12)).collect::<Vec<_>>(),
        vec![cyl_x(pp, zt + 6.6, rl, -pp, pp, 12)],
    ]
    .concat();
    rail.extend([cyl_x(-pp, zt + 6.6, rl, -pp, xl - 3.4, 12), cyl_x(-pp, zt + 6.6, rl, xl + 3.4, pp, 12)]);
    rail.extend([xl - 3.4, xl + 3.4].into_iter().map(|x| cyl(x, -pp, zt - 0.2, rl, 6.8, 12)));
    rail.extend([xl - 3.4, xl + 3.4].into_iter().map(|x| ball(cfg, x, -pp, zt + 6.6, rl * 1.3, [1.0, 1.0, 1.0], 12)));
    rail.extend([1.0].into_iter().map(|s| cyl_x(s * pp, zt + 3.4, rl, -pp, pp, 12)));
    rail.extend([-1.0, 1.0].into_iter().map(|s| cyl_y(s * pp, zt + 3.4, rl, -pp, pp, 12)));
    // ladder in front of the deck, rails standing on the plate and rising past the deck edge as handholds
    let yl = -11.9;
    let rr = cfg.r_haft(0.7);
    let mut lad = [
        [-1.0, 1.0].into_iter().map(|s| cyl(xl + s * 2.6, yl, PH - 0.3, rr, zt + 4.0 - PH, 12)).collect::<Vec<_>>(),
        [-1.0, 1.0].into_iter().map(|s| ball(cfg, xl + s * 2.6, yl, zt + 3.9, rr * 1.2, [1.0, 1.0, 1.0], 12)).collect::<Vec<_>>(),
    ]
    .concat();
    lad.extend(arange(PH + 3.2, zd - 0.5, 3.4).into_iter().map(|z| cyl_x(yl, z, cfg.r_haft(0.55), xl - 3.2, xl + 3.2, 12)));
    // tied to the deck edge
    lad.extend([-1.0, 1.0].into_iter().map(|s| stilts_lashing(cfg, xl + s * 2.6, yl, zd - 2.2, rr, 1)));
    lad.extend([bx(xl - 3.0, xl + 3.0, yl, -10.9, zd - 2.0, zd + 0.4)]);
    let (drum, skin) = signal_drum(cfg, DRUM[0], DRUM[1], zt - 0.2, 3.0, 7.6);
    // water gourd; the lookout, the jaguar and the monkey
    let mut gear = vec![
        lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [1.9, 1.6], [1.2, 3.0], [0.5, 3.4], [0.6, 4.0], [0.0, 4.0]], -6.4, 6.2, zt, 18),
        solid(Field::from_ops(&lookout(cfg, zt), cfg.vox(0.1), 0.5)),
        solid(Field::from_ops(&jaguar(cfg, zt), cfg.vox(0.1), 0.5)),
        solid(Field::from_ops(&monkey(cfg, skin), cfg.vox(0.1), 0.5)),
    ];
    if !cfg.fdm {
        gear.push(paw_prints(cfg, zt));
    }
    let tower = union(&[vec![plate, deck], poles, br, lash, lv, rail, lad, vec![drum], gear].concat());
    let st = Surface::new(&tower);
    let mut ov = vec![
        vine(
            cfg,
            &st,
            &arange(PH + 1.5, zd - 3.5, 2.6).into_iter().map(|z| [-pp + 0.6 * z.sin(), z]).collect::<Vec<_>>(),
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.4,
        ),
        litter(
            cfg,
            &st,
            &[[-12.0, 12.0, -12.0, -9.0], [-12.0, 12.0, 9.0, 12.0], [-12.0, -9.0, -9.0, 9.0], [9.0, 12.0, -9.0, 9.0]],
            10,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    ov.extend([fern(cfg, -4.6, 6.0, PH + 0.1, 3.4, &mut rng, 8), broadleaf(cfg, 5.2, -5.4, PH + 0.1, 3.4, &mut rng, 6, 52.0)]);
    if !cfg.fdm {
        ov.extend([
            broadleaf(cfg, -6.4, -6.2, PH + 0.1, 2.8, &mut rng, 5, 52.0),
            fern(cfg, 6.0, 6.6, PH + 0.1, 3.0, &mut rng, 8),
        ]);
    }
    let tower = &union(&[vec![tower.clone()], ov].concat()) ^ &bx(-h, h, -h, h, 0.0, zw + 0.01);
    let (roof, _, zr) = palm_thatch(cfg, 0.0, 0.0, 9.0, 9.0, -1.0, zw, 14.0, &mut rng, 4.6, 0.0, 2.8, cfg.pick(2.2, 3.0));
    let roof = union(&[roof.clone(), ball(cfg, 0.0, 0.0, zr - 0.6, 1.8, [1.0, 1.0, 1.3], 14)]);
    filled(vec![("tower", tower), ("roof", &roof ^ &bx(-h, h, -h, h, zw, 200.0))])
}

/// Where the drum stands on the deck.
const DRUM: [f64; 2] = [4.5, 4.4];
/// The lookout and the jaguar look the same way.
const GAZE: f64 = -15.0;

/// Standing log drum: waisted body, a hide head pegged round its rim with zigzag lacing. Returns (drum, top of the hide).
fn signal_drum(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> (Manifold, f64) {
    let mut m = vec![lathe(
        cfg,
        &[[0.0, -0.2], [r * 0.9, -0.2], [r * 0.78, h * 0.3], [r * 0.82, h * 0.7], [r, h - 0.6], [r, h], [0.0, h]],
        x,
        y,
        z,
        32,
    )];
    let t = cfg.pick(0.3, 0.6);
    // hide lapped over the rim
    m.push(lathe(cfg, &[[0.0, h - t], [r + 0.35, h - t], [r + 0.35, h + t], [0.0, h + t]], x, y, z, 32));
    let rp = cfg.pick(0.5, 0.6);
    let n = 10;
    for k in 0..n {
        let (a0, a1) = ((360 * k) as f64 / n as f64, 360.0 * (k as f64 + 0.5) / n as f64);
        let p = up(polar(x, y, r + 0.05, a0), z + h - 0.4);
        let q = up(polar(x, y, r * 0.84, a1), z + h * 0.42);
        m.extend([rod(p, q, rp, 8), ball(cfg, q[0], q[1], q[2], rp * 1.5, [1.0, 1.0, 1.0], 10)]);
        let p2 = up(polar(x, y, r + 0.05, (360 * (k + 1)) as f64 / n as f64), z + h - 0.4);
        m.push(rod(q, p2, rp, 8));
    }
    (union(&m), z + h + t)
}

/// The lookout at the front rail: the left hand over his eyes, the spear in the right one.
fn lookout(cfg: &Cfg, zt: f64) -> Vec<Op> {
    let k = Local::new(v(-4.9, -6.4, zt), rot(0.0, 0.0, GAZE), 1.0);
    let mut o = vec![
        // hips, belly and chest, bent a little over the rail
        add(k.ell([0.0, 0.2, 8.5], [1.65, 1.25, 1.3]), 0.0),
        add(k.cone([0.0, 0.1, 9.0], [0.0, -0.25, 11.6], 1.2, 1.3), 0.3),
        add(k.ell([0.0, -0.35, 12.9], [1.85, 1.3, 1.75]), 0.4),
        add(k.cone([-1.5, -0.25, 14.0], [1.5, -0.25, 14.2], 0.75, 0.75), 0.3),
        add(k.cone([0.0, -0.4, 14.2], [0.0, -0.95, 16.0], 0.75, 0.68), 0.2),
        // belt of the loincloth
        add(Ring(k.p(0.0, 0.15, 9.2), k.dir(0.0, 0.0, 1.0), 1.25, cfg.pick(0.35, 0.5)), 0.05),
    ];
    // loincloth, a panel in front and one behind
    let cloth = cfg.pick(0.65, 1.0);
    for (y, z) in [(-1.15, 5.7), (1.45, 5.2)] {
        let side = k.dir(1.0, 0.0, 0.0);
        o.push(add(FlatCone::new(k.p(0.0, 0.85 * y, 8.9), k.p(0.0, y, z), 0.95, 1.05, cloth, side), 0.12));
    }

    // legs
    let toe = cfg.pick(0.27, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.85 * s, 0.2, 8.2], [1.1 * s, -0.3, 4.7], 1.1, 0.75), 0.25));
        o.push(add(k.cone([1.1 * s, -0.3, 4.7], [1.1 * s, 0.05, 3.2], 0.72, 0.8), 0.1)); // calf
        o.push(add(k.cone([1.1 * s, 0.05, 3.2], [1.1 * s, 0.2, 0.8], 0.8, 0.5), 0.1));
        o.push(add(Ring(k.p(1.1 * s, 0.15, 1.35), k.dir(0.0, 0.0, 1.0), 0.55, cfg.pick(0.28, 0.45)), 0.05)); // anklet
        o.push(add(k.cone([1.1 * s, 0.4, 0.4], [1.2 * s, -0.75, 0.35], 0.55, 0.55), 0.15));
        for d in cfg.choose(vec![-0.45, -0.15, 0.15, 0.45], vec![-0.3, 0.3]) {
            o.push(add(k.cone([1.2 * s + d, -0.9, 0.3], [1.2 * s + 1.1 * d, -1.35, 0.25], toe, toe), 0.05));
        }
    }

    // right arm, the spear upright in the fist
    let haft = cfg.r_haft(0.5);
    let (shoulder, elbow, fist) = ([-1.9, -0.25, 14.0], [-3.1, 0.7, 11.6], [-2.6, -0.9, 9.8]);
    o.push(add(k.cone(shoulder, elbow, 0.82, 0.62), 0.25));
    o.push(add(k.cone(elbow, [-2.65, -0.65, 9.95], 0.64, 0.48), 0.08));
    let (foot, neck) = (k.p(fist[0], fist[1], -0.1), k.p(fist[0], fist[1], 19.6));
    o.push(add(Cone(foot, neck, haft, haft), 0.0));
    let flat = k.dir(1.0, 0.0, 0.0);
    let tip = neck + v(0.0, 0.0, 3.8);
    o.push(add(FlatCone::new(neck + v(0.0, 0.0, 0.9), tip, 0.95, cfg.r_feature(0.3), cfg.pick(0.7, 1.0), flat), 0.1));
    for dz in cfg.choose(vec![-0.45, 0.0, 0.45], vec![0.0]) {
        o.push(add(Ring(neck + v(0.0, 0.0, dz), v(0.0, 0.0, 1.0), haft + 0.1, cfg.pick(0.27, 0.5)), 0.04)); // binding
    }
    o.push(add(k.sphere([-2.62, -0.75, 9.85], 0.62), 0.08));
    for dz in cfg.choose(vec![-0.6, -0.2, 0.2, 0.6], vec![-0.5, 0.5]) {
        o.push(add(Ring(k.p(fist[0], fist[1], fist[2] + dz), v(0.0, 0.0, 1.0), haft + 0.08, cfg.pick(0.26, 0.45)), 0.03));
    }

    // left arm, the hand flat over the brow
    let (shoulder, elbow, wrist) = ([1.9, -0.35, 14.2], [3.9, -1.9, 15.2], [1.75, -2.75, 17.9]);
    o.push(add(k.cone(shoulder, elbow, 0.82, 0.62), 0.25));
    o.push(add(k.cone(elbow, wrist, 0.64, 0.45), 0.08));
    let rf = cfg.pick(0.27, 0.45);
    o.push(add(k.ell([1.2, -2.85, 18.15], [0.8, 0.75, 0.36]), 0.12));
    for y in cfg.choose(vec![-3.4, -3.0, -2.6], vec![-3.3, -2.65]) {
        o.push(add(k.cone([0.9, y, 18.2], [-0.9, y + 0.1, 18.2], rf, rf), 0.05));
    }
    // band on each upper arm
    for (a, b) in [([-1.9, -0.25, 14.0], [-3.1, 0.7, 11.6]), ([1.9, -0.35, 14.2], [3.9, -1.9, 15.2])] {
        let (a, b) = (k.at(V3(a)), k.at(V3(b)));
        o.push(add(Ring(a.lerp(b, 0.55), (b - a).unit(), 0.66, cfg.pick(0.27, 0.45)), 0.04));
    }
    // necklace of teeth
    o.push(add(Ring(k.p(0.0, -0.62, 14.75), k.dir(0.0, -0.45, 1.0), 0.95, cfg.pick(0.28, 0.45)), 0.05));
    if !cfg.fdm {
        for x in [-0.7, 0.0, 0.7] {
            let y = -1.62 + 0.35 * x * x;
            o.push(add(k.cone([x, y, 14.3], [0.9 * x, y - 0.12, 13.6], 0.28, 0.2), 0.04));
        }
    }

    o.extend(lookout_head(cfg, &Local::new(k.p(0.0, -1.35, 17.2), k.r * rot(4.0, 0.0, 0.0), 1.0)));
    o
}

/// The lookout's head: narrowed eyes under the hand, lips pressed together, a band with three feathers at the back.
fn lookout_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.25, 1.3, 1.5]), 0.1),
        add(h.ell([0.0, 0.4, 0.45], [1.45, 1.3, 1.3]), 0.05), // hair
        add(h.vine(&[[0.0, 1.2, 0.2], [0.0, 1.75, -1.0], [0.0, 1.6, -2.6]], &[0.8, 0.6, 0.45]), 0.2), // tail of hair
        add(h.ell([0.0, -0.95, -1.05], [0.62, 0.5, 0.48]), 0.15), // chin
        add(h.cone([0.0, -1.25, 0.3], [0.0, -1.55, -0.2], cfg.pick(0.24, 0.35), cfg.pick(0.32, 0.4)), 0.08),
        add(h.cone([-0.38, -1.27, -0.78], [0.38, -1.27, -0.78], cfg.pick(0.17, 0.3), cfg.pick(0.17, 0.3)), 0.06), // lips
        add(Ring(h.p(0.0, 0.2, 0.72), h.dir(0.0, 0.1, 1.0), 1.25, cfg.pick(0.32, 0.5)), 0.05),
    ];
    let vane = cfg.pick(0.65, 1.0);
    for (x, z) in [(-1.3, 3.6), (0.0, 4.3), (1.3, 3.6)] {
        let (root, tip) = (h.p(0.35 * x, 1.3, 0.7), h.p(x, 2.3, z));
        o.push(add(FlatCone::new(root, tip, 0.42, 0.6, vane, h.dir(1.0, 0.0, 0.0)), 0.06));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.5 * s, -1.0, 0.18], cfg.pick(0.32, 0.4)), 0.02));
        o.push(add(h.ell([1.25 * s, 0.1, -0.1], [0.3, 0.42, 0.55]), 0.06)); // ear
        if !cfg.fdm {
            // the slit of the eye, and a line down from the corner of the mouth
            o.push(sub(h.cone([0.28 * s, -1.34, 0.16], [0.74 * s, -1.24, 0.18], 0.09, 0.09), 0.02));
            o.push(sub(h.cone([0.55 * s, -1.28, -0.72], [0.66 * s, -1.15, -1.0], 0.09, 0.07), 0.03));
        }
    }
    o
}

/// The jaguar, seated behind the lookout: it looks where he looks, the left forepaw over its eyes. The end of its tail lies
/// against his heel.
fn jaguar(cfg: &Cfg, zt: f64) -> Vec<Op> {
    let k = Local::new(v(-0.4, -1.6, zt), rot(0.0, 0.0, GAZE), 1.0);
    // rosettes: raised rings in staggered rows round the body
    let amp = cfg.pick(0.16, 0.0);
    let spots = move |p: V3| {
        let q = k.local(p);
        let row = (q[2] / 1.45).floor();
        let shift = if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let along = q[0].atan2(-q[1]) * 1.9 / 1.55 + shift;
        let d = (1.55 * (along - along.floor() - 0.5)).hypot(q[2] - 1.45 * (row + 0.5));
        -amp * (1.0 - ((d - 0.46) / 0.24).powi(2)).max(0.0)
    };
    let coat = |r: f64| if cfg.fdm { r.max(0.5) } else { r };
    let trunk = [[0.0, 1.4, 1.75], [0.0, 1.0, 3.8], [0.0, -0.1, 6.2], [0.0, -0.9, 8.2], [0.0, -1.3, 9.6]];
    let mut o = vec![
        add(Displace(k.vine(&trunk, &[1.75, 1.8, 1.8, 1.4, 1.2]), spots, 0.17), 0.0),
        add(k.ell([0.0, -1.0, 6.3], [1.35, 1.2, 1.7]), 0.4), // breast
    ];
    for s in [-1.0, 1.0] {
        o.push(add(Displace(k.ell([1.45 * s, 0.6, 1.75], [0.95, 1.9, 1.7]), spots, 0.17), 0.25)); // haunch
        o.push(add(k.ell([1.65 * s, -1.4, 0.45], [0.7, 1.05, 0.55]), 0.12)); // hind foot
    }
    // right foreleg on the deck
    o.push(add(k.cone([-0.95, -0.7, 6.3], [-0.95, -1.75, 3.6], 0.95, 0.7), 0.3));
    o.push(add(k.cone([-0.95, -1.75, 3.6], [-0.9, -1.9, 0.7], 0.7, 0.58), 0.08));
    o.push(add(k.ell([-0.9, -2.2, 0.45], [0.78, 0.95, 0.55]), 0.1));
    // left foreleg up to the brow
    o.push(add(k.cone([1.0, -0.8, 6.5], [2.75, -1.6, 7.8], 0.95, 0.72), 0.3));
    o.push(add(k.cone([2.75, -1.6, 7.8], [1.95, -3.0, 11.0], 0.72, 0.55), 0.08));
    o.push(add(k.ell([1.05, -3.25, 11.8], [1.15, 0.8, 0.5]), 0.12));
    // toes of both paws
    let toe = cfg.pick(0.32, 0.5);
    for d in cfg.choose(vec![-0.48, 0.0, 0.48], vec![-0.42, 0.42]) {
        o.push(add(k.sphere([-0.9 + d, -3.0 + 0.4 * d.abs(), 0.38], toe), 0.04));
        o.push(add(k.sphere([0.3 * d.abs(), -3.25 + d, 11.8], toe), 0.04));
    }
    // tail over the deck to the lookout's left heel
    let floor = zt + 0.5;
    let line = [
        k.p(0.0, 2.6, 1.0),
        v(-1.6, 2.5, floor),
        v(-4.4, 2.2, floor),
        v(-6.4, -0.2, floor),
        v(-5.9, -3.2, floor),
        v(-4.4, -4.7, floor + 0.5),
        v(-3.9, -5.7, floor + 1.7),
    ];
    o.push(add(crate::kits::sculpt::vine(&line, &[0.75, 0.68, 0.62, 0.6, 0.58, 0.55, 0.6]), 0.2));
    if !cfg.fdm {
        for p in [v(-3.0, 2.45, floor), v(-5.65, 1.1, floor), v(-6.3, -1.7, floor), v(-5.2, -4.0, floor + 0.2)] {
            o.push(add(Sphere(p, 0.72), 0.1)); // rings of the tail
        }
    }

    // head
    let h = Local::new(k.p(0.0, -1.6, 10.6), k.r * rot(4.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.75, 1.55, 1.45]), 0.25));
    o.push(add(h.ell([0.0, -1.25, -0.5], [0.95, 0.95, 0.7]), 0.2)); // muzzle
    o.push(add(h.ell([0.0, -1.35, -1.0], [0.7, 0.7, 0.42]), 0.1)); // chin
    o.push(add(h.cone([0.0, -1.1, 0.35], [0.0, -2.0, -0.12], 0.5, 0.36), 0.12));
    o.push(add(h.ell([0.0, -2.15, -0.15], [0.42, 0.28, 0.27]), 0.04)); // nose
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.45 * s, -1.75, -0.6], [0.52, 0.45, 0.42]), 0.06)); // lip pads
        o.push(add(h.ell([1.25 * s, 0.3, 1.25], [0.62, coat(0.42), 0.68]), 0.1)); // round ears
        o.push(add(h.sphere([0.75 * s, -1.2, 0.3], cfg.pick(0.34, 0.42)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.ell([1.25 * s, -0.12, 1.35], [0.34, 0.2, 0.36]), 0.05));
            o.push(sub(h.sphere([0.72 * s, -1.55, 0.27], 0.13), 0.02));
            o.push(sub(h.cone([0.06 * s, -2.15, -0.82], [0.75 * s, -1.75, -0.98], 0.09, 0.08), 0.03)); // mouth
        }
    }
    o
}

/// The monkey on the drum, whose hide is at z: one beater high, one on the hide, the mouth wide open.
fn monkey(cfg: &Cfg, z: f64) -> Vec<Op> {
    let k = Local::new(v(DRUM[0], DRUM[1] + 0.2, z), rot(0.0, 0.0, -30.0), 1.0);
    let limb = cfg.r_haft(0.48);
    let mut o = vec![
        add(k.vine(&[[0.0, 0.7, 0.9], [0.0, 0.7, 2.2], [0.0, 0.25, 3.6], [0.0, -0.1, 4.6]], &[1.15, 1.1, 1.1, 0.7]), 0.0),
        // tail over the edge of the drum, curled at the end
        add(
            k.vine(
                &[[0.3, 1.5, 0.6], [1.0, 2.9, 0.4], [1.5, 3.8, -0.4], [1.3, 4.1, -2.2], [0.5, 4.2, -3.0], [-0.2, 4.1, -2.4]],
                &[0.55, limb, limb, limb, limb, limb],
            ),
            0.12,
        ),
    ];
    for s in [-1.0, 1.0] {
        // legs drawn up, the feet on the hide
        o.push(add(k.cone([0.7 * s, 0.5, 1.0], [1.75 * s, -0.7, 2.2], 0.75, 0.55), 0.15));
        o.push(add(k.cone([1.75 * s, -0.7, 2.2], [1.5 * s, -0.7, 0.5], 0.55, limb), 0.06));
        o.push(add(k.cone([1.5 * s, -0.5, 0.3], [1.6 * s, -1.8, 0.28], 0.45, 0.45), 0.08));
    }
    // arms and beaters
    let stick = cfg.r_haft(0.45);
    for (shoulder, elbow, hand, end) in [
        ([-0.95, 0.2, 3.8], [-2.4, 0.0, 4.6], [-2.3, -0.5, 6.7], [-1.3, -1.3, 9.3]),
        ([0.95, 0.2, 3.8], [2.5, -0.5, 3.4], [1.5, -2.0, 2.6], [0.0, -2.0, 0.55]),
    ] {
        o.push(add(k.cone(shoulder, elbow, 0.62, limb), 0.15));
        o.push(add(k.cone(elbow, hand, limb, limb), 0.05));
        o.push(add(k.sphere(hand, 0.68), 0.06));
        let (a, b) = (k.at(V3(hand)), k.at(V3(end)));
        o.push(add(Cone(a - (b - a).unit() * 1.1, b, stick, stick), 0.03));
        o.push(add(Sphere(b, 0.8), 0.05));
    }

    // head turned to the lookout
    let h = Local::new(k.p(0.0, -0.35, 5.6), k.r * rot(-6.0, 0.0, -8.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.2, 1.15, 1.2]), 0.15));
    o.push(add(h.ell([0.0, -0.75, -0.6], [0.85, 0.75, 0.95]), 0.12)); // muzzle, stretched by the scream
    o.push(sub(h.ell([0.0, -1.5, -0.85], [0.48, 0.65, 0.5]), 0.04));
    o.push(add(h.cone([-0.6, -0.95, 0.62], [0.6, -0.95, 0.62], cfg.pick(0.24, 0.35), cfg.pick(0.24, 0.35)), 0.1)); // brow
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.3 * s, 0.1, 0.05], [0.45, cfg.pick(0.34, 0.5), 0.58]), 0.06));
        o.push(add(h.sphere([0.42 * s, -0.95, 0.22], cfg.pick(0.32, 0.4)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.42 * s, -1.27, 0.2], 0.13), 0.02));
            // tuft of hair on the crown
            o.push(add(h.cone([0.15 * s, -0.1, 1.0], [0.4 * s, 0.1, 1.75], 0.4, 0.3), 0.1));
        }
    }
    o
}

/// Muddy paw prints from the ladder to the jaguar.
fn paw_prints(cfg: &Cfg, zt: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let mut m = Vec::new();
    for (x, y) in [(-0.9, -9.7), (0.8, -8.7), (-0.8, -7.4), (0.7, -6.3)] {
        m.push(s.scale(0.65, 0.5, 0.3).translate(x, y, zt));
        for (dx, dy) in [(-0.68, 0.45), (-0.25, 0.85), (0.25, 0.85), (0.68, 0.45)] {
            m.push(s.scale(0.28, 0.32, 0.3).translate(x + dx, y + dy, zt));
        }
    }
    union(&m)
}
