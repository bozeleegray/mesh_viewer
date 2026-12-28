//! Shokera, Medium, 25 mm base: the skylight peeper of Japanese folklore, a lanky, clawed creature that
//! creeps over the roofs of houses at night during Koshin-machi, the vigil kept against the three worms that
//! report a person's sins to heaven, and peers down through the skylight at anyone who has fallen asleep. A
//! fragment of a house roof stands on the base: a tiled slope rising to a ridge, with a latticed skylight
//! (tenmado) set into it. Shokera crouches on the ridge, gripping the skylight frame with long claws, its
//! grinning, wide-eyed face hanging down over the opening to peer inside.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, on_base};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 6060;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 21.0), cfg.vox(0.08));
    let nz = Noise3::new(0.6, SEED);
    let g = h + 0.2;
    // half width of the roof fragment
    let w = 8.5;

    // wall block under the roof, timber sill
    // smooth plaster
    f.add(Displace(Cuboid(v(0.0, 4.6, g + 3.5), v(w - 0.6, 3.8, 3.6), 0.3, M3::ID), |p: V3| 0.03 * nz.at(p), 0.04), 0.2);
    // timber posts framing the front wall
    for px in [-w + fp(0.75, 1.15), -2.3, w - fp(0.75, 1.15)] {
        f.add(
            Displace(
                Cuboid(v(px, 0.75, g + 3.6), v(0.5, fp(0.3, 0.45), 3.6), 0.08, M3::ID),
                |p: V3| 0.04 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.4)),
                0.05,
            ),
            0.05,
        );
    }
    // rail over the skirt
    f.add(Cuboid(v(0.0, 0.75, g + 2.15), v(w - 0.6, 0.28, 0.3), 0.06, M3::ID), 0.05);
    // tiled skirt along the foot of the wall: three overlapping courses
    for row in 0..3 {
        let z = g + 0.45 + row as f64 * 0.6;
        for tx in arange(-w + 1.4, w - 1.0, 1.25) {
            if (tx + 2.3).abs() < 0.75 {
                continue;
            }
            f.add(
                Cuboid(
                    v(tx + 0.3 * (row % 2) as f64, 0.78 - 0.06 * row as f64, z),
                    v(0.58, 0.32, 0.34),
                    0.08,
                    rot(-12.0, 0.0, 0.0),
                ),
                0.06,
            );
        }
    }
    // a latticed window in the left bay
    let wc = v(-5.3, 0.8, g + 4.6);
    f.sub(Cuboid(wc, v(1.5, 0.55, 1.15), 0.05, M3::ID), 0.04);
    // sill
    f.add(
        if false {
            Cuboid(wc + v(0.0, 0.05, 0.0), v(1.95, 0.3, 1.4), 0.05, M3::ID)
        } else {
            Cuboid(wc + v(0.0, -0.05, -1.3), v(1.75, 0.35, fp(0.3, 0.45)), 0.05, M3::ID)
        },
        0.04,
    );
    for bxw in linspace(-1.0, 1.0, 3) {
        // window bars
        f.add(Cuboid(wc + v(bxw, 0.15, 0.0), v(fp(0.26, 0.45), fp(0.26, 0.45), 1.15), 0.05, M3::ID), 0.03);
    }
    // sill beam
    f.add(Cuboid(v(0.0, 4.6, g + 7.2), v(w - 0.2, 4.1, fp(0.4, 0.55)), 0.1, M3::ID), 0.1);

    // sloping roof rising toward the ridge at the back
    let sl = 28.0_f64.to_radians();
    // +local y climbs toward the back
    let rss = rot(28.0, 0.0, 0.0);
    let rc = v(0.0, 2.6, g + 9.2);
    let l = 7.8;
    let up = rss * UP;
    let dy = rss * v(0.0, 1.0, 0.0);
    // roof board
    f.add(Cuboid(rc, v(w, l / 2.0, 0.45), 0.12, rss), 0.15);
    // round tile rows down the slope
    for (ti, x) in arange(-w + 0.6, w - 0.4, 1.15).enumerate() {
        if ti == 11 {
            // a tile missing
            continue;
        }
        // one slipped down the slope
        let slip = if ti == 2 { 0.9 } else { 0.0 };
        let a = rc + v(x, 0.0, 0.0) + up * 0.45 + dy * (l / 2.0 - 0.3 - slip);
        let b = rc + v(x, 0.0, 0.0) + up * 0.45 - dy * (l / 2.0 + 0.2 + slip);
        f.add(Cone(a, b, 0.42, 0.45), 0.06);
        f.add(Sphere(b, 0.5), 0.05);
    }
    let ridge = rc + dy * (l / 2.0) + up * 0.6;
    // ridge cap
    f.add(Cone(ridge - v(w + 0.3, 0.0, 0.0), ridge + v(w + 0.3, 0.0, 0.0), 0.85, 0.85), 0.2);
    // onigawara: demon-face end tiles on the ridge, a boss and swept horns
    for sx in [-1.0, 1.0] {
        let oc = ridge + v(sx * (w + 0.4), 0.0, 0.6);
        f.add(Cuboid(oc, v(fp(0.4, 0.55), 1.15, 1.35), 0.3, M3::ID), 0.1);
        f.add(Sphere(oc + v(sx * 0.4, 0.0, 0.0), 0.55), 0.1);
        if !cfg.fdm {
            for sy in [-1.0, 1.0] {
                f.add(Cone(oc + v(0.0, sy * 0.8, 1.0), oc + v(sx * 0.2, sy * 1.3, 1.9), fp(0.38, 0.55), rf(0.3)), 0.08);
            }
        }
    }
    // the far slope falling away behind the ridge, and the gable fill under both slopes
    let rb = rot(-28.0, 0.0, 0.0);
    let (upb, dyb) = (rb * UP, rb * v(0.0, 1.0, 0.0));
    let lb = 3.4;
    let rcb = ridge - up * 0.6 + dyb * (lb / 2.0);
    f.add(Cuboid(rcb, v(w, lb / 2.0, 0.45), 0.12, rb), 0.15);
    for x in arange(-w + 0.6, w - 0.4, 1.15) {
        let a = rcb + v(x, 0.0, 0.0) + upb * 0.45 - dyb * (lb / 2.0 - 0.3);
        let mut b = rcb + v(x, 0.0, 0.0) + upb * 0.45 + dyb * (lb / 2.0 + 0.2);
        // shorten the tiles at the corners to stay inside the rim
        while b[0].hypot(b[1]) > (r_top - 0.9) {
            b = b - dyb * 0.2;
        }
        f.add(Cone(a, b, 0.42, 0.45), 0.06);
        f.add(Sphere(b, 0.5), 0.05);
    }
    let (rz, ry) = (ridge[2] - 0.9, ridge[1]);
    let tn = sl.tan();
    let gable = Func(
        |p: V3| {
            (p[0].abs() - (w - 0.4))
                .max((1.0 - p[1]).max(p[1] - 8.4))
                .max(g + 7.0 - p[2])
                .max((p[2] - (rz - (p[1] - ry).abs() * tn)) * 0.85)
        },
        v(-w, 0.5, g + 6.5),
        v(w, 8.9, ridge[2] + 0.5),
    );
    f.add(&gable, 0.2);

    // skylight let into the slope, with a lattice
    let sc = rc + dy * 0.2 + up * 0.5;
    // opening, widened, a shaft cut through into the room
    f.sub(Cuboid(sc + dy * fp(0.0, 0.25), v(3.2, fp(2.2, 1.95), 2.5), 0.05, rss), 0.05);
    // the dark room under it, a sleeper's futon and a paper lamp below
    let room = v(0.0, 3.7, g + 6.4);
    f.sub(Cuboid(room, v(3.0, 1.9, 2.2), 0.15, M3::ID), 0.1);
    let fl = room[2] - 2.2;
    // futon
    f.add(Cuboid(v(-0.5, 3.8, fl + 0.3), v(2.0, 1.3, 0.3), 0.25, M3::ID), 0.05);
    // its quilt, thrown back
    f.add(Cuboid(v(-0.3, 3.8, fl + 0.75), v(1.8, 1.1, 0.3), 0.25, M3::ID), 0.1);
    // pillow
    f.add(Ellipsoid(v(-2.1, 3.8, fl + 0.8), v(0.45, 0.8, 0.35), M3::ID), 0.1);
    let lp = v(2.2, 4.4, fl);
    // andon lamp, standing on the floor
    f.add(Cuboid(lp + v(0.0, 0.0, 0.85), v(0.45, 0.45, 0.9), 0.08, M3::ID), 0.05);
    f.add(Cuboid(lp + v(0.0, 0.0, 1.8), v(0.55, 0.55, fp(0.15, 0.25)), 0.04, M3::ID), 0.04);
    for sx in [-1.0, 1.0] {
        // frame sides
        f.add(Cuboid(sc + v(sx * 3.3, 0.0, 0.0) + up * 0.25, v(0.34, 2.5, 0.55), 0.08, rss), 0.05);
    }
    for sy in [-1.0, 1.0] {
        // frame ends
        f.add(Cuboid(sc + dy * sy * 2.35 + up * 0.25, v(3.6, 0.34, 0.55), 0.08, rss), 0.05);
    }
    for x in [-1.6, 1.6] {
        // lattice bars, open between
        f.add(Cuboid(sc + v(x, 0.0, 0.0) - up * 0.1, v(fp(0.3, 0.5), 2.2, fp(0.3, 0.5)), 0.04, rss), 0.03);
    }

    // Shokera crouched on the ridge, peering down through the skylight
    // the creature larger and lankier: lengths scaled 1.3x about the ridge, limbs only 1.1x thicker
    let cs = 1.3;
    let qs = |vs: V3| ridge + (vs - ridge) * cs;
    let pel = qs(ridge + v(0.6, 0.6, 1.6));
    // haunches
    f.add(Ellipsoid(pel, v(1.4, 1.2, 1.1), M3::ID), 0.4);
    let sp = spline(&[pel, pel + v(0.0, -1.6, 1.0) * cs, pel + v(0.0, -3.2, 0.2) * cs, pel + v(0.0, -4.1, -1.6) * cs], 3);
    // hunched gaunt back, bowed head-down
    f.add(Tube::new(&sp, &[1.2, 1.15, 1.1, 1.05, 1.0, 0.95, 0.92, 0.9, 0.9, 0.9].map(|r| r * 1.1), false), 0.4);
    for p in sp[1..sp.len() - 1].iter().step_by(2).copied() {
        // spine knobs
        f.add(Sphere(p + UP, 0.36), 0.1);
    }
    // bony legs folded on the ridge, clawed toes over the tiles
    for sx in [-1.0, 1.0] {
        let kn = pel + v(sx * 1.9, -1.2, 1.4) * cs;
        let ft = ridge + v(sx * 2.4, -1.4, 0.8);
        f.add(Tube::new(&[pel + v(sx * 0.9, 0.0, 0.0), kn, ft], &[0.7, 0.52 + fp(0.0, 0.06), 0.46 + fp(0.0, 0.08)], false), 0.25);
        f.add(Sphere(kn, 0.5), 0.1);
        for j in [-1.0, 0.0, 1.0] {
            let c0 = ft + v(j * 0.35, -0.3, 0.0);
            f.add(
                Tube::new(
                    &spline(&[c0, c0 + v(0.0, -0.7, -0.1), c0 + v(0.0, -1.0, -0.6)], 2),
                    &[if cfg.fdm { rf(0.24) } else { 0.24 }, if cfg.fdm { rf(0.22) } else { 0.22 }, rf(0.2), rf(0.18), rf(0.17)],
                    false,
                ),
                0.05,
            );
        }
    }
    let sh = sp[sp.len() - 1];
    // long arms reaching down to grip the skylight frame
    for sx in [-1.0, 1.0] {
        let so = sh + v(sx * 1.1, 0.3, 0.3);
        // lanky arms, elbows cocked high
        let el = so + v(sx * 2.6, 0.2, 0.9);
        let hd = sc + v(sx * 3.3, 0.9, 0.95);
        f.add(
            Tube::new(&spline(&[so, el, hd], 3), &[0.55, 0.5, 0.45, 0.42, 0.4, 0.38, 0.36].map(|r| r + fp(0.0, 0.14)), false),
            0.25,
        );
        f.add(Sphere(el, 0.45), 0.1);
        f.add(Ellipsoid(hd, v(0.5, 0.6, 0.35), M3::ID), 0.12);
        for j in [-1.0, 0.0, 1.0] {
            let c0 = hd + v(j * 0.3, -0.4, 0.0);
            // long claws
            f.add(
                Tube::new(
                    &spline(&[c0, c0 + v(0.0, -0.9, -0.2), c0 + v(0.0, -1.3, -0.9)], 2),
                    &[fp(0.24, 0.5), fp(0.22, 0.5), rf(0.2), rf(0.18), rf(0.17)],
                    false,
                ),
                0.05,
            );
        }
    }
    // big head hanging down over the opening, face toward the viewer
    // hung low over the skylight, peering down into the room
    let hc = sh + v(0.0, -1.2, -1.2);
    f.add(Cone(sh, hc + v(0.0, 0.8, 0.4), 0.6, 0.6), 0.3);
    f.add(Ellipsoid(hc, v(1.9, 1.7, 1.8), rot(-35.0, 0.0, 0.0)), 0.3);
    let head_top = (pel[2] + 1.5).max(hc[2] + 2.8) - h;
    // tuft
    f.add(Cone(hc + v(0.0, 0.6, 1.5), hc + v(0.2, 1.2, 2.8), 0.45, rf(0.3)), 0.15);
    let fy = hc[1] - 1.55;
    for sx in [-1.0, 1.0] {
        let e = v(hc[0] + sx * 0.72, fy + 0.25, hc[2] + 0.35);
        // bulging eye
        f.add(Sphere(e, 0.55), 0.06);
        // iris
        f.add(Sphere(e + v(0.0, -0.38, -0.1), 0.28), 0.02);
        // pupil
        f.sub(Sphere(e + v(0.0, -0.6, -0.12), if rf(0.15) == 0.15 { 0.15 } else { 0.18 }), 0.02);
        // lid
        f.add(Ellipsoid(e + v(0.0, 0.05, 0.5), v(0.6, 0.3, 0.22), M3::ID), 0.06);
        // pointed ear
        f.add(Cone(hc + v(sx * 1.5, 0.2, 0.4), hc + v(sx * 2.8, 0.6, 1.2), 0.45, rf(0.28)), 0.15);
    }
    let mc = v(hc[0], fy + 0.25, hc[2] - 0.65);
    let grin = [-1.2, -0.6, 0.0, 0.6, 1.2].map(|x| mc + v(x, 0.08 * x.abs(), 0.3 * (x / 1.2).powi(2)));
    // wide grin
    f.sub(Tube::new(&grin, &[0.2, 0.32, 0.38, 0.32, 0.2].map(|r| r + fp(0.0, 0.15)), false), 0.05);
    if !cfg.fdm {
        for row in [1.0, -1.0] {
            for x in linspace(-0.9, 0.9, 6) {
                let z = 0.3 * (x / 1.2).powi(2) + row * 0.22;
                // jagged teeth
                f.add(Cone(mc + v(x, 0.12, z), mc + v(x, 0.05, z - row * 0.3), 0.17, rf(0.15)), 0.02);
            }
        }
    }
    // lolling tongue
    f.add(
        Tube::new(
            &spline(&[mc + v(0.2, 0.0, -0.2), mc + v(0.3, -0.3, -0.9), mc + v(0.25, -0.1, -1.5)], 3),
            &[0.34, 0.33, 0.3, 0.28, 0.27, 0.27, 0.28].map(|r| r + fp(0.0, 0.2)),
            false,
        ),
        0.1,
    );
    figure(on_base(cfg, f, DIAM, Style::Cobblestone, SEED)?, &[("head_top", head_top)])
}
