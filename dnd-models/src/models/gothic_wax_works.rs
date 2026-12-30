//! Haunted Gothic Town (#141), batch 5: Candle and Wax Works (#155), 2x2. Half-timbered shop with a bow window full of
//! candles, a wax hand and a wax head; inside two dipping racks, a vat of wax on its hearth and three figures in the
//! making: iron frame, blank body, lady with a candle. Beehives before the door.
//!
//! Detail pass (#2704): a vampire, who has no reflection, has come to have his portrait made. He poses with a hand mirror whose glass is
//! blank; the chandler models the bust, which flatters him not at all, and wears a string of garlic to be on the safe side.
//!
//! Units mm, Z up, front = -Y. Prints: base, roof.
use crate::geom::{V3, rot, v};
use crate::kits::capital::{stool, table};
use crate::kits::gothic::{
    Roof, Wear, ZF, ZG, boarded, dead_ivy, doorway, fence, floor_joints, shut_shutters, shutter, storey, timber_skin,
    wet_plate, window,
};
use crate::kits::gothic_trades::{Specimen, Wax, candle, dipping_rack, specimen, wax_figure, wax_vat};
use crate::kits::mountain::face_xf;
use crate::kits::place::{Disc, Local, two_bone};
use crate::kits::ruin_props::{barrel, plan, wooden_crate};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cone, cyl, cyl_x, cyl_y, diff, hull, rod, solid, sphere, torus, union};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Walls [x0, x1, y0, y1], wall head.
const R: [f64; 4] = [-21.0, 21.0, -13.0, 21.5];
const ZH: f64 = 40.0;
/// Middle of the bow window, its ledge and the underside of its roof.
const XB: f64 = 9.0;
const ZL: f64 = 9.0;
const ZC: f64 = 28.0;
/// Where the vampire, his bust and the chandler stand, in a row between the table and the bow.
const VAMPIRE: [f64; 2] = [6.5, -5.6];
const BUST: [f64; 2] = [1.1, -5.9];
const CHANDLER: [f64; 2] = [-4.2, -5.6];
/// Top of the modeling stand above the floor.
const STAND: f64 = 10.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(155);
    let rng = &mut rng;
    let base = [
        wet_plate(cfg, G, G, rng, &[R, [1.6, 16.4, -19.0, R[2]]], &[[-10.0, -21.6, 2.6], [3.0, -22.6, 1.8]], 12),
        shop(cfg, rng),
        bow(cfg),
        workshop(cfg),
        sculpted(cfg, &vampire(cfg)),
        portrait(cfg),
        sculpted(cfg, &chandler(cfg)),
        sign(cfg),
        yard(cfg),
    ];
    let roof = Roof {
        r: R,
        z: ZH,
        pitch: 55.0,
        sag: 2.2,
        over: [1.8, 1.2],
        gable: "timber",
        window: Some(window(0.0, ZH + 5.0, 6.0, 12.0)),
        stack: Some([-9.0, 8.6, 5.6]),
        lost: &[[1.0, -8.0, 4.0, 5.0], [1.0, 3.0, 2.0, 4.0], [1.0, 9.0, 7.0, 4.6], [-1.0, -10.0, 5.0, 5.0], [-1.0, -2.0, 2.0, 4.4]],
    }
    .build(cfg, rng);
    filled(vec![("base", union(&base)), ("roof", roof)])
}

fn shop(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // the second opening leads into the bow
    let front = [doorway(-10.0, ZF, 11.0, 30.0), doorway(XB, ZL, 11.0, 18.0)];
    let left = [window(-8.0, 14.0, 5.6, 13.0), window(8.0, 14.0, 5.6, 13.0)];
    let right = [window(-7.4, 14.0, 5.6, 13.0), window(8.0, 14.0, 5.6, 13.0)];
    let rear = window(-8.0, 14.0, 5.6, 13.0);
    let ops = [("front", front.to_vec()), ("left", left.to_vec()), ("right", right.to_vec()), ("back", vec![rear])];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.4, z - 2.2], [u + 0.8, z - 3.0], [u + 2.6, z], [u + 1.0, z + 2.6], [u - 2.0, z + 2.0]]);
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.4, z - 3.4], [u - 0.4, z - 6.4], [u + 1.0, z - 10.0]]);
    let wear = [
        ("front", vec![crack(-1.4, 38.0)]),
        ("left", vec![lath(0.4, 30.0), crack(12.6, 38.0)]),
        ("right", vec![lath(0.4, 9.0), crack(-12.6, 38.0)]),
        ("back", vec![lath(4.0, 31.0), crack(12.0, 38.0)]),
    ];
    let shell = storey(cfg, R, [1.4, ZH, ZF], &ops, &wear, "timber", &timber_skin(cfg, 1.5, ZH), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R[0], R[1], R[2], R[3]);
    union(&[
        diff(&shell, &[floor_joints(cfg, R, ZF)]),
        bx(-17.4, -2.6, -16.6, -12.8, 1.2, ZG + 0.5),
        on(shut_shutters(cfg, &left[0]), "left"),
        on(shutter(cfg, &left[1], 1.0, 12.0), "left"),
        on(boarded(cfg, &right[1], 3, rng), "right"),
        on(shutter(cfg, &right[0], -1.0, -9.0), "right"),
        on(boarded(cfg, &rear, 2, rng), "back"),
        on(dead_ivy(cfg, &[[14.0, 2.0], [12.6, 9.0], [14.4, 16.0], [12.8, 24.0], [14.0, 31.0]], rng), "back"),
        on(dead_ivy(cfg, &[[0.4, 2.0], [-1.0, 8.0], [0.8, 15.0], [-0.6, 22.0]], rng), "left"),
    ])
}

/// Outline of the bow, wider by `grow`; it runs 0.2 mm into the wall.
fn outline(grow: f64) -> [[f64; 2]; 4] {
    let (y0, y1) = (R[2] + 0.2, -19.0 - grow);
    [[XB - 7.4 - grow, y0], [XB - 4.4 - grow * 0.6, y1], [XB + 4.4 + grow * 0.6, y1], [XB + 7.4 + grow, y0]]
}

/// Bow window: paneled dado, posts and glazing bars, slated cap, and the display on its ledge.
fn bow(cfg: &Cfg) -> Manifold {
    let line = outline(-0.8);
    let post = |p: [f64; 2], r: f64| cyl(p[0], p[1], ZL - 0.5, r, ZC - ZL + 1.0, 8);
    let mut parts = vec![
        plan(&outline(0.0), 1.2, ZL - 0.6),
        plan(&outline(0.8), 1.2, 3.4),
        // the ledge rests on a cove
        hull(&[plan(&outline(0.0), ZL - 1.6, ZL - 1.5), plan(&outline(0.7), ZL - 0.8, ZL)]),
        hull(&[plan(&outline(0.0), ZC - 0.4, ZC), plan(&outline(1.0), ZC + 0.9, ZC + 1.7)]),
        hull(&[plan(&outline(1.0), ZC + 1.6, ZC + 1.7), bx(XB - 5.4, XB + 5.4, R[2] - 0.6, R[2] + 0.2, ZC + 7.0, ZC + 7.6)]),
    ];
    parts.extend(line.map(|p| post(p, 0.95)));
    let t = cfg.pick(0.5, 0.65);
    let mid = |a: [f64; 2], b: [f64; 2], f: f64| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
    for w in line.windows(2) {
        let n = if w[0][1] == w[1][1] { 3 } else { 2 };
        parts.extend((1..n).map(|k| post(mid(w[0], w[1], k as f64 / n as f64), t)));
        parts.extend([15.4, 21.8].map(|z| rod(v(w[0][0], w[0][1], z), v(w[1][0], w[1][1], z), t, 8)));
    }
    // sunk panels in the front of the dado, slates on the cap
    let g = cfg.pick(0.25, 0.35);
    let panels = [-2.2, 2.2].map(|d| {
        &bx(XB + d - 1.7, XB + d + 1.7, -19.4, -18.6, 4.2, 7.0) - &bx(XB + d - 1.7 + 2.0 * g, XB + d + 1.7 - 2.0 * g, -20.0, -18.0, 4.2 + 2.0 * g, 7.0 - 2.0 * g)
    });
    let shell = diff(&union(&parts), &panels);
    let head = union(&[
        cone(0.0, 0.0, -0.2, 1.5, 0.8, 1.2, 20),
        cyl(0.0, 0.0, 0.8, 0.75, 1.2, 16),
        sphere(1.0, 24).scale(1.45, 1.6, 1.9).translate(0.0, 0.0, 3.4),
        rod(v(0.0, -1.5, 3.6), v(0.0, -1.9, 3.0), 0.4, 8),
    ]);
    let y = -16.0;
    union(&[
        shell,
        head.translate(XB - 1.6, y, ZL),
        specimen(cfg, Specimen::Hand).scale(0.9, 0.9, 0.9).translate(XB + 2.0, y + 0.4, ZL),
        candle(cfg, XB - 4.4, y + 0.8, ZL, 1.0, 6.4),
        candle(cfg, XB + 4.6, y + 0.6, ZL, 1.1, 4.0),
        candle(cfg, XB + 0.4, y - 1.4, ZL, 0.8, 2.6),
        candle(cfg, XB - 3.4, y - 1.4, ZL, 0.8, 3.2),
    ])
}

fn workshop(cfg: &Cfg) -> Manifold {
    let figure = |state: Wax, y: f64, turn: f64| wax_figure(cfg, state).rotate(0.0, 0.0, turn).translate(14.4, y, ZF);
    // breast of the chimney behind the vat
    let (g, zt) = (cfg.pick(0.2, 0.32), ZH - 4.4);
    let joints: Vec<Manifold> = (0..7).map(|k| bx(-14.0, -4.0, 16.0, 17.3, 15.4 + 2.9 * k as f64 - g, 15.4 + 2.9 * k as f64 + g)).collect();
    let breast = diff(&bx(-13.0, -5.0, 16.9, 19.3, ZF - 0.3, zt), &joints);
    // moulds and bundles of candles on the table
    let (x, y, top) = (2.6, 1.6, ZF + 6.6);
    let mould = &bx(x - 4.2, x - 0.6, y - 1.4, y + 1.4, top - 0.2, top + 2.4)
        - &union(&[-3.3, -1.5].map(|d| cyl(x + d, y, top + 1.0, cfg.pick(0.55, 0.65), 3.0, 14)));
    let bundle = |z: f64, dx: f64| cyl_x(y, z, 0.62, x + 0.8 + dx, x + 4.6 + dx, 12);
    let mut parts = vec![
        wax_vat(cfg).translate(-9.0, 13.4, ZF),
        breast,
        dipping_rack(cfg, 13.0).translate(3.0, 14.6, ZF),
        dipping_rack(cfg, 12.0).rotate(0.0, 0.0, 90.0).translate(-15.0, 1.4, ZF),
        figure(Wax::Frame, 9.0, -90.0),
        figure(Wax::Blank, 0.8, -80.0),
        figure(Wax::Done, -6.2, -110.0),
        table(cfg, x, y, ZF, 11.0, 6.0, 6.6),
        mould,
        stool(cfg, 1.0, 7.8, ZF, 4.4),
        barrel(cfg, -5.0, 5.6, ZF - 0.2, 2.0, 4.6, false),
    ];
    for (dy, dz) in [(-1.2, 0.5), (0.0, 0.5), (1.2, 0.5), (-0.6, 1.5), (0.6, 1.5)] {
        parts.push(bundle(top + dz, 0.0).translate(0.0, dy, 0.0));
    }
    union(&parts)
}

/// Three candles on a hoop that hangs from a bracket between the door and the bow.
fn sign(cfg: &Cfg) -> Manifold {
    let (x, yw, z) = (-0.6, R[2], 37.4);
    let (r, y) = (cfg.pick(0.65, 0.8), yw - 5.0);
    let zh = 29.6;
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, yw - 1.0, yw + 0.3, 29.6, 39.0),
        cyl_y(x, z, r, y - 2.4, yw + 0.3, 14),
        sphere(r * 1.5, 16).translate(x, y - 2.4, z),
        rod(v(x, yw - 0.4, 31.0), v(x, y + 1.6, z), r, 14),
        torus(2.4, cfg.pick(0.65, 0.75), 10, 28).translate(x, y, zh),
        rod(v(x, y - 2.4, zh), v(x, y + 2.4, zh), r, 12),
        rod(v(x, y, zh), v(x, y, z), cfg.pick(0.5, 0.65), 12),
    ];
    parts.extend([90.0_f64, 210.0, 330.0].map(|a| candle(cfg, x + 2.4 * a.to_radians().cos(), y + 2.4 * a.to_radians().sin(), zh + 0.4, 0.75, 3.0)));
    union(&parts)
}

/// Two beehives of straw rope on a bench, a railing, crates of tallow.
fn yard(cfg: &Cfg) -> Manifold {
    let skep = |x: f64, y: f64| {
        let z0 = ZG + 3.0;
        let rows = [2.5, 2.6, 2.4, 2.0, 1.3];
        let mut m: Vec<Manifold> = rows
            .iter()
            .enumerate()
            .map(|(k, &r)| hull(&[torus(r - 0.65, 0.75, 10, 28).translate(0.0, 0.0, z0 + 0.6 + 1.05 * k as f64)]))
            .collect();
        m.push(sphere(0.8, 14).translate(0.0, 0.0, z0 + 6.0));
        diff(&union(&m), &[bx(-0.7, 0.7, -4.0, -1.6, z0 + 0.2, z0 + 1.5)]).translate(x, y, 0.0)
    };
    union(&[
        bx(-24.6, -12.8, -22.6, -17.2, ZG + 2.0, ZG + 3.1),
        bx(-24.0, -22.6, -22.0, -17.8, ZG - 0.3, ZG + 2.1),
        bx(-14.8, -13.4, -22.0, -17.8, ZG - 0.3, ZG + 2.1),
        skep(-21.7, -19.9),
        skep(-15.8, -19.9),
        fence(cfg, 6.6, 25.0, ZG, 8.0).translate(0.0, -24.2, 0.0),
        wooden_crate(cfg, 20.8, -18.2, ZG - 0.2, 10.0, 4.4),
        barrel(cfg, 23.1, -9.0, ZG - 0.2, 1.7, 5.0, false),
    ])
}

// ---------------------------------------------------------------- the portrait of a vampire
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Head of the vampire, face toward -y: slick hair with a widow's peak, pointed ears, fangs. `g` is 0 for himself and 1 for
/// his portrait, in which ears, nose, eyes and fangs have grown.
fn vampire_head(cfg: &Cfg, h: &Local, g: f64) -> Vec<Op> {
    let thin = cfg.r_feature(0.32);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.2], [1.55, 1.8, 1.9]), 0.15),
        add(h.ell([0.0, -0.6, -1.1], [1.0, 1.1, 1.0]), 0.25),
        add(h.cone([0.0, -1.65, 0.3], [0.0, -2.05 - 0.9 * g, -0.25 - 0.3 * g], 0.34, 0.4 + 0.15 * g), 0.08),
        // the hair and its peak
        add(h.ell([0.0, 0.45, 0.75], [1.72, 1.75, 1.65]), 0.05),
        add(h.cone([0.0, -1.0, 1.75], [0.0, -1.6, 1.15], 0.45, thin), 0.05),
        // a pleased mouth
        sub(h.vine(&[[-0.75, -1.36, -0.8], [0.0, -1.72, -1.02], [0.75, -1.36, -0.8]], &[cfg.pick(0.14, 0.2); 3]), 0.03),
    ];
    for s in [-1.0, 1.0] {
        o.extend([
            add(h.cone([1.45 * s, 0.0, -0.3], [(2.0 + 0.3 * g) * s, 0.5, 1.3 + 2.0 * g], 0.45 + 0.15 * g, thin), 0.08),
            add(h.sphere([0.68 * s, -1.4, 0.3], 0.36 + 0.14 * g), 0.04),
            add(h.cone([0.35 * s, -1.62, 0.8], [1.15 * s, -1.25, 1.15 + 0.2 * g], thin, thin), 0.05),
            add(h.cone([0.4 * s, -1.55, -1.0], [0.4 * s, -1.68, -1.55 - 0.5 * g], cfg.r_feature(0.3 + 0.06 * g), cfg.tip(0.16)), 0.02),
        ]);
        if g > 0.0 && !cfg.fdm {
            // his eyes meet over the nose
            o.push(sub(h.sphere([0.5 * s, -1.9, 0.3], 0.17), 0.02));
        }
    }
    o
}

/// Upper arm, forearm and wrist from the shoulder to the hand, without the hand itself.
fn arm(shoulder: V3, hand: V3, pole: V3, [upper, fore]: [f64; 2]) -> Vec<Op> {
    let wrist = hand.lerp(shoulder, 0.7 / (hand - shoulder).len());
    let (elbow, _) = two_bone(shoulder, wrist, upper, fore, pole);
    vec![
        add(Sphere(shoulder, 1.15), 0.3),
        add(Cone(shoulder, elbow, 1.05, 0.85), 0.2),
        add(Cone(elbow, wrist, 0.85, 0.65), 0.15),
        // the cuff
        add(Cone(elbow.lerp(wrist, 0.72), elbow.lerp(wrist, 0.84), 0.92, 0.92), 0.05),
    ]
}

/// Leg with a shoe on the floor of the frame `k`; the foot points along the front of the frame, turned out by `turn`.
fn leg(k: &Local, yaw: f64, hip: [f64; 3], ankle: [f64; 3], [thigh, shin]: [f64; 2], turn: f64) -> Vec<Op> {
    let (hip, ankle) = (k.at(V3(hip)), k.at(V3(ankle)));
    let (knee, _) = two_bone(hip, ankle, thigh, shin, k.dir(0.0, -1.0, 0.1));
    let f = Local::new(ankle, rot(0.0, 0.0, yaw + turn), 1.0);
    vec![
        add(Cone(hip, knee, 1.45, 1.1), 0.3),
        add(Cone(knee, ankle, 1.1, 0.75), 0.15),
        add(f.cone([0.0, 0.3, -0.4], [0.0, -1.1, -0.55], 0.75, 0.62), 0.2),
    ]
}

/// The vampire in his cape, facing the bust, one hand on his heart. He looks into a hand mirror and there is nobody in it.
fn vampire(cfg: &Cfg) -> Vec<Op> {
    // x to his left, which is the street; z from the floor
    let k = Local::new(v(VAMPIRE[0], VAMPIRE[1], ZF), rot(0.0, 0.0, -90.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.2, 12.2], [2.0, 1.6, 1.7]), 0.0),
        add(k.cone([0.0, 0.2, 13.0], [0.0, 0.0, 17.2], 1.6, 1.9), 0.5),
        add(k.ell([0.0, 0.0, 17.8], [2.5, 1.6, 1.9]), 0.4),
        add(k.cone([0.0, 0.1, 19.2], [0.0, -0.2, 21.4], 0.9, 0.85), 0.3),
        // belt, buttons, clasp of the cape
        add(k.ell([0.0, 0.2, 13.3], [2.05, 1.85, 0.45]), 0.05),
        add(k.sphere([0.0, -1.5, 14.7], cfg.r_feature(0.32)), 0.03),
        add(k.sphere([0.0, -1.7, 15.9], cfg.r_feature(0.32)), 0.03),
        add(k.sphere([0.0, -1.4, 18.6], 0.55), 0.05),
    ];
    o.extend(leg(&k, -90.0, [-0.95, 0.1, 11.9], [-1.1, 0.7, 0.9], [5.7, 5.5], -12.0));
    o.extend(leg(&k, -90.0, [0.95, 0.1, 11.9], [1.4, -0.7, 0.9], [5.7, 5.5], 14.0));
    // the cape falls in nine folds from the shoulders to the floor
    for i in -4..=4 {
        let q = i as f64 / 4.0;
        let (top, hem) = ([2.35 * q, 1.35 - 0.7 * q * q, 18.7 - 0.5 * q * q], [2.8 * q, 2.3 - 1.0 * q * q, 0.4]);
        let r = if i % 2 == 0 { 0.8 } else { 0.62 };
        o.push(add(k.cone(top, hem, 0.62, r), 0.12));
        // the stiff collar behind his head
        o.push(add(k.cone([1.9 * q, 1.0 - 0.5 * q * q, 19.0], [2.9 * q, 2.3 - 1.1 * q * q, 22.6 + 0.5 * q * q], 0.55, 0.46), 0.1));
    }

    // left hand on the heart
    let heart = [0.6, -1.9, 16.9];
    o.extend(arm(k.p(2.5, 0.1, 17.9), k.at(V3(heart)), k.dir(0.4, 0.3, -0.9), [3.9, 3.6]));
    o.push(add(k.sphere(heart, 0.72), 0.12));
    for d in [-0.62, 0.0, 0.62] {
        o.push(add(k.cone([0.4, -1.95, 16.9 + d * 0.6], [-0.85, -1.75, 17.1 + d], cfg.r_feature(0.33), cfg.r_feature(0.3)), 0.06));
    }

    // his head is turned toward the mirror
    let turn = -40.0_f64;
    let head = [0.0, -0.3, 22.9];
    o.extend(vampire_head(cfg, &Local::new(k.at(V3(head)), rot(0.0, 0.0, turn - 90.0), 1.0), 0.0));
    let look = v(turn.to_radians().sin(), -turn.to_radians().cos(), 0.0);
    let c = k.at(V3(head) + look * 5.4 - v(0.0, 0.0, 0.4));
    let (n, up) = (k.r * look * -1.0, v(0.0, 0.0, 1.0));
    let t = cfg.pick(0.55, 0.75);
    let hand = c - up * 3.7;
    o.extend(arm(k.p(-2.5, 0.0, 17.9), hand, k.dir(-0.3, 0.3, -1.0), [3.9, 3.6]));
    let grip = cfg.r_haft(0.45);
    o.extend([
        add(Disc::new(c - n * t, c + n * t, 2.05, 2.05), 0.0),
        add(Ring(c, n, 2.0, t + 0.08), 0.05),
        add(Sphere(c + up * 2.7, 0.55), 0.1),
        add(Cone(c - up * 1.9, c - up * 5.0, grip, grip), 0.1),
        add(Sphere(c - up * 5.0, 0.6), 0.05),
        // the glass, as empty as can be
        sub(Disc::new(c + n * (t - 0.2), c + n * (t + 1.0), 1.45, 1.45), 0.0),
        add(Sphere(hand, 0.85), 0.12),
    ]);
    if !cfg.fdm {
        // the fingers round the handle
        o.extend([-0.32, 0.0, 0.32].map(|d| sub(Ring(hand + up * d, up, 0.88, 0.1), 0.03)));
    }
    o
}

/// The bust on its modeling stand, facing the street.
fn portrait(cfg: &Cfg) -> Manifold {
    let b = Local::new(v(BUST[0], BUST[1], ZF + STAND), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(b.ell([0.0, 0.1, 1.2], [2.4, 1.5, 1.7]), 0.0),
        add(b.cone([0.0, 0.1, 2.2], [0.0, -0.1, 4.6], 0.95, 0.9), 0.35),
        add(b.sphere([0.0, -1.2, 2.2], 0.5), 0.05),
    ];
    for s in [-1.0, 1.0] {
        // the collar
        o.push(add(b.vine(&[[0.3 * s, 1.1, 2.3], [1.3 * s, 0.9, 2.6], [2.0 * s, 0.4, 2.4]], &[0.55; 3]), 0.1));
        o.push(add(b.cone([1.2 * s, 0.9, 2.5], [2.0 * s, 1.2, 4.2], 0.6, 0.45), 0.1));
    }
    o.extend(vampire_head(cfg, &Local::new(b.p(0.0, -0.2, 5.9), rot(0.0, 0.0, 0.0), 1.0), 1.0));
    let r = cfg.pick(0.75, 0.85);
    let stand = union(&[
        cyl(0.0, 0.0, -0.3, 2.0, 1.1, 28),
        cone(0.0, 0.0, 0.79, 1.9, r, 1.0, 28),
        cyl(0.0, 0.0, 0.5, r, STAND - 1.0, 18),
        cone(0.0, 0.0, STAND - 2.4, r, 2.1, 1.4, 28),
        cyl(0.0, 0.0, STAND - 1.01, 2.1, 1.01, 28),
    ]);
    union(&[stand.translate(BUST[0], BUST[1], ZF), sculpted(cfg, &o)])
}

/// The chandler, short and stout, with an apron, a cap and a string of garlic; one hand steadies the bust, the other works on
/// its cheek with a spatula.
fn chandler(cfg: &Cfg) -> Vec<Op> {
    // x to the left, which is the table; z from the floor
    let k = Local::new(v(CHANDLER[0], CHANDLER[1], ZF), rot(0.0, 0.0, 90.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, -0.1, 11.0], [2.4, 2.1, 2.0]), 0.0),
        add(k.cone([0.0, 0.0, 11.4], [0.0, -0.2, 14.4], 2.1, 1.9), 0.4),
        add(k.ell([0.0, -0.2, 14.8], [2.5, 1.7, 1.8]), 0.4),
        add(k.cone([0.0, -0.2, 16.0], [0.0, -0.1, 17.8], 1.05, 0.95), 0.3),
        // skirt of the apron, its band and the knot behind
        add(k.cone([0.0, -0.1, 9.6], [0.0, -0.2, 5.0], 2.1, 2.2), 0.25),
        add(k.ell([0.0, -0.1, 11.4], [2.5, 2.25, 0.45]), 0.05),
        add(k.ell([0.55, 2.1, 11.4], [0.75, 0.5, 0.5]), 0.08),
        add(k.ell([-0.55, 2.1, 11.4], [0.75, 0.5, 0.5]), 0.08),
    ];
    o.extend(leg(&k, 90.0, [-1.0, 0.0, 8.7], [-1.3, 0.4, 0.9], [4.1, 4.0], -14.0));
    o.extend(leg(&k, 90.0, [1.0, 0.0, 8.7], [1.3, 0.4, 0.9], [4.1, 4.0], 14.0));
    // the garlic, bulb by bulb
    for (x, y, z) in [(0.0, -2.1, 13.5), (0.95, -1.9, 13.9), (1.65, -1.45, 14.7), (2.0, -0.85, 15.7)] {
        for s in if x == 0.0 { vec![1.0] } else { vec![-1.0, 1.0] } {
            o.push(add(k.sphere([x * s, y, z], 0.62), 0.05));
            o.push(add(k.cone([x * s, y - 0.2, z + 0.3], [x * s, y - 0.35, z + 0.85], 0.4, cfg.r_feature(0.3)), 0.08));
        }
    }

    // the left hand behind the head of the bust; the right one with the spatula before its cheek
    let steady = k.p(1.85, -4.8, 15.6);
    o.extend(arm(k.p(2.5, -0.2, 15.0), steady, k.dir(0.4, 0.3, -0.9), [3.5, 3.3]));
    o.push(add(Sphere(steady, 0.85), 0.12));
    let hand = k.p(-3.1, -3.0, 14.2);
    o.extend(arm(k.p(-2.5, -0.2, 15.0), hand, k.dir(-0.15, 0.5, -1.0), [3.3, 3.1]));
    let cheek = k.p(-1.6, -4.2, 15.4);
    let back = hand + (hand - cheek).unit() * 1.5;
    let r = cfg.r_haft(0.45);
    o.extend([add(Cone(back, cheek, r, r), 0.05), add(Sphere(hand, 0.85), 0.12)]);

    // head bent a little toward the work
    let h = Local::new(k.p(0.0, 0.0, 19.0), rot(8.0, 0.0, 90.0), 1.0);
    let thin = cfg.r_feature(0.32);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.65, 1.8, 1.9]), 0.15),
        add(h.ell([0.0, -0.5, -1.0], [1.25, 1.2, 1.0]), 0.25),
        add(h.cone([0.0, -1.7, 0.25], [0.0, -2.1, -0.2], 0.35, 0.48), 0.08),
        // flat cap with its band
        add(h.ell([0.0, 0.2, 1.15], [1.85, 1.95, 0.55]), 0.05),
        add(h.ell([0.15, 0.3, 1.8], [2.1, 2.1, 0.75]), 0.1),
    ]);
    for s in [-1.0, 1.0] {
        o.extend([
            add(h.ell([1.65 * s, 0.05, -0.2], [0.4, 0.45, 0.65]), 0.06),
            add(h.sphere([0.68 * s, -1.4, 0.25], 0.36), 0.04),
            add(h.cone([0.35 * s, -1.6, 0.8], [1.15 * s, -1.25, 0.72], thin, thin), 0.05),
            // side whiskers
            add(h.ell([1.35 * s, -0.6, -0.8], [0.5, 0.6, 0.9]), 0.1),
        ]);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::{T, bounds};

    /// Each of the three is one body that stands in the floor and keeps clear of the walls and the furniture; only the
    /// chandler touches the bust, and the way in from the door stays free.
    #[test]
    fn the_sitting_has_room() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let furniture = workshop(cfg);
            let parts =
                [("vampire", sculpted(cfg, &vampire(cfg))), ("bust", portrait(cfg)), ("chandler", sculpted(cfg, &chandler(cfg)))];
            for (i, (name, m)) in parts.iter().enumerate() {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[2] < ZF - 0.05 && b[2] > ZG && b[5] < ZH - 8.0, "{name} {b:?}, fdm {fdm}");
                assert!(b[0] > -7.0 && b[1] > R[2] + T && b[3] < R[1] - T, "{name} {b:?}, fdm {fdm}");
                assert!((m ^ &furniture).is_empty(), "{name} and the furniture, fdm {fdm}");
                for (other, n) in &parts[i + 1..] {
                    let works = (*name, *other) == ("bust", "chandler");
                    assert_eq!((m ^ n).is_empty(), !works, "{name} and {other}, fdm {fdm}");
                }
            }
        }
    }
}
