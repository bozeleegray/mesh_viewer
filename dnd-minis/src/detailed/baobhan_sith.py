"""Baobhan sith, Medium, 25 mm base: the blood-drinking fairy woman of the Scottish Highlands, a female
spirit of Scottish folklore who appears to hunters in the hills as a beautiful woman in a long green dress.
She dances with them through the night and drains their blood with her long fingernails; the trailing
gown hides the deer's hooves she has in place of feet. She is caught mid-dance outside a hunters' shieling
fire, turning, her right arm raised over her head and her left hand held out to beckon the next partner,
the swirl of the skirt lifting its front hem just enough to show the cloven hooves.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), slender and tall.
- Gown: a fitted bodice laced down the front, a girdle cord at the waist with a hanging end, and a long
  skirt in deep folds that twist round her as she turns; the front hem lifted, the back trailing on the
  ground. Long fitted sleeves ending in bell cuffs.
- Hooves: two deer legs below the hem, slender pasterns with fetlock tufts, dewclaws and cloven hooves;
  the right planted, the left raised on its tip behind it in the turn.
- Head: a fine face with a half smile, a slim circlet, and long loose hair swinging out with the turn.
- Hands: slender (`ghoul._hand`) with long, pointed fingernails.

Base (rocky): the moor at night, with heather tufts, the shieling's fire in a ring of stones, the hunter's
dropped bonnet with its toorie, his dirk lying in the heather, and her own cloven hoofprints in a patch of
peat.

FDM: the whole figure grows 0.12 mm; the hair locks, fingernails, girdle cord, flames and heather are
thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Baobhan Sith", "diam": 25.0, "size": "M", "height": 26.0, "color": (96, 140, 104)}
TAGS = {"category": "monster", "race": "baobhan sith", "creature_type": "fey", "role": "seductress",
        "weapons": ["fingernails"], "gear": ["green gown", "circlet", "girdle"], "armor": "none",
        "features": ["deer hooves", "long hair", "long fingernails", "hoofprints", "campfire", "heather"],
        "pose": "dancing, arm raised, beckoning"}
HEAD_TOP = None


def _hoof(ops, ankle, toe, fwd, rf):
    """Deer lower leg: pastern from the fetlock down to a cloven hoof, dewclaws behind, a tuft at the fetlock."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    ax = _n(toe - ankle)
    ops.append(("add", Cone(ankle, toe - ax * 0.3, config.fdm_pick(0.55, 0.62), config.fdm_pick(0.45, 0.55)), 0.15))
    ops.append(("add", Ellipsoid(ankle, (0.62, 0.62, 0.6)), 0.2))  # fetlock joint
    for sx in (-1, 1):  # the two halves of the cloven hoof, a slit between them
        c = toe + sd * sx * 0.27
        ops.append(("add", Cone(c - ax * 0.35, c + ax * 0.55 + f * 0.25, 0.38, 0.3), 0.08))
    ops.append(("sub", Box(toe + ax * 0.3 + f * 0.35, np.array([0.05, 0.6, 0.6]), 0.0,
                           np.stack([sd, f, np.cross(sd, f)], 1)), 0.02))
    for sx in (-1, 1):  # dewclaws behind the fetlock
        ops.append(("add", Sphere(ankle - f * 0.45 + sd * sx * 0.25 + ax * 0.35, rf(0.2)), 0.06))
    ops.append(("add", Cone(ankle - f * 0.2, ankle - f * 0.6 + np.array([0, 0, -0.5]), config.fdm_pick(0.4, 0.5),
                            rf(0.22)), 0.1))  # fetlock tuft


def build(seed=2141):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.1)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.92, "pelvis": (0.0, 0.8, Z(13.6)), "pelvis_rot": (-2, 0, -12), "chest_rot": (6, -6, 16),
            "head_rot": (-10, 6, -12), "span_mul": 0.84, "head_scale": 1.0, "arm_mul": 1.0,
            "ankle": {-1: (-1.2, 0.8, Z(1.2)), 1: (1.2, 0.8, Z(1.2))},
            "hand": {-1: (-5.6, 1.4, Z(27.6)), 1: (6.4, -4.6, Z(15.4))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.4), 1: (0.8, 0.8, -0.6)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.86)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.86)
    ops += hb
    # ---- deer legs below the hem: the right hoof planted, the left raised on its tip behind it
    _hoof(ops, np.array([-1.3, -2.3, Z(2.2)]), np.array([-1.5, -3.2, Z(0.4)]), (-0.2, -1.0, 0), rf)
    _hoof(ops, np.array([1.5, -1.2, Z(2.7)]), np.array([2.0, -1.5, Z(0.4)]), (0.35, -1.0, 0), rf)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    pel, chest = J["pelvis"], J["chest"]
    fwd_c, up_c, sd_c = Rc @ np.array([0, -1.0, 0]), Rc @ np.array([0, 0, 1.0]), Rc @ np.array([1.0, 0, 0])
    # ---- skirt: deep folds twisting round her with the turn, the front hem lifted, the back trailing
    nf = 24
    hem_pts = []
    for j in range(nf):
        a = 2 * math.pi * (j + 0.25 * math.sin(j * 2.3)) / nf
        d = np.array([math.cos(a), math.sin(a), 0])
        tw = a + 0.45  # the hem swings round ahead of the waist
        dt = np.array([math.cos(tw), math.sin(tw), 0])
        top = pel + up_c * 1.2 + d * np.array([2.0, 1.6, 0])
        mid = np.array([pel[0] + (d[0] + dt[0]) * 1.4, pel[1] + (d[1] + dt[1]) * 1.25, pel[2] - 5.0])
        front = max(0.0, -dt[1])  # 1 straight in front
        lift = 3.4 * front ** 1.3
        rr = 4.6 + 0.5 * math.sin(j * 1.9) + 1.0 * max(0.0, dt[1])  # the back trails wider
        bot = np.array([pel[0] + dt[0] * rr, pel[1] + dt[1] * rr * 0.9 + 0.3, Z(0.25 + lift)])
        f.add(Tube([top, mid, bot], [0.65, 0.75, 0.95 + 0.15 * math.sin(j * 1.7)]), k=0.5)
        hem_pts.append(bot)
    for j in range(nf):  # rolled hem from fold to fold
        a, b = hem_pts[j], hem_pts[(j + 1) % nf]
        f.add(Tube([a, (a + b) / 2, b], [0.5, 0.45, 0.5]), k=0.25)
    # bodice, sloping shoulders, lacing down the front
    f.add(Ellipsoid(chest + up_c * 0.1, np.array([2.85, 2.05, 2.9]) * s, Rc), k=0.6)
    f.add(Ellipsoid(chest + up_c * 2.0, np.array([3.5, 1.7, 1.0]) * s, Rc), k=0.8)
    lace_top = f.surface_point(chest + up_c * 1.3, fwd_c)
    lace_bot = f.surface_point(chest - up_c * 2.0, fwd_c)
    if lace_top is not None and lace_bot is not None:
        f.sub(Cone(lace_top, lace_bot, 0.12), k=0.04)  # the lacing seam
        for t in np.linspace(0.1, 0.9, 5):  # crossed laces
            q = lace_top + (lace_bot - lace_top) * t
            for sx in (-1, 1):
                f.add(Cone(q - sd_c * 0.45 + up_c * 0.2 * sx, q + sd_c * 0.45 - up_c * 0.2 * sx, rf(0.22)), k=0.04)
    # girdle cord at the waist, its end hanging down the front of the skirt
    wc = chest - up_c * 2.3
    f.add(Torus(wc, up_c, 2.15 * s, config.fdm_pick(0.22, 0.4)), k=0.08)
    knot = f.surface_point(wc, _n(fwd_c - sd_c * 0.4))
    if knot is not None:
        f.add(Sphere(knot, config.fdm_pick(0.4, 0.5)), k=0.08)
        hang = [knot, knot + fwd_c * 0.5 - up_c * 2.5, knot + fwd_c * 0.9 + np.array([0.3, 0, -5.2])]
        f.add(Tube(hang, [config.fdm_pick(0.22, 0.42)] * 3), k=0.15)
        f.add(Ellipsoid(hang[-1] - np.array([0, 0, 0.5]), (0.35, 0.35, 0.65)), k=0.1)  # tassel
    # ---- sleeves: long and fitted, ending in bell cuffs; slender hands with long pointed nails
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(sh, el, 0.95, 0.85), k=0.3)
        f.add(Cone(el, wr - ax * 0.5, 0.85, 0.75), k=0.25)
        f.add(Cone(wr - ax * 1.4, wr - ax * 0.05, 0.8, 1.15), k=0.15)  # bell cuff
        f.sub(Cone(wr - ax * 0.6, wr + ax * 0.15, 0.3, 0.5), k=0.1)  # its open mouth
        ho = OpList()
        if sx == -1:  # raised over her head, fingers loosely open
            _hand(ho, wr, _n(ax + np.array([0.3, 0, 0.2])), np.array([0.4, 0.1, -1.0]), s=0.82, spread=12.0, curl=28.0, talon=0.75)
        else:  # held out, palm up, beckoning with crooked fingers
            _hand(ho, wr, _n(ax + np.array([0, 0, 0.1])), np.array([0, 0, 1.0]), s=0.82, spread=14.0, curl=42.0, talon=0.8)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- face: a half smile; a slim circlet; long loose hair swinging out with the turn
    Rh, hs = J["Rh"], J["hs"]
    fwd_h, up_h, sd_h = Rh @ np.array([0, -1.0, 0]), Rh @ np.array([0, 0, 1.0]), Rh @ np.array([1.0, 0, 0])
    f.sub(Sphere(P((0.55, -2.2, -1.38)), 0.12 * hs), k=0.05)  # the corner of the smile
    f.add(Ellipsoid(P((0, 0.5, 0.6)), np.array([2.1, 2.3, 2.05]) * hs, Rh), k=0.3)  # hair over the crown
    for j in range(7):  # centre parting and strands swept back from it
        a = -0.9 + 1.8 * j / 6
        p0 = P((0, -1.6, 1.65))
        p1 = P((a * 1.9, 0.3, 1.6 - 0.4 * abs(a)))
        if j != 3:  # the centre parting stays bare
            f.add(Tube([p0 + sd_h * a * 0.2, (p0 + p1) / 2 + up_h * 0.35 * hs, p1], [0.22 * hs] * 3), k=0.1)
    f.add(Torus(P((0, 0.0, 0.95)), Rh @ np.array([0, 0.28, 1.0]), 2.12 * hs, config.fdm_pick(0.3, 0.4)), k=0.05)  # circlet
    gem = f.surface_point(P((0, -1.0, 0.9)), fwd_h)
    if gem is not None:
        f.add(Ellipsoid(gem, (0.32, 0.2, 0.38), Rh), k=0.05)
    for j in range(15):  # long locks fanning out behind her like a bell as she turns
        a = math.radians(-10 + 160 * j / 14)  # round the back of the head, from her left to her right
        u = np.array([math.cos(a), math.sin(a), 0.0])  # outward in plan: +x her left, +y behind her
        root = J["head"] + u * 1.6 * hs + np.array([0, 0.5, -0.6]) * hs
        ln = 7.2 + rng.uniform(-0.8, 0.8)
        fly = 0.5 + 0.9 * (1.0 + math.cos(a)) / 2  # flying out further on her left, the way she turns
        mid = root + u * fly * 0.9 - up_c * ln * 0.45 + np.array([0.4, 0.2, 0]) + u * 0.25 * math.sin(3 * a)
        end = root + u * fly * 1.8 - up_c * ln + np.array([0.9, 0.5, 0])
        f.add(Tube([root, mid, end], [config.fdm_pick(0.55, 0.62), config.fdm_pick(0.48, 0.58), config.fdm_pick(0.42, 0.5)]), k=0.32)
    f.d -= config.fdm_pick(0.0, 0.12)  # FDM: the whole figure grows 0.12 mm
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- the moor: heather, the shieling fire, the hunter's bonnet and dirk, hoofprints in peat
    gops = []
    sn = Noise3(0.9, seed + 5)
    crag = lambda X, Y, Z: 0.2 * sn(X, Y, Z)  # noqa: E731
    # peat patch with a trail of cloven hoofprints coming in from the right
    gops.append(("add", Displace(Ellipsoid((6.6, -3.6, H + 0.05), (3.6, 4.6, 0.55)), crag, 0.25), 0.5))
    for (x, y, a) in ((8.4, 0.2, 200), (6.0, -2.8, 205), (8.0, -6.2, 195), (5.4, -7.6, 210)):
        M = rot_matrix(0, 0, a)
        c = np.array([x, y, H + 0.6])
        for sx in (-1, 1):
            gops.append(("sub", Ellipsoid(c + M @ np.array([sx * 0.4, 0, 0]), (0.32, 0.7, 0.35), M), 0.06))
    # the fire: a ring of stones, crossed peat-cut logs and flames
    fc = np.array([-6.0, 5.4, H])
    for j in range(8):
        a = 2 * math.pi * j / 8 + rng.uniform(-0.15, 0.15)
        q = fc + np.array([math.cos(a) * 2.6, math.sin(a) * 2.6, 0.35])
        gops.append(("add", Displace(Ellipsoid(q, (0.85, 0.75, 0.6)), crag, 0.25), 0.15))
    for a in (20, 80, 140):
        u = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        gops.append(("add", Cone(fc - u * 1.8 + np.array([0, 0, 0.45]), fc + u * 1.8 + np.array([0, 0, 0.8]), 0.45, 0.42), 0.1))
    for j in range(6):  # flame tongues licking up and twisting
        a = 2 * math.pi * j / 6 + 0.3
        b = fc + np.array([math.cos(a) * 1.0, math.sin(a) * 1.0, 0.8])
        hgt = rng.uniform(2.6, 4.2) if j % 2 else rng.uniform(1.8, 2.8)
        tip = fc + np.array([math.cos(a + 0.8) * 0.3, math.sin(a + 0.8) * 0.3, 0.8 + hgt])
        mid = (b + tip) / 2 + np.array([math.cos(a + 1.6) * 0.4, math.sin(a + 1.6) * 0.4, 0])
        gops.append(("add", Tube([b, mid, tip], [0.6, config.fdm_pick(0.5, 0.6), config.fdm_pick(rf(0.18), 0.45)]), 0.3))
    # heather tufts: low rounded mounds covered in little bell flowers
    for (x, y, n) in ((-8.4, -3.6, 16), (-3.6, -8.6, 14), (2.0, 8.8, 15), (8.8, 5.4, 13), (-9.4, 1.4, 12), (0.6, -9.6, 10)):
        c = np.array([x, y, H + 0.2])
        gops.append(("add", Displace(Ellipsoid(c, (1.6, 1.4, 1.0)), crag, 0.25), 0.3))
        for i in range(n):
            a = 2 * math.pi * i / n * 2.618 + rng.uniform(-0.2, 0.2)
            el = math.radians(rng.uniform(15, 80))
            u = np.array([math.cos(a) * math.cos(el) * 1.6, math.sin(a) * math.cos(el) * 1.4, math.sin(el) * 1.0])
            gops.append(("add", Sphere(c + u * 1.02, config.fdm_pick(0.34, 0.5)), 0.08))
    # the hunter's dropped bonnet: a flat round blue bonnet with a toorie on top, a band round its edge
    bc = np.array([5.2, 6.4, H + 0.6])
    Mb = rot_matrix(12, -6, 0)
    gops.append(("add", Ellipsoid(bc, (2.3, 2.3, 0.55), Mb), 0.15))
    gops.append(("add", Torus(bc - Mb @ np.array([0, 0, 0.35]), Mb @ np.array([0, 0, 1.0]), 1.65, 0.4), 0.15))  # band
    gops.append(("add", Sphere(bc + Mb @ np.array([0, 0, 0.75]), 0.6), 0.12))  # toorie
    # his dirk lying in the heather: blade with a fuller, hilt with a ridged grip and a round pommel
    dk = np.array([-2.6, -8.4, H + 0.35])
    Md = rot_matrix(0, 0, 18)
    ux = Md @ np.array([1.0, 0, 0])
    gops.append(("add", Box(dk + ux * 1.8, np.array([2.4, 0.45, config.fdm_pick(0.3, 0.36)]), 0.1, Md), 0.04))
    gops.append(("add", Cone(dk + ux * 4.2, dk + ux * 5.0, 0.4, rf(0.1)), 0.04))  # point
    gops.append(("sub", Box(dk + ux * 1.6 + np.array([0, 0, 0.3]), np.array([1.9, 0.08, 0.1]), 0.0, Md), 0.02))  # fuller
    gops.append(("add", Box(dk - ux * 0.75, np.array([0.18, 0.75, 0.35]), 0.08, Md), 0.04))  # guard
    gops.append(("add", Cone(dk - ux * 0.9, dk - ux * 2.6, 0.48, 0.42), 0.04))  # grip
    for t in (1.2, 1.6, 2.0, 2.4):
        gops.append(("sub", Torus(dk - ux * t, ux, 0.5, 0.06), 0.02))
    gops.append(("add", Sphere(dk - ux * 2.95, 0.58), 0.06))  # pommel
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baobhan_sith.py",
#  "items": [
#   {"id": "detail:baobhan_sith", "name": "Baobhan Sith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/baobhan_sith.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills", "mountain"],
#     "features": ["campfire", "deer hooves", "heather", "hoofprints", "long fingernails", "long hair"],
#     "gear": ["circlet", "girdle", "green gown"],
#     "origin": ["scottish"],
#     "pose": ["dancing, arm raised, beckoning"],
#     "race": ["baobhan sith"],
#     "role": ["seductress"],
#     "weapons": ["fingernails"]}}
#  ]}
# ///
