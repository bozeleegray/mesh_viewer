"""Blink Dog, Medium, 25 mm base: a lean, long-legged fey hound standing alert on a mossy stone,
head raised and turned, tall pricked ears, caught in the moment of blinking in: its hindquarters and
tail are still wrapped in the teleport, a spiral of three shimmering ribbons that rises from the ground,
winds round the haunches and flicks off the tail tip, strewn with four-point star sparkles.

Built on the Wolf kit (`wolf.py`: legs, paws, head) but lighter and finer-boned: a slim deep chest,
long legs set close, a fine tapering muzzle (w 0.85, mouth closed to a pant, jaw 8 degrees) and
large upright ears (cupped FlatCones with guard-hair ridges). Short sleek lock fur (`bugbear.LockFur`,
`canine.fur_pass`); only a light neck ruff and a slim feathered tail.

Base (earth): a flat mossy stone under the fore paws, short grass tufts and fallen star motes.

Engraved HP 22 (SRD 5.1 Blink Dog).

Detail pass: the teleport ribbons are flat bands (membrane sheets) twisting as they climb instead of
round cords; a flat-topped stone with chipped edges standing clear of the earth, the fore legs lifted
onto it; rounded ear tips; the lips barely parted so the small teeth do not read blocky; stray flecks
dropped from the mesh.

Conventions: millimetres, Z up, the dog faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import FlatCone, _n, _tip, fur_pass, surface_details
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Blink Dog", "diam": 25.0, "size": "M", "height": 19.0, "color": (176, 150, 112)}
TAGS = {"category": "monster", "race": "blink dog", "creature_type": "fey", "role": "teleporting hound",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["pricked ears", "teleport swirl", "sparkles", "fur", "tail", "claws"],
        "pose": "standing alert, head raised, blinking in"}
HEAD_TOP = None


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15
    S = {"g": g}
    S["head_c"] = np.array([-0.5, -6.1, g + 16.9])
    S["head_R"] = rot_matrix(-14.0, 0.0, -18.0)  # head up and turned to its right
    S["rf"] = [(-1.45, -4.0, g + 11.4), (-1.45, -2.7, g + 8.4), (-1.45, -3.3, g + 3.1), (-1.45, -3.8, g + 1.7)]  # fore paws up on the stone
    S["lf"] = [(1.45, -4.0, g + 11.4), (1.5, -2.6, g + 8.4), (1.5, -3.0, g + 3.1), (1.5, -3.5, g + 1.7)]
    S["lh"] = [(1.45, 5.8, g + 11.6), (1.65, 3.9, g + 7.6), (1.6, 7.0, g + 3.8), (1.55, 6.5, g + 0.85)]
    S["rh"] = [(-1.45, 5.8, g + 11.6), (-1.65, 4.1, g + 7.5), (-1.6, 7.2, g + 3.7), (-1.55, 6.8, g + 0.85)]
    return S


def pricked_ear_ops(c, R, s=1.0):
    """Tall upright ears, broad at the base, cupped forward with a ridge of guard hair inside."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 0.85, 0.35, 1.2))
        tip = P((sx * 1.45, 0.75, 3.9))
        opening = R @ _n((sx * 0.35, -1.0, 0.1))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.7, 1.15)
        ops.append(("add", FlatCone(b0, tip, 1.0 * s, rf(0.2 * s), t, side=side, rr=0.3 * t), 0.25 * s))
        ops.append(("add", Sphere(tip - _n(tip - b0) * 0.12 * s, t * 0.5), 0.08 * s))  # a rounded tip, not a flat cut
        ops.append(("add", Ellipsoid(b0 + R @ np.array([0, 0.25, -0.2]) * s, np.array([0.72, 0.6, 0.55]) * s, R),
                    0.25 * s))
        cut = opening * (t * 0.5 + 0.1 * s)
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.82 + cut, 0.68 * s,
                                    0.12 * s, 0.6 * s, side=side), 0.15 * s))
        ax = _n(tip - b0)
        wv = _n(side - ax * (side @ ax))
        for o in (-0.2, 0.2):
            q0 = b0 + ax * 0.25 * s + wv * o * s + opening * 0.08 * s
            ops += bezier_tube_ops(q0, q0 + ax * 0.5 * s, q0 + ax * 0.95 * s - wv * o * 0.4 * s,
                                   rf(0.17), rf(0.15), n=5, k=0.05)
    return ops


def star_ops(c, n_axis, r, rng):
    """A four-point star sparkle: two crossed flattened spindles through c, facing n_axis."""
    c = np.asarray(c, float)
    u, v, _w = frame(_n(n_axis))
    a = rng.uniform(0, math.pi)
    d1 = math.cos(a) * u + math.sin(a) * v
    d2 = -math.sin(a) * u + math.cos(a) * v
    rf = config.r_feature
    ops = [("add", Sphere(c, rf(0.32 * r)), 0.0)]
    for d, ln in ((d1, 1.0), (d2, 0.75)):
        ops.append(("add", Cone(c - d * r * ln, c, _tip(0.08), rf(0.3 * r)), 0.1))
        ops.append(("add", Cone(c, c + d * r * ln, rf(0.3 * r), _tip(0.08)), 0.1))
    return ops


# ------------------------------------------------------------------ build
def build(seed=4471):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    S = skeleton(H)
    g = S["g"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- torso: slim deep chest, tuck-up, light loin
    ops += [("add", Ellipsoid((0, -1.5, g + 11.7), (1.9, 3.7, 3.0), rot_matrix(-6, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -3.2, g + 10.3), (1.35, 2.0, 1.9)), 0.9),
            ("add", Ellipsoid((0, -4.2, g + 11.3), (1.3, 1.15, 1.45)), 0.7),
            ("add", Ellipsoid((0, -2.3, g + 14.1), (1.3, 2.1, 0.9)), 0.8),
            ("add", Ellipsoid((0, 1.6, g + 11.8), (1.7, 1.9, 1.95), rot_matrix(18, 0, 0)), 0.9),
            ("add", Ellipsoid((0, 3.3, g + 13.0), (1.45, 2.5, 1.4)), 0.9),
            ("add", Ellipsoid((0, 5.8, g + 12.8), (1.75, 2.2, 1.9), rot_matrix(-10, 0, 0)), 0.9)]
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.3, -2.7, g + 12.4), (0.8, 1.85, 2.5), rot_matrix(-25, 0, 0)), 0.7))
        ops.append(("add", Ellipsoid((sx * 1.35, 5.4, g + 10.6), (0.95, 2.2, 2.4), rot_matrix(24, 0, 0)), 0.8))
    # ---- neck: long and raised
    hc, hR = S["head_c"], S["head_R"]
    nape = hc + hR @ np.array([0, 1.4, -0.1])
    root = np.array([0, -3.4, g + 13.2])
    ops += bezier_tube_ops(root, lerp(root, nape, 0.5) + np.array([0, -0.3, 0.2]), nape, 1.75, 1.35, n=7, k=0.7)
    ops.append(("add", Ellipsoid((0, -4.6, g + 12.0), (1.4, 1.1, 1.4)), 0.7))  # chest bib
    # ---- legs
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    for key, front, side in (("rf", True, -1), ("lf", True, 1), ("lh", False, 1), ("rh", False, -1)):
        foot = np.array(S[key][-1], float)
        c = np.array([foot[0], foot[1] - 0.2, g - 0.1 + (1.35 if front else 0.0)])  # fore paws on the stone
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=0.95, front=front, side=side)
        ops += b
        det += d
    # ---- tail: slim, raised in a curve as it whips through the blink
    tail = [(0, 7.6, g + 13.3), (0.6, 9.4, g + 13.9), (1.4, 10.4, g + 15.8), (1.6, 10.0, g + 17.6)]
    ops += bezier_tube_ops(tail[0], (0.2, 8.6, g + 13.4), tail[1], 0.8, 0.85, n=6, k=0.3)
    ops += bezier_tube_ops(tail[1], (1.1, 10.2, g + 14.6), tail[2], 0.85, 0.75, n=6, k=0.3)
    ops += bezier_tube_ops(tail[2], (1.6, 10.5, g + 16.8), tail[3], 0.75, config.r_haft(0.45), n=6, k=0.3)
    # ---- head: fine, tapering, mouth just open
    hb, hd, info = head_ops(hc, hR, s=0.95, w=0.85, mh=0.86, jaw_open=4.0, stretch=0.12)  # lips barely parted: the small teeth read blocky
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=1.6)
    # ---- fur: sleek and short
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.0) for k in Jn]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.0)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025, seed),
        LockFur([(hc, info["skull"], 1.6), (info["brow"], info["muzzle0"], 0.9)], hR @ np.array([0, 1.0, 0.2]),
                0.22, 0.4, 0.05, seed + 1),
        LockFur([(root, nape, 2.2)], (0, 0.6, -0.8), 0.36, 0.95, 0.15, seed + 2),  # light neck ruff
        LockFur(LF, (0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),
        LockFur([(np.asarray(tail[0]), np.asarray(tail[3]), 1.3)], (0.1, 0.3, 0.9), 0.36, 0.9, 0.14, seed + 5),
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.3, 0.6, 0.07, seed + 6)
    quiet = [(info["muzzle1"], info["nose"], 0.65), (info["jaw0"], info["jaw1"], 0.75)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    for op, p, k in pricked_ear_ops(hc, hR, s=0.95):
        f.apply(p, op, k)
    # ---- the blink: three ribbons spiralling up from the ground round the hindquarters to the tail tip
    bops = []
    axis_c = np.array([0.0, 6.2])
    tail_tip = np.asarray(tail[3], float)
    z0, z1 = H + 0.1, tail_tip[2] + 0.2
    rf = config.r_feature
    for i in range(3):
        a0 = 2 * math.pi * i / 3 + 0.4
        pts = []
        for u in np.linspace(0.0, 1.0, 26):
            z = z0 + (z1 - z0) * u
            ease = u * u * (3 - 2 * u)
            cx, cy = lerp(axis_c, tail_tip[:2], ease)  # the spiral axis drifts onto the tail tip
            rad = (3.7 + 0.25 * math.sin(7 * u + i)) * (1 - ease) + 0.15 * ease
            a = a0 + 2.0 * math.pi * 1.15 * u
            pts.append(np.array([cx + rad * math.cos(a), cy + rad * math.sin(a) * 0.8, z]))
        # a flat band of light, twisting as it climbs, swelling and then thinning to the tail
        A_, B_ = [], []
        n_ = len(pts)
        for j, q in enumerate(pts):
            u = j / (n_ - 1)
            tg = _n(pts[min(j + 1, n_ - 1)] - pts[max(j - 1, 0)])
            radial = np.array([q[0] - axis_c[0], q[1] - axis_c[1], 0.0])
            radial = _n(radial - tg * (radial @ tg)) if np.linalg.norm(radial) > 1e-3 else _n(np.cross(tg, (1.0, 0, 0)))
            tw = 1.4 * math.pi * u + i
            wv = _n(np.cross(tg, radial)) * math.cos(tw) + radial * math.sin(tw) * 0.5
            wv = _n(wv - tg * (wv @ tg))
            hw = 0.25 + 0.5 * math.sin(math.pi * min(1.0, u * 1.25))
            A_.append(q - wv * hw)
            B_.append(q + wv * hw)
        bops += membrane_ops(polyline(A_), polyline(B_), config.fdm_pick(0.6, 1.0), nu=50, nv=1, hint=(0, 0, 1.0), k=0.05)
        # sparkles strung along each ribbon
        for u in ((0.3, 0.75), (0.5, 0.9), (0.4, 0.8))[i]:
            k = int(u * (len(pts) - 1))
            out = _n(np.array([pts[k][0] - axis_c[0], pts[k][1] - axis_c[1], 0.15]))
            bops += star_ops(pts[k] + out * 0.3, out, rng.uniform(0.8, 1.0), rng)
    # end the ribbons where they meet the tail tip
    tt = np.asarray(tail[3], float)
    bops.append(("add", Sphere(tt + np.array([0, 0, 0.25]), rf(0.55)), 0.3))
    bops += star_ops(tt + np.array([0.2, 0.1, 1.2]), (0.3, 1.0, 0.2), 1.4, rng)
    blink = field_from_ops(bops, h, pad=0.8)
    for fl in (f, blink):
        X, Y, Z = fl.grid()
        fl.d = np.maximum(fl.d, (H - 0.6) - np.broadcast_to(Z, fl.d.shape)).astype(np.float32)
        fl.d = np.maximum(fl.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    top = f.surface_point(hc, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold() + blink.to_manifold()
    parts = m_body.decompose()
    if len(parts) > 1:  # drop stray flecks the fur noise can pinch off
        from manifold3d import Manifold, OpType
        m_body = Manifold.batch_boolean([q for q in parts if q.volume() > 0.5], OpType.Add)
    # ---- ground: a flat mossy stone under the fore paws, grass tufts, fallen star motes
    # a flat-topped, cragged stone standing clear of the earth under the fore paws
    sn = Noise3(1.2, seed + 3)
    gops = [("add", Box((0.0, -3.6, H + 0.7), (2.9, 2.0, 0.85), 0.5, rot_matrix(0, 0, 12)), 0.0)]
    for (x, y, z, r) in ((2.6, -2.2, H + 1.5, 0.9), (-2.7, -4.9, H + 1.4, 0.8), (1.2, -5.7, H + 1.6, 0.7)):
        gops.append(("sub", Sphere((x, y, z), r), 0.2))  # chipped edges
    for _ in range(26):  # moss cushions on the stone
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.3, 1.6)
        gops.append(("add", Sphere((r * math.cos(a), -3.6 + r * math.sin(a) * 0.6, H + 1.5), rf(0.32)), 0.12))
    for cx, cy in ((-7.6, -3.5), (7.2, -5.8), (-5.0, -8.6), (6.4, 6.8)):
        for _ in range(9):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.9)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(20, 45)
            ln = rng.uniform(1.1, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15, p0 + d * ln,
                                    rf(0.32), rf(0.22), n=4, k=0.05)
    for c in ((3.6, -8.8), (-8.4, 2.0), (8.6, -1.0)):
        gops += star_ops(np.array([c[0], c[1], H + 0.3]), (0, 0, 1), 1.1, rng)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    m = base + ground.to_manifold() + m_body
    parts = m.decompose()
    if len(parts) > 1:  # drop stray flecks the stone's crag noise can pinch off
        from manifold3d import Manifold, OpType
        m = Manifold.batch_boolean([q for q in parts if q.volume() > 0.5], OpType.Add)
    return m


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blink_dog.py",
#  "items": [
#   {"id": "detail:blink_dog", "name": "Blink Dog", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/blink_dog.jpg", "hp": 22, "armor_class": 13, "challenge": 0.25, "stat_block": "Blink Dog (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest", "grassland", "jungle"],
#     "features": ["claws", "fur", "pricked ears", "sparkles", "tail", "teleport swirl"],
#     "pose": ["standing alert, head raised, blinking in"],
#     "race": ["blink dog"],
#     "role": ["teleporting hound"]}}
#  ]}
# ///
