"""Shadow Demon, Medium, 25 mm base: a winged demon of living darkness, crouched on a broken column and reaching
down to pinch out the last lantern.

It squats on the jagged stump, talons hooked over its edge, ragged wings raised. The right arm, too long for the body,
reaches down past the knees to the lantern's flame, which is dragged upward toward the claws; the left claw is lifted
high and open. Smoke peels off its back and heels and coils down the column, and the tail hangs behind it.

Head: a long, narrow skull with a split grin of needle teeth, hollow sockets with an ember in each, long horns swept
back and a pair of small ones under them.
Body: starved, with a ribbed chest, a pinched waist, a knobbed spine and digitigrade legs.
Wings: `imp.Panel` webs between an arm and three fingers, the free edges deeply torn.

Base (flagstone): the fluted column stump with its fallen capital and a drum, the lantern standing on a low block, and
the broken sword of whoever carried it.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.imp import Panel, _Cyl
from detailed.membrane import polyline
from detailed.shadow import _ribbon
from detailed.spined_devil import GROW, _claw, _flame, _horn, _limb, _slab, _taper, _tip
from detailed.undead import Tube, ik, spline

META = {"name": "Shadow Demon", "diam": 25.0, "size": "M", "height": 24.0, "color": (92, 80, 116)}
TAGS = {"category": "monster", "race": "shadow demon", "creature_type": "fiend", "role": "ambusher",
        "weapons": ["claws", "fangs"], "gear": ["lantern", "broken column", "broken sword"], "armor": "none",
        "features": ["wings", "horns", "tail", "smoke", "wisps", "eye embers", "claws", "digitigrade"],
        "pose": "crouched on a broken column, reaching down to snuff a lantern"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _wing(f, sx, P):
    """Raised ragged wing: arm, thumb hook, three fingers and torn webs between them."""
    tm = config.fdm_pick(0.7, 0.95)
    q = lambda x, y, z: P(sx * x, y, z)  # noqa: E731
    sh, el, wr = q(1.4, 3.0, 18.6), q(5.0, 5.6, 22.2), q(6.6, 5.0, 27.6)
    fing = [[wr, q(8.4, 4.6, 29.8), q(10.2, 3.6, 31.4)], [wr, q(9.4, 5.4, 26.6), q(11.0, 4.2, 23.0)],
            [wr, q(8.6, 6.8, 22.0), q(9.0, 6.6, 16.0)]]
    low = [sh, q(2.2, 4.8, 15.4), q(3.4, 5.8, 12.0)]
    hint = (0, 1, 0)
    mid = q(5.4, 7.0, 15.6)
    panels = [Panel(polyline(fing[0]), polyline(fing[1]), tm, 10, 6, 0.34, 0.4, hint),
              Panel(polyline(fing[1]), polyline(fing[2]), tm, 10, 6, 0.36, 0.45, hint),
              Panel(polyline([el, wr] + fing[2][1:]), polyline([el, mid]), tm, 12, 6, 0.22, 0.4, hint),
              Panel(polyline([sh, el, mid]), polyline(low), tm, 12, 6, 0.3, 0.55, hint)]
    for p in panels:
        for _op, s, k in p.ops():
            f.add(s, k)
    f.add(Tube([sh, (sh + el) / 2, el], [1.2, 0.95, 0.75]), 0.4)
    f.add(Tube([el, (el + wr) / 2 + [sx * 0.3, 0, 0], wr], [0.75, 0.66, 0.66]), 0.15)
    f.add(Sphere(el, 0.88), 0.15)
    f.add(Sphere(wr, 0.85), 0.15)
    r = config.fdm_pick(0.0, 0.06)
    for g in fing + [[el, mid]]:
        e = _n(g[-1] - g[-2])
        Q = spline(g + [g[-1] + e * 0.6], 6)
        f.add(Tube(Q, _taper(0.6 + r, 0.4, len(Q), 1.5)), 0.12)
    _horn(f, [wr, wr + [-sx * 0.3, -1.1, 1.0], wr + [-sx * 0.3, -2.2, 0.8]], 0.65, 0.24, 0.12)


def _lantern(f, c):
    """Square-framed lantern standing at c (its foot), with a flame dragged up and back toward the claws."""
    post = config.fdm_pick(0.34, 0.48)
    f.add(Box(c + [0, 0, 0.35], (1.5, 1.5, 0.4), 0.15), 0.0)
    for x in (-1.15, 1.15):
        for y in (-1.15, 1.15):
            f.add(Cone(c + [x, y, 0.5], c + [x, y, 3.9], post, post), 0.05)
    f.add(Box(c + [0, 0, 3.95], (1.55, 1.55, 0.32), 0.15), 0.05)
    f.add(Cone(c + [0, 0, 0.5], c + [0, 0, 1.5], 0.55, 0.5), 0.05)  # candle
    _flame(f, c + [0, 0, 1.85], 1.9, 0.62, 1.3)
    f.add(Cone(c + [0, 0, 4.1], c + [0, 0, 4.8], 1.1, 0.45), 0.08)  # cap
    f.add(Torus(c + [0, 0, 5.35], (0, 1.0, 0), 0.65, config.fdm_pick(0.3, 0.45)), 0.08)


def build(seed=1159):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 34.0), config.vox(config.fdm_pick(0.128, 0.138)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    n3, n1 = Noise3(2.4, seed + 1), Noise3(0.8, seed + 2)
    stone = lambda X, Y, Z: 0.16 * n3(X, Y, Z) + 0.08 * n1(X, Y, Z)  # noqa: E731

    # ---- trunk: hips low, starved chest thrown forward
    pelvis, chest = P(0, 2.8, 14.0), P(0, 0.9, 18.4)
    Mc = rot_matrix(28, 0, 0)
    C = Local(chest, Mc)
    f.add(Ellipsoid(pelvis, (1.9, 1.6, 1.7)), 0.0)
    f.add(Ellipsoid(P(0, 2.4, 15.8), (1.35, 1.2, 2.2), rot_matrix(20, 0, 0)), 0.9)
    f.add(C.ell((0, 0, 0.1), (2.8, 2.0, 2.5)), 0.9)
    f.add(C.ell((0, 0.9, 1.2), (3.0, 1.7, 1.7)), 0.7)
    for sx in (-1, 1):
        for j in range(3):  # ribs
            z = -0.2 - 0.8 * j
            f.add(Tube(spline([C.p((sx * 2.7, 0.4, z + 0.5)), C.p((sx * 2.2, -1.35, z)), C.p((sx * 0.8, -2.0, z + 0.3))], 5),
                       np.full(11, 0.32)), 0.15)
    f.add(C.cone((0, -1.95, 0.9), (0, -1.75, -1.2), 0.34, 0.34), 0.2)  # breastbone
    for y, z in ((1.7, 2.3), (2.2, 1.0), (2.1, -0.4), (1.7, -1.8), (1.3, -3.1)):  # spine knobs
        _horn(f, [C.p((0, y - 0.5, z)), C.p((0, y + 0.6, z + 0.2)), C.p((0, y + 1.2, z + 0.9))], 0.6, 0.25, 0.25)
    # ---- legs: folded, talons hooked over the front of the stump
    for sx in (-1, 1):
        hip, knee = P(sx * 1.4, 2.7, 14.0), P(sx * 4.3, -0.9, 17.2)
        hock, foot = P(sx * 3.0, 3.3, 12.0), P(sx * 2.3, -0.9, 10.3)
        _limb(f, hip, knee, ((0, 1.5), (0.4, 1.35), (0.85, 0.85), (1, 0.9)), 0.6)
        _limb(f, knee, hock, ((0, 0.85), (0.35, 0.95), (0.8, 0.6), (1, 0.65)), 0.2)
        _limb(f, hock, foot, ((0, 0.65), (0.5, 0.6), (1, 0.75)), 0.2)
        f.add(Sphere(knee, 0.95), 0.15)
        f.add(Ellipsoid(foot, (1.1, 1.2, 0.75)), 0.3)
        for t in (-1, 0, 1):
            a = foot + [t * 0.55, -0.5, 0]
            _horn(f, [a, a + [t * 0.45, -1.2, 0.35], a + [t * 0.7, -2.1, -0.2], a + [t * 0.7, -2.4, -1.5]], 0.68, 0.3, 0.12, 2.3)
    # ---- arms: the right one long and low to the lantern, the left lifted and open
    lamp = P(-3.6, -7.8, 2.6)
    for sx, wr, pole, a0, a1 in ((-1, P(-4.6, -7.0, 10.8), (-1.0, 0.5, 0.4), 6.8, 6.4),
                                 (1, P(8.0, -4.6, 21.0), (0.8, 0.6, -1.0), 5.0, 5.0)):
        sh = C.p((sx * 2.9, -0.1, 1.5))
        el = ik(sh, wr, a0, a1, pole)
        f.add(Sphere(sh, 1.3), 0.45)
        _limb(f, sh, el, ((0, 1.05), (0.45, 0.9), (0.9, 0.65), (1, 0.75)), 0.3)
        _limb(f, el, wr, ((0, 0.72), (0.3, 0.88), (0.85, 0.56), (1, 0.62)), 0.2)
        f.add(Sphere(el, 0.82), 0.12)
        o = _n(el - (sh + wr) / 2)
        _horn(f, [el, el + o * 1.3 + UP * 0.2, el + o * 2.3 + UP * 1.1], 0.6, 0.24, 0.15)
        if sx < 0:
            _claw(f, wr, lamp + UP * 3.6 - wr, (0.4, 0.3, -0.8), 2.9)
        else:
            _claw(f, wr, (0.25, -0.55, 0.8), (-0.6, -0.7, -0.2), 3.0)
    # ---- wings
    for sx in (-1, 1):
        _wing(f, sx, P)
    # ---- tail: down behind the stump, its barbed end lifting clear to one side
    tail = spline([pelvis + [0, 0.6, -0.2], P(0.4, 6.4, 12.4), P(1.8, 8.0, 8.6), P(4.4, 7.4, 6.4), P(7.0, 4.6, 6.0),
                   P(8.4, 1.2, 7.6), P(8.4, -0.8, 10.0)], 8)
    f.add(Tube(tail, np.interp(np.linspace(0, 1, len(tail)), [0, 0.15, 0.55, 1], [1.2, 0.95, 0.72, 0.52])), 0.4)
    tip, td = tail[-1], _n(tail[-1] - tail[-4])
    side = _n(np.cross(td, (0, 1.0, 0)))
    for g in (-1, 0, 1):
        e = _n(td + side * g * 0.9)
        _horn(f, [tip - td * 0.3, tip + e * 1.2, tip + e * (2.6 if g == 0 else 1.9) - td * 0.2 * abs(g)], 0.62, 0.24, 0.2)
    # ---- head: narrow skull thrust forward and tipped down at the light
    hc = P(-0.3, -3.1, 21.7)
    Mh = rot_matrix(2, 0, -10)
    K = Local(hc, Mh, 1.22)
    f.add(Cone(C.p((0, -0.2, 1.9)), K.p((0, 0.8, -0.3)), 1.5, 1.3), 0.6)
    f.add(K.ell((0, 0.2, 0.5), (1.85, 2.1, 1.75)), 0.4)
    f.add(K.ell((0, -1.45, -0.35), (1.4, 1.35, 0.9)), 0.35)  # muzzle
    jaw = rot_matrix(20, 0, 0)
    f.add(K.ell((0, -1.05, -2.05), (1.3, 1.75, 0.62), jaw), 0.25)
    f.add(K.cone((0, -2.2, -2.45), (0, -2.9, -3.2), 0.55, _tip(0.26)), 0.2)  # chin barb
    for sx in (-1, 1):
        f.add(K.cone((sx * 1.3, 0.2, -0.4), (sx * 1.05, -0.6, -1.85), 0.6, 0.5), 0.25)
    f.sub(K.ell((0, -2.15, -1.33), (1.45, 1.7, 0.62), rot_matrix(9, 0, 0)), 0.08)  # grin
    for sx in (-1, 1):
        f.sub(K.ell((sx * 0.82, -1.75, 0.45), (0.72, 0.8, 0.55), rot_matrix(0, sx * -22, 0)), 0.08)
        f.add(K.sphere((sx * 0.8, -1.26, 0.42), config.fdm_pick(0.34, 0.38)), 0.02)  # ember
        f.add(K.cone((sx * 0.2, -2.0, 0.95), (sx * 1.75, -1.15, 1.6), 0.3, 0.34), 0.1)  # brow
        for x, ln in ((0.95, 0.75), (0.35, 0.4)):
            f.add(K.cone((sx * x, -2.55 + 0.4 * x, -0.75), (sx * x, -2.65 + 0.4 * x, -0.8 - ln), 0.3, _tip(0.24)), 0.04)
        f.add(K.cone((sx * 0.68, -2.3, -2.15), (sx * 0.7, -2.45, -1.55), 0.36, _tip(0.22)), 0.06)
        # long horns swept back and up, small ones below
        _horn(f, [K.p((sx * 1.0, -0.6, 1.5)), K.p((sx * 2.3, 0.2, 3.1)), K.p((sx * 3.3, 1.8, 3.7)), K.p((sx * 3.5, 3.4, 3.4)),
                  K.p((sx * 3.4, 4.4, 4.4))], 0.85, 0.26, 0.2, 1.4)
        _horn(f, [K.p((sx * 1.5, 0.3, 0.2)), K.p((sx * 2.8, 1.1, 0.4)), K.p((sx * 3.5, 2.3, 1.4))], 0.6, 0.24, 0.2)
    # ---- smoky hide
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.6
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    f.d[band] += (0.09 * Noise3(1.4, seed + 3)(Xb, Yb, Zb) + 0.04 * Noise3(0.6, seed + 4)(Xb, Yb, Zb)).astype(np.float32)
    # ---- smoke peeling off elbows, heels and the small of the back
    for sx in (-1, 1):
        _ribbon(f, P(sx * 3.2, 3.3, 11.8), (sx * 0.8, 0.7, -0.5), (0, 0, 1), 5.0, sign=-1.0, w0=1.05, curl=0.45, twist=sx * 0.8)
        _ribbon(f, P(sx * 1.8, 3.6, 16.0), (sx * 0.6, 1.0, 0.1), (0, 0, 1), 4.8, sign=1.0, w0=1.1, curl=0.42, twist=-sx * 0.6)
    # ---- the column stump, fluted and broken, with smoke wound down it
    cx, cy = 0.0, 1.5
    for r, z0, z1 in ((4.9, -0.6, 1.1), (4.3, 1.0, 2.0)):
        f.add(Displace(Ellipsoid(P(cx, cy, (z0 + z1) / 2), (r, r, (z1 - z0))), stone, 0.25), 0.05)
    f.add(_slab((cx, cy), 3.3, H + 1.5, H + 8.6, (0.16, -0.05), seed + 5, stone), 0.1)
    f.add(_slab((cx - 0.2, cy - 0.1), 2.9, H + 8.0, H + 9.9, (-0.12, 0.08), seed + 6, stone), 0.1)
    for j in range(12):  # flutes
        a = 2 * math.pi * j / 12
        u = np.array([math.cos(a), math.sin(a), 0])
        f.sub(Cone(P(cx, cy, 2.4) + u * 3.45, P(cx, cy, 7.6) + u * 3.45, 0.5, 0.5), 0.08)
    coil = []
    for t in np.linspace(0, 1, 44):
        a = -0.4 + 7.0 * t
        rr = 3.3 + 0.35 * t
        coil.append(P(cx + rr * math.cos(a), cy + rr * math.sin(a), 9.6 - 8.6 * t))
    f.add(Tube(coil, np.interp(np.linspace(0, 1, 44), [0, 0.2, 0.8, 1], [0.5, 0.85, 0.65, 0.4])), 0.45)
    # ---- lantern on a low block
    f.add(Displace(Box(P(-3.6, -7.8, 1.0), (2.2, 2.0, 1.6), 0.35, rot_matrix(0, 0, 17)), stone, 0.3), 0.15)
    _lantern(f, lamp)
    # ---- broken sword
    a, b = P(3.0, -10.0, 0.45), P(7.4, -6.2, 0.45)
    d = _n(b - a)
    s = _n(np.cross(d, UP))
    M = np.stack([s, d, UP], 1)
    f.add(Sphere(a, 0.75), 0.05)
    f.add(Cone(a, a + d * 1.9, 0.55, 0.55), 0.05)
    f.add(Cone(a + d * 1.9 - s * 1.5, a + d * 1.9 + s * 1.5, 0.52, 0.52), 0.1)
    f.add(Box(a + d * 3.6, (0.75, 1.7, 0.45), 0.2, M), 0.1)
    f.add(Box(a + d * 6.4 + s * 0.7, (0.72, 0.9, 0.4), 0.2, rot_matrix(0, 0, 28) @ M), 0.05)
    # ---- fallen capital and drum, loose stones
    f.add(Displace(Box(P(8.2, 4.4, 1.2), (1.9, 1.9, 1.3), 0.4, rot_matrix(14, -8, 33)), stone, 0.3), 0.15)
    f.add(Displace(_Cyl(P(-8.1, 2.5, 1.6), np.array([0.3, 1.0, -0.04]), 1.9, 2.3, 0.3), stone, 0.3), 0.15)
    for t in (-1.0, 1.0):  # joint grooves round the drum
        f.sub(Torus(P(-8.1, 2.5, 1.6) + _n(np.array([0.3, 1.0, -0.04])) * t, (0.3, 1.0, -0.04), 2.0, 0.35), 0.05)
    for x, y, r in ((-7.8, -3.8, 0.8), (8.9, -2.4, 0.9), (-3.8, 8.8, 0.9), (2.4, 9.2, 0.7), (1.0, -8.6, 0.6)):
        f.add(Displace(Ellipsoid(P(x, y, 0.15), (r * 1.2, r, r * 0.8), rot_matrix(8, 11, 53 * x)), stone, 0.3), 0.2)
    if config.FDM:
        f.d -= GROW
    # ---- trim to the base
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(K.p((0, 0.2, 2.25))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the horns or wings, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shadow_demon.py",
#  "items": [
#   {"id": "detail:shadow_demon", "name": "Shadow Demon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/shadow_demon.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["claws", "digitigrade", "eye embers", "horns", "smoke", "tail", "wings", "wisps"],
#     "gear": ["broken column", "broken sword", "lantern"],
#     "pose": ["crouched on a broken column, reaching down to snuff a lantern"],
#     "race": ["shadow demon"],
#     "role": ["ambusher"],
#     "weapons": ["claws", "fangs"]}}
#  ]}
# ///
