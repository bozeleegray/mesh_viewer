"""Baba Yaga, Medium, 25 mm base: the bony-legged witch of Slavic folklore, a hideous old woman who lives
deep in the forest in a hut that stands on chicken legs, behind a fence of bones topped with skulls whose eye
sockets glow. She flies through the woods standing in a great wooden mortar, rowing the air with its pestle
and sweeping away her tracks behind her with a broom. Here her mortar lurches up to the gate of the bone
fence: she leans out over its rim, hunched and grinning with her iron teeth, the pestle swung up over her
head in her right fist, the broom trailing from her left and brushing out the trail behind her.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details),
waist-deep in the mortar, the back bowed and the head thrust forward.
- Face: deep-set eyes under heavy brows, a long hooked nose with a wart, sunken cheeks, a jutting chin turned
  up toward the nose, and a wide grin showing a row of iron teeth.
- Kerchief: a peasant headscarf over her head, framing the face, knotted under the chin with two short
  tails; wisps of lank hair escaping over the brow. A shawl with a knotted fringe over the shoulders and a
  string of beads on the breast.
- Mortar: a hollowed log, wider at the mouth, with a rolled lip, the wood's grain running up its sides, a
  split and a knot hole; tilted forward as it comes to a stop. The pestle has a club-like grinding end.
- Broom: a besom of birch twigs bound with two withies to a crooked handle; the twigs splay over the ground
  behind the mortar.

Base (earth): a fence post of lashed bones topped with a skull, toadstools at its foot, and the three-toed
footprints of her hut's great chicken legs pressed into a patch of mud.

FDM: thicker twigs, fringe, teeth and bead string; the whole figure grows 0.1 mm.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Baba Yaga", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 96, 78)}
TAGS = {"category": "monster", "race": "baba yaga", "creature_type": "fey", "role": "forest witch",
        "weapons": ["pestle"], "gear": ["mortar", "broom", "kerchief", "shawl", "beads"], "armor": "none",
        "features": ["iron teeth", "hooked nose", "wart", "bone fence", "skull", "chicken-leg footprints",
                     "toadstools"],
        "pose": "riding her mortar, pestle swung overhead, sweeping her tracks with a broom"}
HEAD_TOP = None


def _mortar(c, M, h, rb, rt):
    """Hollowed-log mortar body: a tapered solid cylinder of height h from radius rb at its foot to rt at
    its mouth, standing at c along M's local Z."""
    Mt = M.T
    tan = (rt - rb) / h
    cs = 1.0 / math.sqrt(1.0 + tan * tan)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x = Mt[0, 0] * dx + Mt[0, 1] * dy + Mt[0, 2] * dz
        y = Mt[1, 0] * dx + Mt[1, 1] * dy + Mt[1, 2] * dz
        z = Mt[2, 0] * dx + Mt[2, 1] * dy + Mt[2, 2] * dz
        ds = (np.sqrt(x * x + y * y) - (rb + tan * z)) * cs
        dc = np.maximum(-z, z - h)
        return np.sqrt(np.maximum(ds, 0) ** 2 + np.maximum(dc, 0) ** 2) + np.minimum(np.maximum(ds, dc), 0.0)

    r = max(rb, rt) + 0.5
    lo = np.asarray(c, float) - np.array([r, r, 0.5]) - np.array([0, 0, 0.0])
    hi = np.asarray(c, float) + np.array([r, r, h + 1.0])
    return Func(fn, lo - 1.0, hi + 1.0)


def _toadstool(ops, c, hgt, r, lean, rf, fp):
    """Stem and a domed cap with a few raised spots."""
    top = c + np.array([lean[0], lean[1], hgt])
    ops.append(("add", Cone(c, top, fp(0.42, 0.55), fp(0.32, 0.5)), 0.15))
    ops.append(("add", Ellipsoid(top + np.array([0, 0, 0.15]), (r, r, r * 0.6)), 0.1))
    ops.append(("sub", Ellipsoid(top - np.array([0, 0, 0.35]), (r * 0.8, r * 0.8, r * 0.3)), 0.05))
    ops.append(("add", Cone(c + np.array([lean[0], lean[1], hgt]) * 0.6, top + np.array([0, 0, 0.2]), fp(0.36, 0.5)), 0.1))  # stem into the cap
    for j in range(5):
        a = 2 * math.pi * j / 5 + 0.4
        el = math.radians(35 + 25 * (j % 2))
        u = np.array([math.cos(a) * math.cos(el) * r, math.sin(a) * math.cos(el) * r, math.sin(el) * r * 0.6])
        ops.append(("add", Sphere(top + np.array([0, 0, 0.15]) + u * 0.98, rf(0.16)), 0.04))


def build(seed=1171):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf, rh = config.fdm_pick, config.r_feature, config.r_haft
    h = config.vox(config.fdm_pick(0.095, 0.1))
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(0.7, seed)
    # ---- pose: waist-deep in the mortar, hunched over its rim
    pose = {"scale": 0.9, "pelvis": (0.0, 0.9, Z(9.6)), "pelvis_rot": (10, 0, -6), "chest_rot": (24, 0, 10),
            "head_rot": (-20, 0, -10), "span_mul": 0.86, "head_scale": 1.12,
            "ankle": {-1: (-1.4, 0.9, Z(1.0)), 1: (1.4, 0.9, Z(1.0))},
            "hand": {-1: (-4.8, -0.6, Z(24.6)), 1: (5.0, 3.4, Z(13.8))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.5), 1: (1.0, 0.4, -0.6)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(33.5)), h)
    # ---- the mortar: a hollowed log, wider at the mouth, tilted forward
    Mm = rot_matrix(7, -3, 0)
    m0 = np.array([0.0, 0.7, G - 0.45])
    mh, mrb, mrt = 10.6, 3.7, 4.75
    ax_m = Mm @ np.array([0, 0, 1.0])
    grain = lambda X, Y, Z: 0.05 * nz(X * 3.0, Y * 3.0, Z * 0.35)  # noqa: E731  long vertical grain
    f.add(Displace(_mortar(m0, Mm, mh, mrb, mrt), grain, 0.06), k=0.0)
    mouth = m0 + ax_m * mh
    f.add(Torus(mouth - ax_m * 0.15, ax_m, mrt - 0.05, fp(0.42, 0.5)), k=0.15)  # rolled lip
    f.add(Torus(m0 + ax_m * 0.5, ax_m, mrb + 0.1, 0.5), k=0.2)  # foot ring where the log was trimmed
    for j in range(14):  # grain grooves running up the sides
        a = 2 * math.pi * (j + 0.3 * math.sin(j * 2.1)) / 14
        u = Mm @ np.array([math.cos(a), math.sin(a), 0.0])
        b = m0 + ax_m * 1.2 + u * (mrb + (mrt - mrb) * 1.2 / mh + 0.02)
        t = m0 + ax_m * (mh - 0.9) + u * (mrb + (mrt - mrb) * (mh - 0.9) / mh + 0.02)
        f.sub(Cone(b, t, fp(0.07, 0.1)), k=0.03)
    a = math.radians(-100)  # a split down from the lip, on her right front
    u = Mm @ np.array([math.cos(a), math.sin(a), 0.0])
    sp = [mouth + u * (mrt + 0.05), m0 + ax_m * 7.2 + u * (mrb + 0.85) + Mm @ np.array([0.3, 0, 0]),
          m0 + ax_m * 4.6 + u * (mrb + 0.6) + Mm @ np.array([0.1, 0, 0])]
    f.sub(Tube(sp, [0.3, 0.2, 0.08]), k=0.03)
    a = math.radians(-35)  # a knot on her left front
    u = Mm @ np.array([math.cos(a), math.sin(a), 0.0])
    kc = m0 + ax_m * 4.0 + u * (mrb + (mrt - mrb) * 4.0 / mh)
    f.add(Ellipsoid(kc, (0.75, 0.75, 1.0), Mm), k=0.25)
    f.sub(Sphere(kc + u * 0.55, 0.38), k=0.08)
    f.sub(_mortar(mouth - ax_m * 2.6, Mm, 3.0, mrt - 0.95, mrt - 0.65), k=0.15)  # the hollow round her
    # ---- body
    ops = torso_ops(J, belly=0.2, chest_mul=0.85)
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ np.array([0, 1.4, 1.6]) * s, np.array([2.9, 1.9, 2.5]) * s, Rc), 1.1))  # hump
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.08)
    hb, _hd, P = head_ops(J, ears=False, hair=None, jaw=0.82)  # her own face below
    ops += hb
    f.apply_ops(ops)
    chest, up_c, fwd_c = J["chest"], Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    Rh, hs = J["Rh"], J["hs"]
    up_h, fwd_h, sd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0]), Rh @ np.array([1.0, 0, 0])
    # ---- face: deep eyes, heavy brows, a hooked nose with a wart, sunken cheeks, an upturned chin,
    # and a wide grin of iron teeth
    f.add(Ellipsoid(P((0, -1.95, 0.6)), np.array([1.35, 0.5, 0.42]) * hs, Rh), k=0.25)  # heavy brow
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.62, -2.2, 0.05)), 0.4 * hs), k=0.12)  # deep sockets
        f.add(Sphere(P((sx * 0.62, -1.98, 0.02)), 0.24 * hs), k=0.03)  # small glinting eyes
        f.add(Ellipsoid(P((sx * 0.62, -2.06, 0.24)), np.array([0.38, 0.18, 0.12]) * hs, Rh), k=0.06)  # drooping lids
        f.add(Ellipsoid(P((sx * 0.75, -2.1, 0.55)), np.array([0.5, 0.25, 0.18]) * hs,
                        Rh @ rot_matrix(0, -sx * 20, 0)), k=0.08)  # scowling brow tufts
        f.sub(Sphere(P((sx * 1.25, -1.7, -0.95)), 0.46 * hs), k=0.18)  # sunken cheeks
        f.add(Ellipsoid(P((sx * 1.0, -1.75, -0.35)), np.array([0.45, 0.4, 0.3]) * hs, Rh), k=0.12)  # cheekbones
    nose = spline([P((0, -2.25, -0.05)), P((0, -2.95, -0.6)), P((0, -3.2, -1.15)), P((0, -2.95, -1.55))], 3)
    f.add(Tube(nose, np.linspace(0.36 * hs, rf(0.2), len(nose)).tolist()), k=0.15)  # long hooked nose
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.3, -2.55, -0.95)), 0.2 * hs), k=0.1)  # nostril wings
    f.add(Sphere(P((0.28, -3.0, -0.6)), rf(0.17 * hs)), k=0.04)  # the wart
    f.add(Ellipsoid(P((0, -2.15, -1.7)), np.array([0.95, 0.25, 0.16]) * hs, Rh), k=0.08)  # thin upper lip
    f.sub(Ellipsoid(P((0, -2.35, -1.95)), np.array([0.85, 0.45, 0.2]) * hs, Rh), k=0.06)  # the wide grin
    for j in range(5):  # iron teeth along the upper and lower gums
        x = (-0.56 + 0.28 * j) * hs
        f.add(Ellipsoid(P((x / hs, -2.25, -1.88)), np.array([fp(0.12, 0.2), 0.1, fp(0.14, 0.2)]) * hs, Rh), k=0.02)
        if j % 2 == 0:
            f.add(Ellipsoid(P((x / hs * 0.9, -2.25, -2.06)), np.array([fp(0.12, 0.2), 0.1, fp(0.13, 0.2)]) * hs, Rh), k=0.02)
    f.add(Ellipsoid(P((0, -2.1, -2.25)), np.array([0.8, 0.25, 0.14]) * hs, Rh), k=0.06)  # lower lip
    chin = spline([P((0, -1.9, -2.3)), P((0, -2.4, -2.55)), P((0, -2.85, -2.3))], 3)
    f.add(Tube(chin, np.linspace(0.6 * hs, fp(0.28, 0.34) * hs, len(chin)).tolist()), k=0.2)  # chin jutting up toward the nose
    for sx in (-1, 1):  # wrinkle folds from nose to mouth
        f.add(Tube([P((sx * 0.45, -2.35, -0.95)), P((sx * 0.85, -2.2, -1.5)), P((sx * 0.9, -2.0, -2.05))],
                   [fp(0.11, 0.16) * hs] * 3), k=0.06)
    # ---- kerchief over the head, framing the face, knotted under the chin
    cloth = lambda X, Y, Z: 0.05 * nz(X * 2.2, Y * 2.2, Z * 2.2)  # noqa: E731
    f.add(Displace(Ellipsoid(P((0, 0.5, 0.45)), np.array([2.25, 2.55, 2.3]) * hs, Rh), cloth, 0.07), k=0.3)
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 1.8, -0.7, -0.9)), np.array([0.5, 1.45, 1.75]) * hs, Rh), k=0.4)  # sides
    f.add(Torus(P((0, -0.95, -0.25)), _n(fwd_h + up_h * 0.15), 2.15 * hs, fp(0.22, 0.3)), k=0.1)  # folded front edge
    for a in (-60, -30, 0, 30, 60):  # creases drawn back over the crown to the knot of the triangle
        ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
        cr = [P((sa * 2.1, -0.8, ca * 2.05 - 0.15)), P((sa * 2.3, 0.7, ca * 2.25)), P((sa * 1.6, 2.6, ca * 1.4 - 0.6))]
        f.add(Tube(cr, [fp(0.18, 0.28), fp(0.22, 0.3), fp(0.18, 0.28)]), k=0.15)
    f.add(Cone(P((0, 2.4, -0.2)), P((0, 3.1, -2.4)), 0.75 * hs, 0.3 * hs), k=0.3)  # the point down the back
    knot = P((0.2, -1.05, -3.0))
    f.add(Sphere(knot, 0.55 * hs), k=0.15)
    for sx in (-1, 1):  # the two ends of the knot under the chin
        f.add(Ellipsoid(knot + sd_h * sx * 0.55 * hs - up_h * 0.2 * hs, np.array([0.5, 0.25, 0.32]) * hs, Rh), k=0.1)
        tail = [knot + sd_h * sx * 0.35 * hs, knot + sd_h * sx * 0.75 * hs - up_h * 0.9 * hs + fwd_h * 0.2,
                knot + sd_h * sx * 0.9 * hs - up_h * 1.8 * hs + fwd_h * 0.15]
        f.add(Tube(tail, [fp(0.3, 0.36), fp(0.28, 0.34), fp(0.22, 0.32)]), k=0.12)
    for sx, j in ((-1, 0), (-1, 1), (1, 0), (1, 1)):  # lank wisps of hair escaping over the brow
        r0 = P((sx * (0.75 + 0.45 * j), -1.85, 0.95 - 0.1 * j))
        w = spline([r0, r0 + fwd_h * 0.35 - up_h * 0.35 + sd_h * sx * 0.2, r0 + fwd_h * 0.3 - up_h * (1.1 + 0.3 * j) + sd_h * sx * 0.45], 3)
        f.add(Tube(w, np.linspace(fp(0.16, 0.26), rf(fp(0.1, 0.22)), len(w)).tolist()), k=0.05)
    # ---- shawl over the shoulders, a knotted fringe, beads on the breast
    f.add(Displace(Ellipsoid(chest + up_c * 1.7, np.array([4.0, 2.7, 1.7]) * s, Rc), lambda X, Y, Z: 0.08 * nz(X, Y, Z), 0.1), k=0.6)
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        f.add(Cone(sh, sh + (el - sh) * 0.55, 1.3 * s, 1.05 * s), k=0.3)
    fringe = []
    for j in range(14):  # the shawl falls to a point down the back, shorter at the sides and front
        a = 2 * math.pi * j / 14 + 0.1
        d = Rc @ np.array([math.cos(a), math.sin(a), 0])
        back = max(0.0, math.sin(a))
        top = J["neck"] + d * 1.3 * s
        bot = chest + d * 3.1 * s - up_c * (0.8 + 2.6 * back ** 1.5 + rng.uniform(0, 0.4))
        f.add(Displace(Cone(top, bot, 0.72, 0.52), lambda X, Y, Z: 0.06 * nz(X, Y, Z), 0.08), k=0.5)
        fringe.append(bot)
    for q in fringe:
        side = _n(np.cross(up_c, q - chest))
        for t in (-0.25, 0.25):
            f.add(Cone(q + side * t - up_c * 0.2, q + side * t - up_c * 0.95, rf(fp(0.15, 0.25)), rf(fp(0.12, 0.22))), k=0.05)
        f.add(Sphere(q - up_c * 0.22, rf(fp(0.22, 0.3))), k=0.05)
    beads = []
    for j in range(11):  # a string of beads hanging on the breast, between the shawl's front edges
        t = j / 10
        a = math.radians(-150 + 120 * t)
        q0 = J["neck"] + Rc @ (np.array([math.cos(a) * 1.7, math.sin(a) * 1.2, 0]) * s) - up_c * (1.4 * math.sin(math.pi * t) + 0.5)
        q = f.surface_point(chest + up_c * 0.6, _n(q0 - (chest + up_c * 0.6)))
        if q is not None:
            beads.append(q)
            f.add(Sphere(q, rf(fp(0.26, 0.32))), k=0.04)
    # ---- right hand: the pestle swung up over her head
    hr, hl = J[("hand", -1)], J[("hand", 1)]
    pa = _n(np.array([-0.3, 0.55, 0.8]))
    b, d = fist_ops(hr, pa, np.array([-1.0, 0.2, 0.2]), s=0.92, rh=0.48)
    for op, q, k in b + d:
        f.apply(q, op, k)
    f.add(Cone(J[("wrist", -1)], hr, 0.55, 0.55), k=0.2)
    f.add(Cone(hr - pa * 2.0, hr + pa * 2.4, rh(0.48), rh(0.5)), k=0.05)  # handle
    f.add(Sphere(hr - pa * 2.0, rh(0.6)), k=0.08)  # rounded butt
    f.add(Displace(Cone(hr + pa * 2.4, hr + pa * 5.6, rh(0.52), 1.1), lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3), 0.06), k=0.3)
    f.add(Ellipsoid(hr + pa * 5.8, (1.2, 1.2, 1.2)), k=0.25)  # the worn grinding end
    # ---- left hand: the broom trailing behind, sweeping the trail
    root = np.array([6.3, 6.6, Z(4.0)])
    ba = _n(hl - root)
    b, d = fist_ops(hl, ba, np.array([1.0, -0.2, 0.3]), s=0.92, rh=0.45)
    for op, q, k in b + d:
        f.apply(q, op, k)
    f.add(Cone(J[("wrist", 1)], hl, 0.55, 0.55), k=0.2)
    top = hl + ba * 1.9
    hp = spline([top, hl, (hl + root) / 2 + np.array([0.25, -0.15, 0.1]), root], 4)  # a crooked handle
    f.add(Tube(hp, [rh(0.45)] * len(hp)), k=0.05)
    f.add(Sphere(top, rh(0.5)), k=0.05)
    for t in (0.4, 1.2):  # two withy bindings
        f.add(Torus(root - ba * t, ba, fp(0.75, 0.85), fp(0.2, 0.3)), k=0.05)
    f.add(Ellipsoid(root - ba * 1.6, (1.25, 1.25, 1.8), np.stack([_n(np.cross(ba, (0, 0, 1))), _n(np.cross(ba, np.cross(ba, (0, 0, 1)))), ba], 1)), k=0.3)
    for j in range(22):  # birch twigs splaying out over the ground, in two layers
        a = 2 * math.pi * j / 11 + rng.uniform(-0.15, 0.15) + (0.3 if j >= 11 else 0.0)
        side = _n(np.cross(ba, (0, 0, 1)))
        upv = _n(np.cross(side, ba))
        spread = side * math.cos(a) * 1.4 + upv * math.sin(a) * 0.5
        p0 = root - ba * (1.0 + 0.5 * (j >= 11)) + spread * 0.45
        p2 = np.array([root[0] + 1.0 + spread[0] * (1.6 + 0.5 * (j >= 11)), root[1] + 2.0 + spread[1] * 1.6 + rng.uniform(-0.3, 0.3), G + 0.15])
        p1 = (p0 + p2) / 2 + np.array([0, 0, 0.4])
        tw = spline([p0, p1, p2], 3)
        f.add(Tube(tw, np.linspace(fp(0.36, 0.5), rf(fp(0.24, 0.44)), len(tw)).tolist()), k=0.08)
    for j in range(4):  # swept dust where the twigs drag
        q = np.array([root[0] + 1.0 + (j - 1.5) * 1.0, root[1] + 2.4 + 0.3 * (j % 2), G])
        f.add(Ellipsoid(q, (0.8, 0.5, 0.3)), k=0.2)
    f.d -= config.fdm_pick(0.0, 0.1)  # FDM: the whole figure grows 0.1 mm
    HEAD_TOP = float(max(P((0, 0.5, 2.6))[2], (hr + pa * 5.8)[2] + 1.2) - H)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 3) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- the base: bone fence post with a skull, toadstools, chicken-leg footprints in mud
    gops = []
    crag = lambda X, Y, Z: 0.15 * nz(X * 1.3, Y * 1.3, Z * 1.3)  # noqa: E731
    # the post: a long bone lashed to a stake, a skull on top facing out toward the approach
    pc = np.array([-7.6, -3.4, G - 0.3])
    pt = pc + np.array([0.15, 0.1, 7.6])
    gops.append(("add", Displace(Ellipsoid(pc + np.array([0, 0, 0.2]), (1.7, 1.6, 0.6)), crag, 0.2), 0.4))  # heaped earth
    gops.append(("add", Displace(Cone(pc, pt, 0.95, 0.75), lambda X, Y, Z: 0.08 * nz(X * 3, Y * 3, Z * 0.5), 0.1), 0.1))  # stake
    for zz in (2.0, 5.4):  # rope lashings
        q = pc + (pt - pc) * (zz / 7.6)
        gops.append(("add", Torus(q, _n(pt - pc), 0.95, fp(0.2, 0.3)), 0.05))
        gops.append(("add", Torus(q + np.array([0, 0, 0.45]), _n(pt - pc), 0.92, fp(0.2, 0.3)), 0.05))
    fb, ft = pc + np.array([0.9, -0.55, 1.2]), pc + np.array([1.05, -0.45, 6.4])  # the lashed thigh bone
    gops.append(("add", Cone(fb, ft, 0.42, 0.42), 0.05))
    for e, sgn in ((fb, -1), (ft, 1)):
        gops.append(("add", Sphere(e + np.array([0.18, 0, 0]), 0.55), 0.1))
        gops.append(("add", Sphere(e + np.array([-0.25, 0, sgn * 0.15]), 0.48), 0.1))
    sk = pt + np.array([0, 0, 1.4])
    Ms = rot_matrix(-6, 0, -35)  # the skull turned out to face the approach (-Y, toward her right)
    Sk = lambda q: sk + Ms @ np.asarray(q, float)  # noqa: E731
    gops.append(("add", Ellipsoid(Sk((0, 0.25, 0.25)), (1.25, 1.45, 1.2), Ms), 0.0))  # cranium
    gops.append(("add", Ellipsoid(Sk((0, -0.75, -0.55)), (0.95, 0.7, 0.75), Ms), 0.35))  # face
    gops.append(("add", Ellipsoid(Sk((0, -0.85, -1.15)), (0.7, 0.5, 0.35), Ms), 0.2))  # upper jaw
    for sx in (-1, 1):
        gops.append(("add", Sphere(Sk((sx * 0.8, -0.85, -0.55)), 0.4), 0.15))  # cheekbones
        gops.append(("sub", Sphere(Sk((sx * 0.45, -1.4, -0.15)), 0.42), 0.08))  # the glowing sockets
    gops.append(("sub", Cone(Sk((0, -1.45, -0.55)), Sk((0, -1.35, -0.95)), 0.2, 0.12), 0.04))  # nasal opening
    for j in range(6):  # teeth
        x = -0.5 + 0.2 * j
        gops.append(("sub", Box(Sk((x + 0.1, -1.35, -1.25)), np.array([0.03, 0.3, 0.18]), 0.0, Ms), 0.02))
    gops.append(("add", Cone(pt - np.array([0, 0, 0.3]), Sk((0, 0.1, -0.6)), 0.6, 0.5), 0.15))  # skull spiked on the stake
    # toadstools at the foot of the post
    for (x, y, hg, r, ln) in ((-9.0, -0.4, 2.2, 1.1, (0.2, 0.1)), (-7.8, 0.9, 1.4, 0.8, (-0.1, 0.25)), (-5.6, -6.2, 1.6, 0.85, (0.3, -0.1))):
        _toadstool(gops, np.array([x, y, G - 0.2]), hg, r, ln, rf, fp)
    # a mud patch with two of the hut's three-toed chicken footprints, walking off toward her left front
    mc = np.array([5.0, -6.4, G - 0.1])
    gops.append(("add", Displace(Ellipsoid(mc, (4.4, 3.4, 0.5)), crag, 0.2), 0.5))
    for (x, y, yaw) in ((3.2, -7.4, 20), (6.6, -5.0, 35)):
        Mf = rot_matrix(0, 0, yaw)
        c = np.array([x, y, G + 0.4])
        gops.append(("sub", Sphere(c, 0.55), 0.1))  # the pad
        for ta in (-32, 0, 32):  # three forward toes with claw tips
            u = Mf @ np.array([math.sin(math.radians(ta)), -math.cos(math.radians(ta)), 0.0])
            ln = 2.4 if ta == 0 else 1.9
            gops.append(("sub", Cone(c, c + u * ln, 0.32, 0.2), 0.06))
            gops.append(("sub", Cone(c + u * ln, c + u * (ln + 0.5) - np.array([0, 0, 0.1]), 0.18, 0.06), 0.03))
        u = Mf @ np.array([0, 1.0, 0])
        gops.append(("sub", Cone(c, c + u * 1.0, 0.28, 0.16), 0.05))  # hind toe
    # a few stones and grass tufts
    for (x, y, r) in ((-2.4, -9.6, 0.9), (9.4, 1.4, 1.1), (-9.6, 4.6, 0.8), (1.8, 9.8, 0.9)):
        gops.append(("add", Displace(Ellipsoid(np.array([x, y, G + 0.2]), (r, r * 0.85, r * 0.6)), crag, 0.2), 0.15))
    for (cx, cy) in ((-3.8, 8.6), (9.6, -2.6), (-1.0, -8.4)):
        for _ in range(7):
            ang, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.5)
            p0 = np.array([cx + r * math.cos(ang), cy + r * math.sin(ang), G - 0.3])
            lean = math.radians(rng.uniform(15, 40))
            ln = rng.uniform(1.4, 2.2)
            dv = np.array([math.cos(ang) * math.sin(lean), math.sin(ang) * math.sin(lean), math.cos(lean)])
            gops.append(("add", Cone(p0, p0 + dv * ln, rf(fp(0.26, 0.42)), rf(fp(0.14, 0.32))), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    ground.d -= config.fdm_pick(0.0, 0.08)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the raised pestle above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baba_yaga.py",
#  "items": [
#   {"id": "detail:baba_yaga", "name": "Baba Yaga", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/baba_yaga.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "shadowfell"],
#     "features": ["bone fence", "chicken-leg footprints", "hooked nose", "iron teeth", "skull", "toadstools", "wart"],
#     "gear": ["beads", "broom", "kerchief", "mortar", "shawl"],
#     "origin": ["slavic"],
#     "pose": ["riding her mortar, pestle swung overhead, sweeping her tracks with a broom"],
#     "race": ["baba yaga"],
#     "role": ["forest witch"],
#     "weapons": ["pestle"]}}
#  ]}
# ///
