"""Giant Badger (new monster), Medium, 25 mm base: a heavy, low-slung badger standing its ground at
the mouth of its sett, forequarters braced, head low and snarling, the long digging claws of its
forefeet dug into a spill of loose earth.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (as the Giant
Lizard and Crocodile): a wedge-shaped head with a long, tapered snout (realism pass), a thick short
neck, a broad flat back wider than it is deep, heavy hindquarters and a short tail. Head: small eyes,
small rounded ears set low, a rubbery nose pad with nostrils; the jaw dropped open in a snarl with the
canines showing, lips curled back, and whiskers (resin). Face (realism pass): the two dark eye
stripes from nose to ears are raised, furred bands either side of a smooth pale stripe from the nose
to the crown. Coat (realism pass): directional lock fur along the body (`canine.fur_pass`; the old
world-axis grooves read as quills): long and coarse over the back and the flank skirt, short on the
face and legs.

Legs (realism pass): short and massive, the forelegs bowed (elbows out, wrists in) above broad
forefeet with five long, curved digging claws; hind feet with shorter claws.

Base (earth, realism pass): the sett: a big crumbly earth bank behind with a deep, dark tunnel mouth
beside the tail and the excavated spoil fanning out from it, soil scraped up in front, roots (one
dangling over the hole) and a bone.

Engraved HP 13 (SRD 5.1 Giant Badger).

Conventions: millimetres, Z up, the badger faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bodyfur import LockFur, limb_regions, spline_regions
from detailed.canine import _n, fur_pass
from detailed.parts import bezier_tube_ops, bone_ops

META = {"name": "Giant Badger", "diam": 25.0, "size": "M", "height": 11.0, "color": (128, 122, 116)}
TAGS = {"category": "monster", "race": "giant badger", "creature_type": "beast", "role": "brawler",
        "weapons": ["bite", "claws"], "gear": ["bone"], "armor": "none",
        "features": ["face stripes", "digging claws", "coarse fur", "snarl"], "pose": "braced, snarling"}
# realism pass: a longer, tapered snout (the first point runs 1.2 mm further forward and lower)
CTRL = [(0.0, -11.8, 3.1), (0.0, -10.4, 3.7), (0.0, -8.4, 4.6), (0.0, -6.2, 5.6), (0.0, -3.0, 6.6), (0.0, 1.0, 6.9),
        (0.0, 4.6, 6.4), (0.0, 7.0, 5.2), (0.0, 8.4, 4.4)]
TOP = None


def catmull(ctrl, n=240):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def profile(u):
    k = np.array([(0.0, 0.5, 0.45), (0.06, 0.85, 0.72), (0.12, 1.45, 1.15), (0.19, 2.1, 1.7), (0.26, 2.4, 2.0), (0.33, 2.9, 2.2),
                  (0.5, 3.9, 2.5), (0.7, 3.8, 2.5), (0.85, 3.1, 2.2), (0.95, 1.4, 1.0), (1.0, 0.6, 0.5)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def lerp3(a, b, t):
    return np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


def build(seed=13):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh, rf = config.r_haft, config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    N = len(pts) - 1
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i], (w, np.linalg.norm(tang[i]) * 1.8 + 0.3, hh), Rm), 0.5))
    # flank skirt of long hair: one continuous, overlapping fringe hanging along each flank
    for y in np.linspace(-2.6, 5.6, 9):
        for sx in (-1, 1):
            ops.append(("add", Ellipsoid((sx * 3.35, y, H + 4.5 - 0.05 * abs(y - 1.5)), (0.95, 1.5, 1.55)), 1.1))
    # shoulder and haunch masses under the coat, a heavy neck crest behind the ears
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 2.5, -3.4, H + 5.6), (1.7, 2.1, 1.8), rot_matrix(-15, 0, 0)), 1.0))  # shoulder
        ops.append(("add", Ellipsoid((sx * 2.4, 5.0, H + 5.4), (1.8, 2.3, 1.9), rot_matrix(18, 0, 0)), 1.0))  # haunch
    ops.append(("add", Ellipsoid((0, -6.0, H + 5.6), (2.3, 1.8, 1.3)), 1.0))  # neck crest
    # head frame; the dark eye stripes (realism pass) are raised bands built into the body so they
    # carry fur, either side of a smooth pale stripe that runs from the nose to the crown
    ih = int(0.15 * N)
    Rh = frame_at(tang[ih])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    w_h, hh_h = profile(u[ih])
    eyes, ears = [], []
    for sx in (-1, 1):
        e = pts[ih] + hx * sx * (w_h - 0.3) + hz * 0.45
        ea = pts[int(0.27 * N)] + hx * sx * 2.2 + hz * 1.25
        eyes.append(e)
        ears.append(ea)
        sp = [pts[int(0.03 * N)] + hx * sx * 0.38 + hz * 0.4, e + hz * 0.2 - hy * 0.2, e + hz * 0.25 + hy * 0.6, ea - hy * 0.35]
        for p0, p1 in zip(sp[:-1], sp[1:]):
            ops.append(("add", Cone(p0, p1, config.fdm_pick(0.42, 0.5)), 0.2))
    stripe = (pts[int(0.02 * N)] + hz * 0.55, pts[int(0.3 * N)] + hz * 2.1)
    # tail: short and bushy, carried out level behind
    tb = pts[-1] - np.array([0, 0.5, 0.1])
    ops.append(("add", Cone(tb, tb + np.array([0, 1.4, 0.05]), 0.8, 0.62), 0.5))
    ops.append(("add", Cone(tb + np.array([0, 1.4, 0.05]), tb + np.array([0, 2.5, -0.35]), 0.62, rh(0.3)), 0.3))
    # legs (realism pass): short and massive, the forelegs bowed (elbows out, wrists in) above
    # broad, flat digging forefeet; hind legs with a rounded hock
    legs, legsegs = [], []
    for y, front in ((-3.6, True), (4.8, False)):
        for sx in (-1, 1):
            sh = np.array([sx * 2.6, y, H + 5.2])
            el = np.array([sx * (3.9 if front else 3.0), y + (0.3 if front else -0.5), H + 2.9])
            ft = np.array([sx * (3.5 if front else 3.1), y + (-1.2 if front else 0.4), H + 0.8])
            r0 = 1.75 if front else 1.85
            ops.append(("add", Cone(sh, el, r0, r0 * 0.8), 0.7))
            ops.append(("add", Cone(el, ft, r0 * 0.8, r0 * 0.62), 0.5))
            if front:  # forearm muscle on the outside of the bow
                ops.append(("add", Ellipsoid(lerp3(el, ft, 0.3) + np.array([sx * 0.35, -0.2, 0]), (1.05, 1.05, 1.15)), 0.5))
            else:  # hock
                ops.append(("add", Sphere(lerp3(el, ft, 0.55) + np.array([0, 0.55, 0]), 0.75), 0.4))
            ops.append(("add", Ellipsoid(ft + np.array([0, -0.6, -0.22]), (1.65 if front else 1.15, 1.7 if front else 1.6, 0.62)), 0.45))  # foot
            legs.append((ft, sx, front))
            legsegs += [(sh, el, r0), (el, ft, r0 * 0.75)]
    f = field_from_ops(ops, h, pad=1.8)
    # ---- coat (realism pass): directional lock fur along the body (the old world-axis grooves read
    # as quills): long and coarse over the back and flanks, short on the face and legs; the pale face
    # stripe and the nose stay smooth
    regions = spline_regions(pts, u, profile, [
        (0.0, 0.12, 0.24, 0.4, 0.025),   # snout
        (0.12, 0.3, 0.32, 0.6, 0.05),    # head and cheeks
        (0.3, 0.95, 0.6, 1.7, 0.13),     # back and flanks: long, coarse guard hair
        (0.95, 1.0, 0.5, 1.3, 0.1),      # rump
    ], seed, pieces=3, droop=0.6, pad=1.4)
    regions += limb_regions(legsegs, seed + 40, 0.36, 0.7, 0.05)  # legs: short
    regions.append(LockFur([(tb, tb + np.array([0, 2.5, -0.35]), 1.0)], (0, 0.9, -0.3), 0.45, 1.2, 0.1, seed + 60))  # tail
    body_fur = LockFur([], (0, 0.9, -0.5), 0.55, 1.5, 0.11, seed + 70)
    quiet = [(pts[0], pts[int(0.03 * N)], 0.9), (stripe[0], stripe[1], 0.42)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.7)
    # ---- claws (realism pass): long, curved digging claws on the forefeet, three segments each
    for ft, sx, front in legs:
        for k in range(5):
            a = math.radians(-32 + 64 * k / 4)
            d = _n(np.array([math.sin(a) + 0.1 * sx, -math.cos(a), 0.0]))
            b = ft + np.array([(k - 2) * (0.5 if front else 0.42), -1.6, -0.25]) + d * 0.5
            L = 2.6 if front else 1.1
            c1 = b + d * L * 0.4 + np.array([0, 0, 0.25])
            c2 = b + d * L * 0.75 + np.array([0, 0, 0.1])
            c3 = b + d * L + np.array([0, 0, -0.5])
            f.add(Cone(b, c1, rh(0.33), rh(0.3)), k=0.08)
            f.add(Cone(c1, c2, rh(0.3), rf(0.22)), k=0.03)
            f.add(Cone(c2, c3, rf(0.22), rf(0.12)), k=0.02)
    # ---- head: eyes, ears, nose pad, snarl with a dropped lower jaw, whiskers
    for sx, e, ea in zip((-1, 1), eyes, ears):
        f.add(Sphere(e + hy * 0.08, 0.32), k=0.06)  # eye
        f.add(Ellipsoid(ea, (0.5, 0.65, 0.6), Rh), k=0.2)  # low rounded ear
        f.sub(Sphere(ea - hy * 0.36 + hx * sx * 0.08, 0.24), k=0.05)
    nose = pts[0] - hy * 0.2 + hz * 0.05
    f.add(Ellipsoid(nose, (0.62, 0.38, 0.45), Rh), k=0.15)
    for sx in (-1, 1):
        f.sub(Sphere(nose - hy * 0.34 + hx * sx * 0.26, 0.16), k=0.02)
    up = pts[int(0.07 * N)] - hz * 0.55  # underside of the upper jaw
    f.sub(Ellipsoid(up + hy * 0.3, (0.55, 1.5, 0.28), Rh), k=0.1)  # palate
    hinge = pts[int(0.17 * N)] - hz * 0.85
    ja = math.radians(28.0)
    dj = _n(-hy * math.cos(ja) - hz * math.sin(ja))
    Rj = np.stack([hx, -dj, np.cross(hx, -dj)], 1)
    nj = Rj[:, 2]
    jt = hinge + dj * 2.7
    f.add(Cone(hinge, jt, 0.8, rh(0.5)), k=0.3)
    f.add(Ellipsoid(hinge + dj * 1.6 + nj * 0.35, (0.4, 0.9, 0.16), Rj), k=0.08)  # tongue
    for sx in (-1, 1):
        q = up + hx * sx * 0.5 - hy * 1.0
        f.add(Cone(q, q - hz * 0.65, rf(0.22), rf(0.1)), k=0.04)  # upper canine
        ql = jt + hx * sx * 0.4 + nj * 0.3 - dj * 0.3
        f.add(Cone(ql, ql + nj * 0.6, rf(0.22), rf(0.1)), k=0.04)  # lower canine
        f.add(Cone(up + hx * sx * 0.62 - hy * 0.9, up + hx * sx * 0.8 + hy * 1.0 + hz * 0.2, rh(0.25), rh(0.25)), k=0.15)  # curled lip
        if not config.FDM:  # whiskers: a few fine strands swept back from the whisker pad
            wp = pts[int(0.04 * N)] + hx * sx * 0.55 - hz * 0.1
            for k in range(3):
                d = _n(hx * sx * 1.0 + hy * 0.8 + hz * (0.25 - 0.25 * k))
                f.add(Cone(wp, wp + d * 1.5, rf(0.16), rf(0.12)), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(pts[len(pts) // 2], (0, 0, 1), t_max=5.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- sett (realism pass): a bigger earth bank behind with a deep, dark tunnel mouth beside the
    # tail, the excavated spoil fanning out from it, roots, and a bone
    gops = []
    crag = lambda n, a=0.35: (lambda X, Y, Z: a * n(X, Y, Z))
    nb1, nb2 = Noise3(1.2, seed), Noise3(0.45, seed + 7)
    gops.append(("add", Displace(Ellipsoid((0.8, 8.5, H - 0.6), (6.6, 2.4, 6.2)),
                                 lambda X, Y, Z: 0.35 * nb1(X, Y, Z) + 0.18 * nb2(X, Y, Z), 0.55), 0.0))  # bank: lumpy, crumbly earth
    hole = np.array([3.4, 6.9, H + 1.2])
    gops.append(("sub", Ellipsoid(hole, (1.8, 1.3, 1.45)), 0.3))  # tunnel mouth
    gops.append(("sub", Cone(hole, hole + np.array([0.3, 1.8, -0.2]), 1.35, 0.9), 0.3))  # the tunnel running back into the bank
    rng = np.random.default_rng(seed)
    for k in range(11):  # spoil: a fan of loose earth from the hole, out past the flank
        a = math.radians(rng.uniform(-60, 30))
        r = rng.uniform(1.8, 5.2)
        c = hole + np.array([r * math.cos(a) + 1.2, -1.6 + r * math.sin(a) * 0.6, 0.0])
        c[2] = H + 0.35 - 0.04 * r
        if np.hypot(c[0], c[1]) > 11.0:
            continue
        gops.append(("add", Displace(Ellipsoid(c, (1.1, 0.8, 0.5)), crag(Noise3(0.6, k), 0.2), 0.2), 0.4))
    for k in range(9):  # soil and stones scraped up by the forefeet
        a = math.radians(-150 + 120 * k / 8)
        c = np.array([3.0 * math.cos(a) * 1.4, -7.8 + 1.4 * math.sin(a), H + 0.3])
        gops.append(("add", Displace(Ellipsoid(c, (1.1, 0.8, 0.5)), crag(Noise3(0.6, k + 20), 0.25), 0.2), 0.4))
    for p0, mid, p1, r0 in (((-4.4, 8.6, H + 2.8), (-6.8, 8.0, H + 2.4), (-8.2, 5.8, H - 0.2), 0.55),
                            ((-1.6, 9.8, H + 3.8), (-2.6, 10.3, H + 2.6), (-3.4, 10.4, H + 1.2), 0.35),
                            ((5.6, 9.6, H + 3.4), (5.0, 8.0, H + 3.6), (4.8, 6.9, H + 2.6), 0.32)):  # one dangling over the hole
        gops += bezier_tube_ops(p0, mid, p1, rh(r0), rh(0.25), n=12, k=0.3)
    gops += bone_ops((-8.4, -3.0, H + 0.35), (-6.6, -6.4, H + 0.35), r=0.4, knob=0.7)
    gf = field_from_ops(gops, config.vox(0.09), pad=0.6)
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.broadcast_to(np.hypot(Xg, Yg), gf.d.shape) - (R_top - 0.2)).astype(np.float32)  # keep the ground clutter on the base top
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the back above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_badger.py",
#  "items": [
#   {"id": "detail:giant_badger", "name": "Giant Badger", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/giant_badger.jpg", "hp": 13, "armor_class": 10, "challenge": 0.25, "stat_block": "Giant Badger (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland"],
#     "features": ["coarse fur", "digging claws", "face stripes", "snarl"],
#     "gear": ["bone"],
#     "pose": ["braced, snarling"],
#     "race": ["giant badger"],
#     "role": ["brawler"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
