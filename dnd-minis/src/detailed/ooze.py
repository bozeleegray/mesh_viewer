"""Green Ooze (#72): viscous blob with pseudopods and drips, bubbles and craters,
a partially dissolved skull, ribs and femur, a sword sunk in it, and a puddle on a flagstone base.

Realism pass: the mound slumps under its own weight, its lower flanks bulging out in sag lobes over a wide
meniscus skirt on the puddle; each pseudopod is one seamless tube that necks before its tip, where the slime
gathers into a heavy drooping drop; a strand hangs from the raised pseudopod into a drop; drips are rivulets
that follow the surface down the flanks and end in a drop; bubbles are low blisters still under a skin of
slime, and burst craters have a rolled rim."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, Field, OpList, rot_matrix
from detailed.biped import grad
from detailed.kobold import catmull
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops, sword_ops
from detailed.undead import Tube


def _ss(a, b, x):
    t = min(max((x - a) / (b - a), 0.0), 1.0)
    return t * t * (3 - 2 * t)


def _frame(n):
    """Columns: two tangents and the normal n."""
    n = np.asarray(n, float)
    t = np.cross(n, (0, 0, 1.0)) if abs(n[2]) < 0.9 else np.cross(n, (1.0, 0, 0))
    t /= np.linalg.norm(t)
    return np.stack([t, np.cross(n, t), n], 1)

META = {"name": "Green Ooze", "diam": 25.0, "size": "M", "height": 17.0, "color": (128, 160, 104)}
TAGS = {"category": "monster", "race": "green ooze", "creature_type": "ooze", "role": "monster",
        "weapons": ["sword"], "gear": ["skull", "ribs", "femur"], "armor": "none", "features": ["pseudopods", "drips",
        "bubbles"], "pose": "blob"}


def build(seed=3):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    ripple = Noise3(2.4, seed)
    wob = lambda X, Y, Z: 0.22 * ripple(X, Y, Z)

    f = Field((-R, -R, H - 0.6), (R, R, H + 18.5), h)
    rec = OpList()  # body parts are recorded, then applied with blend-sized windows (#99)
    # puddle with lobed edge
    rec.add(Ellipsoid((0, 0, H + 0.05), (9.6, 9.0, 1.0)))
    for i in range(9):
        a = 2 * math.pi * i / 9 + rng.uniform(-0.25, 0.25)
        rr = rng.uniform(7.0, 9.0)
        rec.add(Ellipsoid((rr * math.cos(a), rr * math.sin(a), H + 0.02), (rng.uniform(1.8, 2.6), rng.uniform(1.6, 2.4), 0.8),
                        rot_matrix(0, 0, math.degrees(a))), k=0.9)
    # body masses: a mound slumping under its own weight, its lower flanks bulging out over a wide
    # meniscus skirt where it spreads on the floor (realism pass: no stacked-snowman profile)
    rec.add(Displace(Ellipsoid((0.0, 0.5, H + 1.7), (8.7, 8.1, 2.3)), wob, 0.25), k=2.0)          # spreading skirt
    rec.add(Displace(Ellipsoid((0.2, 0.6, H + 4.6), (7.4, 6.8, 5.4)), wob, 0.25), k=1.6)
    rec.add(Displace(Ellipsoid((0.6, 0.4, H + 9.6), (5.3, 5.0, 4.8)), wob, 0.25), k=2.0)
    rec.add(Displace(Ellipsoid((-0.6, 1.0, H + 13.3), (3.1, 2.9, 3.5), rot_matrix(8, -10, 0)), wob, 0.25), k=1.8)
    for i in range(7):  # sag lobes: heavy slime pooling and bulging over the foot of the mound
        a = 2 * math.pi * i / 7 + rng.uniform(-0.3, 0.3)
        rr = rng.uniform(5.6, 6.4)
        rec.add(Displace(Ellipsoid((rr * math.cos(a), 0.5 + rr * math.sin(a), H + 2.6), (2.4, 2.4, 2.9),
                                   rot_matrix(0, 0, math.degrees(a))), wob, 0.25), k=1.4)
    # pseudopods: one seamless tube each, thick at the root, necking before the tip, where the slime
    # gathers into a heavy drop and droops under gravity (realism pass: no cone chain with a round cap)
    for ctrl, r0, rt in [
        ([(-4.2, -1.6, H + 8.2), (-6.6, -3.4, H + 11.0), (-8.0, -4.9, H + 13.6), (-8.7, -5.7, H + 14.4), (-9.1, -6.1, H + 13.9)], 2.5, 0.9),
        ([(4.2, -0.8, H + 3.6), (7.0, -2.6, H + 2.9), (8.8, -3.8, H + 1.9), (10.0, -4.6, H + 1.1)], 2.5, 1.0),
        ([(1.8, 3.2, H + 10.2), (3.2, 5.4, H + 12.8), (3.9, 6.6, H + 14.6), (4.3, 7.3, H + 14.9), (4.6, 7.6, H + 14.3)], 2.0, 0.8),
    ]:
        Q = catmull(ctrl, 8)
        m = len(Q) - 1
        rs = []
        for j in range(m + 1):
            u = j / m
            r = r0 + (0.62 * rt - r0) * min(u / 0.82, 1.0) ** 0.8          # taper to a neck
            r += (rt - 0.62 * rt) * _ss(0.8, 0.97, u)                       # gathering drop at the tip
            rs.append(max(config.r_feature(0.3), r))
        tube = Tube(Q, rs, exact=True)
        rec.add(Displace(tube, wob, 0.25), k=1.5)
        rec.add(Ellipsoid(Q[-1] - np.array([0, 0, 0.25 * rt]), (rt, rt, 1.2 * rt)), k=0.35)   # drop sagging at the end
    # a strand of slime hanging from the raised front-left pseudopod, drawn out into a drop
    hang = catmull([(-8.4, -5.3, H + 13.1), (-8.55, -5.45, H + 11.9), (-8.6, -5.5, H + 10.8)], 6)
    rec.add(Tube(hang, list(np.linspace(0.6, config.r_feature(0.36), len(hang))), exact=True), k=0.45)
    rec.add(Ellipsoid((-8.6, -5.5, H + 10.45), (config.r_feature(0.56),) * 2 + (config.r_feature(0.72),)), k=0.3)
    ctr = np.array([0.2, 0.6, H + 7.5])
    f.apply_ops(rec.ops)

    # drips: rivulets running down the flanks, following the surface, thickening into a drop at the end
    # (realism pass: replaces straight cones stuck out from the body)
    rec = OpList()
    rv = config.fdm_pick(0.32, 0.5)
    for _ in range(9):
        a = rng.uniform(0, 2 * math.pi)
        z0 = H + rng.uniform(7.0, 11.5)
        L = rng.uniform(2.6, 4.4)
        pts, nrms = [], []
        for z in np.arange(z0, z0 - L, -0.35):
            aa = a + 0.025 * math.sin(1.3 * z)
            p = f.surface_point(np.array([ctr[0], ctr[1], z]), (math.cos(aa), math.sin(aa), 0.0), t_max=12.0)
            if p is None or p[2] < H + 3.0:
                break
            pts.append(p)
            nrms.append(grad(f, p))
        if len(pts) < 5:
            continue
        m = len(pts)
        rs = [rv + 0.22 * (j / (m - 1)) ** 1.5 for j in range(m)]          # thin film at the top, swelling down
        Q = np.array([q - n * r * 0.5 for q, n, r in zip(pts, nrms, rs)])   # half sunk: a run, not a worm
        rec.add(Tube(Q, rs, exact=True), k=0.4)
        n_end = nrms[-1]
        re = rs[-1] + 0.15
        rec.add(Ellipsoid(Q[-1] + n_end * 0.05 - np.array([0, 0, 0.3]), (re, re, re + 0.25)), k=0.3)
    f.apply_ops(rec.ops)

    # blisters (bubbles risen to the surface, still under a skin of slime) and burst craters with a
    # rolled rim (realism pass: replaces beads stuck on the surface and plain spherical dents)
    rec, cut = OpList(), OpList()
    for i in range(32):
        a, el = rng.uniform(0, 2 * math.pi), rng.uniform(-0.25, 1.3)
        d = (math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el))
        p = f.surface_point(ctr, d)
        if p is None or p[2] < H + 2.0:
            continue
        n = grad(f, p)
        M = _frame(n)
        if i % 3 == 2:
            r = rng.uniform(0.55, 0.95)
            cut.add(Sphere(p + n * r * 0.35, r), 0.2)
            if not config.FDM:
                # low, uneven lip of slime pushed up round the burst (sunk, so it reads as a lip, not a ring)
                ring = [p - n * 0.14 + (M[:, 0] * math.cos(q) + M[:, 1] * math.sin(q)) * (r * 0.95)
                        for q in np.linspace(0, 2 * math.pi, 19)]
                rr = [0.26 + 0.07 * math.sin(3 * q + i) for q in np.linspace(0, 2 * math.pi, 19)]
                rec.add(Tube(np.array(ring), rr), 0.25)
        else:
            r = rng.uniform(0.35, 0.9)
            rec.add(Ellipsoid(p - n * r * 0.3, (r, r * rng.uniform(0.85, 1.1), max(r * 0.6, config.r_feature(0.3))), M), 0.18)
    f.apply_ops([("sub", q, k) for _o, q, k in cut.ops])
    f.apply_ops(rec.ops)
    slime = f.to_manifold()
    global SLIME_TOP
    SLIME_TOP = slime.bounding_box()[5] - H

    # skeleton remains (crisp bone, hard union with the slime)
    hb = config.vox(0.06)
    bones = []
    bones.append(field_from_ops(skull_ops((3.1, -5.4, H + 6.3), yaw=28, pitch=-14, roll=8, scale=1.05, decay_seed=7), hb))
    ribs = []
    for i in range(3):  # three ribs curling out of the left flank, roots inside the slime
        y = 0.6 + 1.25 * i
        ribs += bezier_tube_ops((-3.0, y, H + 6.6 - 0.3 * i), (-8.4, y + 0.4, H + 9.4 - 0.3 * i),
                                (-8.6, y + 0.7, H + 6.4 - 0.4 * i), config.r_feature(0.45), config.r_feature(0.32))
    ribs += bezier_tube_ops((-3.0, 0.0, H + 6.0), (-3.4, 1.6, H + 6.3), (-3.6, 3.6, H + 5.6), 0.75, 0.7)  # spine stub
    bones.append(field_from_ops(ribs, hb))
    bones.append(field_from_ops(bone_ops((5.2, 2.8, H + 2.0), (10.0, 4.4, H + 1.2)), hb))
    bones.append(field_from_ops(sword_ops((-0.8, 2.2, H + 8.0), (-0.25, 0.3, 0.92), blade_len=10.5, spin=20), hb))
    m = slime
    for b in bones:
        m = m + b.to_manifold()
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m


SLIME_TOP = None


def measure_height(m):
    """Height of the ooze itself above the base top (the sword hilt may extend above)."""
    return SLIME_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ooze.py",
#  "items": [
#   {"id": "detail:ooze", "name": "Green Ooze", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/ooze.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "environment": ["ruins"],
#     "features": ["bubbles", "drips", "pseudopods"],
#     "gear": ["femur", "ribs", "skull"],
#     "pose": ["blob"],
#     "race": ["green ooze"],
#     "role": ["monster"],
#     "weapons": ["sword"]}}
#  ]}
# ///
