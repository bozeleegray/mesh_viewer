"""Fear gorta, Medium, 25 mm base: the "man of hunger" of Irish folklore, a phantom of famine who wanders
the roads and the fields in the shape of a starving old man, so thin his bones show through his skin, begging
alms from those he meets. Whoever shares food with him is rewarded with good fortune; whoever turns him away
is cursed with ill luck. Some tellings tie him to the féar gortach, the "hungry grass", a cursed patch of
ground (said to grow where a famine victim lies unburied) that strikes anyone who walks over it with sudden,
crippling hunger. Here he stands at the edge of a blighted potato field, stooped over a blackthorn stick,
holding out an empty hand for a crust.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops` without its face
details), wasted to skin and bone: the back bowed, the head thrust forward on a stringy neck.
- Face: a skull under the skin: deep sockets with staring eyes, hollow temples and cheeks, sharp cheekbones,
  a long thin nose, the mouth hanging open on a few long teeth, big ears standing out from the shrunken head.
  A bald crown with a few lank strands round the back and sides, and a thin straggling beard.
- Body: a torn shirt hanging open on a sunken chest with every rib standing out and a hollow belly; a long,
  tattered frieze coat, out at the elbows, its skirt in rags to the knees, tied at the waist with a hank of
  rope; stringy neck tendons and a jutting collarbone.
- Limbs: stick-thin bare shins with knobbed knees below the coat's rags, bony bare feet; the coat sleeves
  torn off short, the forearms bare and bony.
- Hands: long and skeletal (`ghoul._hand`, short nails). The left is held out, palm up, begging; the right
  is clamped on the knob of a knotted blackthorn stick planted in front of him.

Base (earth): the lazy-bed ridges of a blighted potato field running across the base behind him, the
haulms withered and collapsed, rotten potatoes turned up in the furrow; tufts of the hungry grass at his
feet; an empty, overturned wicker basket (a skib) and a field stone.

FDM: thicker ribs, fingers, stick thorns, hair strands, haulms, grass blades and rag ends.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Dress, Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Fear Gorta", "diam": 25.0, "size": "M", "height": 26.0, "color": (128, 118, 100)}
TAGS = {"category": "monster", "race": "fear gorta", "creature_type": "undead", "role": "famine phantom",
        "weapons": ["blackthorn stick"], "gear": ["blackthorn stick", "frieze coat", "rope belt", "basket"],
        "armor": "none",
        "features": ["emaciated", "ribs", "skull face", "beggar", "bald", "thin beard", "bare feet",
                     "potato blight", "lazy beds", "hungry grass", "basket"],
        "pose": "stooped over a blackthorn stick, holding out an empty hand to beg"}
HEAD_TOP = None

STICK_FOOT = np.array([-4.3, -5.0])  # the stick on the ground (x, y)
BASKET = np.array([6.4, -3.2])       # the overturned skib
STONE = np.array([-6.8, -1.2])


def _lump(f, c, r, nz, k=0.15, flat=0.75):
    """A rough lump: a clod, a potato or a stone."""
    f.add(Displace(Ellipsoid(np.asarray(c, float), (r, r * 0.8, r * flat)), lambda X, Y, Z: 0.13 * r * nz(X * 2.0, Y * 2.0, Z * 2.0),
                   0.2 * r), k=k)


def build(seed=1909):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    h = config.vox(config.fdm_pick(0.1, 0.11))
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(0.7, seed)
    hand_beg = np.array([3.0, -6.4, Z(15.4)])
    stick_top = np.array([-3.9, -4.4, Z(15.2)])
    pose = dict(scale=1.0, pelvis=(0.0, 1.0, Z(13.3)), pelvis_rot=(6, 0, 4), chest_rot=(24, 0, 2),
                head_rot=(-28, 0, -6), head_scale=1.08, span_mul=0.92,
                ankle={-1: (-1.5, -0.4, Z(1.3)), 1: (1.4, 1.1, Z(1.3))},
                knee_pole={-1: (-0.2, -1.0, 0.0), 1: (0.25, -1.0, 0.0)},
                hand={1: tuple(hand_beg), -1: tuple(stick_top + np.array([0.0, 0.0, -0.9]))},
                elbow_pole={1: (1.0, 0.4, -0.7), -1: (-1.0, 0.6, -0.4)},
                toe={-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)})
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(29.0)), h)
    ops = torso_ops(J, belly=0.0, chest_mul=0.82)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.78, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.62)
    hb, _hd, P = head_ops(J, ears=False, hair=None, jaw=0.78)  # his own face below
    ops += hb
    f.apply_ops(ops)
    Rh, hs = J["Rh"], J["hs"]
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    up_c, fwd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    # ---- the skull under the skin
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.6, -2.28, -0.02)), 0.46 * hs), k=0.14)  # deep sockets
        f.add(Sphere(P((sx * 0.6, -1.96, -0.06)), 0.27 * hs), k=0.04)  # staring eyes
        f.add(Ellipsoid(P((sx * 0.6, -2.0, 0.2)), np.array([0.34, 0.18, 0.15]) * hs, Rh), k=0.05)  # thin lids, raised
        f.sub(Sphere(P((sx * 1.28, -1.72, -1.0)), 0.55 * hs), k=0.2)  # hollow cheeks
        f.sub(Sphere(P((sx * 1.8, -0.75, 0.5)), 0.46 * hs), k=0.2)  # hollow temples
        f.add(Ellipsoid(P((sx * 1.02, -1.82, -0.35)), np.array([0.46, 0.38, 0.3]) * hs, Rh), k=0.08)  # jutting cheekbones
        # big ears standing out from the shrunken head
        e0 = P((sx * 1.88, 0.2, -0.35))
        Me = Rh @ rot_matrix(0, 0, -sx * 32)
        f.add(Ellipsoid(e0 + Rh @ np.array([sx * 0.15, 0, 0]) * hs, np.array([fp(0.36, 0.48), 0.62, 0.95]) * hs, Me), k=0.1)
        if not config.FDM:
            f.sub(Sphere(e0 + Rh @ np.array([sx * 0.62, -0.12, 0.0]) * hs, 0.26 * hs), k=0.06)  # ear hollow
    f.add(Ellipsoid(P((0, -1.98, 0.48)), np.array([1.35, 0.4, 0.32]) * hs, Rh), k=0.25)  # brow ridge over the sockets
    nose = spline([P((0, -2.2, 0.2)), P((0, -2.62, -0.35)), P((0, -2.72, -0.85)), P((0, -2.45, -1.0))], 3)
    f.add(Tube(nose, np.linspace(0.24 * hs, rf(0.17), len(nose)).tolist()), k=0.1)  # long thin nose
    f.sub(Ellipsoid(P((0, -2.1, -1.75)), np.array([0.5, 0.35, 0.36]) * hs, Rh), k=0.08)  # the mouth hanging open
    f.add(Tube([P((-0.6, -2.0, -1.42)), P((0, -2.22, -1.38)), P((0.6, -2.0, -1.42))], [rf(0.12 * hs)] * 3), k=0.05)  # thin lip
    for sx in (-0.28, 0.0, 0.3):  # a few long teeth left in the upper jaw
        b = P((sx, -2.12, -1.45))
        f.add(Cone(b, b - up_h * 0.42 * hs, rf(0.1 * hs), rf(0.07)), k=0.02)
    for sx in (-1, 1):  # cheek-to-jaw hollows
        f.sub(Sphere(P((sx * 1.0, -1.35, -1.95)), 0.36 * hs), k=0.15)
    # ---- bald crown; a few lank strands round the back and sides
    lank = lambda X, Y, Z: 0.05 * nz(X * 3.0, Y * 3.0, Z * 3.0)  # noqa: E731
    for j in range(9):
        a = math.radians(-115 + 230 * j / 8)
        r0 = P((1.95 * math.sin(a), 0.3 + 2.0 * math.cos(a), -0.15))
        out = _n(r0 - J["head"])
        out[2] = 0.0
        ln = 2.6 + rng.uniform(-0.4, 0.7)
        Q = spline([r0, r0 + out * 0.35 - up_h * 0.8, r0 + out * 0.55 - up_h * ln], 2)
        f.add(Displace(Tube(Q, np.linspace(fp(0.3, 0.56), rf(fp(0.16, 0.5)), len(Q)).tolist()), lank, 0.05), k=0.1)
    # ---- thin straggling beard
    for j in range(7):
        a = -1.0 + 2.0 * j / 6
        r0 = P((a * 1.05, -1.55 + 0.4 * abs(a), -1.95 + 0.25 * abs(a)))
        end = P((a * 0.8, -1.85, -3.4 - rng.uniform(0, 0.8) - 0.5 * (1 - abs(a))))
        Q = spline([r0, (r0 + end) / 2 + fwd_h * 0.15, end], 3)
        f.add(Displace(Tube(Q, np.linspace(fp(0.25, 0.54), rf(fp(0.13, 0.5)), len(Q)).tolist()), lank, 0.04), k=0.08)
    # ---- stringy neck: two tendons and a jutting collarbone
    nk = J["neck"]
    for sx in (-1, 1):
        a0 = P((sx * 1.25, -0.2, -1.6))
        a1 = Pc((sx * 0.45, -1.7, 2.1))
        f.add(Cone(a0, a1, fp(0.32, 0.45), fp(0.28, 0.42)), k=0.15)
        c0, c1 = Pc((sx * 0.4, -1.85, 2.0)), Pc((sx * 3.4, -0.9, 2.45))
        f.add(Cone(c0, c1, fp(0.32, 0.45), fp(0.3, 0.45)), k=0.12)  # collarbone
        f.sub(Sphere(Pc((sx * 1.9, -1.75, 1.7)), 0.55 * s), k=0.2)  # hollow above the collarbone
    # ---- the sunken chest: ribs standing out through the open shirt, a hollow belly
    f.sub(Ellipsoid(Pp((0, -2.1, 2.5)), np.array([1.9, fp(0.8, 0.6), 1.5]) * s, Rp), k=0.6)  # hollow belly
    for i in range(6):  # ribs: arcs round the front of the ribcage, sloping down from the sternum
        zc = 1.35 - 0.62 * i
        rx = 2.55 + 0.25 * math.sin(i * 0.6)
        for sx in (-1, 1):
            Q = [Pc((sx * rx * math.sin(a), -2.05 * math.cos(a) - 0.1, zc - 0.55 * a)) for a in np.linspace(0.2, 1.35, 7)]
            f.add(Tube(Q, [fp(0.3, 0.52)] * len(Q)), k=0.12)
    f.add(Cone(Pc((0, -2.0, 1.6)), Pc((0, -2.0, -1.4)), fp(0.32, 0.42), fp(0.3, 0.4)), k=0.15)  # sternum
    # the torn shirt: two hanging panels at the sides of the chest, a ragged hem over the hips
    for sx in (-1, 1):
        Q = [Pc((sx * 2.55, -1.7, 2.2)), Pc((sx * 2.95, -1.3, 0.0)), Pp((sx * 2.75, -1.6, 1.6)), Pp((sx * 2.6, -1.7, 0.2))]
        f.add(Tube(spline(Q, 3), [0.75 * s] * len(spline(Q, 3))), k=0.4)
    # ---- the frieze coat: over the shoulders and back, sleeves torn off at the elbow, skirt in rags to the knees
    chest = J["chest"]
    f.add(Ellipsoid(chest + up_c * 1.5 + Rc @ np.array([0, 0.75, 0]) * s, np.array([3.9, 2.4, 2.4]) * s, Rc), k=0.7)
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        f.add(Cone(sh, el + (sh - el) * 0.1, 1.22 * s, 0.98 * s), k=0.3)  # sleeve
        for j in range(4):  # ragged sleeve end at the elbow
            ang = 2 * math.pi * j / 4 + 0.4 * sx
            d = _n(el - sh)
            e1 = _n(np.cross(d, (0, 0, 1.0)))
            e2 = np.cross(e1, d)
            q = el + (sh - el) * 0.12 + (e1 * math.cos(ang) + e2 * math.sin(ang)) * 0.85 * s
            f.add(Cone(q, q + d * fp(0.7, 0.9) + np.array([0, 0, -0.35]), fp(0.36, 0.56), fp(0.3, 0.52)), k=0.12)
        # lapels: the coat front hanging open from the shoulders down past the shirt
        Q = spline([Pc((sx * 2.0, -1.4, 2.6)), Pc((sx * 3.1, -1.05, 0.3)), Pp((sx * 3.15, -1.25, 1.3)), Pp((sx * 3.25, -1.0, -0.6))], 3)
        f.add(Tube(Q, np.linspace(0.6, 0.85, len(Q)) * s), k=0.35)
    pel = J["pelvis"]
    f.add(Dress((pel[0], pel[1] + 0.35, 0), 3.15, 2.55, pel[2] + 1.0, Z(6.6), flare=0.17, folds=(0.3, 11), hem_amp=0.35,
                bead=fp(0.36, 0.45), ragged=fp(0.4, 0.2), seed=seed, back_bulge=0.4), k=0.5)
    f.add(Ellipsoid(np.array([pel[0], pel[1] + 0.4, Z(6.7)]), (2.8, 2.4, 0.9)), k=0.3)  # solid under the hem, between the legs
    for j in range(11):  # rags hanging from the hem
        a = math.radians(-160 + 320 * j / 10 + rng.uniform(-7, 7))
        rr = 3.15 + 0.17 * (pel[2] + 1.0 - Z(6.6))
        q = np.array([pel[0] + math.sin(a) * rr * 0.95, pel[1] + 0.35 - math.cos(a) * rr * 0.8, Z(6.9)])
        f.add(Cone(q, q + np.array([math.sin(a) * 0.35, -math.cos(a) * 0.3, -fp(1.1, 1.0) - rng.uniform(0, 0.6)]), fp(0.4, 0.64),
                   fp(0.3, 0.58)), k=0.1)
    # the coat's back: from the shoulders down over the back to the skirt
    f.add(Ellipsoid(Pc((0, 0.95, 0.4)), np.array([3.5, 1.95, 3.1]) * s, Rc), k=0.6)
    f.add(Ellipsoid(Pp((0, 0.85, 2.1)), np.array([3.15, 1.95, 2.4]) * s, Rp), k=0.6)
    for sx in (-1, 1):  # the sides, down from the armpits
        f.add(Ellipsoid(Pc((sx * 2.75, 0.2, -0.6)), np.array([0.9, 1.6, 2.6]) * s, Rc), k=0.5)
    for (px, pz, a) in ((1.4, 0.4, 12), (-1.3, -1.8, -20)):  # patches sewn over the tears
        q = Pc((px, 2.75, pz))
        f.add(Ellipsoid(q, np.array([0.85, fp(0.3, 0.5), 0.7]) * s, Rc @ rot_matrix(0, a, 0)), k=fp(0.05, 0.2))
        if not config.FDM:
            for d in (-1, 1):  # stitch line
                f.sub(Sphere(q + Rc @ np.array([d * 0.7, 0.25, 0]) * s, 0.1), k=0.03)
    for j in range(5):  # long folds down the back
        x = -2.0 + j
        Q = [Pc((x, 2.0 - 0.1 * abs(x), 1.4)), Pc((x * 1.05, 2.05, -1.0)), Pp((x * 1.0, 2.15, 1.6))]
        f.add(Tube(spline(Q, 3), [0.42 * s] * len(spline(Q, 3))), k=0.4)
    # the rope belt: a hank of rope round the waist, knotted, the ends hanging
    bc = Pp((0, 0.3, 1.6))
    bn = Rp @ np.array([0, 0.12, 1.0])
    f.add(Torus(bc, bn, 2.85, fp(0.34, 0.45)), k=0.25)
    kn = Pp((1.3, -2.55, 1.55))
    f.add(Sphere(kn, fp(0.5, 0.7)), k=0.06)
    for dx in (0.0, 0.45):
        f.add(Tube(spline([kn, kn + np.array([dx, -0.25, -1.3]), kn + np.array([dx + 0.15, -0.1, -2.6])], 2),
                   [fp(0.3, 0.56)] * 7), k=0.05)
    # ---- knobbed knees and bony bare feet
    for sx in (-1, 1):
        knee, an = J[("knee", sx)], J[("ankle", sx)]
        f.add(Sphere(knee + _n(J[("toe", sx)]) * 0.45, 0.82 * s), k=0.2)  # knee cap
        f.add(Cone(knee, an, 0.55 * s, 0.4 * s), k=0.15)  # shin bone
        fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        sd = np.cross(fw, (0, 0, 1.0))
        Mf = np.stack([sd, fw, np.array([0, 0, 1.0])], 1)
        f.add(Sphere(an, 0.58 * s), k=0.12)  # ankle knob
        f.add(Ellipsoid(np.array([an[0], an[1], G + 0.4]) + fw * 0.9, (0.78, 1.9, 0.48), Mf), k=0.35)  # foot
        f.add(Ellipsoid(np.array([an[0], an[1], G + 0.55]) - fw * 0.35, (0.6, 0.6, 0.6), Mf), k=0.25)  # heel
        for t, l in ((-0.5, 0.75), (-0.17, 0.65), (0.15, 0.6), (0.45, 0.5)):  # long bony toes
            b = np.array([an[0], an[1], G + 0.3]) + fw * 2.25 + sd * t * 1.2 * sx
            f.add(Cone(b, b + fw * l, fp(0.32, 0.4), fp(0.3, 0.38)), k=0.08)
        for t in (-0.3, 0.0, 0.3):  # tendons over the instep
            f.add(Cone(an + sd * t * sx - fw * 0.1, np.array([an[0], an[1], G + 0.55]) + fw * 2.1 + sd * t * 1.2 * sx,
                       fp(0.2, 0.3), fp(0.18, 0.28)), k=0.08)
    # ---- arms: bony bare forearms, the begging hand palm up, the right hand on the stick
    for side in (-1, 1):
        f.add(Cone(J[("elbow", side)], J[("wrist", side)], 0.5 * s, fp(0.36, 0.5)), k=0.15)
        f.add(Sphere(J[("elbow", side)], 0.62 * s), k=0.12)  # sharp elbow
    hops = OpList()
    wr = J[("wrist", 1)]
    fw = _n((J[("hand", 1)] - J[("elbow", 1)]) * np.array([1, 1, 0.25]))
    _hand(hops, wr, fw, np.array([0.1, 0.0, 1.0]), s=1.1, spread=12.0, curl=16.0, talon=fp(0.55, 0.75), thumb_curl=8.0)
    for op, q, k in hops.ops:
        f.apply(q, op, k)
    # the blackthorn stick, knobbed and knotted, planted in front of him
    sb = np.array([STICK_FOOT[0], STICK_FOOT[1], G - 0.3])
    sax = _n(stick_top - sb)
    Q = spline([sb, sb + (stick_top - sb) * 0.35 + np.array([0.2, 0.1, 0]), sb + (stick_top - sb) * 0.7 + np.array([-0.15, 0, 0]),
                stick_top], 4)
    f.add(Displace(Tube(Q, np.linspace(fp(0.42, 0.62), fp(0.5, 0.66), len(Q)).tolist()),
                   lambda X, Y, Z: 0.04 * nz(X * 4, Y * 4, Z * 4), 0.05), k=0.05)
    for t in (0.18, 0.33, 0.5, 0.64, 0.8):  # knots and snapped-off thorn stubs
        q = sb + (stick_top - sb) * t
        d = _n(np.cross(sax, rng.normal(size=3)))
        f.add(Sphere(q + d * 0.25, fp(0.4, 0.5)), k=0.1)
        f.add(Cone(q + d * 0.3, q + d * fp(0.8, 0.95) + sax * 0.2, fp(0.22, 0.55), rf(fp(0.08, 0.28))), k=0.04)
    f.add(Ellipsoid(stick_top + sax * 0.6, (0.95, 0.85, 0.75)), k=0.15)  # the knob
    body, det = fist_ops(stick_top - sax * 0.5, sax, Rc @ np.array([-1.0, -0.3, 0.2]), s=0.95, rh=0.5)
    f.apply_ops(body + det)
    # tendons on the back of the gripping hand into the forearm
    HEAD_TOP = float(P((0, 0.25, 2.3))[2] - H)
    # ---- the lazy beds: potato ridges across the back of the base, haulms withered and fallen
    for yr, x0, x1 in ((6.2, -9.0, 9.0), (2.4, 4.0, 9.6)):
        pts_ = [np.array([x, yr + 0.35 * math.sin(x * 0.4), G - 0.3]) for x in np.linspace(x0, x1, 9)]
        Qr = spline(pts_, 3)
        f.add(Displace(Tube(Qr, [1.7] * len(Qr)), lambda X, Y, Z: 0.22 * nz(X * 1.4, Y * 1.4, Z * 1.4), 0.3), k=0.6)
        for x in np.linspace(x0 + 1.0, x1 - 1.0, 5 if yr > 5 else 3):  # a withered haulm every so often
            b = np.array([x + rng.uniform(-0.4, 0.4), yr + 0.35 * math.sin(x * 0.4), G + 1.15])
            for _ in range(3):
                ang = rng.uniform(0, 2 * math.pi)
                d = np.array([math.cos(ang), math.sin(ang), 0.0])
                if np.hypot(*(b + d * 3.0)[:2]) > R_top - 0.8:
                    d = -d  # keep the haulm off the rim, where the clip would leave slivers
                Qh = spline([b, b + d * 0.6 + np.array([0, 0, 1.1]), b + d * 1.7 + np.array([0, 0, 0.9]), b + d * 2.4 + np.array([0, 0, 0.15])], 3)
                f.add(Tube(Qh, np.linspace(fp(0.38, 0.5), fp(0.36, 0.46), len(Qh)).tolist()), k=0.06)
                e = Qh[-1]
                f.add(Ellipsoid(e + np.array([0, 0, 0.1]), (fp(0.6, 0.7), fp(0.45, 0.55), fp(0.36, 0.46)), rot_matrix(0, 0, math.degrees(ang))), k=0.08)  # shrivelled leaf
    for (px, py) in ((-3.8, 3.6), (-1.2, 4.0), (6.6, 0.4), (3.4, 4.0)):  # rotten potatoes turned up in the furrow
        _lump(f, (px, py, H + 0.05), rng.uniform(0.55, 0.75), nz, k=0.1, flat=0.7)
        if not config.FDM:
            f.sub(Sphere(np.array([px + 0.2, py - 0.2, G + 0.85]), 0.22), k=0.05)  # rot hole
    # ---- tufts of the hungry grass at his feet
    for (gx, gy) in ((2.8, -2.4), (-0.4, -6.4), (-6.2, -4.4), (5.2, -6.2), (-2.6, 1.6)):
        f.add(Displace(Ellipsoid(np.array([gx, gy, H]), (1.1, 1.0, 0.45)), lambda X, Y, Z: 0.1 * nz(X * 2, Y * 2, Z * 2), 0.12), k=0.2)
        for _ in range(config.fdm_pick(7, 5)):
            ang = rng.uniform(0, 2 * math.pi)
            lean = np.array([math.cos(ang), math.sin(ang), 0.0])
            b = np.array([gx, gy, H + 0.2]) + lean * rng.uniform(0, 0.35)
            tip = b + lean * rng.uniform(0.5, 1.0) + np.array([0, 0, rng.uniform(1.3, 2.0)])
            f.add(Cone(b, tip, fp(0.34, 0.5), rf(fp(0.06, 0.26))), k=0.06)
    # ---- the overturned skib: a shallow wicker basket upside down, and a field stone
    bc0 = np.array([BASKET[0], BASKET[1], G - 0.2])
    f.add(Ellipsoid(bc0, (2.2, 2.0, 1.5)), k=0.2)
    if not config.FDM:  # weave
        for j in range(4):
            f.sub(Torus(bc0 + np.array([0, 0, 0.3 + 0.3 * j]), (0, 0, 1.0), math.sqrt(max(0.2, 1 - ((0.3 + 0.3 * j) / 1.5) ** 2)) * 2.1, 0.08), k=0.03)
        for j in range(10):
            a = 2 * math.pi * j / 10
            f.sub(Cone(bc0 + np.array([2.15 * math.cos(a), 1.95 * math.sin(a), 0.1]), bc0 + np.array([0, 0, 1.55]), 0.07), k=0.03)
    f.add(Torus(bc0 + np.array([0, 0, 0.15]), (0, 0, 1.0), 2.15, fp(0.3, 0.4)), k=0.05)  # rim
    _lump(f, (STONE[0], STONE[1], H - 0.1), 1.25, nz, k=0.2, flat=0.6)
    # ---- clip to the base
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts if p.volume() < 100])
        keep = [q for q in parts if q.volume() > 1.0 and q.bounding_box()[2] < H]  # pieces standing on the base
        m = keep[0]
        for q in keep[1:]:
            m = m + q
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fear_gorta.py",
#  "items": [
#   {"id": "detail:fear_gorta", "name": "Fear Gorta", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/fear_gorta.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "hills", "shadowfell", "urban"],
#     "features": ["bald", "bare feet", "basket", "beggar", "emaciated", "hungry grass", "lazy beds", "potato blight", "ribs", "skull face", "thin beard"],
#     "gear": ["basket", "blackthorn stick", "frieze coat", "rope belt"],
#     "origin": ["irish"],
#     "pose": ["stooped over a blackthorn stick, holding out an empty hand to beg"],
#     "race": ["fear gorta"],
#     "role": ["famine phantom"],
#     "weapons": ["blackthorn stick"]}}
#  ]}
# ///
