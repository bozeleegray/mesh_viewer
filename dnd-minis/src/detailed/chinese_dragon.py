"""Chinese Dragon, Large, 50 mm base: the dragon of Chinese mythology, folklore and culture, which can fly among
the clouds or hide in water without wings. After Wang Fu's description it has the antlers of a stag, the head
of a camel, the eyes of a demon, the neck of a snake, the belly of a clam, the scales of a carp, the claws of
an eagle, the soles of a tiger and the ears of a cow, with a broad lump (the chimu) on its head, without which
it cannot ascend to the sky. Pictures often show a flaming pearl under its chin or in its claws. Here its long
body winds through cloud scrolls, dipping into them and arching high, while it holds the flaming pearl up in
one forefoot and turns its open jaws down toward it.

Built directly as one signed-distance field in the 50 mm frame (after the Bakunawa's spline tube):
- Body: a Catmull-Rom tube from the tail tip to the neck, thickest through the trunk, the tail
  tip trailing a tuft of locks along a cloud. Carp scales in staggered
  rows carved over the back and flanks (rows counted along the spine, so they follow every turn); transverse
  belly plates underneath; a ridge of small dorsal spines; a tuft of locks at the tail tip.
- Legs: four slender legs, each with an upper limb, a forearm, a padded sole and five hooked claws (the
  imperial pattern). The near hind foot and the far forefoot stand on clouds, the far hind leg kicks back
  onto a cloud puff, and the near forefoot grips the pearl from below.
- Head: a long camel-like head with a high brow, the chimu lump on the crown, an upturned snout with flared
  nostrils, bulging eyes under heavy brows, cow ears, two branching stag antlers, jaws open on fangs and
  teeth, long whiskers sweeping back from the lip, a beard, and locks of mane down the back of the neck.
- Pearl: a sphere with a spiral groove (resin), licked by flames (`flameskull.lick`).
- Clouds: auspicious cloud lobes with curled spiral scrolls where the body and feet touch down, and two more
  across the front of the base.

Base (rocky). FDM: shallower scales, thicker whiskers and claws (by the printer minimum), no spiral groove.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.canine import FlatCone, _tip
from detailed.flameskull import lick
from detailed.parts import bezier_tube_ops
from detailed.spinefur import spine_coords
from detailed.undead import Tube, spline

META = {"name": "Chinese Dragon", "diam": 50.0, "size": "L", "height": 28.0, "color": (186, 64, 52)}
TAGS = {"category": "monster", "race": "chinese dragon", "creature_type": "dragon", "role": "sky dragon",
        "weapons": ["bite", "claws"], "gear": ["flaming pearl"], "armor": "scale",
        "features": ["serpentine body", "stag antlers", "whiskers", "five claws", "carp scales", "chimu",
                     "flaming pearl", "clouds"],
        "pose": "winding through clouds, pearl held up in one forefoot"}
HEAD_TOP = None
PEARL = (-2.2, -15.6, 13.6)  # centre above the base top
PEARL_R = 2.05


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _R3(fwd, up):
    """Rotation whose local -Y is fwd and local +Z is (as near as possible) up."""
    f = _n(fwd)
    x = _n(np.cross(f, up)) * -1.0  # local +X
    z = np.cross(x, -f)
    return np.stack([x, -f, z], 1)


def _foot(ops, c, fwd, up, rf, claws=5, s=1.0):
    """A padded sole with `claws` toes fanned forward, each ending in a hooked eagle claw."""
    M = _R3(fwd, up)
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))  # noqa: E731
    ops.append(("add", Ellipsoid(P((0, 0, 0.35)), np.array([0.85, 0.95, 0.5]) * s, M), 0.3))  # sole pad (tiger's sole)
    for k in range(claws):
        a = math.radians(-64 + 128 * k / (claws - 1))
        d = M @ np.array([math.sin(a), -math.cos(a), 0.0])
        b0 = P((0, 0, 0.4)) + d * 0.55 * s
        b1 = b0 + d * 0.8 * s + M @ np.array([0, 0, 0.18]) * s
        ops.append(("add", Cone(b0, b1, 0.3 * s, 0.26 * s), 0.12))  # toe, knuckle up
        tip = b1 + d * 0.45 * s - M @ np.array([0, 0, 0.62]) * s
        ops.append(("add", Cone(b1, tip, rf(0.24 * s), _tip(0.08)), 0.06))  # hooked claw, down to the ground


def _leg(ops, J, r=(1.0, 0.72, 0.52)):
    sh, el, wr = (np.asarray(p, float) for p in J)
    ops.append(("add", Cone(sh, el, r[0], r[1]), 0.5))
    ops.append(("add", Cone(el, wr, r[1], r[2]), 0.3))
    ops.append(("add", Ellipsoid(sh + (el - sh) * 0.4, (r[0] * 0.95, r[0] * 0.95, np.linalg.norm(el - sh) * 0.42),
                                 np.stack(frame(el - sh), 1)), 0.4))  # muscle of the upper limb
    ops.append(("add", Sphere(el, r[1] * 1.05), 0.25))  # elbow / knee


def _cloud(ops, c, r, cn, rf):
    """An auspicious cloud lobe: a noisy puff, two side puffs and a curled spiral scroll on top."""
    c = np.asarray(c, float)
    ops.append(("add", Displace(Ellipsoid(c, (r * 1.3, r * 1.2, r * 0.75)), lambda X, Y, Z: 0.12 * cn(X, Y, Z), 0.15), 0.6))
    for dx, dy in ((r * 1.0, 0.4), (-r * 0.8, -0.5)):
        ops.append(("add", Sphere(c + np.array([dx, dy, -r * 0.2]), r * 0.62), 0.5))
    sp = []
    for t in np.linspace(0.0, 2.4 * math.pi, 30):  # the scroll: one continuous coiled rope, not a string of beads
        rr = r * 0.2 + r * 0.2 * t
        qx, qy = rr * math.cos(t), rr * math.sin(t) * 0.8 - r * 0.2
        qz = r * 0.75 * math.sqrt(max(0.0, 1 - (qx / (r * 1.3)) ** 2 - (qy / (r * 1.2)) ** 2)) - 0.12
        sp.append(c + np.array([qx, qy, qz]))
    ops.append(("add", Tube(sp, [rf(0.42)] * len(sp)), 0.08))


def build(seed=8086):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 31.0), config.vox(config.fdm_pick(0.1, 0.11)))
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    # ---- body: tail tip at the back, down into a cloud, a high arch, down into a second cloud, the
    # forequarters at the front and the neck rising to the head
    ctrl = [(11.2, 13.6, 3.4), (15.5, 8.5, 2.5), (13.5, 1.0, 7.5), (7.0, 4.5, 12.5), (0.5, 10.5, 9.0),
            (-7.5, 11.0, 3.3), (-13.5, 4.0, 5.5), (-12.5, -4.5, 8.0), (-6.0, -9.0, 9.5), (-0.5, -7.0, 14.5),
            (1.0, -5.5, 19.5)]
    P = np.array(spline([(x, y, H + z) for x, y, z in ctrl], 8))
    n = len(P)
    s_ = np.linspace(0, 1, n)
    rs = np.interp(s_, [0.0, 0.12, 0.32, 0.72, 0.86, 1.0], [0.5, 1.15, 1.9, 2.0, 1.65, 1.6])
    f.add(Tube(list(P), list(rs)), k=0.0)
    tang = np.gradient(P, axis=0)
    hint = np.tile(_n((0, 0.35, 1.0)), (n, 1))
    # carp scales over the back and flanks, transverse plates under the belly (the clam's belly)
    band, j, Pb, arc, along, ang, rr = spine_coords(f, P, tang, 0.6, hint)
    pitch = config.fdm_pick(1.05, 1.25)
    v = along / pitch
    row = np.floor(v)
    u = arc / pitch + 0.5 * (row % 2)
    fu, fv = u - np.floor(u) - 0.5, v - row - 0.15
    scale_d = np.clip(np.sqrt(fu ** 2 + (fv * 1.15) ** 2), 0, 0.62)
    amp = config.fdm_pick(0.16, 0.12)
    tail_fade = np.clip(s_[j] / 0.08, 0, 1)
    back = np.abs(ang) < 2.1
    belly = np.abs(ang) > 2.35
    plate = along / config.fdm_pick(0.85, 1.0)
    disp = np.where(back, amp * scale_d ** 2 * 2.6, 0.0) + np.where(belly, amp * 0.9 * (plate - np.floor(plate)) ** 2, 0.0)
    f.d[band] = (f.d[band] + disp * tail_fade).astype(np.float32)
    ops = []
    # dorsal ridge of small spines, swept back toward the tail
    for i in range(int(0.1 * n), int(0.97 * n), 2):
        t = _n(tang[i])
        x = _n(np.cross(t, hint[i]))
        up = _n(np.cross(x, t))
        q = P[i] + up * rs[i] * 0.85
        ops.append(("add", Cone(q, q + up * (0.45 + 0.3 * rs[i]) - t * 0.95, rf(0.5), rf(0.18)), 0.22))
    # tail tuft: locks fanned back and up from the tail tip
    t0 = _n((P[0] - P[3]) * np.array([1.0, 1.0, 0.25]))  # the tuft streams back nearly level
    x0 = _n(np.cross(t0, (0, 0, 1.0)))
    for k in range(6):
        d = _n(t0 * 1.0 + x0 * (k - 2.5) * 0.32 + np.array([0, 0, 0.1 + 0.12 * (k % 2)]))
        ln = 2.8 - 0.35 * abs(k - 2.5)
        ops += bezier_tube_ops(P[1], P[0] + d * ln * 0.45, P[0] + d * ln - np.array([0, 0, 0.3]), 0.5, rf(0.2), n=6, k=0.25)
    # ---- legs (hip/shoulder, knee/elbow, ankle/wrist) and feet
    hindA = [(-6.95, 9.85, H + 3.7), (-6.0, 8.2, H + 5.3), (-5.6, 6.9, H + 2.8)]
    _leg(ops, hindA)
    _foot(ops, np.array([-5.45, 6.3, H + 1.75]), (0.3, -0.95, 0), (0, 0, 1), rf)
    hindB = [(-8.0, 12.3, H + 3.7), (-8.6, 14.3, H + 5.7), (-6.6, 15.4, H + 4.5)]
    _leg(ops, hindB)
    _foot(ops, np.array([-5.7, 15.7, H + 2.6]), (0.95, 0.25, -0.15), (0, 0, 1), rf)
    foreB = [(-5.75, -7.65, H + 9.5), (-7.4, -6.2, H + 7.0), (-8.2, -6.9, H + 3.7)]
    _leg(ops, foreB)
    _foot(ops, np.array([-8.4, -7.6, H + 2.0]), (-0.3, -0.95, 0), (0, 0, 1), rf)
    # the near forefoot holds the pearl up: the sole under it, five claws closed round its lower half
    Cp = np.array([PEARL[0], PEARL[1], H + PEARL[2]])
    foreA = [(-6.3, -10.4, H + 9.5), (-6.5, -12.9, H + 7.4), (-4.0, -14.6, H + 10.6)]
    _leg(ops, foreA)
    palm = Cp + np.array([-0.5, 0.35, -PEARL_R - 0.35])
    ops.append(("add", Cone(np.asarray(foreA[2]), palm, 0.52, 0.6), 0.3))
    ops.append(("add", Ellipsoid(palm, (0.95, 0.95, 0.5)), 0.3))
    for k in range(5):
        az = math.radians(20 + 72 * k)
        pts = [Cp + (PEARL_R + 0.25) * np.array([math.cos(e) * math.cos(az), math.cos(e) * math.sin(az), math.sin(e)])
               for e in np.radians(np.linspace(-78, -28, 6))]
        pts[0] = palm + (pts[0] - palm) * 0.5
        ops.append(("add", Tube(pts, list(np.linspace(0.32, 0.26, len(pts)))), 0.15))
        tip = Cp + (PEARL_R + 0.05) * np.array([math.cos(math.radians(-10)) * math.cos(az), math.cos(math.radians(-10)) * math.sin(az),
                                                math.sin(math.radians(-10))])
        ops.append(("add", Cone(pts[-1], tip, rf(0.25), _tip(0.08)), 0.06))  # claw hooked over the pearl
    # ---- head: a long camel-like head, turned down toward the pearl
    P10 = P[-1]
    hc = P10 + np.array([0, -1.8, 1.7])
    hR = rot_matrix(30.0, 0.0, -8.0)
    Ph = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    Eh = lambda q, rad, rr_=None: Ellipsoid(Ph(q), rad, hR if rr_ is None else hR @ rr_)  # noqa: E731
    ops.append(("add", Cone(P[-4], hc + hR @ np.array([0, 0.9, -0.5]), 1.7, 1.45), 0.8))  # neck into the head
    ops += [("add", Eh((0, 0.4, 0.3), (1.65, 2.0, 1.45)), 0.6),  # cranium
            ("add", Eh((0, -0.4, 1.55), (0.95, 1.15, 0.55)), 0.4),  # the chimu, a broad lump on the crown
            ("add", Eh((0, -2.5, 0.05), (1.15, 2.2, 0.82)), 0.6),  # long snout (camel)
            ("add", Eh((0, -4.55, 0.45), (1.05, 0.62, 0.7)), 0.4)]  # upturned nose
    for sx in (-1, 1):
        ops.append(("add", Eh((sx * 1.3, -0.6, -0.4), (0.8, 1.1, 0.8)), 0.5))  # cheeks
    jaw_open = 30.0
    ops.append(("sub", Eh((0, -2.8, -0.72), (0.9, 2.5, 0.3), rot_matrix(jaw_open * 0.45, 0, 0)), 0.12))  # gape
    piv = np.array([0, -0.4, -0.7])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: hc + hR @ (piv + Rj0 @ (np.asarray(q, float) - piv))  # noqa: E731
    Rj = hR @ Rj0
    ops.append(("add", Ellipsoid(J((0, -2.3, -0.95)), (0.95, 2.1, 0.42), Rj), 0.4))  # lower jaw
    ops.append(("add", Ellipsoid(J((0, -3.9, -0.95)), (0.62, 0.55, 0.4), Rj), 0.25))  # chin
    ops.append(("add", Ellipsoid(J((0, -2.3, -0.7)), (0.55, 1.6, 0.16), Rj), 0.1))  # tongue
    det = []
    for sx in (-1, 1):
        det.append(("add", Sphere(Ph((sx * 0.45, -4.95, 0.85)), 0.42), 0.15))  # flared nostril
        det.append(("sub", Sphere(Ph((sx * 0.5, -5.2, 0.95)), rf(0.16)), 0.04))
        det.append(("add", Eh((sx * 0.95, -1.25, 1.15), (0.72, 0.55, 0.38), rot_matrix(0, -sx * 16, sx * 10)), 0.2))  # heavy brow
        ec = np.array([sx * 1.15, -1.55, 0.62])
        det.append(("add", Sphere(Ph(ec), 0.56), 0.06))  # bulging demon eye
        if not config.FDM:
            det.append(("sub", Sphere(Ph(ec + np.array([sx * 0.1, -0.55, 0.0])), 0.17), 0.03))  # pupil
        # fangs and teeth
        det.append(("add", Cone(Ph((sx * 0.82, -4.3, -0.65)), Ph((sx * 0.8, -4.25, -1.55)), rf(0.24), _tip(0.08)), 0.05))
        det.append(("add", Cone(J((sx * 0.7, -3.95, -0.75)), J((sx * 0.7, -4.0, -0.0)), rf(0.22), _tip(0.08)), 0.05))
        for k in range(5):
            yk = -3.7 + 0.5 * k
            det.append(("add", Cone(Ph((sx * 0.92, yk, -0.66)), Ph((sx * 0.92, yk, -1.06)), rf(0.15), _tip(0.07)), 0.04))
            det.append(("add", Cone(J((sx * 0.82, yk + 0.2, -0.78)), J((sx * 0.82, yk + 0.2, -0.42)), rf(0.14), _tip(0.07)), 0.04))
        # whiskers: long, from the upper lip, sweeping back and out
        w0 = Ph((sx * 0.95, -4.3, 0.0))
        w = [w0, w0 + hR @ np.array([sx * 1.4, 0.3, -0.6]), w0 + hR @ np.array([sx * 2.6, 2.2, -1.4]),
             w0 + hR @ np.array([sx * 3.4, 4.6, -1.2]), w0 + hR @ np.array([sx * 3.6, 6.2, -0.2])]
        det.append(("add", Tube(w, [rf(0.34), rf(0.32), rf(0.3), rf(0.28), rf(0.26)]), 0.08))
        # cow ears
        b0, tip = Ph((sx * 1.45, 0.75, 1.05)), Ph((sx * 2.75, 1.7, 0.85))
        det.append(("add", FlatCone(b0, tip, 0.6, rf(0.3), config.fdm_pick(0.7, 1.1), side=hR @ np.array([0, -1.0, 0.3]), rr=0.25), 0.2))
        # stag antlers: a beam up and back, two tines
        a0, a1, a2 = Ph((sx * 0.85, 0.85, 1.5)), Ph((sx * 1.45, 1.4, 3.3)), Ph((sx * 2.0, 3.3, 4.4))
        det += bezier_tube_ops(a0, a1, a2, 0.46, rf(0.22), n=12, k=0.15)
        for tt, d, ln in ((0.35, (sx * 0.1, -0.5, 1.0), 1.5), (0.68, (sx * 0.35, 0.1, 1.0), 1.2)):
            q = (1 - tt) ** 2 * a0 + 2 * (1 - tt) * tt * a1 + tt * tt * a2
            det.append(("add", Cone(q, q + (hR @ _n(d)) * ln, rf(0.3), rf(0.18)), 0.08))
        # mane: locks from the back of the jaw and the nape, flowing back down the neck
        for k in range(6):
            m0 = Ph((sx * (1.2 - 0.12 * k), 0.6 + 0.45 * k, -0.4 + 0.3 * k))
            d = hR @ _n((sx * 0.45, 1.0, -0.55 + 0.05 * k))
            ln = 2.6 + 0.3 * (k % 3)
            det += bezier_tube_ops(m0, m0 + d * ln * 0.5 + np.array([0, 0, 0.3]), m0 + d * ln, 0.55, rf(0.2), n=6, k=0.2)
    for k in range(5):  # beard under the chin
        x = (k - 2) * 0.28
        b0 = J((x, -3.4 + 0.15 * abs(k - 2), -1.25))
        det += bezier_tube_ops(b0, b0 + np.array([x * 0.2, 0.4, -1.0]), b0 + np.array([x * 0.4, 1.2, -1.9 + 0.2 * abs(k - 2)]),
                               0.32, rf(0.18), n=5, k=0.12)
    # ---- the flaming pearl
    pops = [("add", Sphere(Cp, PEARL_R), 0.2)]
    for k in range(5):  # flames licking up off the top of the pearl
        a = 2 * math.pi * k / 5 + 0.3
        el = math.radians(48 + 18 * (k % 2))
        d = np.array([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
        lick(pops, Cp + d * (PEARL_R - 0.25), d + np.array([0, 0, 0.3]), rng.uniform(1.7, 2.3), rf(0.6), rng,
             curl=(-d[1], d[0], 0.4), fork=k % 2 == 0, n=7)
    f.apply_ops(ops + det + pops)
    if not config.FDM:  # spiral groove round the pearl
        for t in np.linspace(0.15, 0.85, 22):
            a = 4 * math.pi * t
            e = math.pi * (t - 0.5)
            q = Cp + PEARL_R * np.array([math.cos(e) * math.cos(a), math.cos(e) * math.sin(a), math.sin(e)])
            f.sub(Sphere(q, 0.14), k=0.05)
    # ---- clouds where the body and the feet touch down, and two across the front
    cn = Noise3(0.6, seed + 3)
    cops = []
    for (x, y, r) in ((15.0, 8.6, 2.6), (13.4, 11.8, 1.8), (17.2, 5.6, 1.7), (-8.0, 10.6, 3.0), (-5.4, 6.4, 1.9),
                      (-10.9, 13.4, 1.9), (-5.7, 15.7, 1.6), (-8.6, -7.4, 2.2), (-11.0, -9.6, 1.6), (4.4, -15.6, 1.9),
                      (9.6, -9.6, 2.0), (12.0, -12.4, 1.4)):
        _cloud(cops, (x, y, H + r * 0.55), r, cn, rf)
    f.apply_ops(cops)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    top = f.surface_point(Ph((0, -0.4, 1.0)), (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:  # the dragon and the free-standing clouds: each joins the base below it
        m = Manifold.batch_boolean([p for p in parts if p.volume() > 2.0], OpType.Add)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + m
    parts = out.decompose()
    if len(parts) > 1:
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the chimu on the crown above the base top (antlers excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chinese_dragon.py",
#  "items": [
#   {"id": "detail:chinese_dragon", "name": "Chinese Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/chinese_dragon.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["mountain", "water"],
#     "features": ["carp scales", "chimu", "clouds", "five claws", "flaming pearl", "serpentine body", "stag antlers", "whiskers"],
#     "gear": ["flaming pearl"],
#     "origin": ["chinese"],
#     "pose": ["winding through clouds, pearl held up in one forefoot"],
#     "race": ["chinese dragon"],
#     "role": ["sky dragon"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
