//! Kasha, Large, 50 mm base: the fire cart of Japanese folklore, a great cat-like demon wreathed in flame
//! that comes down in a storm at funerals to snatch the corpses of the wicked from their coffins. It crouches
//! on top of a wooden barrel coffin (hayaoke) whose lid it has knocked askew, claws hooked over the hoops, back
//! arched, fangs bared and its tail raised and burning, flames streaming off its back and legs. The funeral
//! procession's dropped lantern and a hand bell lie on the path.
use crate::Manifold;
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::flat_ellipse;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A broad, wavy sheet of fire from root: a chain of flattened ellipsoids, thin across `back` x `out`,
/// swelling above the root and tapering to a licking point.
fn sheet_flame(
    cfg: &Cfg,
    f: &mut Field,
    root: V3,
    out: V3,
    back: V3,
    length: f64,
    w0: f64,
    rng: &mut Rng,
    k: f64,
    wav: f64,
) -> V3 {
    let (a, b) = (out.unit(), back.unit());
    let side = (a.cross(b) + V3::splat(1e-06)).unit();
    let th = cfg.pick(0.34, 0.52);
    let ph = rng.uniform(0.0, 6.0);
    let pts = linspace(0.0, 1.0, 14)
        .map(|t| {
            root + a * length * t * (1.0 - 0.25 * t) + b * length * 0.6 * t * t + side * (ph + 6.0 * t).sin() * wav * length * t
        })
        .collect::<Vec<_>>();
    for i in 0..pts.len() - 1 {
        let t = i as f64 / (pts.len() as f64 - 2.0);
        let tg = (pts[i + 1] - pts[i]).unit();
        let wd = (side.cross(tg) + V3::splat(1e-06)).unit(); // width lies in the plane of out and back
        let nn = tg.cross(wd);
        let w = th.max(w0 * (1.0 - t).powf(0.5) * (0.8 + 0.2 * (PI * (t * 1.6).min(1.0)).sin()));
        let seg = (pts[i + 1] - pts[i]).len();
        f.add(Ellipsoid((pts[i] + pts[i + 1]) / 2.0, v(w, th, seg * 0.75 + th), M3([wd, nn, tg])), if i == 0 { k } else { 0.2 });
    }
    pts[pts.len() - 1]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4949;
    let (_, hh, r_top) = base_dims(50.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 37.0), cfg.vox(0.12));
    let nz = Noise3::new(0.8, seed);
    let fine = Noise3::new(0.3, seed + 1);
    let mut rng = Rng::new(seed);
    let gg = hh + 0.3;
    let streak = Noise3::new(0.5, seed + 2);
    let furf = |p: V3| {
        // fur streaked back along the body, with tabby stripes across it
        let stripes = 0.13 * ((p[1] * 1.15 + 0.9 * nz.at(v(p[0] * 0.5, p[1] * 0.5, p[2] * 0.5))).sin() * 2.0).clamp(-1.0, 1.0);
        0.1 * streak.at(v(p[0] * 1.6, p[1] * 0.3, p[2] * 1.6)) + 0.04 * fine.at(p) + stripes
    };
    // barrel coffin
    let tc = v(1.0, 2.5, gg);
    let th = 10.5;
    let cr = 7.8; // coffin radius at the foot (a seated-burial tub, broad enough for the cat to crouch on)
    let cyl = |c: V3, z0: f64, z1: f64, r0: f64, r1: f64| {
        let fn_ = move |p: V3| {
            let t = ((p[2] - z0) / (z1 - z0)).clamp(0.0, 1.0);
            (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - (r0 + (r1 - r0) * t)).max((z0 - p[2]).max(p[2] - z1))
        };
        let r = r0.max(r1) + 0.3;
        Func(fn_, v(c[0] - r, c[1] - r, z0 - 0.3), v(c[0] + r, c[1] + r, z1 + 0.3))
    };
    f.add(cyl(tc, tc[2] - 0.4, tc[2] + th, cr, cr + 0.4), 0.2);
    let ns = cfg.choose(34, 22);
    for j in 0..ns {
        // stave grooves
        let a = j as f64 * 2.0 * PI / ns as f64;
        let d = v(a.cos(), a.sin(), 0.0);
        f.sub(
            Cone(
                tc + d * (cr + 0.1) + v(0.0, 0.0, 0.5),
                tc + d * (cr + 0.5) + v(0.0, 0.0, th - 0.4),
                cfg.pick(0.3, 0.45),
                cfg.pick(0.3, 0.45),
            ),
            0.03,
        );
    }
    for z in [2.0, th - 2.0] {
        f.add(Ring(tc + v(0.0, 0.0, z), UP, cr + 0.15 + 0.04 * z, 0.5), 0.1); // bamboo hoops
        for j in 0..12 {
            // the hoops' plaited bumps
            let a = j as f64 * 2.0 * PI / 12.0;
            f.add(Sphere(tc + v(a.cos() * (cr + 0.6 + 0.04 * z), a.sin() * (cr + 0.6 + 0.04 * z), z), 0.36), 0.05);
        }
    }
    f.sub(cyl(tc, tc[2] + th - 0.9, tc[2] + th + 1.0, cr - cfg.pick(0.6, 0.9), cr - cfg.pick(0.6, 0.9)), 0.1); // open top
    let lid_c = tc + v(cr + 2.2, -3.5, 4.2);
    let lid_n = v(1.0, -0.35, 0.45).unit(); // leaning against the tub's side
    let lu = lid_n.cross(v(0.0, 1.0, 0.0)).unit();
    let lv = lid_n.cross(lu).unit();
    f.add(flat_ellipse(lid_c, lu, lv, lid_n, 5.2, 5.2, 0.5), 0.2); // lid knocked off, leaning on the tub
    f.add(Cuboid(lid_c + lid_n * 0.6, v(0.7, 3.5, 0.4), 0.15, M3([lu, lv, lid_n])), 0.1); // lid batten
    // inside: the shroud over the dead, draped in folds, and a withered hand reaching up to grip the rim
    for j in 0..7 {
        let a = j as f64 * 2.0 * PI / 7.0 + 0.3;
        // shroud folds
        f.add(
            Ellipsoid(tc + v(a.cos() * 3.5, a.sin() * 3.5, th - 0.85), v(3.2, 0.9, 0.45), rot(0.0, 0.0, a.to_degrees() + 90.0)),
            0.4,
        );
    }
    let hb = tc + v(-cr + 1.6, -2.6, th - 0.9);
    let wr = tc + v(-cr + 0.75, -3.2, th + 0.9);
    // bony forearm rising from the shroud
    f.add(Tube::new(&[hb, wr], &[cfg.r_feature(0.55), cfg.r_feature(0.45)], false), 0.15);
    for jx in 0..4 {
        // fingers hooked over the rim
        let c0 = wr + v(-0.15, -0.45 + 0.3 * jx as f64, 0.25);
        f.add(
            Tube::new(&spline(&[c0, c0 + v(-0.55, 0.0, 0.3), c0 + v(-1.0, 0.0, -0.35)], 2), &vec![cfg.r_feature(0.26); 5], false),
            0.05,
        );
    }
    // the cat crouched over the coffin
    let ch = tc + v(0.0, -2.6, th + 6.0); // chest
    let hp = tc + v(0.0, 3.0, th + 5.4); // haunches
    f.add(Displace(Ellipsoid(ch, v(4.2, 4.0, 4.4), M3::ID), furf, 0.25), 1.0);
    f.add(Displace(Ellipsoid(hp, v(4.4, 4.2, 3.6), M3::ID), furf, 0.25), 1.2);
    // arched back
    f.add(
        Displace(
            Tube::new(
                &spline(&[ch + v(0.0, 0.0, 1.4), (ch + hp) / 2.0 + v(0.0, 0.0, 3.8), hp + v(0.0, 0.0, 1.4)], 4),
                &[3.6, 3.6, 3.5, 3.4, 3.4, 3.4, 3.5, 3.6, 3.6],
                false,
            ),
            furf,
            0.25,
        ),
        1.2,
    );
    let mut paws = Vec::new();
    for sx in [-1.0, 1.0] {
        // forelegs over the front rim, claws hooked over the hoop
        let sh = ch + v(sx * 2.8, -0.6, -0.8);
        let el = sh + v(sx * 1.0, -2.2, -2.8);
        let pw = tc + v(sx * 2.8, -cr - 0.5, th - 1.3);
        f.add(Displace(Tube::new(&spline(&[sh, el, pw], 3), &[2.0, 1.8, 1.6, 1.4, 1.3, 1.25, 1.2], false), furf, 0.2), 0.6);
        f.add(Ellipsoid(pw + v(0.0, -0.3, 0.2), v(1.5, 1.3, 1.0), M3::ID), 0.3);
        for j in [-1.0, 0.0, 1.0, 2.0] {
            let c0 = pw + v(j * 0.6 - 0.3, -1.0, -0.2);
            // hooked claws
            f.add(
                Tube::new(
                    &spline(&[c0, c0 + v(0.0, -0.5, -0.6), c0 + v(0.0, 0.0, -1.3)], 2),
                    &[0.42, 0.38, 0.33, 0.3, cfg.r_feature(0.3)],
                    false,
                ),
                0.08,
            );
        }
        paws.push(pw);
        let hk = hp + v(sx * 3.4, 0.6, -1.0);
        let kn = hk + v(sx * 0.8, -2.6, -1.0);
        let hpw = tc + v(sx * 4.4, 2.5, th + 0.4);
        // hind leg
        f.add(Displace(Tube::new(&spline(&[hk, kn, hpw], 3), &[2.2, 2.0, 1.7, 1.5, 1.4, 1.3, 1.3], false), furf, 0.2), 0.6);
        f.add(Ellipsoid(hpw + v(0.0, -0.8, -0.2), v(1.4, 1.8, 0.8), M3::ID), 0.3); // hind paw on the rim
    }
    // head: broad, tufted ears, slit eyes, snarling muzzle with fangs
    let hc = ch + v(0.0, -4.2, 2.8);
    let rh = rot(-8.0, 0.0, 0.0);
    f.add(Displace(Ellipsoid(hc, v(3.3, 3.0, 2.8), rh), furf, 0.2), 0.8);
    f.add(Ellipsoid(hc + v(0.0, -2.6, -0.9), v(2.0, 1.6, 1.5), M3::ID), 0.6); // muzzle
    f.add(Ellipsoid(hc + v(0.0, -4.0, -0.4), v(0.65, 0.4, 0.45), M3::ID), 0.2); // nose
    for sx in [-1.0, 1.0] {
        let ear = vec![hc + v(sx * 1.8, 0.3, 2.0), hc + v(sx * 2.6, 0.6, 4.4)];
        f.add(Cone(ear[0], ear[1], 1.3, 0.3), 0.3); // ear
        f.add(Cone(ear[1], ear[1] + v(sx * 0.3, 0.2, 1.0), 0.35, cfg.r_feature(0.3)), 0.1); // tuft
        let e = hc + v(sx * 1.35, -2.4, 0.65);
        f.sub(Ellipsoid(e, v(0.85, 0.5, 0.6), rot(0.0, sx * 15.0, 0.0)), 0.1);
        f.add(Ellipsoid(e + v(0.0, 0.25, 0.0), v(0.75, 0.35, 0.55), rot(0.0, sx * 15.0, 0.0)), 0.03); // eye
        f.sub(Ellipsoid(e + v(0.0, -0.1, 0.0), v(0.13, 0.3, 0.45), M3::ID), 0.02); // slit pupil
        f.add(Ellipsoid(e + v(sx * 0.1, 0.0, 0.7), v(1.0, 0.45, 0.32), rot(0.0, -sx * 22.0, 0.0)), 0.15); // brow
        for j in 0..3 {
            // whiskers
            let w0 = hc + v(sx * 1.4, -3.4, -0.9 - 0.3 * j as f64);
            let wp = vec![
                w0,
                w0 + v(sx * 1.4, -0.4, 0.25 - 0.1 * j as f64),
                w0 + v(sx * 2.6, -0.5, 0.05 - 0.3 * j as f64),
                w0 + v(sx * 3.4, -0.3, -0.5 - 0.35 * j as f64),
            ];
            let qq = spline(&wp, 3);
            // curved, tapering whisker
            f.add(
                Tube::new(
                    &qq,
                    &(0..qq.len()).map(|i| cfg.r_feature(0.42 - 0.12 * i as f64 / (qq.len() as f64 - 1.0))).collect::<Vec<_>>(),
                    false,
                ),
                0.05,
            );
        }
        f.add(Cone(hc + v(sx * 0.7, -3.3, -1.5), hc + v(sx * 0.62, -3.6, -2.9), 0.38, cfg.r_feature(0.3)), 0.08); // fang
    }
    f.sub(Ellipsoid(hc + v(0.0, -3.0, -1.9), v(1.4, 1.0, 0.6), M3::ID), 0.1); // snarling mouth
    for j in 0..14 {
        // ruff of fur round the neck
        let a = j as f64 * 2.0 * PI / 14.0;
        let d = v(a.cos(), 0.0, a.sin());
        if d[2] < -0.4 {
            continue;
        }
        let p0 = hc + v(d[0] * 2.8, 1.2, d[2] * 2.4 - 0.6);
        f.add(Cone(p0, p0 + v(d[0] * 1.8, 1.8, d[2] * 1.2 - 0.3), 0.8, cfg.r_feature(0.32)), 0.3);
    }
    // raised burning tail
    let tl = spline(&[hp + v(0.0, 3.4, 1.0), hp + v(1.0, 6.5, 5.0), hp + v(-0.5, 6.0, 10.0), hp + v(-2.0, 3.4, 12.5)], 4);
    let n = tl.len();
    f.add(
        Displace(Tube::new(&tl, &(0..n).map(|i| 1.4 - 0.5 * i as f64 / (n as f64 - 1.0)).collect::<Vec<_>>(), false), furf, 0.2),
        0.6,
    );
    // flames: off the tail tip, the spine, the shoulders and the legs, streaming back (+Y) and up
    let back = v(0.1, 1.0, 0.6);
    let mut tops = Vec::new();
    // a plume of fire from the tail tip: one great teardrop flame with two smaller tongues licking off it
    for (out, ll, w) in [(v(0.0, 0.35, 1.0), 5.6, 2.3), (v(-0.75, 0.3, 1.0), 3.4, 1.3), (v(0.75, 0.45, 1.0), 3.0, 1.2)] {
        let tip = sheet_flame(cfg, &mut f, tl[tl.len() - 1] - out.unit() * 0.4, out, back * 0.6, ll, w, &mut rng, 0.7, 0.07);
        tops.push(tip[2]);
    }
    for t in linspace(0.0, 1.0, 9) {
        // broad, wavy sheets of fire along the spine, their roots overlapping
        let p = ch + (hp - ch) * t + v(rng.uniform(-0.5, 0.5), 0.0, 3.4 + 2.6 * (PI * t).sin());
        let tip = sheet_flame(
            cfg,
            &mut f,
            p,
            v(rng.uniform(-0.3, 0.3), 0.15, 1.0),
            back,
            rng.uniform(3.4, 5.0),
            2.6,
            &mut rng,
            0.6,
            0.07,
        );
        tops.push(tip[2]);
    }
    for sx in [-1.0, 1.0] {
        for p in [ch + v(sx * 3.6, 0.2, 1.0), hp + v(sx * 3.8, 0.5, 0.5)] {
            sheet_flame(cfg, &mut f, p, v(sx * 0.8, 0.2, 1.0), back, rng.uniform(2.6, 3.6), 1.5, &mut rng, 0.5, 0.07);
        }
        let pw = paws[if sx < 0.0 { 0 } else { 1 }];
        for dx in [-0.6, 0.6] {
            // flames streaming back off the forepaws
            sheet_flame(
                cfg,
                &mut f,
                pw + v(dx, 0.4, 0.8),
                v(sx * 0.3, 0.4, 1.0),
                back,
                rng.uniform(1.8, 2.4),
                0.9,
                &mut rng,
                0.3,
                0.07,
            );
        }
    }
    let head_top = tops.iter().copied().fold(f64::MIN, f64::max).min(gg + 35.0) - hh;
    // funeral lantern and hand bell on the path
    let lc = v(-10.5, -12.0, gg + 1.3); // low enough to rest in the ground
    let la = v(1.0, 0.4, 0.1).unit();
    let lp = M3([la, v(0.0, 0.0, 1.0).cross(la).unit(), la.cross(v(0.0, 0.0, 1.0).cross(la)).unit()]);
    f.add(Ellipsoid(lc, v(1.8, 1.5, 1.5), lp), 0.1);
    for s in [-1.3, -0.65, 0.0, 0.65, 1.3] {
        f.add(Ring(lc + la * s, la.unit(), 1.5 * (1.0 - (s / 1.8).powi(2)).max(0.05).sqrt(), cfg.pick(0.16, 0.45)), 0.04);
    }
    f.add(Cone(lc - la * 2.6, lc + la * 2.6 + v(3.5, 1.0, -0.9), 0.4, 0.4), 0.1); // carrying pole
    if !cfg.fdm {
        // torn, burnt side
        f.sub(
            Displace(
                Ellipsoid(lc + v(0.2, -1.2, 0.6), v(1.0, 0.7, 0.9), M3::ID),
                |p: V3| 0.2 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0)),
                0.22,
            ),
            0.08,
        );
    }
    // a funeral banner dropped on the road: its broken pole and the long cloth crumpled beside it
    let (bp0, bp1) = (v(-14.0, 4.0, gg + 0.35), v(-6.5, 13.0, gg + 0.35));
    f.add(Cone(bp0, bp1, cfg.r_feature(0.42), cfg.r_feature(0.4)), 0.08);
    let cl_t = cfg.pick(0.3, 0.5);
    for i in 0..9 {
        let t = i as f64 / 8.0;
        let q = bp0
            + (bp1 - bp0) * (0.1 + 0.75 * t)
            + v(2.0 + 0.6 * (i as f64 * 1.7).sin(), -0.8, 0.1 + 0.25 * (i as f64 * 2.1).sin().abs());
        let yaw = (bp1[1] - bp0[1]).atan2(bp1[0] - bp0[0]).to_degrees() + 10.0 * (i as f64).sin();
        f.add(Cuboid(q, v(0.75, 1.6, cl_t), 0.12, rot(8.0 * (i as f64 * 2.3).sin(), 6.0 * (i as f64 * 1.3).cos(), yaw)), 0.15);
    }
    let bc = v(10.5, -12.0, gg + 1.0);
    f.add(Cone(bc, bc + v(0.0, 0.0, 1.8), 1.3, 0.8), 0.2); // bell
    f.add(Ring(bc + v(0.0, 0.0, 0.1), UP, 1.25, 0.2), 0.05);
    f.add(Cone(bc + v(0.0, 0.0, 1.8), bc + v(0.0, 0.0, 3.4), cfg.pick(0.35, 0.55), cfg.pick(0.3, 0.5)), 0.1); // handle
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let mut all = f.to_solid()?.decompose();
    if all.len() > 1 {
        all.retain(|p| p.volume() > 1.0);
    }
    let base = textured_base(50.0, Style::Cobblestone, seed, cfg)?;
    let sc = v(-8.4, -11.0, hh + 0.35);
    let (rough, grain) = (cfg.pick(0.35, 0.12), Noise3::new(0.8, seed));
    let sops = vec![add(
        Displace(
            Ellipsoid(sc, v(3.0, 2.2, 0.45), rot(0.0, 0.0, 25.0)),
            move |p: V3| rough * grain.at(v(p[0] * 2.0, p[1] * 2.0, p[2])),
            0.4,
        ),
        0.3,
    )];
    let base = base.difference(&Field::from_ops(&sops, cfg.vox(0.1), 0.6).to_solid()?); // scorch where the lantern burned
    all.push(largest(base)); // without any cobble sliver the scorch cut loose
    figure(Manifold::batch_union(&all), &[("head_top", head_top)])
}
