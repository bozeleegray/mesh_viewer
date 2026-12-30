//! Message-Tube Office (#1618), 2x2. Pieces: office, roof.
//!
//! Letters go into brass capsules, the capsules into the tubes, and the tubes fan out of the roof over the town.
use crate::geom::v;
use crate::kits::cog::{gauge, pipe, plate, rivet, street, upright, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::{lamp, riser, vent, Head, Mansard, Storey, GEAR};
use crate::kits::underdark::{ball, basket, filled, lathe, stool};
use crate::kits::village::{bx, chain, cyl, cylinder, diff, hull, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-21.6, 21.6, -13.6, 21.6];
const F: f64 = 3.4;
const W: f64 = 40.0;
/// Sorting wall: its ends in x, its front in y, columns and rows of pigeonholes, width and height of one.
const SORT: [f64; 3] = [-18.8, 4.6, 14.8];
const HOLES: [usize; 2] = [6, 6];
/// The fan on the roof: tubes, radius, distance at the foot, lowest direction (degrees), length of the slanting part.
const TUBES: usize = 7;
const RT: f64 = 1.4;
const FOOT: f64 = 3.3;
const LOW: f64 = 38.0;
const LONG: f64 = 14.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1618);
    filled(vec![("office", office(cfg, &mut rng)), ("roof", roof(cfg))])
}

/// Letter on a face, 2a wide, h high from z up: an envelope with its flap and a seal.
fn letter(cfg: &Cfg, x: f64, z: f64, a: f64, h: f64) -> Manifold {
    let w = cfg.pick(0.35, 0.5);
    let line = |p: [f64; 2], q: [f64; 2]| crate::kits::cog_works::strut(p, q, w, -1.5, 0.0);
    let m = [x, z + 0.42 * h];
    union(&[bx(x - a, x + a, -1.0, SINK, z, z + h), line([x - a + 0.3, z + h - 0.3], m), line(m, [x + a - 0.3, z + h - 0.3]), rivet(cfg, m[0], -1.4, m[1], 0.9)])
}

fn office(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, [9.6, F, 12.0, 30.4], Head::Round).window(cfg, [-8.6, 14.0, 11.0, 12.0], Head::Flat, false);
    // slots for letters under the hatch, the sign over it
    front.add([diff(&plate(cfg, -14.0, -3.2, 6.6, 10.8), &[-11.4, -5.8].map(|x| bx(x - 1.8, x + 1.8, -3.0, 0.2, 8.2, 9.2)))]);
    front.add([letter(cfg, -8.6, 29.4, 5.4, 7.0)]);
    // rear: the network leaves the house, four mains side by side with their valves
    let mut mains = Vec::new();
    for k in 0..4 {
        let z = 9.0 + 4.6 * k as f64;
        let x = 6.0 - 4.4 * k as f64;
        mains.push(pipe(cfg, &[v(-18.4, 0.3, z), v(-16.6, -1.7, z), v(x, -1.7, z), v(x, -1.7, 34.0), v(x, 0.3, 36.0)], 1.0, &[(1, 0.4), (2, 0.6)]));
        mains.push(valve(cfg, v(-12.4 + 2.2 * (k % 2) as f64, -1.7, z), 1.6, 1.2));
    }
    back.add(mains);
    back.porthole(cfg, 12.6, 22.0, 4.2).add([gauge(cfg, 12.6, 0.0, 31.0, 2.2, 70.0)]);
    left.porthole(cfg, -4.0, 22.0, 4.4).add([riser(cfg, 5.0, 8.0, 35.0), riser(cfg, 9.0, 8.0, 35.0), riser(cfg, 13.0, 8.0, 35.0), plate(cfg, -11.0, 3.0, 7.4, 13.0)]);
    let big = Gear { c: [-3.0, 24.0], n: 16, a: 0.0 };
    right.add([big.solid(cfg, GEAR), big.next(-20.0, 10, 0.4).solid(cfg, GEAR), plate(cfg, -11.0, 5.0, 7.4, 13.0), letter(cfg, -3.0, 8.2, 3.2, 4.2)]);
    right.add([riser(cfg, 13.4, 8.0, 14.6)]);

    let fit = &union(&counter_room(cfg, inn, rng)) ^ &s.space();
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 2.0, 2.0, &[], &keep, rng)];
    out.push(bx(1.8, 17.4, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, F - 0.4));
    // pillar box of brass, a capsule that missed its tube, a lamp
    out.push(pillar_box(cfg).translate(-18.6, -20.2, GROUND));
    out.push(capsule(cfg).rotate(0.0, 90.0, 25.0).translate(-10.4, -20.6, GROUND + 1.0));
    out.push(lamp(cfg, 20.6, -21.0, 27.0));
    out.push(vent(cfg, 1.0, -21.6, 0.0));
    &union(&out) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0)
}

/// Brass capsule for a letter, 4.6 long, its middle on the origin, along Z.
fn capsule(cfg: &Cfg) -> Manifold {
    lathe(cfg, &[[0.0, -2.3], [0.8, -2.3], [1.25, -1.8], [1.25, -1.0], [0.95, -0.8], [0.95, 0.8], [1.25, 1.0], [1.25, 1.8], [0.8, 2.3], [0.0, 2.3]], 0.0, 0.0, 0.0, 24)
}

fn pillar_box(cfg: &Cfg) -> Manifold {
    let body = lathe(cfg, &[[0.0, -0.4], [3.3, -0.4], [3.3, 1.0], [2.8, 1.6], [2.8, 13.0], [3.5, 13.8], [3.5, 14.8], [2.0, 16.2], [0.0, 16.6]], 0.0, 0.0, 0.0, 48);
    let slot = bx(-1.5, 1.5, -9.0, -2.0, 10.4, 11.2);
    let door = &cyl(0.0, 0.0, 3.0, 3.2, 5.4, cfg.seg(48)) ^ &bx(-1.7, 1.7, -9.0, 0.0, 0.0, 20.0);
    union(&[&(&body + &door) - &slot, rivet(cfg, 1.0, -3.0, 5.6, 0.5), ball(cfg, 0.0, 0.0, 16.8, 0.9, [1.0; 3], 16)])
}

fn counter_room(cfg: &Cfg, inn: [f64; 4], rng: &mut Rng) -> Vec<Manifold> {
    let z = F;
    // sorting wall: a carcass with pigeonholes, letters and capsules in them, a sorting board below
    let [x0, x1, y0] = SORT;
    let [nx, nz] = HOLES;
    let (z0, zt) = (z + 9.0, z + 31.4);
    let t = cfg.pick(0.7, 1.0);
    let (w, h) = ((x1 - x0 - t) / nx as f64, (zt - z0 - t) / nz as f64);
    let case = bx(x0, x1, y0, inn[3] + 0.4, z - 0.4, zt);
    let (mut cuts, mut mail) = (Vec::new(), Vec::new());
    for i in 0..nx {
        for k in 0..nz {
            let (a, b) = (x0 + t + w * i as f64, z0 + t + h * k as f64);
            let (a1, b1) = (a + w - t, b + h - t);
            // the lintel rises to the middle: no level ceiling
            cuts.push(hull(&[bx(a, a1, y0 - 1.0, inn[3] - 0.8, b, b1 - 0.4), bx(a + 0.5, a1 - 0.5, y0 - 1.0, inn[3] - 0.8, b1 - 0.1, b1)]));
            match (rng.uniform(0.0, 4.0)) as usize {
                0 => {}
                1 => mail.push(capsule(cfg).scale(0.85, 0.85, 0.85).rotate(90.0, 0.0, 0.0).translate((a + a1) / 2.0, y0 + 2.4, b + 0.95)),
                n => {
                    let up = (b1 - b) * rng.uniform(0.35, 0.7);
                    mail.push(bx(a + 0.3, a1 - 0.3, y0 + 0.4 + 0.3 * n as f64, inn[3] - 0.6, b - 0.1, b + up));
                }
            }
        }
    }
    let mut out = vec![diff(&case, &cuts)];
    out.extend(mail);
    out.push(bx(x0 - 0.4, x1 + 0.4, y0 - 2.4, y0 + 1.0, z + 7.4, z + 8.8));
    out.push(hull(&[bx(x0 - 0.4, x1 + 0.4, y0 - 2.4, y0 + 0.4, z + 7.4, z + 7.5), bx(x0 - 0.4, x1 + 0.4, y0 - 0.1, y0 + 0.4, z + 4.8, z + 4.9)]));
    out.push(bx(x0 - 0.4, x1 + 0.4, y0 - 0.6, inn[3] + 0.4, zt - 0.2, zt + 1.2));
    // dispatch desk: four tubes with hoppers, their valves and a gauge
    let d = [7.4, 19.8, 13.4, 19.6];
    out.push(bx(d[0], d[1], d[2], d[3], z - 0.4, z + 8.6));
    out.push(plate(cfg, d[0] + 0.8, d[1] - 1.4, z + 1.0, z + 7.4).translate(0.0, d[2], 0.0));
    for k in 0..3 {
        let x = 9.4 + 3.8 * k as f64;
        let y = 16.8;
        out.push(lathe(cfg, &[[0.0, 8.0], [1.4, 8.0], [1.4, 13.0], [1.9, 13.5], [1.9, 14.5], [1.4, 15.0], [1.4, 40.0], [0.0, 40.0]], x, y, z, 28));
        // hatch where the capsule goes in
        let hatch = hull(&[bx(x - 1.2, x + 1.2, y - 2.6, y, z + 11.4, z + 12.4), bx(x - 1.2, x + 1.2, y - 0.6, y, z + 9.0, z + 9.1)]);
        out.push(hatch);
        out.push(capsule(cfg).scale(0.8, 0.8, 0.8).translate(x, y - 1.9, z + 13.8 - 0.4 * k as f64));
        out.push(valve(cfg, v(x, y - 1.2, z + 21.0 + 5.0 * (k % 2) as f64), 1.5, 1.1));
    }
    // counter across the room: scales, stamps on their rack, an ink pad, parcels
    let c = [inn[0] - 0.4, 5.4, -1.2, 2.4];
    out.push(bx(c[0], c[1] - 0.6, c[2] + 0.6, c[3], z - 0.4, z + 8.0));
    out.push(bx(c[0], c[1], c[2], c[3] + 0.4, z + 7.6, z + 8.8));
    out.push(plate(cfg, c[0] + 1.4, c[1] - 1.4, z + 1.0, z + 6.2).translate(0.0, c[2] + 0.6, 0.0));
    let zc = z + 8.8;
    out.push(scales(cfg).translate(-13.0, 0.8, zc));
    out.push(stamp_rack(cfg).translate(-3.4, 0.8, zc));
    out.push(union(&[bx(-1.8, 1.8, -1.2, 1.2, -0.3, 2.0), bx(-0.4, 0.4, -1.4, 1.4, -0.2, 2.3), bx(-2.0, 2.0, -0.4, 0.4, -0.2, 2.3)]).rotate(0.0, 0.0, 14.0).translate(3.0, 0.8, zc));
    out.push(stool(cfg, -9.0, 7.4, z, 5.4, 1.8));
    out.push(basket(cfg, 14.2, 6.6, z, 3.0, 5.0, None));
    out.extend([[13.4, 6.2, 20.0], [15.0, 7.4, -35.0]].map(|[x, y, a]| bx(-1.6, 1.6, -0.5, 0.5, 1.0, 6.4).rotate(0.0, 12.0, a).translate(x, y, z)));
    out
}

/// Letter scales on the origin, 8 high: a column, the beam, two pans that rest on their rods, a letter on one.
fn scales(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.5, 0.6);
    let mut out = vec![lathe(cfg, &[[0.0, -0.3], [1.9, -0.3], [1.9, 0.5], [0.8, 1.2], [0.8, 6.6], [1.1, 7.2], [0.0, 8.0]], 0.0, 0.0, 0.0, 24), rod(v(-3.0, 0.0, 6.2), v(3.0, 0.0, 7.0), r, 12)];
    for (x, z) in [(-3.0, 3.0), (3.0, 3.8)] {
        out.push(rod(v(x, 0.0, -0.3), v(x, 0.0, z + 3.3), r, 12));
        out.push(lathe(cfg, &[[0.0, -1.2], [0.5, -1.2], [1.7, 0.0], [1.7, 0.7], [0.0, 0.7]], x, 0.0, z, 24));
    }
    out.push(bx(-4.4, -1.8, -0.9, 0.9, 3.5, 4.4));
    union(&out)
}

/// Rack with four rubber stamps and an ink pad, on the origin.
fn stamp_rack(cfg: &Cfg) -> Manifold {
    let mut out = vec![bx(-3.6, 3.6, -0.9, 0.9, -0.3, 1.0), bx(1.4, 3.8, -2.2, -0.4, -0.3, 0.8)];
    for k in 0..4 {
        let x = -2.7 + 1.8 * k as f64;
        out.push(lathe(cfg, &[[0.0, 0.8], [0.7, 0.8], [0.7, 1.7], [cfg.pick(0.4, 0.5), 2.2], [cfg.pick(0.4, 0.5), 3.0], [0.75, 3.7], [0.5, 4.4], [0.0, 4.5]], x, 0.0, 0.0, 20));
    }
    union(&out)
}

/// The roof with the fan of tubes on its wind chest; a capsule leaves one of them.
fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W, 11.0, 10.0);
    let zt = m.top();
    let y = 5.0;
    let e = FOOT * (TUBES as f64 - 1.0) / 2.0 + 2.2;
    let chest = [-e, e, y - 3.0, y + 3.0];
    let mut more = vec![bx(chest[0], chest[1], chest[2], chest[3], zt - 0.5, zt + 4.0)];
    more.push(plate(cfg, chest[0] + 0.4, chest[1] - 0.4, zt + 0.4, zt + 3.4).translate(0.0, chest[2], 0.0));
    more.push(plate(cfg, chest[0] + 0.4, chest[1] - 0.4, zt + 0.4, zt + 3.4).rotate(0.0, 0.0, 180.0).translate(0.0, chest[3], 0.0));
    for k in 0..TUBES {
        let u = k as f64 - (TUBES as f64 - 1.0) / 2.0;
        let x = FOOT * u;
        let ang = 90.0 - (90.0 - LOW) * u / ((TUBES as f64 - 1.0) / 2.0);
        let (s, c) = ang.to_radians().sin_cos();
        let elbow = v(x, y, zt + 7.0);
        let end = v(x + LONG * c, y, zt + 7.0 + LONG * s);
        let tube = pipe(cfg, &[v(x, y, zt + 3.0), elbow, end], RT, &[(0, 0.5), (1, 0.45)]);
        // trumpet mouth
        let turn = |m: Manifold| m.rotate(0.0, 90.0 - ang, 0.0).translate(end[0], end[1], end[2]);
        let mouth = turn(union(&[cylinder(2.4, RT, RT + 1.3, cfg.seg(32)), cylinder(0.8, RT + 1.3, RT + 1.3, cfg.seg(32)).translate(0.0, 0.0, 2.39)]));
        let bore = turn(cylinder(2.6, RT - 0.5, RT + 0.6, cfg.seg(32)).translate(0.0, 0.0, 0.8));
        more.push(&(&tube + &mouth) - &bore);
        if k == 4 {
            more.push(turn(union(&[capsule(cfg).translate(0.0, 0.0, 4.4), rod(v(0.0, 0.0, 0.4), v(0.0, 0.0, 3.0), 0.8, 16)])));
        }
    }
    // blower that drives them: a drum with a gear, its duct to the chest
    let b = v(0.0, -2.6, zt + 2.0);
    more.push(union(&[bx(-3.4, 3.4, -4.6, -0.4, zt - 0.5, zt + 1.6), cyl(b[0], b[1], zt + 1.0, 2.6, 2.6, cfg.seg(40)), bx(-1.4, 1.4, -2.6, 2.4, zt + 1.0, zt + 3.0)]));
    more.push(Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, 1.0).scale(0.6, 1.0, 0.6).rotate(-90.0, 0.0, 0.0).translate(b[0], b[1], zt + 3.8));
    // pointer that shows which tube is open, on the front slope
    more.push(upright(&[[-4.6, m.eaves()], [4.6, m.eaves()], [4.6, m.eaves() + 4.4], [0.0, m.eaves() + 9.0], [-4.6, m.eaves() + 4.4]], R[2] - 1.2, R[2] + 9.0));
    more.push(letter(cfg, 0.0, m.eaves() + 0.8, 3.4, 4.4).translate(0.0, R[2] - 1.2, 0.0));
    more.push(chain(&[v(11.4, 0.0, zt - 1.0), v(11.4, 0.0, zt + 7.0)], &[1.1, 1.1], 20));
    more.push(ball(cfg, 11.4, 0.0, zt + 7.4, 1.8, [1.0, 1.0, 0.7], 24));
    m.solid(cfg, &more)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The mouths of the fan stand clear of each other and over the plate.
    #[test]
    fn fan_is_open() {
        let half = (TUBES as f64 - 1.0) / 2.0;
        let end = |u: f64| {
            let a = (90.0 - (90.0 - LOW) * u / half).to_radians();
            let l = LONG + 3.2;
            [FOOT * u + l * a.cos(), l * a.sin()]
        };
        for k in 0..TUBES - 1 {
            let (p, q) = (end(k as f64 - half), end(k as f64 + 1.0 - half));
            assert!((p[0] - q[0]).hypot(p[1] - q[1]) > 2.0 * (RT + 1.3) + 0.6, "two mouths touch");
        }
        assert!(end(half)[0] + (RT + 1.3) * LOW.to_radians().sin() < 25.4);
    }

    #[test]
    fn small_parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for (name, m) in [("scales", scales(cfg)), ("stamps", stamp_rack(cfg)), ("box", pillar_box(cfg)), ("letter", letter(cfg, 0.0, 0.0, 5.4, 7.0))] {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}");
            }
        }
    }
}
