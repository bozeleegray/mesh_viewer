"""Giant Owl, Large, 50 mm base: the great, silent hunting owl of old forests, wise enough to speak
Sylvan and to choose its own friends. It crouches on a broken, dead tree stump over the giant rat it
has just taken, mantling: both wings spread wide and swept down and forward like a cloak, so the
outer primaries touch the forest floor on either side. Its round head is turned toward the viewer.

Built in the 25 mm frame and scaled x1.85 onto the 50 mm base (as the Axe Beak is):
- Body: a broad, barrel-chested owl body leaning forward over its catch, with fine feather-tip scallops
  on the back and arm coverts, smooth flight-feather vanes, and soft, broken barring across the breast.
- Head: a large round head turned 28 degrees to its right, with a dished facial disc (one shallow bowl
  round each eye) framed by a continuous raised ruff with radiating disc feathers, a central ridge between the eyes, big round eyes with a
  sunken pupil under heavy brows, a small hooked beak, and two feathered ear tufts.
- Wings: mantling. Each arm (shoulder, elbow, wrist, hand) is raised and swept out and forward; seven
  secondaries hang from the forearm and nine primaries fan from the hand down to the ground, under
  two rows of coverts.
- Tail: a short fan of tail feathers pressed down over the back edge of the stump.
- Legs: feathered "trousers" down to the toes; each foot has two forward toes, an outer toe and a
  hind toe, all ending in long hooked talons sunk into the rat and the bark.
- Prey: a limp giant rat lying across the front of the stump, its head hanging over the edge and its
  long tail draped down the bark.
- Stump: a broken, hollow-topped dead trunk with spreading roots, deep vertical bark furrows, splintered
  spikes at the back of the break, a snapped branch stub and two bracket fungi.

Base (earth): a forest floor with fallen leaves and a few pebbles.

SRD 5.1 stat block: Giant Owl, HP 19.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.mummy import Band
from detailed.undead import Tube, spline

SCALE = 1.85
META = {"name": "Giant Owl", "diam": 50.0, "size": "L", "height": 32.0, "color": (128, 104, 78)}
TAGS = {"category": "monster", "race": "giant owl", "creature_type": "beast", "role": "beast",
        "weapons": ["talons", "beak"], "gear": [], "armor": "none",
        "features": ["giant owl", "feathered wings", "facial disc", "ear tufts", "talons", "prey",
                     "tree stump", "bracket fungus", "leaves"],
        "pose": "mantling over its prey on a stump, wings spread down to the ground, head turned"}
HEAD_TOP = None


def _wing(f, sx, sh, ground, rf):
    """Mantling wing: arm bones raised and swept out and forward, secondaries hanging from the forearm,
    primaries fanned from the hand down to the ground, two rows of coverts over the arm."""
    el = sh + np.array([sx * 2.2, 0.3, 1.3])
    wr = sh + np.array([sx * 4.5, -0.9, 0.0])
    hd = sh + np.array([sx * 5.7, -2.0, -3.0])
    hh = config.fdm_pick(0.17, 0.3)
    f.add(Cone(sh, el, 0.7, 0.52), k=0.35)
    f.add(Cone(el, wr, 0.52, 0.4), k=0.2)
    f.add(Cone(wr, hd, 0.4, 0.3), k=0.15)
    span = _n(hd - sh)
    # wing surface normal: the wing is cupped forward around the prey, so it faces mostly -Y (inside) / +Y
    for i in range(7):                                                       # secondaries along the forearm
        t = i / 6
        root = el + (wr - el) * t
        d = _n(np.array([sx * (0.1 + 0.25 * t), -0.25 - 0.2 * t, -1.0]))
        L = 3.9 + 0.7 * t
        nrm = _n(np.cross(d, span)) * sx
        f.add(Band(root + d * L * 0.5 + nrm * 0.05 * i, nrm, L * 0.5, 0.78, hh, side=d), k=0.06)
    for i in range(3):                                                       # tertials by the body
        root = sh + (el - sh) * (0.3 + 0.3 * i)
        d = _n(np.array([sx * 0.15, 0.1, -1.0]))
        nrm = _n(np.cross(d, span)) * sx
        f.add(Band(root + d * 1.6, nrm, 1.7, 0.6, hh, side=d), k=0.2)
    for i in range(10):                                                      # primaries fanned to the ground
        t = i / 9
        root = hd + (wr - hd) * t * 0.9
        # fan from forward (outermost) round to the back; a broad, rounded owl wingtip, not a spike
        d = _n(np.array([sx * (0.55 - 0.3 * t), -1.0 + 1.5 * t, -1.0 + 0.15 * t]))
        reach = (root[2] - (ground - 0.25)) / max(-d[2], 0.3)
        # the longest primaries (2nd to 5th from the outside) reach the floor; the outermost is a little
        # shorter and the inner ones step back up, so the tip of the wing is rounded and the trailing edge stepped
        L = reach if 1 <= i <= 4 else min(reach, (5.4 if i == 0 else 6.2 - 1.5 * t))
        nrm = _n(np.cross(d, span)) * sx
        w = 0.82 + 0.22 * t                                                  # inner primaries are broader
        f.add(Band(root + d * L * 0.5 - nrm * 0.07 * i, nrm, L * 0.5, w, hh, side=d), k=0.08)
        f.add(Cone(root, root + d * L * 0.85, rf(0.15), rf(0.09)), k=0.04)  # rachis, stiffens the vane
    for (a, b, off, w) in ((sh, el, 0.9, 1.2), (el, wr, 1.0, 1.15), (wr, hd, 0.8, 1.0),   # coverts
                           (sh, el, 1.9, 0.9), (el, wr, 2.0, 0.9)):
        d = _n(np.array([sx * 0.15, -0.3, -1.0]))
        nrm = _n(np.cross(d, span)) * sx
        m = (a + b) / 2 + d * off
        f.add(Band(m, nrm, float(np.linalg.norm(b - a)) * 0.6, w, hh + 0.1, side=_n(b - a)), k=0.25)
    return hd


def _foot(f, sx, knee, ankle, toes, rf):
    """Feathered leg to the ankle, four toes with long hooked talons."""
    f.add(Ellipsoid(0.5 * (knee + ankle), (0.85, 0.8, float(np.linalg.norm(knee - ankle)) * 0.6)), k=0.45)
    f.add(Sphere(ankle, 0.55), k=0.25)
    for (end, sink) in toes:
        end = np.asarray(end, float)
        mid = 0.5 * (ankle + end) + np.array([0, 0, 0.25])
        f.add(Tube([ankle, mid, end], [0.36, 0.3, 0.26]), k=0.1)
        d = _n(end - ankle)
        c1 = end + d * 0.35 + np.array([0, 0, -0.1])
        c2 = c1 + d * 0.15 + np.array([0, 0, -sink])
        f.add(Tube([end, c1, c2], [0.24, rf(0.18), rf(0.1)]), k=0.04)        # talon hooks down


def build(seed=1937):
    global HEAD_TOP
    _, H, R_top = base_dims(25.0)
    R50, H50, R_top50 = base_dims(50.0)
    h = config.vox(0.06)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Z = lambda z: H + z  # noqa: E731
    lim = R_top50 / SCALE
    f = Field((-lim, -lim, H - 0.5), (lim, lim, Z(17.5)), h)
    sn = Noise3(0.8, seed)
    bn = Noise3(1.6, seed + 1)
    # ---------------------------------------------------------------- stump
    sc = np.array([0.0, 0.7])
    CR = Z(5.0)                                                                 # top of the break

    def bark(X, Y, Zz):
        a = np.arctan2(Y - sc[1], X - sc[0])
        return (0.13 * np.abs(np.sin(a * 8.0 + 1.6 * bn(X, Y, Zz) + 0.15 * Zz)) - 0.06 + 0.05 * sn(X, Y, Zz)).astype(np.float32)

    f.add(Displace(Cone(np.array([sc[0], sc[1], H - 0.5]), np.array([sc[0], sc[1], CR - 0.3]), 2.75, 2.35), bark, 0.2), k=0.0)
    for j in range(6):                                                          # spreading roots
        a = 2 * math.pi * j / 6 + 0.4
        dr = np.array([math.cos(a), math.sin(a), 0.0])
        p0 = np.array([sc[0], sc[1], Z(1.6)]) + dr * 2.0
        p1 = np.array([sc[0], sc[1], Z(0.2)]) + dr * (3.6 + 0.5 * (j % 2))
        f.add(Displace(Cone(p0, p1, 0.85, 0.35), bark, 0.2), k=0.6)
    f.sub(Ellipsoid(np.array([sc[0] + 0.2, sc[1] + 0.3, CR + 0.2]), (1.3, 1.1, 0.7)), k=0.3)  # rotten hollow in the break
    for (x, y, zt, r) in ((-1.6, 2.2, 2.2, 0.55), (-0.5, 2.7, 3.0, 0.5), (0.9, 2.6, 2.4, 0.5), (1.9, 1.8, 1.5, 0.45)):
        b = np.array([sc[0] + x, sc[1] + y - 0.5, CR - 0.8])
        f.add(Cone(b, b + np.array([x * 0.25, 0.35, zt]), r * 0.8, rf(0.1)), k=0.15)    # splintered spikes at the back
    stub0 = np.array([sc[0] - 2.2, sc[1] + 0.6, Z(3.2)])
    f.add(Displace(Cone(stub0, stub0 + np.array([-1.7, 0.5, 0.9]), 0.65, 0.42), bark, 0.2), k=0.35)  # snapped branch
    for (x, y, z, s) in ((2.3, -0.4, Z(2.3), 1.0), (2.0, 0.6, Z(3.2), 0.75)):
        a = math.atan2(y - sc[1], x - sc[0])
        f.add(Ellipsoid(np.array([x, y, z]), (1.0 * s, 0.75 * s, config.fdm_min(0.26, 0.6) * s + 0.1),
                        rot_matrix(0, 0, math.degrees(a))), k=0.15)             # bracket fungi
    # ---------------------------------------------------------------- prey: a giant rat across the front of the stump
    rc = np.array([0.3, -1.85, CR + 0.3])
    f.add(Ellipsoid(rc, (1.75, 0.9, 0.68), rot_matrix(0, 8, -10)), k=0.3)
    rh0 = rc + np.array([-1.3, -0.35, 0.0])
    rh1 = rh0 + np.array([-1.1, -0.55, -0.55])
    f.add(Cone(rh0, rh1, 0.55, rf(0.2)), k=0.25)                               # head hanging over the edge
    for e in (np.array([0.0, 0.32, 0.28]), np.array([0.05, -0.32, 0.22])):
        f.add(Ellipsoid(rh0 + np.array([-0.25, 0, 0]) + e, (0.12 + config.fdm_pick(0.0, 0.1), 0.26, 0.26)), k=0.05)  # ears
    rt = spline([rc + np.array([1.45, 0.2, 0.0]), rc + np.array([2.2, 0.0, -0.2]), np.array([2.55, -0.9, CR - 1.0]),
                 np.array([2.35, -1.2, CR - 2.6]), np.array([2.75, -1.0, Z(0.9)])], 8)
    f.add(Tube(rt, list(np.linspace(config.fdm_pick(0.3, 0.38), config.fdm_pick(0.2, 0.34), len(rt)))), k=0.06)  # tail down the bark
    # ---------------------------------------------------------------- owl body
    bc = np.array([0.0, 0.9, CR + 3.3])
    f.add(Ellipsoid(bc, (2.15, 1.95, 2.7), rot_matrix(-18, 0, 0)), k=0.0)
    f.add(Ellipsoid(bc + np.array([0, -0.9, 0.8]), (1.85, 1.3, 1.7)), k=0.7)    # deep breast
    f.add(Ellipsoid(bc + np.array([0, 0.6, 1.9]), (2.2, 1.6, 1.1)), k=0.8)      # hunched shoulders
    # ---------------------------------------------------------------- head, turned to its right
    turn = rot_matrix(0, 0, -28)
    hc = bc + np.array([0, -0.6, 3.25])
    L = lambda x, y, z: hc + turn @ np.array([x, y, z])  # noqa: E731
    f.add(Ellipsoid(hc, (1.8, 1.55, 1.5), turn), k=0.7)
    for sx in (-1, 1):
        f.sub(Ellipsoid(L(sx * 0.68, -1.6, 0.05), (0.78, 0.45, 0.85), turn), k=0.3)  # facial disc: a bowl round each eye
    for sx in (-1, 1):                                                         # ruff framing the disc: one soft rim
        rim = [L(sx * 1.42 * math.cos(a), -1.05 + 0.25 * abs(math.cos(a)), 0.05 + 1.12 * math.sin(a))
               for a in np.linspace(math.radians(90), math.radians(-128), 14)]
        f.add(Tube(spline(rim, 4), [0.26] * len(spline(rim, 4))), k=0.2)
    disc = []
    for sx in (-1, 1):                                                         # radiating disc feathers round each eye
        for j in range(14):
            a = 2 * math.pi * j / 14
            c0 = L(sx * 0.68 + 0.5 * math.cos(a), -1.55, 0.05 + 0.55 * math.sin(a))
            c1 = L(sx * 0.68 + 0.82 * math.cos(a), -1.3, 0.05 + 0.85 * math.sin(a))
            disc.append(Cone(c0, c1, rf(0.07), rf(0.05)))
    for c in disc:
        f.add(c, k=0.05)
    f.add(Ellipsoid(L(0, -1.45, 0.25), (0.26, 0.3, 0.7), turn), k=0.2)          # ridge between the eyes
    for sx in (-1, 1):
        f.add(Sphere(L(sx * 0.66, -1.28, 0.12), 0.43), k=0.04)                  # eye
        f.sub(Sphere(L(sx * 0.66, -1.78, 0.12), 0.2), k=0.03)                   # sunken pupil
        f.add(Ellipsoid(L(sx * 0.66, -1.3, 0.56), (0.55, 0.38, 0.16), turn @ rot_matrix(-10, -sx * 14, 0)), k=0.08)  # brow, raised to the outer corner
        for j in range(3):                                                      # ear tuft: three flat feathers, fanned
            b = L(sx * (0.75 + 0.2 * j), -0.5 + 0.28 * j, 0.95)
            tip = L(sx * (1.45 + 0.1 * j), -0.25 + 0.4 * j, 2.25 - 0.32 * j)
            ax = _n(tip - b)
            nrm = _n(np.cross(ax, turn @ np.array([1.0, 0.0, 0.0])))
            Lt = float(np.linalg.norm(tip - b))
            f.add(Band(0.5 * (b + tip), nrm, Lt * 0.55, 0.3 - 0.04 * j, config.fdm_pick(0.14, 0.3), side=ax), k=0.15)
    f.add(Cone(L(0, -1.55, -0.2), L(0, -1.95, -0.45), 0.3, 0.18), k=0.08)       # beak
    f.add(Cone(L(0, -1.95, -0.45), L(0, -1.85, -0.9), 0.18, rf(0.1)), k=0.05)   # hooked tip
    # ---------------------------------------------------------------- legs and talons
    for sx in (-1, 1):
        ank = np.array([sx * 0.95, -0.55, CR + 1.1])
        knee = bc + np.array([sx * 1.0, -0.4, -1.4])
        toes = [(ank + np.array([sx * 0.25, -1.3, -0.1]), 0.45), (ank + np.array([-sx * 0.35, -1.25, -0.05]), 0.45),
                (ank + np.array([sx * 1.05, -0.4, -0.45]), 0.35), (ank + np.array([-sx * 0.1, 1.05, -0.6]), 0.3)]
        _foot(f, sx, knee, ank, toes, rf)
    # ---------------------------------------------------------------- wings, mantling down to the ground
    for sx in (-1, 1):
        _wing(f, sx, bc + np.array([sx * 1.7, 0.4, 1.7]), H, rf)
    # ---------------------------------------------------------------- short tail pressed over the back of the stump
    t0 = bc + np.array([0, 2.0, -1.7])
    f.add(Ellipsoid(t0 + np.array([0, -0.4, 0.2]), (1.2, 1.0, 0.9)), k=0.5)
    for j in range(7):
        a = math.radians(-36 + 12 * j)
        d = _n(np.array([math.sin(a) * 0.7, 0.9, -0.8]))
        L = 2.0 - 0.3 * abs(j - 3) / 3
        f.add(Ellipsoid(t0 + d * L * 0.55, (0.42, L * 0.55, config.fdm_pick(0.2, 0.32)),
                        rot_matrix(-math.degrees(math.atan2(-d[2], math.hypot(d[0], d[1]))), 0,
                                   -math.degrees(math.atan2(d[0], d[1])))), k=0.08)
    # ---------------------------------------------------------------- feather textures
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.2
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    # overlapping feather-tip scallops, finer than before and only on the body, the arm coverts and the
    # back; the flight feathers keep their smooth vanes with a faint lengthwise grain
    v = Zb * 4.2 + Yb * 0.8
    row = np.floor(v)
    u = Xb * 4.2 + 0.5 * (row % 2)
    sd = np.clip(np.sqrt((u - np.floor(u) - 0.5) ** 2 + (v - row - 0.3) ** 2), 0, 0.6)
    owl = (Zb > CR + 0.9) & (np.hypot(Xb - hc[0], Yb - hc[1]) + 0.0 * Zb < 9.0)
    body = (np.abs(Xb) < 2.6) | (Zb > CR + 4.3)                              # body, head, and the arm with its coverts
    breast = owl & (Yb < bc[1] - 0.6) & (np.abs(Xb) < 2.0) & (Zb < hc[2] - 1.3)
    head = (Xb - hc[0]) ** 2 + (Yb - hc[1]) ** 2 + (Zb - hc[2]) ** 2 < 2.4 ** 2
    # breast: soft, broken bars over a fine scallop, not continuous rings round the body
    brk = np.clip(0.5 + sn(Xb * 2.5, Yb * 2.5, Zb * 2.5), 0, 1)
    bars = 0.022 * np.abs(np.sin(Zb * 9.0 + 2.2 * sn(Xb * 1.5, Yb, Zb) + 0.8 * Xb)) * brk + 0.05 * sd ** 2
    vane = 0.012 * np.sin((Xb + Yb) * 14.0 + 3.0 * sn(Xb, Yb, Zb))
    tex = np.where(breast, bars, np.where(head, 0.03 * sn(Xb * 3, Yb * 3, Zb * 3),
                   np.where(body, 0.08 * sd ** 2 + 0.02 * sn(Xb, Yb, Zb), vane)))
    f.d[band] = (f.d[band] + np.where(owl, tex, 0.0)).astype(np.float32)
    HEAD_TOP = float((hc[2] + 2.2 - H) * SCALE)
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
    # ---------------------------------------------------------------- ground: fallen leaves and pebbles
    gops = []
    for _ in range(14):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(5.0, lim - 1.4)
        c = np.array([r * math.cos(a), r * math.sin(a), H + 0.28])
        yaw = rng.uniform(0, 180)
        ln = rng.uniform(0.75, 1.05)
        th = config.fdm_pick(0.16, 0.3)
        gops.append(("add", Ellipsoid(c, (ln, ln * 0.55, th + 0.1), rot_matrix(rng.uniform(-8, 8), rng.uniform(-8, 8), yaw)), 0.05))
        gops.append(("sub", Ellipsoid(c + np.array([0, 0, th + 0.1]), (ln * 0.85, 0.05, 0.06), rot_matrix(0, 0, yaw)), 0.02))  # midrib
    for (x, y, r) in ((8.6, 3.0, 0.6), (-4.0, -9.4, 0.5), (-9.0, 4.6, 0.55), (5.6, -8.8, 0.45)):
        gops.append(("add", Ellipsoid((x, y, H + 0.2), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = Field((-lim, -lim, H - 0.5), (lim, lim, H + 1.4), h)
    gf.apply_ops(gops)
    gZ = gf.grid()[2]
    gf.d = np.maximum(gf.d, (H - 0.45) - np.broadcast_to(gZ, gf.d.shape)).astype(np.float32)
    gf.d[gf.d == 0] = 1e-4
    ground = gf.to_manifold().translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    base, _ = textured_base(50.0, "earth", seed=seed)
    return base + m + ground


def measure_height(m):
    """Top of the ear tufts above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_owl.py",
#  "items": [
#   {"id": "detail:giant_owl", "name": "Giant Owl", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/giant_owl.jpg", "hp": 19, "armor_class": 12, "challenge": 0.25, "stat_block": "Giant Owl (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest"],
#     "features": ["bracket fungus", "ear tufts", "facial disc", "feathered wings", "giant owl", "leaves", "prey", "talons", "tree stump"],
#     "pose": ["mantling over its prey on a stump, wings spread down to the ground, head turned"],
#     "race": ["giant owl"],
#     "role": ["beast"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
