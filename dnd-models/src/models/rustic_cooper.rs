//! Cooper's shop, 2x2. Half-timber back and west walls on a fieldstone plinth; the front and the east
//! (yard) side stand open under a front beam and an end tie beam carried on one corner post with
//! 45-degree knee braces. A removable 50-degree shingle gable roof with timber gables. Two pieces:
//! shop and roof.
use crate::geom::{M3, V3, linspace, v};
use crate::kits::rustic_village::{BASE, barrel, earth, ell, ring, wall};
use crate::kits::village::{Opening, T, bx, cyl, diff, hull, on_face, prism_on, rod, union};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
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
    parts.push(barrel(cfg, 12.0, 3.9, 4.6, &mut rng, false, 18).translate(2.5, 4.0, z0 - 0.3));
    // hoop driver and hammer resting on the trussed barrel's rim
    let rh = cfg.r_haft(0.45);
    parts.push(bx(0.2, 1.6, 6.2, 8.8, z0 + 11.5, z0 + 12.6));
    parts.push(
        &rod(v(5.5, 2.0, z0 + 11.9), v(5.5, 7.5, z0 + 11.9), rh, cfg.seg(24)) + &bx(4.6, 6.4, 1.0, 3.0, z0 + 11.3, z0 + 13.0),
    );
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
