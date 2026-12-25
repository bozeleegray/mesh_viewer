"""Deep Gnome (Svirfneblin), Small, 25 mm base: a wiry, bald gnome of the deep earth creeping across a
crystal-studded cavern floor, a war pick held low and ready in the right hand and a glittering raw
crystal balanced on the left palm, its big ears pricked and its great nose lifted as it sniffs the air.

Body on the human kit with the Dwarf proportions (`dwarf.DWARF`), built small (scale 0.82), wiry, leaning
into a sneaking crouch. Head: bald and furrowed, with the dwarven face (`dwarf.dwarf_face_ops`), an
extra-large hooked nose, long hollowed pointed ears and a short tufted chin beard.

Clothing is laid out in a field of its own, without arms or head (`garment_field`), so the belt and laces
follow the waist and never the pick hand: a sleeveless leather jerkin with a laced front and a scalloped hem
over the thighs, and a wide buckled belt with a pouch. Rolled shirt sleeves, laced leather
bracers, knee patches and cuffed boots. On its back a prospector's pack: flap, buckle strap, rolled
blanket and a few crystals sticking out of the top.

War pick: a leather-wrapped haft with a pommel, a long tapering curved spike and a hammer back.
Crystals are hexagonal prisms with pointed tips (`elemental.HexCrystal`).

Base (rocky): a cavern floor with a split geode lined with crystals, clusters of crystal prisms, a
stalagmite, cave mushrooms and chips of ore.

Engraved HP 16 (SRD 5.1 Gnome, Deep (Svirfneblin)).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix, smin
from detailed.bandit_kit import grip_ops, head_ops as natural_head_ops, open_hand_ops
from detailed.canine import _basis, _n
from detailed.dwarf import DWARF, dwarf_face_ops, wide_belt
from detailed.elemental import HexCrystal, crystal_cluster
from detailed.magma_mephit import crust_fn
from detailed.folk import bezier, mushroom_ops
from detailed.human import arm_ops, boot_ops, grip_wrap, leg_ops, solve_pose, torso_ops, tube_ops

META = {"name": "Deep Gnome", "diam": 25.0, "size": "S", "height": 16.0, "color": (128, 124, 118)}
TAGS = {"category": "monster", "race": "deep gnome", "creature_type": "humanoid", "role": "scout",
        "weapons": ["war pick"], "gear": ["crystal", "belt", "backpack", "pouch"], "armor": "leather",
        "features": ["bald", "large nose", "large ears", "gray skin", "crystals"], "pose": "sneaking crouch, sniffing"}
HEAD_TOP = None
CROWN = 15.6


def ear_ops(P, R, hs, sx):
    """Long pointed ear swept out, up and back, hollowed on its front face."""
    root = np.array([sx * 1.65, 0.2, -0.35])
    d = _n(np.array([sx * 0.86, 0.3, 0.55]))  # root to tip
    n = np.array([sx * 0.25, -1.0, 0.1])  # the hollow faces forward
    n = _n(n - d * (n @ d))
    M = R @ np.stack([np.cross(n, d), n, d], 1)  # columns: width, thickness, length
    t = config.fdm_pick(0.36, 0.68)
    q = lambda a, off=0.0, w=0.0: P(root + d * a + n * off + np.cross(n, d) * w)  # noqa: E731
    ops = [("add", Ellipsoid(q(1.35), np.array([0.85 * hs, t, 1.6 * hs]), M), 0.2),
           ("add", Cone(q(2.0), q(3.55), 0.42 * hs, config.fdm_pick(0.3, 0.58)), 0.25),  # tip
           ("add", Sphere(q(0.35, 0.0, -0.35 * sx), 0.42 * hs), 0.2)]  # lobe
    if not config.FDM:
        ops.append(("sub", Ellipsoid(q(1.4, 0.42 / hs), np.array([0.48 * hs, 0.3, 1.2 * hs]), M), 0.1))
        ops.append(("add", Cone(q(0.5, 0.2), q(1.15, 0.22), 0.2, 0.14), 0.1))  # inner fold
    return ops


def garment_field(J, lo, hi, h):
    """Jerkin, laces, belt and pouch in a field of their own. Returns (field, belt points)."""
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    G = Field(lo, hi, h)
    G.apply_ops(torso_ops(J, belly=0.1))
    G.add(Ellipsoid(Pc((0, -0.3, -0.4)), np.array([3.0, 2.35, 2.9]) * s, Rc), k=0.8)  # cloth over the hollows
    for sx in (-1, 1):  # the skirt follows the thighs
        hp, kn = J[("hip", sx)], J[("knee", sx)]
        G.add(Cone(hp, hp + (kn - hp) * 0.75, 2.0 * s, 1.75 * s), k=0.9)
    X, Y, Z = G.grid()
    loc = lambda R, c: [R[0, i] * (X - c[0]) + R[1, i] * (Y - c[1]) + R[2, i] * (Z - c[2]) for i in range(3)]  # noqa: E731
    px, py, pz = loc(Rp, J["pelvis"])
    # leather thickness, standing further off the thighs toward the hem
    G.d = (G.d - 0.34 - config.fdm_pick(0.3, 0.0) * np.clip(-pz / (1.2 * s), 0, 1)).astype(np.float32)
    th = np.arctan2(px, -py)
    hem = config.fdm_pick(-1.75, -1.2) * s + config.fdm_pick(0.22, 0.0) * np.cos(8.0 * th) + config.fdm_pick(0.9, 0.5) * s * np.exp(-(px / (1.1 * s)) ** 2)  # scalloped flaps, cut up between the legs
    G.d = np.maximum(G.d, hem - pz).astype(np.float32)
    cx, cy, cz = loc(Rc, J["chest"])
    G.d = np.maximum(G.d, np.abs(cx) - 3.55 * s).astype(np.float32)  # armholes
    neck = cz - (2.75 * s - 1.1 * np.clip(-cy / (2.0 * s), 0, 1) * np.clip(1 - np.abs(cx) / (1.6 * s), 0, 1) * s)
    G.d = np.maximum(G.d, neck).astype(np.float32)  # collar line with a V at the front
    fwd = Rc @ np.array([0, -1.0, 0])
    rf = config.r_feature
    # front opening and criss-cross laces
    front = [G.surface_point(Pc((0, 0, z)), fwd, t_max=6.0) for z in np.linspace(1.2, -2.3, 9)]
    front = [q for q in front if q is not None]
    for a, b in zip(front[:-1], front[1:]):
        G.sub(Cone(a, b, 0.16), k=0.05)
    zs = np.linspace(0.8, -1.2, 3)
    eye = {(sx, i): G.surface_point(Pc((sx * 0.85, 0, z)), fwd, t_max=6.0) for sx in (-1, 1) for i, z in enumerate(zs)}
    for i in range(len(zs) - 1):
        for sx in (-1, 1):
            a, b = eye[(sx, i)], eye[(-sx, i + 1)]
            if a is not None and b is not None:
                G.add(Cone(a, b, rf(0.2)), k=0.03)
    for q in eye.values():
        if q is not None:
            G.add(Sphere(q, rf(0.3)), k=0.03)
    belt = wide_belt(G, J)
    wc = np.array([J["pelvis"][0], J["pelvis"][1], J["pelvis"][2] + 1.45 * s])
    # pouch on the left hip, hanging from the belt
    q = G.surface_point(wc, Rp @ np.array([0.93, -0.35, 0.0]), t_max=7.0)
    if q is not None:
        n = _n((q - wc) * (1, 1, 0))
        M = np.stack([np.cross((0, 0, 1.0), n), n, np.array([0, 0, 1.0])], 1)
        c = q + n * 0.3 - np.array([0, 0, 1.0])
        G.add(Ellipsoid(c, (0.95, 0.75, 1.05), M), k=0.1)
        G.add(Box(c + n * 0.25 + np.array([0, 0, 0.5]), (0.9, 0.62, 0.45), 0.25, M), k=0.04)  # flap
        G.add(Sphere(c + n * 0.9 + np.array([0, 0, 0.2]), rf(0.22)), k=0.03)  # toggle
    return G, belt


def pack_ops(G, J, seed):
    """Prospector's pack on the back, straps over the shoulders, with a blanket roll and crystals on top."""
    s, R = J["s"], J["Rc"]
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + R @ (np.asarray(q, float) * s)  # noqa: E731
    back = G.surface_point(Pc((0, 0, -0.4)), R @ np.array([0, 1.0, 0]), t_max=7.0)
    L = lambda q: back + R @ np.asarray(q, float)  # noqa: E731
    rf = config.r_feature
    ops = [("add", Box(L((0, 0.75, -0.2)), (2.0, 1.3, 1.9), 0.6, R), 0.1),
           ("add", Ellipsoid(L((0, 1.3, -0.7)), (1.8, 1.15, 1.45), R), 0.3)]  # sagging load
    for i, (x, y) in enumerate(((-0.9, 0.9), (0.15, 1.2), (1.0, 0.7))):  # crystals out of the top
        d = R @ _n(np.array([x * 0.35, 0.35, 1.0]))
        ops.append(("add", HexCrystal(L((x, y, 1.0)), d, 2.2 + 0.5 * (i == 1), config.fdm_pick(0.52, 0.7), tip=0.35, spin=rng.uniform(0, 60)), 0.05))
    ops.append(("add", Box(L((0, 1.15, 0.95)), (2.1, 1.15, 0.5), 0.35, R), 0.08))  # flap, top
    ops.append(("add", Box(L((0, 2.1, 0.35)), (1.75, 0.32, 0.95), 0.25, R), 0.08))  # flap, front
    ops.append(("add", Box(L((0, 2.45, -0.1)), (config.fdm_pick(0.35, 0.55), 0.3, 1.2), 0.12, R), 0.04))  # closing strap
    ops.append(("add", Box(L((0, 2.68, -0.45)), (0.62, 0.22, 0.45), 0.1, R), 0.03))  # buckle
    if not config.FDM:
        ops.append(("sub", Box(L((0, 2.95, -0.45)), (0.36, 0.18, 0.22), 0.05, R), 0.02))
    # blanket roll slung under the pack, spiral ends, two ties
    rc = L((0, 1.2, -2.45))
    ax = R @ np.array([1.0, 0, 0])
    ops.append(("add", Cone(rc - ax * 1.75, rc + ax * 1.75, 0.95, 0.95), 0.05))
    for sx in (-1, 1):
        e = rc + ax * sx * 2.7
        ops.append(("sub", Box(e + ax * sx * 0.25, (0.6, 1.4, 1.4), 0.0, R), 0.05))  # flat rolled ends
        c0 = rc + ax * sx * 1.1
        ring = [c0 + 1.0 * (math.cos(a) * (R @ np.array([0, 1.0, 0])) + math.sin(a) * (R @ np.array([0, 0, 1.0]))) for a in np.linspace(0, 2 * math.pi, 15)]
        ops += tube_ops(ring, rf(0.2), k=0.05)
    return ops


def shoulder_straps(f, G, J):
    """Pack straps from the shoulder blades over the collar bones to under the arms."""
    s, R = J["s"], J["Rc"]
    rad = config.r_feature(0.3)
    for sx in (-1, 1):
        c = J["chest"] + R @ (np.array([sx * 2.05, 0.1, -0.3]) * s)
        pts = []
        for a in np.radians(np.linspace(5, 200, 36)):  # from low on the chest, over the shoulder, to the pack
            p = G.surface_point(c, R @ np.array([0, -math.cos(a), math.sin(a)]), t_max=6.0)
            if p is not None:
                pts.append(p)
        for a, b in zip(pts[:-1], pts[1:]):
            L = float(np.linalg.norm(b - a))
            if 1e-6 < L < 2.0:
                m = (a + b) / 2
                f.add(Box(m, (0.5, rad, L / 2 + 0.2), 0.15, _basis(b - a, m - c)), k=0.12)


def bracer(f, J, sx):
    """Leather bracer with rolled ends and lacing on the forearm, and a rolled shirt cuff at the elbow."""
    s = J["s"]
    el, wr = J[("elbow", sx)], J[("wrist", sx)]
    at = lambda t: el + (wr - el) * t  # noqa: E731
    f.add(Cone(at(0.45), at(0.93), 0.98 * s, 0.82 * s), k=0.05)
    for t, r in ((0.42, 1.0), (0.95, 0.84)):
        f.add(Cone(at(t), at(t + 0.04), r * s + 0.1), k=0.05)
    d = _n(wr - el)
    out = _n(np.cross(d, (0, 0, 1.0))) * sx
    if out @ np.array([sx, -0.6, 0]) < 0:
        out = -out
    M = _basis(d, out)
    if not config.FDM:
        for t in (0.55, 0.67, 0.79):
            r = (0.98 - 0.2 * (t - 0.45) / 0.5) * s
            c = at(t) + M[:, 1] * r
            f.add(Cone(c - M[:, 0] * 0.35 - d * 0.15, c + M[:, 0] * 0.35 + d * 0.15, 0.15), k=0.03)
    up = _n(J[("sh", sx)] - el)
    for i in range(2):  # sleeve rolled above the elbow
        c = el + up * (0.75 + 0.55 * i)
        f.add(Ellipsoid(c, np.array([1.24, 1.24, 0.42]) * s, _basis(up, (0, 0.3, 1.0))), k=0.08)


def build(seed=1709):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    g = H - 0.1
    za = g + 1.2
    p = dict(DWARF, scale=0.82, pelvis=(0.0, 0.0, 0.0), pelvis_rot=(12, 0, 10), chest_rot=(16, 0, 6), head_rot=(-30, 0, -14),
             ankle={1: (2.4, 2.6, za), -1: (-2.2, -2.2, za)},
             toe={1: (0.3, -1.0, 0), -1: (-0.3, -1.0, 0)},
             knee_pole={1: (0.5, -1.0, 0.0), -1: (-0.5, -1.0, 0.0)},
             hand={-1: (-5.0, -3.4, H + CROWN - 8.8), 1: (4.3, -5.0, H + CROWN - 8.0)},
             elbow_pole={-1: (-1.0, 0.6, -0.2), 1: (1.0, 0.5, -0.6)})
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J = solve_pose(p)
    s, hs = J["s"], J["hs"]
    lo, hi = (-R_top, -R_top, H - 0.7), (R_top, R_top, H + CROWN + 6.5)
    ops, det = torso_ops(J, belly=-0.3), []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.0)
        bb, bd = boot_ops(J, sx, ground=g, top=0.5)
        ops += bb
        det += bd
    hb, hd, P = natural_head_ops(J, ears=False, hair=None, jaw=1.15, age=0.6)
    ops += hb
    det += hd + dwarf_face_ops(J, P)
    Rh = J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # great hooked nose with flared nostrils
    det += [("add", Cone(P((0, -2.3, 0.1)), P((0, -3.1, -0.45)), 0.36 * hs, 0.5 * hs), 0.2),
            ("add", Cone(P((0, -3.1, -0.45)), P((0, -3.25, -1.0)), 0.52 * hs, 0.5 * hs), 0.15)]
    for sx in (-1, 1):
        det.append(("add", Sphere(P((sx * 0.45, -2.85, -0.98)), 0.33 * hs), 0.12))
        det.append(("sub", Sphere(P((sx * 0.26, -3.05, -1.45)), 0.14 * hs), 0.05))
        det += ear_ops(P, Rh, hs, sx)
    # furrows across the bald brow, a wart, and a tufted chin beard
    for z, y in ((1.2, -2.16), (1.62, -1.95)):
        arc = [P((x, y + 0.28 * x * x - 0.06, z - 0.12 * x * x)) for x in np.linspace(-0.95, 0.95, 7)]
        det += [("sub", Cone(a, b, 0.08), 0.18) for a, b in zip(arc[:-1], arc[1:])]
    det.append(("add", Sphere(P((0.75, -1.72, 1.35)), rf(0.16)), 0.06))
    det.append(("add", E((0, -1.75, -2.25), (0.75, 0.55, 0.55)), 0.2))
    for j, x in enumerate(np.linspace(-0.55, 0.55, 5)):
        det.append(("add", Cone(P((x, -2.05, -2.15)), P((x * 1.15, -2.35 + 0.15 * (j % 2), -3.05 - 0.35 * (1 - abs(x)))), 0.24 * hs, rf(0.2)), 0.06))
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    G, _belt = garment_field(J, lo, hi, h)
    f.d = smin(f.d, G.d, config.fdm_pick(0.04, 0.4)).astype(np.float32)
    f.apply_ops(pack_ops(G, J, seed))
    shoulder_straps(f, G, J)
    for sx in (-1, 1):
        bracer(f, J, sx)
        # turned-down boot cuff and an instep strap
        an, kn = J[("ankle", sx)], J[("knee", sx)]
        shin = _n(kn - an)
        c = an + (kn - an) * 0.52
        f.add(Cone(c, c + shin * 0.35, 1.32 * s + 0.12, 1.36 * s + 0.2), k=0.04)
        toe = J[("toe", sx)]
        for dz in (0.1, 0.75):
            ring = [f.surface_point(an + shin * dz, math.cos(a) * toe + math.sin(a) * np.cross(toe, shin), t_max=2.5) for a in np.linspace(0, 2 * math.pi, 19)]
            ring = [q for q in ring if q is not None]
            for a, b in zip(ring[:-1], ring[1:]):
                if np.linalg.norm(b - a) < 1.0:
                    f.add(Cone(a, b, rf(0.2)), k=0.05)
        # knee patch
        out = _n(kn - (J[("hip", sx)] + J[("ankle", sx)]) / 2)
        q = f.surface_point(kn, out, t_max=4.0)
        if q is not None:
            M = _basis(_n(J[("ankle", sx)] - J[("hip", sx)]), out)
            f.add(Ellipsoid(q - out * 0.3, (1.05, 0.6, 1.2), M), k=0.03)
    # ---- war pick in the right hand
    hand_r, hand_l = J[("hand", -1)], J[("hand", 1)]
    hax = _n(np.array([-0.12, -0.42, 0.88]))  # haft held low, angled forward
    rh = config.fdm_pick(0.46, 0.6)
    butt, top = hand_r - hax * 2.6, hand_r + hax * 6.2
    f.add(Cone(butt, top, rh, rh))
    f.add(Ellipsoid(butt, (rh + 0.28, rh + 0.28, 0.5), _basis(hax, (0, 1.0, 0))), k=0.05)  # pommel
    grip_wrap(f, hand_r, hax, 4.2, rh, turns=9)
    st = np.array([-0.35, -1.0, 0.0])
    st = _n(st - hax * (st @ hax))  # striking direction: forward
    Rhm = np.stack([np.cross(st, hax), st, hax], 1)
    hc = top - hax * 0.5
    f.add(Box(hc, (0.72, 0.85, 0.8), 0.12, Rhm), k=0.05)  # socket
    for dz in (-0.72, 0.72):
        f.add(Box(hc + hax * dz, (0.85, 0.98, config.fdm_pick(0.2, 0.5)), 0.1, Rhm), k=0.03)  # socket bands
    spike = bezier(hc + st * 0.5, hc + st * 2.9 + hax * 0.35, hc + st * 4.6 - hax * 1.7, 16)
    w0, w1 = config.fdm_pick(0.64, 0.8), config.fdm_pick(0.36, 0.66)
    f.apply_ops(tube_ops(spike, np.linspace(w0, w1, len(spike)), k=0.05))
    ridge = [q + Rhm[:, 2] * (r - 0.05) for q, r in zip(spike, np.linspace(w0, w1, len(spike)))]
    f.apply_ops(tube_ops(ridge[:-2], np.linspace(0.3, 0.2, len(ridge) - 2), k=0.08))  # forged ridge along the back
    f.add(Cone(spike[-2], spike[-1], w1 + 0.03, w1), k=0.05)
    f.add(Box(hc - st * 1.15, (0.5, 0.6, 0.5), 0.1, Rhm), k=0.05)  # hammer neck
    f.add(Box(hc - st * 1.85, (0.75, config.fdm_pick(0.36, 0.55), 0.75), 0.12, Rhm), k=0.03)  # hammer face
    f.apply_ops(grip_ops(hand_r, hax, (-0.9, 0.1, 0.3), rh, s=s * 1.12))
    # ---- raw crystal standing on the open left palm
    fw = _n(np.array([-0.15, -1.0, 0.12]))
    hand = open_hand_ops(hand_l, fw, (0, 0, 1.0), s=s * 1.35, curl=0.55, spread=0.2)
    for _op, q, _k in hand:  # fingers no thinner than the print minimum
        if isinstance(q, Cone):
            q.ra, q.rb = max(q.ra, rf(0.3)), max(q.rb, rf(0.3))
    f.apply_ops(hand)
    cc = hand_l + fw * 0.35 + np.array([0, 0, 0.1])
    for d, ln, r in (((0.05, -0.05, 1.0), 3.5, 0.68), ((0.62, -0.15, 0.8), 2.3, 0.5), ((-0.6, 0.0, 0.8), 2.5, 0.52),
                     ((0.05, -0.7, 0.75), 2.0, 0.48)):
        f.add(HexCrystal(cc, _n(np.array(d)), ln, max(r, config.fdm_pick(0.4, 0.68)), tip=0.3, spin=20 * ln), k=0.04)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    f.fill_voids()
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cavern floor
    rock = crust_fn(seed + 2, amp=0.35, crack=0.0, cell=1.5)
    gops = []
    # split geode at the rear left: a rock shell opened toward the front, lined with crystals
    gc = np.array([7.0, 4.6, H + 1.1])
    gd = _n(np.array([0.25, -0.75, 0.6]))
    gops.append(("add", Displace(Ellipsoid(gc, (3.0, 2.75, 2.6)), rock, 0.4), 0.2))
    gops.append(("sub", Ellipsoid(gc + gd * config.fdm_pick(1.85, 2.3), (config.fdm_pick(1.6, 1.5),) * 2 + (1.7,)), 0.5))
    gu, gv = _basis(gd, (0, 0, 1.0))[:, 0], _basis(gd, (0, 0, 1.0))[:, 1]
    ng = config.fdm_pick(6, 4)
    for i in range(ng + 1):
        a = 2 * math.pi * i / ng
        rad = 0.0 if i == ng else 1.0  # the last one stands in the middle
        b = gc + gd * (config.fdm_pick(-0.25, 0.3) + 0.55 * rad) + (gu * math.cos(a) + gv * math.sin(a)) * rad * config.fdm_pick(1.05, 0.85)
        d = _n(gd * 1.0 - (gu * math.cos(a) + gv * math.sin(a)) * rad * 0.35)
        gops.append(("add", HexCrystal(b - d * 0.4, d, rng.uniform(1.5, 1.9) * config.fdm_pick(1.0, 0.8) + 0.4 * (i == ng), config.fdm_pick(0.8, 1.0) if i == ng else config.fdm_pick(0.6, 0.95), tip=config.fdm_pick(0.45, 0.3), spin=rng.uniform(0, 60)), 0.04))
    # clusters of crystal prisms on rock footings
    for c, n_, sz in (((-7.0, 5.6), 6, 1.0), ((7.0, -6.2), 4, 0.72), ((-9.0, -3.2), 3, 0.62)):
        q = np.array([c[0], c[1], H - 0.1])
        gops.append(("add", Displace(Ellipsoid(q, (2.0 * sz, 1.8 * sz, 0.8)), rock, 0.4), 0.2))
        gops += crystal_cluster(q, (0.12 * np.sign(c[0]), 0.0, 1.0), rng, n=n_, L=(2.6 * sz, 4.2 * sz), r=(0.62 * sz + 0.1, 0.85 * sz + 0.1), spread=34.0)
    # stalagmite with a stepped, dripped profile behind the figure
    q = np.array([-1.6, 8.6, H - 0.2])
    for z, r in ((0.0, 1.55), (1.0, 1.15), (2.0, 0.85), (3.0, 0.6)):
        gops.append(("add", Cone(q + (0, 0, z), q + (0.1, 0, z + 1.2), r, r * 0.62), 0.12))
    gops.append(("add", Cone(q + (0.1, 0, 3.8), q + (0.15, 0, 5.0), 0.45, rf(0.28)), 0.1))
    # cave mushrooms by the stalagmite, and chips of ore broken out by the pick
    for x, y, sz in ((1.0, 9.0, 1.0), (2.2, 8.4, 0.75), (-3.9, 8.6, 0.8)):
        gops += mushroom_ops(np.array([x, y, H - 0.1]), np.array([0.08 * x, 0.0, 1.0]), s=config.fdm_pick(sz, max(sz, 1.0) * 1.35), cap=0.95, stem=1.3)
    for _ in range(11):
        a, r = rng.uniform(math.pi, 2 * math.pi), rng.uniform(5.5, 10.2)
        e = rng.uniform(0.42, 0.65) * config.fdm_pick(1.0, 1.4)
        gops.append(("add", Box((r * math.cos(a), r * math.sin(a), H + 0.12), (e, e * 0.8, e * 0.75), 0.08, rot_matrix(*rng.uniform(0, 90, 3))), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    ground.fill_voids()
    base, _ = textured_base(D, "rocky", seed=seed)
    m = base + ground.to_manifold() + m_fig
    if config.QUALITY == "print":  # merge flat runs of voxel facets, far below print resolution
        m = m.simplify(0.004)
    return m


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/deep_gnome.py",
#  "items": [
#   {"id": "detail:deep_gnome", "name": "Deep Gnome", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/deep_gnome.jpg", "hp": 16, "armor_class": 15, "challenge": 0.5, "stat_block": "Deep Gnome (Svirfneblin) (SRD 5.1)", "engraved": "HP 16",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["bald", "crystals", "gray skin", "large ears", "large nose"],
#     "gear": ["backpack", "belt", "crystal", "pouch"],
#     "origin": ["germanic"],
#     "pose": ["sneaking crouch, sniffing"],
#     "race": ["deep gnome"],
#     "role": ["scout"],
#     "weapons": ["war pick"]}}
#  ]}
# ///
