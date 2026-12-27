//! Amanojaku, Small, 25 mm base: the contrary imp of Japanese folklore, a small oni that reads people's hidden
//! desires and goads them into doing the opposite, the eternal troublemaker; in Buddhist art it is the squirming little
//! demon trodden underfoot by the guardian kings (Bishamonten and the Shitenno). Here, on a temple plinth, the great
//! armoured foot of a guardian statue pins the amanojaku flat on its belly, and the imp squirms and grins up
//! defiantly, one clawed hand reaching for a dropped mallet, its tongue stuck out.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::{arange, on_base};
use crate::kits::undead::{even, spline};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// The angle between -PI and PI.
fn wrap(a: f64) -> f64 {
    modulo(a + PI, 2.0 * PI) - PI
}

/// Lotus-petal row on the plinth top: (distance to the petal outline in plan, tangential offset v, radial u).
fn petal_row(p: V3, [n, off, r0, l, ws]: [f64; 5]) -> [f64; 3] {
    let (x, y) = (p[0], p[1]);
    let r = (x.powi(2) + y.powi(2)).sqrt();
    let th = y.atan2(x);
    let step = 2.0 * PI / n;
    let tl = modulo(th - off + step / 2.0, step) - step / 2.0;
    let vs = r * tl;
    let u = (r - r0) / l;
    let uc = u.clamp(0.0, 1.0);
    let w = ws * (PI * uc).sin().powf(0.7) * (1.15 - 0.35 * uc);
    let d2 = (vs.abs() - w).max((-u * l).max((u - 1.0) * l));
    [d2, vs, u]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 9393;
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 15.8), cfg.vox(0.08));
    let gs = h + 0.2;

    // carved stone lotus plinth
    let ps = gs + 1.6;
    f.add(
        Func(
            |p: V3| {
                ((p[0].powi(2) + p[1].powi(2)).sqrt() - (10.5 - 0.6 * ((p[2] - gs) / 1.6).clamp(0.0, 1.0)))
                    .max((p[2] - ps).max(gs - 0.5 - p[2]))
            },
            v(-11.0, -11.0, gs - 0.6),
            v(11.0, 11.0, ps + 0.1),
        ),
        0.1,
    );
    // upturned lotus petals round the drum
    for j in 0..16 {
        let a = j as f64 * 2.0 * PI / 16.0;
        let p = v(10.1 * a.cos(), 10.1 * a.sin(), gs + 0.75);
        f.add(Ellipsoid(p, v(0.85, 0.45, 0.7), rot(0.0, 0.0, a.to_degrees() + 90.0)), 0.15);
        f.add(Cone(p + v(0.08 * a.cos(), 0.08 * a.sin(), 0.3), p + v(0.1 * a.cos(), 0.1 * a.sin(), 0.95), 0.38, rf(0.2)), 0.12);
    }
    // two staggered rings of low-relief lotus petals carved on the plinth top, each with an incised outline and midrib
    let (po, pi) = ([16.0, 0.0, 5.4, 4.1, 1.05], [16.0, PI / 16.0, 3.0, 3.5, 0.85]);
    let (ho, hi) = (0.2, 0.1);
    let petals = |p: V3| {
        let [do_, _, _] = petal_row(p, po);
        let [di, _, _] = petal_row(p, pi);
        // petals domed gently, no walls
        let top = ps + (ho * (-do_ / 0.6).clamp(0.0, 1.0)).max(hi * (-di / 0.5).clamp(0.0, 1.0));
        (p[2] - top).max(ps - 0.3 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - 9.6)
    };

    f.add(Func(&petals, v(-10.0, -10.0, ps - 0.3), v(10.0, 10.0, ps + ho + 0.02)), 0.06);
    let grooves = |p: V3| {
        let [do_, vo, uo] = petal_row(p, po);
        let [di, _, _] = petal_row(p, pi);
        // V-cut grooves: 45-degree walls, so no thin lips stand above the groove floor
        let zf = ps - 0.1;
        let outline_o = (do_.abs() - (p[2] - zf)) * 0.7071;
        // inner outlines hidden under the outer petals
        let outline_i = ((di.abs() - (p[2] - zf)) * 0.7071).max(-do_ - 0.1);
        let rib = ((vo.abs() - (p[2] - (ps + 0.03))) * 0.7071).max((0.12 - uo).max(uo - 0.82) * po[3]);
        outline_o.min(outline_i).min(rib)
    };

    f.sub(Func(&grooves, v(-10.0, -10.0, ps - 0.15), v(10.0, 10.0, ps + 0.32)), 0.03);

    // the guardian's great armoured boot and lamellar greave (back right), pressing down
    let fb = v(0.6, 0.3, ps + 1.6);
    // greave axis
    let cs = v(fb[0], fb[1] + 0.8, 0.0);
    // boot foot
    f.add(Ellipsoid(fb + v(0.0, -0.8, 1.0), v(2.2, 3.4, 1.3), M3::ID), 0.3);
    // toe cap
    f.add(Ellipsoid(fb + v(0.0, -3.0, 0.95), v(1.6, 1.3, 0.95), M3::ID), 0.3);
    // instep lames
    for i in 0..3 {
        let yy = -2.4 + 0.8 * i as f64;
        f.add(Ellipsoid(fb + v(0.0, yy, 1.55 + 0.25 * i as f64), v(1.9 - 0.05 * i as f64, 0.55, 0.75), M3::ID), 0.05);
    }
    let (zg0, zg1) = (fb[2] + 1.0, ps + 12.3);
    // leg
    f.add(
        Func(
            |p: V3| (((p[0] - cs[0]).powi(2) + (p[1] - cs[1]).powi(2)).sqrt() - 2.0).max((p[2] - zg1).max(zg0 - p[2])),
            v(cs[0] - 2.1, cs[1] - 2.1, zg0 - 0.1),
            v(cs[0] + 2.1, cs[1] + 2.1, zg1 + 0.1),
        ),
        0.3,
    );
    // the shin faces -Y
    let front = -PI / 2.0;
    let up = UP;
    // overlapping lamellar plates round the calf
    for (row, z) in arange(ps + 3.0, ps + 9.4, 0.85).enumerate() {
        for j in 0..14 {
            let a = (j as f64 + 0.5 * (row % 2) as f64) * 2.0 * PI / 14.0;
            if wrap(a - front).abs() < 52.0_f64.to_radians() {
                continue;
            }
            // under the shin guard
            let rd = v(a.cos(), a.sin(), 0.0);
            let t = v(-a.sin(), a.cos(), 0.0);
            let b = 12.0_f64.to_radians();
            let us = up * b.cos() - rd * b.sin();
            let ns = rd * b.cos() + up * b.sin();
            let c = v(cs[0], cs[1], z) + rd * 2.12;
            f.add(Cuboid(c, v(0.5, 0.22, 0.55), 0.1, M3([t, ns, us])), 0.03);
        }
    }
    // the shin guard: a curved plate with three raised splints, edge bands and a padded knee cop
    let (sz0, sz1) = (ps + 2.8, ps + 9.6);
    let shin = |p: V3| {
        let (dx, dy) = (p[0] - cs[0], p[1] - cs[1]);
        let rr = (dx.powi(2) + dy.powi(2)).sqrt();
        let da = wrap(dy.atan2(dx) - front);
        let (zc, hz) = ((sz0 + sz1) / 2.0, (sz1 - sz0) / 2.0);
        let mut plate = ((rr - 2.3).abs() - 0.35).max((da.abs() - 1.1) * rr).max((p[2] - zc).abs() - hz);
        for ai in [-0.55_f64, 0.0, 0.55] {
            let rib = (((rr - 2.45).powi(2) + ((da - ai).abs() * rr).powi(2)).sqrt() - 0.4).max((p[2] - zc).abs() - hz + 0.35);
            plate = plate.min(rib);
        }
        for zb in [sz0 + 0.2, sz1 - 0.2] {
            let band = (((rr - 2.45).powi(2) + (p[2] - zb).powi(2)).sqrt() - 0.38).max((da.abs() - 1.12) * rr).max(-1.0);
            plate = plate.min(band);
        }
        plate
    };

    f.add(Func(&shin, v(cs[0] - 3.0, cs[1] - 3.0, sz0 - 0.1), v(cs[0] + 3.0, cs[1] + 0.5, sz1 + 0.1)), 0.06);
    // rivets on the upper band
    for ai in [-0.75_f64, -0.3, 0.3, 0.75] {
        let rd = v((front + ai).cos(), (front + ai).sin(), 0.0);
        f.add(Sphere(v(cs[0], cs[1], sz1 - 0.2) + rd * 2.8, 0.2), 0.03);
    }
    // knee cop
    f.add(Ellipsoid(v(cs[0], cs[1] - 2.3, ps + 10.1), v(1.5, 0.75, 0.85), M3::ID), 0.15);
    // the lower hem of the guardian's robe, hanging in folds behind and beside the leg (open over the shin)
    let (rz0, rz1) = (ps + 5.6, ps + 10.8);
    let robe = |p: V3| {
        let (dx, dy) = (p[0] - cs[0], p[1] - cs[1]);
        let rr = (dx.powi(2) + dy.powi(2)).sqrt();
        let ang = dy.atan2(dx);
        let da = wrap(ang - front);
        let rc = 3.3 + 0.3 * (rz1 - p[2]) + 0.22 * (9.0 * ang + 0.7).sin() * ((rz1 - p[2]) / 2.0).clamp(0.3, 1.0);
        let hem = rz0 + 2.0 * (1.0 - da.abs() / PI) + 0.2 * (5.0 * ang).sin() + 0.12 * (9.0 * ang + 0.7).sin();
        let (qx, qz) = ((rr - rc).abs() - 0.2, hem + 0.3 - p[2]);
        let d = (qx.max(0.0).powi(2) + qz.max(0.0).powi(2)).sqrt() + qx.max(qz).min(0.0) - 0.3;
        d.max(p[2] - rz1).max((58.0_f64.to_radians() - da.abs()) * rr)
    };
    f.add(Func(&robe, v(cs[0] - 5.6, cs[1] - 5.6, rz0 - 0.4), v(cs[0] + 5.6, cs[1] + 5.6, rz1 + 0.1)), 0.1);
    // the tip of the guardian's sword, planted on the plinth from under the robe hem
    let sa = (-12.0_f64).to_radians();
    let sp = cs + v(sa.cos(), sa.sin(), 0.0) * 3.85;
    let st = v(-sa.sin(), sa.cos(), 0.0);
    let sn = v(sa.cos(), sa.sin(), 0.0);
    let (zt0, zt1) = (ps - 0.1, ps + 7.6);
    let blade = |p: V3| {
        let (dx, dy) = (p[0] - sp[0], p[1] - sp[1]);
        let tt = (dx * st[0] + dy * st[1]).abs();
        let nn = (dx * sn[0] + dy * sn[1]).abs();
        let g = ((p[2] - zt0) / 2.4).clamp(0.0, 1.0).powf(0.75);
        // half width, tapering to the point
        let hw = 0.12 + 0.6 * g;
        let (qx, qy) = (tt - (hw - 0.3), nn - 0.06);
        // rounded edges
        let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - 0.3;
        d.max((zt0 - p[2]).max(p[2] - zt1))
    };

    f.add(Func(&blade, v(sp[0] - 1.0, sp[1] - 1.0, zt0 - 0.05), v(sp[0] + 1.0, sp[1] + 1.0, zt1 + 0.05)), 0.04);
    // the armour skirt (kusazuri): six panels of four stepped, flaring lames laced with vertical cords
    let (kz1, lame, nl) = (ps + 12.0, 0.8, 4);
    let kz0 = kz1 - lame * nl as f64;
    let kusazuri = |p: V3| {
        let (dx, dy) = (p[0] - cs[0], p[1] - cs[1]);
        let rr = (dx.powi(2) + dy.powi(2)).sqrt();
        let ang = dy.atan2(dx);
        let ss = ((kz1 - p[2]) / lame).clamp(0.0, nl as f64 - 0.001);
        let ti = ss.floor();
        let rc = 2.95 + 0.45 * ti + 0.16 * (ss - ti);
        let (qx, qz) = ((rr - rc).abs() - 0.12, kz0 + 0.28 - p[2]);
        // rounded lower edge
        let d = (qx.max(0.0).powi(2) + qz.max(0.0).powi(2)).sqrt() + qx.max(qz).min(0.0) - 0.28;
        let d = d.max(p[2] - kz1);
        // angular distance to a panel join
        let gap = (modulo(ang + PI / 6.0, PI / 3.0) - PI / 6.0).abs();
        d.max(0.12 - gap * rr)
    };

    f.add(Func(&kusazuri, v(cs[0] - 5.0, cs[1] - 5.0, kz0 - 0.1), v(cs[0] + 5.0, cs[1] + 5.0, kz1 + 0.1)), 0.05);
    // lacing cords down each panel
    for p1 in 0..6 {
        for off in [-0.22, 0.22] {
            let a = PI / 6.0 + p1 as f64 * PI / 3.0 + off;
            let rd = v(a.cos(), a.sin(), 0.0);
            let mut pts = Vec::new();
            for i in 0..nl {
                for fr in [0.05, 0.95] {
                    let z = kz1 - lame * (i as f64 + fr);
                    pts.push(v(cs[0], cs[1], z) + rd * (2.95 + 0.45 * i as f64 + 0.16 * fr + 0.4));
                }
            }
            f.add(even(&pts, 0.13), 0.03);
        }
    }
    // waist: a corded band closing the top of the fragment
    f.add(
        Func(
            |p: V3| {
                (((p[0] - cs[0]).powi(2) + (p[1] - cs[1]).powi(2)).sqrt() - 3.15).max((p[2] - (ps + 12.6)).max(ps + 11.6 - p[2]))
            },
            v(cs[0] - 3.3, cs[1] - 3.3, ps + 11.5),
            v(cs[0] + 3.3, cs[1] + 3.3, ps + 12.7),
        ),
        0.15,
    );
    f.add(Ellipsoid(v(cs[0], cs[1], ps + 12.4), v(3.0, 3.0, 0.75), M3::ID), 0.25);
    for z in [ps + 11.85] {
        f.add(Ring(v(cs[0], cs[1], z), UP, 3.2, 0.15), 0.03);
    }
    // the other foot's toe
    f.add(Ellipsoid(v(-5.5, 4.5, ps + 0.8), v(1.6, 2.4, 1.0), M3::ID), 0.2);
    // its instep lame
    f.add(Ellipsoid(v(-5.5, 3.3, ps + 1.1), v(1.4, 0.55, 0.8), M3::ID), 0.08);

    // the amanojaku pinned flat on its belly under the boot (enlarged so its face reads from the table)
    let s = 1.35;
    let bc = v(0.5, -2.6, ps + 1.0 * s);
    let vs = |x: f64, y: f64, z: f64| v(x, y, z) * s;
    // squat body, pinned at the back
    f.add(Ellipsoid(bc, v(1.6 * s, 2.2 * s, 1.0 * s), rot(-8.0, 0.0, 0.0)), 0.3);
    // kicking legs, sticking up behind
    for sx in [-1.0, 1.0] {
        let hp = bc + vs(sx * 0.9, 1.5, 0.2);
        let kn = hp + vs(sx * 1.1, 0.9, 0.3);
        let ft = kn + vs(sx * 0.3, -0.3, 1.3 + 0.4 * sx);
        f.add(Tube::new(&[hp, kn, ft], &[0.6 * s, 0.45 * s, 0.4 * s], false), 0.15);
        f.add(Ellipsoid(ft + vs(0.0, -0.4, 0.1), v(0.4 * s, 0.7 * s, 0.3 * s), M3::ID), 0.08);
    }
    // arms splayed, the right clawing at the dropped mallet, the left pounding the floor
    let sh_r = bc + vs(-1.3, -1.2, 0.3);
    let hd_r = sh_r + vs(-2.5, -1.4, -0.6);
    f.add(Tube::new(&[sh_r, sh_r + vs(-1.3, -0.4, 0.3), hd_r], &[0.5 * s, 0.42 * s, 0.38 * s], false), 0.15);
    f.add(Sphere(hd_r, 0.42 * s), 0.08);
    for k in 0..3 {
        f.add(Cone(hd_r, hd_r + vs(-0.75, -0.25 + 0.3 * k as f64, -0.2), 0.24, rf(0.15)), 0.02);
    }
    let sh_l = bc + vs(1.3, -1.2, 0.3);
    let hd_l = sh_l + vs(1.8, -0.8, -0.6);
    f.add(Tube::new(&[sh_l, sh_l + vs(1.0, 0.2, 0.3), hd_l], &[0.5 * s, 0.42 * s, 0.38 * s], false), 0.15);
    f.add(Sphere(hd_l, 0.42 * s), 0.08);
    for k in 0..3 {
        f.add(Cone(hd_l, hd_l + vs(0.45 - 0.35 * k as f64, -0.7, -0.25), 0.24, rf(0.15)), 0.02);
    }
    let ftip = hd_r + vs(-0.75, 0.05, -0.2);
    let mp = v(ftip[0] - 0.9, ftip[1] + 1.1, ps + 0.45);
    // mallet handle
    f.add(even(&[v(ftip[0], ftip[1], ps + 0.45), mp + v(-0.3, 1.0, 0.0)], 0.32), 0.03);
    let hcn = mp + v(-0.3, 1.0, 0.15);
    // mallet head
    f.add(even(&[hcn + v(-1.0, -0.3, 0.0), hcn + v(1.0, 0.3, 0.0)], 0.65), 0.03);
    for e in [-1.0, 1.0] {
        // iron bands
        f.add(Ring(hcn + v(0.85, 0.255, 0.0) * e, v(1.0, 0.3, 0.0).unit(), 0.66, 0.1), 0.02);
    }
    // big head lifted, grinning defiantly with its tongue out
    let hc = bc + vs(0.0, -2.6, 1.3);
    let hr = 1.25 * s;
    f.add(Tube::new(&[bc + vs(0.0, -1.6, 0.4), hc + vs(0.0, 0.5, -0.5)], &[0.6 * s, 0.55 * s], false), 0.2);
    f.add(Sphere(hc, hr), 0.2);
    // heavy jaw
    f.add(Ellipsoid(hc + vs(0.0, -0.55, -0.6), v(0.95 * s, 0.75 * s, 0.55 * s), M3::ID), 0.25);
    for sx in [-1.0, 1.0] {
        // stubby horns
        f.add(Cone(hc + vs(sx * 0.6, 0.0, 0.95), hc + vs(sx * 1.0, 0.15, 1.65), 0.34 * s, rf(0.15)), 0.03);
        let e = hc + vs(sx * 0.45, -1.05, 0.3);
        // bulging eyes
        f.add(Sphere(e, 0.34 * s), 0.02);
        f.sub(Sphere(e + vs(sx * 0.03, -0.27, 0.0), 0.2), 0.02);
        // brows slanted up and out
        f.add(Cone(e + vs(-sx * 0.25, -0.12, 0.3), e + vs(sx * 0.35, 0.05, 0.5), rf(0.2), rf(0.17)), 0.08);
        // pointed ears
        f.add(Cone(hc + vs(sx * 1.05, -0.1, 0.2), hc + vs(sx * 1.7, 0.25, 0.55), 0.3, rf(0.15)), 0.06);
    }
    // nose
    f.add(Sphere(hc + vs(0.0, -1.3, -0.02), 0.3 * s), 0.06);
    let gr = linspace(-1.2, 1.2, 11)
        .map(|t: f64| hc + vs(0.9 * t.sin(), -1.12 * t.cos() - 0.22, -0.42 + 0.3 * t.sin().abs().powf(1.5)))
        .collect::<Vec<_>>();
    // wide, open grin, corners turned up
    f.sub(Tube::new(&gr, &[&[0.2][..], &[0.3; 9], &[0.2]].concat(), false), 0.03);
    // lower lip
    f.add(
        even(
            &linspace(-1.1, 1.1, 9)
                .map(|t: f64| hc + vs(0.85 * t.sin(), -1.12 * t.cos() - 0.26, -0.68 + 0.32 * t.sin().abs().powf(1.5)))
                .collect::<Vec<_>>(),
            0.22,
        ),
        0.05,
    );
    // fangs hanging from the upper lip
    for sx in [-1.0, 1.0] {
        let fp = hc + vs(sx * 0.42, -1.22, -0.25);
        f.add(Cone(fp, fp + vs(0.0, -0.08, -0.34), 0.2, 0.09), 0.02);
    }
    let tq = spline(&[hc + vs(0.0, -1.05, -0.58), hc + vs(0.0, -1.6, -0.95), hc + vs(0.12, -1.85, -1.45)], 2);
    // tongue stuck out
    f.add(Tube::new(&tq, &[0.3 * s, 0.34 * s, 0.36 * s, 0.34 * s, 0.3 * s], false), 0.04);
    // its centre groove
    f.sub(even(&[tq[1] + vs(0.0, -0.22, 0.27), tq[3] + vs(0.0, -0.36, 0.08)], 0.14), 0.03);
    // wild hair
    for j in 0..9 {
        let a = (-100.0 + 25.0 * j as f64).to_radians();
        let d = v(a.sin(), a.cos(), 0.0);
        let p = hc + d * 0.9 * s + vs(0.0, 0.2, 0.7);
        f.add(Cone(p, p + d * 0.9 * s + vs(0.0, 0.3, 0.4), 0.38 * s, rf(0.22)), 0.08);
    }
    let head_top = ps + 13.15 - h;
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}
