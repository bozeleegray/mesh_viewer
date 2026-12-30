//! Lightning Tower (#1614), 2x2. Pieces: base, mast.
//!
//! The mast on the roof catches the lightning on its stacked copper rings; a bus bar leads it into the jars in the base.
use crate::geom::v;
use crate::kits::cog::{gauge, plate, street, Gear, GROUND};
use crate::kits::cog_house::{lamp, leaf, riser, vent, Head, Mansard, Storey, GEAR};
use crate::kits::cog_works::warning;
use crate::kits::infernal::{inner, iron_chain};
use crate::kits::underdark::{ball, filled, lathe, stool};
use crate::kits::village::{bx, chain, cyl_x, rod, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-20.4, 20.4, -12.6, 20.6];
const F: f64 = 3.4;
const W: f64 = 38.4;
/// Middle of the mast.
const C: [f64; 2] = [0.0, 4.0];
/// The storage jars: their x, their y, their radius.
const JARS: [f64; 5] = [-14.0, -7.0, 0.0, 7.0, 14.0];
const JY: f64 = 13.6;
const JR: f64 = 2.8;
/// Rings of the mast: how many, height of the first above the roof, their distance.
const RINGS: usize = 6;
const FIRST: f64 = 9.0;
const STEP: f64 = 8.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1614);
    filled(vec![("base", base(cfg, &mut rng)), ("mast", mast(cfg))])
}

/// Radius of the ring k and of the mast at it.
fn ring(k: usize) -> [f64; 2] {
    [10.6 - 1.2 * k as f64, 4.4 - 0.4 * k as f64]
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    // the jars show through the wide window
    front.door(cfg, [-10.4, F, 12.0, 30.2], Head::Cut).window(cfg, [7.4, 10.0, 15.0, 17.6], Head::Flat, false);
    front.add([warning(cfg, 7.4, 29.6, 3.4, 0)]);
    back.add([plate(cfg, -8.0, 8.0, 10.0, 24.0), warning(cfg, 0.0, 11.4, 6.2, 0)]);
    back.porthole(cfg, -13.0, 27.0, 3.6).porthole(cfg, 13.0, 27.0, 3.6);
    back.add([riser(cfg, -10.4, 7.6, 20.0), riser(cfg, 10.4, 7.6, 20.0), gauge(cfg, 0.0, -0.4, 28.4, 2.6, 130.0)]);
    left.porthole(cfg, -7.4, 21.0, 4.2);
    left.add([warning(cfg, 5.0, 12.0, 6.4, 1), riser(cfg, 13.0, 7.6, 34.0), plate(cfg, -11.8, -3.0, 7.4, 13.4), Gear { c: [5.0, 29.8], n: 8, a: 0.0 }.solid(cfg, GEAR)]);
    // right: the spring that turns the switch drum, and the earth line
    let big = Gear { c: [-5.0, 24.0], n: 16, a: 0.0 };
    right.add([big.solid(cfg, GEAR), big.next(-60.0, 8, 0.4).solid(cfg, GEAR), warning(cfg, 8.2, 24.0, 4.4, 2), riser(cfg, 11.6, 7.6, 22.0)]);

    let fit = &union(&switch_room(cfg, inn)) ^ &s.space();
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 2.0, 2.0, &[], &keep, rng)];
    out.push(bx(-18.0, -2.8, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, F - 0.4));
    // sign on its post in the street, posts with a chain round the live corner
    out.push(sign_post(cfg).translate(20.4, -20.6, GROUND));
    let posts = [[1.4, -21.0], [7.6, -21.0], [13.8, -21.0]];
    for [x, y] in posts {
        out.push(lathe(cfg, &[[0.0, -0.4], [1.5, -0.4], [1.5, 0.6], [0.9, 1.3], [0.9, 6.6], [0.0, 6.6]], x, y, GROUND, 24));
        out.push(ball(cfg, x, y, GROUND + 7.2, 1.3, [1.0; 3], 20));
    }
    for p in posts.windows(2) {
        out.push(iron_chain(cfg, v(p[0][0], p[0][1], GROUND + 6.0), v(p[1][0], p[1][1], GROUND + 6.0), 1.4, None));
    }
    out.push(lamp(cfg, -21.0, -20.8, 26.0));
    out.push(vent(cfg, -10.4, -21.6, 0.0));
    &union(&out) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0)
}

/// Post with a large warning sign, on the origin, 17 high.
fn sign_post(cfg: &Cfg) -> Manifold {
    let board = warning(cfg, 0.0, 9.0, 4.2, 0);
    union(&[board, bx(-0.9, 0.9, 0.0, 1.6, -0.4, 15.0), bx(-2.6, 2.6, 0.0, 1.2, 9.4, 11.0), lathe(cfg, &[[0.0, -0.4], [2.2, -0.4], [2.2, 0.7], [1.2, 1.7], [0.0, 1.7]], 0.0, 0.8, 0.0, 28)])
}

fn switch_room(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F;
    // the jars on their stand, each with a copper foil, a cap and a ball under the bus bar; sparks inside
    let mut out = vec![bx(-18.0, 18.0, JY - 3.6, inn[3] + 0.4, z - 0.4, z + 2.6), bx(-18.0, 18.0, JY - 3.9, JY - 3.0, z + 1.6, z + 3.2)];
    let zj = z + 2.6;
    let zb = zj + 21.6;
    for (k, x) in JARS.into_iter().enumerate() {
        let r = JR;
        let prof = [[0.0, -0.4], [r + 0.3, -0.4], [r + 0.3, 5.6], [r, 5.9], [r, 12.6], [r - 0.7, 13.8], [r + 0.2, 14.7], [r + 0.2, 15.6], [1.3, 17.0], [1.3, 21.6], [0.0, 21.6]];
        out.push(lathe(cfg, &prof, x, JY, zj, 40));
        out.push(ball(cfg, x, JY, zb - 1.6, 1.9, [1.0; 3], 24));
        // the captured bolt
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let y = JY - r + 0.1;
        out.push(chain(&[v(x + 0.9 * s, y, zj + 12.0), v(x - 0.8 * s, y - 0.1, zj + 10.2), v(x + 0.6 * s, y - 0.1, zj + 9.2), v(x - 0.5 * s, y, zj + 6.6)], &[cfg.pick(0.38, 0.55)], 12));
    }
    out.push(cyl_x(JY, zb, 1.2, inn[0] - 0.8, inn[1] + 0.8, cfg.seg(24)));
    // to the mast: an insulator below the ceiling
    out.push(lathe(cfg, &[[0.0, -0.6], [1.4, -0.6], [1.4, 1.0], [2.8, 2.4], [2.8, 3.0], [1.6, 3.4], [1.6, 4.4], [2.6, 5.4], [2.6, 9.0], [0.0, 9.0]], 0.0, JY, zb, 32));
    // switchboard on the left wall: three knife switches, a gauge
    let mut board = vec![plate(cfg, -7.4, 3.4, z + 8.0, z + 24.0)];
    for (k, u) in [-5.4, -2.0, 1.4].into_iter().enumerate() {
        let up = [38.0_f64, 38.0, -30.0][k].to_radians();
        let (a, b) = (z + 12.6, z + 18.0);
        board.extend([bx(u - 0.9, u + 0.9, -1.5, 0.0, a - 0.9, a + 0.9), bx(u - 0.9, u + 0.9, -1.5, 0.0, b - 0.8, b + 0.8)]);
        let tip = v(u, -1.0 - 5.4 * up.cos() * 0.7, a + 5.4 * up.sin());
        board.push(chain(&[v(u, -1.0, a), tip], &[cfg.pick(0.65, 0.75)], 12));
        board.push(ball(cfg, tip[0], tip[1], tip[2], 1.05, [1.0; 3], 16));
    }
    board.push(gauge(cfg, -2.0, -0.4, z + 21.8, 1.9, 40.0));
    out.push(inner(&union(&board), "left", inn));
    // the glass-footed stool of the keeper, the leaf of the door, a rack of spare rods
    out.push(stool(cfg, -9.6, 3.4, z, 5.6, 1.9));
    out.push(inner(&leaf(cfg, 11.0, 29.0, Head::Cut).translate(8.4, 0.0, z - 0.2), "right", inn));
    for (k, x) in [4.0, 6.8, 9.6].into_iter().enumerate() {
        out.push(rod(v(x, inn[2] + 3.2, z - 0.2), v(x, inn[2] + 0.2, z + 5.6 + 0.8 * k as f64), 0.9, 16));
        out.push(ball(cfg, x, inn[2] + 0.4, z + 5.6 + 0.8 * k as f64, 1.4, [1.0; 3], 20));
    }
    out
}

/// Roof and mast: insulator, six rings on a shaft that tapers, the great ball with its points, three bolts that hold on to it.
fn mast(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W, 10.0, 9.6);
    let zt = m.top();
    let seg = 64;
    let top = FIRST + STEP * (RINGS - 1) as f64;
    let mut out = vec![lathe(cfg, &[[0.0, -2.0], [9.4, -2.0], [9.4, 0.8], [7.6, 2.6], [5.4, 2.6], [ring(0)[1], 4.0], [ring(RINGS - 1)[1], top], [1.9, top + 3.0], [1.9, top + 10.0], [0.0, top + 10.0]], 0.0, 0.0, 0.0, 64)];
    for k in 0..RINGS {
        let [r, q] = ring(k);
        let z = FIRST + STEP * k as f64;
        // the cup below the ring rises at 45 degrees
        out.push(lathe(cfg, &[[0.0, z - r + q - 0.4], [q - 0.2, z - r + q - 0.4], [r, z - 0.6], [r, z + 0.4], [q + 1.4, z + 0.9], [q - 0.2, z + 2.2], [0.0, z + 2.2]], 0.0, 0.0, 0.0, seg));
        out.push(torus(r, cfg.pick(1.0, 1.1), 16, cfg.seg(80)).translate(0.0, 0.0, z));
    }
    let zb = top + 13.4;
    out.push(ball(cfg, 0.0, 0.0, zb, 5.2, [1.0; 3], 64));
    out.push(torus(5.2, cfg.pick(0.5, 0.65), 12, cfg.seg(64)).translate(0.0, 0.0, zb));
    out.push(lathe(cfg, &[[0.0, 4.6], [2.0, 4.6], [1.2, 6.2], [cfg.pick(0.35, 0.55), 12.6], [0.0, 12.6]], 0.0, 0.0, zb, 32));
    out.extend([45.0, 165.0, 285.0].map(|a| chain(&[v(3.4, 0.0, zb + 3.0), v(6.6, 0.0, zb + 6.4)], &[0.9, cfg.pick(0.4, 0.55)], 16).rotate(0.0, 0.0, a)));
    // bolts: each starts in the ball and strikes a ring, with a side branch in the air
    for (k, (a, side)) in [(-70.0, 1.0), (55.0, -1.0), (178.0, 1.0)].into_iter().enumerate() {
        let hit = 1 + k;
        let z = FIRST + STEP * hit as f64;
        let r = ring(hit)[0];
        let d = (zb - z) / 5.0;
        let p = [
            v(4.6, 0.0, zb - 1.0),
            v(10.6, 1.6 * side, zb - 0.9 * d),
            v(8.4, -1.4 * side, zb - 1.8 * d),
            v(14.0, 1.8 * side, zb - 3.0 * d),
            v(11.4, -0.8 * side, zb - 3.9 * d),
            v(r, 0.0, z),
        ];
        let q = cfg.pick(0.85, 1.0);
        let thin = cfg.pick(0.5, 0.65);
        let bolt = union(&[chain(&p, &[q + 0.3, q, q, q, q, q + 0.2], 12), chain(&[p[3], v(17.4, 4.6 * side, zb - 3.4 * d), v(16.6, 6.6 * side, zb - 4.3 * d)], &[q, 0.8 * q, thin], 12)]);
        out.push(bolt.rotate(0.0, 0.0, a));
    }
    let rod_up = union(&out).translate(C[0], C[1], zt);
    // copper stays from the insulator to the corners of the roof
    let mut more = vec![rod_up];
    for (x, y) in [(-11.0, -4.6), (11.0, -4.6), (-11.0, 12.6), (11.0, 12.6)] {
        more.push(lathe(cfg, &[[0.0, -1.0], [1.7, -1.0], [1.7, 0.6], [1.1, 1.2], [1.1, 3.0], [0.0, 3.0]], x, y, zt, 24));
        more.push(ball(cfg, x, y, zt + 3.4, 1.4, [1.0; 3], 20));
    }
    m.solid(cfg, &more)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::cog_house::SEAT;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The rings stand clear above each other, the bolts stay on the plate.
    #[test]
    fn rings_are_stacked() {
        for k in 1..RINGS {
            let [r, q] = ring(k);
            assert!(STEP - (r - q) - 0.4 > 0.9, "the cup of ring {k} reaches the one below");
        }
        let far = 17.4_f64.hypot(4.6) + 1.0;
        assert!([C[0] + far, -C[0] + far, C[1] + far, far - C[1]].iter().all(|d| *d < 25.2), "a bolt leaves the plate");
    }

    /// The row of jars stands free, and what leads to the mast ends below the roof.
    #[test]
    fn jars_have_room() {
        assert!(JARS.windows(2).all(|p| p[1] - p[0] > 2.0 * (JR + 0.3) + 0.6));
        assert!(JARS[4] + JR + 0.3 < R[1] - 2.4 && JY + JR + 0.3 < R[3] - 2.4);
        assert!(F + 2.6 + 21.6 + 3.4 < W - SEAT - 0.4);
    }
}
