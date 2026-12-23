"""Shared kit for the Coastal Fishing Village set (#251): shingle-beach base plate, whitewashed rubble
walls, a wall-hung net with cork floats, lobster pots, glass floats, a log pile and a rope coil.

Units mm, Z up, front = -Y. Builders that use the kit live in coastal.py."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from village.vkit_masonry import rubble_texture
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (FLOOR, T, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, face_len, on_face, opening_cut,
                          opening_dress, rod, shell)
from village.swamp_walks import _net

SH = FLOOR        # shingle plate top height (same as the shell floor, so doorways sit flush)


# ------------------------------------------------------------------ base
def shingle_plate(hx, hy, rng, keep_out, n=None):
    """Shingle-beach plate of half-size hx x hy (top at SH) strewn with flattened rounded pebbles,
    none of which touch keep_out (a Manifold). n: number of pebbles (default by area)."""
    parts = [bevel_plate(-hx, hx, -hy, hy, SH, 0.6)]
    n = int(hx * hy / 9.0) if n is None else n
    s = Manifold.sphere(1.0, config.seg(16))
    placed = 0
    for _ in range(n * 8):
        if placed >= n:
            break
        r = rng.uniform(0.9, 1.8) * fdm_pick(1.0, 1.2)
        x, y = rng.uniform(-hx + 1.2 + r, hx - 1.2 - r), rng.uniform(-hy + 1.2 + r, hy - 1.2 - r)
        p = s.scale((r, r * rng.uniform(0.6, 0.95), fdm_pick(0.55, 0.75))).rotate((0, 0, rng.uniform(0, 180)))
        p = p.translate((x, y, SH - 0.15))
        if (p ^ keep_out).is_empty():
            parts.append(p)
            placed += 1
    return U(parts)


# ------------------------------------------------------------------ walls
def rubble_walls(w, d, hw, faces, rng, t=T, floor=FLOOR):
    """Wall shell of outer size w x d and height hw with whitewashed rubble on all four faces and the
    openings of `faces` ({face: [opening dicts]}) cut and dressed with stone lintels and jambs."""
    s = shell(w, d, hw, t, floor)
    cuts, adds = [], []
    for face in ("front", "right", "back", "left"):
        ops = faces.get(face, [])
        L = face_len(face, w, d)
        lc = [opening_cut(o, t) for o in ops]
        grow = [box(*_grown(c)) for c in lc]
        adds.append(on_face(D(rubble_texture(L, 0.0, hw, rng), grow), face, w, d))
        adds += [on_face(opening_dress(o, "stone", t), face, w, d) for o in ops]
        cuts += [on_face(c, face, w, d) for c in lc]
    return U([D(s, cuts)] + adds)


def _grown(c, g=1.2):
    x0, y0, z0, x1, y1, z1 = c.bounding_box()
    return x0 - g, x1 + g, y0, y1, z0 - g, z1 + g


# ------------------------------------------------------------------ nets and floats
def wall_net(u0, u1, z0, z1, rng, floats=True):
    """Net hung on a wall in face-local coords (u along the face, y < 0 outward, wall face at y = 0):
    a mesh panel lying on the face from z0 up to a head rope on three pegs at z1, with cork floats
    strung along the head rope and a lead-line roll along the foot. Returns a Manifold to place with
    on_face()."""
    tn = fdm_min(0.8, 1.1)
    panel = _net(u0, u1, -tn / 2 + 0.15, z0, z1)
    rr = config.r_haft(0.5)
    head = cyl_x(-tn - rr + 0.3, z1 - 0.2, rr, u0 - 0.6, u1 + 0.6, config.seg(12))
    foot = cyl_x(-tn / 2 - 0.2, z0 + 0.6, fdm_pick(0.7, 0.8), u0, u1, config.seg(12))
    pegs = [cyl_y(u, z1 + 0.6, fdm_pick(0.6, 0.7), -tn - 2.2, 0.3, config.seg(12)) for u in (u0 - 0.3, (u0 + u1) / 2, u1 + 0.3)]
    parts = [panel, head, foot] + pegs
    if floats:
        s = Manifold.sphere(1.0, config.seg(16))
        for u in np.arange(u0 + 2.0, u1 - 1.5, 3.6):
            parts.append(s.scale((1.1, fdm_pick(0.9, 1.0), 0.8)).translate((u + rng.uniform(-0.3, 0.3), -tn - rr - 0.2, z1 - 0.9)))
    return U(parts)


def glass_float(x, y, z, r=1.6):
    """Glass float in its rope cage, resting on a surface at z."""
    rb = fdm_min(0.5, 0.6)
    ball = Manifold.sphere(r, config.seg(24)).translate((x, y, z + r - 0.15))
    cage = [cyl(x, y, z + r - 0.15 - rb / 2, r + 0.25, rb, config.seg(24)),
            cyl_x(y, z + r - 0.15, r + 0.25, x - rb / 2, x + rb / 2, config.seg(24)) - cyl_x(y, z + r - 0.15, r - 0.6, x - 1, x + 1)]
    knot = Manifold.sphere(fdm_pick(0.5, 0.6), config.seg(12)).translate((x, y, z + 2 * r - 0.1))
    return U([ball, knot] + cage)


# ------------------------------------------------------------------ lobster pots
def lobster_pot(L=8.0, W=5.6, H=5.0, rng=None):
    """Lobster pot (creel) at the origin, long axis along X, resting on z = 0: a plank base, a netted
    body under three bent-withy hoops with a rounded top, an entrance eye on each long side and a rope
    bridle on top. Solid, so it prints without support."""
    R = W / 2 - 0.35
    zc = H - R
    base = box(-L / 2, L / 2, -W / 2, W / 2, 0.0, fdm_pick(0.9, 1.1))
    core = Manifold.batch_hull([box(-L / 2 + 0.4, L / 2 - 0.4, -R, R, 0.5, zc),
                                cyl_x(0, zc, R, -L / 2 + 0.4, L / 2 - 0.4, config.seg(32))])
    hb = fdm_min(0.7, 1.0)
    hoops = []
    for xh in (-L / 2 + 0.5, 0.0, L / 2 - 0.5 - hb):
        xa = xh - (hb / 2 if xh == 0.0 else 0.0)
        ring = Manifold.batch_hull([box(xa, xa + hb, -R - 0.4, R + 0.4, 0.5, zc),
                                    cyl_x(0, zc, R + 0.4, xa, xa + hb, config.seg(32))])
        hoops.append(ring)
    eyes = []
    er = fdm_pick(1.1, 1.3)
    ew = fdm_min(0.6, 1.0)
    for sy in (-1, 1):
        for xe in (-L / 4, L / 4):
            y0, y1 = sorted((sy * (R - 0.3), sy * (R + 0.45)))
            eyes.append(cyl_y(xe, zc * 0.75, er + ew, y0, y1, config.seg(24)) - cyl_y(xe, zc * 0.75, er, y0 - 1, y1 + 1, config.seg(24)))
    mesh = []
    if not config.FDM:     # shallow mesh lines on the flat sides
        for xm in np.arange(-L / 2 + 1.6, L / 2 - 1.0, 1.4):
            for sy in (-1, 1):
                y0, y1 = sorted((sy * (R - 0.25), sy * (R + 1)))
                mesh.append(box(xm - 0.15, xm + 0.15, y0, y1, 1.4, zc - 0.4))
    rr = config.r_haft(0.45)
    bridle = rod((-L / 4, 0, H - 0.2), (L / 4, 0, H - 0.2), rr, config.seg(12))
    body = D(core, mesh) if mesh else core
    return U([base, body, bridle] + hoops + eyes)


def pot_stack(x, y, yaw=0.0, rng=None, z=SH):
    """Three lobster pots by a door: two side by side on the ground and one across them on top."""
    a = lobster_pot(8.0, 5.6, 5.0).translate((0, -2.9, 0))
    b = lobster_pot(8.0, 5.6, 5.0).translate((0, 2.9, 0))
    c = lobster_pot(7.6, 5.4, 4.8).rotate((0, 0, 90)).translate((0.4, 0, 5.0 - 0.15))
    return U([a, b, c]).rotate((0, 0, yaw)).translate((x, y, z - 0.1))


# ------------------------------------------------------------------ woodpile, rope
def log_pile(x0, x1, y0, y1, z, rows, rng):
    """Stacked logs along Y on a surface at z between x0..x1 (bonded rows, about 1.9 mm logs), on a
    core block so the pile is solid; end grain rings on resin."""
    r = 0.95
    parts = [box(x0 + 0.5, x1 - 0.5, y0 + 0.4, y1 - 0.4, z - 0.1, z + (rows - 1) * 1.7 + r)]
    for row in range(rows):
        zz = z + r + row * 1.7
        off = 0.0 if row % 2 == 0 else 0.95
        for xx in np.arange(x0 + r + off, x1 - r + 0.01, 1.9):
            parts.append(rod((xx, y0, zz), (xx, y1, zz), r * rng.uniform(0.9, 1.05), config.seg(12)))
    return U(parts)


def chopping_block(x, y, z, rng):
    """Chopping block with an axe buried in it."""
    hr = config.r_haft(0.5)
    parts = [cyl(x, y, z - 0.2, 2.2, 4.4, config.seg(32)),
             rod((x + 0.3, y, z + 4.0), (x + 4.2, y - 1.2, z + 6.6), hr, config.seg(12)),
             box(-0.9, 0.9, -0.3 * fdm_pick(1, 1.7), 0.3 * fdm_pick(1, 1.7), z + 3.0, z + 4.8).rotate((0, 0, -17)).translate((x, y, 0))]
    return U(parts)


def hanging_fish(x, y, z_top, L=5.6):
    """Split fish (kipper) hung head-down by the tail from a rod at z_top, flat in the XZ plane:
    a flat oval body tapering up to a forked tail that wraps the rod."""
    t = fdm_pick(0.8, 1.1)
    s = Manifold.sphere(1.0, config.seg(16))
    zb = z_top - L
    body = Manifold.batch_hull([s.scale((1.3, t / 2, 1.3)).translate((x, y, zb + 1.6)),
                                s.scale((0.9, t / 2, 0.9)).translate((x, y, zb + 1.0)),
                                s.scale((0.45, t / 2, 0.45)).translate((x, y, z_top - 1.4))])
    tail = Manifold.batch_hull([s.scale((0.4, t / 2, 0.4)).translate((x, y, z_top - 1.4)),
                                s.scale((0.5, t / 2, 0.4)).translate((x - 1.0, y, z_top + 0.2)),
                                s.scale((0.5, t / 2, 0.4)).translate((x + 1.0, y, z_top + 0.2))])
    return U([body, tail])
