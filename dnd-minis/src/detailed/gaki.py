"""Gaki, Medium, 25 mm base: the hungry ghost of Japanese Buddhist folklore, the spirit of a greedy person
reborn with an insatiable hunger it can never satisfy: skeletal limbs, a hugely swollen belly, a tiny mouth
and a needle-thin throat. It kneels in a graveyard over a toppled offering bowl, clawing at the spilled rice
with one hand and cramming it toward its pinhole mouth with the other, beside a weathered grave marker and a
burnt-out incense holder.

Built directly as one signed-distance field in the 25 mm frame: a kneeling skeletal body (ribs showing over
a hollow chest, a distended belly with a navel, knobbed spine, thin arms and legs with bony joints, long-
fingered hands), a big skull-like head with sunken eyes, a few wisps of hair, a puckered tiny mouth on a
thin neck; a loincloth; a toppled bowl with spilled rice; a stone grave marker with a carved panel and an
incense holder with stubs.

Base (earth): a graveyard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Gaki", "diam": 25.0, "size": "M", "height": 12.0, "color": (170, 150, 130)}
TAGS = {"category": "monster", "race": "gaki", "creature_type": "undead", "role": "hungry ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["swollen belly", "skeletal limbs", "tiny mouth", "loincloth", "needle-thin neck"],
        "pose": "kneeling over a spilled offering bowl, clawing at the rice"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5454):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    skin = lambda X, Y, Z: 0.03 * nz(X * 1.5, Y * 1.5, Z * 1.5)
    fp = config.fdm_pick
    vr = fp(0.13, 0.2)  # raised vein / tendon radius (half sunk)
    # ---- kneeling legs: knees on the ground, shins back, bony feet
    pel = np.array([0, 0.6, G + 3.4])
    for sx in (-1, 1):
        hip = pel + np.array([sx * 0.9, 0, -0.2])
        kn = np.array([sx * 1.4, -1.6, G + 0.6])
        an = np.array([sx * 1.3, 2.4, G + 0.55])
        f.add(Tube([hip, kn], [fp(0.55, 0.62), fp(0.38, 0.5)]), k=0.25)  # thin thigh
        f.add(Sphere(kn, 0.55), k=0.15)  # knobbed knee
        f.add(Ellipsoid(kn + np.array([0, -0.45, 0.15]), (0.36, 0.22, 0.32)), k=0.08)  # kneecap
        for dx in (-0.22, 0.22):  # condyles either side of the knee
            f.add(Sphere(kn + np.array([dx * sx, 0.1, 0.25]), 0.32), k=0.08)
        f.add(Tube([kn, an], [fp(0.38, 0.5), fp(0.3, 0.47)]), k=0.2)  # shin along the ground
        if not config.FDM:
            f.add(Tube([kn + np.array([0, 0.4, 0.38]), an + np.array([0, -0.4, 0.25])], [vr + 0.05, vr]), k=0.06)  # shin bone ridge
        f.add(Sphere(an + np.array([sx * 0.22, 0, 0.05]), 0.3), k=0.08)  # ankle knob
        f.add(Ellipsoid(an + np.array([0, 0.9, 0.05]), (fp(0.45, 0.52), 1.0, fp(0.32, 0.52))), k=0.15)  # foot, sole up
        for j in range(fp(3, 0)):  # tendons on the foot
            f.add(Tube([an + np.array([sx * (0.2 * j - 0.2), 0.3, 0.3]), an + np.array([sx * (0.25 * j - 0.25), 1.6, 0.25])], [vr] * 2), k=0.04)
    f.add(Displace(Ellipsoid(pel, (1.5, 1.2, 1.0)), skin, 0.05), k=0.4)  # bony hips
    for sx in (-1, 1):
        f.add(Sphere(pel + np.array([sx * 1.25, -0.5, 0.45]), 0.38), k=0.2)  # hip bones jutting
    f.add(Displace(Ellipsoid(pel + np.array([0, -0.2, -0.3]), (1.6, 1.3, 0.6)), lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2), 0.09), k=0.2)  # loincloth
    # ---- distended belly, taut and veined; hollow ribbed chest; knobbed spine
    belly = pel + np.array([0, -1.2, 1.6])
    bR = np.array([2.0, 2.0, 1.9])
    f.add(Ellipsoid(belly, bR), k=0.5)  # swollen belly, skin stretched smooth
    f.sub(Sphere(belly + np.array([0, -2.0, -0.1]), 0.2), k=0.05)  # navel

    def on_belly(az, el, lift=-0.04):
        q = np.array([math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)])
        return belly + q * bR + _n(q / bR) * lift
    for (az0, el0, daz, del_) in ((0.25, -0.1, 0.7, 0.55), (-0.3, 0.05, -0.75, 0.45), (0.5, -0.35, 0.9, -0.1), (-0.55, -0.3, -0.85, 0.05)):  # veins over the belly
        pts = [on_belly(az0 + daz * t + 0.08 * math.sin(9 * t), el0 + del_ * t) for t in np.linspace(0, 1, 6)]
        f.add(Tube(pts, [vr] * len(pts)), k=0.04)
        mid = pts[3]
        f.add(Tube([mid, on_belly(az0 + daz * 0.6 + 0.25 * np.sign(daz), el0 + del_ * 0.6 - 0.3)], [vr] * 2), k=0.04)  # branch
    ch = pel + np.array([0, -0.6, 4.2])
    f.add(Displace(Ellipsoid(ch, (1.5, 1.1, 1.3)), skin, 0.05), k=0.5)  # narrow chest
    for j in range(5):  # ribs over the hollow chest
        z = ch[2] + 0.8 - 0.42 * j
        f.add(Tube(spline([ch + np.array([-1.35, 0.2, z - ch[2] - 0.15]), ch + np.array([-0.6, -1.05, z - ch[2]]), ch + np.array([0, -0.95, z - ch[2] - 0.3]),
                           ch + np.array([0.6, -1.05, z - ch[2]]), ch + np.array([1.35, 0.2, z - ch[2] - 0.15])], 2), [fp(0.27, 0.42)] * 9), k=0.06)
    for sx in (-1, 1):
        f.add(Tube([ch + np.array([sx * 0.2, -0.85, 1.25]), ch + np.array([sx * 1.45, -0.3, 1.05])], [fp(0.27, 0.42)] * 2), k=0.06)  # collarbone
    for j in range(6):  # spine knobs down the back
        p = pel + np.array([0, 0.75 - 0.15 * (j > 2), 0.6 + 0.65 * j])
        f.add(Sphere(p, fp(0.3, 0.46)), k=0.1)
    # ---- needle-thin neck and a gaunt, skull-like head: pointed chin, hollow temples, skin stretched tight
    hc = ch + np.array([0, -0.9, 3.0])
    f.add(Cone(ch + np.array([0, -0.3, 1.0]), hc + np.array([0, 0.4, -1.2]), fp(0.34, 0.5), fp(0.3, 0.48)), k=0.15)  # thin neck
    for sx in ((-1, 1) if not config.FDM else ()):
        f.add(Tube([hc + np.array([sx * 0.22, 0.1, -1.4]), ch + np.array([sx * 0.25, -0.75, 1.3])], [0.14] * 2), k=0.05)  # neck tendons
    f.add(Ellipsoid(hc + np.array([0, 0.25, 0.35]), (1.55, 1.6, 1.5)), k=0.25)  # cranium
    f.add(Cone(hc + np.array([0, -0.55, -0.1]), hc + np.array([0, -1.15, -1.75]), 1.15, 0.32), k=0.5)  # face tapering to a pointed chin
    fy = hc[1] - 1.55
    f.add(Ellipsoid(np.array([0, fy + 0.35, hc[2] + 0.65]), (1.25, 0.4, 0.32)), k=0.4)  # brow ridge
    for sx in (-1, 1):
        f.sub(Ellipsoid(hc + np.array([sx * 1.45, -0.55, 0.3]), (0.42, 0.62, 0.55)), k=0.25)  # hollow temple
        f.sub(Ellipsoid(np.array([sx * 0.88, fy + 0.65, hc[2] - 1.0]), (0.35, 0.35, 0.42)), k=0.2)  # sunken cheek
        e = np.array([sx * 0.58, fy + 0.12, hc[2] + 0.15])
        f.sub(Ellipsoid(e, (0.46, fp(0.36, 0.3), 0.42)), k=0.2)  # deep socket
        f.add(Sphere(e + np.array([0, 0.2, -0.03]), fp(0.3, 0.36)), k=0.08)  # small staring eye
        f.add(Ellipsoid(np.array([sx * 0.98, fy + 0.45, hc[2] - 0.45]), (0.38, 0.28, 0.3)), k=0.12)  # sharp cheekbone
        f.add(Ellipsoid(hc + np.array([sx * 1.58, 0.25, 0.0]), (fp(0.22, 0.45), 0.48, 0.65)), k=0.15)  # ear
    f.add(Cone(np.array([0, fy + 0.1, hc[2] - 0.05]), np.array([0, fy - 0.2, hc[2] - 0.5]), fp(0.16, 0.4), fp(0.24, 0.45)), k=0.1)  # nose
    mc = np.array([0, fy + 0.35, hc[2] - 1.08])
    f.add(Torus(mc, (0, 1.0, 0.2), 0.22, fp(0.15, 0.22)), k=0.05)  # puckered tiny mouth
    f.sub(Sphere(mc + np.array([0, -0.15, 0]), 0.13 if rf(0.13) == 0.13 else 0.15), k=0.02)
    HEAD_TOP = float(hc[2] + 0.35 + 1.5 - H)
    # ---- thin arms with knobbed joints and tendons: one clawing at the rice, one cramming it toward the mouth
    bowl = np.array([1.2, -5.0, G + 0.6])
    sh = ch + np.array([1.4, 0, 0.7])
    el = sh + np.array([0.9, -1.0, -2.4])
    hd = bowl + np.array([-0.6, 1.1, 0.5])
    sh2 = ch + np.array([-1.4, 0, 0.7])
    el2 = sh2 + np.array([-1.2, -1.6, -1.2])
    hd2 = mc + np.array([-0.3, -0.9, -0.3])
    for (s_, e_, h_) in ((sh, el, hd), (sh2, el2, hd2)):
        f.add(Tube([s_, e_], [fp(0.4, 0.5), fp(0.3, 0.47)]), k=0.2)  # upper arm
        f.add(Sphere(e_, 0.42), k=0.1)  # knobbed elbow
        fa = _n(h_ - e_)
        sd = _n(np.cross(fa, np.array([0, 0, 1.0])))
        for o in ((-0.12, 0.12) if not config.FDM else (0.0,)):  # forearm: two bones under the skin
            f.add(Tube([e_ + sd * o, h_ + sd * o * 0.8 - fa * 0.35], [fp(0.28, 0.52), fp(0.26, 0.5)]), k=0.12)
        f.add(Sphere(h_ - fa * 0.35, 0.3), k=0.08)  # wrist knob
        f.add(Tube([e_ + fa * 0.5 + np.array([0, 0, 0.18]), h_ - fa * 0.5 + np.array([0, 0, 0.16])], [vr] * 2), k=0.04)  # tendon
    for (h, fwd) in ((hd, np.array([0.2, -1.0, -0.6])), (hd2, np.array([0.6, 0.3, 0.5]))):
        f.add(Ellipsoid(h, (0.4, 0.45, fp(0.28, 0.46))), k=0.1)
        side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
        for j in range(4):  # long bony fingers with knuckles
            d = _n(fwd + side * (j - 1.5) * 0.35)
            fr = fp(0.2, 0.46)
            f.add(Tube([h + d * 0.3, h + d * 0.9, h + d * 1.4 + np.array([0, 0, -0.25])], [fr, fr, rf(0.16)]), k=0.04)
            f.add(Sphere(h + d * 0.32, fr + 0.06), k=0.03)
            f.add(Sphere(h + d * 0.9, fr + 0.04), k=0.03)
    f.add(Sphere(hd2 + np.array([0.4, 0.15, 0.25]), 0.3), k=0.05)  # a clump of rice in the fist
    # ---- a lacquered offering bowl knocked on its side, rice spilling from it
    ba = _n(np.array([1.0, -0.15, 0.2]))  # the way the open mouth faces: side-on to the front view
    cb = bowl + np.array([0, 0, 0.75])
    bRo, bt = 1.45, fp(0.33, 0.48)

    def bowl_fn(X, Y, Z):
        px, py, pz = X - cb[0], Y - cb[1], Z - cb[2]
        r = np.sqrt(px * px + py * py + pz * pz)
        h = px * ba[0] + py * ba[1] + pz * ba[2]
        return np.maximum(np.abs(r - (bRo - bt)) - bt, h - 0.35)
    f.add(Func(bowl_fn, cb - 2.0, cb + 2.0), k=0.08)
    rim_r = math.sqrt(max((bRo - bt) ** 2 - 0.35 ** 2, 0.0))
    f.add(Torus(cb + ba * 0.35, ba, rim_r, bt + 0.06), k=0.05)  # lacquered rim
    f.add(Torus(cb - ba * (bRo - 0.15), ba, 0.6, fp(0.22, 0.32)), k=0.1)  # foot ring
    # rice heaped in the mouth and spilling out across the ground in a fan
    mouth = cb + ba * 0.2
    for j in range(22):
        t = rng.uniform(0, 1)
        q = mouth + ba * rng.uniform(-0.6, 0.4) + _n(np.cross(ba, (0, 0, 1))) * rng.uniform(-0.8, 0.8)
        q[2] = min(q[2], cb[2] - 0.2 + rng.uniform(-0.3, 0.3))
        f.add(Ellipsoid(q, (0.36, 0.26, 0.26), rot_matrix(rng.uniform(0, 90), 0, rng.uniform(0, 180))), k=0.05)
    sp_u = _n(np.array([ba[0], ba[1], 0]))
    sp_v = np.array([-sp_u[1], sp_u[0], 0])
    for j in range(46):
        dist = rng.uniform(0.6, 3.6) ** 1.0
        spread = (0.4 + 0.35 * dist) * rng.uniform(-1, 1)
        q = mouth + sp_u * dist + sp_v * spread
        q[2] = G + 0.06
        f.add(Ellipsoid(q, (0.36, 0.26, 0.26), rot_matrix(0, 0, rng.uniform(0, 180))), k=0.05)  # grain on the ground
    # ---- grave marker with offerings, incense and a ghost-fire wisp
    gm = np.array([-5.6, 4.4, G])
    f.add(Displace(Box(gm + np.array([0, 0, 3.6]), np.array([1.4, 1.0, 3.6]), 0.2), lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2), 0.1), k=0.2)
    f.add(Cone(gm + np.array([0, 0, 7.1]), gm + np.array([0, 0, 7.9]), 1.2, 0.5), k=0.2)
    f.sub(Box(gm + np.array([0, -1.0, 4.0]), np.array([0.65, 0.18, 2.4]), 0.08), k=0.04)  # carved panel
    f.add(Box(gm + np.array([0, -0.3, 0.5]), np.array([2.0, 1.8, 0.5]), 0.2), k=0.2)  # plinth
    pt = G + 1.0
    cup = np.array([gm[0] + 1.1, gm[1] - 1.45, pt])  # sake cup
    f.add(Cone(cup, cup + np.array([0, 0, 0.55]), 0.45, 0.62), k=0.05)
    f.sub(Sphere(cup + np.array([0, 0, 0.95]), fp(0.55, 0.5)), k=0.03)  # the cup's shallow hollow
    vs = np.array([gm[0] - 1.1, gm[1] - 1.4, pt])  # flower vase
    f.add(Cone(vs, vs + np.array([0, 0, 1.3]), 0.42, 0.32), k=0.05)
    f.add(Torus(vs + np.array([0, 0, 1.3]), (0, 0, 1.0), 0.38, fp(0.15, 0.25)), k=0.03)
    for j, (dx, dy, dz) in enumerate(((-0.5, -0.3, 2.4), (0.1, -0.5, 2.8), (0.55, -0.2, 2.3))):  # chrysanthemums
        tip = vs + np.array([dx, dy, dz])
        f.add(Cone(vs + np.array([0, 0, 1.1]), tip, fp(0.32, 0.47), fp(0.32, 0.47)), k=0.03)  # stem
        f.add(Sphere(tip, 0.32), k=0.05)
        for k_ in range(8):  # petals
            a_ = k_ * math.pi / 4 + j
            f.add(Ellipsoid(tip + np.array([0.3 * math.cos(a_), 0.3 * math.sin(a_), 0.02]), (0.3, fp(0.22, 0.28), fp(0.28, 0.32)), rot_matrix(0, 0, math.degrees(a_))), k=0.04)
    ic = np.array([-3.0, 0.8, G + 0.5])
    f.add(Cone(ic, ic + np.array([0, 0, 0.9]), 0.9, 1.0), k=0.1)  # incense holder
    for j in range(3):
        f.add(Cone(ic + np.array([-0.4 + 0.4 * j, 0, 0.9]), ic + np.array([-0.45 + 0.4 * j, 0.05 * j, 1.8 - 0.3 * j]), rf(0.2), rf(0.18)), k=0.03)  # stubs
    # incense smoke curling up into a floating onibi ghost-fire
    oc = np.array([-3.4, -1.0, G + 7.2])
    smoke = spline([ic + np.array([0, 0, 1.75]), ic + np.array([0.5, -0.4, 3.2]), ic + np.array([-0.4, -0.9, 4.6]), oc + np.array([0.2, 0.3, -1.0])], 4)
    f.add(Tube(smoke, [fp(0.34, 0.47)] * len(smoke)), k=0.1)
    f.add(Sphere(oc, 0.95), k=0.2)  # body of the flame
    tip_pts = spline([oc + np.array([0, 0, 0.6]), oc + np.array([0.35, 0.1, 1.5]), oc + np.array([-0.25, 0.0, 2.3]), oc + np.array([0.15, -0.1, 2.9])], 3)
    f.add(Tube(tip_pts, [0.75 - 0.45 * i / (len(tip_pts) - 1) for i in range(len(tip_pts))]), k=0.3)  # flickering tongue
    for (dx, dz) in ((-0.8, 0.9), (0.85, 0.7)):  # side tongues
        f.add(Cone(oc + np.array([dx * 0.6, 0, 0.3]), oc + np.array([dx, 0, dz + 0.6]), 0.42, rf(0.2)), k=0.2)
    HEAD_TOP = float(max(HEAD_TOP + H, oc[2] + 3.1) - H)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gaki.py",
#  "items": [
#   {"id": "detail:gaki", "name": "Gaki", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/gaki.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["loincloth", "needle-thin neck", "skeletal limbs", "swollen belly", "tiny mouth"],
#     "origin": ["japanese"],
#     "pose": ["kneeling over a spilled offering bowl, clawing at the rice"],
#     "race": ["gaki"],
#     "role": ["hungry ghost"]}}
#  ]}
# ///
