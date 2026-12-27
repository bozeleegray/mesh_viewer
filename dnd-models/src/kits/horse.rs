//! Body, legs and tail root of a horse (`detailed/horse.py`): so far what the Centaur uses (no neck or head).
use crate::geom::{rot, v, M3, UP, V3};
use crate::sdf::{add, Cone, Ellipsoid, Op, Sphere};

/// Columns with the last along z and the first level.
fn along(z: V3) -> M3 {
    let z = z.unit();
    let x = UP.cross(z).unit();
    M3([x, z.cross(x), z])
}

/// Cones from point to point; the first joint is blended a little wider.
fn run(ops: &mut Vec<Op>, pts: [V3; 2], r: [f64; 2], k: f64) {
    ops.push(add(Cone(pts[0], pts[1], r[0], r[1]), k * 1.3));
}

/// Hoof with the middle of its sole at c, pointing along the level direction f.
fn hoof(ops: &mut Vec<Op>, c: V3, f: V3, r: f64) {
    let top = c + UP * (1.25 * r) - f * (0.25 * r);
    ops.push(add(Cone(c + UP * (0.35 * r) + f * (0.12 * r), top, 1.12 * r, 0.82 * r), 0.12));
    ops.push(add(Ellipsoid(c + UP * (0.3 * r) + f * (0.1 * r), v(1.15 * r, 1.2 * r, 0.32 * r), M3::ID), 0.15));
    ops.push(add(Ellipsoid(top - UP * 0.05, v(0.92 * r, 0.92 * r, 0.25 * r), M3::ID), 0.12));
    // coronet
}

/// Headless horse on the ground z = g, moved by y0 along Y and scaled by s; the foreleg on the side `raised` (1 left, -1
/// right) is lifted. Also returns the root of the tail.
pub fn horse_ops(g: f64, raised: f64, s: f64, y0: f64) -> (Vec<Op>, V3) {
    let at = |x: f64, y: f64, z: f64| v(x * s, y0 + y * s, g + z * s);
    let ell = |c: V3, r: V3, m: M3, k: f64| add(Ellipsoid(c, r * s, m), k);
    let mut ops = vec![
        ell(at(0.0, 0.5, 15.2), v(4.1, 9.0, 4.4), M3::ID, 0.0),   // barrel
        ell(at(0.0, -7.6, 15.0), v(3.7, 3.6, 4.6), M3::ID, 1.6),  // deep chest
        ell(at(0.0, -10.0, 15.6), v(2.4, 1.6, 2.8), M3::ID, 1.2), // point of the chest
        ell(at(0.0, 7.6, 16.6), v(4.3, 4.8, 4.4), M3::ID, 1.4),   // hindquarters
        ell(at(0.0, 9.6, 18.5), v(3.0, 2.8, 1.8), M3::ID, 1.0),   // croup
        ell(at(0.0, -5.8, 19.0), v(1.8, 3.4, 1.8), M3::ID, 1.2),  // withers
        ell(at(0.0, 1.0, 11.2), v(3.0, 6.0, 1.5), M3::ID, 1.2),   // belly
    ];
    for sx in [-1.0, 1.0] {
        ops.push(ell(at(sx * 2.4, -6.6, 15.6), v(1.6, 2.6, 3.8), rot(-25.0, 0.0, 0.0), 1.0)); // shoulder
        ops.push(ell(at(sx * 2.7, 8.2, 14.6), v(1.7, 3.2, 3.8), rot(18.0, 0.0, 0.0), 1.0));
        // haunch
    }
    let fwd = v(0.0, -1.0, 0.0);
    for sx in [-1.0, 1.0] {
        let x = sx * 2.3;
        let lifted = raised == sx;
        let elbow = at(x * 1.08, -7.4, 11.4);
        let (knee, fetlock) = if lifted { (at(x, -11.0, 9.6), at(x, -10.0, 5.2)) } else { (at(x, -7.8, 6.3), at(x, -8.0, 1.75)) };
        // forearm muscle
        ops.push(ell(elbow + (knee - elbow) * 0.3, v(1.25, 1.35, 2.4), along(knee - elbow), 0.6));
        run(&mut ops, [elbow, knee], [1.25 * s, 0.82 * s], 0.5);
        ops.push(ell(knee, v(0.85, 0.9, 0.95), M3::ID, 0.25));
        run(&mut ops, [knee, fetlock], [0.68 * s, 0.62 * s], 0.25);
        ops.push(add(Sphere(fetlock, 0.8 * s), 0.25));
        if lifted {
            let c = fetlock + v(0.0, -0.9, -1.4) * s;
            let f = (c - fetlock).unit();
            run(&mut ops, [fetlock, c - f * 0.4 * s], [0.66 * s, 0.6 * s], 0.2);
            ops.push(add(Cone(c - f * 0.1, c - f * (1.2 * s), 1.05 * s, 0.82 * s), 0.12));
        } else {
            run(&mut ops, [fetlock, at(x, -8.35, 1.25)], [0.66 * s, 0.62 * s], 0.2); // pastern
            hoof(&mut ops, at(x, -8.7, 0.0), fwd, s);
        }
        let x = sx * 2.5;
        let (hock, fetlock) = (at(x, 10.4, 6.6), at(x, 9.6, 1.75));
        ops.push(ell(at(sx * 2.8, 7.4, 12.6), v(1.7, 2.6, 3.0), rot(-20.0, 0.0, 0.0), 0.9)); // thigh
        run(&mut ops, [at(x * 1.12, 4.8, 12.4), hock], [1.45 * s, 0.85 * s], 0.6);
        ops.push(ell(hock + v(0.0, 0.25, 0.1) * s, v(0.8, 1.05, 0.95), M3::ID, 0.25));
        run(&mut ops, [hock, fetlock], [0.72 * s, 0.62 * s], 0.25);
        ops.push(add(Sphere(fetlock, 0.8 * s), 0.25));
        run(&mut ops, [fetlock, at(x, 9.2, 1.25)], [0.66 * s, 0.62 * s], 0.2);
        hoof(&mut ops, at(x, 9.0, 0.0), fwd, s);
    }
    let dock = at(0.0, 11.6, 18.4) + v(0.0, 0.8, -0.4) * s;
    ops.push(add(Cone(at(0.0, 10.4, 18.8), dock, s, 0.75 * s), 0.4));
    (ops, dock)
}
