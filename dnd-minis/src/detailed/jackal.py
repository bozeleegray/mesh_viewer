"""Jackal, Small, 25 mm base: a lean golden jackal trotting across dry ground, head up and turned to
its right, ears pricked, jaws parted mid-yip, the left fore paw lifted.

Built on the Hyena's wolf-kit body (`wolf.py`) but slight and level-backed: a narrow chest, a straight
back with hips as high as the shoulders, long thin legs on small oval paws (`wolf.paw_ops`), a lean
neck and a fox-like head (`wolf.head_ops`) with a long, pointed muzzle, large upright pointed ears with
an inner ridge and a bushy, black-tipped tail carried low. Short close lock fur (`bugbear.LockFur`,
`canine.fur_pass`) with a ruff at the neck and a saddle of coarser guard hair along the back.

Base (earth): a gnawed bone, a bleached ribcage arc, a split shin, pebbles and dry grass tufts.

Realism pass: the hyena features the first version kept are gone. The erect mane of spikes along
the neck and back is replaced by a slightly longer, coarser saddle of close-lying guard hair; the
sagittal crest and the heavy, humped hyena neck give way to a slim neck and a rounded fox-like skull;
the muzzle is shortened from the stretched, crocodile-long snout to a fine, pointed jackal muzzle;
the shoulder blades sit flush with the level back instead of standing in a hump; the ears are large and pointed but with rounded backs and rims instead of flat slabs with square
edges, set a little closer and angled out; the chest and shoulders are lighter.

Detail pass (#693): broader-based, softly pointed ears with tufts of fur in the cup (resin); a nose pad
with nostrils, whisker pads with whisker pits (resin) and a tongue in the parted jaws; the lifted fore paw
shows its digital and metacarpal pads; the tail ends in a pointed black brush of locks; the dry grass
tufts are flat blades arching over instead of round tubes. FDM: thicker blades and brush locks.

Engraved HP 3 (SRD 5.1 Jackal).

Conventions: millimetres, Z up, the jackal faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import FlatCone, _n, fur_pass, surface_details
from detailed.death_dog import _bone
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Jackal", "diam": 25.0, "size": "S", "height": 14.0, "color": (196, 158, 96)}
TAGS = {"category": "monster", "race": "jackal", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": ["bones", "pebbles"], "armor": "none",
        "features": ["pointed ears", "bushy tail", "dark saddle", "lean build", "open jaws", "claws"],
        "pose": "trotting, head up, yipping, one paw lifted"}
HEAD_TOP = None


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15
    S = {"g": g}
    S["head_c"] = np.array([-0.7, -7.0, g + 13.0])
    S["head_R"] = rot_matrix(-8.0, 0.0, -18.0)
    # long thin legs; hips as high as the shoulders; the left fore paw lifted
    S["rf"] = [(-1.35, -3.6, g + 10.6), (-1.45, -2.9, g + 7.2), (-1.5, -4.0, g + 2.7), (-1.55, -4.3, g + 1.2)]
    S["lf"] = [(1.35, -3.6, g + 10.6), (1.5, -3.0, g + 7.4), (1.6, -5.6, g + 6.0), (1.65, -6.4, g + 5.0)]
    S["lh"] = [(1.2, 4.3, g + 10.0), (1.4, 3.3, g + 6.6), (1.4, 5.6, g + 3.4), (1.4, 5.2, g + 0.85)]
    S["rh"] = [(-1.2, 4.3, g + 10.0), (-1.4, 3.1, g + 6.5), (-1.4, 5.4, g + 3.2), (-1.4, 5.0, g + 0.85)]
    return S


def ear_ops(c, R, s=1.0):
    """Large, upright, pointed jackal ears pricked forward and angled a little out: a tapering blade
    with a rounded back and rim (large edge radius), cupped forward with a rim left round the cup and
    an inner ridge."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 0.82, 0.45, 0.95))
        tip = P((sx * 1.45, 0.3, 3.1))
        opening = R @ _n((sx * 0.3, -1.0, 0.15))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.7, 1.1)
        ops.append(("add", FlatCone(b0, tip, 0.85 * s, 0.16 * s, t, side=side, rr=0.48 * t), 0.3 * s))  # broad based, softly pointed
        ops.append(("add", Ellipsoid(b0 + R @ np.array([0, 0.15, -0.2]) * s, np.array([0.7, 0.6, 0.5]) * s, R), 0.25 * s))
        cut = opening * (t * 0.5 + 0.1 * s)
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.55 * s, 0.1 * s,
                                    0.6 * s, side=side), 0.15 * s))
        ax = _n(tip - b0)
        q0 = b0 + ax * 0.2 * s + opening * 0.12 * s
        ops += bezier_tube_ops(q0, q0 + ax * 0.5 * s + opening * 0.02 * s, q0 + ax * 0.95 * s,
                               config.r_feature(0.17), config.r_feature(0.14), n=5, k=0.05)  # inner ridge
        if not config.FDM:  # tufts of pale fur inside the cup, from its base
            sd_ = _n(side)
            for o_ in (-0.2, 0.2):
                f0 = b0 + ax * 0.15 * s + opening * 0.15 * s + sd_ * o_ * s
                ops.append(("add", Cone(f0, f0 + ax * 0.5 * s + sd_ * o_ * 0.6 * s + opening * 0.1 * s, config.r_feature(0.15), config.r_feature(0.1)), 0.04))
    return ops


# ------------------------------------------------------------------ build
def build(seed=4421):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    S = skeleton(H)
    g = S["g"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- trunk: narrow chest, level back, tucked-up waist
    ops += [("add", Ellipsoid((0, -2.2, g + 10.4), (1.7, 3.0, 2.35), rot_matrix(-8, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -3.3, g + 9.0), (1.3, 1.6, 1.6)), 0.8),  # brisket
            ("add", Ellipsoid((0, -4.1, g + 10.2), (1.25, 1.0, 1.35)), 0.7),  # point of the chest
            ("add", Ellipsoid((0, 0.6, g + 10.6), (1.55, 2.1, 1.75), rot_matrix(6, 0, 0)), 0.9),  # rear ribs
            ("add", Ellipsoid((0, 2.5, g + 10.4), (1.25, 1.6, 1.3)), 0.9),  # tucked waist
            ("add", Ellipsoid((0, 4.2, g + 10.3), (1.5, 1.7, 1.6)), 0.8)]  # croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.25, -2.8, g + 10.9), (0.65, 1.5, 1.9), rot_matrix(-20, 0, 0)), 0.7))  # shoulder blade, flush with the back line
        ops.append(("add", Ellipsoid((sx * 1.15, 4.2, g + 8.8), (0.75, 1.6, 1.9), rot_matrix(20, 0, 0)), 0.8))  # thigh
    # ---- neck (realism pass): slim, rising from the withers to the nape
    hc, hR = S["head_c"], S["head_R"]
    nape = hc + hR @ np.array([0, 1.4, 0.0])
    root = np.array([0, -3.4, g + 11.8])
    ops += bezier_tube_ops(root, lerp(root, nape, 0.5) + np.array([0, 0, 0.3]), nape, 1.4, 1.0, n=7, k=0.6)
    ops.append(("add", Ellipsoid(lerp(root, nape, 0.45) + np.array([0, 0, -0.8]), (0.95, 1.05, 1.0)), 0.7))  # throat
        # ---- legs
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    for key in ("lh", "rh"):  # hamstring mass behind each short thigh
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, hp[0])
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.4) + np.array([sx * 0.1, 0.7, -0.1]), (0.65, 0.7, 1.6),
                                     rot_matrix(-30, 0, 0)), 0.55))
    for key in ("rf", "lf"):  # triceps
        sh, el = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, sh[0])
        ops.append(("add", Ellipsoid(lerp(sh, el, 0.35) + np.array([sx * 0.2, 0.4, 0.0]), (0.5, 0.8, 1.35),
                                     rot_matrix(-12, 0, 0)), 0.55))
    for key, front, side in (("rf", True, -1), ("lf", True, 1), ("lh", False, 1), ("rh", False, -1)):
        foot = np.array(S[key][-1], float)
        if key == "lf":  # lifted, dangling
            c = np.array([foot[0], foot[1] - 0.2, foot[2] - 0.5])
        else:
            c = np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, _n((0.1 * np.sign(foot[0]), -1.0, 0.0)), (0, 0, 1), s=0.88, front=front, side=side,
                       pads=(key == "lf"))  # the lifted paw shows its pads
        ops += b
        det += d
    # ---- bushy tail carried low, black-tipped
    tail = [(0, 5.7, g + 10.1), (0.3, 7.6, g + 8.3), (0.8, 9.3, g + 5.4), (1.4, 10.0, g + 3.0)]
    ops += bezier_tube_ops(tail[0], (0.1, 6.8, g + 9.8), tail[1], 0.7, 0.9, n=6, k=0.25)
    ops += bezier_tube_ops(tail[1], (0.6, 8.6, g + 7.0), tail[2], 0.9, 1.0, n=6, k=0.25)
    ops += bezier_tube_ops(tail[2], (1.1, 9.8, g + 4.0), tail[3], 1.0, config.r_haft(0.55), n=6, k=0.35)
    ops.append(("add", Ellipsoid(lerp(tail[2], tail[3], 0.4), (0.95, 1.1, 1.6)), 0.4))
    # ---- head (realism pass): a rounded, narrow fox-like skull and a fine pointed muzzle of natural
    # length (the stretch was 0.28, which drew the snout out like a crocodile's); jaws parted for
    # the yip without the wolf head's snarl wrinkles
    hb, hd, info = head_ops(hc, hR, s=0.9, w=0.76, mh=0.74, jaw_open=15.0, stretch=-0.06)
    info["grooves"] = []  # yipping, not snarling: no snarl wrinkles across the nose
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=1.4)
    # ---- fur: short and close, a bristly mane up the neck crest and down the back
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.0) for k in Jn]
    saddle = [(np.array([0, -2.8, g + 12.6]), np.array([0, 3.4, g + 11.6]), 1.5)]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.1)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025, seed),
        LockFur([(hc, info["skull"], 1.7), (info["brow"], info["muzzle0"], 1.0)], hR @ np.array([0, 1.0, 0.2]),
                0.22, 0.4, 0.05, seed + 1),
        LockFur([(root, nape, 2.0)], (0, 0.8, -0.6), 0.3, 0.7, 0.1, seed + 2),  # neck
        LockFur(saddle, (0, 0.9, -0.42), 0.34, 0.85, 0.11, seed + 3),  # saddle: coarser guard hair lying back
        LockFur(LF, (0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),  # lower legs: close
        LockFur([(np.asarray(tail[2]), np.asarray(tail[3]), 1.2)], (0.05, 0.1, -1.0), 0.3, 1.2, 0.18, seed + 5),  # tuft
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.3, 0.6, 0.07, seed + 6)
    quiet = [(info["muzzle1"], info["nose"], 0.65), (info["jaw0"], info["jaw1"], 0.65)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- muzzle (detail pass): a moist nose pad with nostrils, whisker pads, a lip line, a tongue in the
    # parted jaws
    sdh, uph, fwh = hR @ np.array([1.0, 0, 0]), hR @ np.array([0, 0, 1.0]), hR @ np.array([0, -1.0, 0])
    nz = info["nose"]
    f.add(Ellipsoid(nz - fwh * 0.1 + uph * 0.05, np.array([0.42, 0.3, 0.3]), hR), k=0.08)
    if not config.FDM:
        for sx in (-1, 1):
            f.sub(Sphere(nz + fwh * 0.12 + sdh * sx * 0.16 - uph * 0.02, 0.1), k=0.02)  # nostrils
    m1 = info["muzzle1"]
    for sx in (-1, 1):
        f.add(Ellipsoid(m1 - fwh * 0.6 + sdh * sx * 0.42 - uph * 0.1, np.array([0.34, 0.5, 0.3]), hR), k=0.12)  # whisker pads
        if not config.FDM:
            for j in range(3):
                f.sub(Sphere(m1 - fwh * (0.4 + 0.25 * j) + sdh * sx * 0.7 - uph * (0.05 + 0.08 * j), 0.08), k=0.01)  # whisker pits
    jm = lerp(info["jaw0"], info["jaw1"], 0.62)
    f.add(Ellipsoid(jm + uph * 0.32, np.array([0.38, 0.85, 0.16 if not config.FDM else 0.5]), hR), k=0.08)  # tongue

    # ---- ears last, so no fur lands on them
    for op, p, k in ear_ops(hc, hR):
        f.apply(p, op, k)
    # ---- the black brush of the tail tip: locks gathered to a point, a groove where the colour changes
    t2, t3 = np.asarray(tail[2], float), np.asarray(tail[3], float)
    td = _n(t3 - t2)
    for j in range(7):
        a = 2 * math.pi * j / 7
        o_ = _n(np.cross(td, (1.0, 0, 0))) * math.cos(a) + _n(np.cross(td, np.cross(td, (1.0, 0, 0)))) * math.sin(a)
        b_ = t3 - td * 0.6 + o_ * 0.45
        f.add(Cone(b_, t3 + td * 0.9 + o_ * 0.12, max(config.r_feature(0.32), config.fdm_pick(0, 0.58)), max(config.r_feature(0.2), config.fdm_pick(0, 0.56))), k=0.08)
    # keep everything above the ground plane and inside the base
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    top = f.surface_point(np.array([0, -2.6, g + 12.6]), (0, 0, 1))  # top of the withers (saddle ridge)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: the scavenged carcass, pebbles and dry grass
    gops = []
    rf_paw = np.array(S["rf"][-1], float)
    _bone(gops, (rf_paw[0] - 5.2, rf_paw[1] - 1.2, H + 0.3), (rf_paw[0] - 1.0, rf_paw[1] - 3.2, H + 0.3), 0.36)  # gnawed bone
    _bone(gops, (5.6, -6.6, H + 0.25), (7.8, -3.9, H + 0.25), 0.26)  # split shin bone
    gops.append(("sub", Cone((7.3, -4.5, H + 0.6), (8.2, -3.4, H + 0.6), 0.22), 0.04))
    # ribcage arc at the left rear: a spine segment with five curved ribs
    sp0, sp1 = np.array([5.2, 6.4, H + 0.45]), np.array([8.4, 1.6, H + 0.45])
    gops.append(("add", Cone(sp0, sp1, config.r_feature(0.38)), 0.05))
    for k in range(5):
        a = lerp(sp0, sp1, 0.12 + 0.19 * k)
        side = _n(np.cross(sp1 - sp0, (0, 0, 1)))  # toward the centre of the base
        rl = 2.0 - 0.18 * abs(k - 1.5)  # longest ribs mid-chest
        pts = [a + side * rl * (1 - math.cos(t)) * 0.9 + np.array([0, 0, rl * math.sin(t) * 0.85])
               for t in np.linspace(0.0, 2.0, 7)]  # arching up and over, curling back toward the ground
        for q0, q1 in zip(pts[:-1], pts[1:]):
            gops.append(("add", Cone(q0, q1, config.r_feature(0.22)), 0.04))
        gops.append(("add", Sphere(a + np.array([0, 0, 0.3]), config.r_feature(0.34)), 0.05))  # vertebra
    for c, r in (((-6.8, 6.6), 0.55), ((-8.4, -2.4), 0.45), ((2.6, 9.6), 0.5), ((0.4, -10.4), 0.42)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    for cx, cy in ((-8.2, 2.4), (6.6, -8.0), (-3.6, 9.4)):
        for _ in range(8):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(25, 55)
            ln = rng.uniform(1.0, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            bt = config.fdm_pick(0.31, 0.6)
            for k_ in range(6):  # a flat dry blade arching over
                t0 = k_ / 6
                q = p0 + d * ln * t0 + np.array([0, 0, 0.12 - 0.35 * ln * t0 * t0])
                w_ = 0.3 * (1 - 0.6 * t0) + bt * 0.5
                gops.append(("add", Ellipsoid(q, (w_, bt, 0.3), rot_matrix(0, 0, math.degrees(a) + 90) @ rot_matrix(lean * (1 - t0), 0, 0)), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Top of the withers above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jackal.py",
#  "items": [
#   {"id": "detail:jackal", "name": "Jackal", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/jackal.jpg", "hp": 3, "armor_class": 12, "challenge": 0.0, "stat_block": "Jackal (SRD 5.1)", "engraved": "HP 3",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "grassland", "ruins", "shadowfell"],
#     "features": ["bushy tail", "claws", "dark saddle", "lean build", "open jaws", "pointed ears"],
#     "gear": ["bones", "pebbles"],
#     "pose": ["trotting, head up, yipping, one paw lifted"],
#     "race": ["jackal"],
#     "role": ["animal"]}}
#  ]}
# ///
