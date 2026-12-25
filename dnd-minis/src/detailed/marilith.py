"""Marilith, Large, 50 mm base: a general of the Abyss, a six-armed demon whose armoured upper body
rises from the coils of a great serpent tail, every hand gripping a curved blade, the arms fanned out in
a whirling guard round it, its horned, crowned head held high.

Body: the serpent tail is coiled on the ground (a tapering tube along a wider spiral of 520 degrees) and
rears into the waist, the hips flaring into it; the torso on the human kit (`human.solve_pose`,
`torso_ops`, `arm_ops`, `head_ops`) scaled to Large, with two extra pairs of arms set below the first,
each solved with `human.two_bone`, all six with deltoid, biceps and forearm masses. Armour: a shaped
cuirass with breast cups, bead filigree, a central keel with a sunburst boss and a rolled lower rim;
a gorget with a lower lame over the collarbones; three riveted faulds over the hips where the scales
begin; pauldrons on the top pair of shoulders; bracers. Head: a stern, regal face (level heavy brows
drawn down at the centre, heavy lids over narrowed eyes, high cheekbones, a straight nose, a mouth set
in a hard line, a pointed chin), swept-back horns, a crown of nine spikes with jewels at their feet,
filigree arcs and a central gem over a lower circlet, long hair streaming back. Weapons: six crisp
scimitars (`_scimitar`: a curved blade with a thick spine bevelled toward the edge and a clipped point,
a crossguard with down-turned quillons, a grip and a pommel) in a whirling fan: one raised overhead
leaning in, one raised leaning out, one cocked back, one thrust at the viewer, one low guard forward,
one cutting down and out. Tail: overlapping scale rows over its back and flanks, belly scutes and a
ridge of fin spines.

Base (rocky): battlefield debris: a shattered shield, a snapped spear and a sword stuck in the ground,
four arrows, a dented helm, a fallen banner with its torn cloth, a skull and bones.

Engraved HP 189 (SRD 5.1 Marilith).

Conventions: millimetres, Z up, the marilith faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, solve_pose, torso_ops, two_bone
from detailed.mummy import Band
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Marilith", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 70, 80)}
TAGS = {"category": "monster", "race": "marilith", "creature_type": "fiend", "role": "general",
        "weapons": ["six scimitars", "tail"], "gear": ["scimitars", "breastplate", "gorget", "faulds", "crown"], "armor": "plate",
        "features": ["six arms", "serpent tail", "horns", "crown"], "pose": "arms fanned in a whirling guard"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _scimitar(hd, bdir, edge, L, W):
    """Crisp curved scimitar gripped at hd: a flat blade (rounded-box segments) widening toward a clipped
    point and curving back toward its spine, a crossguard with down-turned quillons, a grip and a pommel.
    edge: the side the cutting edge faces (the blade curves away from it)."""
    ax = _n(bdir)
    e = _n(np.asarray(edge, float) - ax * (np.asarray(edge, float) @ ax))
    nrm = np.cross(ax, e)
    T = config.fdm_pick(0.4, 0.56)
    bev = config.fdm_pick(0.3, 0.1)  # how much the blade thins toward its edge
    base = hd + ax * 1.7

    def fn(X, Y, Z_):
        dx, dy, dz = X - base[0], Y - base[1], Z_ - base[2]
        a = dx * ax[0] + dy * ax[1] + dz * ax[2]
        b = dx * e[0] + dy * e[1] + dz * e[2]
        c = dx * nrm[0] + dy * nrm[1] + dz * nrm[2]
        ac = np.clip(a, 0.0, L)
        back = -0.32 * ac * ac / L - W * 0.45 + np.where(ac > 0.86 * L, (ac - 0.86 * L) / (0.14 * L) * W * 0.55, 0.0)  # clipped back near the point
        wid = np.where(ac < 0.8 * L, W * (0.85 + 0.44 * ac / L), W * 1.2 * np.clip(1.0 - (ac - 0.8 * L) / (0.2 * L), 0.0, 1.0))
        u = np.clip((b - back) / np.maximum(wid, 1e-3), 0.0, 1.0)
        d2 = np.maximum(np.maximum(back - b, b - (back + wid)), np.maximum(-a, a - L))
        d3 = np.abs(c) - T * (1.0 - bev * u)  # thick spine, bevelled toward the edge
        return np.maximum(d2, d3) / 1.2
    ext = L + W + 2.0
    ops = [("add", Func(fn, base - ext, base + ext), 0.0)]
    tip = base + ax * L + e * (-0.32 * L + 0.1 * W)
    ops.append(("add", Box(hd + ax * 1.35, (W * 1.25, 0.42, 0.32), 0.12, np.stack([e, nrm, ax], 1)), 0.05))  # crossguard
    for sg in (-1, 1):
        q = hd + ax * 1.35 + e * sg * W * 1.25
        ops.append(("add", Cone(q, q - ax * 0.7 + e * sg * 0.15, 0.36, config.r_feature(0.3)), 0.05))  # quillons
    ops.append(("add", Cone(hd - ax * 1.4, hd + ax * 1.3, config.r_haft(0.5), config.r_haft(0.5)), 0.0))  # grip
    ops.append(("add", Sphere(hd - ax * 1.75, 0.72), 0.1))  # pommel
    ops.append(("add", Cone(hd - ax * 2.3, hd - ax * 3.0, 0.4, config.r_feature(0.3)), 0.05))
    return ops, tip


def build(seed=1899):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    pose = {"scale": 1.55, "pelvis": (0.0, 1.0, Z(16.0)), "pelvis_rot": (4, 0, 0), "chest_rot": (2, 0, 6),
            "head_rot": (-4, 0, -6), "span_mul": 1.0, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 1.0, Z(4.0)), 1: (2.0, 1.0, Z(4.0))},
            "hand": {-1: (-12.0, -4.0, Z(40.0)), 1: (12.0, -5.0, Z(41.0))},
            "elbow_pole": {-1: (-0.6, 0.6, -0.6), 1: (0.6, 0.6, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.4, chest_mul=1.0)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.95, bare_forearm=True)
    # ---- the serpent tail rearing into the waist and coiling on the ground
    rise = [Pp((0, 0.2, -0.4)), Pp((0, 1.0, -4.0)), np.array([0.0, 6.0, Z(3.0)]), np.array([0.0, 7.0, Z(2.6)])]
    pts = [_cubic(rise, t) for t in np.linspace(0, 1, 14)]
    rads = [3.2 * s * 0.85 * (1 - 0.2 * t) for t in np.linspace(0, 1, 14)]
    for i in range(1, 81):
        u = i / 80
        th = math.radians(90 + 520 * u)
        r = 7.0 + 12.5 * u
        rt = rads[13] * (1 - u) + 0.6 * u
        pts.append(np.array([r * math.cos(th), r * math.sin(th), Z(rt * 0.9)]))
        rads.append(rt)
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), 0.6 if i < 14 else 0.35))
    ops.append(("add", Ellipsoid(Pp((0, 0.3, -0.9)), np.array([3.0, 2.5, 2.4]) * s, J["Rp"]), 1.2))  # hips flaring into the tail
    # ---- two extra pairs of arms below the first, each gripping a scimitar
    arms = []
    for sx in (-1, 1):
        arms.append((J[("sh", sx)], J[("elbow", sx)], J[("hand", sx)], sx, 0))
        mids = {-1: (-13.0, -3.0, Z(33.0)), 1: (11.0, -8.5, Z(27.0))}
        lows = {-1: (-9.5, -10.5, Z(19.0)), 1: (11.5, -5.0, Z(18.0))}
        for row, (dz, tgt) in enumerate(((-2.6, mids[sx]), (-5.0, lows[sx]))):
            sh = Pc((sx * 3.3, 0.2, 2.35 + dz))
            el, hd = two_bone(sh, np.array(tgt), 5.4 * s, 5.4 * s, (sx * 0.6, 0.7, -0.5))
            ops += [("add", Sphere(sh, 1.25 * s), 0.6), ("add", Cone(sh, el, 1.0 * s, 0.82 * s), 0.4), ("add", Sphere(el, 0.8 * s), 0.3),
                    ("add", Cone(el, hd, 0.8 * s, 0.6 * s), 0.3)]
            arms.append((sh, el, hd, sx, row + 1))
    blades = []
    det = []
    TIPS = []
    # a whirling fan: each blade at its own angle (raised overhead, cocked back, thrust forward, low guard, cutting down)
    bdirs = {(-1, 0): (0.3, 0.3, 1.0), (1, 0): (0.45, -0.1, 1.0), (-1, 1): (-0.55, 0.65, 0.55), (1, 1): (0.05, -1.0, 0.25),
             (-1, 2): (0.25, -1.0, -0.35), (1, 2): (0.9, -0.1, -0.45)}
    edges = {(-1, 0): (-1.0, 0, 0), (1, 0): (1.0, 0, 0), (-1, 1): (0, 0, 1.0), (1, 1): (0, 0, -1.0), (-1, 2): (0, 0, -1.0), (1, 2): (0, -1.0, 0)}
    for sh, el, hd, sx, row in arms:
        bdir = _n(np.array(bdirs[(sx, row)]))
        fb, fd = fist_ops(hd, bdir, _n(np.cross(bdir, edges[(sx, row)]) + bdir * 0.01), s=1.5, rh=config.r_haft(0.5))
        ops += fb
        det += fd
        bo, tip = _scimitar(hd, bdir, edges[(sx, row)], 10.0 - 1.2 * row, 1.3)
        blades += bo
        TIPS.append(tip)
        # muscle: deltoid, biceps, forearm
        a1, a2 = _n(el - sh), _n(hd - el)
        det.append(("add", Ellipsoid(sh + (el - sh) * 0.5, np.array([1.1, 1.1, 2.2]) * s * 0.7, np.stack([frame(a1)[0], frame(a1)[1], a1], 1)), 0.6))
        det.append(("add", Ellipsoid(el + (hd - el) * 0.3, np.array([0.95, 0.95, 1.8]) * s * 0.7, np.stack([frame(a2)[0], frame(a2)[1], a2], 1)), 0.5))
    hb, hd_, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    det += hd_
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(58.0)), h)
    f.apply_ops(ops + blades)
    for op, p, k in det:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- head: pointed chin, swept-back horns, spiked crown, streaming hair
    f.add(E((0, -1.8, -2.1), (0.5, 0.5, 0.5)), k=0.3)
    for sx in (-1, 1):  # a stern, regal face: level heavy brows drawn down at the centre, high cheekbones, a set mouth
        f.add(Cone(P((sx * 1.15, -1.75, 0.55)), P((sx * 0.2, -2.0, 0.38)), rf(0.22), rf(0.2)), k=0.12)
        f.add(E((sx * 0.95, -1.55, -0.45), (0.45, 0.3, 0.3)), k=0.25)
        f.add(E((sx * 0.55, -1.98, 0.12), (0.34, 0.12, 0.08)), k=0.04)  # heavy upper lids over narrowed eyes
    f.add(Cone(P((0, -2.0, 0.35)), P((0, -2.35, -0.55)), rf(0.2), rf(0.24)), k=0.12)  # a straight nose
    f.sub(Cone(P((-0.42, -2.05, -1.15)), P((0.42, -2.05, -1.15)), 0.07), k=0.02)  # the mouth, set in a hard line
    for sx in (-1, 1):
        f.apply_ops(bezier_tube_ops(P((sx * 1.0, -1.0, 1.6)), P((sx * 2.0, 0.6, 2.6)), P((sx * 2.2, 2.8, 2.4)), rf(0.55 * hs), _tip(0.2), n=10, k=0.2))
    up = Rh @ np.array([0, 0, 1.0])
    f.add(Torus(P((0, 0.1, 1.5)), up, 1.95 * hs, rf(0.45)), k=0.15)
    f.add(Torus(P((0, 0.1, 1.05)), up, 2.02 * hs, rf(0.32)), k=0.1)  # the lower circlet
    for j in range(9):
        a = math.radians(-90 + (j - 4) * 22)
        b = P((1.95 * math.cos(a), 0.1 + 1.95 * math.sin(a), 1.5))
        ln = 2.4 if j == 4 else 1.9 - 0.25 * abs(j - 4)
        f.add(Cone(b - up * 0.2, b + up * ln, rf(0.5), _tip(0.18)), k=0.06)
        f.add(Sphere(b + _n(b - P((0, 0.1, 1.5))) * 0.25, rf(0.3)), k=0.03)  # a jewel at each spike's foot
        if j < 8:  # filigree arcs between the spikes
            a2 = math.radians(-90 + (j - 3) * 22)
            b2 = P((1.95 * math.cos(a2), 0.1 + 1.95 * math.sin(a2), 1.5))
            f.apply_ops(bezier_tube_ops(b + up * 0.3, (b + b2) / 2 + up * 0.9, b2 + up * 0.3, rf(0.22), rf(0.22), n=5, k=0.03))
    f.add(Ellipsoid(P((0, -1.95, 2.1)), np.array([0.42, 0.22, 0.55]) * hs, Rh), k=0.05)  # the central gem
    for j in range(12):
        a = math.radians(-110 + 220 * j / 11)
        q0 = P((1.9 * math.sin(a), 0.6 + 1.0 * math.cos(a) * 0.5, 0.9))
        out = _n(Rh @ np.array([math.sin(a) * 0.5, 1.0, 0.0]))
        f.apply_ops(bezier_tube_ops(q0, q0 + out * 2.4 + np.array([0, 0, -0.6]), q0 + out * 4.6 + np.array([0, 0, -3.0]), rf(0.5), rf(0.32), n=8, k=0.15))
    # ---- armour: breastplate with a raised rim, waist bands where the scales begin, pauldrons, bracers
    zc = J["Rc"] @ np.array([0, 0, 1.0])
    f.add(Ellipsoid(Pc((0, -0.2, 0.4)), np.array([2.95, 2.0, 2.7]) * s, J["Rc"]), k=0.4)  # cuirass, shaped
    for sx in (-1, 1):
        f.add(Ellipsoid(Pc((sx * 1.2, -1.45, 0.95)), np.array([1.25, 0.95, 1.05]) * s, J["Rc"]), k=0.5)  # breast cups
        for j in range(7):  # bead filigree arcs under them
            a = math.radians(-70 + 140 * j / 6)
            q = f.surface_point(Pc((sx * 1.2, 0.0, 0.85 + 0.0)), _n(J["Rc"] @ np.array([math.sin(a) * 0.7 * sx, -1.0, -0.55 + 0.25 * math.cos(a)])), t_max=8.0)
            if q is not None:
                f.add(Sphere(q, rf(0.32)), k=0.04)
    f.add(Cone(Pc((0, -1.85, 0.6)), Pc((0, -1.55, -1.7)), rf(0.36), rf(0.3)), k=0.15)  # the central keel
    sb = f.surface_point(Pc((0, 0, -0.3)), _n(J["Rc"] @ np.array([0, -1.0, 0])), t_max=8.0)
    if sb is not None:  # a sunburst boss on the keel
        f.add(Sphere(sb, 0.85), k=0.15)
        fw_ = _n(J["Rc"] @ np.array([0, -1.0, 0]))
        u_, v_, _w = frame(fw_)
        for j in range(8):
            a = 2 * math.pi * j / 8
            dv = u_ * math.cos(a) + v_ * math.sin(a)
            f.add(Cone(sb + dv * 0.7, sb + dv * 1.6 - fw_ * 0.3, rf(0.3), _tip(0.12)), k=0.05)
    f.add(Torus(Pc((0, 0, -2.0)), zc, 2.35 * s, rf(0.5)), k=0.25)  # rolled lower rim
    nk = J["chest"] + (J["head"] - J["chest"]) * 0.52
    f.add(Band(nk, zc, 1.25 * s, 1.15 * s, 0.55, side=J["Rc"][:, 0]), k=0.15)  # gorget
    f.add(Band(nk - zc * 0.9, zc, 2.0 * s, 1.6 * s, 0.35, side=J["Rc"][:, 0]), k=0.2)  # its lower lame over the collarbones
    zp = J["Rp"] @ np.array([0, 0, 1.0])
    for j in range(3):  # faulds: overlapping lames over the hips where the scales begin
        c = Pp((0, 0.05, 1.7 - 0.72 * j))
        f.add(Band(c, zp, (2.6 + 0.16 * j) * s, (2.05 + 0.14 * j) * s, 0.3, side=J["Rp"][:, 0]), k=0.12)
        for k_ in range(9):  # rivets along each
            a = math.radians(-80 + 160 * k_ / 8)
            f.add(Sphere(c + (J["Rp"][:, 0] * math.sin(a) * (2.6 + 0.16 * j) - J["Rp"][:, 1] * math.cos(a) * (2.05 + 0.14 * j)) * s * 1.02 - zp * 0.15, rf(0.22)), k=0.03)
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        for r_ in range(3):
            d = _n(np.array([sx * 1.0, 0.0, 0.9 - 0.35 * r_]))
            f.add(Band(sh + d * (2.2 + 0.1 * r_) + np.array([0, 0, -0.9 * r_]), d, 2.2, 1.4, config.fdm_pick(0.35, 0.52), side=np.array([0, 1.0, 0])), k=0.15)
    for sh, el, hd, sx, row in arms:
        f.add(Cone(hd - (hd - el) * 0.45, hd - (hd - el) * 0.12, 0.95 * s, 0.85 * s), k=0.12)
    # ---- tail belly scutes and fin spines
    for i in range(2, 14):
        tg = _n(pts[i + 1] - pts[i - 1])
        belly = np.array([0, -1.0, 0.0]) - tg * (tg @ np.array([0, -1.0, 0.0]))
        if np.linalg.norm(belly) < 1e-3:
            continue
        belly = _n(belly)
        sd = _n(np.cross(tg, belly))
        f.add(Ellipsoid(pts[i] + belly * rads[i] * 0.85, (rads[i] * 0.65, 0.45, 0.6), np.stack([sd, belly, tg], 1)), k=0.15)
    for i in range(2, len(pts) - 3):  # overlapping scale rows over the back and flanks of the tail and its coil
        tg = _n(pts[i + 1] - pts[i - 1])
        sd = _n(np.cross(tg, (0, 0, 1)))
        dors = _n(np.cross(sd, tg))
        for k_ in range(-2, 3):
            a = math.radians(30 * k_ + (15 if i % 2 else 0))
            nn = dors * math.cos(a) + sd * math.sin(a)
            f.add(Ellipsoid(pts[i] + nn * rads[i] * 0.93 - tg * 0.25, (rads[i] * 0.28, rads[i] * 0.35, 0.3), np.stack([np.cross(nn, tg), tg, nn], 1)), k=0.08)
    for i in range(6, len(pts) - 6, 4):
        tg = _n(pts[i + 1] - pts[i - 1])
        sd = np.cross(tg, (0, 0, 1))
        dors = _n(np.cross(sd, tg)) if np.linalg.norm(sd) > 1e-3 else np.array([0, 1.0, 0])
        q = pts[i] + dors * rads[i] * 0.85
        f.add(Cone(q, q + _n(dors - tg * 0.5) * max(0.8, rads[i] * 0.5), rf(0.5), _tip(0.2)), k=0.12)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)  # the crown of the head, under the spiked crown
    m_fig = f.to_manifold()
    # ---- Abyssal rock, a shattered shield, bones
    sc = np.array([-8.0, -13.0, Z(0.5)])
    gops = [("add", Ellipsoid(sc, (2.8, 2.6, config.fdm_pick(0.5, 0.65)), rot_matrix(6, -4, 30)), 0.0),
            ("sub", Cone(sc + np.array([3.0, -1.0, 0.0]), sc + np.array([0.6, 1.4, 0.0]), 0.7), 0.1),
            ("add", Sphere(sc + np.array([0, 0, 0.45]), 0.7), 0.2)]  # boss
    gops += bone_ops((8.0, -14.0, Z(0.6)), (12.6, -10.6, Z(0.6)), r=0.7, knob=1.2)
    # battlefield debris: a broken spear and a sword stuck in the ground, arrows, a dented helm, a fallen banner, a skull
    sp0 = np.array([-16.0, -15.0, Z(-0.5)])
    sd_ = _n(np.array([0.35, 0.2, 1.0]))
    gops += [("add", Cone(sp0, sp0 + sd_ * 7.5, config.r_haft(0.5), config.r_haft(0.45)), 0.0),
             ("add", Cone(sp0 + sd_ * 7.5, sp0 + sd_ * 7.9 + np.array([0.5, -0.3, 0.2]), config.r_haft(0.45), 0.2), 0.05)]  # snapped
    sw0 = np.array([15.5, -15.0, Z(-1.0)])
    swd = _n(np.array([-0.25, 0.3, 1.0]))
    gops += [("add", Box(sw0 + swd * 3.0, (0.75, config.fdm_pick(0.3, 0.52), 3.4), 0.06, np.stack([_n(np.cross(swd, (0, 1.0, 0))), _n(np.cross(swd, np.cross(swd, (0, 1.0, 0)))), swd], 1)), 0.0),
             ("add", Box(sw0 + swd * 6.6, (2.0, 0.4, 0.35), 0.1, np.stack([_n(np.cross(swd, (0, 1.0, 0))), _n(np.cross(swd, np.cross(swd, (0, 1.0, 0)))), swd], 1)), 0.05),
             ("add", Cone(sw0 + swd * 6.8, sw0 + swd * 9.0, config.r_haft(0.45)), 0.05), ("add", Sphere(sw0 + swd * 9.3, 0.65), 0.05)]
    for c, d in (((5.5, -19.5), (0.3, -0.5, 1.0)), ((7.5, -19.0), (-0.2, -0.4, 1.0)), ((17.0, 9.5), (0.5, 0.2, 1.0)), ((-19.5, -3.0), (-0.3, 0.4, 1.0))):
        a0 = np.array([c[0], c[1], Z(-0.3)])
        dd = _n(np.array(d))
        gops += [("add", Cone(a0, a0 + dd * 4.0, config.r_haft(0.3)), 0.0)]
        for sg in (-1, 1):  # fletching
            gops.append(("add", Box(a0 + dd * 3.5 + np.cross(dd, (0, 0, 1.0)) * sg * 0.35, (0.35, config.fdm_pick(0.15, 0.45), 0.55), 0.05, np.stack([_n(np.cross(dd, (0, 0, 1.0))), _n(np.cross(dd, np.cross(dd, (0, 0, 1.0)))), dd], 1)), 0.05))
    hm = np.array([-18.0, 6.0, Z(1.2)])
    gops += [("add", Ellipsoid(hm, (1.9, 2.1, 1.7), rot_matrix(25, 0, 40)), 0.0), ("sub", Sphere(hm + np.array([1.1, -1.2, 1.0]), 0.7), 0.1),
             ("add", Torus(hm + np.array([0, 0, -0.9]), (0.3, 0, 1.0), 2.0, config.fdm_pick(0.35, 0.52)), 0.1)]  # dented helm with a brim
    bp0, bp1 = np.array([-4.0, 20.0, Z(0.6)]), np.array([9.0, 18.5, Z(0.6)])
    gops.append(("add", Cone(bp0, bp1, config.r_haft(0.5)), 0.0))  # the banner pole
    for j in range(5):  # its torn cloth lying in folds
        q = bp0 + (bp1 - bp0) * (0.1 + 0.15 * j) + np.array([0, -1.6, -0.3])
        gops.append(("add", Box(q, (1.1, 1.5 + 0.3 * (j % 2), 0.3), 0.2, rot_matrix(0, 8 * (j % 2 * 2 - 1), 10 * j)), 0.2))
    gops += skull_ops(np.array([16.5, 2.0, Z(1.4)]), yaw=60, pitch=-15, scale=0.8)
    ground = field_from_ops(gops, config.vox(0.12), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns, crown and blades excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/marilith.py",
#  "items": [
#   {"id": "detail:marilith", "name": "Marilith", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/marilith.jpg", "hp": 189, "armor_class": 18, "challenge": 16.0, "stat_block": "Marilith (SRD 5.1)", "engraved": "HP 189",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["abyss"],
#     "features": ["crown", "horns", "serpent tail", "six arms"],
#     "gear": ["breastplate", "crown", "faulds", "gorget", "scimitars"],
#     "immunity": ["poison"],
#     "pose": ["arms fanned in a whirling guard"],
#     "race": ["marilith"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["general"],
#     "weapons": ["six scimitars", "tail"]}}
#  ]}
# ///
