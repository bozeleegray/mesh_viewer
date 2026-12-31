//! Cooper's shop, 2x2. Half-timber back and west walls on a fieldstone plinth; the front and the east
//! (yard) side stand open under a front beam and an end tie beam carried on one corner post with
//! 45-degree knee braces. A removable 50-degree shingle gable roof with timber gables. Two pieces:
//! shop and roof.
//!
//! Detail pass (#2823): the cooper has built the open barrel round himself and is stuck in it to the waist. He braces one hand
//! on the rim and reaches for the hammer with the other, to knock the hoops off again. His dog has the hammer and wants to
//! play. Behind the raised staves a mouse bowls one of the loose hoops along with a stick. A pail of water stands by the fire.
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::folk::{Local, Mouth, face, grip, hoop, sleeved, two_bone};
use crate::kits::person::open_hand;
use crate::kits::rustic_village::{BASE, barrel, barrel_r, earth, ell, ring, wall};
use crate::kits::sled_dog::{dog_head, dog_leg};
use crate::kits::village::{Opening, T, bx, chain, cone, cyl, diff, hull, on_face, prism_on, revolve, rod, section, solid, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 161;
    let mut rng = Rng::new(seed as u64);
    let w = 42.8;
    let d = w;
    let (x0, x1, y0, y1) = (-w / 2.0, w / 2.0, -d / 2.0, d / 2.0);
    let z0 = BASE;
    // wall top / beam top; the beams' undersides clear a Medium mini by 31 mm
    let hw = z0 + 35.0;
    // plinth top
    let zp = z0 + 6.0;
    // beam depth (>= the roof's 3 mm lip)
    let bd = 3.4;
    // base slab with packed earth
    let base = bx(x0, x1, y0, y1, 0.0, z0);
    let (cuts, adds) = earth(cfg, x0 + T, x1 - 1.0, y0 + 1.0, y1 - T, z0, &mut rng, &[]);
    let mut parts = [vec![diff(&base, &cuts)], adds].concat();
    // walls: back (window over the barrels) and west (shuttered window)
    parts.push(on_face(
        &wall(
            cfg,
            "back",
            w,
            hw,
            zp,
            &[Opening { kind: "window", u: -6.5, z0: z0 + 15.0, w: 8.0, h: 9.0, ..Default::default() }],
            &mut rng,
        ),
        "back",
        w,
        d,
    ));
    parts.push(on_face(
        &wall(
            cfg,
            "left",
            d,
            hw,
            zp,
            &[Opening { kind: "window", u: 5.0, z0: z0 + 15.0, w: 8.0, h: 9.0, ..Default::default() }],
            &mut rng,
        ),
        "left",
        w,
        d,
    ));
    // open frame: corner post, front beam, east tie beam, knee braces
    let post = bx(x1 - T, x1 + 0.6, y0 - 0.6, y0 + T, 0.0, hw);
    let beam = bx(x0, x1 + 0.6, y0 - 0.6, y0 + T, hw - bd, hw);
    let tie = bx(x1 - T, x1 + 0.6, y0 - 0.6, y1, hw - bd, hw);
    let sill = &bx(x1 - T, x1 + 0.6, y0 - 0.6, y1, 0.0, z0 + 0.8) + &bx(x0, x1 + 0.6, y0 - 0.6, y0 + T, 0.0, z0 + 0.8);
    let (bl, bh) = (7.0, 0.8);
    let zb = hw - bd;
    let braces = vec![
        hull(&[
            bx(x1 - T - bh, x1 - T, y0 - 0.3, y0 + T - 0.3, zb - bl - bh, zb - bl + bh),
            bx(x1 - T - bl - bh, x1 - T - bl + bh, y0 - 0.3, y0 + T - 0.3, zb - bh, zb),
        ]),
        hull(&[
            bx(x0 + T, x0 + T + bh, y0 - 0.3, y0 + T - 0.3, zb - bl - bh, zb - bl + bh),
            bx(x0 + T + bl - bh, x0 + T + bl + bh, y0 - 0.3, y0 + T - 0.3, zb - bh, zb),
        ]),
        hull(&[
            bx(x1 - T + 0.3, x1 + 0.3, y0 + T, y0 + T + bh, zb - bl - bh, zb - bl + bh),
            bx(x1 - T + 0.3, x1 + 0.3, y0 + T + bl - bh, y0 + T + bl + bh, zb - bh, zb),
        ]),
        hull(&[
            bx(x1 - T + 0.3, x1 + 0.3, y1 - T - bh, y1 - T, zb - bl - bh, zb - bl + bh),
            bx(x1 - T + 0.3, x1 + 0.3, y1 - T - bl - bh, y1 - T - bl + bh, zb - bh, zb),
        ]),
    ];
    let mut frame = union(&[vec![post, beam, tie, sill], braces].concat());
    // adze marks along the outer faces of the beams
    if !cfg.fdm {
        frame = diff(
            &frame,
            &[
                [hw - 2.4, hw - 1.1]
                    .into_iter()
                    .map(|z| bx(x0 + 1.0, x1 - 1.0, y0 - 0.7, y0 - 0.45, z, z + 0.25))
                    .collect::<Vec<_>>(),
                [hw - 2.4, hw - 1.1]
                    .into_iter()
                    .map(|z| bx(x1 + 0.45, x1 + 0.7, y0 + 1.0, y1 - 3.0, z, z + 0.25))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    }
    parts.push(frame);
    // west end: stave crib, staves leaning on the wall, a stack of loose hoops
    let (crib, _) = stave_crib(cfg, x0 + T + 0.6, x0 + T + 11.6, 3.0, 16.0, z0, 9, &mut rng);
    parts.push(crib);
    for V3([y, top, lean]) in [v(-2.5, z0 + 15.0, 14.0), v(-0.4, z0 + 14.0, 16.0), v(-4.6, z0 + 13.5, 18.0)] {
        parts.push(leaning_stave(cfg, x0 + T, y, z0, top, lean, 1.6));
    }
    let hb = cfg.fdm_min(0.8, 1.0);
    for (k, r) in [4.6, 4.3, 4.6].into_iter().enumerate() {
        parts.push(ring(
            cfg,
            -2.0 + 0.3 * k as f64,
            14.0 - 0.2 * k as f64,
            z0 - 0.05 + k as f64 * (hb - 0.05),
            r,
            r - cfg.fdm_min(0.8, 1.0),
            hb,
            48,
        ));
    }
    // hoop rack on the back wall
    parts.push(hoop_rack(cfg, -19.0, 1.0, y1 - T, z0 + 27.0, &mut rng));
    // barrels: raised staves over the cresset, a trussed open barrel, finished barrels
    parts.push(raised_barrel(cfg, -8.5, -9.5, z0, &mut rng));
    parts.push(trussed_barrel(cfg, &mut rng));
    parts.extend([cooper(cfg), dog(cfg), mouse(cfg)].map(|o| sculpted(cfg, &o)));
    parts.push(pail(cfg, -16.2, -16.6, z0));
    // hoop driver left lying on the head of a finished barrel
    parts.push(bx(5.3, 6.7, 12.7, 15.3, z0 + 9.9, z0 + 11.1));
    parts.push(barrel(cfg, 13.0, 4.0, 4.8, &mut rng, true, 18).translate(14.5, 13.0, z0 - 0.3));
    parts.push(barrel(cfg, 11.0, 3.6, 4.2, &mut rng, true, 18).translate(6.0, 14.0, z0 - 0.3));
    let (lh, lr) = (13.0, 4.7);
    let lying = barrel(cfg, lh, 4.0, lr, &mut rng, true, 18).rotate(90.0, 0.0, 0.0).translate(14.0, -5.0 + lh, z0 + lr - 0.25);
    let chocks = [-1.0, 1.0]
        .into_iter()
        .flat_map(|s| {
            [-3.2, 4.6].into_iter().map(move |y| {
                prism_on(
                    &[[14.0 + s * 3.0, z0 - 0.05], [14.0 + s * 5.4, z0 - 0.05], [14.0 + s * 3.6, z0 + 2.2]],
                    y,
                    y + 1.6,
                    M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
                    v(0.0, 0.0, 0.0),
                )
            })
        })
        .collect::<Vec<_>>();
    parts.extend([lying]);
    parts.extend(chocks);
    // shaving horse along the front, shavings on the floor round it
    parts.push(shaving_horse(cfg, -1.0, 17.0, -14.5, z0));
    if !cfg.fdm {
        for _ in 0..14 {
            let (sx, sy) = (rng.uniform(-2.0, 18.0), rng.uniform(-19.0, -9.0));
            parts.push(ell(cfg, sx, sy, z0, rng.uniform(0.6, 1.1), rng.uniform(0.4, 0.7), 0.4, 12).rotate(0.0, 0.0, 0.0));
        }
    }
    let shop = union(&parts);
    // roof: 50-degree wooden shingles, timber gables; the east gable stands on the tie beam
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        50.0,
        "shingle",
        2.6,
        2.0,
        2.4,
        "timber",
        None,
        None,
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("shop", shop), ("roof", roof)], info: Vec::new() })
}

/// Staves 'raised up' in a raising hoop: the tops gathered inside two hoops, the feet splayed out in a
/// skirt with gaps between them, and a cresset (iron fire basket) with flames inside to soften the wood
/// before the staves are drawn in.
fn raised_barrel(cfg: &Cfg, x: f64, y: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let n = 16;
    let h = 12.0;
    let (rt, rb) = (3.9, 5.7);
    let st = cfg.fdm_min(0.9, 1.1);
    let wt = 2.0 * PI * rt / n as f64 * 0.95;
    let mut parts = Vec::new();
    for k in 0..n {
        let a = 360.0 * k as f64 / n as f64 + rng.uniform(-2.0, 2.0);
        let top = bx(rt - st / 2.0, rt + st / 2.0, -wt / 2.0, wt / 2.0, h - 0.01, h);
        let bot = bx(rb - st / 2.0, rb + st / 2.0, -wt / 2.0, wt / 2.0, -0.3, -0.29);
        parts.push(hull(&[top, bot]).rotate(0.0, 0.0, a));
    }
    let hb = cfg.fdm_min(0.8, 1.0);
    // raising hoop and the first trussing hoop
    for zt in [h - 1.4, h - 4.4] {
        let r = rt + (rb - rt) * (h - zt) / h;
        parts.push(ring(cfg, 0.0, 0.0, zt - hb, r + st / 2.0 + 0.6, r + st / 2.0 - 0.4, hb, 48));
    }
    // cresset: a squat iron basket on three feet, flames licking up out of it
    let cz = 1.4;
    let basket = &ring(cfg, 0.0, 0.0, cz, 2.2, 2.2 - cfg.fdm_min(0.6, 1.0), 2.2, 48) + &cyl(0.0, 0.0, cz, 2.2, 0.6, cfg.seg(48));
    let feet = [0.3_f64, 2.4, 4.5]
        .into_iter()
        .map(|a| {
            rod(v(1.6 * a.cos(), 1.6 * a.sin(), cz + 0.3), v(2.3 * a.cos(), 2.3 * a.sin(), -0.3), cfg.r_haft(0.45), cfg.seg(24))
        })
        .collect::<Vec<_>>();
    let flames = [v(0.0, 0.0, 4.2), v(0.9, 0.5, 2.8), v(-0.8, 0.7, 3.2), v(0.1, -1.0, 2.5)]
        .into_iter()
        .map(|V3([dx, dy, fh])| {
            hull(&[ell(cfg, dx, dy, cz + 1.4, 0.9, 0.9, 0.6, 16), ell(cfg, dx * 1.2, dy * 1.2, cz + 1.4 + fh, 0.3, 0.3, 0.3, 12)])
        })
        .collect::<Vec<_>>();
    let coals =
        (0..4).map(|_| ell(cfg, rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0), cz + 1.5, 0.7, 0.6, 0.5, 12)).collect::<Vec<_>>();
    parts.extend([basket]);
    parts.extend(feet);
    parts.extend(flames);
    parts.extend(coals);
    union(&parts).translate(x, y, z0)
}

/// A single dressed stave lying flat, tapered at both ends (wider at the bilge).
fn stave(l: f64, w: f64, t: f64, along_x: bool) -> Manifold {
    let m;
    if along_x {
        m = hull(&[
            bx(-l / 2.0, -l / 2.0 + 0.01, -w * 0.38, w * 0.38, 0.0, t),
            bx(-0.5, 0.5, -w / 2.0, w / 2.0, 0.0, t),
            bx(l / 2.0 - 0.01, l / 2.0, -w * 0.38, w * 0.38, 0.0, t),
        ]);
    } else {
        m = hull(&[
            bx(-w * 0.38, w * 0.38, -l / 2.0, -l / 2.0 + 0.01, 0.0, t),
            bx(-w / 2.0, w / 2.0, -0.5, 0.5, 0.0, t),
            bx(-w * 0.38, w * 0.38, l / 2.0 - 0.01, l / 2.0, 0.0, t),
        ]);
    }
    m
}

/// Seasoning stack: staves crib-stacked in alternating courses (a hollow square 'chimney') so the air
/// can move through them.
fn stave_crib(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, layers: i64, rng: &mut Rng) -> (Manifold, f64) {
    let t = cfg.fdm_min(0.9, 1.1);
    let w = 1.6;
    let mut parts = Vec::new();
    let mut z = z0 - 0.05;
    let (xc, yc) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    for k in 0..layers {
        // course along Y
        if k % 2 == 0 {
            for x in linspace(x0 + w / 2.0, x1 - w / 2.0, 4) {
                parts.push(stave(y1 - y0, w, t, false).translate(x + rng.uniform(-0.2, 0.2), yc + rng.uniform(-0.4, 0.4), z));
            }
        } else {
            // course along X
            for y in linspace(y0 + w / 2.0, y1 - w / 2.0, 4) {
                parts.push(stave(x1 - x0, w, t, true).translate(xc + rng.uniform(-0.4, 0.4), y + rng.uniform(-0.2, 0.2), z));
            }
        }
        z += t - 0.05;
    }
    (union(&parts), z)
}

/// Stave leaning on the inner face of the west wall (wall face at x = x_wall, room at +x).
fn leaning_stave(cfg: &Cfg, x_wall: f64, y: f64, z0: f64, ztop: f64, lean_deg: f64, w: f64) -> Manifold {
    let t = cfg.fdm_min(0.9, 1.1);
    let l = (ztop - z0) / lean_deg.to_radians().cos();
    let s = hull(&[
        bx(0.0, t, -w * 0.38, w * 0.38, 0.0, 0.01),
        bx(0.0, t, -w / 2.0, w / 2.0, l / 2.0 - 0.5, l / 2.0 + 0.5),
        bx(0.0, t, -w * 0.38, w * 0.38, l - 0.01, l),
    ]);
    // top tips toward -x (the wall)
    let s = s.rotate(0.0, -lean_deg, 0.0);
    let dx = l * lean_deg.to_radians().sin();
    s.translate(x_wall + dx - 0.2, y, z0 - 0.3)
}

/// Peg rail on the back wall's inner face (y_wall, room at -y) with iron hoops of several sizes hung
/// on its pegs.
fn hoop_rack(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, zr: f64, rng: &mut Rng) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let rail = bx(x0, x1, y_wall - 1.0, y_wall + 0.1, zr - 1.0, zr + 0.6);
    let mut parts = vec![rail];
    let rw = cfg.fdm_min(0.8, 1.0);
    let ht = cfg.fdm_min(0.7, 1.0);
    for (px, radii) in linspace(x0 + 3.0, x1 - 3.0, 3).zip([[6.0, 5.0], [5.4, 4.4], [4.8, 3.9]].into_iter()) {
        parts.push(rod(v(px, y_wall - 0.9, zr - 0.2), v(px, y_wall - 2.6, zr + 0.5), rh, cfg.seg(24)));
        for (k, r) in radii.into_iter().enumerate() {
            let yy = y_wall - 1.0 - (k + 1) as f64 * (ht + 0.05);
            let zc = zr - 0.1 - (r - rw);
            let ring = (&cyl(0.0, 0.0, 0.0, r, ht, cfg.seg(48)) - &cyl(0.0, 0.0, -1.0, r - rw, ht + 2.0, cfg.seg(48)))
                .rotate(90.0, 0.0, 0.0);
            parts.push(ring.translate(px + rng.uniform(-0.3, 0.3), yy + ht, zc));
        }
    }
    union(&parts)
}

/// Shaving horse along X: a plank seat on four splayed legs, a sloping bridge rising toward the +x
/// end, and a pivoting dumb-head arm through the seat whose crosshead clamps a stave on the bridge when
/// the foot bar is pushed. A drawknife lies on the seat by the cooper's place at the -x end.
fn shaving_horse(cfg: &Cfg, x0: f64, x1: f64, yc: f64, z0: f64) -> Manifold {
    let st = cfg.fdm_min(1.4, 1.6);
    let zs = z0 + 7.0;
    let sw = 2.6;
    let seat = bx(x0, x1, yc - sw / 2.0, yc + sw / 2.0, zs - st, zs);
    let rl = cfg.r_haft(0.6);
    let legs = [x0 + 1.5, x1 - 1.5]
        .into_iter()
        .flat_map(|x| {
            [-1.0, 1.0].into_iter().map(move |s| {
                rod(
                    v(x, yc + s * 0.6, zs - st + 0.2),
                    v(x + (if x < (x0 + x1) / 2.0 { -1.2 } else { 1.2 }), yc + s * 2.4, z0 - 0.3),
                    rl,
                    cfg.seg(24),
                )
            })
        })
        .collect::<Vec<_>>();
    // bridge: a board from the seat at xb0 rising 2.8 mm to its raised end, which sits on a block
    let (xb0, xb1) = (x0 + 5.0, x1 - 0.6);
    let bt = cfg.fdm_min(1.2, 1.4);
    let rise = 3.0;
    let ztop = |x: f64| zs + bt + rise * (x - xb0) / (xb1 - xb0);
    let bridge = prism_on(
        &[[xb0, zs - 0.05], [xb1, zs - 0.05], [xb1, ztop(xb1)], [xb0, zs + bt]],
        yc - 1.3,
        yc + 1.3,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        v(0.0, 0.0, 0.0),
    );
    let block = bx(xb1 - 2.2, xb1, yc - 1.2, yc + 1.2, zs - 0.05, ztop(xb1) - 0.5);
    // stave clamped on the bridge
    let (xs0, xs1) = (xb0 + 2.0, xb1 + 1.2);
    let t = cfg.fdm_min(0.9, 1.1);
    let ang = rise.atan2(xb1 - xb0).to_degrees();
    let stave_ =
        stave(xs1 - xs0, 1.6, t, true).rotate(0.0, -ang, 0.0).translate((xs0 + xs1) / 2.0, yc, ztop((xs0 + xs1) / 2.0) - 0.05);
    // dumb head: arm through the bridge and seat, a crosshead bearing on the stave, foot bar below
    let xa = xb0 + 0.62 * (xb1 - xb0);
    let zh = ztop(xa) + t - 0.1;
    let aw = cfg.fdm_min(1.0, 1.2);
    let arm = bx(xa - aw / 2.0, xa + aw / 2.0, yc - 0.6, yc + 0.6, z0 + 1.2, zh + 1.6);
    let head = bx(xa - 1.0, xa + 1.0, yc - 2.4, yc + 2.4, zh, zh + 1.6);
    let foot = rod(v(xa, yc - 3.0, z0 + 1.8), v(xa, yc + 3.0, z0 + 1.8), cfg.r_haft(0.5), cfg.seg(24));
    let pin = rod(v(xa, yc - 1.8, zs - st / 2.0), v(xa, yc + 1.8, zs - st / 2.0), cfg.r_haft(0.45), cfg.seg(24));
    // drawknife: a curved-edge blade across the seat with a handle at each end, turned toward the cooper
    let dk = cfg.fdm_min(0.6, 1.0);
    let dx = x0 + 3.0;
    let blade = bx(dx - 0.6, dx + 0.6, yc - 2.2, yc + 2.2, zs - 0.05, zs + dk);
    let handles = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(dx, yc + s * 2.2, zs + 0.5), v(dx - 2.6, yc + s * 2.6, zs + 0.5), cfg.r_haft(0.45), cfg.seg(24)))
        .collect::<Vec<_>>();
    union(&[vec![seat, bridge, block, stave_, arm, head, foot, pin, blade], legs, handles].concat())
}

// ---------------------------------------------------------------- the cooper in his own barrel

/// Middle of the open barrel on the floor, its height and the outer radius of its ends and its belly.
const TUB: V3 = v(2.5, 4.0, BASE - 0.3);
const TUB_H: f64 = 12.0;
const TUB_R: [f64; 2] = [3.9, 4.6];

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The trussed barrel. It is filled up to just under the rim: the cooper closes its mouth, and a hollow below him would be sealed.
fn trussed_barrel(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let shell = barrel(cfg, TUB_H, TUB_R[0], TUB_R[1], rng, false, 18);
    let (z0, z1) = (0.6, TUB_H - 1.0);
    let side = linspace(z0, z1, 12).map(|z| [barrel_r(z, TUB_H, TUB_R[0], TUB_R[1]) - 0.5, z]);
    let core = revolve(&section(&[vec![[0.0, z0]], side.collect(), vec![[0.0, z1]]].concat()), cfg.seg(64));
    (&shell + &core).translate(TUB[0], TUB[1], TUB[2])
}

/// The cooper's frame: he would stand on the floor of the barrel, turned toward the dog (-Y). The rim is at RIM in it.
fn cooper_frame() -> Local {
    Local::new(TUB + UP * 1.2, rot(0.0, 0.0, -10.0), 1.0)
}

const RIM: f64 = TUB_H - 1.2;

/// His upper body, bent forward and to his right over the rim; the origin is in his waist.
fn trunk() -> Local {
    let k = cooper_frame();
    Local::new(k.p(0.0, 0.0, 12.0), k.r * rot(14.0, -9.0, 0.0), 1.0)
}

/// Shoulder, elbow and wrist of the arm that reaches for the hammer.
fn reach() -> [V3; 3] {
    let t = trunk();
    let sh = t.p(-3.2, -0.2, 6.5);
    let [grip, _] = hammer_line();
    let (elbow, wrist) = two_bone(sh, grip, 4.9, 4.6, v(-1.0, 0.0, 0.3));
    [sh, elbow, wrist]
}

fn cooper(cfg: &Cfg) -> Vec<Op> {
    let (k, t) = (cooper_frame(), trunk());
    let mut o = vec![
        add(k.cone([0.0, 0.0, 9.6], [0.0, 0.0, 11.2], 3.2, 3.2), 0.0), // fills the mouth of the barrel
        add(k.ell([0.0, -0.3, 12.2], [3.5, 3.4, 2.0]), 0.4),           // and bulges over the rim
        add(t.cone([0.0, 0.0, 0.5], [0.0, 0.0, 5.5], 2.9, 2.6), 0.4),
        add(t.ell([0.0, -0.2, 6.0], [3.5, 2.3, 2.6]), 0.5),
        add(t.cone([0.0, -0.1, 7.5], [0.0, -0.9, 10.2], 1.35, 1.25), 0.25),
    ];
    // leather apron: hem of the bib, its sides and the straps over the shoulders to the back
    let seam = cfg.pick(0.3, 0.45);
    let hem: Vec<[f64; 3]> = linspace(-38.0, 38.0, 9).map(|a: f64| [2.76 * a.to_radians().sin(), -2.76 * a.to_radians().cos(), 3.6]).collect();
    o.push(add(t.tube(&hem, &[seam]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(t.tube(&[[1.7 * s, -2.18, 3.6], [2.3 * s, -1.75, 2.0], [2.75 * s, -1.0, 0.6]], &[seam]), 0.05));
        o.push(add(t.tube(&[[1.7 * s, -2.18, 3.6], [1.65 * s, -2.2, 6.4], [1.5 * s, -0.3, 8.35], [1.0 * s, 2.3, 5.4], [0.3 * s, 2.85, 1.4]], &[seam]), 0.05));
        if !cfg.fdm {
            o.push(add(t.sphere([1.7 * s, -2.4, 3.6], 0.42), 0.04)); // buckles
        }
    }
    // the right arm, stretched toward the hammer, fingers spread
    let [sh, elbow, wrist] = reach();
    let d = (wrist - elbow).unit();
    o.extend(sleeved(cfg, sh, elbow, wrist, 0.88));
    o.push(add(Cone(wrist, wrist + d * 0.8, 0.6, 0.62), 0.15));
    o.extend(open_hand(cfg, wrist + d * 1.2, d, v(0.0, 1.0, 0.0), 0.95, 0.12, 0.45, false));
    // the left one, braced on the rim
    let (u, w) = (k.dir(0.94, -0.34, 0.0), k.dir(0.34, 0.94, 0.0));
    let c = k.p(0.0, 0.0, RIM) + u * TUB_R[0];
    let out = (u * 0.55 + UP * 0.83).unit();
    o.extend(grip(cfg, c, w, out, 0.5, 0.92, -1.0));
    let sh = t.p(3.2, 0.0, 6.5);
    let (elbow, wrist) = two_bone(sh, c + out * 1.7, 4.9, 4.7, k.dir(1.0, 0.7, 0.2));
    o.extend(sleeved(cfg, sh, elbow, wrist, 0.88));
    o.push(add(Cone(wrist, c + out * 1.0, 0.62, 0.65), 0.15));

    // head: teeth clenched, looks down at the dog
    let h = Local::new(t.p(0.0, -1.4, 11.6), k.r * rot(30.0, -8.0, 0.0), 1.0);
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, -0.14), (0.7, 0.5), 0.0));
    o.push(add(h.ell([0.0, 0.75, 0.2], [2.05, 1.85, 2.05]), 0.1)); // hair
    for s in [-1.0, 1.0] {
        // worried brows and a mustache with turned-up ends
        o.push(add(h.tube(&[[0.3 * s, -2.1, 0.88], [0.8 * s, -2.1, 0.78], [1.35 * s, -1.75, 0.5]], &[cfg.pick(0.3, 0.45)]), 0.08));
        let line = [[0.05 * s, -2.4, -0.92], [0.8 * s, -2.3, -1.05], [1.55 * s, -1.85, -1.1], [2.0 * s, -1.6, -0.6]];
        o.push(add(h.tube(&line, &[cfg.pick(0.36, 0.5), cfg.pick(0.42, 0.5), cfg.pick(0.34, 0.5), cfg.pick(0.3, 0.5)]), 0.08));
    }
    // leather cap
    o.push(add(h.ell([0.0, 0.25, 1.15], [2.1, 2.2, 1.6]), 0.08));
    o.push(add(hoop(h.p(0.0, 0.25, 1.1), h.dir(0.0, 0.0, 1.0), 2.05, cfg.pick(0.35, 0.5)), 0.06));
    o
}

/// The dog's frame: it looks up at the cooper, chest on the ground and rump in the air.
fn dog_frame() -> Local {
    Local::new(v(3.5, -6.3, BASE - 0.15), rot(0.0, 0.0, -150.0), 0.85)
}

fn dog_skull() -> Local {
    let k = dog_frame();
    Local::new(k.p(0.0, -3.2, 5.2), k.r * rot(-15.0, 0.0, 0.0), k.s)
}

/// The hammer in the dog's mouth: the middle of its head, and the other end of its haft.
fn hammer_line() -> [V3; 2] {
    let h = dog_skull();
    let (c, d) = (h.p(0.0, -1.7, -0.75), h.dir(1.0, 0.0, 0.0));
    [c + d * 2.6, c - d * 1.6]
}

fn dog(cfg: &Cfg) -> Vec<Op> {
    let (k, h) = (dog_frame(), dog_skull());
    let mut o = vec![
        add(k.ell([0.0, -0.6, 2.4], [1.4, 1.8, 1.5]), 0.0),
        add(k.cone([0.0, 0.2, 2.8], [0.0, 3.7, 4.5], 1.3, 1.1), 0.4),
        add(k.ell([0.0, 4.2, 4.6], [1.3, 1.5, 1.4]), 0.4),
        add(k.cone([0.0, -1.3, 3.1], [0.0, -2.9, 4.9], 1.2, 0.9), 0.5),
    ];
    let thin = cfg.pick(0.42, 0.62);
    for s in [-1.0, 1.0] {
        o.extend(dog_leg(cfg, &k, [[1.05 * s, -0.7, 2.0], [1.35 * s, 0.45, 0.5], [1.3 * s, -1.6, 0.36], [1.3 * s, -2.6, 0.4]], [0.85, 0.6, thin, thin]));
        o.extend(dog_leg(cfg, &k, [[0.95 * s, 4.2, 4.2], [1.25 * s, 3.4, 2.6], [1.2 * s, 5.3, 1.9], [1.2 * s, 5.1, 0.45]], [1.05, 0.7, thin, thin]));
    }
    // tail up, wagging
    o.push(add(k.vine(&[[0.0, 5.2, 5.2], [0.1, 6.0, 6.5], [0.5, 6.0, 7.8], [1.1, 5.5, 8.7]], &[0.75, 0.6, 0.55, cfg.pick(0.4, 0.6)]), 0.3));
    o.push(add(hoop(k.p(0.0, -2.05, 3.95), k.dir(0.0, -0.66, 0.75), 1.08 * k.s, cfg.pick(0.36, 0.5)), 0.03)); // collar
    o.extend(dog_head(cfg, &h, false));
    // lower jaw, the haft between it and the muzzle
    o.push(add(h.cone([0.0, -0.5, -0.75], [0.0, -2.1, -1.45], 0.55, 0.48), 0.12));
    let [head, end] = hammer_line();
    let m = Local::new(head, h.r, 1.0);
    o.push(add(Cone(head, end, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.04));
    o.push(add(m.cuboid([0.0; 3], [0.85, 1.3, 0.85], 0.15), 0.03));
    if !cfg.fdm {
        o.push(sub(m.cuboid([0.9, 0.0, 0.0], [0.15, 0.1, 0.5], 0.02), 0.02)); // wedge in the eye of the hammer
    }
    o
}

/// The mouse's frame: it runs to -X. One unit is 1.4 mm.
fn mouse_frame() -> Local {
    Local::new(v(-5.4, 0.5, BASE - 0.1), rot(0.0, 0.0, -90.0), 1.4)
}

/// Mouse on its hind legs that bowls a hoop along with a stick.
fn mouse(cfg: &Cfg) -> Vec<Op> {
    let k = mouse_frame();
    let limb = cfg.pick(0.24, 0.38);
    let mut o = vec![
        add(k.ell([0.0, 0.1, 1.2], [0.62, 0.68, 0.88]), 0.0),
        add(k.ell([0.0, -0.3, 2.2], [0.55, 0.65, 0.52]), 0.15),
        add(k.cone([0.0, -0.6, 2.15], [0.0, -1.15, 2.0], 0.36, cfg.pick(0.2, 0.36)), 0.12),
        add(k.tube(&[[0.0, 0.6, 0.7], [-0.1, 1.3, 0.55], [-0.3, 1.9, 1.0]], &[cfg.pick(0.34, 0.5)]), 0.1),
        // legs in mid-stride
        add(k.cone([0.3, -0.1, 0.7], [0.36, -0.6, 0.25], 0.32, limb), 0.1),
        add(k.ell([0.36, -0.8, 0.16], [0.26, 0.45, 0.24]), 0.06),
        add(k.cone([-0.3, 0.2, 0.7], [-0.36, 0.75, 0.35], 0.32, limb), 0.1),
        add(k.ell([-0.36, 0.85, 0.2], [0.26, 0.32, 0.3]), 0.06),
        // arms: one with the stick, the other thrown back
        add(k.cone([0.45, -0.15, 1.6], [0.5, -1.0, 1.45], 0.26, limb), 0.08),
        add(k.cone([-0.45, 0.0, 1.6], [-0.85, 0.5, 1.35], 0.26, limb), 0.08),
        add(k.cone([0.5, -0.8, 1.3], [0.5, -2.05, 2.45], limb, limb), 0.04),
        // the hoop, on edge
        add(hoop(k.p(0.5, -3.2, 1.55), k.dir(1.0, 0.0, 0.0), 1.45 * k.s, cfg.pick(0.38, 0.5)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.52 * s, 0.05, 2.7], [0.5, cfg.pick(0.26, 0.37), 0.5], rot(0.0, 0.0, 14.0 * s)), 0.06));
        if !cfg.fdm {
            o.push(sub(k.ell([0.52 * s, -0.2, 2.74], [0.25, 0.14, 0.25]), 0.04));
            o.push(add(k.sphere([0.3 * s, -0.76, 2.36], 0.13), 0.02));
        }
    }
    o
}

/// Pail of water with two hoops and a bail, for when the fire in the staves gets too lively.
fn pail(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (h, sg) = (4.6, cfg.seg(48));
    let wall = cfg.fdm_min(0.7, 1.0);
    let r = |z: f64| 1.9 + 0.5 * z / h;
    let tub = &cone(0.0, 0.0, -0.3, r(-0.3), r(h), h + 0.3, sg) - &cone(0.0, 0.0, h - 1.0, r(h - 1.0) - wall, r(h) - wall + 0.05, 1.1, sg);
    let hb = cfg.fdm_min(0.6, 1.0);
    let hoops = [0.7, h - 1.9].map(|zc| ring(cfg, 0.0, 0.0, zc, r(zc) + 0.35, r(zc) - 0.5, hb, 48));
    let bail: Vec<V3> = linspace(0.0, 180.0, 13)
        .map(|a: f64| v(0.0, (r(h) - 0.3) * a.to_radians().cos(), h - 0.3 + 2.6 * a.to_radians().sin()))
        .collect();
    let bail = chain(&bail, &[cfg.r_haft(0.45); 13], cfg.seg(16));
    union(&[vec![tub, bail], hoops.to_vec()].concat()).rotate(0.0, 0.0, 35.0).translate(x, y, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// The cooper closes the mouth of the barrel without a sealed hollow below him and does not get at the hammer; the dog, the
    /// mouse with its hoop and the pail are one body each, stand on the floor and are clear of the barrels round them.
    #[test]
    fn the_cooper_is_stuck() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let tub = trussed_barrel(cfg, &mut Rng::new(161));
            let [man, dog, mouse] = [cooper(cfg), dog(cfg), mouse(cfg)].map(|o| sculpted(cfg, &o));
            let pail = pail(cfg, -16.2, -16.6, BASE);
            let both = &tub + &man;
            for (name, m) in [("barrel", &tub), ("cooper", &man), ("cooper in the barrel", &both), ("dog", &dog), ("mouse", &mouse), ("pail", &pail)] {
                assert!(whole(m), "{name} {:?}, fdm {fdm}", bounds(m));
                // a sealed hollow would be a body of its own with a negative volume
                assert!(m.decompose().iter().all(|b| b.volume() > -1e-3), "hollow in {name}, fdm {fdm}");
            }
            // his waist fills the mouth, his head stays below the top of the walls
            let mouth = cyl(TUB[0], TUB[1], TUB[2] + TUB_H - 0.5, 2.5, 0.4, 32);
            assert!((&mouth - &both).volume() < 0.02, "gap at the waist, fdm {fdm}");
            assert!(bounds(&man)[5] < BASE + 31.0, "cooper {:?}, fdm {fdm}", bounds(&man));

            // the hand ends over the hammer, 1 mm or more short of it
            let near = |a: &Manifold, b: &Manifold, d: f64| {
                (0..14).any(|i| {
                    let (x, y, z) = [(1., 0., 0.), (-1., 0., 0.), (0., 1., 0.), (0., -1., 0.), (0., 0., 1.), (0., 0., -1.)]
                        .into_iter()
                        .chain((0..8).map(|j: i32| [j & 1, j >> 1 & 1, j >> 2].map(|b| (2 * b - 1) as f64 / 3f64.sqrt())).map(|[x, y, z]| (x, y, z)))
                        .nth(i)
                        .unwrap();
                    !(a ^ &b.translate(d * x, d * y, d * z)).is_empty()
                })
            };
            assert!((&man ^ &dog).is_empty() && !near(&man, &dog, 1.0), "he has the hammer, fdm {fdm}");
            assert!((&dog ^ &tub).is_empty() && !near(&dog, &tub, 0.3), "dog at the barrel, fdm {fdm}");

            let floor = bx(-19.0, 19.0, -19.0, 19.0, 0.0, BASE - 0.02);
            let k = dog_frame();
            for [x, y] in [[-1.3, -2.9], [1.3, -2.9], [-1.2, 4.8], [1.2, 4.8]] {
                let c = k.p(x, y, 0.0);
                let paw = &dog ^ &(&floor ^ &cyl(c[0], c[1], 0.0, 0.9, 5.0, 24));
                assert!(paw.volume() > 0.01, "paw at {x} {y} in the air, fdm {fdm}");
            }
            let e = bounds(&dog);
            assert!(e[0] > -2.2 && e[3] < 9.0 && e[1] > -12.6 && e[2] > 2.0, "dog {e:?}, fdm {fdm}");

            // the mouse between the crib, the raised staves and the barrel; its hoop touches the floor too
            let e = bounds(&mouse);
            assert!(e[0] > -13.0 && e[3] < -1.9 && e[1] > -2.8 && e[4] < 2.4 && e[2] > 2.0, "mouse {e:?}, fdm {fdm}");
            assert!((&mouse ^ &tub).is_empty(), "mouse at the barrel, fdm {fdm}");
            let track = &mouse ^ &(&floor ^ &bx(-11.5, -8.3, -3.0, 3.0, 0.0, 10.0));
            assert!(track.volume() > 0.003, "hoop in the air, fdm {fdm}");

            let staves = raised_barrel(cfg, -8.5, -9.5, BASE, &mut Rng::new(161));
            for (name, m) in [("dog", &dog), ("mouse", &mouse), ("pail", &pail)] {
                assert!((m ^ &staves).is_empty(), "{name} at the raised staves, fdm {fdm}");
            }
            let horse = shaving_horse(cfg, -1.0, 17.0, -14.5, BASE);
            assert!((&dog ^ &horse).is_empty(), "dog at the shaving horse {:?}, fdm {fdm}", bounds(&(&dog ^ &horse)));
        }
    }
}
