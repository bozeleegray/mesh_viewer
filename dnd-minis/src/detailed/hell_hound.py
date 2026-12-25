"""Hell Hound, Medium, 25 mm base: a heavy, broad-chested fiendish hound braced four-square on
cooling lava, head dropped low, jaws gaping wide and breathing a gout of fire that pours down from the
mouth and splashes up off the ground in front of it in curling tongues of flame.

Built on the Wolf kit (`wolf.py`: legs, paws, head) but mastiff-heavy: a wide, deep chest and thick
neck, broad shoulders and heavy haunches, all four paws planted and splayed for the breath. The skull
is broad (w 1.05) with the snarl and the jaw dropped 34 degrees. Short close lock fur (`bugbear.LockFur`,
`canine.fur_pass`) without long tiers; in place of a ruff the hackles burn: a crest of flame tongues
rises along the neck and spine and sweeps back, and the tail ends in a flickering flame plume.
Small ears laid flat back (`wolf.ear_ops`, scaled) and short brow horns.

Base (rocky): ropy coils of cooled lava, clinker lumps and a charred bone.

Engraved HP 45 (SRD 5.1 Hell Hound).

Conventions: millimetres, Z up, the hound faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import LockFur, first_hit
from detailed.canine import _n, _tip, fur_pass, surface_details
from detailed.death_dog import _bone
from detailed.parts import bezier_tube_ops
from detailed.wolf import ear_ops, foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Hell Hound", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 72, 58)}
TAGS = {"category": "monster", "race": "hell hound", "creature_type": "fiend", "role": "fire-breathing hound",
        "weapons": ["fire breath"], "gear": ["bones", "lava rock"], "armor": "none",
        "features": ["fire breath", "flaming hackles", "flame tail", "brow horns", "open jaws", "claws",
                     "heavy build"],
        "pose": "braced four-square, head low, breathing fire"}
HEAD_TOP = None


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15
    gb = g - 1.2  # body carried low and heavy
    S = {"g": g, "gb": gb}
    S["head_c"] = np.array([0.0, -5.4, gb + 12.4])
    S["head_R"] = rot_matrix(20.0, 0.0, 0.0)
    # all four paws planted and splayed wide; front legs braced forward for the breath
    S["rf"] = [(-1.9, -3.9, gb + 10.4), (-2.05, -3.0, gb + 7.2), (-2.3, -4.0, g + 2.4), (-2.4, -4.5, g + 0.9)]
    S["lf"] = [(1.9, -3.9, gb + 10.4), (2.05, -3.0, gb + 7.2), (2.3, -4.0, g + 2.4), (2.4, -4.5, g + 0.9)]
    S["lh"] = [(1.8, 5.4, gb + 10.6), (2.05, 3.6, gb + 6.9), (2.1, 6.6, g + 3.4), (2.15, 6.2, g + 0.85)]
    S["rh"] = [(-1.8, 5.4, gb + 10.6), (-2.05, 3.8, gb + 6.8), (-2.1, 6.9, g + 3.3), (-2.15, 6.6, g + 0.85)]
    return S


def flame_tongue(ops, p0, d0, length, r0, rng, curl=(0, 1.0, 0.3), n=6):
    """One licking tongue of flame: rises from p0 along d0, bending toward `curl` and tapering to a fine
    tip, with a slight sideways flicker."""
    p0 = np.asarray(p0, float)
    d0 = _n(d0)
    cu = _n(curl)
    side = _n(np.cross(d0, cu)) if np.linalg.norm(np.cross(d0, cu)) > 1e-3 else np.array([1.0, 0, 0])
    wob = rng.uniform(-0.25, 0.25)
    p1 = p0 + d0 * length * 0.55 + side * wob * length
    p2 = p1 + _n(d0 * 0.45 + cu * 0.55) * length * 0.55 - side * wob * length * 0.6
    ops += bezier_tube_ops(p0, p1, p2, r0, config.r_feature(0.16), n=n, k=0.12)


# ------------------------------------------------------------------ build
def build(seed=6613):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    S = skeleton(H)
    g = S["g"]
    gb = S["gb"]
    oy = 2.0  # the hound stands 2 mm back of centre so the breath lands inside the base
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- trunk: wide deep chest, heavy shoulders, short loin, broad croup
    ops += [("add", Ellipsoid((0, -1.6, gb + 10.6), (2.6, 3.7, 3.0), rot_matrix(-6, 0, 0)), 0.0),  # ribcage, barrel
            ("add", Ellipsoid((0, -3.4, gb + 9.0), (2.0, 2.0, 2.0)), 0.9),  # deep brisket between the elbows
            ("add", Ellipsoid((0, -4.6, gb + 10.3), (1.85, 1.3, 1.7)), 0.8),  # point of the chest
            ("add", Ellipsoid((0, -2.4, gb + 13.0), (1.9, 2.3, 1.1)), 0.8),  # withers
            ("add", Ellipsoid((0, 1.8, gb + 10.9), (2.2, 2.0, 2.2), rot_matrix(14, 0, 0)), 0.9),  # rear ribs
            ("add", Ellipsoid((0, 3.4, gb + 11.6), (1.95, 2.2, 1.75)), 0.9),  # short loin
            ("add", Ellipsoid((0, 5.6, gb + 11.6), (2.25, 2.2, 2.1), rot_matrix(-10, 0, 0)), 0.9)]  # croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.8, -2.9, gb + 11.3), (1.05, 2.0, 2.6), rot_matrix(-22, 0, 0)), 0.7))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.95, -3.3, gb + 9.6), (0.9, 1.3, 1.6)), 0.6))  # heavy point of shoulder
        ops.append(("add", Ellipsoid((sx * 1.8, 5.1, gb + 9.6), (1.2, 2.3, 2.5), rot_matrix(22, 0, 0)), 0.8))  # thigh
    # ---- neck: thick and short, dropping to the lowered head
    hc, hR = S["head_c"], S["head_R"]
    nape = hc + hR @ np.array([0, 1.5, 0.2])
    root = np.array([0, -3.6, gb + 12.0])
    ops += bezier_tube_ops(root, lerp(root, nape, 0.5) + np.array([0, 0, 0.5]), nape, 2.2, 1.6, n=7, k=0.7)
    ops.append(("add", Ellipsoid(lerp(root, nape, 0.5) + np.array([0, -0.2, -1.3]), (1.6, 1.4, 1.5)), 0.8))  # throat, dewlap
    # ---- legs
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    for key in ("lh", "rh"):  # heavy hamstrings
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, hp[0])
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.4) + np.array([sx * 0.15, 0.8, -0.1]), (0.8, 0.85, 1.8),
                                     rot_matrix(-30, 0, 0)), 0.55))
    for key in ("rf", "lf"):  # bulging forearms
        el, wr = np.asarray(S[key][1], float), np.asarray(S[key][2], float)
        ops.append(("add", Ellipsoid(lerp(el, wr, 0.3) + np.array([0, -0.2, 0]), (0.85, 0.85, 1.5)), 0.4))
    for key, front, side in (("rf", True, -1), ("lf", True, 1), ("lh", False, 1), ("rh", False, -1)):
        foot = np.array(S[key][-1], float)
        c = np.array([foot[0], foot[1] - 0.25, g - 0.1])
        toe = _n((0.25 * np.sign(foot[0]), -1.0, 0.0))  # splayed out
        b, d = paw_ops(c, toe, (0, 0, 1), s=1.12, front=front, side=side)
        ops += b
        det += d
    # ---- tail: thick root, carried out and up, ending in fire (added after the fur pass)
    tail = [(0, 7.4, gb + 11.8), (0.2, 9.0, gb + 12.6), (0.5, 9.9, gb + 14.2)]
    ops += bezier_tube_ops(tail[0], (0.1, 8.4, gb + 12.0), tail[1], 1.0, 0.85, n=6, k=0.3)
    ops += bezier_tube_ops(tail[1], (0.35, 9.6, gb + 13.2), tail[2], 0.85, 0.6, n=6, k=0.3)
    # ---- head: broad skull, gaping jaws
    hb, hd, info = head_ops(hc, hR, s=1.0, w=1.05, mh=0.98, jaw_open=34.0, stretch=0.08)
    ops += hb
    det += hd
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops.append(("add", Ellipsoid(P((0, 0.4, 1.25)), (0.35, 1.4, 0.45), hR), 0.5))  # sagittal crest
    for sx in (-1, 1):  # massive jaw muscles
        ops.append(("add", Ellipsoid(P((sx * 1.35, 0.1, -0.5)), (0.7, 1.1, 1.0), hR), 0.5))
    f = field_from_ops(ops, h, pad=1.6)
    # ---- fur: short and close all over (the hackles burn instead of bristling)
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.1) for k in Jn]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.1)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025, seed),
        LockFur([(hc, info["skull"], 1.8), (info["brow"], info["muzzle0"], 1.0)], hR @ np.array([0, 1.0, 0.2]),
                0.22, 0.4, 0.05, seed + 1),
        LockFur([(root, nape, 2.4)], (0, 0.8, -0.6), 0.3, 0.7, 0.1, seed + 2),  # neck
        LockFur(LF, (0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),  # lower legs: close
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.32, 0.65, 0.08, seed + 6)
    quiet = [(info["muzzle1"], info["nose"], 0.65), (info["jaw0"], info["jaw1"], 0.75)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- ears laid flat back, and short brow horns curving back
    for op, p, k in ear_ops(hc, hR, s=0.85):
        f.apply(p, op, k)
    for sx in (-1, 1):
        h0 = P((sx * 0.75, -0.9, 0.95))
        h1 = P((sx * 1.05, 0.2, 1.75))
        h2 = P((sx * 1.2, 1.3, 1.85))
        for op, p, k in bezier_tube_ops(h0, h1, h2, config.r_feature(0.42), _tip(0.14), n=6, k=0.15):
            f.apply(p, op, k)
    # ---- burning hackles: flame tongues rising from the neck crest and spine, swept back
    fops = []
    crest = [nape, np.array([0, -2.4, gb + 13.0]), np.array([0, 1.8, gb + 12.0]),
             np.array([0, 5.6, gb + 12.5])]
    for i in range(len(crest) - 1):
        a, b = crest[i], crest[i + 1]
        nn = 5 if i < 2 else 4
        for t in np.linspace(0, 1, nn, endpoint=False):
            p = lerp(a, b, t + rng.uniform(-0.04, 0.04))
            top = first_hit(f, p, np.array([0, 0, 1.0]), t_max=4.0)
            if top is None:
                continue
            ln = (2.1 if i < 2 else 1.5) * rng.uniform(0.7, 1.2)
            sx = 0.3 * (1 if rng.uniform() < 0.5 else -1)
            q0 = top + np.array([sx, 0, -0.3])
            flame_tongue(fops, q0, (sx * 0.6, 0.7, 1.0), ln, config.r_feature(0.6), rng,
                         curl=(sx * 0.5, 1.0, 0.1))
    # tail flame: a plume of three tongues licking up and back off the tip
    tt = np.asarray(tail[2], float)
    fops.append(("add", Ellipsoid(tt + np.array([0, 0.2, 0.4]), (0.75, 0.75, 1.0)), 0.3))
    for dx, dy, ln in ((0.0, 0.3, 3.0), (-0.6, 0.5, 2.2), (0.6, 0.6, 2.4), (0.1, -0.4, 1.8)):
        flame_tongue(fops, tt + np.array([dx * 0.6, dy * 0.6, 0.5]), (dx, dy, 1.0), ln, config.r_feature(0.55),
                     rng, curl=(dx * 0.4, 1.0, 0.4))
    # ---- breath: a gout of fire pouring from the gaping jaws down to the ground, splashing up
    mouth = P((0, -3.4, -1.75))
    out = hR @ _n((0, -1.0, -0.55))
    hit_g = np.array([0.0, max(mouth[1] - 1.6, -(R_top - 3.2) - oy), H + 0.2])
    mid = mouth + out * 1.8
    fops += bezier_tube_ops(mouth, mid, hit_g + np.array([0, 0.3, 1.4]), 0.5, 1.25, n=10, k=0.45)
    fops.append(("add", Ellipsoid(hit_g + np.array([0, 0, 0.6]), (2.2, 1.6, 0.9)), 0.6))  # flame pooling on the rock
    for i in range(4):  # spiral licks twisting round the gout
        a0 = 2 * math.pi * i / 4
        pts = []
        for u in np.linspace(0.05, 0.95, 7):
            c = lerp(lerp(mouth, mid, u), lerp(mid, hit_g + np.array([0, 0.3, 1.4]), u), u)
            r = 0.55 + 0.75 * u
            uu, vv, _w = frame(_n(lerp(mid - mouth, hit_g - mid, u)))
            a = a0 + 2.4 * u
            pts.append(c + (math.cos(a) * uu + math.sin(a) * vv) * r * 0.85)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            fops.append(("add", Cone(q0, q1, config.r_feature(0.34)), 0.25))
    for k in range(5):  # splash: tongues curling up and outward off the ground
        a = math.pi * (0.1 + 0.8 * k / 4) + math.pi  # fan toward the front and sides
        d = np.array([math.cos(a) * 0.8, math.sin(a) * 0.5 - 0.2, 1.0])
        q0 = hit_g + np.array([math.cos(a) * 1.3, math.sin(a) * 0.8, 0.4])
        flame_tongue(fops, q0, d, rng.uniform(1.2, 1.9), config.r_feature(0.6), rng,
                     curl=(math.cos(a), math.sin(a), 0.4))
    fire = field_from_ops(fops, h, pad=0.8)
    # keep everything above the ground plane and inside the base (the body is shifted back by oy)
    for fl in (f, fire):
        X, Y, Z = fl.grid()
        fl.d = np.maximum(fl.d, (H - 0.6) - np.broadcast_to(Z, fl.d.shape)).astype(np.float32)
        fl.d = np.maximum(fl.d, np.sqrt(X ** 2 + (Y + oy) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    top = f.surface_point(np.array([0, -2.4, gb + 11.0]), (0, 0, 1))  # top of the withers, through the flames
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = (f.to_manifold() + fire.to_manifold()).translate((0, oy, 0))
    # ---- ground: ropy cooled lava, clinker lumps and a charred bone
    gops = []
    for cx, cy, a0, n in ((-6.5, 5.0, 0.4, 5), (6.2, 3.8, 2.2, 4), (-4.5, -8.5, 1.0, 3)):
        for j in range(n):  # pahoehoe rope: concentric low arcs
            r = 1.0 + 0.55 * j
            pts = [np.array([cx + r * math.cos(a0 + t), cy + r * math.sin(a0 + t), H + 0.05])
                   for t in np.linspace(-1.2, 1.2, 7)]
            for q0, q1 in zip(pts[:-1], pts[1:]):
                gops.append(("add", Cone(q0, q1, config.r_feature(0.3)), 0.12))
    for c, r in (((7.6, -5.4), 0.75), ((-8.6, -2.0), 0.6), ((2.8, 9.6), 0.7), ((-2.4, 10.0), 0.5),
                 ((8.8, 1.0), 0.45)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.15), (r * 1.25, r, r * 0.8),
                                      rot_matrix(rng.uniform(-15, 15), 0, rng.uniform(0, 180))), 0.15))
    _bone(gops, (4.6, -9.0, H + 0.3), (7.2, -7.2, H + 0.3), 0.34)  # charred bone
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Top of the withers above the base top (flames excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hell_hound.py",
#  "items": [
#   {"id": "detail:hell_hound", "name": "Hell Hound", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/hell_hound.jpg", "hp": 45, "armor_class": 15, "challenge": 3.0, "stat_block": "Hell Hound (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "piercing"],
#     "environment": ["astral-plane", "desert", "laboratory", "mountain", "nine-hells", "plane-of-fire", "shadowfell", "underdark"],
#     "features": ["brow horns", "claws", "fire breath", "flame tail", "flaming hackles", "heavy build", "open jaws"],
#     "gear": ["bones", "lava rock"],
#     "immunity": ["fire"],
#     "origin": ["britannic", "norse"],
#     "pose": ["braced four-square, head low, breathing fire"],
#     "race": ["hell hound"],
#     "role": ["fire-breathing hound"],
#     "weapons": ["fire breath"]}}
#  ]}
# ///
