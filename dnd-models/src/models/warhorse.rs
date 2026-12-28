//! Warhorse, Large, 50 mm base: a saddled warhorse standing square on four legs, head carried high and alert, its
//! mane falling down both sides of the crest and its tail hanging to the hocks. Saddle with pommel and cantle, a girth,
//! stirrup leathers with D-ring stirrups, and a bridle with browband, noseband, bit and cheek straps. Base: packed earth
//! with a few tufts of grass.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::biped;
use crate::kits::fiend::cubic;
use crate::kits::fur;
use crate::kits::horse::whole_horse;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, ops_bounds};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const S_: f64 = 1.05;
const Y0: f64 = 1.4;

/// The surface from o along d, `off` above it, with the direction.
fn on_surface(f: &Field, o: V3, d: V3, off: f64, reach: f64) -> Option<(V3, V3)> {
    let d = d.unit();
    fur::first_hit(f, o, d, reach).map(|p| (p + d * off, d))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1087;
    let diam = 50.0;
    let (_, hhh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let (s, y0) = (S_, Y0);
    // standing: no foreleg lifted, head carried up and forward
    let (ops, tail_root, neck) = whole_horse(cfg, hhh, 0.0, 35.0, 1.0, s, y0);
    let (lo, hi) = ops_bounds(&ops);
    let mut f = Field::new(lo - V3::splat(4.0), hi + v(4.0, 10.0, 4.0), cfg.vox(0.12));
    f.apply_ops(&ops);

    // head frame, as the muzzle is set by the kit
    let a = 35.0_f64.to_radians();
    let poll = neck.poll;
    let muzzle = poll + v(0.0, -a.cos(), -a.sin()) * 8.8 * s;
    let fwd = (muzzle - poll).unit();
    let sd = v(1.0, 0.0, 0.0);
    let up = fwd.cross(sd).unit();
    let ll = (muzzle - poll).len();
    let pp = |t: f64, x: f64, z: f64| poll + fwd * ll * t + sd * x * s + up * z * s;

    // saddle on the back: seat, raised pommel and cantle, girth and side flaps
    let (sy, hz) = (y0 - 0.8 * s, hhh + 15.5 * s);
    let around = |f: &Field, y: f64, a: f64, off: f64| on_surface(f, v(0.0, y, hz), v(a.sin(), 0.0, a.cos()), off, 12.0);
    // girth round the barrel
    let gy = y0 - 1.6 * s;
    let girth = linspace(0.0, 2.0 * PI, 44 + 1).take(44).filter_map(|a| around(&f, gy, a, 0.0)).collect::<Vec<_>>();
    biped::strap(cfg, &mut f, &girth, 1.3, 0.55, 0.08, true, 0, 0.28);
    let seat_z = fur::first_hit(&f, v(0.0, sy, hz), UP, 12.0).ok_or("no back")?[2];
    f.add(Ellipsoid(v(0.0, sy, seat_z + 0.15), v(2.5, 3.2, 0.95), M3::ID), 0.4);
    let pom = v(0.0, sy - 2.8, seat_z + 1.25);
    f.add(Ellipsoid(pom, v(1.35, 0.7, 1.35), rot(12.0, 0.0, 0.0)), 0.4);
    f.add(Sphere(pom + v(0.0, -0.15, 1.2), 0.65), 0.25); // pommel knob
    f.add(Ellipsoid(v(0.0, sy + 2.9, seat_z + 1.15), v(2.2, 0.75, 1.5), rot(-18.0, 0.0, 0.0)), 0.4); // cantle
    for sx in [-1.0, 1.0] {
        let flap = linspace(8.0, 78.0, 9).filter_map(|a| around(&f, sy, sx * a.to_radians(), 0.1)).collect::<Vec<_>>();
        biped::strap(cfg, &mut f, &flap, 3.0, 0.55, 0.08, false, 0, 0.28);
    }

    // stirrup leathers and D-ring stirrups
    for sx in [-1.0, 1.0] {
        let lea = linspace(40.0, 112.0, 10).filter_map(|a| around(&f, sy + 0.5, sx * a.to_radians(), 0.35));
        let mut lea = lea.collect::<Vec<_>>();
        let last = lea.last().ok_or("no stirrup leather")?.0;
        let end = last + v(sx * 0.15, 0.0, -2.2);
        lea.push((end, v(sx, 0.0, 0.0)));
        biped::strap(cfg, &mut f, &lea, 1.0, 0.55, 0.08, false, 0, 0.28);
        let c = end + v(sx * 0.2, 0.0, -1.0);
        f.add(Ring(c, v(1.0, 0.0, 0.0).unit(), 1.05, cfg.pick(0.38, 0.52)), 0.06);
        f.add(Cuboid(c + v(0.0, 0.0, -1.05), v(cfg.pick(0.45, 0.55), 1.0, 0.3), 0.15, M3::ID), 0.08); // tread
    }

    // bridle: browband, noseband, cheek straps, the bit and its rings
    let round_head = |f: &Field, c: V3, a: f64| on_surface(f, c, sd * a.sin() + up * a.cos(), 0.05, 5.0);
    for (t, a0, a1, width, thick) in [(0.72, 0.0, 360.0, 0.85, 0.55), (0.2, -80.0, 80.0, 0.8, 0.5)] {
        let c = pp(t, 0.0, 0.0);
        let band = linspace(a0, a1, 24).filter_map(|a| round_head(&f, c, f64::to_radians(a))).collect::<Vec<_>>();
        biped::strap(cfg, &mut f, &band, width, thick, 0.08, false, 0, 0.28);
    }
    for sx in [-1.0, 1.0] {
        let mut cheek = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            // headstall: from behind the ears down the cheek to the bit
            let tt = 0.04 + 0.82 * t;
            let a = (sx * (18.0 + 92.0 * (t * 1.6).min(1.0))).to_radians();
            if let Some(p) = round_head(&f, pp(tt, 0.0, -0.35 * t), a) {
                cheek.push(p);
            }
        }
        biped::strap(cfg, &mut f, &cheek, 0.8, 0.5, 0.08, false, 0, 0.28);
        let c = pp(0.04, 0.0, 0.0);
        let crown = linspace(0.0, sx * 20.0, 4).filter_map(|a| round_head(&f, c, a.to_radians())).collect::<Vec<_>>();
        biped::strap(cfg, &mut f, &crown, 0.8, 0.5, 0.08, false, 0, 0.28);
        let bp = cheek.last().ok_or("no cheek strap")?.0 + sd * sx * 0.15;
        f.add(Ring(bp, sd.unit(), 0.6, cfg.pick(0.3, 0.5)), 0.05); // bit ring
    }

    // mane: locks falling down both sides of the crest, tapering
    let crest = neck.crest;
    for (i, c) in crest[1..].iter().copied().enumerate() {
        let t = i as f64 / (crest.len() as f64 - 2.0);
        for sx in [-1.0, 1.0] {
            let a = c + v(sx * 0.4, 0.1, 0.1);
            let ctrl = [
                a,
                a + v(sx * 1.2, 0.8, -0.6),
                a + v(sx * 1.8, 1.0, -1.8 - t),
                a + v(sx * 2.0 + rng.uniform(-0.3, 0.3), 1.0 + rng.uniform(-0.3, 0.4), -3.0 - t + rng.uniform(-0.3, 0.3)),
            ];
            let lp = linspace(0.0, 1.0, 8).map(|u| cubic(&ctrl, u)).collect::<Vec<_>>();
            for j in 0..7 {
                let r0 = 0.6 - 0.05 * j as f64;
                f.add(Cone(lp[j], lp[j + 1], r0.max(cfg.r_feature(0.3)), (r0 - 0.05).max(cfg.r_feature(0.28))), 0.2);
            }
        }
    }
    let fl = poll + up * 1.1 * s;
    f.add(Cone(fl, fl + fwd * 1.8 + up * 0.1 + sd * 0.4, 0.65, cfg.r_feature(0.34)), 0.2); // forelock

    // tail hanging from the dock to the hocks, with a little flare at the end
    for a in [-0.6, 0.0, 0.6] {
        let tr = tail_root;
        let ctrl = [tr, tr + v(a * 0.3, 1.8, -1.6), tr + v(a * 0.5, 3.2, -4.6), tr + v(a * 0.6, 3.4, -8.0)];
        let lp = linspace(0.0, 1.0, 13).map(|u| cubic(&ctrl, u)).collect::<Vec<_>>();
        for i in 0..12 {
            let r0 = 0.8 - 0.05 * i as f64;
            f.add(Cone(lp[i], lp[i + 1], r0.max(cfg.r_feature(0.3)), (r0 - 0.05).max(cfg.r_feature(0.28))), 0.4);
        }
    }
    f.floor(hhh - 0.6);
    f.within(r_top - 0.3);
    let m_fig = largest(f.to_solid()?);
    let head_top = m_fig.bounding_box().map_or(0.0, |b| b.max()[2]) - hhh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_fig), &[("head_top", head_top)])
}
