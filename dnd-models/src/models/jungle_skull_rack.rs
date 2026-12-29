//! Trophy Skull Rack (#126), 2x1, one piece (solid scenery): skull-frieze platform, timber rack, two standards.
//! A tomb robber hides in the place of a skull, his chin on the middle pole. A coati compares him with the skull he took
//! out, and a king vulture on the top beam looks down at him.
use crate::geom::{rot, v, M3, V3};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{broadleaf, flags, jar, jungle_plate, litter, root, serpent_head, skull_relief, stair, tier, vine, Surface, SIDES};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::kits::underdark::{ball, filled, inset, lathe, polar, Area, PH};
use crate::kits::village::{bx, cyl, cyl_x, diff, hull_points, solid, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Field, Op, Ring};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 126;
    let mut rng = Rng::new(seed as u64);
    let r0 = [-23.6, 23.6, -4.6, 11.8];
    let zp = PH + 12.0;
    let w = 9.0;
    let sk = w / 2.0 + 2.4 + 1.0;
    let plate = jungle_plate(
        cfg,
        2.0,
        1.0,
        seed,
        &[Area::Rect(inset(r0, -0.3)), Area::Rect([-7.0, 7.0, -12.5, -4.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let body = tier(cfg, r0, PH, zp, "stud", &mut rng, &[], 0.4, &[]);
    let zt = PH + 0.4 * (zp - PH);
    let rt = inset(r0, 0.45 * (zt - PH) - 0.9);
    // borders of at least 1.1 mm round the sunk band
    let (za, zb) = (zt + 2.0, zp - 1.4);
    let mut cut = Vec::new();
    let mut add_ = Vec::new();
    // skull size that fills the band
    let hs = (zb - za) / 1.3 * 0.92;
    for s in SIDES.iter().copied() {
        let l = side_len(s, rt);
        let spans =
            if s == "front" { vec![[-l / 2.0 + 1.5, -sk], [sk, l / 2.0 - 1.5]] } else { vec![[-l / 2.0 + 1.5, l / 2.0 - 1.5]] };
        for [c, d] in spans.iter().copied() {
            cut.push(on_side(&bx(c, d, -1.0, 0.7, za, zb), s, rt));
            let k = (((d - c) / (hs * 1.25)).floor() as i64).max(1);
            add_.extend((0..k).map(|i| {
                on_side(
                    &skull_relief(cfg, c + (i as f64 + 0.5) * (d - c) / k as f64, (za + zb) / 2.0 + 0.1, hs, -0.1, 1.0),
                    s,
                    rt,
                )
            }));
        }
    }
    let body = union(&[vec![diff(&body, &cut)], add_].concat());
    let st = stair(cfg, 0.0, w, -12.2, PH, -2.6, zp, 7, 2.4, 1.3);
    let m = union(&[plate, body, st]);
    let m = diff(&m, &[flags(cfg, r0[0] + 0.6, r0[1] - 0.6, r0[2] + 0.6, r0[3] - 0.6, zp, &mut rng, 5.5, 0.4)]);
    // rack: four posts, a top beam, three poles of skulls
    let yr = 5.4;
    let pw = 1.25;
    let zr0 = zp;
    let h = 27.0;
    let xs = [-18.0, -6.0, 6.0, 18.0];
    let mut rk = xs.into_iter().map(|x| bx(x - pw, x + pw, yr - pw, yr + pw, zr0 - 0.3, zr0 + h)).collect::<Vec<_>>();
    rk.extend(
        xs.into_iter().map(|x| lathe(cfg, &[[0.0, -0.2], [2.4, -0.2], [2.4, 0.8], [1.6, 1.6], [0.0, 1.6]], x, yr, zr0, 20)),
    );
    rk.push(bx(-20.6, 20.6, yr - 1.5, yr + 1.5, zr0 + h - 0.1, zr0 + h + 2.4));
    // cord bindings, 45-degree edges
    rk.extend(xs.into_iter().flat_map(|x| {
        [zr0 + 4.0, zr0 + 7.5, zr0 + 15.0, zr0 + 22.5].into_iter().map(move |z0| {
            hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|a| {
                        [-1.0, 1.0].into_iter().flat_map(move |b| {
                            [(pw, -0.4), (pw + 0.4, 0.0), (pw + 0.4, 1.1), (pw, 1.5)]
                                .into_iter()
                                .map(move |(e, c)| v(x + a * e, yr + b * e, z0 + c))
                        })
                    })
                    .collect::<Vec<_>>(),
            )
        })
    }));
    let mut rk = vec![union(&rk)];
    let rp = cfg.pick(0.6, 0.65);
    let mut sk_n = 0.0;
    for zz in [zr0 + 8.0, zr0 + 15.5, zr0 + 23.0] {
        rk.push(cyl_x(yr, zz, rp, -19.4, 19.4, 16));
        for [x0, x1] in [[-16.75, -7.25], [-4.75, 4.75], [7.25, 16.75]] {
            let k = if x1 - x0 < 10.0 { 2 } else { 3 };
            for i in 0..k {
                let xc = x0 + (i as f64 + 0.5) * (x1 - x0) / k as f64;
                let turn = rng.uniform(-14.0, 14.0);
                // the place of the robber's head
                if zz == zr0 + HIDE[1] && xc == HIDE[0] {
                    continue;
                }
                rk.push(skull(cfg, xc, yr, zz - 0.2, if k == 2 { 3.4 } else { 3.0 }, turn));
                sk_n += 1.0;
            }
        }
    }
    assert!(sk_n >= 12.0);
    // two feathered standards and offering bowls at the front
    let mut fx = [-1.0, 1.0].into_iter().map(|q| standard(cfg, q * 20.4, -1.6, zp - 0.1, 26.0)).collect::<Vec<_>>();
    fx.extend([-1.0, 1.0].into_iter().map(|q| jar(cfg, q * 12.0, -2.0, zp - 0.1, 2.0, 5.0)));
    fx.extend([-1.0, 1.0].into_iter().map(|q| serpent_head(cfg, q * 6.2, -11.4, PH - 0.1, 0.62, 0.0)));
    let m = union(&[vec![m.clone()], rk, fx].concat());
    let sf = Surface::new(&m);
    let gr = vec![
        vine(cfg, &sf, &[[-22.0, PH + 1.0], [-19.0, PH + 5.0], [-21.0, PH + 10.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[20.0, PH + 1.0], [17.0, PH + 6.0], [20.0, PH + 10.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(cfg, &sf, &[[10.0, PH + 0.5], [13.0, PH + 6.0], [11.0, PH + 11.0]], Some(180.0), 1.6, 0.8, 1.8, 0.25),
        vine(cfg, &sf, &[[-8.0, PH + 1.0], [-12.0, PH + 6.0], [-9.0, PH + 10.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[0.0, PH + 1.0], [3.0, PH + 6.0], [0.5, PH + 10.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        root(cfg, &sf, &[[2.0, PH + 0.5], [-1.0, PH + 6.0], [2.0, PH + 11.0]], Some(-90.0), 1.5, 0.8, 1.8, 0.25),
        broadleaf(cfg, -21.0, -9.4, PH + 0.2, 3.2, &mut rng, 5, 52.0),
        broadleaf(cfg, 21.0, -9.4, PH + 0.2, 3.2, &mut rng, 5, 52.0),
        litter(cfg, &sf, &[[-24.0, -8.0, -12.2, -6.0], [8.0, 24.0, -12.2, -6.0]], 8, &mut rng, [2.6, 3.8]),
    ];
    let coati_at = Local::new(v(-4.3, -0.4, zp), rot(0.0, 0.0, 110.0), 1.0);
    let held = coati_at.p(0.0, -3.0, 6.3);
    let mut scene = [robber(cfg, zp), coati(cfg, &coati_at), vulture(cfg, zr0 + h + 2.3)]
        .iter()
        .map(|ops| solid(Field::from_ops(ops, cfg.vox(0.1), 0.5)))
        .collect::<Vec<_>>();
    scene.push(skull(cfg, held[0], held[1], held[2], 3.4, 10.0));
    // coins from the hole in the sack, from the stair to the robber; sunk below the joints of the flags
    let (rc, hc) = (cfg.pick(0.6, 0.75), cfg.pick(0.35, 0.6));
    scene.extend(
        [[0.8, -3.0], [1.9, -1.5], [2.6, 0.3], [2.2, 2.2], [2.9, 4.1], [4.0, 6.6]]
            .into_iter()
            .map(|[x, y]| cyl(x, y, zp - 0.5, rc, hc + 0.5, 20)),
    );
    filled(vec![("rack", &union(&[vec![m], gr, scene].concat()) ^ &bx(-25.3, 25.3, -12.6, 12.6, 0.0, 200.0))])
}

/// The gap in the rack: x, and height of the pole above the platform.
const HIDE: [f64; 2] = [2.375, 15.5];

/// The tomb robber behind the rack, the platform at z: chin on the pole, the right hand round it, the left hand at the neck
/// of his sack. The hat hangs on his back.
fn robber(cfg: &Cfg, z: f64) -> Vec<Op> {
    let k = Local::new(v(HIDE[0], 8.7, z), M3::ID, 1.0);
    let mut o = vec![
        // hips, belly and chest, the neck stretched forward
        add(k.ell([0.0, 0.4, 8.5], [1.6, 1.2, 1.3]), 0.0),
        add(k.cone([0.0, 0.35, 9.0], [0.0, 0.1, 11.4], 1.15, 1.3), 0.3),
        add(k.ell([0.0, -0.1, 12.6], [1.85, 1.3, 1.75]), 0.4),
        add(k.cone([-1.5, -0.2, 13.7], [1.5, -0.2, 13.7], 0.75, 0.75), 0.3),
        add(k.cone([0.0, -0.9, 14.0], [0.0, -2.6, 16.2], 0.85, 0.8), 0.25),
        // belt and the hem of the shirt
        add(Ring(k.p(0.0, 0.35, 9.3), k.dir(0.0, 0.0, 1.0), 1.25, cfg.pick(0.35, 0.5)), 0.05),
        add(k.cone([0.0, 0.4, 8.9], [0.0, 0.4, 7.7], 1.4, 1.45), 0.1),
    ];
    // trousers and boots
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.8 * s, 0.4, 8.0], [1.0 * s, 0.05, 4.7], 1.05, 0.8), 0.25));
        o.push(add(k.cone([1.0 * s, 0.05, 4.7], [1.0 * s, 0.35, 1.0], 0.8, 0.68), 0.1));
        o.push(add(Ring(k.p(1.0 * s, 0.15, 3.5), k.dir(0.0, 0.0, 1.0), 0.68, cfg.pick(0.32, 0.5)), 0.06)); // boot top
        o.push(add(k.cone([1.0 * s, 0.5, 0.5], [1.15 * s, -0.95, 0.4], 0.65, 0.58), 0.15));
    }

    // right arm up to the pole, the fingers over it
    let (elbow, hand) = ([-3.1, -0.7, 12.3], [-2.4, -2.55, 15.4]);
    o.push(add(k.cone([-1.85, -0.2, 13.7], elbow, 0.82, 0.66), 0.25));
    o.push(add(k.cone(elbow, hand, 0.62, 0.48), 0.08));
    o.push(add(k.sphere(hand, 0.62), 0.08));
    let rf = cfg.pick(0.27, 0.42);
    for d in cfg.choose(vec![-0.42, -0.14, 0.14, 0.42], vec![-0.3, 0.3]) {
        let x = hand[0] + d;
        let path = [[x, -2.65, 15.95], [x, -3.25, 16.3], [x, -3.9, 16.05], [x, -4.05, 15.3]];
        o.push(add(k.vine(&path, &[rf; 4]), 0.03));
    }
    // left arm down to the sack
    let (elbow, hand) = ([3.4, 0.9, 11.4], [3.9, 0.7, 8.8]);
    o.push(add(k.cone([1.85, -0.1, 13.7], elbow, 0.82, 0.66), 0.25));
    o.push(add(k.cone(elbow, hand, 0.62, 0.48), 0.08));
    // the sack: lumpy, gathered under the fist, the mouth flopping outward
    o.push(add(k.ell([3.95, 0.7, 2.4], [2.1, 1.85, 2.6]), 0.05));
    o.push(add(k.ell([3.95, 0.7, 4.6], [1.5, 1.4, 1.7]), 0.5));
    o.push(add(k.cone([3.95, 0.7, 5.6], [3.9, 0.7, 8.6], 0.85, 0.62), 0.4));
    o.push(add(k.cone([3.95, 0.7, 9.0], [4.8, 0.7, 10.0], 0.6, 0.85), 0.1));
    for (q, r) in [([5.4, 1.2, 3.4], 0.95), ([4.4, 2.0, 1.9], 0.9), ([3.3, 1.8, 3.6], 0.8), ([4.9, -0.4, 2.0], 0.8)] {
        o.push(add(k.sphere(q, r), 0.25));
    }
    o.push(add(k.sphere(hand, 0.72), 0.06));
    for z in cfg.choose(vec![8.35, 8.75, 9.15], vec![8.5, 9.1]) {
        o.push(add(Ring(k.p(3.9, 0.7, z), k.dir(0.0, 0.0, 1.0), 0.62, cfg.pick(0.26, 0.42)), 0.03));
    }
    // hat on the back, its cord over the shoulders
    o.push(add(k.ell_r([0.0, 1.35, 12.2], [2.25, cfg.pick(0.4, 0.6), 2.25], rot(6.0, 0.0, 0.0)), 0.05));
    o.push(add(k.ell([0.0, 1.85, 12.15], [1.2, 1.0, 1.2]), 0.1));
    o.push(add(Ring(k.p(0.0, 1.6, 12.2), k.dir(0.0, 1.0, 0.0), 1.2, cfg.pick(0.28, 0.45)), 0.04));
    let cord = cfg.pick(0.3, 0.45);
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[0.8 * s, 1.35, 13.7], [0.95 * s, 0.2, 14.4], [0.6 * s, -1.0, 14.75]], &[cord; 3]), 0.06));
    }

    o.extend(robber_head(cfg, &Local::new(k.p(0.0, -3.1, 17.3), M3::ID, 1.0)));
    o
}

/// His head: bald, the cheeks sucked in, the teeth bared like those of the skulls beside him, the left eye shut, the right
/// one wide open toward the coati. Only the moustache does not fit.
fn robber_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.05, 0.15], [1.3, 1.35, 1.4]), 0.0),
        add(h.ell([0.0, -0.75, -0.95], [0.78, 0.65, 0.6]), 0.2), // jaw
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.75 * s, -0.95, -0.2], [0.38, 0.35, 0.28]), 0.12)); // cheekbone
        o.push(add(h.ell([1.28 * s, 0.15, -0.05], [0.32, 0.42, 0.52]), 0.06)); // ear
    }
    // teeth: a band across the mouth, notched in resin
    let band = cfg.pick(0.3, 0.38);
    o.push(add(h.cone([-0.5, -1.18, -1.02], [0.5, -1.18, -1.02], band, band), 0.03));
    // nose
    o.push(add(h.cone([0.0, -1.25, 0.3], [0.0, -1.6, -0.2], cfg.pick(0.24, 0.35), cfg.pick(0.34, 0.42)), 0.08));
    // moustache with turned-up ends
    let (r0, r1) = (cfg.pick(0.3, 0.38), cfg.pick(0.24, 0.35));
    for s in [-1.0, 1.0] {
        let path = [[0.1 * s, -1.5, -0.36], [0.8 * s, -1.4, -0.44], [1.35 * s, -1.2, -0.25], [1.5 * s, -1.15, 0.15]];
        o.push(add(h.vine(&path, &[r0, r0, r1, r1]), 0.05));
    }
    // the open eye, and the lids of the shut one
    o.push(add(h.sphere([-0.5, -1.0, 0.3], cfg.pick(0.4, 0.45)), 0.02));
    o.push(add(h.sphere([0.5, -1.0, 0.25], cfg.pick(0.36, 0.42)), 0.05));
    // brows: the right one high, the left one pressed down
    let brow = cfg.pick(0.2, 0.32);
    o.push(add(h.cone([-0.2, -1.2, 0.85], [-0.9, -0.95, 0.9], brow, brow), 0.05));
    o.push(add(h.cone([0.2, -1.3, 0.6], [0.95, -1.0, 0.62], brow, brow), 0.05));
    if !cfg.fdm {
        for x in [-0.48, -0.16, 0.16, 0.48] {
            o.push(sub(h.cone([x, -1.46, -1.35], [x, -1.46, -0.7], 0.11, 0.11), 0.01));
        }
        o.push(sub(h.cone([-0.7, -1.46, -1.02], [0.7, -1.46, -1.02], 0.1, 0.1), 0.01));
        o.push(sub(h.sphere([-0.54, -1.42, 0.22], 0.14), 0.02)); // pupil, looking down at the coati
        o.push(sub(h.cone([0.22, -1.34, 0.16], [0.8, -1.22, 0.2], 0.1, 0.1), 0.02));
        // crow's feet, and a drop of sweat on the scalp
        for z in [0.0, 0.35] {
            o.push(sub(h.cone([0.95, -0.98, 0.18], [1.2, -0.68, z], 0.07, 0.05), 0.02));
        }
        o.push(add(h.cone([0.55, -0.95, 1.12], [0.52, -0.75, 1.42], 0.24, 0.12), 0.02));
    }
    o
}

/// The coati, upright on its haunches in the frame k: it holds a skull (centered at 0, -3.0, 6.3) in its forepaws and looks
/// up at the robber.
fn coati(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let trunk = [[0.0, 1.0, 1.6], [0.0, 0.9, 3.4], [0.0, 0.3, 5.4], [0.0, -0.3, 7.2]];
    let tail = [[0.0, 2.0, 0.8], [0.0, 3.5, 0.7], [0.0, 4.2, 2.9], [0.0, 4.0, 5.6], [0.0, 3.6, 8.0], [0.0, 4.2, 9.4]];
    let rt = [0.8, 0.75, 0.7, 0.65, 0.6, 0.5];
    let mut o = vec![
        add(k.vine(&trunk, &[1.6, 1.6, 1.35, 0.95]), 0.0),
        add(k.ell([0.0, -0.2, 3.4], [1.15, 0.9, 1.7]), 0.3), // belly
        add(k.vine(&tail, &rt), 0.2),
    ];
    if !cfg.fdm {
        // rings of the tail
        for (q, r) in [([0.0, 4.2, 2.9], 0.82), ([0.0, 4.13, 4.3], 0.79), ([0.0, 4.0, 5.6], 0.77), ([0.0, 3.76, 6.9], 0.74)] {
            o.push(add(k.sphere(q, r), 0.08));
        }
    }
    let toe = cfg.pick(0.27, 0.45);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.3 * s, 0.4, 1.6], [0.8, 1.6, 1.5]), 0.25)); // haunch
        o.push(add(k.ell([1.45 * s, -1.3, 0.42], [0.55, 1.15, 0.5]), 0.12)); // hind foot
        // foreleg and the paw at the side of the skull
        o.push(add(k.cone([0.85 * s, -0.1, 6.0], [2.0 * s, -1.1, 4.7], 0.75, 0.55), 0.25));
        o.push(add(k.cone([2.0 * s, -1.1, 4.7], [1.4 * s, -2.6, 5.4], 0.55, 0.45), 0.08));
        o.push(add(k.ell([1.35 * s, -2.75, 5.5], [0.5, 0.65, 0.5]), 0.08));
        for d in cfg.choose(vec![-0.36, 0.0, 0.36], vec![-0.3, 0.3]) {
            o.push(add(k.sphere([1.45 * s + d, -2.4, 0.3], toe), 0.05));
            o.push(add(k.cone([1.4 * s, -2.9, 5.5 + d], [1.3 * s, -3.6, 5.6 + d], toe, toe), 0.04));
        }
    }

    // head, turned to the robber and up
    let h = Local::new(k.p(0.0, -0.7, 8.6), rot(-42.0, 0.0, 139.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.12, 1.2, 1.0]), 0.3));
    o.push(add(h.cone([0.0, -0.75, -0.1], [0.0, -2.7, -0.05], 0.7, 0.42), 0.2)); // the long snout
    o.push(add(h.ell([0.0, -2.95, 0.12], [0.42, 0.38, 0.36]), 0.06)); // its turned-up tip
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.85 * s, 0.4, 0.8], [0.45, cfg.pick(0.34, 0.5), 0.48]), 0.08));
        o.push(add(h.sphere([0.56 * s, -0.82, 0.38], cfg.pick(0.34, 0.42)), 0.03));
        if !cfg.fdm {
            o.push(sub(h.ell([0.87 * s, 0.05, 0.9], [0.25, 0.16, 0.26]), 0.04));
            o.push(sub(h.sphere([0.62 * s, -1.13, 0.46], 0.13), 0.02));
            o.push(sub(h.cone([0.1 * s, -2.8, -0.32], [0.55 * s, -1.2, -0.42], 0.08, 0.08), 0.02)); // mouth
            o.push(sub(h.sphere([0.16 * s, -3.3, 0.14], 0.11), 0.02)); // nostril
        }
    }
    o
}

/// The king vulture on the top beam, whose upper side is at z: wings folded, the bare neck bent over the edge.
fn vulture(cfg: &Cfg, z: f64) -> Vec<Op> {
    let k = Local::new(v(HIDE[0], 5.2, z), M3::ID, 1.0);
    let mut o = vec![
        add(k.ell_r([0.0, 0.7, 3.4], [1.8, 1.55, 2.6], rot(18.0, 0.0, 0.0)), 0.0),
        // tail behind the beam
        add(FlatCone::new(k.p(0.0, 1.7, 2.3), k.p(0.0, 3.2, -1.2), 0.9, 1.35, cfg.pick(0.8, 1.1), k.dir(1.0, 0.0, 0.0)), 0.2),
        add(Ring(k.p(0.0, -0.75, 5.1), k.dir(0.0, -0.8, 0.6), 0.8, cfg.pick(0.42, 0.55)), 0.12), // ruff
        add(k.vine(&[[0.0, -0.2, 4.7], [0.0, -1.7, 5.6], [0.0, -2.9, 4.9], [0.0, -3.2, 3.5]], &[0.85, 0.65, 0.58, 0.6]), 0.12),
    ];
    let toe = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        // wing: shoulder and folded pinions
        o.push(add(k.ell_r([1.6 * s, 0.7, 3.5], [0.7, 1.4, 2.5], rot(24.0, 0.0, 0.0)), 0.12));
        o.push(add(k.cone([1.5 * s, 1.3, 2.4], [0.9 * s, 2.6, 0.5], 0.75, 0.5), 0.2));
        if !cfg.fdm {
            for (y, z) in [(-0.1, 2.6), (0.55, 2.3), (1.2, 2.1)] {
                o.push(sub(k.cone([2.25 * s, y - 0.3, z + 1.4], [1.95 * s, y + 0.5, z - 0.9], 0.14, 0.1), 0.04));
            }
        }
        // legs and toes on the beam
        o.push(add(k.cone([0.75 * s, 0.1, 1.8], [0.75 * s, -0.1, 0.3], 0.7, 0.5), 0.15));
        for d in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.4, 0.4]) {
            o.push(add(k.cone([0.75 * s, -0.1, 0.3], [0.75 * s + d, -1.0, 0.2], toe, toe), 0.05));
        }
    }

    // head, looking down
    let h = Local::new(k.p(0.0, -3.3, 3.2), rot(62.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.78, 0.95, 0.8]), 0.1));
    let tip = cfg.pick(0.3, 0.5);
    o.push(add(h.cone([0.0, -0.7, -0.05], [0.0, -1.6, -0.05], 0.48, 0.38), 0.08));
    o.push(add(h.cone([0.0, -1.6, -0.05], [0.0, -1.8, -0.55], cfg.pick(0.36, 0.5), tip), 0.04)); // hook
    o.push(add(h.sphere([0.0, -1.0, 0.5], cfg.pick(0.36, 0.5)), 0.06)); // the wattle on the beak
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.55 * s, -0.45, 0.25], cfg.pick(0.32, 0.4)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.82 * s, -0.62, 0.27], 0.12), 0.02));
        }
    }
    o
}

/// Free-standing skull facing local -Y (turned by ang), cranium centered on (x, y, z): about 0.85 s wide. Cranium and
/// jaw are ellipsoids; the eye sockets and nose hole are dimples centered on the cranium's surface.
fn skull(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let (rx, ry, rz) = (0.425 * s, 0.5 * s, 0.46 * s);
    let m = vec![
        ball(cfg, 0.0, 0.0, 0.0, 1.0, [rx, ry, rz], 24),
        ball(cfg, 0.0, -0.24 * s, -0.36 * s, 1.0, [0.27 * s, 0.27 * s, 0.22 * s], 18),
    ];
    let (er, xo) = ((0.13 * s).max(cfg.pick(0.4, 0.5)), cfg.pick(0.24, 0.27) * s);
    // FDM: no nose hole
    let holes = [
        vec![v(-xo, -0.02 * s, er), v(xo, -0.02 * s, er)],
        if cfg.fdm { Vec::new() } else { vec![v(0.0, -0.2 * s, (0.08 * s).max(0.3))] },
    ]
    .concat();
    let mut cut = Vec::new();
    for V3([xe, ze, r]) in holes.iter().copied() {
        let ye = -ry * (1.0 - (xe / rx).powi(2) - (ze / rz).powi(2)).max(0.0).sqrt();
        cut.push(ball(cfg, xe, ye - 0.1, ze, r, [1.0, 1.0, 1.1], 12));
    }
    diff(&union(&m), &cut).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Flat feather in the XZ plane rising from the origin along +Z: narrow quill, broad vane, blunt tip.
fn feather(l: f64, w: f64, t: f64) -> Manifold {
    hull_points(
        &[-t / 2.0, t / 2.0]
            .into_iter()
            .flat_map(|q| {
                [[-0.25 * w, 0.0], [0.25 * w, 0.0], [-0.5 * w, 0.6 * l], [0.5 * w, 0.6 * l], [-0.3 * w, l], [0.3 * w, l]]
                    .into_iter()
                    .map(move |[a, b]| v(a, q, b))
            })
            .collect::<Vec<_>>(),
    )
}

/// Feathered standard: stone socket, bound pole, a collar of plumes and a fan of feathers over a knob.
fn standard(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    let t = cfg.pick(1.15, 1.35);
    let r = cfg.pick(0.95, 1.05);
    let mut m =
        vec![lathe(cfg, &[[0.0, -0.3], [2.6, -0.3], [2.6, 1.0], [1.8, 2.2], [0.0, 2.2]], x, y, z, 24), cyl(x, y, z, r, h, 16)];
    m.extend([6.0, 6.0 + 0.6 * h / 2.0, h * 0.62].into_iter().map(|q| cyl(x, y, z + q, r + 0.35, 1.0, 16)));
    // plume collar, rising 25 degrees out
    let zc = z + h * 0.62 + 0.8;
    m.extend(
        (0..360)
            .step_by(60)
            .map(|a| feather(5.0, 1.8, t).rotate(25.0, 0.0, 0.0).rotate(0.0, 0.0, a as f64).translate(x, y, zc - 0.6)),
    );
    let zt = z + h;
    m.push(ball(cfg, x, y, zt, 1.4, [1.0, 1.0, 1.1], 14));
    m.extend(
        [-40.0, -26.0, -13.0, 0.0, 13.0, 26.0, 40.0]
            .into_iter()
            .map(|a: f64| feather(if a.abs() < 30.0 { 6.4 } else { 5.4 }, 2.0, t).rotate(0.0, a, 0.0).translate(x, y, zt + 0.4)),
    );
    m.extend((0..360).step_by(60).map(|a| {
        let p = polar(x, y, 0.9, a as f64);
        ball(cfg, p[0], p[1], zt - 1.0, cfg.pick(0.55, 0.7), [1.0, 1.0, 1.0], 10)
    }));
    union(&m)
}
