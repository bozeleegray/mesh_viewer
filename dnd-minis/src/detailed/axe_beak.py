"""Axe Beak, Large, 50 mm base: the tall, flightless, bad-tempered bird of the plains, named for its
huge, deep, hatchet-shaped beak. It charges across short grass in mid-stride: the left foot planted
forward, the right pushing off on its toes behind, its long neck thrust forward and low, the beak
gaping in a hiss, and its stubby vestigial wings flared out from the shoulders in threat.

Built in the 25 mm frame and scaled x1.85 onto the 50 mm base:
- Body: a deep, egg-shaped body tilted nose-up with a scale-feather texture, two rows of shaggy
  plumes hanging from the belly and thighs, and a short fan of tail plumes cocked up behind.
- Neck and head: a long, thick S-neck to a small head with a brow ridge over a round eye and a
  short crest of swept-back feathers.
- Beak: the axe. A tall, laterally flattened upper mandible built from side-by-side vertical rods,
  whose cutting edge drops forward into a deep axe-head bit with a hooked point, over a shorter lower
  mandible dropped open in a hiss with a tongue inside.
- Wings: stubby vestigial wings (an arm bone and a fan of five flight feathers) flared from the shoulders.
- Legs: heavy feathered drumsticks, long scaly shanks with ring scutes, three thick forward toes and
  a hind toe on each foot, every toe ending in a hooked claw.

Base (earth): grass tufts, a weathered stone and a few pebbles.

SRD 5.1 stat block: Axe Beak, HP 19.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.mummy import Band
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube, spline

SCALE = 1.85
META = {"name": "Axe Beak", "diam": 50.0, "size": "L", "height": 36.0, "color": (150, 120, 84)}
TAGS = {"category": "monster", "race": "axe beak", "creature_type": "beast", "role": "beast",
        "weapons": ["beak"], "gear": [], "armor": "none",
        "features": ["axe beak", "flightless bird", "vestigial wings", "long legs", "feathers", "talons", "grass"],
        "pose": "charging mid-stride, neck thrust forward, beak gaping"}
HEAD_TOP = None


def _bez(p0, p1, p2, n):
    return [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in np.linspace(0, 1, n)]


def _leg(f, sx, hip, knee, hock, ankle, toe_dirs, rf):
    """Feathered drumstick, scaly shank (hock to ankle), three forward toes and a hind toe with claws."""
    f.add(Ellipsoid(0.5 * (hip + knee) + np.array([sx * 0.15, 0, 0]), (1.35, 1.7, 2.0),
                    rot_matrix(-20, sx * 6, 0)), k=0.5)                                     # drumstick
    f.add(Tube([knee, 0.5 * (knee + hock) + np.array([0, 0.15, 0]), hock], [0.85, 0.62, 0.46]), k=0.35)
    f.add(Sphere(hock, 0.5), k=0.15)
    f.add(Tube([hock, 0.5 * (hock + ankle), ankle], [0.46, 0.42, 0.44]), k=0.12)           # shank
    f.add(Sphere(ankle, 0.5), k=0.12)
    # ring scutes down the shank
    ax = _n(ankle - hock)
    for t in np.linspace(0.12, 0.88, 7):
        c = hock + (ankle - hock) * t
        f.sub(Torus(c, ax, 0.47, 0.08), k=0.02)                                        # shallow groove
    G = np.array([0, 0, 1.0])
    for j, d in enumerate(toe_dirs):
        d = _n(np.asarray(d, float))
        hind = j == len(toe_dirs) - 1
        L = 1.0 if hind else (2.2 if j == 1 else 1.8)
        p0 = ankle
        p1 = np.array([ankle[0], ankle[1], ankle[2]]) + d * L * 0.45
        p1[2] = max(p1[2] - 0.5, f.lo[2] + 0.9)
        p2 = ankle + d * L
        p2[2] = f.lo[2] + 0.85
        pts = _bez(p0, p1, p2, 6)
        f.add(Tube(pts, list(np.linspace(0.42, 0.34, len(pts)))), k=0.1)
        for q in pts[2::2]:
            f.add(Ellipsoid(q - G * 0.12, (0.4, 0.4, 0.3)), k=0.08)                       # knuckle pads
        tip = p2 + d * 0.45 - G * 0.25
        f.add(Cone(p2, tip, 0.32, rf(0.12)), k=0.05)                                       # hooked claw


def build(seed=2212):
    global HEAD_TOP
    _, H, R_top = base_dims(25.0)
    R50, H50, R_top50 = base_dims(50.0)
    h = config.vox(0.06)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Z = lambda z: H + z  # noqa: E731
    lim = R_top50 / SCALE
    f = Field((-lim, -lim, H - 0.5), (lim, lim, Z(21.0)), h)
    sn = Noise3(0.9, seed)
    # ---------------------------------------------------------------- body
    bc = np.array([0.0, 1.4, Z(11.2)])
    f.add(Ellipsoid(bc, (2.5, 3.5, 2.6), rot_matrix(14, 0, 0)), k=0.0)
    f.add(Ellipsoid(bc + np.array([0, -2.2, 0.9]), (2.1, 1.9, 2.1)), k=0.9)                # deep breast
    f.add(Ellipsoid(bc + np.array([0, 2.6, 0.6]), (1.8, 1.6, 1.5)), k=0.8)                 # rump
    # ---------------------------------------------------------------- neck and head
    neck = spline([bc + np.array([0, -2.6, 1.8]), np.array([0, -3.4, Z(15.2)]), np.array([0, -4.6, Z(17.0)]),
                   np.array([0, -6.0, Z(17.4)])], 6)
    f.add(Tube(neck, list(np.linspace(1.45, 0.85, len(neck)))), k=0.5)
    hc = np.array([0.0, -6.5, Z(17.6)])
    f.add(Ellipsoid(hc, (0.95, 1.15, 1.0), rot_matrix(-8, 0, 0)), k=0.45)
    # ---------------------------------------------------------------- the axe beak
    w = lambda y, z: hc + np.array([0, y, z])  # noqa: E731
    # upper mandible: a laterally flattened hatchet plate, built from vertical rods side by side; its
    # cutting edge drops forward so the beak deepens into a heavy axe-head bit, then hooks down at the tip
    N = 15
    prof = []
    for i in range(N):
        u = i / (N - 1)
        y = -0.6 - 2.9 * u
        top = 0.75 + 0.15 * math.sin(math.pi * min(u, 0.8)) - 0.8 * max(0.0, u - 0.8) / 0.2
        bot = -0.4 - 2.0 * u ** 1.4
        hw = rf(0.58 - 0.3 * u)
        prof.append((y, top, bot, hw))
        f.add(Cone(w(y, top - hw * 0.6), w(y, bot + hw * 0.6), hw, hw), k=0.12)
    y_t, top_t, bot_t, hw_t = prof[-1]
    f.add(Cone(w(y_t, bot_t + 0.2), w(y_t + 0.45, bot_t - 0.5), 0.36, rf(0.14)), k=0.1)     # hooked point of the bit
    # lower mandible, dropped open below the bit's heel
    hinge = w(-0.55, -0.55)
    jd = _n(np.array([0, -math.cos(math.radians(40)), -math.sin(math.radians(40))]))
    jn = np.array([0, -jd[2], jd[1]])                 # in-plane normal, pointing up toward the gape
    for i in range(9):
        u = i / 8
        c = hinge + jd * 1.5 * u
        dp = 0.62 - 0.3 * u
        hw = rf(0.5 - 0.24 * u)
        f.add(Cone(c + jn * (0.1 - hw * 0.5), c - jn * (dp - hw * 0.5), hw, hw), k=0.1)
    f.add(Tube([hinge + jn * 0.2, hinge + jd * 0.7 + jn * 0.3, hinge + jd * 1.15 + jn * 0.32], [0.24, 0.2, rf(0.16)]), k=0.04)  # tongue
    # cutting edge: a shallow groove along each side of the upper mandible
    for sx in (-1, 1):
        f.sub(Tube([w(y, bot + 0.35) + np.array([sx * hw, 0, 0]) for (y, top, bot, hw) in prof[2:12]], [0.08] * 10), k=0.02)
        f.add(Sphere(hc + np.array([sx * 0.72, -0.35, 0.3]), 0.28), k=0.03)              # eye
        f.add(Ellipsoid(hc + np.array([sx * 0.62, -0.45, 0.62]), (0.36, 0.5, 0.16), rot_matrix(0, sx * 18, 0)), k=0.08)  # brow
        f.sub(Ellipsoid(w(-1.25, 0.5) + np.array([sx * 0.5, 0, 0]), (0.08, 0.22, 0.1)), k=0.02)  # nostril
    for j in range(5):                                                                     # swept-back crest
        b = hc + np.array([(j - 2) * 0.3, 0.4, 0.75 - 0.08 * abs(j - 2)])
        f.add(Cone(b, b + np.array([(j - 2) * 0.2, 1.5, 0.55 - 0.1 * abs(j - 2)]), 0.26, rf(0.14)), k=0.06)
    # ---------------------------------------------------------------- legs: left planted forward, right pushing off
    toes_fwd = lambda a: [rot_matrix(0, 0, a + o) @ np.array([0, -1.0, 0]) for o in (-32, 0, 32)] + \
        [rot_matrix(0, 0, a) @ np.array([0, 1.0, 0])]  # noqa: E731
    _leg(f, 1, np.array([1.4, 0.8, Z(10.2)]), np.array([1.7, -0.7, Z(8.4)]), np.array([1.85, 0.4, Z(4.9)]),
         np.array([1.75, -1.6, Z(1.15)]), toes_fwd(-6), rf)
    _leg(f, -1, np.array([-1.4, 1.6, Z(10.2)]), np.array([-1.7, 0.6, Z(8.2)]), np.array([-1.9, 4.0, Z(5.6)]),
         np.array([-1.7, 3.4, Z(1.3)]), toes_fwd(4), rf)
    # ---------------------------------------------------------------- stubby wings flared out
    for sx in (-1, 1):
        sh = bc + np.array([sx * 2.0, -1.1, 1.3])
        wr = sh + np.array([sx * 1.7, 0.5, 0.9])
        f.add(Tube([sh, 0.5 * (sh + wr) + np.array([0, -0.1, 0.25]), wr], [0.6, 0.48, 0.36]), k=0.3)
        for j in range(5):
            t = j / 4
            root = sh + (wr - sh) * (0.35 + 0.65 * t)
            d = _n(np.array([sx * (0.15 + 0.5 * t), 1.0, -0.7 + 0.35 * t]))
            L = 1.2 + 0.5 * math.sin(math.pi * t)
            nrm = _n(np.cross(d, np.array([sx * 1.0, 0, 0.4])))
            f.add(Band(root + d * L, nrm, L * 1.05, 0.42, config.fdm_pick(0.15, 0.28), side=d), k=0.06)
    # ---------------------------------------------------------------- cocked tail plumes
    t0 = bc + np.array([0, 3.4, 1.0])
    f.add(Ellipsoid(t0 + np.array([0, -0.2, -0.3]), (1.4, 1.3, 1.1)), k=0.5)  # tail root, closes the crease under the fan
    for j in range(7):
        a = math.radians(-42 + 14 * j)
        d = _n(np.array([math.sin(a), math.cos(a), 0.55 - 0.25 * abs(math.sin(a))]))
        L = 1.9 - 0.25 * abs(j - 3) / 3
        nrm = _n(np.cross(d, np.array([1.0, 0, 0])) + np.array([0, 0, 0.2]))
        f.add(Band(t0 + d * L, nrm, L * 1.1, 0.5, config.fdm_pick(0.16, 0.28), side=d), k=0.06)
    # ---------------------------------------------------------------- shaggy plumes hanging from belly and thighs
    for row, (zo, n_p) in enumerate(((-1.6, 26), (-0.9, 22))):
        for j in range(n_p):
            a = 2 * math.pi * (j + 0.5 * row) / n_p + rng.uniform(-0.06, 0.06)
            o = np.array([bc[0], bc[1] + 0.6, bc[2] + zo + 0.6])
            p = f.surface_point(o, _n(np.array([2.1 * math.cos(a), 2.9 * math.sin(a), -0.6])), 5.0)
            if p is None:
                continue
            L = rng.uniform(1.0, 1.5) * (1.0 if row == 0 else 0.75)
            tip = p + np.array([0.2 * math.cos(a), 0.3 + 0.2 * math.sin(a), -L])
            f.add(Cone(p + np.array([0, 0, 0.1]), tip, config.fdm_pick(0.26, 0.34), rf(config.fdm_pick(0.12, 0.28))), k=0.08)
    # ---------------------------------------------------------------- scale-feather texture on the body and neck
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.2
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    v = Zb * 3.0 + Yb * 1.2
    row = np.floor(v)
    u = Xb * 3.0 + 0.5 * (row % 2)
    sd = np.clip(np.sqrt((u - np.floor(u) - 0.5) ** 2 + (v - row - 0.3) ** 2), 0, 0.6)
    near = (Zb > Z(7.6)) & (Yb > hc[1] + 0.9) & (np.abs(Xb) < 3.0)
    f.d[band] = (f.d[band] + np.where(near, 0.15 * sd ** 2 + 0.03 * sn(Xb, Yb, Zb), 0.0)).astype(np.float32)
    HEAD_TOP = float((hc[2] + 1.3 - H) * SCALE)
    # ---------------------------------------------------------------- ground: grass tufts, a stone, pebbles
    # ---------------------------------------------------------------- clip, mesh, scale onto the 50 mm base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (lim - 0.2)).astype(np.float32)
    f.d = np.nan_to_num(f.d, nan=1.0).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    m = m.translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    gops = []
    for cx, cy in ((-6.8, -5.6), (7.4, -3.0), (-5.4, 7.6), (6.2, 7.4), (0.8, -10.2)):
        for _ in range(9):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.7)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = math.radians(rng.uniform(18, 42))
            ln = rng.uniform(1.0, 1.7)
            d = np.array([math.cos(a) * math.sin(lean), math.sin(a) * math.sin(lean), math.cos(lean)])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15, p0 + d * ln,
                                    rf(0.26), rf(0.16), n=4, k=0.05)
    gops.append(("add", Displace(Ellipsoid(np.array([-8.4, 1.2, H + 0.3]), (1.9, 1.5, 1.2), rot_matrix(0, 10, 25)),
                                 lambda X, Y, Z: 0.12 * sn(X, Y, Z), 0.15), 0.3))
    for (x, y, r) in ((8.6, 2.6, 0.65), (3.4, -8.8, 0.5), (-2.8, 9.6, 0.55), (-9.6, -2.6, 0.45)):
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = Field((-lim, -lim, H - 0.5), (lim, lim, H + 2.4), h)
    gf.apply_ops(gops)
    gZ = gf.grid()[2]
    gf.d = np.maximum(gf.d, (H - 0.45) - np.broadcast_to(gZ, gf.d.shape)).astype(np.float32)
    gf.d[gf.d == 0] = 1e-4
    ground = gf.to_manifold().translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    base, _ = textured_base(50.0, "earth", seed=seed)
    return base + m + ground


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/axe_beak.py",
#  "items": [
#   {"id": "detail:axe_beak", "name": "Axe Beak", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/axe_beak.jpg", "hp": 19, "armor_class": 11, "challenge": 0.25, "stat_block": "Axe Beak (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills", "jungle", "swamp"],
#     "features": ["axe beak", "feathers", "flightless bird", "grass", "long legs", "talons", "vestigial wings"],
#     "pose": ["charging mid-stride, neck thrust forward, beak gaping"],
#     "race": ["axe beak"],
#     "role": ["beast"],
#     "weapons": ["beak"]}}
#  ]}
# ///
