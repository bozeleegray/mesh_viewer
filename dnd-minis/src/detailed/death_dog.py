"""Death Dog, Medium, 25 mm base: a gaunt, mangy two-headed hound braced on all four legs over a scatter
of gnawed bones, hackles up, one head raised and barking, the other low and growling.

Body (on the Wolf's realism kit, `wolf.py`): canine legs without joint balls (upper arm, point of the
elbow, forearm with its muscle belly, flat carpus and carpal pad, sloping pastern; thigh mass, gaskin,
Achilles tendon to the point of the hock, metatarsus) on compact oval paws with arched toes, claws and
dewclaws, all four planted in a wide, braced stance. The trunk is starved: a deep keel chest over a
hard tuck-up, a thin loin, the ribs standing out in ridges down both flanks, the hip bones (tuber
coxae) and a row of spine knobs showing through the skin. Short, bristly lock fur, a raised ridge of
hackles from the collar down the spine, mange patches of bare skin on the right flank, left shoulder
and left haunch, three healed claw scars on the left flank, and a thin, bare rat tail hanging low with
a slight hook, tapering to a fine tip, ringed with fine scaly annuli (resin) and furred only at the
root. Lean hamstring and quadriceps masses on the haunches and a shoulder blade over each foreleg tie
the legs into the starved trunk.

Heads: one broad neck rising from the shoulders, ringed by a riveted iron collar with five studs, and
forking just ahead of it into two necks. Each carries the wolf's wedge head (flat forehead, defined
stop, long muzzle with nose leather, comma nostrils and philtrum, snarl wrinkles, upper lip curled off
the canines, almond eyes) at 0.86 scale: the left head raised high and turned out to the left, jaws
wide open in a bark; the right head carried low and turned out to the right, jaws half open in a
growl. Short cupped ears laid back; the right head's right ear torn to a ragged notch.

Base (earth): a gnawed femur and a split shin bone under the dog, a broken rib, pebbles and dry grass
tufts.

Engraved HP 39 (SRD 5.1 Death Dog).

Conventions: millimetres, Z up, the dog faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur, first_hit
from detailed.canine import _n, fur_pass, surface_details, surface_groove
from detailed.parts import bezier_tube_ops
from detailed.wolf import ear_ops, foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Death Dog", "diam": 25.0, "size": "M", "height": 19.0, "color": (150, 128, 108)}
TAGS = {"category": "monster", "race": "death dog", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": ["iron collar", "bones", "pebbles"], "armor": "none",
        "features": ["two heads", "snarl", "mange", "visible ribs", "scars", "torn ear", "hackles", "claws", "tail"],
        "pose": "braced, both heads snarling"}
HEAD_TOP = None
HS = 0.86  # head scale


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15
    S = {"g": g}
    # left head high, turned out, barking; right head low, turned out, growling
    S["heads"] = [
        {"c": np.array([2.7, -5.8, g + 16.1]), "R": rot_matrix(-16.0, 0.0, 36.0), "jaw": 34.0},
        {"c": np.array([-2.6, -6.3, g + 13.0]), "R": rot_matrix(10.0, 0.0, -34.0), "jaw": 20.0},
    ]
    # braced: fore legs splayed slightly, hind legs set back
    S["rf"] = [(-1.6, -4.0, g + 11.0), (-1.75, -2.7, g + 7.9), (-2.05, -3.6, g + 2.3), (-2.1, -4.15, g + 0.85)]
    S["lf"] = [(1.6, -4.0, g + 11.0), (1.75, -2.7, g + 7.9), (2.05, -3.4, g + 2.3), (2.1, -3.95, g + 0.85)]
    S["lh"] = [(1.5, 5.9, g + 11.5), (1.75, 4.2, g + 7.4), (1.8, 7.4, g + 3.7), (1.8, 7.0, g + 0.85)]
    S["rh"] = [(-1.5, 5.9, g + 11.5), (-1.75, 4.0, g + 7.4), (-1.8, 7.6, g + 3.7), (-1.8, 7.2, g + 0.85)]
    return S


def _bone(ops, a, b, r=0.3):
    """Long bone lying on the ground: a shaft with two knobbed ends."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = _n(b - a)
    sd = _n(np.cross(d, (0, 0, 1.0)))
    rf = config.r_feature
    ops.append(("add", Cone(a, b, rf(r), rf(r * 0.85)), 0.05))
    for p in (a, b):
        for sg in (-1, 1):
            ops.append(("add", Sphere(p + sd * sg * r * 0.7, rf(r * 1.15)), 0.06))


# ------------------------------------------------------------------ build
def build(seed=3907):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    S = skeleton(H)
    g = S["g"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- starved trunk: keel chest, hard tuck-up, thin loin, sloping croup
    ops += [("add", Ellipsoid((0, -1.5, g + 11.4), (2.0, 3.7, 3.05), rot_matrix(-6, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -3.2, g + 9.9), (1.4, 2.0, 1.95)), 0.9),
            ("add", Ellipsoid((0, -4.2, g + 11.0), (1.35, 1.2, 1.5)), 0.7),
            ("add", Ellipsoid((0, -2.3, g + 13.9), (1.35, 2.2, 0.95)), 0.8),
            ("add", Ellipsoid((0, 1.6, g + 11.8), (1.7, 1.8, 1.85), rot_matrix(20, 0, 0)), 0.8),
            ("add", Ellipsoid((0, 3.4, g + 13.05), (1.3, 2.5, 1.25)), 0.8),  # thin loin
            ("add", Ellipsoid((0, 5.9, g + 12.7), (1.75, 2.2, 1.9), rot_matrix(-14, 0, 0)), 0.8)]
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.35, -2.7, g + 12.2), (0.85, 1.9, 2.6), rot_matrix(-25, 0, 0)), 0.7))
        ops.append(("add", Ellipsoid((sx * 1.35, 5.5, g + 10.5), (0.95, 2.2, 2.4), rot_matrix(24, 0, 0)), 0.8))
        ops.append(("add", Sphere((sx * 1.35, 4.6, g + 13.4), 0.45), 0.5))  # hip bone (tuber coxae)
        ops.append(("add", Sphere((sx * 0.75, 7.4, g + 13.15), 0.45), 0.3))  # pin bone
    for y in np.arange(-0.6, 5.2, 0.85):  # spine knobs along the topline
        zt = np.interp(y, (-0.6, 2.0, 3.4, 5.2), (g + 14.35, g + 14.15, g + 14.3, g + 14.55))
        ops.append(("add", Sphere((0, y, zt), 0.42), 0.25))
    # ---- neck: one broad root, forking into two necks
    root0, fork = np.array([0, -3.2, g + 12.8]), np.array([0, -4.6, g + 14.0])
    ops.append(("add", Cone(root0, fork, 1.95, 1.75), 0.8))
    ops.append(("add", Ellipsoid((0, -4.3, g + 11.6), (1.45, 1.2, 1.45)), 0.7))  # chest bib
    heads = S["heads"]
    napes = []
    for hd in heads:
        nape = hd["c"] + HS * (hd["R"] @ np.array([0, 1.3, -0.35]))
        napes.append(nape)
        mid = lerp(fork, nape, 0.5) + np.array([0, 0.25, 0.35])
        ops += bezier_tube_ops(fork, mid, nape, 1.45, 1.2, n=7, k=0.5)
    # ---- legs and paws (all four planted)
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    # hindquarters: lean hamstring mass behind each thigh and the quadriceps in front, so the hind leg
    # grows out of the haunch instead of standing under it like a post
    for key in ("lh", "rh"):
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, hp[0])
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.42) + np.array([sx * 0.15, 0.75, -0.1]), (0.85, 0.8, 1.9),
                                     rot_matrix(-30, 0, 0)), 0.55))
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.55) + np.array([sx * 0.1, -0.55, 0.1]), (0.75, 0.6, 1.4),
                                     rot_matrix(22, 0, 0)), 0.5))
    # forequarters: shoulder blade and triceps tying each foreleg into the chest wall
    for key in ("rf", "lf"):
        sh, el = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, sh[0])
        ops.append(("add", Ellipsoid(lerp(sh, el, 0.3) + np.array([sx * 0.25, 0.35, 0.0]), (0.7, 1.05, 1.6),
                                     rot_matrix(-12, 0, 0)), 0.55))
    for key, front, side in (("rf", True, -1), ("lf", True, 1), ("lh", False, 1), ("rh", False, -1)):
        foot = np.array(S[key][-1], float)
        c = np.array([foot[0], foot[1] - 0.2, g - 0.1])
        toe = _n((0.12 * np.sign(foot[0]), -1.0, 0.0))
        b, d = paw_ops(c, toe, (0, 0, 1), s=1.0, front=front, side=side, pads=False)
        ops += b
        det += d
    # ---- rat tail: thin, hanging low, hooking out at the tip
    tail = [(0, 8.0, g + 13.0), (0.2, 9.4, g + 11.0), (0.5, 10.0, g + 7.6), (1.5, 9.6, g + 4.6)]
    rh = config.r_haft
    ops += bezier_tube_ops(tail[0], (0.1, 9.0, g + 12.4), tail[1], 0.72, 0.52, n=6, k=0.25)
    ops += bezier_tube_ops(tail[1], (0.35, 10.0, g + 9.4), tail[2], 0.52, rh(0.4), n=6, k=0.15)
    ops += bezier_tube_ops(tail[2], (0.7, 10.3, g + 5.6), tail[3], rh(0.4), rh(0.3), n=6, k=0.1)
    # ---- heads
    infos = []
    for hd in heads:
        hb, hdet, info = head_ops(hd["c"], hd["R"], s=HS, jaw_open=hd["jaw"])
        ops += hb
        det += hdet
        infos.append(info)
    f = field_from_ops(ops, h, pad=1.4)
    # ---- fur: short and bristly, hackles raised along the neck and spine
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.0) for k in Jn]
    regions = []
    for hd, info in zip(heads, infos):
        hc, hR = hd["c"], hd["R"]
        regions += [
            LockFur([(info["muzzle0"], info["muzzle1"], 1.0)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025, seed),
            LockFur([(hc, info["skull"], 1.5), (info["brow"], info["muzzle0"], 0.9)], hR @ np.array([0, 1.0, 0.2]),
                    0.22, 0.4, 0.05, seed + 1),
        ]
    neck_caps = [(fork, n_, 1.6) for n_ in napes] + [(root0, fork, 2.2)]
    regions += [
        LockFur(neck_caps, (0, 0.8, -0.6), 0.32, 0.7, 0.12, seed + 2),  # neck: short, back and down
        LockFur([((0, -3.0, g + 14.6), (0, 6.0, g + 14.4), 0.75)], (0, 0.3, 0.95), 0.26, 0.9, config.fdm_pick(0.2, 0.1), seed + 3),  # hackles: up
        LockFur(LF, (0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),  # lower legs: close
        LockFur([(np.asarray(tail[0]), lerp(np.asarray(tail[0]), np.asarray(tail[1]), 0.45), 0.9)], (0.05, 0.35, -0.94),
                0.16, 0.3, 0.02, seed + 5),  # tail root: a last scrap of fur
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.3, 0.6, 0.075, seed + 6)
    quiet = []
    for info in infos:
        quiet += [(info["muzzle1"], info["nose"], 0.65), (info["jaw0"], info["jaw1"], 0.65)]
    mange = [((-1.9, 0.2, g + 11.6), (-1.9, 1.0, g + 10.9), 0.55),  # right flank
             ((1.7, -2.2, g + 12.9), (1.8, -1.6, g + 12.2), 0.4),  # left shoulder
             ((1.85, 5.9, g + 11.6), (1.85, 6.4, g + 11.0), 0.45)]  # left haunch
    tail_bare = [(lerp(np.asarray(tail[0]), np.asarray(tail[1]), 0.55), np.asarray(tail[1]), 0.8),
                 (np.asarray(tail[1]), np.asarray(tail[2]), 0.8), (np.asarray(tail[2]), np.asarray(tail[3]), 0.7)]
    fur_pass(f, regions, body_fur, quiet=quiet + mange + tail_bare, band=0.8)
    # ---- ribs: grooves between them down both flanks (after the fur, so they read through it)
    gr = config.fdm_pick(0.17, 0.3)
    for sx in (-1, 1):
        for k in range(6):
            y = -2.9 + 0.78 * k
            o = np.array([0, y + 0.3, g + 11.6])
            surface_groove(f, o, (sx * 0.55, -0.12, 0.85), (sx * 0.9, 0.22 + 0.04 * k, -0.45), gr, config.fdm_pick(0.12, 0.22), n=10,
                           depth=config.fdm_pick(0.02, -0.12))
    # mange: raw skin with small pocks
    for (a, b, r) in mange:
        for _ in range(4):
            c = lerp(a, b, rng.uniform(0, 1)) + rng.normal(0, r * 0.4, 3)
            d = _n(c - np.array([0, c[1], g + 11.8]))
            p = first_hit(f, c - d * 1.5, d, t_max=3.0)
            if p is not None:
                f.sub(Sphere(p + d * 0.08, config.fdm_pick(0.16, 0.26)), k=0.05)
    # bare rat tail: fine annular rings of scaly skin (resin only)
    if not config.FDM:
        tpts = []
        for (a, m_, b) in ((tail[1], (0.35, 10.0, g + 9.4), tail[2]), (tail[2], (0.7, 10.3, g + 5.6), tail[3])):
            a, m_, b = (np.asarray(v, float) for v in (a, m_, b))
            tpts += [(1 - t) ** 2 * a + 2 * (1 - t) * t * m_ + t ** 2 * b for t in np.linspace(0, 1, 12)[:-1]]
        for p0, p1 in zip(tpts[:-1], tpts[1:]):
            ax_ = _n(p1 - p0)
            u_ = _n(np.cross(ax_, (1.0, 0, 0)))
            v_ = np.cross(ax_, u_)
            ring = []
            for q in np.linspace(0, 2 * math.pi, 13):
                dv = math.cos(q) * u_ + math.sin(q) * v_
                hit = first_hit(f, p0, dv, t_max=1.5)
                if hit is not None:
                    ring.append(hit)
            for a, b in zip(ring[:-1], ring[1:]):
                f.sub(Cone(a, b, 0.05), k=0.02)
    # three healed claw scars on the left flank
    for k in range(3):
        o = np.array([0, 0.6 + 0.55 * k, g + 11.8 + 0.2 * k])
        surface_groove(f, o, (1.0, -0.6, 0.75), (1.0, 0.55, -0.2), config.fdm_pick(0.12, 0.22), 0.06, n=9)
    for op, p, k in det:
        f.apply(p, op, k)
    for info in infos:
        surface_details(f, info)
    # ---- iron collar round the neck root, with studs
    ax = _n(fork - root0)
    cc = lerp(root0, fork, 0.45)
    u = _n(np.cross(ax, (1.0, 0, 0)))
    v = np.cross(ax, u)
    ring = []
    for q in np.linspace(0, 2 * math.pi, 29):
        dvec = math.cos(q) * u + math.sin(q) * v
        p = first_hit(f, cc, dvec, t_max=4.5)
        ring.append((p if p is not None else cc + dvec * 2.0) - dvec * 0.08)
    rb = config.fdm_pick(0.34, 0.55)
    cops = []
    for a, b in zip(ring[:-1], ring[1:]):
        cops.append(("add", Cone(a, b, rb), 0.1))
    for p0, p1 in zip(ring[:-1], ring[1:]):  # second, offset band for a flat strap
        cops.append(("add", Cone(p0 + ax * 0.45, p1 + ax * 0.45, rb), 0.15))
    for j in (2, 8, 14, 20, 26):
        p = ring[j] + ax * 0.22
        out = _n(p - (cc + ax * (np.dot(p - cc, ax))))
        cops.append(("add", Cone(p, p + out * 0.65, config.r_feature(0.32), config.r_feature(0.12)), 0.06))
    for op, p, k in cops:
        f.apply(p, op, k)
    # ---- ears last; the right head's right ear torn to a notch
    for i, hd in enumerate(heads):
        for op, p, k in ear_ops(hd["c"], hd["R"], s=HS):
            f.apply(p, op, k)
        if i == 1:
            P = lambda q: hd["c"] + HS * (hd["R"] @ np.asarray(q, float))  # noqa: E731
            f.sub(Sphere(P((-1.62, 1.15, 2.05)), 0.42 * HS), k=0.05)
            f.sub(Sphere(P((-1.35, 1.45, 2.55)), 0.22 * HS), k=0.04)
    # keep everything above the ground plane and inside the base
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tops = [f.surface_point(hd["c"], (0, 0, 1)) for hd in heads]
    tops = [t[2] - H for t in tops if t is not None]
    HEAD_TOP = float(max(tops)) if tops else None
    m_body = f.to_manifold()
    # ---- ground: gnawed bones, pebbles and dry grass
    gops = []
    _bone(gops, (-3.6, -8.6, H + 0.3), (1.2, -10.2, H + 0.3), 0.34)  # femur between the fore paws
    _bone(gops, (4.2, -7.0, H + 0.25), (6.8, -4.6, H + 0.25), 0.26)  # split shin bone
    gops.append(("sub", Cone((6.3, -5.0, H + 0.6), (7.3, -4.1, H + 0.6), 0.22), 0.04))  # split end
    rib = [np.array([-7.8 + 2.2 * math.sin(t), -3.0 + 2.6 * math.cos(t) - 2.6, H + 0.25]) for t in np.linspace(0.2, 1.9, 7)]
    for a, b in zip(rib[:-1], rib[1:]):
        gops.append(("add", Cone(a, b, config.r_feature(0.24)), 0.05))
    for c, r in (((-6.4, 6.8), 0.55), ((8.1, 1.6), 0.45), ((-9.2, -2.0), 0.4), ((5.0, 8.6), 0.5), ((-0.6, -11.2), 0.42)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    for cx, cy in ((-8.0, 3.6), (7.6, -1.8), (3.2, 9.4)):
        for _ in range(8):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(25, 55)
            ln = rng.uniform(1.0, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            mid = p0 + np.array([0, 0, ln * 0.5]) + d * ln * 0.2
            gops += bezier_tube_ops(p0, mid, p0 + d * ln, config.r_feature(0.3), config.r_feature(0.2), n=4, k=0.05)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Crown of the higher head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_dog.py",
#  "items": [
#   {"id": "detail:death_dog", "name": "Death Dog", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/death_dog.jpg", "hp": 39, "armor_class": 12, "challenge": 1.0, "stat_block": "Death Dog (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["abyss", "desert", "grassland", "nine-hells", "shadowfell"],
#     "features": ["claws", "hackles", "mange", "scars", "snarl", "tail", "torn ear", "two heads", "visible ribs"],
#     "gear": ["bones", "iron collar", "pebbles"],
#     "pose": ["braced, both heads snarling"],
#     "race": ["death dog"],
#     "role": ["monster"]}}
#  ]}
# ///
