//! Zashiki-warashi, Small, 25 mm base: the parlour child of Japanese (Iwate) folklore, a house spirit that looks
//! like a five- or six-year-old child with a bobbed haircut and red face, in a little kimono, who plays pranks in the
//! inner tatami rooms of old houses; a house it lives in prospers, and a house it leaves falls to ruin. The child
//! stands on the tatami beside a folded screen, bouncing a temari ball, a toy spinning top and a kendama on the mat,
//! grinning mischievously, its little footprints left in the ash of the hearth.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, on_base};
use crate::kits::garb::Dress;
use crate::kits::undead::{even, spline, taper};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// Upright cylinder with flat ends.
fn cyl(c: V3, r: f64, z0: f64, z1: f64) -> impl Prim {
    Func(
        move |p: V3| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).max((p[2] - z1).max(z0 - p[2])),
        v(c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1),
        v(c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1),
    )
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3535;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 14.0), cfg.vox(0.065));
    let g = h + 0.2;

    // round tatami floor with mat seams and a sunken hearth
    f.add(cyl(v(0.0, 0.0, 0.0), r_top - 1.2, g - 0.7, g + 0.5), 0.1);
    for x in [-3.5, 3.5] {
        f.sub(Cuboid(v(x, 0.0, g + 0.5), v(0.25, 11.0, 0.2), 0.05, M3::ID), 0.03);
    }
    let ts = g + 0.5;
    let hc = v(5.5, 4.5, 0.0);
    // irori pit
    f.sub(Cuboid(v(hc[0], hc[1], ts), v(2.0, 2.0, 0.55), 0.1, M3::ID), 0.05);
    f.add(Cuboid(v(hc[0], hc[1], ts - 0.5), v(2.0, 2.0, fp(0.15, 0.3)), 0.05, M3::ID), 0.02);
    for (dx, dy) in [(0, 2.35), (0, -2.35)] {
        // wood frame
        f.add(Cuboid(v(hc[0] + dx as f64, hc[1] + dy, ts + 0.1), v(2.7, fp(0.35, 0.47), fp(0.3, 0.46)), 0.08, M3::ID), 0.03);
    }
    for (dx, dy) in [(2.35, 0), (-2.35, 0)] {
        f.add(Cuboid(v(hc[0] + dx, hc[1] + dy as f64, ts + 0.1), v(fp(0.35, 0.47), 2.7, fp(0.3, 0.46)), 0.08, M3::ID), 0.03);
    }
    // little footprints in the ash
    if !cfg.fdm {
        for (dx, dy) in [(-0.6, -0.8), (0.4, -0.2), (-0.2, 0.7)] {
            f.sub(
                Ellipsoid(v(hc[0] + dx, hc[1] + dy, ts - 0.35), v(0.3, 0.45, 0.2), M3::ID),
                0.02,
            );
        }
    }
    // embers / kettle stand
    f.add(Cone(v(hc[0], hc[1], ts - 0.35), v(hc[0], hc[1] + 0.4, ts + 0.6), 0.5, 0.42), 0.1);

    // folded byobu screen behind: framed panels, hinges, a raised landscape of mountains, clouds and a pine
    let pth = fp(0.34, 0.56);
    let mut panels = Vec::new();
    for j in 0..4 {
        let a = (if j % 2 == 0 { 25.0_f64 } else { -25.0 }).to_radians();
        let x0 = -6.8 + 2.3 * j as f64;
        let c = v(x0, 6.4 + (if j % 2 != 0 { 0.45 } else { 0.0 }), ts + 3.4);
        let rp = rot(0.0, 0.0, a.to_degrees());
        f.add(Cuboid(c, v(1.15, pth, 3.4), 0.05, rp), 0.03);
        let fr = c + rp * v(0.0, -pth, 0.15);
        if !cfg.fdm {
            // recessed panel inside a raised frame
            f.sub(Cuboid(fr, v(0.9, 0.06, 2.95), 0.03, rp), 0.02);
        }
        panels.push((c, rp));
        let pk = [(-0.2, -0.9, 1.0), (0.4, -0.3, 1.4), (-0.4, -1.2, 0.8), (0.3, -0.6, 1.2)][j];
        // mountain
        f.add(Ellipsoid(fr + rp * v(pk.0, 0.02, pk.1), v(0.85, 0.14, pk.2), rp), 0.15);
        // foothill
        f.add(Ellipsoid(fr + rp * v(-pk.0 * 0.8, 0.02, -1.9), v(0.8, 0.12, 0.5), rp), 0.15);
        // cloud band
        f.add(
            Ellipsoid(fr + rp * v(0.1 - 0.3 * (j % 2) as f64, 0.02, 1.6 - 0.2 * j as f64), v(0.75, 0.12, fp(0.22, 0.3)), rp),
            0.1,
        );
    }
    let (pc, rps) = panels[3];
    let pb = pc + rps * v(-0.3, -pth, -2.6);
    // pine trunk in relief
    f.add(Tube::new(&[pb, pb + rps * v(0.2, 0.0, 1.8)], &[fp(0.17, 0.3), fp(0.14, 0.28)], false), 0.05);
    for (zz, w) in [(0.9, 0.6), (1.4, 0.45), (1.8, 0.3)] {
        // pine boughs
        f.add(Ellipsoid(pb + rps * v(0.2, 0.02, zz), v(w, 0.12, 0.2), rps), 0.08);
    }
    // hinges between the panels
    for j in 0..3 {
        let q = (panels[j].0 + panels[j + 1].0) / 2.0;
        for zz in [-2.2, 2.2] {
            f.add(Cuboid(q + v(0.0, -0.1, zz), v(0.35, fp(0.3, 0.46), 0.25), 0.05, M3::ID), 0.03);
        }
    }

    // the child
    let cc = v(-0.8, -0.5, 0.0);
    // bare legs and little geta
    for sx in [-1.0, 1.0] {
        let ft = v(cc[0] + sx * 0.6, cc[1] - 0.1, ts);
        // geta
        f.add(Cuboid(ft + v(0.0, -0.1, 0.25), v(0.45, 0.85, fp(0.25, 0.46)), 0.1, M3::ID), 0.03);
        f.add(Tube::new(&[ft + v(0.0, 0.0, 0.5), ft + v(0.0, 0.1, 2.8)], &[fp(0.42, 0.48), fp(0.48, 0.52)], false), 0.15);
    }
    // short kimono
    f.add(
        Dress {
            c: v(cc[0], cc[1], ts),
            rx: 1.35,
            ry: 1.15,
            z_top: ts + 5.2,
            z_bot: ts + 2.2,
            flare: 0.2,
            folds: (0.18, 9.0),
            hem_amp: 0.1,
            bead: fp(0.25, 0.45),
            back_bulge: 0.0,
        },
        0.2,
    );
    // chest
    f.add(Ellipsoid(v(cc[0], cc[1], ts + 5.4), v(1.3, 1.05, 1.3), M3::ID), 0.5);
    // obi
    f.add(Ring(v(cc[0], cc[1], ts + 4.6), UP, 1.2, fp(0.38, 0.48)), 0.2);
    // big obi bow at the back
    for sx in [-1.0, 1.0] {
        f.add(
            Ellipsoid(v(cc[0] + sx * 0.8, cc[1] + 1.4, ts + 4.8), v(0.85, fp(0.35, 0.47), 0.55), rot(0.0, sx * 15.0, 0.0)),
            0.1,
        );
    }
    f.add(Sphere(v(cc[0], cc[1] + 1.3, ts + 4.75), 0.4), 0.05);
    // crossed collar
    for sx in [-1.0, 1.0] {
        f.add(
            even(&[v(cc[0] + sx * 0.6, cc[1] - 0.6, ts + 6.4), v(cc[0] - sx * 0.2, cc[1] - 1.05, ts + 5.2)], fp(0.22, 0.47)),
            0.08,
        );
    }
    // kasuri pattern: small woven splashes dotted over the kimono
    for (zi, zz) in arange(ts + 2.7, ts + 5.0, 0.55).enumerate() {
        let dep = ts + 5.2 - zz;
        for ai in 0..10 {
            let th = (ai as f64 + 0.5 * (zi % 2) as f64) * 2.0 * PI / 10.0;
            let r0 = 1.0 / ((th.sin() / 1.35).powi(2) + (th.cos() / 1.15).powi(2)).sqrt() + 0.2 * dep;
            let q = v(cc[0] + r0 * th.sin(), cc[1] - r0 * th.cos(), zz);
            if cfg.fdm {
                // raised kasuri splash
                f.add(Ellipsoid(q, v(0.3, 0.2, 0.15), rot(0.0, 0.0, -th.to_degrees())), 0.08);
            } else {
                f.sub(Ellipsoid(q, v(0.2, 0.1, 0.07), rot(0.0, 0.0, -th.to_degrees())), 0.02);
            }
        }
    }
    // tasuki cord crossing the back to tie up the sleeves
    for sx in [-1.0, 1.0] {
        f.add(
            even(
                &spline(
                    &[
                        v(cc[0] + sx * 1.05, cc[1] - 0.4, ts + 6.25),
                        v(cc[0] + sx * 0.7, cc[1] + 1.0, ts + 5.85),
                        v(cc[0] - sx * 0.7, cc[1] + 1.05, ts + 4.95),
                        v(cc[0] - sx * 1.25, cc[1] + 0.2, ts + 4.75),
                    ],
                    2,
                ),
                fp(0.17, 0.47),
            ),
            0.08,
        );
    }
    // arms in wide sleeves: right hand raised over the ball, left holds a pinwheel
    let mut hands = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = v(cc[0] + sx * 1.2, cc[1], ts + 6.1);
        let (el, hd) = if sx < 0.0 {
            let el = sh + v(-0.8, -0.8, -0.9);
            let hd = el + v(-0.2, -1.1, 0.1);
            (el, hd)
        } else {
            let el = sh + v(0.9, -0.4, -1.0);
            let hd = el + v(0.3, -0.9, 0.7);
            (el, hd)
        };
        f.add(even(&[sh, el], 0.55), 0.2);
        // sleeve, tied up short by the tasuki
        f.add(Ellipsoid(el + v(0.0, 0.2, -0.45), v(0.55, 0.6, 0.65), M3::ID), 0.25);
        f.add(Tube::new(&[el, hd], &[fp(0.3, 0.52), fp(0.28, 0.5)], false), 0.1);
        hands.push(hd);
    }
    // right hand: palm up, the temari ball just caught on the bounce, fingers curling round it
    let hr = hands[0];
    // palm
    f.add(Ellipsoid(hr, v(0.38, 0.42, 0.24), M3::ID), 0.1);
    let bl = hr + v(0.0, -0.15, 0.95);
    f.add(Sphere(bl, 0.8), 0.05);
    // stitched bands
    for ns in [UP, v(1.0, 0.0, 0.3), v(-1.0, 0.0, 0.3)] {
        f.add(Ring(bl, ns.unit(), 0.8, fp(0.14, 0.2)), 0.02);
    }
    if !cfg.fdm {
        for k in 0..3 {
            let a = (-50.0 + 50.0 * k as f64).to_radians();
            let d = v(a.sin(), -a.cos(), 0.0);
            // fingers
            f.add(
                even(&spline(&[hr + d * 0.3, hr + d * 0.6 + v(0.0, 0.0, 0.3), bl + d * 0.75 + v(0.0, 0.0, -0.2)], 2), 0.27),
                0.05,
            );
        }
        // thumb
        f.add(Tube::new(&[hr + v(0.3, 0.1, 0.05), bl + v(0.75, 0.15, -0.25)], &[0.28, 0.27], false), 0.05);
    } else {
        // cupped hand
        f.add(Ellipsoid(hr + v(0.0, -0.05, 0.2), v(0.55, 0.55, 0.35), M3::ID), 0.15);
    }
    // left hand round the pinwheel stick
    let pw = hands[1];
    let top = pw + v(0.1, -0.2, 2.4);
    let sds = (top - pw).unit();
    f.add(even(&[pw + v(0.0, 0.0, -0.3), top], fp(0.27, 0.5)), 0.05);
    // back of the hand
    f.add(Ellipsoid(pw + v(0.15, 0.1, 0.0), v(0.32, 0.3, 0.38), M3::ID), 0.08);
    if cfg.fdm {
        f.add(Sphere(pw, 0.5), 0.1);
    } else {
        for k in 0..3 {
            // fingers round the stick
            f.add(Ring(pw + sds * (0.3 * (k as f64 - 1.0)), sds.unit(), 0.32, 0.27), 0.04);
        }
    }
    // vanes: paper folded and curled forward into loops
    for j in 0..4 {
        let a = j as f64 * PI / 2.0 + 0.3;
        let d = v(a.cos(), 0.0, a.sin());
        let sd = v(-a.sin(), 0.0, a.cos());
        let w = v(0.0, -1.0, 0.0);
        let vs = spline(
            &[
                top + d * 0.15,
                top + d * 0.8 - sd * 0.1,
                top + d * 1.3 + sd * 0.25 + w * 0.35,
                top + d * 1.05 + sd * 0.6 + w * 0.8,
                top + d * 0.55 + sd * 0.45 + w * 0.75,
            ],
            3,
        );
        // the ends had a radius of 0.28 in Python, less than the smallest feature of a resin print
        f.add(taper(&vs, fp(0.34, 0.52), fp(0.3, 0.5)), 0.08);
    }
    // pin
    f.add(Sphere(top + v(0.0, -0.3, 0.0), 0.36), 0.03);

    // head: round face, bobbed okappa hair with a straight fringe
    let hd_c = v(cc[0], cc[1] - 0.15, ts + 8.1);
    f.add(even(&[v(cc[0], cc[1], ts + 6.3), hd_c + v(0.0, 0.0, -1.0)], 0.5), 0.2);
    f.add(Ellipsoid(hd_c, v(1.45, 1.35, 1.5), M3::ID), 0.2);
    // bob: cut level at the jaw, fringe straight across
    let bob = move |p: V3| {
        let q = p - hd_c;
        let e = (q[0] / 1.75).powi(2) + ((q[1] - 0.25) / 1.7).powi(2) + ((q[2] - 0.2) / 1.8).powi(2);
        (e.sqrt() - 1.0).max((-0.75 - q[2]).max(-q[1] - 0.6))
    };
    f.add(Func(bob, hd_c - V3::splat(2.2), hd_c + V3::splat(2.2)), 0.1);
    // face window below the fringe
    f.sub(Cuboid(hd_c + v(0.0, -1.6, -0.15), v(1.1, 0.45, 0.6), 0.1, M3::ID), 0.08);
    let hcen = hd_c + v(0.0, 0.25, 0.2);
    let hrs = v(1.75, 1.7, 1.8);
    let gr = fp(0.07, 0.12);
    // strand grooves running down from the crown to the cut
    for ai in 0..26 {
        let ph = -PI + (ai as f64 + 0.5) * 2.0 * PI / 26.0;
        if ph.abs() < 0.62 {
            // the fringe has its own
            continue;
        }
        let mut ps = Vec::new();
        for t in linspace(0.3, 2.1, 8) {
            let dr = v(t.sin() * ph.sin(), -t.sin() * ph.cos(), t.cos());
            ps.push(hcen + dr.zip(hrs, |a, b| a * b) * 1.02);
        }
        f.sub(even(&ps, gr), 0.03);
    }
    // fringe strands
    for x in linspace(-0.95, 0.95, 8) {
        f.sub(even(&[hd_c + v(x, -1.62, 1.2), hd_c + v(x, -1.38, 0.5)], gr), 0.03);
    }
    let pp = linspace(0.5, 1.9, 8)
        .map(|s: f64| hcen + v(0.4, -s.cos(), s.sin()).unit().zip(hrs, |a, b| a * b) * 1.0)
        .collect::<Vec<_>>();
    // side part
    f.sub(even(&pp, fp(0.1, 0.14)), 0.03);
    // turned-under ends at the jaw-level cut
    f.add(Ring(v(hd_c[0], hd_c[1] + 0.25, hd_c[2] - 0.72), UP, 1.48, fp(0.16, 0.46)), 0.1);
    // keep the face clear of the cut roll
    f.sub(Cuboid(hd_c + v(0.0, -1.7, -0.6), v(1.0, 0.6, 0.9), 0.1, M3::ID), 0.05);
    for sx in [-1.0, 1.0] {
        let e = hd_c + v(sx * 0.5, -1.3, -0.1);
        // big eyes
        f.add(Sphere(e, 0.28), 0.03);
        f.sub(Sphere(e + v(0.0, -0.22, 0.0), fp(0.15, 0.18)), 0.02);
        // round cheeks
        f.add(Sphere(hd_c + v(sx * 0.75, -1.05, -0.65), 0.3), 0.1);
    }
    // grin
    f.sub(Ellipsoid(hd_c + v(0.0, -1.35, -0.75), v(0.45, 0.25, 0.18), M3::ID), 0.04);
    let head_top = hd_c[2] + 2.0 - h;

    // toys on the mat: spinning top and kendama
    let tp = v(3.0, -4.5, ts);
    f.add(Cone(tp + v(0.0, 0.0, 0.1), tp + UP, 0.3, 0.9), 0.05);
    f.add(even(&[tp + UP, tp + v(0.0, 0.0, 1.7)], fp(0.3, 0.46)), 0.03);
    let kd = v(-5.0, -4.0, ts + 0.4);
    // ken
    f.add(even(&[kd + v(-1.4, 0.0, 0.0), kd + v(1.0, 0.0, 0.0)], fp(0.35, 0.5)), 0.03);
    // cross piece
    f.add(even(&[kd + v(-0.4, -0.7, 0.0), kd + v(-0.4, 0.7, 0.0)], fp(0.4, 0.5)), 0.03);
    // tama
    f.add(Sphere(kd + v(2.2, -1.0, 0.25), 0.65), 0.03);
    // string
    f.add(even(&spline(&[kd + v(1.0, 0.0, 0.0), kd + v(1.6, -0.7, -0.2), kd + v(2.0, -1.0, 0.0)], 2), fp(0.3, 0.5)), 0.03);
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}
