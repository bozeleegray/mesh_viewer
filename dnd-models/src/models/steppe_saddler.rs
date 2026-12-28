//!
use crate::geom::{modulo, v};
use crate::kits::desert::ring_lip;
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{
    bucket, chest, felt_roof, felt_rug, horses_clip, horses_lashing, horses_ring, horses_rope, loop_, rack_saddle, roof_profile,
    saddle_blanket, tub,
};
use crate::kits::village::{
    arange, bx, cyl, cyl_x, diff, hull, linspace_open, prism, revolve, rod, section, sign, sphere, union, G, T,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(176);
    let hp = G;
    let (r, hw) = (20.0, 38.0);
    let (ri, zt) = (r - T, GP + hw);
    let sg = cfg.seg(128);
    let rp = r - T / 2.0;
    // ground: grass round the tent, kept off the tent floor and the work pieces outside
    let frames = vec![[26.8, 45.0], [26.8, 135.0]];
    let keep = &(&(&cyl(0.0, 0.0, -1.0, r + 1.5, 80.0, cfg.seg(64))
        + &union(
            &frames
                .iter()
                .copied()
                .map(|[d, a]| {
                    bx(-8.2, 8.2, -4.0, 4.0, -1.0, 40.0).rotate(0.0, 0.0, a - 90.0).translate(
                        d * a.to_radians().cos(),
                        d * a.to_radians().sin(),
                        0.0,
                    )
                })
                .collect::<Vec<_>>(),
        ))
        + &cyl(-18.5, -18.5, -1.0, 7.6, 40.0, 24))
        + &cyl(18.6, -18.6, -1.0, 4.6, 40.0, 24);
    let plate = grass_plate(cfg, hp, hp, &mut rng, &keep, 14, 3, &[[0.0, -23.0, 6.0, 2.2]], &[[-21.6, 3.0, -21.2, 13.0]]);
    let mut parts = vec![plate];
    // frame: six painted posts, a felt valance band with a rope band, felt walls rolled up under it
    let pr = 1.3;
    for k in 0..6 {
        let a = (60.0 * k as f64).to_radians();
        let (x, y) = (rp * a.cos(), rp * a.sin());
        parts.extend([
            cyl(x, y, GP - 0.4, pr, zt - 1.0 - GP + 0.4, 20),
            bx(x - 1.8, x + 1.8, y - 1.8, y + 1.8, GP - 0.2, GP + 0.9),
        ]);
        let sb = cfg.pick(0.3, 0.45);
        // painted bands
        for zz in [GP + 3.0, GP + 4.6, zt - 9.6] {
            parts.push(cyl(x, y, zz, pr + sb, cfg.pick(0.7, 1.2), 20));
        }
    }
    let sk = 0.55;
    let prof = vec![[ri, zt - 2.4], [r, zt - 4.8], [r + sk, zt - 4.25], [r + sk, zt], [ri, zt]];
    parts.push(revolve(&section(&prof), sg));
    let rr = cfg.pick(0.55, 0.7);
    let rb = r + sk + rr * 0.5;
    parts.push(revolve(&CrossSection::circle(rr, 12 as i32).translate(rb, zt - 2.2), sg));
    for k in 0..6 {
        let a = (30.0 + 60.0 * k as f64).to_radians();
        parts.push(sphere(rr * 1.6, 12).scale(1.0, 1.0, 0.8).translate(rb * a.cos(), rb * a.sin(), zt - 2.2));
        let tl = vec![v(rb * a.cos(), rb * a.sin(), zt - 2.2), v((rb + 0.2) * a.cos(), (rb + 0.2) * a.sin(), zt - 4.6)];
        parts.push(horses_rope(&tl, rr * 0.75, false));
    }
    let (rl, zr) = (r - 0.3, zt - 4.8 - 1.15);
    parts.push(revolve(&CrossSection::circle(1.4, 16 as i32).translate(rl, zr), sg));
    let tr = cfg.pick(0.35, 0.55);
    for k in 0..12 {
        let a = 30.0 * k as f64 + 15.0;
        let tie =
            horses_ring(1.65, tr, "y").rotate(0.0, 0.0, a).translate(rl * a.to_radians().cos(), rl * a.to_radians().sin(), zr);
        parts.push(tie);
    }
    parts.push(ring_lip(cfg, ri, zt, 0.0, None));
    // inside
    let z = GP;
    let (stand, zf) = forming_stand(cfg, -8.0, -0.5, z);
    parts.extend([stand, rack_saddle(cfg, -8.0, -0.5, zf - 0.5, 90.0, 3.8)]);
    parts.push(stitch_bench(cfg, 8.5, 1.5, z));
    parts.push(strap_rack(cfg, -10.6, 10.6, 14.5, GP + 22.0));
    for sx in [-1.0, 1.0] {
        parts.push(horses_lashing(cfg, sx * rp * 0.5, rp * 3.0_f64.sqrt() / 2.0, GP + 22.0, pr * 0.95, 2));
    }
    parts.push(chest(cfg, -7.0, 10.6, z, 7.0, 3.6, 4.6, 0.0, "horse"));
    parts.push(saddle_tree(cfg, -7.0, 10.6, z + 4.7, 90.0));
    parts.push(hide_stack(cfg, 8.6, 11.8, z, &mut rng));
    parts.push(bucket(cfg, 12.6, -7.6, z, 1.6, 3.0));
    parts.push(felt_rug(cfg, -5.0, 5.0, -15.5, -6.5, z, true));
    let th = cfg.pick(0.6, 0.9);
    parts.push(saddle_blanket(cfg, 2.2, -12.4, z + th, 5.0, 4.0, 15.0));
    let ot = cfg.fdm_min(0.6, 1.1);
    // leather offcuts
    for [cx, cy, a, l] in [[-2.6, -9.0, 30.0, 4.2], [-1.0, -13.6, -20.0, 3.0], [3.2, -8.4, 75.0, 3.6]] {
        let ow = cfg.pick(0.6, 0.8);
        parts.push(bx(-l / 2.0, l / 2.0, -ow, ow, 0.0, ot).rotate(0.0, 0.0, a).translate(cx, cy, z + th + 0.2));
    }
    // outside: two hide stretching frames, a pegged-out hide and a soaking tub
    for [d, a] in frames.iter().copied() {
        let (cx, cy) = (d * a.to_radians().cos(), d * a.to_radians().sin());
        parts.push(drying_frame(cfg, cx - 5.2, cx + 5.2, cy, GP, 18.0, &mut rng, a - 90.0, [cx, cy]));
    }
    parts.push(pegged_hide(cfg, -18.5, -18.5, GP, 45.0, &mut rng));
    parts.push(tub(cfg, 18.6, -18.6, GP, 3.0, 4.2));
    let base = horses_clip(&union(&parts), hp, hp);
    let rprof = roof_profile(ri, zt, 5.0, [52.0, 45.0], None);
    let (roof, _, _) = felt_roof(cfg, ri, r, zt, &rprof, 2.0, 1.6, 6, 18, 6, true);
    Ok(Built { pieces: vec![("base", base), ("roof", horses_clip(&roof, hp, hp))], info: Vec::new() })
}

/// Saddle-forming stand along Y: a rounded wooden back (the form) on four splayed legs with stretchers.
fn forming_stand(cfg: &Cfg, x: f64, y: f64, z: f64) -> (Manifold, f64) {
    let h = 8.0;
    let lr = cfg.r_haft(0.6);
    let mut parts = vec![
        hull(
            &[-1.0, 1.0]
                .into_iter()
                .map(|sy| sphere(1.0, 20).scale(1.9, 1.2, 1.5).translate(x, y + sy * 3.6, z + h - 1.5))
                .collect::<Vec<_>>(),
        ),
        bx(x - 1.2, x + 1.2, y - 4.0, y + 4.0, z + h - 3.2, z + h - 1.6),
    ];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x + sx * 0.9, y + sy * 3.2, z + h - 2.8), v(x + sx * 2.5, y + sy * 4.2, z - 0.2), lr, 10));
        }
        parts.push(rod(v(x + sx * 2.0, y - 3.9, z + 2.2), v(x + sx * 2.0, y + 3.9, z + 2.2), lr, 10));
    }
    (union(&parts), z + h)
}

/// Saddler's stitching bench along Y, sat astride: a plank seat on splayed legs, a clamp of two jaws
/// near the +Y end gripping a stitched strap, and tools on the seat (mallet, awl, round knife, thread).
fn stitch_bench(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (l, w, h) = (12.0, 3.6, 6.0);
    let bt = cfg.pick(1.0, 1.2);
    let zs = z + h;
    let mut parts = vec![bx(x - w / 2.0, x + w / 2.0, y - l / 2.0, y + l / 2.0, zs - bt, zs)];
    let lr = cfg.r_haft(0.55);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(rod(
                v(x + sx * 1.1, y + sy * (l / 2.0 - 1.2), zs - bt * 0.3),
                v(x + sx * 2.1, y + sy * (l / 2.0 - 0.4), z - 0.2),
                lr,
                10,
            ));
        }
    }
    // clamp
    let yj = y + l / 2.0 - 2.2;
    let jt = cfg.pick(0.9, 1.2);
    let gap = cfg.pick(0.7, 1.0);
    parts.push(bx(x - 1.5, x + 1.5, yj - gap / 2.0 - jt, yj - gap / 2.0, zs - 0.5, zs + 8.6));
    parts.push(bx(x - 1.5, x + 1.5, yj + gap / 2.0, yj + gap / 2.0 + jt, zs - 0.5, zs + 9.0));
    // jaws joined at the foot
    parts.push(bx(x - 1.5, x + 1.5, yj - gap / 2.0 - 0.1, yj + gap / 2.0 + 0.1, zs - 0.5, zs + 1.6));
    // wedge peg
    parts.push(rod(
        v(x, yj - gap / 2.0 - jt - 0.8, zs + 3.0),
        v(x, yj + gap / 2.0 + jt + 0.8, zs + 3.0),
        cfg.r_haft(cfg.pick(0.5, 0.6)),
        10,
    ));
    // strap gripped in the jaws, stitch row along it
    let st = gap + 0.1;
    parts.push(bx(x - 1.2, x + 1.2, yj - st / 2.0, yj + st / 2.0, zs + 4.0, zs + 11.4));
    if !cfg.fdm {
        for zz in arange(zs + 6.0, zs + 11.0, 0.9) {
            parts.push(sphere(0.32, 8).translate(x + 0.7, yj - st / 2.0, zz));
        }
    }
    // tools on the seat (toward -Y)
    let hr = cfg.r_haft(0.45);
    // mallet
    parts.extend([
        rod(v(x - 1.3, y - 5.4, zs + hr * 0.8), v(x + 0.7, y - 4.2, zs + hr * 0.8), hr, 8),
        rod(v(x + 0.9, y - 5.3, zs + 0.85), v(x + 0.4, y - 3.3, zs + 0.85), 0.9, 14),
    ]);
    // awl
    parts.extend([
        rod(v(x - 1.4, y - 2.0, zs + 0.5), v(x - 0.1, y - 1.6, zs + 0.5), 0.55, 10),
        sphere(0.6, 10).translate(x - 1.4, y - 2.0, zs + 0.5),
        rod(v(x - 0.1, y - 1.6, zs + 0.45), v(x + 1.2, y - 1.25, zs + cfg.pick(0.3, 0.55)), cfg.pick(0.3, 0.55), 8),
    ]);
    let kt = cfg.pick(0.5, 1.1);
    let knife = &cyl(x - 0.2, y + 0.7, zs - 0.1, 1.5, kt + 0.1, 20) ^ &bx(x - 2.0, x + 2.0, y + 0.7, y + 3.0, zs - 1.0, zs + 2.0);
    parts.extend([knife, rod(v(x - 0.2, y + 0.8, zs + kt * 0.5), v(x - 0.2, y - 0.6, zs + 0.7), cfg.pick(0.45, 0.55), 8)]);
    let fl = cfg.pick(0.35, 0.9);
    let sh = cfg.pick(1.5, 2.2);
    // thread spool
    parts.extend([
        cyl(x + 1.0, y + 0.9, zs - 0.1, 0.6, sh, 14),
        cyl(x + 1.0, y + 0.9, zs - 0.1, 0.85, fl, 14),
        cyl(x + 1.0, y + 0.9, zs + sh - 0.1 - fl, 0.85, fl, 14),
    ]);
    union(&parts)
}

/// Pole between two tent posts with straps folded over it, a bridle, a rope coil and a leather flask.
fn strap_rack(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64) -> Manifold {
    let rr = cfg.r_haft(0.7);
    let mut parts = vec![cyl_x(y, z, rr, x0, x1, 16)];
    let st = cfg.fdm_min(0.6, 1.1);
    for [xx, l] in [[-5.6, 8.0], [-4.0, 6.4], [5.0, 7.2]] {
        // half-width
        let sw = cfg.pick(0.6, 0.8);
        for s in [-1.0, 1.0] {
            let yy = y + s * (rr + st / 2.0);
            parts.push(bx(xx - sw, xx + sw, yy - st / 2.0, yy + st / 2.0, z - l * (if s < 0.0 { 1.0 } else { 0.7 }), z));
        }
        parts.push(&cyl_x(y, z, rr + st, xx - sw, xx + sw, 16) ^ &bx(xx - 1.0, xx + 1.0, y - 3.0, y + 3.0, z, z + 3.0));
        // buckle
        if !cfg.fdm {
            parts.push(
                &bx(xx - 0.8, xx + 0.8, y - rr - st - 0.3, y - rr - st + 0.05, z - l + 1.0, z - l + 2.0)
                    - &bx(xx - 0.4, xx + 0.4, y - 3.0, y, z - l + 1.3, z - l + 1.7),
            );
        }
    }
    let cr = cfg.pick(0.35, 0.5);
    let rb = 2.2;
    // bridle
    parts.push(loop_([-0.4, y - 0.2, z + rr + cr - rb - 0.15], rb * 0.8, rb, "xz", cr, 14));
    parts.push(loop_([0.2, y - 0.5, z - rb * 2.0 - 0.6], 1.2, 2.4, "xz", cr, 14));
    // rope coil
    for (k, [dx, r]) in [[1.6, 2.6], [2.0, 2.4], [2.4, 2.5]].into_iter().enumerate() {
        parts.push(horses_ring(r, cr * 1.15, "y").translate(dx, y + 0.3 * (k as f64 - 1.0), z + rr + cr - r - 0.2));
    }
    // flask on a cord
    let fx = -1.8;
    let zf = z - 6.0;
    parts.extend([
        sphere(1.0, 20).scale(1.5, 0.9, 2.0).translate(fx, y - rr - 0.6, zf),
        cyl(fx, y - rr - 0.6, zf + 1.6, 0.5, 1.4, 12),
        rod(v(fx, y - rr - 0.6, zf + 2.9), v(fx + 0.3, y - rr * 0.5, z), cfg.r_haft(0.35), 8),
    ]);
    union(&parts)
}

/// Bare wooden saddle tree (long axis Y): two side bars tilted out, a high front and a lower rear arch.
fn saddle_tree(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let bt = cfg.pick(0.7, 1.1);
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let bar = bx(-bt / 2.0, bt / 2.0, -3.6, 3.6, 0.0, 1.5).rotate(0.0, sx * 28.0, 0.0).translate(sx * 1.4, 0.0, 0.1);
        parts.push(bar);
    }
    let ar = cfg.pick(0.45, 0.55);
    for [yy, sz] in [[-3.0, 1.6], [3.0, 1.15]] {
        let arch = (&horses_ring(1.5, ar, "y").scale(1.0, 1.0, sz) ^ &bx(-3.0, 3.0, -2.0, 2.0, 0.0, 5.0)).translate(0.0, yy, 1.0);
        parts.push(arch);
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Pallet of tanned hides: slatted pallet and four folded hides, each a little smaller than the one
/// under it (no overhanging edges), with a rolled fold along one side.
fn hide_stack(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![bx(x - 3.6, x + 3.6, y - 2.6, y + 2.6, z - 0.2, z + 1.0)];
    if !cfg.fdm {
        parts[0] = &parts[0]
            - &union(
                &[y - 1.3, y, y + 1.3]
                    .into_iter()
                    .map(|yy| bx(x - 4.0, x + 4.0, yy - 0.2, yy + 0.2, z + 0.6, z + 1.2))
                    .collect::<Vec<_>>(),
            );
    }
    let t = cfg.pick(0.8, 1.1);
    let mut zz = z + 0.95;
    for k in 0..4 {
        let (hx, hy) = (3.3 - 0.25 * k as f64, 2.3 - 0.2 * k as f64);
        let hide = hull(&[bx(-hx, hx, -hy, hy, 0.0, 0.01), bx(-hx + 0.2, hx - 0.2, -hy + 0.2, hy - 0.2, t, t + 0.01)]);
        let fold = cyl_x(0.0, t * 0.5, t * 0.5 + 0.15, -hx + 0.25, hx - 0.25, 16).translate(0.0, -hy + 0.4, 0.0);
        parts.push(union(&[hide, fold]).rotate(0.0, 0.0, rng.uniform(-3.0, 3.0)).translate(x + rng.uniform(-0.1, 0.1), y, zz));
        zz += t - 0.05;
    }
    union(&parts)
}

/// Outline (x, z) of a flayed hide stretched flat: an oval body with four leg flaps on the diagonals,
/// a neck at the top and a short tail at the bottom, and a slightly ragged edge.
fn hide_outline(cx: f64, cz: f64, rx: f64, rz: f64, rng: &mut Rng, n: usize) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for t in linspace_open(0.0, 2.0 * PI, n) {
        let mut r = 1.0;
        for (ang, amp, wid) in
            [(45, 0.2, 16.0), (135, 0.2, 16.0), (225, 0.24, 15.0), (315, 0.24, 15.0), (90, 0.08, 20.0), (270, 0.1, 10.0)]
        {
            let da = modulo(t.to_degrees() - ang as f64 + 180.0, 360.0) - 180.0;
            r += amp * (-(da / wid).powi(2)).exp();
        }
        // waisting between the flaps
        for ang in [68, 112, 248, 292] {
            let da = modulo(t.to_degrees() - ang as f64 + 180.0, 360.0) - 180.0;
            r -= 0.06 * (-(da / 14.0).powi(2)).exp();
        }
        r *= 1.0 + rng.uniform(-0.015, 0.015);
        pts.push([cx + rx * r * t.cos() / 1.18, cz + rz * r * t.sin() / 1.18]);
    }
    pts
}

/// Polygon in the XZ plane, extruded through y in [y0, y1].
fn xz_plate(pts: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    let mut cs = section(&pts.iter().copied().map(|[x, z]| [x, z]).collect::<Vec<_>>());
    if cs.area() < 0.0 {
        cs = section(&pts.iter().rev().cloned().map(|[x, z]| [x, z]).collect::<Vec<_>>());
    }
    Manifold::extrude(&cs, y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

/// Upright hide stretching frame in the XZ plane: two posts dug into the yard, top and bottom rails
/// pegged through them, and a hide laced into the opening by cords running out to the frame.
/// yaw rotates the finished frame about the vertical axis through pivot (x, y).
fn drying_frame(cfg: &Cfg, xa: f64, xb: f64, y: f64, z0: f64, h: f64, rng: &mut Rng, yaw: f64, pivot: [f64; 2]) -> Manifold {
    let p = cfg.fdm_min(1.8, 2.0);
    let ht = cfg.fdm_min(0.8, 1.2);
    let rh = cfg.r_haft(0.42);
    let posts = [xa, xb]
        .into_iter()
        .map(|x| bx(x - p / 2.0, x + p / 2.0, y - p / 2.0, y + p / 2.0, z0 - 0.5, z0 + h))
        .collect::<Vec<_>>();
    let (zt, zb) = (z0 + h - 2.2, z0 + 2.6);
    let rails = vec![
        bx(xa - 1.6, xb + 1.6, y - p / 2.0 + 0.2, y + p / 2.0 - 0.2, zt - 1.6, zt),
        bx(xa - 1.0, xb + 1.0, y - p / 2.0 + 0.2, y + p / 2.0 - 0.2, zb, zb + 1.6),
    ];
    let pegs = if cfg.fdm {
        Vec::new()
    } else {
        {
            let mut list = Vec::new();
            for x in [xa, xb] {
                for zz in [zt - 0.8, zb + 0.8] {
                    list.push(cyl(x, y + p / 2.0 - 0.3, zz, 0.35, 0.6, 12));
                }
            }
            list
        }
    };
    // rammed-earth collars / chocks round each post foot
    let feet = [xa, xb]
        .into_iter()
        .map(|x| {
            prism(
                &[[y - 2.4, z0 - 0.05], [y + 2.4, z0 - 0.05], [y + p / 2.0, z0 + 2.4], [y - p / 2.0, z0 + 2.4]],
                x - p / 2.0,
                x + p / 2.0,
            )
        })
        .collect::<Vec<_>>();
    let (ix0, ix1, iz0, iz1) = (xa + p / 2.0, xb - p / 2.0, zb + 1.6, zt - 1.6);
    let (cx, cz) = ((ix0 + ix1) / 2.0, (iz0 + iz1) / 2.0);
    let (rx, rz) = ((ix1 - ix0) / 2.0 - 1.2, (iz1 - iz0) / 2.0 - 1.1);
    let pts = hide_outline(cx, cz, rx, rz, rng, 72);
    // keep the stretched hide inside the opening with a clear gap for the lacing
    let pts =
        pts.iter().copied().map(|[x, z]| [x.max(ix0 + 1.3).min(ix1 - 1.3), z.max(iz0 + 1.2).min(iz1 - 1.2)]).collect::<Vec<_>>();
    let mut hide = xz_plate(&pts, y - ht / 2.0, y + ht / 2.0);
    // backbone line and a few stretch creases on the flesh side
    if !cfg.fdm {
        hide = diff(
            &hide,
            &[vec![bx(cx - 0.15, cx + 0.15, y - ht / 2.0 - 0.1, y - ht / 2.0 + 0.2, cz - rz * 0.8, cz + rz * 0.8)], {
                let mut list = Vec::new();
                for s in [-1.0, 1.0] {
                    for dz in [-2.5, 2.5] {
                        list.push(
                            rod(
                                v(cx + s * 1.5, y - ht / 2.0, cz + dz),
                                v(cx + s * rx * 0.55, y - ht / 2.0, cz + dz + s * 0.0 + 1.2 * sign(dz)),
                                0.17,
                                8,
                            )
                            .translate(0.0, 0.05, 0.0),
                        );
                    }
                }
                list
            }]
            .concat(),
        );
    }
    // lacing: cords from holes round the hide edge out to the nearest frame member
    let mut laces: Vec<Manifold> = Vec::new();
    for i in (3..pts.len()).step_by(5) {
        let [x, z] = pts[i];
        let (dl, dr, dbt, dtp) = (x - ix0, ix1 - x, z - iz0, iz1 - z);
        let m = dl.min(dr).min(dbt).min(dtp);
        let tgt: [f64; 2];
        let ins: [f64; 2];
        if m == dl {
            tgt = [ix0 - 0.6, z];
            ins = [x + 0.8, z];
        } else if m == dr {
            tgt = [ix1 + 0.6, z];
            ins = [x - 0.8, z];
        } else if m == dbt {
            tgt = [x, iz0 - 0.6];
            ins = [x, z + 0.8];
        } else {
            tgt = [x, iz1 + 0.6];
            ins = [x, z - 0.8];
        }
        laces.push(rod(v(ins[0], y, ins[1]), v(tgt[0], y, tgt[1]), rh, 10));
    }
    let mut fr = union(&[posts, rails, pegs, feet, vec![hide], laces].concat());
    if yaw != 0.0 {
        fr = fr.translate(-pivot[0], -pivot[1], 0.0).rotate(0.0, 0.0, yaw).translate(pivot[0], pivot[1], 0.0);
    }
    fr
}

/// Hide pegged out flat on the ground to dry: ragged outline, a backbone line, eight pegs and ties.
fn pegged_hide(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, rng: &mut Rng) -> Manifold {
    let pts = hide_outline(0.0, 0.0, 4.4, 5.6, rng, 72);
    let mut cs = section(&pts);
    if cs.area() < 0.0 {
        cs = section(&pts.iter().rev().cloned().collect::<Vec<_>>());
    }
    let th = cfg.fdm_min(0.7, 1.1);
    let mut parts = vec![Manifold::extrude(&cs, th + 0.2).translate(0.0, 0.0, z - 0.2)];
    if !cfg.fdm {
        parts[0] = &parts[0] - &bx(-0.15, 0.15, -4.4, 4.4, z + th - 0.2, z + th + 1.0);
    }
    let pr = cfg.r_haft(cfg.pick(0.5, 0.6));
    for i in (4..pts.len()).step_by(pts.len() / 8) {
        let [px, py] = pts[i];
        let d = px.hypot(py);
        let (ox, oy) = (px / d, py / d);
        let q = [px + ox * 1.4, py + oy * 1.4];
        parts.extend([
            rod(v(q[0], q[1], z - 0.6), v(q[0] + ox * 0.4, q[1] + oy * 0.4, z + 2.0), pr, 8),
            sphere(pr * 1.4, 8).scale(1.0, 1.0, 0.7).translate(q[0] + ox * 0.45, q[1] + oy * 0.45, z + 2.1),
        ]);
        // tie from the hide edge to the peg
        if !cfg.fdm {
            parts.push(rod(v(px - ox * 0.3, py - oy * 0.3, z + th * 0.6), v(q[0] + ox * 0.2, q[1] + oy * 0.2, z + 1.4), 0.35, 6));
        }
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}
