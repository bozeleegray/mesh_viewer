"""Infernal Citadel (#229), batch 4: where the citadel makes its weapons, its engines and its bargains.

  hell_hell_forge       Soul Forge (#240, 3x2): a furnace in the shape of a horned head, whose mouth pours lava into a
                        casting channel; giant anvil under a chain hoist; the roof lifts off.
  hell_war_machine      War Machine Yard (#241, 3x3): armored war wagon on two trackways over an inspection pit, gantry,
                        fuel tanks, pipe rack and workbench. The wagon is a piece of its own.
  hell_contract_office  Contract Archive (#242, 2x2): tall desk with scale and seals, scroll cases up to the roof, queue rail
                        and waiting bench, vault door; the roof lifts off and carries a balance.

Shared parts come from `hell_kit.py` and `hell_punishment.py`. Face-local frame: x along the face, y = 0 on the surface with
-y outward, z up. Units mm, Z up, front = -Y."""
import functools
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Box, Cone, Ellipsoid, field_from_ops
from village.hell_citadel import _rack
from village.hell_kit import (PH, basalt_face, basalt_joints, basalt_plate, bone, chain, chained_figure, crack, extrude, fang, flame,
                              glyph, hook, horn, horned_merlon, jag, lava_plate, lava_pool, mark, rect, skull, spike)
from village.hell_life import imp
from village.hell_punishment import (TIP, bones, claw, edge_irons, frieze, hip_cover, inner, maw, outer, slab_floor, slit,
                                     soul_face, tool_board, torch, wall_joints, wraith)
from village.hell_towers import horned_mask
from village.ud_deepworks import frustum, hull, inset, seat_hole
from village.ud_kit import ball, lathe, polar, turn
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod
from village.vkit_organic import chain as limb

FACES = ("front", "back", "left", "right")
AROUND = (("from SE", -35.0), ("from SW", 35.0), ("from NW", 145.0), ("from NE", -145.0))       # interior sheets: every wall
FLAT = lambda m: m.rotate((-90, 0, 0))             # lays a face-local relief on its back: (x, 0, z) -> (x, z, 0), relief up


# ------------------------------------------------------------------ ironwork shared by the three
def cog(R, y0, y1, n=12, hub=0.3, spokes=6, w=None):
    """Gear wheel in the face plane, centred on (0, 0): toothed rim, spokes, hub with a pin."""
    w = w or max(0.2 * R, fdm_pick(1.0, 1.2))
    d = fdm_pick(1.3, 1.5)
    m = [cyl_y(0, 0, R, y0, y1, 48) - cyl_y(0, 0, R - w, y0 - 9, y1 + 9, 48), cyl_y(0, 0, R * hub, y0 - 0.4, y1, 24), cyl_y(0, 0, max(R * hub * 0.45, 0.6), y0 - 1.1, y1, 14)]
    t = math.pi * R / n
    for k in range(n):
        m.append(hull([(s * a, y, z) for s in (-1, 1) for y in (y0, y1) for a, z in ((t * 0.62, R - 0.5), (t * 0.36, R + d))]).rotate((0, 360.0 * k / n, 0)))
    b = max(0.13 * R, fdm_pick(0.45, 0.6))
    m += [box(-b, b, y0 + 0.2, y1, 0, R - w * 0.5).rotate((0, 360.0 * k / spokes + 15, 0)) for k in range(spokes)]
    return U(m)


def disc(p, d, r, t):
    """Flat round plate at p, thickness t along the unit vector d, centred."""
    d = np.asarray(d, float) / np.linalg.norm(d)
    p = np.asarray(p, float)
    return rod(p - d * t / 2, p + d * t / 2, r, 20)


def pipe(pts, r, every=9.0):
    """Riveted pipe through pts with a flange at each end and about every `every` mm."""
    P = [np.asarray(p, float) for p in pts]
    m = [limb([tuple(p) for p in P], r, 16)]
    f, t = r + fdm_pick(0.5, 0.6), fdm_pick(0.9, 1.1)
    for a, b in zip(P[:-1], P[1:]):
        L = np.linalg.norm(b - a)
        d = (b - a) / L
        n = max(1, int(L / every))
        m += [disc(a + d * L * (k + 0.5) / n, d, f, t) for k in range(n)]
    return U(m)


def handwheel(x, y, z, R=2.6):
    """Valve wheel facing -y on a short stem that starts at y."""
    r = fdm_pick(0.45, 0.6)
    ring = cyl_y(0, 0, R, -2.4, -2.4 + 2 * r, 28) - cyl_y(0, 0, R - 2 * r, -9, 9, 24)
    return U([ring, cyl_y(0, 0, 0.8, -2.8, 0.4, 14)] + [rod((0, -2.4 + r, 0), ((R - r) * math.cos(a), -2.4 + r, (R - r) * math.sin(a)), r, 10) for a in (0.4, 2.5, 4.6)]).translate((x, y, z))


def fire_grate(u, z0, w, h, rng):
    """Barred furnace vent in a face: recess with a fire in it behind a riveted frame. Returns (solid, cutter)."""
    r = fdm_pick(0.55, 0.65)
    c = pointed_shape(u, z0, w, h, -9, 1.5)
    f = [D(U([pointed_shape(u, z0 - 1.3, w, h + 1.3, -1.1, 0.6, grow=1.5)]), [c])]
    f += [ball(u + s * (w / 2 + 0.75), -1.1, z0 + z, 0.6, seg=10) for s in (-1, 1) for z in (0.4, 3.2)]
    f += [flame(u + a * w / 3.2, 1.1, z0 - 0.4, h * b, 0.95, rng, 3) ^ box(-99, 99, -0.5, 2.2, z0 - 0.6, z0 + h) for a, b in ((-1, 0.55), (0, 0.85), (1, 0.6))]
    f += [cyl(u + a * w / 4, -0.5, z0 - 0.5, r, h * (0.98 if a == 0 else 0.88), 12) for a in (-1, 0, 1)]
    return U(f), c


def shell(r, ZW, rng, door, wins=(), grates=(), clear=None, claws=(), k0=0, plate=(37.9, 25.2)):
    """Walls of a hall in the manner of the Soul Prison: cracked lava plate, basalt faces, fanged door (u, w, h), barred windows
    (face, u, z0, w, h), fire grates (same), claw buttresses (face, u, height), band of marks, riveted corners. clear: {face: solids
    kept free of basalt}. Returns (solids that the openings cut, cutters, solids added after the cut)."""
    inn = inset(r, 3.0)
    m = [lava_plate(*plate, rng, keep=box(*r, 0, 9)), box(*r, 0, ZW)]
    cut = seat_hole(inn, PH, ZW, 1.7) + [slab_floor(inn, rng), wall_joints(inn, PH, ZW - 2.5, rng)]
    fc = {f: list((clear or {}).get(f, ())) for f in FACES}
    u, w, h = door
    a, c = maw(w, h, 3.0, horns=False, u=u)
    ins = [outer(a, "front", r)]
    cut.append(outer(c, "front", r))
    fc["front"].append(pointed_shape(u, PH - 1, w, h + 1, -9, 9, grow=2.6))
    for f, u, z0, w, h in wins:
        a, c = slit(u, z0, w, h)
        ins.append(outer(a, f, r))
        cut.append(outer(c, f, r))
        fc[f] += [pointed_shape(u, z0, w, h, -9, 9, grow=2.2), box(u - w / 2 - 1.7, u + w / 2 + 1.7, -9, 9, z0 - 3.0, z0 + 0.1)]
    for f, u, z0, w, h in grates:
        a, c = fire_grate(u, z0, w, h, rng)
        ins.append(outer(a, f, r))
        cut.append(outer(c, f, r))
        fc[f].append(pointed_shape(u, z0 - 1.2, w, h + 1.2, -9, 9, grow=1.4))
    for i, f in enumerate(FACES):
        L = r[1] - r[0] if f in ("front", "back") else r[3] - r[2]
        m += [outer(basalt_face(L, PH, ZW - 7.0, rng, cuts=fc[f]), f, r), outer(frieze(L, ZW - 6.65, rng, k0 + 5 * i), f, r)]
    m += [outer(claw(h).translate((u, 0, 0)), f, r) for f, u, h in claws] + [edge_irons(r, PH - 0.3, ZW - 0.02)]
    return m, cut, ins


# ------------------------------------------------------------------ Soul Forge
@functools.lru_cache(maxsize=None)
def _furnace_head(quality, fdm):
    """The furnace: a devil's head 20 mm wide against a wall (y = 0), chin on the floor (z = 0), a cave of a mouth."""
    E, C = Ellipsoid, Cone
    ops = [("add", E((0, -3.2, 20.5), (9.4, 7.6, 8.6)), 0.0), ("add", Box((0, -2.6, 11.0), (8.8, 5.2, 9.0), 3.0), 2.0)]
    for s in (-1, 1):
        ops += [("add", E((s * 7.2, -5.6, 14.6), (3.0, 3.4, 3.0)), 1.5), ("add", C((s * 0.6, -10.2, 18.6), (s * 8.0, -7.4, 23.0), 1.5, 1.7), 0.8),
                ("add", C((s * 7.6, -5.4, 12.0), (0, -10.4, 13.2), 1.9, 2.1), 1.0), ("add", C((s * 8.6, -2.5, 19.0), (s * 12.0, -1.8, 21.6), 2.0, 0.8), 0.8)]
    ops += [("add", C((0, -10.2, 19.0), (0, -12.4, 14.8), 1.2, 1.9), 1.0)]
    for s in (-1, 1):
        ops += [("sub", E((s * 1.0, -14.0, 14.4), (0.62, 1.1, 0.75)), 0.2), ("sub", E((s * 4.3, -10.2, 18.0), (2.2, 2.6, 1.35)), 0.3),
                ("add", E((s * 4.2, -8.0, 18.0), (1.0, 1.0, 1.4)), 0.1)]
    ops += [("sub", E((0, -8.0, 6.4), (6.7, 7.4, 6.0)), 0.6), ("sub", Box((0, -8.4, 5.0), (6.2, 7.2, 2.2), 1.2), 0.5),
            ("add", Box((0, -6.6, 1.4), (8.0, 6.0, 2.0), 1.2), 0.8), ("add", C((-6.4, -11.4, 2.4), (6.4, -11.4, 2.4), 1.7, 1.7), 0.8), ("sub", C((0, -4.0, 5.0), (0, -15.0, 4.0), 1.8, 1.8), 0.3)]
    for s in (-1, 1):                               # folds from the nose to the jaw
        ops += [("add", C((s * 2.4, -11.4, 15.6), (s * 8.6, -7.0, 10.0), 0.8, 0.9), 0.5), ("add", C((s * 8.6, -7.0, 10.0), (s * 7.8, -8.4, 3.0), 0.9, 1.4), 0.8)]
    return field_from_ops(ops, config.vox(0.28), pad=0.8).to_manifold() ^ box(-20, 20, -30, 0.7, -0.4, 60)


def furnace(ZT, rng):
    """Furnace head with horns, teeth, the fire in its mouth, a lava tongue over the lip and a hood up to ZT. Face-local."""
    m = [_furnace_head(config.QUALITY, config.FDM)]
    for s in (-1, 1):
        m.append(horn([(s * 7.4, -4.0, 23.4), (s * 11.6, -5.4, 25.2), (s * 14.4, -6.6, 29.6), (s * 13.2, -7.4, 35.4)], 2.7, TIP(), rings=6, seg=18))
        for x, L in ((5.6, 3.6), (3.4, 2.8), (1.3, 2.2)):
            m.append(fang(s * x, -10.4 + 0.62 * x, 12.0, L, 1.05))
        m += [fang(s * 5.6, -11.2, 3.6, 4.8, 1.15, up=True), fang(s * 3.4, -12.0, 3.6, 3.0, 0.95, up=True)]
        m += [flame(s * 3.4, -4.6, 2.6, 5.4, 1.5, rng, 4)]
    m += [flame(0, -3.6, 2.6, 7.6, 1.9, rng, 5)]
    # lava tongue: over the lip and down
    m += [limb([(0, -4.0, 3.6), (0, -9.0, 3.9), (0, -12.6, 4.0), (0, -14.1, 2.6), (0, -14.5, -0.2)], [1.7, 1.7, 1.6, 1.4, 1.7], 18)]
    m += [ball(0, -14.7, 0.4, 2.2, (1.1, 0.9, 0.5), 18)]
    # iron circlet with a mark, and the hood
    m += [mark(3, 2.6, -0.7, 2.4).rotate((-29, 0, 0)).translate((0, -9.6, 25.2))]
    m += [hull([(s * a, y, z) for s in (-1, 1) for a, y, z in ((7.4, 0.5, 24.0), (7.4, -5.0, 24.0), (4.6, 0.5, ZT), (4.6, -3.4, ZT))])]
    at = lambda z: (7.4 - 2.8 * (z - 24.0) / (ZT - 24.0), -5.0 + 1.6 * (z - 24.0) / (ZT - 24.0))
    for z in np.arange(29.5, ZT - 1.0, 5.0):
        a, y = at(z)
        m += [box(-a - 0.6, a + 0.6, y - 0.6, 0.5, z, z + 1.5)] + [ball(q * a, y - 0.6, z + 0.75, 0.62, seg=10) for q in (-0.75, 0, 0.75)]
    return U(m)


def anvil(rng):
    """Giant anvil, long axis along x, horn to -x, its face 13 mm above the floor (z = 0), with a half-made greatsword on it."""
    m = [frustum((-6.6, 6.6, -5.0, 5.0), -0.3, (-6.0, 6.0, -4.4, 4.4), 2.4), frustum((-5.4, 5.4, -4.0, 4.0), 2.3, (-3.6, 3.6, -2.7, 2.7), 5.4),
         frustum((-3.6, 3.6, -2.7, 2.7), 5.39, (-8.4, 8.4, -3.8, 3.8), 10.4), box(-8.4, 8.4, -3.8, 3.8, 10.39, 13.0)]
    m += [horn([(-7.4, 0, 11.0), (-11.0, 0, 11.2), (-14.6, 0, 12.0)], 2.6, 0.9, seg=20) ^ box(-20, 0, -9, 9, 0, 13.0)]
    m += [hook([(i * 5.2, j * 3.8, 2.4), (i * 6.8, j * 5.4, 2.6), (i * 7.0, j * 5.8, -0.3)], 1.2, 0.8, 7, 12) for i in (-1, 1) for j in (-1, 1)]
    for s in (0, 180):
        m.append(mark(2, 1.9, -4.5, -2.0, ring=False).translate((0, 0, 7.8)).rotate((0, 0, s)))
        m += [ball(q, -3.8, 11.7, 0.62, seg=10).rotate((0, 0, s)) for q in (-7.0, -3.5, 0, 3.5, 7.0)]
    # greatsword: finished towards +x, still a raw bar with a ragged end towards -x
    t = 1.7
    b = [hull([(x, s * a, z) for s in (-1, 1) for x, a, z in ((-9.0, 2.5, 0), (-9.0, 2.5, 0.7), (7.6, 2.9, 0), (7.6, 2.9, 0.7))] + [(-9.0, 0, t), (7.6, 0, t)])]
    b += [hull([(-8.9, y - 0.75, 0), (-8.9, y + 0.75, 0), (-8.9, y - 0.75, 1.2), (-8.9, y + 0.75, 1.2), (-8.9 - q, y - 0.4, 0), (-8.9 - q, y + 0.4, 0), (-8.9 - q, y, 1.0)]) for y, q in ((-1.7, 1.8), (-0.3, 3.6), (1.4, 2.6))]
    b += [hull([(7.5, s * a, z) for s in (-1, 1) for a, z in ((2.9, 0), (2.9, 1.2))] + [(9.4, s * a, z) for s in (-1, 1) for a, z in ((4.2, 0.2), (4.2, 1.6), (2.0, 0), (2.0, 1.9))]), rod((9.0, 0, 0.95), (14.6, 0, 0.95), 0.95, 14)]
    b += [FLAT(glyph(k, 2.2, 2.6, -1.9, -0.6, fdm_pick(0.7, 1.05))).rotate((0, 0, -90)).translate((x, 0.0, 0)) for k, x in ((3, 5.6), (0, 2.0), (6, -1.6))]
    m.append(U(b).rotate((0, 0, 7)).translate((1.6, 0.2, 12.95)))
    return U(m)


def jib_hoist(z, reach, drop):
    """Chain hoist on a wall bracket (face-local): claw-ended arm at height z reaching `reach` out, a pulley, a double chain and a
    block with a hook and tongs `drop` below the arm."""
    r = fdm_pick(0.6, 0.72)
    y = -reach + 2.6
    m = [box(-2.2, 2.2, -1.3, 0.5, z - 16.0, z + 3.0)] + [ball(s * 1.4, -1.3, q, 0.65, seg=10) for s in (-1, 1) for q in (z - 14.8, z - 9.6, z - 4.4, z + 1.8)]
    m += [hull([(s * a, b, q) for s in (-1, 1) for a, b, q in ((1.3, 0.3, z - 2.0), (1.3, 0.3, z + 1.6), (1.0, -reach, z - 0.6), (1.0, -reach, z + 1.3))])]
    m += [hull([(s * 0.9, b, q) for s in (-1, 1) for b, q in ((0.2, z - 15.0), (0.2, z - 12.4), (-11.6, z - 1.0), (-9.4, z - 1.0))])]
    m += [horn([(0, -reach + 0.6, z + 0.4), (0, -reach - 1.6, z + 1.4), (0, -reach - 1.8, z + 4.6)], 1.2, TIP(), seg=12)]
    m += [cyl_x(y, z + 0.6, 2.6, -1.9, -0.9, 24), cyl_x(y, z + 0.6, 2.6, 0.9, 1.9, 24), cyl_x(y, z + 0.6, 1.9, -1.4, 1.4, 20), cyl_x(y, z + 0.6, 0.9, -2.5, 2.5, 12)]
    zb = z - drop
    m += [chain((0, y, z - 0.6), (0.01, y, zb + 1.2), 0.0)]
    m += [hull([(s * a, y + b, zb + q) for s in (-1, 1) for a, b, q in ((1.1, -1.5, 0.9), (1.1, 1.5, 0.9), (1.1, 1.5, -1.0), (1.1, -1.5, -1.0), (0.7, 0, 2.2), (0.7, 0, -2.4))]), cyl_x(y, zb, 1.0, -1.7, 1.7, 14)]
    m += [limb([(0, y, zb - 2.0), (0, y + 0.1, zb - 3.4), (0, y - 1.6, zb - 4.6), (0, y - 1.4, zb - 6.4), (0, y + 0.6, zb - 7.0), (0, y + 1.9, zb - 5.6)], [0.95, 0.9, 0.95, 1.0, 0.85, r], 14)]
    return U(m)


def pot_bellows(x, y, rng):
    """Concertina bellows on a clawed drum, a skull for a weight on its top board; 14 mm tall."""
    z = 3.2
    p = [(0, -0.3), (4.0, -0.3), (4.0, 0.9), (3.4, 1.6), (3.4, 2.4), (4.0, z), (3.9, z + 0.6)]
    for k in range(4):
        q = z + 0.6 + 1.7 * k
        p += [(3.0, q + 0.85), (3.9, q + 1.7)]
    zt = z + 7.4
    p += [(4.2, zt + 0.3), (4.2, zt + 1.3), (0, zt + 1.3)]
    m = [lathe(p, seg=36), skull(0, -0.4, zt + 1.2, 1.9, horns=True)]
    m += [ball(*polar(0, 0, 3.9, a), 0.6, 0.65, seg=10) for a in range(0, 360, 45)]
    return U(m).translate((x, y, PH))


def quench(rng, L=15.0):
    """Stone quenching trough along a wall (face-local), 6 mm deep, two blades cooling in it, steam rising."""
    b = L / 2
    m = [D(hull([(s * (b - a), y, z) for s in (-1, 1) for a, y, z in ((0.8, 0.4, -0.3), (0.8, -5.6, -0.3), (0, 0.4, 1.4), (0, -6.4, 1.4), (0, 0.4, 5.6), (0, -6.4, 5.6))]), [box(-b + 1.4, b - 1.4, -5.0, -0.9, 4.2, 9)])]
    m += [cyl(u, v, 4.0, 1.5, 0.55, 20) - cyl(u, v, 4.0, 0.8, 3, 16) for u, v in ((-b + 3.6, -3.0), (b - 3.8, -2.8))]
    m += [mark(k, 1.9, -7.0, -6.0, ring=False).translate((u, 0, 2.9)) for k, u in ((0, -4.4), (3, 0), (0, 4.4))]
    for u, q in ((-1.6, 14.5), (2.2, 13.0)):
        m += [hull([(u + a, v, z) for a, v, z in ((-1.1, -3.2, 3.8), (1.1, -3.2, 3.8), (0, -2.6, 3.8), (0, -3.8, 3.8), (-1.1, -0.9, q), (1.1, -0.9, q), (0, -0.3, q), (0, -1.5, q))]), limb([(u - 1.9, -1.0, q), (u + 1.9, -1.0, q)], 0.7, 10), rod((u, -0.9, q), (u, -0.3, q + 3.4), 0.7, 12), ball(u, -0.3, q + 3.6, 0.95, seg=12)]
    return U(m).translate((0, 0, PH))


def mould_table(x0, x1, y0, y1, z, rng):
    """Casting bed: a stone table with three blade-shaped moulds brimming with lava. Returns (solid, lava)."""
    c = []
    for i, (yy, kind) in enumerate((((y0 + 1.9), 0), ((y0 + y1) / 2 + 0.1, 1), ((y1 - 1.8), 2))):
        a, b = x0 + 1.4, x1 - 1.5
        w = 0.95
        q = [box(a, b - 3.0, yy - w, yy + w, z - 1.0, z + 3), hull([(b - 3.1, yy - w, k) for k in (z - 1, z + 3)] + [(b - 3.1, yy + w, k) for k in (z - 1, z + 3)] + [(b, yy + 0.2, k) for k in (z - 1, z + 3)] + [(b, yy - 0.2, k) for k in (z - 1, z + 3)])]
        if kind == 0:
            q.append(box(a + 4.4, a + 6.0, yy - 1.5, yy + 1.5, z - 1, z + 3))
        elif kind == 1:
            q.append(cyl(b - 6.0, yy, z - 1, 1.75, 4, 24))
        c += q
    feed = box(x0 + 1.2, x0 + 2.9, y0 - 1.6, y1 - 1.0, z - 1.0, z + 3)
    c = U(c + [feed])
    m = D(U([frustum((x0, x1, y0, y1), PH - 0.3, (x0, x1, y0, y1), z)]), [c]) + (c ^ box(x0, x1, y0 - 9, y1, z - 1.2, z - 0.45))
    d = [ball(rng.uniform(x0 + 3, x1 - 4), rng.uniform(y0 + 1, y1 - 1), z - 0.5, 0.7, (1.3, 1, 0.5), 10) for _ in range(4)]
    return U([m] + [q ^ c for q in d])


def forge_stack(x, y, z0, z1, a=4.4, cracks=True, rng=None):
    """Smokestack: a tapering octagonal shaft with iron bands, a crown of claws and fire in its mouth."""
    q = a / math.cos(math.pi / 8)
    o = lambda r0, r1, za, zb: Manifold.cylinder(zb - za, r0, r1, 8).rotate((0, 0, 22.5)).translate((x, y, za))
    h = z1 - z0
    m = [o(q * 1.25, q, z0, z0 + h * 0.75), o(q, q * 1.24, z0 + h * 0.75 - 0.01, z0 + h * 0.87), o(q * 1.24, q * 1.24, z0 + h * 0.87 - 0.01, z1)]
    m = [D(U(m), [Manifold.cylinder(9, q * 0.8, q * 0.95, 8).rotate((0, 0, 22.5)).translate((x, y, z1 - 2.2))])]
    for f in (0.36, 0.6):
        r = q * (1.25 - 0.25 * f / 0.75) + 0.5
        m.append(o(r, r, z0 + h * f, z0 + h * f + 1.5))
        m += [ball(*polar(x, y, r * 0.96, 45 * k), z0 + h * f + 0.75, 0.62, seg=10) for k in range(8)]
    for k in range(4):
        e = lambda d, zz: (*polar(x, y, d, 90 * k + 45), zz)
        m.append(horn([e(q * 1.12, z1 - 1.4), e(q * 1.42, z1 + 1.4), e(q * 1.36, z1 + 4.2), e(q * 1.0, z1 + 6.6)], 1.2, TIP(), seg=12))
    m.append(flame(x, y, z1 - 2.6, 8.4, q * 0.62, rng, 6))
    return U(m)


def soul_forge(seed=240):
    """Soul Forge (#240), 3x2. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    ZW = 46.0
    r = (-35.0, 35.0, -22.3, 22.3)
    inn = inset(r, 3.0)                                               # (-32, 32, -19.3, 19.3)
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    fx = -12.0                                                        # axis of the door and of the furnace
    breast = hull([(s * a - fx, y, z) for s in (-1, 1) for a, y, z in ((10.5, 0.5, PH - 0.4), (10.5, -2.4, PH - 0.4), (10.5, 0.5, 20.0), (10.5, -2.4, 20.0), (6.5, 0.5, ZW - 7.2), (6.5, -1.5, ZW - 7.2))])
    round_ = lambda u, z, q: cyl_y(u, z, q, -9, 9, 40)
    clear = {"back": [breast], "front": [round_(20.0, 26.0, 5.6)], "left": [round_(-6.4, 23.0, 8.6), round_(7.8, 30.0, 4.6)]}
    wins = [("front", 11.6, 20.0, 4.0, 13.0), ("front", 28.4, 20.0, 4.0, 13.0), ("back", -8.0, 21.0, 4.0, 13.0), ("back", -24.0, 21.0, 4.0, 13.0),
            ("right", -11.6, 21.0, 4.0, 13.0), ("right", 11.6, 21.0, 4.0, 13.0)]
    gr = [("front", 11.6, 5.4, 6.0, 9.0), ("front", 28.4, 5.4, 6.0, 9.0), ("right", 0.0, 6.0, 7.0, 11.0), ("left", 15.0, 6.0, 6.0, 10.0), ("back", -16.0, 6.0, 7.0, 10.0)]
    m, cut, ins = shell(r, ZW, rng, (fx, 22.0, 33.0), wins, gr, clear, claws=(("front", 3.9, 38), ("left", 20.0, 30), ("right", -18.4, 38), ("right", 18.4, 38), ("back", -31.6, 38), ("back", -2.2, 22), ("back", 27.6, 38)))
    add = []
    # chimney breast: open stone joints, glowing cracks, a face in the ash door, iron bands and the mark of the forge
    cr = [crack(jag((u, 6.0), (u + d, 18.0), rng, 6, 0.9), 0.0, 1.5, 0.8).rotate((90, 0, 0)).translate((-fx, -2.4, 0)) for u, d in ((-7.0, 1.6), (7.4, -1.8))]
    cr += [basalt_joints(21.0, PH, 18.8, rng, 0.45).translate((-fx, -2.4, 0)), pointed_shape(-fx, 4.4, 7.4, 12.6, -9, 0.1)]
    add += [outer(D(breast, cr), "back", r), outer(soul_face(-fx, 9.4, 0, 1.0), "back", r)]
    add += [outer(pointed_shape(-fx, 3.4, 7.4, 13.6, -2.9, 0.2, grow=1.3) - pointed_shape(-fx, 4.4, 7.4, 12.6, -9, 0.1), "back", r)]
    for z, a, y in ((19.0, 10.6, -2.45), (31.4, 8.4, -1.9)):
        add += [outer(U([box(-fx - a, -fx + a, y - 0.4, 0.4, z, z + 1.8)] + [ball(-fx + q * a, y - 0.4, z + 0.9, 0.65, seg=10) for q in (-0.85, -0.42, 0, 0.42, 0.85)]), "back", r)]
    add += [outer(mark(3, 3.2, -2.9, -1.0).translate((-fx, 0, 26.0)), "back", r)]
    add += [outer(glyph(5, 4.6, 4.2, -2.3, -1.0).translate((-fx, 0, 34.2)), "back", r)]
    # gear train on the left wall, hammer sign on the front
    add += [outer(U([cog(8.0, -1.9, 0.4, 16).translate((-6.4, 0, 23.0)), cog(4.2, -1.9, 0.4, 9, spokes=5).translate((7.8, 0, 30.0))]), "left", r)]
    sign = U([cog(5.2, -1.4, 0.4, 12, spokes=0), cyl_y(0, 0, 4.6, -0.7, 0.4, 40), hull([(s * a, y, z) for s in (-1, 1) for a, y, z in ((3.0, -2.4, 0.6), (3.0, -2.4, 2.8), (3.0, 0, 0.4), (3.0, 0, 3.0))]), box(-0.75, 0.75, -2.2, 0, -3.8, 1.0)])
    add += [outer(sign.translate((20.0, 0, 26.0)), "front", r)]
    add += [outer(soul_face(*q), f, r) for f, q in (("front", (20.0, 10.0, 1, 0.95, -4)), ("front", (31.8, 34.6, 0, 0.7, 6)), ("back", (-16.0, 28.0, 0, 1.0, 5)), ("back", (-25.0, 10.0, 1, 0.95, -5)),
                                                    ("left", (-15.0, 9.0, 1, 0.95, 5)), ("left", (2.4, 9.0, 0, 1.0, -7)), ("right", (0.0, 26.0, 1, 1.0, 0)), ("right", (-10.4, 10.0, 0, 0.95, 6)), ("right", (10.4, 10.0, 0, 0.95, -6)))]
    # ---- furnace, casting channel and moulds
    zl = PH + 2.4
    ins.append(inner(furnace(ZW - 2.4 - PH, rng).translate((fx, 0, PH)), "back", inn))
    ch = rect(fx - 2.3, fx + 2.3, 3.2, 7.6) + rect(fx - 2.3, 27.0, 3.2, 6.6)
    ins += [lava_pool(ch, zl, rng, z0=1.0), extrude(ch.offset(1.3) - ch, PH - 0.3, zl + 1.0)]
    ins += [ball(fx + q, 1.9, zl + 1.0, 0.75, (1, 1, 0.7), 10) for q in range(0, 40, 5)]
    x0, x1, y0, y1 = 4.0, 28.4, 8.4, inn[3] + 0.3
    ins = [D(U(ins), [box(x0 + 1.2, x0 + 2.9, 6.4, 8.5, zl, zl + 3)])] + [mould_table(x0, x1, y0, y1, zl + 0.8, rng)]
    # ---- anvil under its hoist
    ins += [anvil(rng).translate((16.6, -6.4, PH)), inner(jib_hoist(PH + 35.0, 17.6, 11.0).translate((6.4, 0, 0)), "right", inn)]
    # ---- bellows with its blast pipe, trough, racks, stock
    ins += [pot_bellows(-27.4, 12.6, rng), pipe([(-26.0, 13.0, PH + 1.6), (-19.6, 15.4, PH + 1.6)], 1.3, 5.0)]
    ins += [inner(quench(rng, 14.0).translate((-12.4, 0, 0)), "front", inn)]
    ins += [inner(_rack(-13.4, 0, PH, 9.0, 3, 24.0), "right", inn)]
    for i, (u, v, k) in enumerate(((0, 0, 0), (0, 2.5, 0), (0, 5.0, 0), (0, 1.25, 1), (0, 3.75, 1), (0, 2.5, 2))):     # ingots
        ins.append(frustum((-31.0, -25.4, -8.2 + v, -5.9 + v), PH - 0.2 + 1.6 * k, (-30.6, -25.8, -7.9 + v, -6.2 + v), PH + 1.6 * (k + 1)))
    ins += [skull(-28.4, -15.6, PH, 2.0, 35), skull(-29.6, -12.0, PH, 1.7, 80, horns=False), bone((-29.0, -9.6, PH + 0.6), (-25.8, -13.0, PH + 0.6), 0.65)]
    ins += [inner(tool_board(15.0, PH + 24.0, rng).translate((-7.0, 0, 0)), "left", inn)]
    ins += [inner(torch(PH + 23.0).translate((u, 0, 0)), f, inn) for f, u in (("front", -2.6), ("right", -0.6), ("front", 27.0))]
    ins += [inner(soul_face(*q), f, inn) for f, q in (("back", (9.6, 27.0, 1, 0.9, 5)), ("left", (9.6, 27.0, 0, 0.9, -5)), ("front", (-21.0, 33.0, 0, 0.8, 0)), ("left", (6.0, 12.0, 1, 0.9, 4)))]
    # the great hammer leans on the anvil
    ins += [rod((25.6, -16.6, PH + 0.3), (22.6, -10.6, PH + 13.0), 0.8, 14), hull([(25.4 + i * 2.0, -16.6 + j * 2.9, PH + k) for i in (-1, 1) for j in (-1, 1) for k in (-0.3, 3.6)])]
    base = U([D(U(m + add), cut)] + ins) ^ lim
    # ---- roof: slabs up to a long fire vent on the ridge, two stacks behind
    rd = (-19.0, 19.0, -5.4, 5.4)
    roof, core = hip_cover(r, inn, ZW, 18.0, rd, rng, layers=5, ribs=((-20.0, -7.0, 7.0, 20.0), ()))
    zt = ZW + 21.0
    core2 = frustum((-17.0, 17.0, -4.6, 4.6), zt - 3.8, (-13.0, 13.0, -0.4, 0.4), zt + 0.6)
    vent = [box(-17.6, 17.6, -4.2, 4.2, zt - 1.0, zt + 8.0), frustum((-17.6, 17.6, -4.2, 4.2), zt + 7.4, (-19.0, 19.0, -5.6, 5.6), zt + 8.8), box(-19.0, 19.0, -5.6, 5.6, zt + 8.79, zt + 10.0), frustum((-18.4, 18.4, -5.0, 5.0), zt + 9.99, (-15.0, 15.0, -0.9, 0.9), zt + 14.4)]
    vent += [frustum((-19.0, 19.0, -5.4, 5.4), zt - 0.6, (-18.0, 18.0, -4.6, 4.6), zt + 1.0)]
    vc, vf = [], []
    for s in (0, 180):
        for q in np.linspace(-14.0, 14.0, 6):
            vc.append(pointed_shape(q, zt + 1.4, 3.4, 5.6, -9, -2.6).rotate((0, 0, s)))
            vf.append((flame(q, -2.9, zt + 1.2, 4.8, 0.95, rng, 3) ^ box(-99, 99, -4.1, 0, 0, 200)).rotate((0, 0, s)))
        for q in np.linspace(-16.8, 16.8, 7):
            vf.append(box(q - 0.6, q + 0.6, -4.9, -4.0, zt + 0.2, zt + 8.2).rotate((0, 0, s)))
        for q in np.linspace(-15.0, 15.0, 5):
            vf.append(ball(q, -5.6, zt + 9.4, 0.7, seg=10).rotate((0, 0, s)))
    for s in (-1, 1):
        vf += [turn(mark(0, 2.7, -18.4, -17.0), 0, 0, 90 * s).translate((0, 0, zt + 4.4)), horn([(s * 14.6, 0, zt + 13.4), (s * 18.0, 0, zt + 15.4), (s * 19.6, 0, zt + 19.4), (s * 17.6, 0, zt + 23.4)], 1.7, TIP(), rings=4, seg=14)]
    vf += [horn([(q, 0, zt + 13.6), (q + 0.3, 0, zt + 16.4), (q - 0.3, 0, zt + 18.6)], 1.1, TIP(), seg=12) for q in (-9.0, -3.0, 3.0, 9.0)]
    for q in (-12.0, -4.0, 4.0, 12.0):                                # iron straps over the vent's own roof
        p0, p1 = (q, 5.0, zt + 10.1), (q * 0.86, 0.9, zt + 14.3)
        vf += [U([limb([p0, p1], 0.75, 10)] + [ball(*(np.asarray(p0) + (np.asarray(p1) - np.asarray(p0)) * f + (0, 0.5, 0.5)), 0.62, seg=10) for f in (0.25, 0.7)]).scale((1, i, 1)) for i in (-1, 1)]
    x = [D(U(vent), vc)] + vf
    x += [forge_stack(fx, 12.4, ZW + 6.0, ZW + 32.0, 3.9, rng=rng), forge_stack(12.0, 12.8, ZW + 6.0, ZW + 26.0, 3.1, rng=rng)]
    # mask over the door
    x += [horned_mask(1.15).rotate((-20, 0, 0)).translate((fx, -16.6, ZW + 10.4)), hull([(fx + s * a, y, z) for s in (-1, 1) for a, y, z in ((5.0, -18.0, ZW + 4.6), (5.0, -8.0, ZW + 4.6), (5.0, -16.4, ZW + 9.0), (3.0, -14.6, ZW + 14.6), (3.0, -8.0, ZW + 14.6))])]
    roof = D(U([roof] + x), [core, core2]) ^ (lim ^ box(-99, 99, -99, 99, ZW - 1.7, 200))
    return {"base": base, "roof": roof}


soul_forge.open_view = (("roof",),)
soul_forge.open_el = 58.0
soul_forge.open_az = AROUND


# ------------------------------------------------------------------ War Machine Yard
TH = 6.6                                           # height of the trackways above the ground
XT = 11.2                                          # wheel track, half


def wheel(R, w=4.4):
    """Iron wheel in its own frame: axle along x, hub centre at (0, 0), outer face towards +x. Studded tread, five claw spokes in
    relief, a spiked hub."""
    m = [cyl_x(0, 0, R, -w / 2, w / 2, 48), cyl_x(0, 0, R * 0.32, 0, w / 2 + 1.0, 24)]
    m = [D(m[0], [cyl_x(0, 0, R - 1.5, w / 2 - 0.9, w, 40)]), m[1]]
    for k in range(5):
        a = 2 * math.pi * k / 5 + 0.2
        c, s = math.cos(a), math.sin(a)
        m.append(horn([(w / 2 - 0.5, 0.2 * R * c, 0.2 * R * s), (w / 2 - 0.5, 0.55 * R * math.cos(a + 0.25), 0.55 * R * math.sin(a + 0.25)), (w / 2 - 0.5, (R - 1.2) * c, (R - 1.2) * s)], 1.15, 0.85, seg=12))
    n = int(R * 2.3)
    for k in range(n):
        m.append(hull([(x, y, z) for x in (-w / 2 + 0.3, w / 2 - 0.3) for y, z in ((-0.75, R - 0.4), (0.75, R - 0.4), (-0.45, R + 0.75), (0.45, R + 0.75))]).rotate((360.0 * (k + 0.5) / n, 0, 0)))
    m += [ball(w / 2 + 0.1, (R - 0.75) * math.cos(t), (R - 0.75) * math.sin(t), 0.6, seg=10) for t in np.arange(10) * math.pi / 5]
    m += [spike((w / 2 + 0.6, 0, 0), (w / 2 + 2.4, 0, 0), 1.0)]
    return U(m)


def armor(x, y0, y1, z0, z1, x1, rng, n=4, spikes=True):
    """Overlapping riveted plates on the right flank of the wagon, whose surface runs from (x, z0) to (x1, z1); mirror for the left."""
    m = []
    L = (y1 - y0) / n
    for i in range(n):
        a, b = y0 + i * L - 0.25, y0 + (i + 1) * L + 0.45
        t0, t1 = 0.55, 1.15                                 # each plate laps over the next one behind it
        dz = rng.uniform(-0.5, 0.4)
        m.append(hull([(q + t, y, z) for y, t in ((a, t1), (b, t0)) for q, z in ((x, z0 + dz), (x1, z1 - 0.3))] + [(q - 1.0, y, z) for y in (a, b) for q, z in ((x, z0 + dz), (x1, z1 - 0.3))]))
        for f in (0.16, 0.84):
            for g in (0.18, 0.8):
                y = a + (b - a) * f
                m.append(ball(x + (x1 - x) * g + t1 - (t1 - t0) * f, y, z0 + (z1 - z0) * g, 0.62, seg=10))
        if spikes:
            y, z = (a + b) / 2, (z0 + z1) / 2
            m.append(spike(((x + x1) / 2 + 0.7, y, z), ((x + x1) / 2 + 3.1, y, z - 0.2), 0.95))
    return U(m)


def war_wagon(rng):
    """Armored war wagon, nose to -y, 32 x 49 mm over the spikes, wheels on z = 0: a horned skull for a ram, plated casemate over
    the wheels, turret with a flame cannon, an open engine bay behind it with two exhausts, a door and steps at the back."""
    c = [hull([(s * a, y, z) for s in (-1, 1) for y in (-18.0, 19.0) for a, z in ((5.4, 3.2), (8.2, 6.0), (8.2, 15.0))]),        # hull between the wheels
         hull([(s * a, y, z) for s in (-1, 1) for y, a, z in ((-17.4, 8.0, 13.4), (18.6, 8.0, 13.4), (-18.6, 12.0, 17.4), (19.6, 12.0, 17.4), (-13.4, 10.4, 23.4), (19.6, 10.4, 23.4))])]
    bay = box(-6.0, 6.0, 8.6, 17.4, 14.6, 30.0)
    m = [D(U(c), [bay])]
    # wheels on their axles
    for y, R in ((-11.0, 6.4), (12.0, 7.2)):
        m += [cyl_x(y, R, 1.5, -XT, XT, 16)] + [wheel(R).scale((s, 1, 1)).translate((s * XT, y, R)) for s in (-1, 1)]
    # flanks, glacis, mudguards
    for s in (-1, 1):
        m.append(armor(12.0, -17.6, 19.4, 17.0, 23.4, 10.4, rng, 4).scale((s, 1, 1)))
        m += [hull([(s * a, y, z) for y in (-18.4, 19.4) for a, z in ((8.0, 14.4), (12.2, 16.0), (12.9, 17.0), (12.9, 17.9), (8.0, 17.9))])]
        m += [ball(s * 8.2, y, 9.6, 0.7, seg=10) for y in (-2.6, 0.5, 3.6)] + [mark(2 if s > 0 else 0, 2.3, -0.9, 0.5).rotate((0, 0, 90)).translate((8.2, 0.5, 9.8)).scale((s, 1, 1))]
    gl = lambda f, t: (-18.6 + 5.2 * f - t * 0.76, 17.4 + 6.0 * f + t * 0.65)
    for a, b in ((-10.6, -3.7), (-3.4, 3.4), (3.7, 10.6)):  # glacis plates and a vision slit
        k = lambda q, f: q * (1.0 - 0.1 * f)
        m.append(hull([(k(q, f), *gl(f, t)) for q in (a, b) for f in (0.02, 0.96) for t in (-0.6, 0.75)]))
        m += [ball(k(q, f), *gl(f, 0.8), 0.6, seg=10) for q in (a + 0.9, b - 0.9) for f in (0.14, 0.86)]
    m += [hull([(s * 2.6, *gl(f, t)) for s in (-1, 1) for f, t in ((0.4, 0.5), (0.66, 0.5), (0.46, 1.5), (0.6, 1.5))])]
    # ram: a great skull with horns, on a wedge of plates with tusks
    m += [hull([(s * a, y, z) for s in (-1, 1) for a, y, z in ((8.0, -17.0, 3.4), (8.0, -17.0, 14.0), (6.4, -20.4, 4.4), (6.4, -20.4, 13.0), (3.0, -22.4, 5.4), (3.0, -22.4, 12.0))])]
    m += [skull(0, -20.8, 5.6, 3.5, horns=False)]
    m += [horn([(s * 2.4, -21.0, 11.6), (s * 5.4, -22.0, 12.6), (s * 7.4, -23.8, 12.2), (s * 7.8, -26.0, 13.8)], 1.5, TIP(), rings=4, seg=14) for s in (-1, 1)]
    m += [horn([(s * a, -20.0 + 0.3 * a, 4.4), (s * a, -23.0 + 0.3 * a, 3.6), (s * a, -25.0 + 0.3 * a, 5.6)], 1.2, TIP(), seg=12) for s in (-1, 1) for a in (2.0, 5.2)]
    # turret and flame cannon
    zt = 23.2
    o = lambda r0, r1, za, zb: Manifold.cylinder(zb - za, r0, r1, 8).rotate((0, 0, 22.5)).translate((0, -2.4, za))
    m += [o(7.6, 7.6, zt - 0.3, zt + 0.9), o(6.9, 6.1, zt + 0.89, zt + 6.0), o(6.1, 6.7, zt + 5.99, zt + 6.6), o(6.7, 6.7, zt + 6.59, zt + 7.5), o(3.4, 2.8, zt + 7.4, zt + 8.6)]
    m += [ball(*polar(0, -2.4, 7.1, 45 * k + 22.5), zt + 0.9, 0.65, seg=10) for k in range(8)] + [horn([(*polar(0, -2.4, 6.0, a), zt + 7.0), (*polar(0, -2.4, 6.6, a), zt + 8.8), (*polar(0, -2.4, 5.8, a), zt + 11.0)], 1.0, TIP(), seg=12) for a in (112.5, 157.5, 202.5, 247.5)]
    m += [turn(U([box(-1.8, 1.8, -6.9, -5.4, zt + 2.6, zt + 4.0), ball(-1.9, -6.3, zt + 1.8, 0.6, seg=10), ball(1.9, -6.3, zt + 1.8, 0.6, seg=10)]), 0, -2.4, a) for a in (45, 90, 135, 180, 225, 270, 315)]
    m += [rod((0, -6.0, zt + 3.6), (0, -14.4, zt + 4.4), 1.7, 20), disc((0, -10.0, zt + 4.0), (0, -8.4, 0.8), 2.3, 1.2), disc((0, -8.6, zt + 3.85), (0, -8.4, 0.8), 2.3, 1.2)]
    mz = [Manifold.batch_hull([ball(0, -14.0, zt + 4.4, 1.9, seg=16), ball(0, -17.0, zt + 5.5, 1.5, seg=16)]), Manifold.batch_hull([ball(0, -14.0, zt + 3.6, 1.5, seg=16), ball(0, -16.6, zt + 2.7, 1.0, seg=14)])]      # muzzle: gaping jaws
    mz += [horn([(s * 1.3, -13.6, zt + 5.6), (s * 2.4, -12.6, zt + 6.8), (s * 2.2, -11.0, zt + 7.8)], 0.8, TIP(), seg=10) for s in (-1, 1)] + [fang(s * 0.75, -17.0, zt + 4.5, 1.5, 0.6) for s in (-1, 1)]
    m += mz
    # engine bay: ragged rim, pipes, two exhausts with flames
    # deck: rivets along the edge, louvers beside the turret and a hatch
    m += [ball(s * 9.5, y, 23.4, 0.62, seg=10) for s in (-1, 1) for y in (-11.8, -7.6, 7.6, 11.0)] + [ball(q, -12.2, 23.4, 0.62, seg=10) for q in (-6.4, -3.2, 3.2, 6.4)]
    m += [hull([(s * a, y + b, z) for a in (7.2, 9.6) for b, z in ((-0.7, 23.2), (0.7, 23.2), (0.55, 24.3), (-0.1, 24.3))]) for s in (-1, 1) for y in (4.9, 6.6)]
    m += [box(-6.9, 6.9, y - 0.5, y + 0.5, 22.6, 24.4) for y in (8.2, 17.8)] + [box(s * 6.4 - 0.5, s * 6.4 + 0.5, 7.8, 18.2, 22.6, 24.4) for s in (-1, 1)] + [ball(s * 6.4, y, 24.3, 0.7, seg=10) for s in (-1, 1) for y in (8.2, 11.4, 14.6, 17.8)]
    m += [cyl_x(y, 15.0, 1.2, -6.1, 6.1, 16) for y in (10.4, 13.0, 15.6)] + [ball(q, y, 16.0, 0.75, seg=10) for q in (-3.4, 0, 3.4) for y in (10.4, 13.0, 15.6)]
    for s in (-1, 1):
        m += [pipe([(s * 8.6, 16.6, 22.8), (s * 8.6, 16.6, 27.4), (s * 8.9, 18.0, 31.0)], 1.35, 4.0), flame(s * 8.9, 18.2, 31.4, 3.6, 1.1, rng, 4)]
    # back: two riveted plates with lamps over a door between straps, two steps
    for s in (-1, 1):
        m += [hull([(s * a, y, z) for a, z in ((0.5, 17.6), (11.0, 17.6), (0.5, 22.6), (9.8, 22.6)) for y in (19.0, 20.5)])] + [ball(s * a, 20.5, z, 0.62, seg=10) for a, z in ((1.5, 18.5), (9.6, 18.5), (1.5, 21.7), (8.8, 21.7))]
        m += [lathe([(0, 0), (1.1, 0), (1.1, 0.7), (0.8, 1.0), (0.8, 2.2), (1.1, 2.5), (1.1, 3.1), (0.5, 3.8), (0, 3.8)], s * 5.4, 21.2, 18.2, 16)]
    m += [pointed_shape(0, 6.4, 7.0, 11.6, -20.4, -18.6, grow=1.0).rotate((0, 0, 180)), D(pointed_shape(0, 7.0, 6.0, 10.6, -21.0, -18.6), [box(-0.17, 0.17, -30, -20.6, 0, 40)] if not config.FDM else []).rotate((0, 0, 180))]
    m += [box(-3.0, 3.0, 20.0, 21.6, z, z + 1.0) for z in (9.0, 13.4)] + [ball(1.7, 21.2, 11.8, 0.75, seg=10)]
    m += [hull([(s * 3.4, y, z) for s in (-1, 1) for y, z in ((18.6, 5.8), (22.6, 5.8), (18.6, 3.4), (20.6, 3.8))])]
    return U(m) ^ box(-40, 40, -40, 40, 0.12, 99)


def engine(rng):
    """The wagon's engine, 8 mm across, hanging from a ring at (0, 0, 0): an iron heart with four cylinders and glowing seams."""
    m = [ball(0, 0, -5.6, 3.3, (1.0, 0.85, 1.05), 28), lathe([(0, -2.8), (1.5, -2.8), (1.2, -1.2), (1.2, -0.2), (0, 0.2)], seg=20)]
    m = [D(U(m), [cyl(0, 0, -5.8, 9, fdm_pick(0.5, 0.7), 12) - cyl(0, 0, -6, 2.6, 2, 24)])]
    for s in (-1, 1):
        m += [rod((s * 1.6, y, -6.0), (s * 4.3, y * 1.6, -3.9), 1.15, 16) for y in (-1.4, 1.4)] + [disc((s * 4.4, y * 1.6, -3.8), (s, 0, 0.75), 1.6, 1.1) for y in (-1.4, 1.4)]
        m += [horn([(s * 1.0, 0, -2.2), (s * 2.6, 0, -1.4), (s * 2.6, 0, 0.6)], 0.75, TIP(), seg=10)]
    m += [mark(3, 1.7, -3.7, -1.8, ring=False).translate((0, 0, -5.6)), horn([(0, 0, -8.6), (0.6, -0.4, -10.0), (0, 0, -11.4)], 1.0, 0.65, seg=12)]
    return U(m)


def gantry(xl, xr, y, zb, xh, drop, rng):
    """Tool gantry in the plane y: two splayed legs with 45-degree knee braces, a riveted beam with its underside at zb, a trolley at
    xh with a chain, and what hangs `drop` below the beam. A hand winch sits on the left leg."""
    r = fdm_pick(0.6, 0.72)
    m = []
    for x, s in ((xl, 1), (xr, -1)):
        m += [hull([(x + a, y + b, z) for a in (-1.5, 1.5) for b, z in ((-4.6, PH - 0.3), (4.6, PH - 0.3), (-4.6, PH + 1.2), (4.6, PH + 1.2), (-1.5, PH + 15.0), (1.5, PH + 15.0))]), box(x - 1.5, x + 1.5, y - 1.5, y + 1.5, PH + 14.0, zb + 1.0)]
        m += [hull([(x + s * a, y + b, z) for b in (-1.1, 1.1) for a, z in ((0.5, zb - 11.6), (0.5, zb - 8.4), (8.6, zb + 0.3), (11.8, zb + 0.3))])]
        m += [ball(x, y - 1.5, z, 0.7, seg=10) for z in np.arange(PH + 17.0, zb, 5.0)] + [ball(x, y + 1.5, z, 0.7, seg=10) for z in np.arange(PH + 17.0, zb, 5.0)]
        m += [horn([(x, y, zb + 3.2), (x - s * 1.0, y, zb + 6.4), (x - s * 0.2, y, zb + 10.0)], 1.5, TIP(), rings=3, seg=14)]
        m += [mark(1, 1.35, -2.2, -1.0, ring=False).translate((x, y, PH + 12.4))]
    m += [box(xl - 2.4, xr + 2.4, y - 1.6, y + 1.6, zb, zb + 4.0), box(xl - 2.4, xr + 2.4, y - 2.3, y + 2.3, zb + 2.9, zb + 4.4)]
    m += [ball(x, y + s * 1.7, zb + 1.5, 0.7, seg=10) for x in np.linspace(xl, xr, 11) for s in (-1, 1)]
    m += [horn([(x, y, zb + 4.0), (x + 0.3, y, zb + 6.0), (x - 0.2, y, zb + 7.6)], 0.95, TIP(), seg=12) for x in np.linspace(xl + 8, xr - 8, 4)]
    # trolley: two wheels on the beam's flange, a block below, a chain to the load
    m += [box(xh - 2.6, xh + 2.6, y - 2.9, y + 2.9, zb - 1.0, zb + 2.0)] + [cyl_y(xh + a, zb + 2.0, 1.4, y - 3.5, y + 3.5, 18) for a in (-1.7, 1.7)]
    m += [cyl_x(y, zb - 1.6, 1.8, xh - 1.3, xh + 1.3, 20), chain((xh, y, zb - 2.0), (xh + 0.01, y, zb - drop - 0.2), 0.0)]
    # winch on the left leg, chain up to the beam
    z = PH + 21.0
    m += [cyl_y(xl, z, 2.0, y - 4.2, y - 1.2, 20), cyl_y(xl, z, 2.6, y - 4.8, y - 4.0, 20), cog(2.9, -0.9, 0.0, 10, spokes=0).translate((xl, y - 1.6, z)), cyl_y(xl, z, 2.4, y - 2.5, y - 1.4, 24)]
    m += [rod((xl, y - 5.2, z), (xl - 3.4, y - 5.2, z + 2.2), r + 0.1, 12), cyl_y(xl - 3.4, z + 2.2, 0.85, y - 7.2, y - 4.8, 14), cyl_y(xl, z, 1.1, y - 5.9, y - 4.0, 14)]
    m += [chain((xl + 1.6, y - 2.9, z + 0.6), (xl + 1.61, y - 2.6, zb + 0.6), 0.0)]
    return U(m)


def fuel_tank(x, y, R, H, rng, k=0, gauge=0.0):
    """Standing tank on a clawed skirt: riveted bands, a horned dome with a filler cap, a sight gauge and a valve wheel facing the
    direction `gauge` (degrees from the front)."""
    m = [lathe([(0, -0.4), (R + 0.6, -0.4), (R + 0.6, 1.0), (R, 1.6), (R, H), (R * 0.88, H + R * 0.32), (R * 0.55, H + R * 0.56), (0, H + R * 0.62)], seg=48)]
    for z in (H * 0.12 + 1.2, H * 0.5, H - 1.4):
        m += [lathe([(0, 0), (R, 0), (R + 0.6, 0.6), (R + 0.6, 1.5), (R, 2.1), (0, 2.1)], 0, 0, z, 48)] + [ball(*polar(0, 0, R + 0.55, a), z + 1.05, 0.62, seg=10) for a in range(0, 360, 30)]
    m += [lathe([(0, 0), (1.9, 0), (1.9, 1.2), (1.3, 1.8), (0, 1.8)], 0, 0, H + R * 0.55, 20)]
    m += [horn([(*polar(0, 0, R * 0.62, a), H + R * 0.42), (*polar(0, 0, R * 0.95, a), H + R * 0.62), (*polar(0, 0, R * 0.8, a), H + R * 1.1)], 0.95, TIP(), seg=12) for a in (45, 135, 225, 315)]
    g = [handwheel(0, -R, H * 0.3, 2.5), mark(k, 2.4, -R - 0.9, -R + 1.2).translate((0, 0, H * 0.76))]
    g += [box(3.0, 4.6, -R - 0.2, -R + 3.0, H * 0.2, H * 0.44)] if R > 6 else []
    m += [turn(U(g), 0, 0, gauge)]
    m += [turn(horn([(0, -R + 0.4, 2.0), (0, -R - 1.2, 2.2), (0, -R - 1.7, -0.3)], 1.1, 0.8, seg=12), 0, 0, a + gauge) for a in (45, 135, 225, 315)]
    return U(m).translate((x, y, PH))


def pipe_rack(L, rng):
    """Rack of spare pipes along y, 8 mm deep in x, backs together at x = 0: three clawed uprights whose arms rise at 45 degrees, three
    tiers of pipe; foot at z = 0."""
    m = []
    for y in (-L / 2 + 2.6, 0.0, L / 2 - 2.6):
        m += [hull([(a, y + b, z) for b in (-1.1, 1.1) for a, z in ((-5.2, -0.3), (1.2, -0.3), (-5.2, 0.9), (1.2, 0.9), (-1.0, 3.0), (1.2, 3.0))]), box(-1.0, 1.2, y - 1.1, y + 1.1, 0, 21.0), *(ball(1.2, y, q, 0.65, seg=10) for q in (4.0, 9.8, 16.2)), horn([(0.1, y, 20.4), (0.6, y, 23.0), (-0.6, y, 25.2)], 1.1, TIP(), seg=12)]
        for z in (6.6, 13.0):
            m += [hull([(a, y + b, q) for b in (-0.9, 0.9) for a, q in ((0.0, z - 5.6), (0.0, z), (-5.6, z), (-5.6, z - 1.0))]), horn([(-5.2, y, z - 0.6), (-6.0, y, z + 0.6), (-5.7, y, z + 2.2)], 0.9, TIP(), seg=12)]
    for z, rr in ((0.9, (1.6, 1.6)), (6.6, (1.7, 1.4)), (13.0, (1.45, 1.45))):
        a = -1.0
        for j, R in enumerate(rr):
            y0, y1 = -L / 2 - rng.uniform(-0.6, 0.6), L / 2 + rng.uniform(-0.8, 0.5)
            x = a - R + 0.05
            a -= 2 * R - 0.1
            m += [D(cyl_y(x, z + R - 0.08, R, y0, y1, 20), [cyl_y(x, z + R - 0.08, R - fdm_pick(0.7, 1.05), q - 1.6, q + 1.6, 16) for q in (y0, y1)] if R > 1.5 or not config.FDM else [])]
            m += [cyl_y(x, z + R - 0.08, R + 0.45, q - 0.6, q + 0.6, 20) ^ box(-9, 1, -99, 99, z - 0.1, 99) for q in (y0 + 1.2, y1 - 1.2)]
    return U(m)


def workbench(L, rng):
    """Bench against a wall (face-local), L long, 9 mm high: claw legs, a vice, a gear, a hammer, a half-made spike and a skull; below
    it a chest of rivets and a coil of chain."""
    r = fdm_pick(0.55, 0.68)
    m = [box(-L / 2, L / 2, -6.4, 0.4, 7.6, 9.2), box(-L / 2 + 0.5, L / 2 - 0.5, -6.0, 0.4, 6.4, 7.7)]
    for u in (-L / 2 + 1.4, L / 2 - 1.4):
        m += [hull([(u + a, y, z) for a in (-0.9, 0.9) for y, z in ((-5.4, -0.3), (0.4, -0.3), (-5.8, 6.6), (0.4, 6.6))]), ball(u, -5.6, 0.4, 1.0, (1.1, 1.2, 0.8), 12)]
    m += [ball(u, -6.4, 8.4, 0.62, seg=10) for u in np.linspace(-L / 2 + 1.4, L / 2 - 1.4, 7)]
    u = -L / 2 + 4.0                                # vice with a horned jaw
    m += [box(u - 1.5, u + 1.5, -5.0, -3.6, 9.0, 12.4), box(u - 1.5, u + 1.5, -7.0, -5.8, 9.4, 12.4), box(u - 0.8, u + 0.8, -7.0, -3.8, 9.1, 10.6), cyl_y(u, 10.4, 0.7, -9.0, -5.0, 14), rod((u - 1.6, -8.8, 10.4), (u + 1.6, -8.8, 10.4), r, 10), box(u - 2.6, u + 2.6, -5.9, -4.9, 11.0, 12.0)]
    m += [FLAT(cog(2.3, -0.9, 0.3, 9, spokes=5)).translate((-L / 2 + 9.0, -3.0, 9.1))]
    m += [rod((0.6, -5.0, 9.7), (4.6, -1.8, 9.7), r + 0.1, 12), box(-1.1, 1.1, -1.5, 1.5, 0, 2.0).rotate((0, 0, 38)).translate((4.6, -1.8, 9.0))]
    m += [skull(L / 2 - 2.6, -2.4, 9.0, 1.7, -20), horn([(L / 2 - 5.6, -5.0, 9.8), (L / 2 - 3.4, -5.2, 9.9), (L / 2 - 1.0, -5.0, 9.9)], 0.95, TIP(), seg=12)]
    m += [box(-L / 2 + 3.4, -L / 2 + 9.0, -4.8, -0.4, -0.2, 3.6), box(-L / 2 + 3.0, -L / 2 + 9.4, -5.2, 0, 2.9, 4.2), box(-L / 2 + 5.6, -L / 2 + 6.8, -5.7, -4.6, 2.0, 4.0)]
    m += [cyl(L / 2 - 6.6, -2.8, -0.2 + 1.3 * k, 2.6 - 0.25 * k, 1.35, 24) - cyl(L / 2 - 6.6, -2.8, 0.9 if k == 0 else -1, 1.1, 9, 18) for k in range(3)]
    return U(m)


def yard_wall(L, h, rng, n, z0=PH):
    """Wall slab along x, L long and 2.6 mm thick, its back at y = 2.6: basalt outside (+y) and inside (-y), a coping with n horned
    merlons. Local, x centred on 0."""
    z = z0 + h
    m = [box(-L / 2, L / 2, 0, 2.6, z0 - 0.4, z), basalt_face(L, z0, z - 1.4, rng, proud=(0.1, 0.45)), basalt_face(L, z0, z - 1.4, rng, proud=(0.1, 0.5)).rotate((0, 0, 180)).translate((0, 2.6, 0))]
    m += [hull([(s * L / 2, y, q) for s in (-1, 1) for y, q in ((0, z - 2.0), (2.6, z - 2.0), (-0.7, z - 1.2), (3.1, z - 1.2), (-0.7, z), (3.1, z))])]
    p = L / n
    m += [horned_merlon(-L / 2 + p * (i + 0.5), 1.3, z, min(6.4, p * 0.6), 2.4, 3.4, 4.6) for i in range(n)]
    m += [ball(-L / 2 + p * i, -0.7, z - 0.6, 0.65, seg=10) for i in range(1, n)]
    return U(m)


def war_yard(seed=241):
    """War Machine Yard (#241), 3x3. Pieces: yard, wagon."""
    rng = np.random.default_rng(seed)
    hx = 37.9
    lim = box(-hx, hx, -hx, hx, 0, 200)
    xw, yw = -6.0, -1.0                                               # the wagon's centre
    x0, x1, yf, yb = 7.4, 16.0, -20.0, 21.0                           # one trackway: |x - xw| from x0 to x1, y from yf to yb
    zt = PH + TH
    skip = rect(xw - x1 - 0.2, xw + x1 + 0.2, -36.6, yb + 5.2)
    cr = [jag((20, -30), (35.0, -22.0), rng, 7, 1.2), jag((-35, -30), (-23, -20), rng, 7, 1.2), jag((17, 6), (24, -8.0), rng, 6, 1.0)]
    m = [basalt_plate(3, 3, rng, () if config.FDM else cr, skip=skip, size=6.2)]
    # trackways with ramps: joints and niches in the sides, cleats on top
    for s in (-1, 1):
        t = [box(x0, x1, yf, yb, 1.0, zt), hull([(a, y, z) for a in (x0, x1) for y, z in ((-36.8, 1.0), (yf + 0.1, 1.0), (-36.8, PH + 0.1), (yf + 0.1, zt))])]
        t += [box(x1 - 1.3, x1 + 0.4, yf, yb, zt - 0.6, zt + 1.6), box(x1 - 1.3, x1 + 0.4, yf - 0.4, yf + 1.4, zt - 0.6, zt + 2.6), box(x1 - 1.3, x1 + 0.4, yb - 1.6, yb, zt - 0.6, zt + 2.6)]
        cu = []
        for y in np.arange(yf + 3.6, yb - 2, 5.2):                    # blind arches along both sides
            cu += [turn(pointed_shape(0, PH + 0.8, 3.2, 4.6, -9, 0.7), 0, 0, 90).translate((x1, y, 0)), turn(pointed_shape(0, PH + 0.8, 3.2, 4.6, -9, 0.7), 0, 0, -90).translate((x0, y, 0))]
        g = fdm_pick(0.45, 0.6)
        cu += [box(x0 - 1, x1 - 1.3, y - g / 2, y + g / 2, zt - 0.4, zt + 3) for y in np.arange(yf + 2.0, yb, 3.0)]
        sl = (zt - PH - 0.1) / (yf + 0.1 + 36.8)
        t = [D(U(t), cu)]
        for y in np.arange(-35.0, yf - 0.8, 2.6):                     # cleats on the ramp
            z = PH + 0.1 + sl * (y + 36.8)
            t.append(hull([(a, y + b, z + c) for a in (x0 + 0.5, x1 - 0.5) for b, c in ((-0.6, -0.5), (0.6, -0.3), (-0.45, 0.6), (0.45, 0.6))]))
        t += [ball(x1 + 0.2, y, zt + 1.7, 0.7, seg=10) for y in np.arange(yf + 5.0, yb - 2, 5.2)] + [horn([(x1 - 0.5, y, zt + 2.2), (x1, y, zt + 3.4), (x1 + 0.7, y, zt + 4.7)], 1.05, TIP(), seg=12) for y in (yf + 0.5, yb - 0.8)]  # low enough for the hub spikes to pass
        m.append(U(t).scale((s, 1, 1)).translate((xw, 0, 0)))
    # pit between them: floor plates, a grate over a glowing drain, steps up at the back, a rack of tools, an imp at work
    px = x0
    m += [box(xw - px - 0.5, xw + px + 0.5, -36.4, yb + 5.0, 1.0, PH - 0.1)]
    m += [box(xw + a - 2.8, xw + a + 2.8, y, y + 5.2, PH - 0.4, PH + 0.25) for y in np.arange(-34.0, 12.0, 6.0) for a in (-3.7, 3.7)]
    m += [ball(xw + a + b, y + c, PH + 0.25, 0.55, seg=8) for y in np.arange(-34.0, 12.0, 6.0) for a in (-3.7, 3.7) for b in (-2.0, 2.0) for c in (0.9, 4.3)]
    m += [frustum((xw - px - 0.3, xw + px + 0.3, 13.6 + 2.6 * k, yb + 5.0), PH - 0.3, (xw - px - 0.3, xw + px + 0.3, 13.8 + 2.6 * k, yb + 5.0), PH + 1.65 * (k + 1)) for k in range(4)]
    m += [box(xw - x1, xw + x1, yb - 0.1, yb + 5.0, 1.0, zt), box(xw - x1, xw + x1, yb + 3.4, yb + 5.0, zt - 0.2, zt + 0.9)]
    m += [mark(k, 2.0, -0.6, 0.6).rotate((0, 0, 180)).translate((xw + q, yb + 5.0, PH + 3.3)) for k, q in ((0, -11.0), (3, 0), (1, 11.0))]
    m += [imp(xw + 1.6, -13.0, PH + 0.2, 160, 1, 0.86), imp(xw - 3.0, 3.4, PH + 0.2, 60, 0, 0.8), lathe([(0, -0.2), (1.5, -0.2), (1.8, 2.2), (1.1, 2.2), (1.1, 1.6), (0, 1.6)], xw - 4.4, -14.6, PH + 0.2, 18)]
    m += [rod((xw + 5.2, -16.4, PH + 0.9), (xw + 3.6, -9.6, PH + 0.9), 0.65, 12), rod((xw - 1.6, -24.0, PH + 0.8), (xw + 2.0, -21.0, PH + 0.8), 0.7, 12)]
    # gantry over the engine bay
    zb = zt + 47.0
    m += [gantry(xw - 18.0, xw + 18.0, yw + 13.0, zb, xw, 7.6, rng), engine(rng).translate((xw, yw + 13.0, zb - 7.4))]
    # walls: the back one along the whole yard, the left one behind the bench; room outside for the claws and faces
    h, wy, wl = 22.0, hx - 5.5, 36.0
    yl = wy + 2.6 - wl / 2                                            # middle of the left wall
    m += [yard_wall(2 * hx, h, rng, 7).translate((0, wy, 0)), yard_wall(wl, h, rng, 4).rotate((0, 0, 90)).translate((-wy, yl, 0))]
    m += [U([box(-2.4, 2.4, -0.7, 3.3, PH - 0.4, PH + h + 1.0), box(-2.9, 2.9, -1.2, 3.8, PH - 0.4, PH + 2.0), horn([(0, 1.3, PH + h), (0.4, 1.3, PH + h + 4.6), (-0.8, 1.3, PH + h + 9.0)], 1.8, TIP(), rings=4, seg=14), mark(2, 1.7, -1.4, -0.4, ring=False).translate((0, 0, PH + 13.0))]).rotate((0, 0, 90)).translate((-wy, yl - wl / 2, 0))]
    bk = lambda q: q.rotate((0, 0, 180)).translate((0, wy + 2.6, 0))  # onto the outer face of the back wall
    m += [bk(U([claw(20).translate((u, 0, 0)) for u in (-31.0, 0.0, 31.0)] + [cog(6.2, -1.9, 0.4, 14).translate((-16.4, 0, PH + 11.0)), cog(3.4, -1.9, 0.4, 8, spokes=4).translate((-7.6, 0, PH + 15.6)), soul_face(15.4, PH + 8.6, 1, 1.05)] + [ball(u, -0.5, PH + 18.0, 1.1, seg=12) for u in (7.0, 24.0)] + [chain((7.0, -1.4, PH + 18.0), (24.0, -1.4, PH + 18.0), 1.6)]))]
    lt = lambda q: q.rotate((0, 0, -90)).translate((-wy - 2.6, yl, 0))                           # and of the left one
    m += [lt(U([claw(20).translate((u, 0, 0)) for u in (-8.4, 8.4)] + [soul_face(0, PH + 10.0, 2, 1.1), mark(2, 3.2, -1.4, 0.4).translate((-13.4, 0, PH + 13.0)), mark(3, 3.2, -1.4, 0.4).translate((13.4, 0, PH + 13.0))]))]
    # bench and tools on the left wall, a finished wheel leaning in the corner
    li = lambda q: q.rotate((0, 0, 90)).translate((-wy, yl, 0))                                  # inner face of the left wall
    m += [li(workbench(20.0, rng).translate((-5.6, 0, PH))), li(tool_board(15.0, PH + 19.0, rng).translate((-5.6, 0, 0)))]
    m += [wheel(6.2, 3.6).rotate((0, 0, -90)).translate((0, 0, 6.6)).rotate((12, 0, 0)).translate((-24.6, wy - 3.4, PH))]
    # tanks, their pipes, the pipe rack
    m += [fuel_tank(25.4, 23.0, 6.6, 25.0, rng, 3, -20), fuel_tank(31.2, 9.6, 5.2, 18.0, rng, 0, -70)]
    m += [pipe([(27.2, 17.0, PH + 21.0), (29.8, 13.0, PH + 21.0), (30.8, 10.4, PH + 21.0)], 1.25, 4.0), pipe([(31.0, 25.0, PH + 5.0), (35.0, 25.0, PH + 5.0), (35.0, wy + 0.3, PH + 5.0)], 1.25, 5.0), pipe([(35.0, 25.0, PH + 5.0), (35.0, 25.0, PH + 14.0), (35.0, wy + 0.3, PH + 14.0)], 1.25, 5.0)]
    m += [pipe_rack(17.0, rng).translate((36.0, -5.6, PH))]
    # drums of pitch, plates waiting for the wagon, scraps; the front right corner stays clear for a 25 mm base
    for x, y, R, H in ((14.6, 28.9, 2.7, 7.0), (8.2, 28.8, 2.6, 6.4), (-15.4, 28.8, 2.7, 7.0)):
        m += [lathe([(0, -0.3), (R, -0.3), (R, 0.6), (R + 0.35, 1.0), (R, 1.4), (R, H * 0.5 - 0.4), (R + 0.35, H * 0.5), (R, H * 0.5 + 0.4), (R, H - 1.4), (R + 0.35, H - 1.0), (R + 0.35, H), (R - 0.7, H), (R - 0.7, H - 0.6), (0, H - 0.6)], x, y, PH, 28), cyl(x + 0.9, y - 0.6, PH + H - 0.8, 0.7, 1.0, 12)]
    m += [box(-3.6, 3.6, -2.8, 2.8, 0, 1.1).rotate((0, 0, q)).translate((-31.4, -10.6, PH - 0.1 + 1.0 * i)) for i, q in enumerate((96, 81, 104))] + [ball(-31.4 + a, -10.6 + b, PH + 2.95, 0.6, seg=10) for a in (-1.9, 1.9) for b in (-2.4, 2.4)]
    m += [bones(-31.0, -28.4, rng, PH + 0.1), bone((-33.4, -21.6, PH + 0.7), (-28.4, -19.6, PH + 0.7), 0.7)]
    wagon = war_wagon(rng).translate((xw, yw, zt))
    return {"yard": U(m) ^ lim, "wagon": wagon}


war_yard.open_view = (("wagon",), ())
war_yard.open_el = 40.0


# ------------------------------------------------------------------ Contract Archive
def scroll_case(L, z1, rng, z0=PH, dep=4.1, cols=None):
    """Pigeonhole case against an inner wall (face-local), L long, from the floor to z1: pointed holes full of rolled contracts,
    some with a hanging seal, on a plinth with claw feet, under a cornice."""
    n = cols or max(2, int(round((L - 1.0) / fdm_pick(5.0, 5.6))))
    p = (L - 1.0) / n
    k = max(2, int((z1 - z0 - 4.6) / fdm_pick(5.2, 5.8)))
    q = (z1 - z0 - 4.6) / k
    t = fdm_pick(0.9, 1.2)
    m, cut, roll = [], [], []
    m += [box(-L / 2, L / 2, -dep, 0.4, z0 - 0.3, z1 - 1.2), hull([(s * a, y, z) for s in (-1, 1) for a, y, z in ((L / 2, -dep - 0.4, z0 - 0.3), (L / 2, 0.4, z0 - 0.3), (L / 2, -dep - 0.4, z0 + 1.2), (L / 2, 0.4, z0 + 1.2), (L / 2, -dep, z0 + 2.0), (L / 2, 0.4, z0 + 2.0))])]
    if z0 > PH:                                     # hung over something: a 45-degree corbel
        m.append(hull([(s * L / 2, y, z) for s in (-1, 1) for y, z in ((-dep - 0.4, z0), (0.4, z0), (-0.2, z0 - dep - 0.5), (0.4, z0 - dep - 0.5))]))
    m += [hull([(s * L / 2, y, z) for s in (-1, 1) for y, z in ((-dep, z1 - 2.4), (0.4, z1 - 2.4), (-dep - 0.8, z1 - 1.6), (0.4, z1 - 1.6), (-dep - 0.8, z1), (0.4, z1))])]
    h = q - t
    w = p - t
    for i in range(n):
        for j in range(k):
            x, z = -L / 2 + 0.5 + p * (i + 0.5), z0 + 2.4 + q * j
            cut.append(hull([(x + a, y, z + b) for y in (-dep - 2, -1.2) for a, b in ((-w / 2, 0), (w / 2, 0), (w / 2, h - w * 0.42), (-w / 2, h - w * 0.42), (0, h))]))
            c = rng.uniform()
            f = lambda: -dep - rng.uniform(-0.7, 0.9)
            if c < 0.09 and not config.FDM:
                continue
            if config.FDM:
                roll.append(cyl_y(x, z + w * 0.42, w * 0.46, f(), 0, 18))
            elif c < 0.24:                          # ledgers on edge
                b = w / 3
                roll += [box(x - w / 2 + b * g + 0.06, x - w / 2 + b * (g + 1) - 0.06, -dep + rng.uniform(0.1, 0.9), 0, z - 0.1, z + h * rng.uniform(0.55, 0.72)) for g in range(3)]
            else:
                r = w * 0.245
                roll += [cyl_y(x + a * w, z + b, r + 0.06, f(), 0, 14) for a, b in ((-0.25, r), (0.25, r), (0.0, r * 2.72))]
                if c > 0.7:                         # a seal on its ribbon
                    y = -dep - 0.4
                    roll += [cyl_y(x, z + r * 0.4, 0.85, y - 0.6, y + 0.9, 14)]
    m = [D(U(m), cut)] + roll
    m += [ball(-L / 2 + 0.5 + p * i, -dep - 0.8, z1 - 0.8, 0.62, seg=10) for i in range(n + 1) if 0 < i < n]
    return U(m)


def ladder(p, q, w=4.4, n=None):
    """Ladder w wide between its rails, its middle line from the foot p to the head q."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = q - p
    L = np.linalg.norm(d)
    e = np.cross(d, (0, 0, 1.0))
    e = e / np.linalg.norm(e) * w / 2
    r = fdm_pick(0.6, 0.7)
    n = n or int(L / 3.4)
    m = [rod(tuple(p + s * e), tuple(q + s * e), r + 0.1, 12) for s in (-1, 1)]
    m += [rod(tuple(p + d * (k + 0.6) / n - e), tuple(p + d * (k + 0.6) / n + e), r, 10) for k in range(n)]
    return U(m)


def balance(h=8.5, a=4.2, stout=0.0):
    """Pair of scales h tall, arms a long, foot at z = 0: a heap of coins outweighs a skull. stout: added to every radius, for a
    balance that stands in the open."""
    r = fdm_pick(0.5, 0.65) + stout
    m = [lathe([(0, -0.3), (1.9 + stout, -0.3), (1.9 + stout, 0.5), (0.9 + stout, 1.2), (0.62 + stout, 2.0), (0.62 + stout, h - 0.6), (0, h - 0.6)], seg=24), ball(0, 0, h, 0.95 + stout, seg=14)]
    m += [horn([(i * 0.4, 0, h + 0.4), (i * 1.0, 0, h + 1.1), (i * 0.7, 0, h + 2.1)], 0.5, fdm_pick(0.4, 0.52), seg=10) for i in (-1, 1)]
    for i, dz in ((-1, -0.7), (1, 0.7)):
        x, z = i * a, h + dz
        zp = z - h * 0.52
        m += [limb([(0, 0, h), (i * a * 0.5, 0, h + dz * 0.5 + 0.35), (x, 0, z)], [r + 0.15, r + 0.05, r], 10), ball(x, 0, z, r + 0.2, seg=10)]
        w = a * 0.46
        m += [rod((x, 0, z), (x + w * math.cos(t), w * math.sin(t), zp + 0.3), fdm_pick(0.36, 0.52) + 0.6 * stout, 8) for t in (0.5, 2.6, 4.7)]
        m += [lathe([(0, -0.9), (w * 0.4, -0.9), (w + 0.45, 0.0), (w + 0.45, 0.7), (0, 0.7)], x, 0, zp, 20)]
        m += [ball(x, 0, zp + 0.8, w * 0.72, (1, 1, 0.7), 12)] if i < 0 else [skull(x, 0.1, zp + 0.5, w * 0.62, horns=False)]
    return U(m)


def clerk_desk(rng):
    """The tall desk: 18 x 7 mm, 15 mm high, its front (-y) hung with an iron mark; on it a balance, a wax pot, seals, a contract
    unrolled over the front edge and a stack of signed ones. A step and a high-backed seat behind it. Foot at z = 0."""
    w, d, h = 9.0, 3.4, 15.0
    m = [frustum((-w, w, -d - 0.5, d), -0.3, (-w, w, -d - 0.5, d), 1.0), frustum((-w, w, -d - 0.5, d), 0.99, (-w + 0.8, w - 0.8, -d + 0.3, d), 1.8), box(-w + 0.8, w - 0.8, -d + 0.3, d, 1.5, h - 1.5),
         frustum((-w + 0.8, w - 0.8, -d + 0.3, d), h - 2.7, (-w - 0.2, w + 0.2, -d - 0.7, d + 0.4), h - 1.6), box(-w - 0.2, w + 0.2, -d - 0.7, d + 0.4, h - 1.61, h)]
    y = -d + 0.3
    for u, q in ((-5.4, 2.6), (5.4, 2.6)):          # sunk panels with letters
        m[2] = D(m[2], [box(u - q, u + q, y - 1, y + 0.6, 3.0, 11.0)])
        m += [glyph(k, 3.0, 3.0, y - 0.1, y + 0.8, fdm_pick(0.8, 1.1)).translate((u, 0, z)) for k, z in (((1 if u < 0 else 4), 7.6), ((6 if u < 0 else 9), 3.5))]
    m += [mark(1, 2.3, y - 0.8, y + 0.3).translate((0, 0, 8.6)), hook([(0, y + 0.2, 5.8), (0, y - 1.4, 5.4), (0, y - 0.9, 2.6)], 0.8, TIP(), 7, 10)]
    m += [horn([(s * (w - 0.6), y + 0.6, 1.4), (s * (w - 0.4), y - 0.9, 5.0), (s * (w - 0.6), y + 0.1, 10.0), (s * (w - 0.2), y - 1.0, h - 1.4)], 0.95, 0.8, seg=12) for s in (-1, 1)]
    # contract over the edge
    m += [box(-2.4, 2.0, -d - 1.3, 0.6, h - 0.1, h + 0.55), box(-2.4, 2.0, -d - 1.35, -d - 0.5, h - 4.0, h + 0.55), cyl_x(-d - 1.2, h - 4.1, 0.85, -2.7, 2.3, 14), cyl_x(0.8, h + 0.75, 0.85, -2.7, 2.3, 14)]
    m += [box(-1.8, 1.4, -d - 1.7, -d - 1.0, z, z + fdm_pick(0.5, 0.7)) for z in ((h - 1.2, h - 2.4) if not config.FDM else (h - 1.9,))]
    m += [box(-1.8, a, q, q + 0.55, h + 0.2, h + 0.85) for a, q in ((1.4, -2.6), (0.6, -1.2))] if not config.FDM else []
    m += [balance(8.4, 3.9).rotate((0, 0, 8)).translate((-5.6, 0.2, h))]
    # stack of signed contracts, wax pot with a ladle, two seals, a candle
    for i in range(3):
        m.append(box(-1.9, 1.9, -1.4, 1.4, 0, 0.95).rotate((0, 0, rng.uniform(-14, 14))).translate((6.4, 1.2, h - 0.05 + 0.9 * i)))
    m += [cyl(6.6, 1.1, h + 2.6, 0.95, 0.9, 16)]
    m += [lathe([(0, -0.1), (1.0, -0.1), (1.3, 0.8), (1.3, 1.6), (0.75, 1.6), (0.75, 1.1), (0, 1.1)], 4.2, -2.0, h, 20), rod((4.3, -2.0, h + 1.2), (5.4, -2.6, h + 3.2), fdm_pick(0.42, 0.55), 10)]
    m += [lathe([(0, -0.1), (0.9, -0.1), (0.9, 0.6), (0.55, 1.0), (0.55, 1.8), (0.85, 2.4), (0, 2.9)], x, q, h, 16) for x, q in ((7.4, -2.5), (3.4, 1.6))]
    # step and seat
    m += [box(-5.4, 5.4, d - 0.1, d + 8.0, -0.3, 2.4), box(-6.4, 6.4, d - 0.1, d + 8.0, -0.3, 1.2)]
    ys = d + 5.4
    m += [box(-3.0, 3.0, ys - 2.2, ys + 1.6, 2.2, 9.0), box(-3.4, 3.4, ys - 2.6, ys + 1.6, 8.2, 9.4), hull([(s * a, q, z) for s in (-1, 1) for q in (ys + 0.4, ys + 2.0) for a, z in ((3.2, 9.0), (3.4, 19.0), (1.2, 23.0))])]
    m += [horn([(s * 3.0, ys + 1.2, 18.0), (s * 4.6, ys + 1.0, 20.0), (s * 4.0, ys + 1.0, 24.4)], 1.0, TIP(), seg=12) for s in (-1, 1)] + [mark(2, 1.9, ys - 0.4, ys + 0.8, ring=False).translate((0, 0, 17.6))]
    m += [box(s * 3.0 - 0.7, s * 3.0 + 0.7, ys - 2.4, ys + 1.0, 9.0, 12.0) for s in (-1, 1)]
    return U(m)


def vault_door(R=7.0):
    """Round vault door in its iron frame (face-local, centred on (0, 0)): stepped plates, twelve bolts, a claw-spoked wheel, two
    hinges."""
    r = fdm_pick(0.6, 0.72)
    m = [box(-R - 2.2, R + 2.2, -1.0, 0.5, -R - 2.0, R + 2.2), cyl_y(0, 0, R + 1.4, -1.8, 0.5, 48), cyl_y(0, 0, R, -2.8, 0.5, 48), cyl_y(0, 0, R * 0.72, -3.5, 0.5, 40)]
    m += [ball(s * (R + 1.2), -1.0, t * (R + 1.1), 0.8, seg=12) for s in (-1, 1) for t in (-1, 1)]
    for k in range(12):
        a = 2 * math.pi * k / 12
        m.append(ball((R * 0.86) * math.cos(a), -2.8, (R * 0.86) * math.sin(a), 0.72, seg=10))
    for k in range(5):
        a = 2 * math.pi * k / 5 + 0.3
        c, s = math.cos(a), math.sin(a)
        m.append(horn([(0.4 * c, -4.6, 0.4 * s), (2.2 * c, -4.8, 2.2 * s), (R * 0.62 * c, -4.8, R * 0.62 * s)], r + 0.1, r, seg=10))
        m.append(ball(R * 0.62 * c, -4.8, R * 0.62 * s, 0.95, seg=12))
    m += [cyl_y(0, 0, 1.5, -5.4, -3.0, 20), cyl_y(0, 0, 2.2, -4.0, -3.0, 20)]
    m += [box(-R - 2.4, -R * 0.45, -3.3, 0.5, z - 0.9, z + 0.9) for z in (-R * 0.42, R * 0.42)] + [cyl(-R - 1.4, -1.6, z - 1.7, 1.2, 3.4, 16) for z in (-R * 0.42, R * 0.42)]
    return U(m)


def contract_relief(w, h, y=0.0):
    """Unrolled contract hung on a face: rollers at the head and foot, lines of letters, a wax seal with ribbons; foot at z = 0."""
    m = [hull([(s * w / 2, y + a, z) for s in (-1, 1) for a, z in ((0.4, 0.6), (-0.9, 0.6), (0.4, h - 0.6), (-0.9, h - 0.6))])]
    m += [cyl_x(y - 0.7, z, 1.15, -w / 2 - 0.7, w / 2 + 0.7, 18) for z in (0.6, h - 0.6)]
    m += [ball(s * (w / 2 + 0.9), y - 0.7, z, 0.95, seg=12) for s in (-1, 1) for z in (0.6, h - 0.6)]
    g = fdm_pick(2.0, 2.6)
    lw = fdm_pick(0.62, 1.0)
    n = max(2, int((w - 1.2) / (g + 0.5)))
    z, k = h - 2.6 - g, 0
    while z > 5.6:
        m += [glyph(k + 5 * i, g - 0.1, g, y - 1.45, y - 0.5, lw).translate(((i - (n - 1) / 2) * (w - 1.0) / n, 0, z)) for i in range(n if z > 9.0 else n - 1)]
        z -= g + 0.75
        k += 3
    m += [cyl_y(w * 0.2, 3.6, 2.0, y - 1.8, y, 20), cyl_y(w * 0.2, 3.6, 1.15, y - 2.3, y, 6)] + [hull([(w * 0.2 + s * 0.4 + a, y + b, c) for b in (-1.3, 0) for a, c in ((-0.6, 3.0), (0.6, 3.0), (s * 0.7 - 0.6, -1.0), (s * 0.7 + 0.6, -0.4))]) for s in (-1, 1)]
    return U(m)


def bench(L, rng):
    """Waiting bench against a wall (face-local): plank seat on claw feet under a studded back board."""
    m = [box(-L / 2, L / 2, -4.2, 0.4, 4.4, 5.8), box(-L / 2, L / 2, -0.8, 0.4, 5.6, 11.0), cyl_x(-0.5, 11.0, 0.95, -L / 2, L / 2, 14)]
    for u in (-L / 2 + 1.6, 0.0, L / 2 - 1.6):
        m += [hull([(u + a, y, z) for a in (-0.8, 0.8) for y, z in ((0.4, -0.3), (-2.6, -0.3), (-4.0, 4.6), (0.4, 4.6))]), ball(u, -2.9, 0.4, 1.0, (1.1, 1.2, 0.8), 12), ball(u, -0.8, 8.4, 0.75, seg=10)]
    return U(m)


def queue_rail(pts, z=PH):
    """Rail on turned posts along pts: horned finials, an iron bar at hand height and a chain-look bar below it."""
    r = fdm_pick(0.55, 0.66)
    m = []
    for x, y in pts:
        m += [lathe([(0, -0.3), (1.5, -0.3), (1.5, 0.5), (0.8, 1.2), (0.7, 7.6), (1.1, 8.1), (1.1, 8.9), (0, 8.9)], x, y, z, 18), skull(x, y, z + 8.8, fdm_pick(1.15, 1.35), horns=False)]
    for a, b in zip(pts[:-1], pts[1:]):
        m += [rod((*a, z + 7.6), (*b, z + 7.6), r, 12), rod((*a, z + 4.0), (*b, z + 4.0), r, 12)]
        n = max(2, int(math.dist(a, b) / 1.7))
        m += [ball(a[0] + (b[0] - a[0]) * (k + 0.5) / n, a[1] + (b[1] - a[1]) * (k + 0.5) / n, z + 4.0, r + 0.22, seg=10) for k in range(n)]
    return U(m)


def contract_archive(seed=242):
    """Contract Archive (#242), 2x2. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    ZW = 50.0
    r = (-22.2, 22.2, -22.2, 22.3)
    inn = inset(r, 3.0)                                               # (-19.2, 19.2, -19.2, 19.3)
    lim = box(-25.2, 25.2, -25.2, 25.2, 0, 200)
    du, vx = -3.0, 10.6                                               # door axis, vault axis
    nb = lambda u, z0, w, h: pointed_shape(u, z0, w, h, -9, 9, grow=2.0)
    clear = {"front": [box(9.2, 19.0, -9, 9, 9.4, 38.0)], "back": [box(-vx - 9.6, -vx + 9.6, -9, 9, 0, 23.0), nb(11.0, 5.0, 10.0, 20.0)], "left": [nb(-11.4, 6.0, 10.4, 21.0), nb(11.4, 6.0, 10.4, 21.0), box(-4.6, 4.6, -9, 9, 13.0, 38.5)]}
    wins = [("front", -16.6, 21.0, 3.4, 13.0), ("back", -vx, 27.0, 4.0, 12.0), ("right", -10.6, 21.0, 4.0, 14.0), ("right", 10.6, 21.0, 4.0, 14.0)]
    m, cut, ins = shell(r, ZW, rng, (du, 15.0, 33.0), wins, (), clear, claws=(("right", 0.0, 42), ("right", 19.6, 30), ("right", -19.6, 30)), k0=2, plate=(25.2, 25.2))
    add = []
    # signatories in chains on the blind walls, each in a pointed niche
    for f, u in (("left", -11.4), ("left", 11.4), ("back", 11.0)):
        fr = D(U([pointed_shape(u, 4.6, 10.0, 20.4, -1.5, 0.5, grow=1.2), pointed_shape(u, 4.6, 10.0, 20.4, -0.9, 0.5, grow=2.4)]), [pointed_shape(u, 5.8, 10.0, 19.2, -9, 9)])
        add += [outer(U([fr, chained_figure(rng, 1 if u > 0 else 2).translate((u, 0.1, 5.7))]), f, r)]
        add += [outer(U([hull([(u + s * a, y, z) for s in (-1, 1) for a, y, z in ((3.4, 0.3, 19.4), (3.4, -0.9, 19.4), (0.6, 0.3, 22.6), (0.6, -0.9, 22.6))]), glyph(6, 2.4, 2.4, -1.4, -0.4).translate((u, 0, 19.6))]), f, r)]
    add += [outer(contract_relief(7.6, 24.0).translate((14.1, 0, 12.0)), "front", r), outer(contract_relief(7.0, 21.0).translate((0, 0, 15.6)), "left", r)]
    ins.append(outer(horned_mask(0.86).translate((du, -1.2, PH + 35.6)), "front", r))
    # letter box: a mask with an open mouth under the front window
    add += [outer(U([horned_mask(0.8).translate((-17.4, -0.2, 12.6)), box(-20.4, -14.4, -1.0, 0.4, 4.0, 7.2), box(-19.6, -15.2, -1.7, 0.4, 5.0, 6.2)]), "front", r)]
    # strong room: riveted plates over the vault, chained shut
    sr = [box(-vx - 9.0, -vx + 9.0, -1.0, 0.4, PH - 0.3, 22.0)] + [box(-vx + a - 0.9, -vx + a + 0.9, -1.7, 0.4, PH - 0.3, 22.0) for a in (-8.1, 0, 8.1)] + [box(-vx - 9.0, -vx + 9.0, -1.7, 0.4, z, z + 1.8) for z in (PH, 11.0, 20.4)]
    sr += [ball(-vx + a, -1.7, z + 0.9, 0.7, seg=10) for a in (-8.1, -4.0, 0, 4.0, 8.1) for z in (PH, 11.0, 20.4)] + [ball(-vx + a, -1.7, z, 0.7, seg=10) for a in (-8.1, 8.1) for z in (7.4, 16.6)]
    sr += [hull([(-vx + s * 2.6, y, z) for s in (-1, 1) for y, z in ((0, 9.4), (-2.4, 9.4), (0, 14.4), (-2.4, 14.4))]), cyl_y(-vx, 12.4, 0.95, -2.9, 0, 14), hull([(-vx + a, y, z) for y in (-2.9, 0) for a, z in ((-0.35, 12.0), (0.35, 12.0), (-0.75, 10.0), (0.75, 10.0))])]
    sr += [limb([(-vx + s * 1.7, -1.5, 14.0), (-vx + s * 1.7, -1.5, 16.0), (-vx, -1.5, 17.4)], 0.75, 12) for s in (-1, 1)]
    for s, t in ((-1, 1), (1, 1), (-1, -1), (1, -1)):
        n = 6
        sr += [ball(-vx + s * (2.4 + 5.6 * k / n), -1.5, 12.0 + t * (1.6 + 6.4 * k / n), 0.95, ((1.15, 0.8, 0.7) if k % 2 else (0.8, 0.8, 1.1)), 12) for k in range(n + 1)]
    add += [outer(U(sr), "back", r)]
    add += [outer(soul_face(*q), f, r) for f, q in (("right", (-10.6, 10.0, 1, 1.0, 4)), ("right", (10.6, 10.0, 2, 1.0, -5)), ("back", (11.0, 32.0, 1, 1.0, 0)), ("left", (-11.4, 33.4, 0, 0.95, -6)), ("left", (11.4, 33.4, 0, 0.95, 6)), ("front", (14.1, 7.0, 0, 0.8, 0)))]
    # ---- interior
    ztop = ZW - 4.8
    for a, b, q, k in ((-16.8, -14.6, 8, 4.4), (-16.6, -8.0, -12, 5.6), (-17.2, -1.4, 20, 4.8), (-16.6, 6.2, 4, 5.4), (-16.8, 12.6, -18, 5.0), (-9.4, 16.8, 80, 5.2), (-2.6, 17.0, 100, 4.6)):      # rolls that found no hole
        v = (0.5 * k * math.sin(math.radians(q)), 0.5 * k * math.cos(math.radians(q)))
        ins.append(rod((a - v[0], b - v[1], ztop + 0.9), (a + v[0], b + v[1], ztop + 0.9), 1.05, 16))
    ins += [inner(scroll_case(33.0, ztop, rng).translate((-1.0, 0, 0)), "left", inn), inner(scroll_case(15.6, ztop, rng, z0=PH + 26.0, cols=3).translate((-6.6, 0, 0)), "back", inn)]
    ins += [clerk_desk(rng).translate((-4.4, 8.4, PH)), ladder((-14.0, -16.9, PH - 0.2), (-15.0, -16.9, PH + 34.0))]
    ins += [inner(vault_door(6.4).translate((vx - 0.2, 0, PH + 9.6)), "back", inn)]
    ins += [inner(bench(18.0, rng).translate((5.0, 0, PH)), "right", inn), queue_rail([(11.9, -13.0), (11.9, -8.2), (11.9, -3.4), (11.9, 1.4)])]
    ins += [wraith(16.6, -1.6, -90, 1, PH, 0.72)]
    # notices over the bench, a torch, faces between the vault and the window
    ins += [inner(U([box(-6.0, 6.0, -0.8, 0.5, PH + 13.6, PH + 18.0)] + [box(u - 1.4, u + 1.4, -1.5, 0.3, PH + 14.2, PH + 17.4) for u in (-4.0, 0, 4.0)] + [glyph(k, 1.9, 2.2, -2.1, -1.0, fdm_pick(0.62, 0.95)).translate((u, 0, PH + 14.7)) for k, u in ((2, -4.0), (7, 0), (12, 4.0))]).translate((5.0, 0, 0)), "right", inn)]
    ins += [inner(torch(PH + 25.0).translate((u, 0, 0)), f, inn) for f, u in (("right", 0.0), ("front", -9.0))]
    ins += [inner(soul_face(*q), f, inn) for f, q in (("right", (-14.6, 12.0, 0, 0.9, 5)), ("right", (0.0, 37.0, 0, 0.9, 0)), ("front", (-13.6, 14.0, 1, 0.8, 4)), ("front", (-12.0, 38.0, 0, 0.9, -5)), ("front", (15.0, 26.0, 0, 0.85, 4)))]
    # umbrella-stand of rejected scrolls by the door
    ins += [lathe([(0, -0.3), (2.0, -0.3), (2.4, 3.0), (2.4, 4.4), (1.5, 4.4), (1.5, 3.6), (0, 3.6)], 11.0, -17.2, PH, 22)] + [rod((11.0 + a * 0.4, -17.2 + b * 0.4, PH + 2.6), (11.0 + a, -17.2 + b, PH + h), 0.8, 12) for a, b, h in ((1.1, 0.2, 8.6), (-0.9, 0.8, 9.6), (-0.1, -1.1, 7.6))]
    base = U([D(U(m + add), cut)] + ins) ^ lim
    # ---- roof: steep hip under a great balance
    yc = (r[2] + r[3]) / 2
    rd = (-3.0, 3.0, yc - 3.0, yc + 3.0)
    roof, core = hip_cover(r, inn, ZW, 24.0, rd, rng, layers=6, ribs=((0.0,), (yc,)))
    zt = ZW + 27.0
    x = [frustum((-3.9, 3.9, yc - 3.9, yc + 3.9), zt - 2.2, (-3.9, 3.9, yc - 3.9, yc + 3.9), zt - 0.4), frustum((-3.9, 3.9, yc - 3.9, yc + 3.9), zt - 0.41, (-2.4, 2.4, yc - 2.4, yc + 2.4), zt + 1.6)]
    x += [turn(horn([(0, -3.2, zt - 1.4), (0, -4.8, zt + 0.4), (0, -4.6, zt + 4.0)], 1.1, TIP(), seg=12), 0, 0, 90 * k + 45).translate((0, yc, 0)) for k in range(4)]
    x += [balance(13.0, 9.6, 0.35).translate((0, yc, zt + 1.4))]
    # dormers with a hanging seal
    for k in range(4):
        g = D(U([pointed_shape(0, ZW + 5.0, 6.4, 10.4, -18.2, -5.0, grow=1.3), hull([(q, y, z) for q in (-5.0, 5.0) for y, z in ((-18.7, ZW + 4.4), (-18.7, ZW + 5.8), (-8.0, ZW + 4.4), (-8.0, ZW + 5.8))])]), [pointed_shape(0, ZW + 5.9, 6.0, 9.2, -30, -17.0)])
        g = U([g, soul_face(0, ZW + 10.0, 0, 0.8).translate((0, -17.2, 0)) if k % 2 else mark((k // 2) * 2 + 1, 2.0, -18.2, -16.8, ring=False).translate((0, 0, ZW + 9.4))] + [hook([(q * 3.6, -16.6, ZW + 11.0), (q * 6.6, -17.4, ZW + 12.0), (q * 5.4, -17.0, ZW + 16.4)], 1.15, TIP(), 9, 12) for q in (-1, 1)])
        x.append(turn(g, 0, 0, 90 * k).translate((0, yc, 0)))
    roof = D(U([roof] + x), [core]) ^ (lim ^ box(-99, 99, -99, 99, ZW - 1.7, 200))
    return {"base": base, "roof": roof}


contract_archive.open_view = (("roof",),)
contract_archive.open_el = 57.0
contract_archive.open_az = (("from S", 0.0), ("from E", -90.0), ("from N", 180.0), ("from W", 90.0))


HELL_INDUSTRY = {
    "hell_hell_forge": ("Soul Forge", (3, 2), soul_forge),
    "hell_war_machine": ("War Machine Yard", (3, 3), war_yard),
    "hell_contract_office": ("Contract Archive", (2, 2), contract_archive),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_industry.py",
#  "items": [
#   {"id": "village:hell_contract_office", "name": "Contract Archive", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_contract_office.jpg", "function": "contract_archive",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_hell_forge", "name": "Soul Forge", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_hell_forge.jpg", "function": "soul_forge",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_war_machine", "name": "War Machine Yard", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/hell_war_machine.jpg", "function": "war_yard",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
