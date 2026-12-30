//! Cog Gate (#1622), 3x1. Pieces: gate, door, tower, roof.
//!
//! The round door stands in a slot of the wall and rolls aside on the teeth of a rack; it is let in from above, under the tower. Walk
//! and joints at the ends are those of `capital_curtain_wall`.
use crate::geom::v;
use crate::kits::capital::{walk_socket, Z_WALK};
use crate::kits::cog::{brick_joints, gauge, pipe, plate, rivet, street, upright, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::{outline, riser, studs, Head, Mansard, Storey, GEAR, SEAT};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{filled, inset, seat_hole, seat_plate};
use crate::kits::village::{arange, bx, chain, cyl_x, cyl_y, diff, hull, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half length and half depth of the wall; the raised part (x0, x1) and its top.
const E: f64 = 37.95;
const D: f64 = 8.8;
const MID: [f64; 2] = [-31.0, 31.0];
const TOP: f64 = 46.0;
/// Opening: middle, floor, clear width and height.
const O: [f64; 4] = [-17.0, 2.4, 25.0, 36.4];
/// Door: teeth, thickness, height of its middle, x where it is shut, teeth it rolls to be open, teeth it is shown at.
const TEETH: usize = 38;
const THICK: f64 = 3.0;
const AXIS: f64 = 20.9;
const SHUT: f64 = -16.15;
const ROLL: f64 = 10.0;
const SHOWN: f64 = 4.0;
/// Slot: y, floor, room round the door; x of the shaft through which the door is let in.
const SLOT: [f64; 2] = [-6.2, -2.6];
const Z0: f64 = 0.8;
const ROOM: f64 = 0.3;
const SHAFT: f64 = 8.5;
/// Tower on the wall (x0, x1, y0, y1), its floor and wall head.
const R: [f64; 4] = [-14.4, 31.0, -D, D];
const F: f64 = 48.0;
const W: f64 = 81.0;

fn wheel() -> Gear {
    // one tooth points straight down
    Gear { c: [0.0, 0.0], n: TEETH, a: -90.0 }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1622);
    let a = -360.0 * SHOWN / TEETH as f64;
    // rolling to the right turns it clockwise as seen from the front; after whole teeth it meshes as before
    let door = door(cfg).rotate(0.0, -a, 0.0).translate(SHUT + PI * SHOWN, (SLOT[0] + SLOT[1] + THICK) / 2.0, AXIS);
    filled(vec![("gate", gate(cfg, &mut rng)), ("door", door), ("tower", tower(cfg)), ("roof", roof(cfg))])
}

/// The door round the origin, its front at y = -THICK: a toothed wheel with sunken fields on both sides and a riveted hub.
fn door(cfg: &Cfg) -> Manifold {
    let g = wheel();
    let r = g.r();
    let seg = cfg.seg(128);
    let ring = |a: f64, b: f64, y0: f64, y1: f64| &cyl_y(0.0, 0.0, a, y0, y1, seg) - &cyl_y(0.0, 0.0, b, y0 - 1.0, y1 + 1.0, seg);
    let blank = &g.solid(cfg, THICK) ^ &bx(-30.0, 30.0, -THICK, 0.0, -30.0, 30.0);
    // the hub closes the sunken web near the axle; the rear gets the same fields
    let hub = cyl_y(0.0, 0.0, 6.0, -THICK, 0.0, seg);
    let arms = union(&(0..4).map(|k| bx(-r, r, -1.0, 1.0, -0.9, 0.9).rotate(0.0, 45.0 * k as f64, 0.0)).collect::<Vec<_>>());
    let back = diff(&ring(r - 2.6, 7.0, -0.6, 1.0), &[arms]);
    let grooves = [ring(4.6, 3.8, -THICK - 1.0, -THICK + 0.5), ring(4.6, 3.8, -0.5, 1.0)];
    let q = cfg.pick(0.5, 0.6);
    // rivets sunk between the arms, level with the rim, so that the faces stay flat in the slot
    let studs: Vec<Manifold> = (0..12).map(|k| (PI / 6.0 * (k as f64 + 0.5)).sin_cos()).map(|(s, c)| rivet(cfg, 12.0 * c, -THICK + 0.7, 12.0 * s, q)).collect();
    let m = &diff(&(&blank + &hub), &grooves) - &back;
    &union(&[vec![m], studs].concat()) ^ &bx(-30.0, 30.0, -THICK, 0.0, -30.0, 30.0)
}

/// What the door needs to pass from shut to open, and the shaft above it.
fn slot(cfg: &Cfg) -> Manifold {
    let r = wheel().tip() + ROOM;
    let [y0, y1] = SLOT;
    let seg = cfg.seg(128);
    let disc = |x: f64| cyl_y(x, AXIS, r, y0, y1, seg);
    union(&[hull(&[disc(SHUT), disc(SHUT + PI * ROLL)]), bx(SHAFT - r, SHAFT + r, y0, y1, AXIS, TOP + 5.0)])
}

/// Rack on the floor of the slot: its teeth stand in the gaps of the door in every position it rolls through.
fn rack() -> Manifold {
    let n = ((ROLL * PI + wheel().tip()) / PI) as i32;
    let teeth: Vec<Manifold> = (-5..n)
        .map(|k| SHUT + PI * (k as f64 + 0.5))
        .map(|x| upright(&[[x - 0.65, Z0 - 0.4], [x + 0.65, Z0 - 0.4], [x + 0.65, Z0], [x + 0.5, Z0 + 1.4], [x - 0.5, Z0 + 1.4], [x - 0.65, Z0]], SLOT[0] - 0.2, SLOT[1] + 0.2))
        .collect();
    union(&teeth)
}

fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let r = [-E, E, -D, D];
    let [m0, m1] = MID;
    let mut m = vec![bx(-E, E, -D, D, GROUND - 0.5, Z_WALK), bx(m0, m1, -D, D, Z_WALK - 1.0, TOP)];
    // walls beside the walk: high toward the front, low toward the rear, with caps
    for (a, b, z) in [(-E, m0 + 0.5, Z_WALK), (m1 - 0.5, E, Z_WALK), (m0, R[0], TOP)] {
        m.push(bx(a, b, -D, -D + 1.8, z - 1.0, z + 7.0));
        m.push(bx(a, b, D - 1.8, D, z - 1.0, z + 4.0));
        m.extend([(-D + 0.9, z + 7.0), (D - 0.9, z + 4.0)].map(|(y, z)| crate::kits::underdark::frustum(&[a, b, y - 0.9, y + 0.9], z - 0.01, &[a, b, y - 0.4, y + 0.4], z + 0.7)));
    }
    let mut cuts: Vec<Manifold> = ["front", "back"].map(|f| outer(&brick_joints(cfg, 2.0 * E, 6.0, Z_WALK - 1.0), f, r)).to_vec();
    cuts.extend(["left", "right"].map(|f| outer(&brick_joints(cfg, 2.0 * D, 4.0, Z_WALK - 4.0), f, r)));
    // steps from the walk to the deck over the opening, flags
    cuts.extend((0..4).map(|k| bx(m0 - 0.1, m0 + 1.7 * (k + 1) as f64, -D + 1.8, D - 1.8, TOP - 1.2 * (k + 1) as f64, TOP + 9.0)));
    let g = cfg.pick(0.18, 0.26);
    cuts.extend([-4.4, 0.0, 4.4].map(|y| bx(m0 + 7.4, R[0] - 0.6, y - g, y + g, TOP - 0.35, TOP + 1.0)));
    cuts.extend([-20.4, -17.4].map(|x| bx(x - g, x + g, -D + 2.2, D - 2.2, TOP - 0.35, TOP + 1.0)));
    let block = diff(&union(&m), &cuts);

    let mut dress = vec![outer(&front(cfg), "front", r), outer(&back(cfg), "back", r)];
    // ladder from the right walk to the door of the tower
    dress.extend(arange(Z_WALK + 1.6, TOP, 2.0).into_iter().map(|z| bx(m1 - 0.5, m1 + 1.0, -2.0, 2.0, z - 0.5, z + 0.5)));
    // seat of the tower, opening, slot, ports in front of the slot
    let inn = inset(R, 2.4);
    let mut holes = seat_hole(inn, TOP - SEAT - 0.3, TOP, SEAT);
    holes.push(outline(cfg, O, Head::Round, 0.0, -D - 5.0, D + 5.0));
    holes.push(slot(cfg));
    holes.push(cyl_y(PORT[0], PORT[1], PORT[2], -D - 5.0, SLOT[0] + 0.5, cfg.seg(64)));
    holes.extend([walk_socket(cfg, 38.1, 1.0, 1.0, Z_WALK), walk_socket(cfg, -38.1, -1.0, 1.0, Z_WALK)]);
    // the pavement runs up to the floor of the passage
    let sill = bx(O[0] - 14.0, O[0] + 14.0, -D - 0.4, D + 0.4, GROUND - 0.5, O[1]);
    let street = &street(cfg, 3.0, 1.0, &[], &[[-E, E, -D - 0.6, D + 0.6]], rng) + &bx(-E, E, -D, D, 0.6, GROUND);
    let m = &diff(&union(&[vec![block, street, sill], dress].concat()), &holes) + &(&rack() ^ &slot(cfg).translate(0.0, 0.0, -0.3));
    &m ^ &bx(-E, E, -12.6, 12.6, 0.0, 99.0)
}

/// Port that shows the door in its slot: x, z, radius.
const PORT: [f64; 3] = [16.4, 21.0, 8.4];

fn front(cfg: &Cfg) -> Manifold {
    let mut m = vec![outline(cfg, O, Head::Round, 1.9, -0.9, SINK), studs(cfg, O, Head::Round, 0.95, 6.0)];
    m.extend([plate(cfg, -E, O[0] - 14.4, GROUND - 0.5, 6.4), plate(cfg, O[0] + 14.4, E, GROUND - 0.5, 6.4)]);
    let [x, z, r] = PORT;
    let seg = cfg.seg(96);
    m.push(cyl_y(x, z, r + 1.7, -1.1, SINK, seg));
    m.extend((0..12).map(|k| (PI * (k as f64 + 0.5) / 6.0).sin_cos()).map(|(s, c)| rivet(cfg, x + (r + 0.85) * c, -1.1, z + (r + 0.85) * s, 0.55)));
    // train that drives the door, from the tower down to the port
    let a = Gear { c: [29.6, 32.6], n: 12, a: 0.0 };
    let b = a.next(200.0, 9, 0.4);
    let c = a.next(262.0, 8, 0.4);
    let d = b.next(172.0, 8, 0.4);
    m.extend([&a, &b, &c, &d].map(|g| g.solid(cfg, GEAR)));
    m.push(riser(cfg, 34.6, 8.0, 21.0));
    m.push(gauge(cfg, 1.2, 0.0, 12.0, 2.4, 60.0));
    m.push(riser(cfg, 1.2, 16.0, 38.0));
    // coat of arms over the arch: a cog between two bands
    m.push(bx(MID[0], R[0], -0.8, SINK, TOP - 2.0, TOP));
    m.push(Gear { c: [O[0], O[1] + O[3] + 5.4], n: 8, a: 22.5 }.solid(cfg, 1.6));
    m.push(bx(-E, MID[0], -0.8, SINK, Z_WALK - 2.0, Z_WALK));
    m.push(bx(MID[1], E, -0.8, SINK, Z_WALK - 2.0, Z_WALK));
    union(&m)
}

/// Rear side, x mirrored: the boiler main, the shaft of the counterweight.
fn back(cfg: &Cfg) -> Manifold {
    let o = [-O[0], O[1], O[2], O[3]];
    let mut m = vec![outline(cfg, o, Head::Round, 1.9, -0.9, SINK), studs(cfg, o, Head::Round, 0.95, 6.0)];
    m.extend([plate(cfg, -E, o[0] - 14.4, GROUND - 0.5, 6.4), plate(cfg, o[0] + 14.4, E, GROUND - 0.5, 6.4)]);
    // counterweight between its rails, on a chain from the tower
    for x in [-25.0, -14.0] {
        m.push(bx(x - 0.8, x + 0.8, -1.8, SINK, 5.0, TOP - 0.6));
    }
    m.push(hull(&[bx(-23.4, -15.6, -2.6, SINK, 16.0, 26.0), bx(-23.4, -15.6, -0.1, SINK, 13.3, 13.4), bx(-20.8, -18.2, -2.2, SINK, 27.6, 27.7)]));
    m.extend([18.4, 23.6].map(|z| rivet(cfg, -21.8, -2.6, z, 0.6)));
    m.extend([18.4, 23.6].map(|z| rivet(cfg, -17.2, -2.6, z, 0.6)));
    m.extend(arange(28.6, TOP - 1.0, 2.6).into_iter().enumerate().map(|(k, z)| {
        let w = if k % 2 == 0 { 0.9 } else { 0.6 };
        bx(-19.5 - w, -19.5 + w, -1.4, SINK, z - 1.5, z + 1.5)
    }));
    m.push(gauge(cfg, -4.4, 0.0, 14.0, 2.6, 60.0));
    let x = -8.0;
    m.push(pipe(cfg, &[v(x, 0.3, 8.0), v(x, -1.7, 10.0), v(x, -1.7, 34.0), v(x + 6.0, -1.7, 40.0), v(x + 6.0, 0.3, 42.0)], 1.0, &[(1, 0.3), (1, 0.8)]));
    m.push(valve(cfg, v(x, -1.7, 22.0), 1.8, 1.2));
    let g = Gear { c: [-32.0, 30.0], n: 10, a: 0.0 };
    m.extend([g.solid(cfg, GEAR), g.next(-86.0, 8, 0.4).solid(cfg, GEAR)]);
    m.push(bx(-MID[0], E, -0.8, SINK, Z_WALK - 2.0, Z_WALK));
    m.push(bx(-E, -MID[1], -0.8, SINK, Z_WALK - 2.0, Z_WALK));
    m.push(bx(-R[0], -MID[0], -0.8, SINK, TOP - 2.0, TOP));
    union(&m)
}

fn tower(cfg: &Cfg) -> Manifold {
    let mut s = Storey::new(R, [TOP, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.porthole(cfg, -14.6, 66.0, 4.6).porthole(cfg, 14.6, 66.0, 4.6);
    let big = Gear { c: [0.0, 65.0], n: 16, a: 0.0 };
    front.add([big.solid(cfg, GEAR), big.next(-128.0, 8, 0.4).solid(cfg, GEAR), big.next(-52.0, 8, 0.4).solid(cfg, GEAR)]);
    front.add([gauge(cfg, -14.6, 0.0, 56.0, 2.2, 60.0), gauge(cfg, 14.6, 0.0, 56.0, 2.2, 110.0)]);
    back.porthole(cfg, -13.6, 66.0, 4.6).porthole(cfg, 13.6, 66.0, 4.6);
    // the chain of the counterweight comes out over a pulley
    let xc = -19.5 + (R[0] + R[1]) / 2.0;
    back.add([bx(xc - 1.0, xc + 1.0, -1.4, SINK, TOP, 57.0), Gear { c: [xc, 58.4], n: 7, a: 0.0 }.solid(cfg, GEAR)]);
    back.add([riser(cfg, 0.0, 53.0, 76.0), riser(cfg, 3.4, 53.0, 72.0), riser(cfg, -20.0, 53.0, 76.0)]);
    left.door(cfg, [0.0, F, 10.0, 30.0], Head::Round);
    right.door(cfg, [0.0, F, 10.0, 30.0], Head::Round);
    let fit = &union(&winch(cfg, inn)) ^ &s.space();
    // the seat closes the shaft of the door
    union(&[s.solid(cfg), fit, seat_plate(inn, TOP, SEAT)])
}

/// Winch of the door: drum on two trestles with its chain, a crank with a wheel, the shaft of the counterweight, tools on the wall.
fn winch(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F;
    let (y, za) = (inn[3] - 4.6, z + 9.0);
    let mut out = Vec::new();
    let (a, b) = (-3.0, 15.0);
    for x in [a, b] {
        out.push(hull(&[bx(x - 1.1, x + 1.1, y - 3.4, y + 3.4, z - 0.4, z + 0.8), cyl_x(y, za, 1.9, x - 1.1, x + 1.1, 32)]));
    }
    let seg = cfg.seg(48);
    out.push(cyl_x(y, za, 1.1, a - 4.6, b + 1.6, seg));
    // the drum rests on a cradle that rises from the floor
    out.push(cyl_x(y, za, 2.6, a + 2.4, b - 2.4, seg));
    out.push(bx(a + 2.8, b - 2.8, y - 1.2, y + 1.2, z - 0.4, za));
    let n = 6;
    out.extend((0..n).map(|k| a + 3.6 + (b - a - 7.2) * k as f64 / (n - 1) as f64).map(|x| cyl_x(y, za, 3.1, x - 0.5, x + 0.5, seg)));
    // spur wheel at the left end, the crank with its grip
    let spur = Gear { c: [0.0, 0.0], n: 12, a: 0.0 }.solid(cfg, 1.6).rotate(0.0, 0.0, -90.0);
    out.push(spur.translate(a - 1.6, y, za));
    out.push(hull(&[cyl_x(y, za, 1.2, a - 5.0, a - 3.6, 24), cyl_x(y - 4.4, za + 3.0, 1.0, a - 5.0, a - 3.6, 24)]));
    out.push(cyl_x(y - 4.4, za + 3.0, 0.9, a - 7.4, a - 3.6, 24));
    // counterweight on its rails against the rear wall, high up: the door is shut or half open
    let xc = 22.6;
    for x in [xc - 4.4, xc + 4.4] {
        out.push(bx(x - 0.8, x + 0.8, inn[3] - 2.0, inn[3] + 0.4, z - 0.4, W));
    }
    let yb = inn[3] + 0.4;
    out.push(hull(&[bx(xc - 3.8, xc + 3.8, yb - 4.4, yb, z + 14.0, z + 22.0), bx(xc - 3.8, xc + 3.8, yb - 0.3, yb, z + 9.6, z + 9.7)]));
    out.push(hull(&[bx(xc - 3.8, xc + 3.8, yb - 4.4, yb, z + 21.9, z + 22.0), bx(xc - 1.2, xc + 1.2, yb - 3.0, yb, z + 23.6, z + 23.7)]));
    out.push(chain(&[v(xc, yb - 1.4, z + 22.0), v(xc, yb - 1.4, W)], &[1.0], 16));
    // on the front wall: gauge, valve, the rule of the watch
    let wall = [
        gauge(cfg, 0.0, 0.0, z + 18.0, 2.6, 60.0),
        plate(cfg, -8.0, -3.4, z + 8.0, z + 15.0),
        plate(cfg, 3.4, 8.0, z + 8.0, z + 15.0),
        riser(cfg, 0.0, z + 2.0, z + 14.0),
        valve(cfg, v(0.0, -1.7, z + 8.4), 1.8, 1.2),
    ];
    out.push(inner(&union(&wall), "front", inn));
    out
}

fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W, 9.0, 6.0);
    let xm = (R[0] + R[1]) / 2.0;
    let mut more = Vec::new();
    // ridge crest: cogs that stand in a row
    more.push(bx(xm - 13.0, xm + 13.0, -1.0, 1.0, m.top() - 0.5, m.top() + 1.6));
    more.extend([-9.4, 0.0, 9.4].map(|x| Gear { c: [xm + x, m.top() + 4.2], n: 8, a: 22.5 }.solid(cfg, 1.8).translate(0.0, 0.7, 0.0)));
    more.extend([-13.0, 0.0, 13.0].map(|u| outer(&crate::kits::cog_house::dormer(cfg, u, m.eaves(), 8.0), "front", R)));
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

    /// The door meshes with the rack wherever it rolls, stays in the slot and passes through the shaft.
    #[test]
    fn door_rolls_on_the_rack() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let door = door(cfg);
            assert_eq!(door.decompose().len(), 1);
            let y = (SLOT[0] + SLOT[1] + THICK) / 2.0;
            let (rack, slot) = (rack(), slot(cfg));
            for k in 0..=20 {
                let t = 0.5 * k as f64;
                let at = door.rotate(0.0, 360.0 * t / TEETH as f64, 0.0).translate(SHUT + PI * t, y, AXIS);
                assert!((&at ^ &rack).volume() < 1e-6, "stuck after {t} teeth");
                assert!((&at - &slot).volume() < 1e-6, "leaves the slot after {t} teeth");
            }
            assert!((&door.translate(SHAFT, y, TOP) - &slot).volume() < 0.5 * door.volume());
        }
    }

    /// Shut, the door covers the opening down to its teeth; open, it leaves the passage free. The walls beside the slot hold.
    #[test]
    fn door_covers_the_opening() {
        let g = wheel();
        assert!(O[3] >= 36.0 && O[1] + O[3] < AXIS + g.tip());
        assert!(SHUT - (g.r() - 1.0) < O[0] - O[2] / 2.0 && SHUT + g.r() - 1.0 > O[0] + O[2] / 2.0);
        assert!(SHUT + PI * ROLL - g.tip() >= O[0] + O[2] / 2.0 - 0.05);
        assert!(E + SHUT - g.tip() - ROOM > 1.2 && E - SHUT - PI * ROLL - g.tip() - ROOM > 1.2);
        assert!(SHAFT + g.tip() + ROOM < R[1] - 2.0 && SHAFT - g.tip() - ROOM > R[0] + 2.0);
        assert!(O[1] + O[3] < TOP - 4.8 - 0.9, "the steps break into the arch");
    }
}
