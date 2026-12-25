"""Oilliphéist, Large, 50 mm base: the great water serpent of Irish folklore (Irish), a dragon-like monster
of the loughs and rivers (Irish ollphéist, "great beast"). Saint Patrick is said to have driven the
oilliphéisteanna out of Ireland; one, fleeing, gouged out the bed of the River Shannon, and the Caoránach,
mother of demons, was slain in Lough Derg, whose water ran red with its blood. Here it rears out of a lough
in an arch, its humps and tail breaking the surface behind it, and bends its horned head down over a
fishermen's currach it has smashed, beside a rock islet with an old cross-slab.

Built here:
- Body: one seamless spline tube (`undead.tube_chunks`, as the Jörmungandr's), from the head to the tail
  tip: the neck rises out of the water at the back and arches forward over the base, the head hanging down
  toward the front left; behind, two humps break the lough and the tail curls up out of the water at the
  back left.
- Head, teeth, horns and scale texture from the Young Dragon (`young_dragon.py`), the jaws gaping.
- Mane: a ragged crest of long, swept-back bristles down the neck, in three rows, shortening to a single
  row of short bristles along the humps and tail.
- Water (rocky base): a calm lough over the whole base with ripple rings where the coils break it; a clump
  of reeds and a bulrush at the back right.
- The currach: a hide boat swamped and rolled on its side under the head, its side stove in, two thwarts
  across it, and its oar floating beside it.
- The islet at the front right: a low rock with a standing cross-slab, a ring-headed cross incised on its
  face.

FDM: thicker bristles, reed blades and hull, the incised cross cut wider and shallower.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, field_from_ops, rot_matrix
from detailed import young_dragon as yd
from detailed.canine import FlatCone, _n, _tip
from detailed.folk import Torus
from detailed.undead import tube_chunks

META = {"name": "Oilliphéist", "diam": 50.0, "size": "L", "height": 22.0, "color": (52, 74, 66)}
TAGS = {"category": "monster", "race": "oillipheist", "creature_type": "dragon", "role": "lake serpent",
        "weapons": ["bite"], "gear": [], "armor": "scale",
        "features": ["water serpent", "lake monster", "horns", "bristle mane", "scales", "lough", "ripples",
                     "currach", "oar", "cross-slab", "reeds"],
        "pose": "rearing out of the lough in an arch, head bent down over a smashed boat"}
HEAD_TOP = None
WATER = 1.6  # lough surface above the base top
ARCH_C = np.array([0.0, 2.0, 9.0])  # centre of the neck's arch (z above the water): dorsal side faces away
CURRACH = np.array([-10.6, -11.4])  # the swamped boat, under the head
ISLET = np.array([13.2, -10.6])  # the rock with the cross-slab


def build(seed=2179):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    rf, rh = config.r_feature, config.r_haft
    W = H + WATER
    h = config.vox(config.fdm_pick(0.11, 0.12))
    # ---- head: bent down over the currach, turned to its right, jaws gaping
    hc, hR = np.array([-4.2, -10.4, W + 14.2]), rot_matrix(34, 0, -24)
    Q = lambda q: hc + hR @ np.array(q, float)  # noqa: E731
    hb, det, info = yd.head_ops(hc, hR, jaw_open=36.0)
    # ---- the body tube, from the back of the head to the tail tip
    ctrl = [Q((0, 1.6, -0.4)), Q((0, 4.6, -0.2)),
            (-2.0, -5.6, W + 18.4), (-0.8, -1.2, W + 19.4), (0.6, 2.8, W + 16.6), (1.8, 5.4, W + 11.0),
            (2.8, 6.8, W + 4.6), (3.6, 7.8, W - 2.6),  # the neck dives
            (6.4, 9.6, W + 1.6), (9.2, 12.0, W + 4.4), (11.4, 14.8, W + 1.4), (11.2, 17.6, W - 2.6),  # first hump
            (7.0, 19.4, W - 1.4), (3.4, 19.2, W + 3.2), (-0.6, 18.4, W + 3.0), (-3.4, 17.6, W - 2.6),  # second
            (-7.2, 16.4, W - 1.0), (-10.4, 14.0, W + 2.8), (-12.6, 11.4, W + 6.0), (-13.6, 8.6, W + 7.4),
            (-12.6, 6.6, W + 6.6), (-11.6, 7.4, W + 5.4)]  # the tail curling up out of the water
    P = yd.catmull(ctrl, 9)
    s = yd.arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    L = s[-1]
    r = np.interp(L - s, [0, 5, 18, 50, L - 26, L - 8, L - 3, L], [0.7, 1.0, 1.6, 2.2, 2.6, 2.2, 2.0, 1.9])
    r = np.maximum(r, rh(0.55))
    i_neck = int(np.searchsorted(s, 30.0))  # roughly where the neck meets the water
    dors = []
    for i, (p, t) in enumerate(zip(P, T)):
        if i <= i_neck:
            hint = _n(p - (ARCH_C + np.array([0, 0, W])))  # outside of the arch
        else:
            hint = np.array([0, 0, 1.0])
        v = hint - t * (hint @ t)
        dors.append(_n(v) if np.linalg.norm(v) > 1e-3 else np.array([0, 0, 1.0]))
    dors = np.asarray(dors)
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 28.0), h)
    f.apply_ops(hb)
    f.apply_ops([("add", tb, 0.15) for tb in tube_chunks(P, list(r), 20, exact=True)])
    yd.scale_pass(f, P, r, s, T, dors, [(info["mouth0"], info["mouth1"], 1.0)], seed=seed)
    for op, p, k in det:
        f.apply(p, op, k)
    yd.eye_details(f, info)
    # ---- mane: long swept-back bristles down the neck in three rows, a single row of short ones behind
    br0, br1 = rf(config.fdm_pick(0.5, 0.58)), _tip(config.fdm_pick(0.27, 0.3))
    for sv in np.arange(3.2, L - 3.0, 1.1):
        i = int(np.searchsorted(s, sv))
        p, t, d, rr = P[i], T[i], dors[i], r[i]
        if p[2] < W + rr * 0.4 + 0.6:
            continue
        sd = _n(np.cross(t, d))
        jit = rng.uniform(-0.25, 0.25)
        if sv < 28.0:  # the mane on the neck
            ln = 2.6 - 1.0 * sv / 28.0 + jit
            rows = ((0.0, 1.0), (-0.42, 0.78), (0.42, 0.78))
        else:
            if int(sv / 1.1) % 2:
                continue
            ln = 1.2 + 0.4 * (rr / 2.6) + jit * 0.5
            rows = ((0.0, 1.0),)
        for off, sc in rows:
            nb = _n(d + sd * off)
            a = p + nb * (rr - 0.3)
            curl = _n(nb * 0.62 + t * 0.78 + sd * off * 0.3)
            mid = a + nb * ln * sc * 0.45
            tip = mid + curl * ln * sc * 0.65
            f.add(Cone(a, mid, br0 * (1.3 if off == 0 else 1.1), br0), k=0.12)
            f.add(Cone(mid, tip, br0, br1), k=0.06)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()

    # ---- the lough: calm water over the whole base, ripple rings where the coils break it
    breaks = []
    for i in range(1, len(P)):
        a, b = P[i - 1], P[i]
        if (a[2] - W) * (b[2] - W) < 0:
            breaks.append((a + (b - a) * (W - a[2]) / (b[2] - a[2]), r[i]))
    breaks.append((np.array([CURRACH[0], CURRACH[1], W]), 4.4))  # the swamped boat rocks the water too
    wn = Noise3(1.6, seed + 7)

    def water(X, Y, Z):
        rip = 0.07 * wn(X, Y, Z * 0 + 1.0)
        for q, rq in breaks:
            dq = np.sqrt((X - q[0]) ** 2 + (Y - q[1]) ** 2) - rq
            rip = rip + 0.16 * np.cos(np.maximum(dq, 0.0) * 2 * math.pi / 1.7) * np.exp(-np.maximum(dq, 0.0) / 3.2)
        rim = 0.4 * np.maximum(np.sqrt(X ** 2 + Y ** 2) - (R_top - 2.0), 0.0)
        return np.maximum(Z - (W - 0.1 + rip - rim), (H - 0.6) - Z)
    gops = [("add", Func(water, (-R_top, -R_top, H - 0.7), (R_top, R_top, W + 0.6)), 0.0)]
    wave = lambda X, Y, Z: 0.25 * wn(X, Y, Z)  # noqa: E731
    for q, rq in breaks[:-1]:  # a low swell of water pushed up round each coil
        gops.append(("add", Displace(Torus(q - np.array([0, 0, 0.15]), np.array([0, 0, 1.0]), rq + 0.5, 0.5), wave, 0.25), 0.3))
    crag = lambda n: (lambda X, Y, Z: 0.5 * n(X, Y, Z) - 0.2 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))  # noqa: E731
    # ---- the islet: a low rock with a standing cross-slab
    ix, iy = ISLET
    gops.append(("add", Displace(Ellipsoid((ix, iy, H + 1.4), (5.4, 4.4, 2.9), rot_matrix(0, 0, 20)),
                                 crag(Noise3(2.0, seed + 4)), 0.6), 0.6))
    gops.append(("add", Displace(Ellipsoid((ix + 2.6, iy + 2.4, H + 1.0), (2.6, 2.2, 1.7)), crag(Noise3(1.6, seed + 5)), 0.4), 0.5))
    sR = rot_matrix(-4.0, 5.0, 28.0)  # the slab faces the front left, leaning a little
    sw, st_, sh = 2.0, 0.75, 4.6  # half width, half thickness, half height
    s0 = np.array([ix - 0.4, iy + 0.2, H + 3.2])
    sc_ = s0 + sR @ np.array([0, 0, sh])
    gops.append(("add", Displace(Box(sc_, (sw, st_, sh), 0.3, sR), lambda X, Y, Z: 0.1 * wn(X * 1.5, Y * 1.5, Z * 1.5), 0.12), 0.25))
    # ---- reeds and a bulrush at the back right, in the water
    t_bl = config.fdm_pick(0.8, 1.15)
    for (rx, ry, n) in ((15.4, 7.0, 8), (19.0, 2.4, 5)):
        for k in range(n):
            a = 2 * math.pi * k / n + rng.uniform(-0.3, 0.3)
            g0 = np.array([rx + rng.uniform(-1.1, 1.1), ry + rng.uniform(-1.1, 1.1), W - 0.4])
            lean = np.array([math.cos(a) * 0.1, math.sin(a) * 0.1, 1.0])
            Lr = rng.uniform(5.5, 9.5)
            mid = g0 + lean * Lr * 0.55
            tip = g0 + _n(lean + np.array([math.cos(a) * 0.14, math.sin(a) * 0.14, 0])) * Lr
            side = np.array([-math.sin(a), math.cos(a), 0.0])
            gops.append(("add", FlatCone(g0, mid, config.fdm_pick(0.75, 0.9), config.fdm_pick(0.6, 0.8), t_bl, side, rr=0.1), 0.06))
            gops.append(("add", FlatCone(mid, tip, config.fdm_pick(0.6, 0.8), config.fdm_pick(0.4, 0.7), t_bl, side, rr=0.1), 0.04))
    c = np.array([15.6, 7.2, W + 7.6])
    gops.append(("add", Cone(np.array([15.6, 7.2, W - 0.4]), c, rh(0.5), rh(0.45)), 0.1))
    gops.append(("add", Ellipsoid(c + np.array([0, 0, 1.4]), (0.75, 0.75, 1.7)), 0.15))
    gops.append(("add", Cone(c + np.array([0, 0, 2.9]), c + np.array([0, 0, 4.0]), rh(0.4), rf(0.2)), 0.05))
    # ---- the oar, floating beside the boat
    oa = np.array([-3.4, -17.4, W - 0.05])
    od = _n((-0.94, 0.34, 0.0))
    gops.append(("add", Cone(oa, oa + od * 9.0, rh(0.45), rh(0.42)), 0.1))  # loom
    gops.append(("add", Box(oa - od * 1.9 + np.array([0, 0, 0.05]), (0.85, 2.2, 0.32), 0.25,
                            rot_matrix(0, 0, math.degrees(math.atan2(od[1], od[0])) - 90)), 0.2))  # blade
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    # the ring-headed cross incised on the slab's face
    gw, gd = config.fdm_pick(0.22, 0.38), config.fdm_pick(0.18, 0.14)
    fn = sR @ np.array([0, -1.0, 0])
    F = lambda u, v: s0 + sR @ np.array([u, -st_, sh + v]) - fn * (gw - gd)  # noqa: E731
    for a, b in ((F(0, -3.4), F(0, 3.4)), (F(-1.4, 1.5), F(1.4, 1.5))):
        ground.sub(Cone(a, b, gw), k=0.04)
    ground.sub(Torus(F(0, 1.5), fn, 0.85, gw), k=0.04)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.broadcast_to(np.hypot(Xg, Yg), ground.d.shape) - (R_top - 0.15)).astype(np.float32)
    ground.d[ground.d == 0] = 1e-4
    # ---- the currach: a hide boat rolled on its side and swamped, its side stove in
    cR = rot_matrix(0, -22.0, 62.0)  # long axis (local Y) turned across the front; rolled onto its left side
    cc = np.array([CURRACH[0], CURRACH[1], W + 1.0])
    hl, hw, hd = 5.6, 2.4, 1.9  # half length, half beam, depth
    tw = config.fdm_pick(0.7, 1.1)  # hull thickness
    C = lambda q: cc + cR @ np.array(q, float)  # noqa: E731
    cops = [("add", Ellipsoid(C((0, 0, 0)), (hw, hl, hd), cR), 0.0),
            ("sub", Ellipsoid(C((0, 0, 0.0)), (hw - tw, hl - tw, hd - tw), cR), 0.15),
            ("sub", Displace(Ellipsoid(C((hw * 0.8, -1.4, -0.7)), (1.4, 1.9, 1.3), cR),
                             lambda X, Y, Z: 0.35 * wn(X * 2.4, Y * 2.4, Z * 2.4), 0.4), 0.05),  # stove in
            ("sub", Box(C((0, 0, 2.35)), (4.0, 7.0, 2.2), 0.0, cR), 0.1)]  # open above the gunwale
    for sx in (-1, 1):  # the gunwale rails
        cops.append(("add", Cone(C((sx * (hw - 0.3), -hl * 0.84, -0.15)), C((sx * (hw - 0.3), hl * 0.84, -0.15)),
                                 rh(0.42), rh(0.42)), 0.2))
    for yy in (-1.8, 1.6):  # two thwarts across the hull
        bw = hw * math.sqrt(max(0.0, 1 - (yy / hl) ** 2)) - 0.3
        cops.append(("add", Box(C((0, yy, -0.4)), (bw, 0.45, 0.28), 0.12, cR), 0.15))
    boat = field_from_ops(cops, config.vox(0.1), pad=0.6)
    Xb, Yb, Zb = boat.grid()
    boat.d = np.maximum(boat.d, (H - 0.5) - np.broadcast_to(Zb, boat.d.shape)).astype(np.float32)
    boat.d = np.maximum(boat.d, np.broadcast_to(np.hypot(Xb, Yb), boat.d.shape) - (R_top - 0.3)).astype(np.float32)
    boat.d[boat.d == 0] = 1e-4
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground.to_manifold() + boat.to_manifold() + m_body
    parts = out.decompose()
    if len(parts) > 1:  # drop any crumb that does not touch the figure or the base
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the skull above the base top (horns and mane excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/oillipheist.py",
#  "items": [
#   {"id": "detail:oillipheist", "name": "Oilliphéist", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/oillipheist.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["coast", "hills", "swamp", "water"],
#     "features": ["bristle mane", "cross-slab", "currach", "horns", "lake monster", "lough", "oar", "reeds", "ripples", "scales", "water serpent"],
#     "origin": ["irish"],
#     "pose": ["rearing out of the lough in an arch, head bent down over a smashed boat"],
#     "race": ["oillipheist"],
#     "role": ["lake serpent"],
#     "weapons": ["bite"]}}
#  ]}
# ///
