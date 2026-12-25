"""Skeleton Archer (#64), Medium, 25 mm base: at full draw in a side-on archer's stance. The feet are planted
across the line of the shot a little wider than the hips, both knees flexed (IK), the pelvis shifted back over the
rear (right) foot and dropping a little on the forward side, the chest closed side-on and the skull turned to
look down the arrow. The bow arm reaches toward the target with the elbow slightly bent and rotated out; the draw
arm's elbow is drawn back behind the head a little above the arrow, the forearm folding forward to an anchor
under the jaw.

Anatomy (realism pass, #64 follow-up): skull, spine, pelvis and shoulder girdle from the undead kit, with the ribs
sloping down to their cartilage (`ribcage_ops(droop=...)`); the anatomical long bones and arched feet of the
Skeleton Warrior (femur with trochanters and condyles, patella, tibia / fibula with malleoli, humerus with
epicondyles, ulna with olecranon and radius). Hands: two rows of carpals, metacarpals and phalanges. The bow hand
wraps the grip with the thumb across the front; on the draw hand the index finger hooks the string above the
nock and the middle and ring fingers below it, each bent round the string at the last joint, the little finger
curled into the palm and the thumb relaxed down along the jaw.

Gear: a weathered recurve bow (a squared riser with an arrow shelf, a leather grip wrap, flat limbs tapering in
width and thickness to recurved tips, wood grain, chipped edges and a split, string loops in the tip nocks, a
served centre) bent to full draw; the string runs from both tips to the draw fingers. The nocked arrow rests on
the shelf: a barrelled shaft, swelled nock, three swept shield-cut vanes with thread bindings and a broadhead
past the riser. A tapering leather quiver with a rolled rim, a stitched seam, bands and a capped bottom hangs
behind the right hip, mouth tipped forward, from two straps folded over the rope belt and passed through rings on
the quiver (one under the rim, one at the lower band); six fletched arrows fan out of it at different heights,
clear of the draw elbow. Cloth remnants: a torn hood clinging to the back of the skull and draped onto the
shoulder blades; a ragged sleeve on the bow arm sagging under the humerus with two strips hanging from it; a rope
belt round the pelvis carrying front and back skirt tatters that hang plumb from the belt in gathered folds,
deepening toward a ragged hem, with a loose end hanging from the knot. Rocky cave floor.

Second realism pass: seamless bone tubes, curved shoulder blades and regional vertebrae as on the Skeleton Warrior;
bow limbs of tapering flat round cones joined into one primitive (they were constant-width boxes, a staircase of
ridges), with the wood grain running along the curved limbs.

Conventions: millimetres, Z up, the archer aims along -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Local, Noise3, Sphere, rot_matrix
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.membrane import Slab, membrane_ops, polyline
from detailed.skeleton_warrior import femur_ops, foot_ops, forearm_ops, humerus_ops, patella_ops, tibia_ops
from detailed.undead import (Garment, HardUnion, Tube, bone_grip_ops, ik, pelvis_ops, rf, ribcage_ops, skull_ops,
                             spine_ops, strap_ops, to_local, tube_ops)

META = {"name": "Skeleton Archer", "diam": 25.0, "size": "M", "height": 31.0, "color": (214, 204, 182)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "archer",
        "weapons": ["bow"], "gear": ["quiver", "arrows", "rope belt"], "armor": "none", "features": ["hood", "rags",
        "bones"], "pose": "aiming"}
HEAD_TOP = None
Y0 = 3.45  # the whole figure sits back so that the bow and arrowhead stay inside the base
UP = np.array([0.0, 0.0, 1.0])
ARM = (4.75, 4.05)  # humerus, forearm (shoulder-elbow, elbow-wrist)
LEG = (7.05, 6.75)  # femur, tibia


def _h(v):
    """Horizontal unit vector."""
    v = np.asarray(v, float)
    return _n(np.array([v[0], v[1], 0.0]))


# ------------------------------------------------------------------ arrows
def arrow_ops(nock, d, length, fletch=True, head=True, r=None, bind=True):
    """Arrow from its nock along d: barrelled shaft, swelled nock, three swept shield-cut vanes with thread
    bindings at both ends, and a flat broadhead."""
    nock, d = np.asarray(nock, float), _n(d)
    r = config.r_haft(0.45) if r is None else r
    tipb = nock + d * length
    mid = nock + d * length * 0.45
    ops = [("add", Cone(nock, mid, r * 0.94, r), 0.05), ("add", Cone(mid, tipb, r, r * 0.92), 0.05)]
    up = UP if abs(d[2]) < 0.9 else np.array([1.0, 0, 0])
    ops.append(("add", Ellipsoid(nock - d * 0.05, (r * 1.12, r * 1.12, 0.32), _basis(d, up)), 0.06))  # swelled nock
    side = _n(np.cross(d, up))
    th = config.fdm_pick(0.7, 1.05)
    if head:
        ops.append(("add", Cone(tipb - d * 0.35, tipb + d * 0.15, r * 0.95, r * 1.15), 0.05))  # socket
        ops.append(("add", FlatCone(tipb - d * 0.05, tipb + d * 1.45, 0.66, _tip(0.1), th, side=side, rr=0.2), 0.05))
    if fletch:
        u = _n(np.cross(side, d))
        f0, f1 = 0.45, 2.35  # vane span behind the nock
        for k in range(3):
            a = math.radians(90 + 120 * k)
            rad = math.cos(a) * u + math.sin(a) * side
            base0, base1 = nock + d * f0 + rad * r * 0.6, nock + d * f1 + rad * r * 0.6
            back_hi = nock + d * (f0 + 0.2) + rad * (r + 0.95)  # tall trailing edge
            mid_hi = nock + d * (f0 + 1.0) + rad * (r + 0.78)
            ops.append(("add", Slab(base0, mid_hi, back_hi, th), 0.04))
            ops.append(("add", Slab(base0, base1, mid_hi, th), 0.04))
        if bind:
            for z in (f0 - 0.1, f1 + 0.15):
                ops.append(("add", Cone(nock + d * (z - 0.15), nock + d * (z + 0.15), r + 0.1), 0.05))
    return ops


# ------------------------------------------------------------------ hands
def carpal_ops(W, across, fwd):
    """Two rows of four carpals at the wrist W: across the hand along `across`, toward the knuckles along fwd."""
    a, f = _n(across), _n(fwd)
    f = _n(f - a * (f @ a))
    ops = []
    for row, (off, half) in enumerate(((-0.28, 0.5), (0.3, 0.56))):
        for k in range(4):
            t = -1 + 2 * k / 3
            c = W + f * off + a * t * half
            ops.append(("add", Ellipsoid(c, (rf(0.27), rf(0.24), rf(0.25)), _basis(f, a)), 0.12))
    return ops


def bow_hand_ops(G, axis, W, rh):
    """Skeletal hand wrapped round the bow grip (bone_grip_ops), with carpal rows in place of the single wrist
    block."""
    ops = bone_grip_ops(G, axis, W, rh)
    w = _n(axis)
    back = W - np.asarray(G, float)
    back = _n(back - w * (back @ w))
    return carpal_ops(W, w, -back) + ops[1:]


def draw_hand_ops(N, W, ad, s):
    """Draw hand at the anchor: index finger above the nock, middle and ring fingers below, each hooking the
    string (vertical through N) at its last joint; little finger curled in the palm, thumb relaxed down.
    ad: arrow direction (toward the target), s: from the string toward the back of the hand. Returns ops."""
    N, W = np.asarray(N, float), np.asarray(W, float)
    ad, s = _n(ad), _n(s)
    up = _n(np.cross(s, ad))
    if up[2] < 0:
        up = -up
    ops = carpal_ops(W, up, (N + s * 1.0) - W)
    rr = rf(0.28)
    for z, sc in ((0.6, 0.95), (-0.6, 1.0), (-1.22, 0.93)):
        K = N + s * 1.05 - ad * 0.95 + up * z * 0.85
        J1 = N + s * 0.62 + ad * 0.38 + up * z
        J2 = N - s * 0.12 + ad * 0.52 * sc + up * z
        T = N - s * 0.55 + ad * 0.12 + up * z * 1.02
        ops.append(("add", Cone(W + up * z * 0.35, K, rf(0.26), rf(0.3)), 0.08))  # metacarpal
        ops.append(("add", Sphere(K, rf(0.35)), 0.08))  # knuckle
        for a, b, ra, rb in ((K, J1, rr * 1.04, rr), (J1, J2, rr, rr * 0.96), (J2, T, rr * 0.96, rr * 0.86)):
            ops.append(("add", Cone(a, b, ra, rb), 0.05))
        ops.append(("add", Sphere(J1, rr * 1.12), 0.04))
        ops.append(("add", Sphere(J2, rr * 1.06), 0.04))
    # little finger curled into the palm
    K = N + s * 1.05 - ad * 1.15 - up * 1.65
    P1 = K + ad * 0.7 - s * 0.25 - up * 0.1
    P2 = P1 - ad * 0.25 - s * 0.45
    ops += [("add", Cone(W - up * 0.6, K, rf(0.24), rf(0.27)), 0.08), ("add", Sphere(K, rf(0.3)), 0.06),
            ("add", Cone(K, P1, rf(0.26), rf(0.25)), 0.05), ("add", Sphere(P1, rf(0.27)), 0.04),
            ("add", Cone(P1, P2, rf(0.25), rf(0.22)), 0.04)]
    # thumb relaxed down along the jaw
    T0 = W + up * 0.2 - s * 0.35 + ad * 0.2
    T1 = T0 + ad * 1.05 - up * 0.55 - s * 0.25
    T2 = T1 + ad * 0.8 - up * 0.55 - s * 0.05
    T3 = T2 + ad * 0.5 - up * 0.45 + s * 0.05
    ops += [("add", Cone(T0, T1, rf(0.32), rf(0.3)), 0.08), ("add", Sphere(T1, rf(0.33)), 0.05),
            ("add", Cone(T1, T2, rf(0.3), rf(0.28)), 0.05), ("add", Sphere(T2, rf(0.3)), 0.04),
            ("add", Cone(T2, T3, rf(0.28), rf(0.24)), 0.04)]
    return ops


# ------------------------------------------------------------------ bow
def bow_ops(G, up, bk, side, seed, shelf_side):
    """Recurve bow at full draw in the plane of up (along the riser) and bk (toward the archer): a squared riser
    with an arrow shelf, flat limbs tapering in width (along side) and thickness, bending back toward the archer
    and recurving at the tips, chipped edges and a split. Returns (limb_ops, riser_ops, tips, frames)."""
    G = np.asarray(G, float)
    up, bk, side = _n(up), _n(bk), _n(side)
    limbs, riser = [], []
    R = np.stack([side, bk, up], 1)
    # riser: grip (round, wrapped later), a deeper section above with the shelf, a short one below
    riser.append(("add", Box(G + up * 2.05 - bk * 0.05, (0.62, 0.86, 0.95), 0.35, R), 0.15))
    riser.append(("add", Box(G - up * 1.75 - bk * 0.05, (0.62, 0.8, 0.6), 0.3, R), 0.15))
    riser.append(("add", Cone(G - up * 1.5, G + up * 1.4, 0.78, 0.74), 0.15))
    riser.append(("add", Box(G + up * 1.55 + side * shelf_side * 0.55, (0.42, 0.62, 0.16), 0.12, R), 0.12))  # shelf
    tips, frames = {}, {}
    rng = np.random.default_rng(seed + 5)
    for s_ in (1, -1):
        z0, Lz = (2.85, 6.4) if s_ > 0 else (2.25, 6.15)
        n = 30
        pts, ws, ts_ = [], [], []
        for i in range(n + 1):
            t = i / n
            bend = 2.35 * t ** 1.6 - 1.05 * max(0.0, (t - 0.78) / 0.22) ** 2  # full-draw bend, recurve at the tip
            pts.append(G + up * s_ * (z0 + Lz * t - 0.35 * max(0.0, (t - 0.82) / 0.18) ** 2) + bk * bend)
            ws.append(config.fdm_min(1.55 - 0.85 * t, 1.1))  # width
            ts_.append(config.fdm_min(0.98 - 0.3 * t, 1.1))  # thickness
        segs = []
        for i in range(n):
            a, b = pts[i], pts[i + 1]
            t = (ts_[i] + ts_[i + 1]) / 2
            # flat round cone: the width tapers continuously (constant-width boxes made a staircase of ridges)
            segs.append(FlatCone(a, b, ws[i] / 2, ws[i + 1] / 2, t, side=side, rr=min(0.3, t * 0.45)))
        limbs.append(("add", HardUnion(segs), 0.12))  # one primitive: no blend ridge at each segment joint
        # fade where the limb meets the riser
        limbs.append(("add", Box(pts[0] - up * s_ * 0.25, (0.7, 0.7, 0.55), 0.3, R), 0.2))
        tip = pts[-1]
        tips[s_] = tip
        dt = _n(pts[-1] - pts[-2])
        frames[s_] = (pts, dt)
        # string groove notched into both edges of the tip, and a weathered chip or two on the limb edges
        for e in (-1, 1):
            limbs.append(("sub", Sphere(tip - dt * 0.35 + side * e * (ws[-1] / 2 + 0.12), 0.22), 0.04))
        for _ in range(0 if config.FDM else 2):
            i = int(rng.integers(6, n - 6))
            e = rng.choice([-1, 1])
            limbs.append(("sub", Sphere(pts[i] + side * e * (ws[i] / 2 + 0.1), rng.uniform(0.22, 0.3)), 0.04))
    # split running down the back of the upper limb
    p = frames[1][0]
    for i in (range(10, 17) if not config.FDM else ()):
        a, b = p[i], p[i + 1]
        nrm = _n(np.cross(side, _n(b - a)))
        if nrm @ bk < 0:
            nrm = -nrm
        limbs.append(("sub", Cone(a + nrm * 0.45 + side * 0.15, b + nrm * 0.45 + side * 0.1, 0.11), 0.02))
    return limbs, riser, tips, frames


# ------------------------------------------------------------------ cloth
def curtain_ops(top, out_c, L, th, seed, folds=3.0, amp=0.28, flare=0.35, nu=12, nv=6, rag=0.3):
    """Cloth hanging plumb from the polyline `top` (gathered at the belt): vertical folds that deepen toward a
    ragged hem (per-column lengths). out_c: centre the cloth hangs away from."""
    T = polyline(top)
    rng = np.random.default_rng(seed)
    out_c = np.asarray(out_c, float)
    lens = L * (1.0 - rag * rng.uniform(0, 1, nu + 1))
    lens[0] *= 0.8
    lens[-1] *= 0.8
    ph = rng.uniform(0, 2 * math.pi)
    Q = np.zeros((nu + 1, nv + 1, 3))
    for i in range(nu + 1):
        u = i / nu
        p0 = T(u)
        o = _h(p0 - out_c)
        for j in range(nv + 1):
            v = j / nv
            fold = amp * (0.35 + 0.65 * v) * math.sin(2 * math.pi * folds * u + ph)
            Q[i, j] = p0 - UP * v * lens[i] + o * (flare * v * v + fold)
    ops = []
    for i in range(nu):
        for j in range(nv):
            for tri in ((Q[i, j], Q[i + 1, j], Q[i + 1, j + 1]), (Q[i, j], Q[i + 1, j + 1], Q[i, j + 1])):
                if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                    ops.append(("add", Slab(*tri, th), 0.04))
    return ops


def strip_ops(p0, length, w, th, sway, twist_side):
    """A narrow torn strip hanging plumb from p0, swaying by `sway` at its end."""
    p0 = np.asarray(p0, float)
    s = _h(twist_side)
    A = polyline([p0 - s * w / 2, p0 - s * w / 2 - UP * length * 0.5 + np.asarray(sway) * 0.4,
                  p0 - s * w * 0.3 - UP * length + np.asarray(sway)])
    B = polyline([p0 + s * w / 2, p0 + s * w / 2 - UP * length * 0.5 + np.asarray(sway) * 0.4,
                  p0 + s * w * 0.15 - UP * length * 0.92 + np.asarray(sway)])
    return membrane_ops(lambda u: A(u), lambda u: B(u), th, nu=6, nv=2, scallop=0.0, sag=0.0, hint=(1, 0, 0))


# ------------------------------------------------------------------ build
def build(seed=64):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.088, 0.093))
    Z = lambda z: H + z
    ground = H - 0.05
    # ---- trunk: pelvis side-on, shifted back over the rear (right) foot, dropping toward the front hip
    pel_c, pel_R, pel_s = np.array([-0.35, Y0 + 0.55, Z(15.3)]), rot_matrix(-3, 4, -52), 1.05
    chest_c, chest_R, chest_s = np.array([-0.1, Y0 - 0.05, Z(21.55)]), rot_matrix(3, -2, -62), 1.1
    skull_c, skull_R, skull_s = np.array([0.4, Y0 - 0.85, Z(28.3)]), rot_matrix(-3, 7, -8), 0.95
    pv, pinfo = pelvis_ops(pel_c, pel_R, pel_s)
    rc, cinfo = ribcage_ops(chest_c, chest_R, chest_s, droop=1.0, curved_scapula=True)
    sk, sinfo = skull_ops(skull_c, skull_R, skull_s, 8.0)
    ops = pv + rc + sk
    back = _n(chest_R @ np.array([0, 1.0, 0]))
    sp = [pinfo["sacrum_top"]] + cinfo["spine"] + [sinfo["base"]]
    sp.insert(1, (pinfo["sacrum_top"] + cinfo["spine"][0]) / 2 + back * 0.2)
    ops += spine_ops(sp, back, anatomical=True)
    S_l, S_r = cinfo["shoulders"][1], cinfo["shoulders"][-1]
    # ---- legs: feet across the line of the shot, toes turned a little toward the target; knees by IK
    face = _h(pel_R @ np.array([0, -1.0, 0]))  # where the pelvis faces
    feet = {1: (np.array([0.15, -1.15, 0.0]), _h(face + np.array([0, -0.55, 0]))),
            -1: (np.array([-0.1, 1.05, 0.0]), _h(face + np.array([0, -0.1, 0])))}
    for sx, (off, fw) in feet.items():
        Hp = pinfo["hips"][sx]
        A_want = np.array([Hp[0], Hp[1], ground]) + off
        lat_h = _h(np.cross(fw, UP)) * -1.0  # left of the foot
        md = -sx * lat_h
        B = A_want + fw * 3.35 * 0.92
        fo, A = foot_ops(B, fw, ground, md)
        K = ik(Hp, A, LEG[0], LEG[1], fw + UP * 0.1 + lat_h * sx * 0.15)
        lat = sx * lat_h
        fe, kfront = femur_ops(Hp, K, lat, fw)
        ops += fe + patella_ops(K, _n(K - Hp), kfront)
        ops += tibia_ops(K, A, lat, kfront)
        ops += fo
    # ---- bow arm: reaching to the target, elbow slightly bent and rotated out
    aim0 = _n(np.array([-0.04, -1.0, 0.03]))
    W_l = S_l + aim0 * (ARM[0] + ARM[1]) * 0.965
    E_l = ik(S_l, W_l, ARM[0], ARM[1], (1.0, 0.0, -0.35))
    G = W_l + _h(aim0) * 1.1 - UP * 0.15  # grip centre
    zz = UP
    # ---- anchor under the jaw, arrow over the shelf
    N = skull_c + np.array([0.55, -0.72, -3.25])
    across = _h(np.cross(UP, aim0))  # archer's left of the shot (+x)
    if across[0] < 0:
        across = -across
    rest = G + zz * 1.82 + across * 0.75
    ad = _n(rest - N)
    bk = -_h(ad)
    side = _n(np.cross(zz, bk))
    s_hand = -across  # the draw hand lies on the right of the string
    W_r = N + s_hand * 0.9 - ad * 2.8 - zz * 0.15
    E_r = ik(S_r, W_r, ARM[0], ARM[1], (0.3, 1.0, 0.2))  # elbow back behind the head, a little above the arrow
    for sx, (E, W) in ((1, (E_l, W_l)), (-1, (E_r, W_r))):
        S = cinfo["shoulders"][sx]
        lat = np.array([sx, 0, 0.0])
        out = _n((E - S) / np.linalg.norm(E - S) + (E - W) / np.linalg.norm(E - W))
        hu, sd = humerus_ops(S, E, lat, out)
        ops += hu + forearm_ops(E, W, out, sd)
    # ---- bow, string, arrow
    limbs, riser, tips, frames = bow_ops(G, zz, bk, side, seed, shelf_side=float(np.sign(side @ across)))
    rr_grip = 0.78
    wrap = []
    for i in range(70):  # leather grip wrap: a tight helix of raised turns
        t = i / 69
        a = t * 2 * math.pi * 7.0
        c = G + zz * (-1.45 + 2.85 * t)
        wrap.append(("add", Sphere(c + (side * math.cos(a) + bk * math.sin(a)) * rr_grip, 0.17), 0.05))
    string = []
    rs = rf(0.3)
    for s_ in (1, -1):
        tip = tips[s_]
        pts, dt = frames[s_]
        loop_c = tip - dt * 0.35
        nrm = _n(np.cross(side, dt))
        for e in (-1, 1):  # string loop round the tip, seated in the nocks
            q0 = loop_c + side * e * 0.62
            string.append(("add", Cone(q0, q0 + nrm * 0.25 - dt * 0.6, rf(0.26)), 0.05))
        string.append(("add", Cone(loop_c - side * 0.62, loop_c + side * 0.62, rf(0.26)), 0.05))
        string.append(("add", Cone(loop_c + bk * 0.2, N, rs), 0.05))
        d = _n(loop_c - N)
        string.append(("add", Cone(N + d * 0.3, N + d * 2.2, rs + 0.07, rs + 0.05), 0.05))  # centre serving
    arrow_len = float(np.linalg.norm(rest - N)) + 1.1
    arrow = arrow_ops(N + ad * 0.05, ad, arrow_len)
    hand_l = bow_hand_ops(G, -zz, W_l, rr_grip + 0.05)
    hand_r = draw_hand_ops(N, W_r, ad, s_hand)
    Lc = Local(chest_c, chest_R, chest_s)
    # ---- rope belt round the pelvis
    al, ar = pinfo["asis"][1], pinfo["asis"][-1]
    cl, cr = pinfo["crest"][1], pinfo["crest"][-1]
    Tv = lambda v: pel_R @ np.asarray(v, float)
    Pl = Local(pel_c, pel_R, pel_s)
    cord = [al + Tv((0.15, -0.3, 0.1)), Pl.p((0.0, -1.75, 0.3)), ar + Tv((-0.15, -0.3, 0.1)),
            cr + Tv((-0.35, 0.1, 0.05)), Pl.p((0.0, 1.55, 1.0)), cl + Tv((0.35, 0.1, 0.05)), al + Tv((0.15, -0.3, 0.1))]
    rc_ = config.r_haft(0.42)
    # ---- leather quiver hanging behind the right hip from two straps looped over the belt, mouth tipped forward
    q_mid = Pl.p((-3.0, 2.0, -2.4))
    qa = _n(Tv((-0.2, -0.28, 1.0)))
    ql = 6.6
    q_top, q_bot = q_mid + qa * ql * 0.5, q_mid - qa * ql * 0.5
    rq = 0.95
    qu = _n(np.cross(qa, zz))
    qv = np.cross(qa, qu)
    out_q = _n(Tv((-0.6, 0.8, 0.0)))  # away from the hip
    out_q = _n(out_q - qa * (out_q @ qa))
    quiver = [("add", Cone(q_bot, q_top, rq * 0.84, rq), 0.0),
              ("add", Cone(q_top - qa * 0.3, q_top + qa * 0.05, rq + 0.2), 0.12),  # rolled rim
              ("add", Cone(q_bot - qa * 0.25, q_bot + qa * 0.3, rq * 0.84 + 0.16, rq * 0.84 + 0.1), 0.12),  # bottom cap
              ("sub", Cone(q_top - qa * 1.0, q_top + qa * 0.5, rq - 0.42), 0.05)]  # open mouth
    for t in (0.3, 0.72):
        c = q_bot + (q_top - q_bot) * t
        quiver.append(("add", Cone(c - qa * 0.2, c + qa * 0.2, rq * (0.84 + 0.16 * t) + 0.13), 0.08))  # bands
    seam_dir = out_q
    sp_pts = [q_bot + (q_top - q_bot) * t + seam_dir * rq * (0.84 + 0.16 * t) for t in np.linspace(0.06, 0.9, 10)]
    quiver.append(("add", Tube(sp_pts, [0.17] * len(sp_pts)), 0.08))  # stitched seam
    for p in sp_pts[1:-1]:
        quiver.append(("sub", Sphere(p + seam_dir * 0.12 + qa * 0.15, 0.11), 0.02))  # stitch holes
    rng = np.random.default_rng(seed)
    for k in range(6):
        ang = 2 * math.pi * k / 6 + 0.3
        rad = 0.36 if k % 2 else 0.22
        off = (qu * math.cos(ang) + qv * math.sin(ang)) * rad
        d = _n(qa + off * 0.9 + rng.normal(0, 0.05, 3))
        p0 = q_top - qa * 0.7 + off
        end = p0 + d * (3.1 + 0.25 * k + rng.uniform(0, 0.5))
        quiver.append(("add", Cone(p0, end, config.r_haft(0.45)), 0.05))
        quiver += arrow_ops(end, -d, 2.6, fletch=True, head=False)[2:]  # nock, vanes and bindings at the protruding end
    # hangers: a strap from the belt over the right crest to a loop under the rim, and one from the back of the
    # belt to the lower band; each passes round the belt and through a ring on the quiver
    strap = []
    sw, st = 0.9, config.fdm_pick(0.6, 1.0)
    belt = polyline(cord)
    for u, t_q in ((0.47, 0.8), (0.62, 0.42)):
        bp = belt(u)
        qp = q_bot + (q_top - q_bot) * t_q
        rad = rq * (0.84 + 0.16 * t_q) + 0.12
        side_pt = qp + _n(bp - qp - qa * ((bp - qp) @ qa)) * rad
        mid = (bp + side_pt) / 2 - UP * 0.25 + out_q * 0.1
        strap += strap_ops([bp + UP * 0.35, bp - UP * 0.1, mid, side_pt], q_mid, sw, st)
        strap.append(("add", Cone(qp - qa * 0.3, qp + qa * 0.3, rad), 0.08))  # loop round the quiver
        strap.append(("add", Box(bp, (0.5, 0.5, 0.6), 0.25, _basis(UP, out_q)), 0.1))  # fold over the belt
        dr = _n(side_pt - qp)
        a1 = _n(np.cross(dr, qa))
        ring_c = side_pt + dr * 0.25
        loop = [ring_c + 0.4 * (math.cos(a) * a1 + math.sin(a) * qa) for a in np.radians(np.arange(0, 361, 45))]
        strap += tube_ops(loop, rf(0.2), k=0.04, n_per=2)  # ring
    # ---- field: bones (pitted), then the bow (grained) in its own field
    gear = limbs + riser + wrap + string + arrow + hand_l + hand_r + quiver + strap
    los, his = zip(*[p.bbox() for op, p, _k in ops + gear if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.3)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(0.4, seed)
    f.d[idx] = (f.d[idx] + 0.03 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    g = Field(lo, hi, h)
    g.apply_ops(limbs + riser)
    idx = np.nonzero(np.abs(g.d) < 0.25)
    Pk = g.lo + g.h * np.stack(idx, 1).astype(np.float64)
    nG = Noise3(1.0, seed + 3)
    q = Pk - G
    qs, qb, qz = q @ side, q @ bk, q @ zz
    # streaks vary only across the limb width (side): the limbs curve in the up / back plane, and a grain stretched
    # along `up` alone cut across the recurves as ridges
    grain = nG(qs * 6.0, qb * 0.4, qz * 0.35) + 0.5 * nG(qs * 12.0 + 5, qb * 0.8, qz * 0.7)
    g.d[idx] = (g.d[idx] + 0.035 * grain).astype(np.float32)
    f.d = np.minimum(f.d, g.d)
    for op, p, k in wrap + string + arrow + hand_l + hand_r + quiver + strap:
        f.apply(p, op, k)
    # ---- torn hood remnant on the back of the skull, draping onto the shoulder blades
    Ls = Local(skull_c, skull_R, skull_s)
    loc = to_local(skull_c, skull_R, skull_s)
    nz = Noise3(0.6, seed + 2)

    def keep(X, Y, Z_):
        lx, ly, lz = loc(X, Y, Z_)
        n = nz(X, Y, Z_)
        return np.maximum((-0.85 + 0.55 * n) - ly, (-1.5 + 0.5 * n) - lz)
    hood = Garment([Ls.ell((0, 0.45, 0.1), (2.0, 2.5, 2.12)), Ls.ell((0, 1.8, -0.9), (1.65, 1.15, 1.15))], 0.6, k=0.5,
                   keep=keep)
    f.add(hood, k=0.08)
    f.add(Cone(Ls.p((0, 2.2, 1.3)), Ls.p((0.15, 3.3, -0.55)), 0.85, rf(0.38)), k=0.5)  # slumped point of the hood
    for (a0, e0), (a1, e1) in (((0.75, 1.15), (1.35, 0.1)), ((-0.8, 1.1), (-1.4, 0.05)), ((0.25, 1.25), (0.45, 0.2)),
                               ((-0.3, 1.2), (-0.6, 0.15)), ((1.7, 0.6), (2.0, -0.3)), ((-1.75, 0.55), (-2.05, -0.35))):
        pts = []
        for t in np.linspace(0, 1, 5):
            a, e = a0 + (a1 - a0) * t, e0 + (e1 - e0) * t
            dw = skull_R @ np.array([math.sin(a) * math.cos(e), math.cos(a) * math.cos(e), math.sin(e)])
            qq = f.surface_point(skull_c, dw, t_max=5.0)
            if qq is not None:
                pts.append(qq + dw * 0.12)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(q0, q1, 0.22, 0.2), k=0.15)  # folds
    th = config.fdm_pick(0.85, 1.1)
    cowl = membrane_ops(polyline([Ls.p((1.45, 1.35, -1.35)), Ls.p((1.6, 1.9, -2.6)), Lc.p((1.35, 2.65, 2.55))]),
                        polyline([Ls.p((-1.45, 1.35, -1.35)), Ls.p((-1.6, 1.9, -2.6)), Lc.p((-1.45, 2.6, 2.6))]),
                        th, nu=8, nv=6, scallop=0.0, sag=0.35, hint=chest_R @ np.array([0, 1.0, 0]))
    f.apply_ops(cowl)
    for qq, r in (((0.4, 2.85, 2.4), 0.45), ((-1.0, 2.8, 2.5), 0.4), ((1.0, 2.75, 2.35), 0.35)):
        f.sub(Sphere(Lc.p(qq), r), k=config.fdm_pick(0.0, 0.15))  # ragged hem of the cowl
    # ---- ragged sleeve on the bow arm, sagging under the humerus, two strips hanging from it
    ha = _n(E_l - S_l)
    sl0, sl1 = S_l + ha * 0.6, S_l + ha * 3.4
    nsl = Noise3(0.5, seed + 9)

    def keep_sleeve(X, Y, Z_):
        t = (X - S_l[0]) * ha[0] + (Y - S_l[1]) * ha[1] + (Z_ - S_l[2]) * ha[2]
        return t - (3.0 + 0.55 * nsl(X, Y, Z_))
    sleeve = Garment([Cone(sl0, sl1, 0.82, 0.68), Ellipsoid((sl0 + sl1) / 2 - UP * 0.42, (0.7, 0.7, 1.4), _basis(ha, UP))],
                     config.fdm_pick(0.42, 0.7), k=0.45, keep=keep_sleeve)
    f.add(sleeve, k=0.1)
    th_s = config.fdm_pick(0.75, 1.05)
    for t, L_, sw_ in ((2.0, 2.2, 0.62), (2.9, 1.6, 0.55)):
        p0 = S_l + ha * t - UP * 1.05
        f.apply_ops(strip_ops(p0, L_, sw_, th_s, -ha * 0.35, ha))
    # ---- rope belt round the pelvis, front and back skirt tatters hanging plumb in gathered folds
    f.apply_ops(tube_ops(cord, rc_, k=0.1, n_per=6))
    for i in range(16):  # rope twist
        t = i / 16
        f.sub(Sphere(polyline(cord)(t) + UP * (rc_ + 0.05), 0.13), k=0.02)
    knot = cord[0] + Tv((0.1, -0.25, -0.05))
    f.add(Sphere(knot, rc_ + 0.25), k=0.1)
    for sway in (np.array([0.0, -0.2, 0.0]), np.array([0.25, -0.1, 0.0])):
        f.apply_ops(tube_ops([knot, knot - UP * 1.2 + sway * 0.5, knot - UP * 2.4 + sway], rc_, rf(0.36), k=0.08))
    th = config.fdm_pick(0.8, 1.1)
    front = [Pl.p((-1.45, -1.75, 0.1)), Pl.p((-0.5, -2.0, 0.2)), Pl.p((0.5, -2.0, 0.2)), Pl.p((1.4, -1.75, 0.1))]
    rear = [Pl.p((1.35, 1.25, 0.75)), Pl.p((0.45, 1.55, 0.9)), Pl.p((-0.45, 1.55, 0.9)), Pl.p((-1.35, 1.25, 0.75))]
    f.apply_ops(curtain_ops(front, pel_c, 4.4, th, seed + 11, folds=2.5, amp=0.3, flare=0.45, nu=12, nv=6))
    f.apply_ops(curtain_ops(rear, pel_c, 5.0, th, seed + 12, folds=3.0, amp=0.32, flare=0.3, nu=12, nv=6))
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(skull_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull (under the hood) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skeleton_archer.py",
#  "items": [
#   {"id": "detail:skeleton_archer", "name": "Skeleton Archer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/skeleton_archer.jpg", "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Skeleton (SRD 5.1)", "engraved": "HP 13 (Skeleton)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "hood", "rags"],
#     "gear": ["arrows", "quiver", "rope belt"],
#     "immunity": ["poison"],
#     "pose": ["aiming"],
#     "race": ["skeleton"],
#     "role": ["archer"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["bow"]}}
#  ]}
# ///
