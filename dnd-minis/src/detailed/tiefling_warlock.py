"""Tiefling Warlock (#26), Medium, 25 mm base: a tiefling warlock standing with the weight on the left leg,
the right hand held out at chest height palm up under a floating orb of eldritch energy whose tendrils
swirl down round the fingers and wrist, the left hand carrying a closed pact tome by its spine at the hip
with its sigil cover turned forward.

Head: a narrow tiefling face (sharp brows, high cheekbones, a narrow pointed chin, a faint smirk) with long
pointed ears; ram-like horns rising from the brow, curling back over the ears and round toward the cheeks,
ridged along their length; long hair slicked back over the crown and falling in a curtain over the back of
the collar and the cloak.

Body: a fitted coat (double row of buttons down a raised placket, piped front edges) with a high standing
collar open at the throat; long coattails split at the back and cut away at the front, with rolled hems;
fitted sleeves with turned cuffs; trousers and high boots. A short cloak (a shoulder cape) hangs from both
shoulders to the small of the back, fastened by a clasp at each shoulder. A pointed tail leaves the coat's
back vent and sweeps round to the right, its spade tip lying on the base.

Orb: a sphere with swirling grooves over the open right palm; three tendrils spiral from it down round the
hand to the wrist. Tome: a thick closed book (boards proud of the page block, pages lined on three edges),
a strap clasp across the fore-edge with a buckle, a raised sigil (a ring, a horned crescent and a
three-pointed star) on the front cover. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips) in
place of the old blob head, given tiefling features: brows low at the nose sweeping up to sharp outer
points, high, hard cheekbones over hollow cheeks, a narrow pointed chin, a smirk drawn up at the left
corner, and flat leaf ears swept back under the horn coils. The ram horns are rebuilt as one swept
distance field with an elliptic section (broad across the coil, flatter in its plane) that roots at the
top of the brow, sweeps up and back over the skull, curls down behind the ear and forward to a blunt point
beside the temple, the coil widening outward as it turns; shallow growth grooves ring it at a steady
pitch and fade out toward the smooth tip, instead of a round tube strung with rings. Hair: the noodle
locks and dripping strand clumps are gone; the hair is slicked back, a cap over the skull with its
hairline cut back from the brow and temples and strands combed back over the crown, running into one
curtain over the nape, the collar and the back of the cloak that ends between the shoulder blades in five
pointed locks of different lengths, with partings and strand grooves. Body: muscled arms and legs and cut
boots from the bandit kit; the ball deltoids are dropped for squared coat shoulders with a seam; slim
sleeve folds. The short cloak no longer ends in a flat rim round the neck: a yoke slopes up to the collar
behind the neck, with folds fanning down the back either side of the hair, pinned by a clasp at the front
of each shoulder; the standing collar is lower. Orb: a smooth sphere with four grooves swirling from pole
to pole (no stacked rings); the three tendrils taper as they spiral down round the hand and fade into
wisps at the wrist. The tome hangs from its spine in the left fist (a knuckled gripping hand), its sigil
cover turned forward and out, the sigil redrawn upright for the landscape cover; the tail is thicker at
the root and the spade has a midrib. FDM leaves off the lids (kit), brows, smirk, ear folds, hair and
curtain grooves, horn grooves, shoulder seams, sleeve and cloak folds, orb grooves and spade midrib,
gives the locks blunt ends and keeps the tendrils 1.0-1.1 mm thick.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed import bandit_kit as bk
from detailed.arms import Plate
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.human import Diff, Inter, Plane, Skirt, Union, add_strap, open_hand_ops, sleeve_folds, solve_pose, surface_ring, torso_ops
from detailed.sorcerer import collar_shell
from detailed.tailor import groove_line, shell_panel

META = {"name": "Tiefling Warlock", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 112, 126)}
TAGS = {"category": "hero", "race": "tiefling", "creature_type": "humanoid", "role": "warlock",
        "weapons": [], "gear": ["orb", "pact tome"], "armor": "none", "features": ["pointed ears", "horns",
        "long hair", "coat", "cape", "boots", "tail", "magic effect"], "pose": "standing"}
INFO = {}
CROWN = 31.0


def pose(H):
    s = 1.04
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.25, 0.4, 0.0), "pelvis_rot": (0, 4, 10), "chest_rot": (2, -3, -8),
         "head_rot": (4, 0, -12),
         "ankle": {1: (2.0, -1.0, za), -1: (-2.4, -2.2, za)},
         "toe": {1: (0.35, -0.94, 0), -1: (-0.45, -0.9, 0)},
         "knee_pole": {1: (0.15, -1.0, 0.0), -1: (-0.25, -1.0, 0.0)},
         "hand": {1: (3.9, -2.4, H + 13.6), -1: (-4.6, -5.6, H + 18.2)},
         "elbow_pole": {1: (0.8, 0.5, -0.4), -1: (-0.6, 0.5, -0.7)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.25, 0.4, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def horn_spine(P, sx, hs):
    """Ram horn centreline (head frame): rooted at the top of the brow, sweeping up and back over the skull,
    curling down behind the ear and forward again to a point beside the temple, the coil widening outward
    as it turns. Returns (points, radii, plane normal)."""
    pts, rr = [P((sx * 0.75, -0.8, 1.2))], [0.62 * hs]
    n = 44
    for i in range(n):
        u = i / (n - 1)
        a = math.radians(150 - 330 * u)
        r = 1.6 * (1 - 0.48 * u)
        x = sx * (1.0 + 1.25 * min(u / 0.42, 1.0) ** 0.8 + 0.3 * max(u - 0.42, 0.0) + 2.2 * max(u - 0.85, 0.0) ** 1.5)
        pts.append(P((x, 0.5 + r * math.cos(a), 1.0 + r * math.sin(a))))
        rr.append(max(config.r_feature((0.7 - 0.46 * u ** 0.8) * hs), config.fdm_pick(0.38, 0.62)))  # blunt tip, printable
    return pts, rr


def horn_field(pts, rr, side, seed, ridges=True):
    """Horn body as one distance function: an elliptic section (broad across the coil's side face, flatter
    in the plane of the coil) swept along pts, with shallow growth grooves ringing it at a steady pitch
    that fade out toward the smooth tip."""
    P0 = np.asarray(pts, float)
    R0 = np.asarray(rr, float)
    A, B = P0[:-1], P0[1:]
    AB = B - A
    L = np.linalg.norm(AB, axis=1)
    T = AB / L[:, None]
    side = _n(side)
    Bn = np.array([_n(side - t * (t @ side)) for t in T])  # across the coil (about the head's left-right)
    Nn = np.cross(T, Bn)
    cum = np.r_[0.0, np.cumsum(L)]
    Ltot = cum[-1]
    pitch, amp = 0.3, (0.035 if ridges and not config.FDM else 0.0)
    rng = np.random.default_rng(seed)
    jit = rng.uniform(-0.25, 0.25, 64)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        best = np.full(X.shape, 1e3)
        arc = np.zeros(X.shape)
        for i in range(len(A)):
            dx, dy, dz = X - A[i, 0], Y - A[i, 1], Z - A[i, 2]
            tt = np.clip((dx * T[i, 0] + dy * T[i, 1] + dz * T[i, 2]) / L[i], 0.0, 1.0)
            vx, vy, vz = dx - T[i, 0] * L[i] * tt, dy - T[i, 1] * L[i] * tt, dz - T[i, 2] * L[i] * tt
            r = R0[i] + (R0[i + 1] - R0[i]) * tt
            a_, b_ = r * 1.12, r * 0.84  # across, in-plane
            db = vx * Bn[i, 0] + vy * Bn[i, 1] + vz * Bn[i, 2]
            dn = vx * Nn[i, 0] + vy * Nn[i, 1] + vz * Nn[i, 2]
            dt = vx * T[i, 0] + vy * T[i, 1] + vz * T[i, 2]  # beyond the segment ends (rounded caps)
            e = np.sqrt((db / a_) ** 2 + (dn / b_) ** 2 + (dt / b_) ** 2)
            d = (e - 1.0) * b_
            m = d < best
            best = np.where(m, d, best)
            arc = np.where(m, cum[i] + tt * L[i], arc)
        if amp > 0:
            u = arc / Ltot
            k = np.floor(arc / pitch).astype(int) % 64
            fr = (arc / pitch + 0.25 * jit[k]) % 1.0 - 0.5
            fade = np.clip((0.88 - u) / 0.2, 0.0, 1.0) * np.clip((u - 0.03) / 0.06, 0.0, 1.0)
            best = best + amp * fade * np.exp(-(fr / 0.16) ** 2)
        return best
    lo, hi = P0.min(0) - R0.max() * 1.3 - 0.3, P0.max(0) + R0.max() * 1.3 + 0.3
    return Func(fn, lo, hi)


def tome(f, c, fwd, up, seed, sig=None):
    """Closed book centred at c: covers face fwd, spine along -side; the sigil is on the -fwd cover, drawn in
    the (right, up) axes `sig` (default: side, up). Returns (spine centre, side)."""
    fwd, up = _n(fwd), _n(up)
    sd = np.cross(up, fwd)  # toward the fore-edge
    M = np.stack([sd, fwd, up], 1)  # local x: width, y: thickness, z: height
    W, T, Hh = 1.75, 0.75, 2.25  # half sizes
    bt = config.fdm_pick(0.5, 0.6)
    rf = config.r_feature
    for sg in (-1, 1):  # boards
        f.add(Box(c + fwd * sg * (T - bt / 2), (W, bt / 2, Hh), 0.12, M), k=0.03)
    f.add(Box(c + sd * -0.12, (W - 0.12, T - bt + 0.02, Hh - 0.15), 0.06, M), k=0.02)  # page block
    f.add(Cone(c - sd * W - up * Hh, c - sd * W + up * Hh, T + 0.05), k=0.08)  # rounded spine
    for zz in (-1.2, 0.0, 1.2):  # raised bands on the spine
        q = c - sd * (W + 0.05) + up * zz
        f.add(Box(q, (0.18, T + 0.1, 0.15), 0.08, M), k=0.03)
    if not config.FDM:  # lined page edges on the fore-edge, top and bottom
        for j in range(3):
            yy = -T + bt + 0.25 + j * (2 * (T - bt) - 0.5) / 2
            f.sub(Cone(c + sd * (W - 0.12) + fwd * yy - up * (Hh - 0.3), c + sd * (W - 0.12) + fwd * yy + up * (Hh - 0.3), 0.05), k=0.02)
            for zs in (-1, 1):
                f.sub(Cone(c + up * zs * (Hh - 0.15) + fwd * yy - sd * (W - 0.4), c + up * zs * (Hh - 0.15) + fwd * yy + sd * (W - 0.3), 0.05), k=0.02)
    # strap clasp across the fore-edge, buckle on the front cover
    sw = config.fdm_min(0.75, 1.0)
    st = config.fdm_min(0.4, 0.6)
    f.add(Box(c + sd * (W + 0.05), (st / 2 + 0.05, T + st / 2, sw / 2), 0.08, M), k=0.03)
    f.add(Box(c + fwd * (T + st / 2) + sd * (W - 0.55), (0.6, st / 2, sw / 2), 0.08, M), k=0.03)
    f.add(Box(c - fwd * (T + st / 2) + sd * (W - 0.55), (0.6, st / 2, sw / 2), 0.08, M), k=0.03)
    bc = c - fwd * (T + st + 0.05) + sd * (W - 1.05)
    f.add(Torus(bc, fwd, 0.38, rf(0.12)), k=0.02)
    f.add(Sphere(bc, rf(0.15)), k=0.02)
    # sigil on the front cover (-fwd): ring, horned crescent, three-pointed star
    sr, su = (sd, up) if sig is None else sig
    ss = 1.0 if sig is None else 0.78  # hung from the spine the cover is landscape: a smaller sigil above the buckle
    sc = c - fwd * T + sr * -0.2 + su * (0.25 if sig is None else 0.6)
    rs = rf(0.11)
    f.add(Torus(sc - fwd * 0.04, fwd, 1.05 * ss, rs), k=0.02)
    cres = [sc + (sr * 0.8 * math.cos(a) + su * (0.8 * math.sin(a) + 0.05)) * ss - fwd * 0.08 for a in np.radians(np.linspace(200, 340, 9))]
    tube(f, cres, rs, k=0.02)
    for a in np.radians((90, 210, 330)):
        e = sc + (sr * math.cos(a) + su * math.sin(a)) * 0.62 * ss - fwd * 0.08
        f.add(Cone(sc - fwd * 0.08, e, rs * 1.2, rs * 0.8), k=0.02)
    return c - sd * W, sd


def face_ops(J, P):
    """Tiefling features over the naturalistic head: sharp brows sweeping up at the outer ends, high, hard
    cheekbones over hollow cheeks, a narrow pointed chin, a faint smirk; long ears swept back and out under
    the horn coils. Returns (face ops, ear ops)."""
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    ops = [("add", Sphere(P((0, -1.97, -2.1)), 0.34 * hs), 0.3),  # narrow pointed chin
           ("add", Cone(P((0, -2.2, 0.25)), P((0, -2.5, -0.55)), 0.17 * hs, 0.21 * hs), 0.1)]  # straight, narrow bridge
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.05, -1.6, -0.32), (0.52, 0.42, 0.27)), 0.2))  # high, hard cheekbones
        ops.append(("sub", E((sx * 1.02, -2.0, -1.02), (0.32, 0.18, 0.34)), 0.25))  # hollow under them
        if not config.FDM:  # brows: low at the nose, sweeping up to a sharp outer point
            br = [P((sx * x, -2.17 + 0.13 * x * x, 0.4 + 0.32 * (x - 0.2) ** 1.4)) for x in np.linspace(0.2, 1.2, 6)]
            for a_, b_ in zip(br[:-1], br[1:]):
                ops.append(("add", Cone(a_, b_, 0.075 * hs, 0.065 * hs), 0.03))
    if not config.FDM:  # smirk: the left mouth corner drawn up and in
        ops.append(("sub", Cone(P((0.38, -2.3, -1.46)), P((0.62, -2.2, -1.34)), 0.06 * hs), 0.03))
        ops.append(("add", E((0.62, -2.08, -1.32), (0.16, 0.12, 0.12)), 0.06))
    ears = []
    for sx in (-1, 1):
        base = P((sx * 1.75, 0.35, -0.75))
        tip = P((sx * 2.8, 1.45, -0.8))
        mid = lerp(base, tip, 0.45) + Rh @ np.array([sx * 0.12, 0, 0.05]) * hs
        nrm = _n(Rh @ np.array([sx * 1.0, -0.35, 0.25]))
        M = _basis(nrm, tip - base)
        Me = np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)
        ears.append(("add", Ellipsoid(lerp(base, tip, 0.42), np.array([0.62 * hs, 1.1 * hs, config.fdm_pick(0.32, 0.5)]), Me), 0.12))  # flat leaf blade
        ears.append(("add", Cone(base, mid, 0.34 * hs, 0.26 * hs), 0.1))
        ears.append(("add", Cone(mid, tip, 0.26 * hs, rf(0.13)), 0.12))
        if not config.FDM:
            ears.append(("sub", Ellipsoid(lerp(base, mid, 0.6) + nrm * 0.32, np.array([0.24, 0.42, 0.09]) * hs, Me), 0.08))  # inner fold
    return ops, ears


def build(seed=26):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.118))
    rf, rh_ = config.r_feature, config.r_haft
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # torso without the ball deltoids: the muscled arms' deltoid heads and the coat's shoulder seams shape it
    ops = [o for o in torso_ops(J, chest_mul=0.96)
           if not (isinstance(o[1], Sphere) and any(np.allclose(o[1].c, J[("sh", sx)]) for sx in (-1, 1)))]
    ops += bk.torso_extra_ops(J)
    det = []
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.12)
        ops += bk.leg_ops(J, sx, trouser=1.04)
        b, d_ = bk.boot_ops(J, sx, ground=g, top=0.62, cuff=True)
        ops += b
        det += d_
    hb, hd, P = bk.head_ops(J, hair=None, jaw=0.84, ears=False)
    face, ears = face_ops(J, P)
    # slicked-back hair: a cap a hair's thickness over the skull, its hairline cut back from the brow and the
    # temples, combed back over the crown into the curtain at the nape (no strand clumps dripping over the face)
    cap = Union([Ellipsoid(P((0, 0.42, 0.42)), np.array([1.97, 2.32, 2.02]) * hs, Rh),
                 Ellipsoid(P((0, 1.05, -1.2)), np.array([1.9, 1.35, 2.0]) * hs, Rh)], k=0.5 * hs)  # down the nape
    brow_cut = Union([Ellipsoid(P((0, -2.25, -0.55)), np.array([1.8, 1.55, 2.05]) * hs, Rh),
                      Ellipsoid(P((0, -0.6, -2.0)), np.array([2.6, 1.6, 1.25]) * hs, Rh)], k=0.4 * hs)  # face, jaw
    hair = [("add", Diff(cap, brow_cut, 0.25 * hs), 0.15)]
    # ---- coattails and short cloak
    waist = pel + Rp @ (np.array([0, 0, 1.4]) * s)
    tails = Skirt((pel[0], pel[1] + 0.1, 0), 3.15 * s, 2.55 * s, waist[2] + 0.2, J[("knee", 1)][2] - 2.6,
                  config.fdm_pick(0.8, 1.15), flare=0.16, open0=0.35, open1=1.25, folds=(0.16, 11), hem_amp=0.25,
                  vent=0.32, yaw=6)
    z_sh = J["chest"][2] + 2.6 * s
    cape = Skirt((J["chest"][0], J["chest"][1] + 0.6, 0), 4.1 * s, 2.8 * s, z_sh - 0.8, waist[2] + 1.3,
                 config.fdm_pick(1.0, 1.35), flare=0.28, open0=1.3, open1=1.55, folds=(0.25, 13), hem_amp=0.3,
                 vent=0.0, yaw=-8)
    # ---- hands
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    rax = _n(rh - J[("wrist", -1)])
    rpalm = _n(np.array([0, 0, 1.0]) - rax * rax[2])
    hand_r = open_hand_ops(rh, rax, rpalm, s=s, spread=1.2)
    R_o = 1.4
    orb_c = rh + rpalm * (R_o + 0.8) + rax * 0.4
    # tome hung from its spine in the left hand, the sigil cover turned forward and out
    bfwd = _n(np.array([-0.55, 0.83, 0.0]))  # into the book; the sigil cover faces -bfwd
    bup = np.array([-bfwd[1], bfwd[0], 0.0]) * -1.0  # along the spine (horizontal); the fore-edge hangs down
    W_t, T_t = 1.75, 0.75
    spine_c = lh + np.array([0.0, 0.0, -0.35])
    bc = spine_c + np.array([0, 0, -W_t])  # sd = down
    hand_l = bk.grip_ops(spine_c, bup, _n(-bfwd + np.array([0, 0, 0.9])), T_t + 0.08, s=s * 1.0, thumb_end=1, nails=True)
    allops = ops + det + hb + hd + hair + [("add", tails, 0), ("add", cape, 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.6, np.max(his, 0) + 1.6
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], J["crown"][2] + 3.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    # coat shoulder seams: a soft, squared shoulder line instead of a ball joint
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.3]))
        f.add(Ellipsoid(sh + up_c * 0.35 * s - out * 0.25 * s, np.array([1.25, 1.2, 0.75]) * s, _basis(up_c, fwd_c)[:, [0, 1, 2]]), k=0.7)
        if not config.FDM:
            seam = []
            for a in np.linspace(-1.4, 1.4, 9):
                d = _n(out * math.cos(a) + up_c * 0.6 + fwd_c * math.sin(a) * 1.2)
                q = f.surface_point(sh, d, t_max=4.0)
                if q is not None:
                    seam.append(q)
            groove_line(f, seam, r=0.07, k=0.03, sink=0.02, max_gap=1.0)
    f.apply(tails, "add", 0.3)
    # ---- fitted coat: piped front edges, placket with a double row of buttons, turned cuffs
    pts_l, pts_r, plk = [], [], []
    for z in np.linspace(waist[2] - 0.3, J["neck"][2] - 0.6, 10):
        for xo, lst in ((0.75, pts_l), (-0.75, pts_r), (0.0, plk)):
            o = np.array([J["chest"][0] + xo, J["chest"][1] + 0.3, z])
            q = f.surface_point(o, fwd_c, t_max=6.0)
            if q is not None:
                lst.append(q)
    if len(plk) > 3:
        for a_, b_ in zip(plk[:-1], plk[1:]):
            M = _basis(b_ - a_, grad(f, b_))
            f.add(Box(lerp(a_, b_, 0.5), (0.85, config.fdm_min(0.25, 0.5) / 2 + 0.3, float(np.linalg.norm(b_ - a_)) / 2 + 0.1), 0.1, M), k=0.08)
    for lst in (pts_l, pts_r):
        if len(lst) > 2:
            tube(f, [q + grad(f, q) * 0.1 for q in lst], rf(0.22), k=0.08)
    for i in range(1, 9, 2):  # buttons, two rows
        for xo in (-0.55, 0.55):
            if i < len(plk):
                o = plk[i] + Rc @ np.array([xo, 0, 0])
                q = f.surface_point(o - fwd_c * 1.5, fwd_c, t_max=4.0)
                if q is not None:
                    f.add(Sphere(q, rf(0.24)), k=0.03)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(wr - ax * 1.1, wr - ax * 0.1, 0.82 * s, 0.9 * s), k=0.06)
        f.add(Torus(wr - ax * 0.1, ax, 0.84 * s, rf(0.2)), k=0.04)
        if not config.FDM:
            sleeve_folds(f, el, J[("sh", sx)], 0.95 * s, n=2, s=s, side=wr - el)
    # ---- belt under the coat at the waist
    belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.05)
    add_strap(f, belt, waist, 0.75, config.fdm_min(0.35, 1.0), k=0.1)
    # ---- tail: from the lower back out through the vent, round to the right, spade tip on the base;
    # thick at the root and tapering, with a soft S
    t0 = pel + Rp @ (np.array([0, 1.9, -0.2]) * s)
    tail_pts = [t0, t0 + np.array([0.1, 1.4, -1.6]), t0 + np.array([-0.6, 2.7, -4.2]), t0 + np.array([-2.5, 3.1, -6.9]),
                np.array([-5.2, 4.2, H + 2.0]), np.array([-7.0, 2.6, H + 0.75])]
    tr = [rh_(0.78), rh_(0.66), rh_(0.56), rh_(0.5), rh_(0.46), rh_(0.42)]
    tube(f, tail_pts, tr, k=0.12)
    td = _n(np.array([tail_pts[-1][0] - tail_pts[-2][0], tail_pts[-1][1] - tail_pts[-2][1], 0.0]))
    sp_c = tail_pts[-1] + td * 1.0 + np.array([0, 0, -0.1])
    sdv = np.cross((0, 0, 1.0), td)
    spade = [(-0.3, 0.0), (0.35, 0.8), (0.9, 1.0), (1.55, 0.55), (2.15, 0.0), (1.55, -0.55), (0.9, -1.0), (0.35, -0.8)]
    f.add(Plate(sp_c, td, sdv, spade, config.fdm_pick(0.7, 1.1), rr=0.15), k=0.1)
    if not config.FDM:
        f.sub(Cone(sp_c + td * 0.1 + np.array([0, 0, 0.38]), sp_c + td * 1.8 + np.array([0, 0, 0.38]), 0.07), k=0.02)  # midrib
    INFO["spade_r"] = float(np.hypot(*(sp_c[:2] + td[:2] * 2.15)))
    # ---- short cloak: hung from the shoulders, a yoke sloping up to the collar (no flat rim round the neck)
    f.apply(cape, "add", 0.3)
    nk = J["neck"]
    yc = np.array([cape.c[0], cape.c[1], z_sh - 0.8])
    yoke = Union([Ellipsoid(yc, np.array([4.1 * s + 0.75, 2.8 * s + 0.75, 1.8 * s]), _basis((0, 0, 1.0), (0, -1.0, 0))),
                  Ellipsoid(nk - up_c * 0.95 * s - fwd_c * 0.2 * s, np.array([3.2, 2.6, 2.1]) * s, Rc)], k=1.2 * s)
    f.add(Inter(Inter(yoke, Plane(nk + fwd_c * 0.4 * s, fwd_c), 0.4), Plane(np.array([0, 0, z_sh - 1.1]), (0, 0, -1.0)), 0.3), k=1.0)
    for sx in (-1, 1):  # clasps where the cloak is pinned at the front of each shoulder
        o = J[("sh", sx)] + up_c * 0.6 * s - Rc @ np.array([sx * 0.9, 0, 0]) * s
        q = f.surface_point(o, fwd_c + up_c * 0.5, t_max=5.0)
        if q is not None:
            nq = grad(f, q)
            f.add(Torus(q + nq * 0.15, nq, 0.48, rf(0.17)), k=0.04)
            f.add(Sphere(q + nq * 0.28, 0.3), k=0.04)
    if not config.FDM:  # folds fanning down the back from the yoke
        for a in (-1.3, -0.95, -0.62, 0.62, 0.95, 1.3):  # none down the middle, under the hair
            d = _n(np.cos(a) * -fwd_c + np.sin(a) * (Rc @ np.array([1.0, 0, 0])))
            pts = [f.surface_point(nk - up_c * (1.4 + 0.9 * j) * s, d - up_c * 0.15, t_max=8.0) for j in range(4)]
            pts = [q for q in pts if q is not None]
            if len(pts) > 2:
                tube(f, pts, [0.1, 0.18, 0.22, 0.22][:len(pts)], k=0.15, op="sub")
    cloth_noise(f, J, seed, amp=0.04, cell=1.3, keep_clear=[(J["head"], 3.2 * hs), (rh, 2.2), (lh, 2.4), (orb_c, 2.5)])
    # ---- standing collar, open at the throat, a rolled edge
    cb = nk + np.array([0, 0.3, 0]) - up_c * 0.95
    col_t = config.fdm_min(0.6, 1.0)
    collar, fw_c, sd_c = collar_shell(cb, up_c, _n(Rh @ np.array([0, -1.0, 0])), 2.2, 2.25, 2.75, col_t, 40)
    f.add(collar, k=0.2)
    top_c = cb + up_c * 2.2
    tube(f, [top_c + (fw_c * math.cos(a) + sd_c * math.sin(a)) * 2.75 for a in np.radians(np.linspace(42, 318, 17))], rf(0.26), k=0.1)
    # ---- head, face, hair
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face + hair:
        f.apply(q, op, k)
    # the gap between the collar and the nape is filled with hair (no pocket roofed over by the curtain)
    f.add(Ellipsoid(Pc((0, 2.05, 3.85)), np.array([1.9, 1.5, 1.7]) * s, Rc), k=0.6)
    if not config.FDM:  # strands combed back from the hairline over the crown and down to the nape
        Ch = P((0, 0.3, 0.1))
        for a in np.linspace(-1.25, 1.25, 15):
            pts = []
            for t in np.linspace(0.55, 2.75, 12):
                d = Rh @ _n(np.array([math.sin(a) * 1.25, -math.cos(t), math.sin(t)]))
                q = f.surface_point(Ch, d, t_max=5.0)
                if q is not None:
                    pts.append(q)
            groove_line(f, pts, r=0.075, k=0.04, sink=0.035, max_gap=1.0)
    # back: one curtain of hair from the nape over the collar and the cloak to between the shoulder blades,
    # parted at the bottom into five locks ending in points at different heights
    lt = config.fdm_pick(0.6, 0.85)
    C0 = J["chest"]
    NL = 5
    hw = 1.95
    zend = [1.1, 0.4, -0.1, 0.5, 1.2]
    cxs = np.linspace(-hw, hw, NL + 1)
    cxs = (cxs[:-1] + cxs[1:]) / 2
    lw = hw / NL

    def curtain(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - C0[0], Y - C0[1], Z - C0[2]
        lx = (Rc[0, 0] * dx + Rc[1, 0] * dy + Rc[2, 0] * dz) / s
        ly = (Rc[0, 1] * dx + Rc[1, 1] * dy + Rc[2, 1] * dz) / s
        lz = (Rc[0, 2] * dx + Rc[1, 2] * dy + Rc[2, 2] * dz) / s
        wid = np.interp(lz, [-6.0, 1.5, 3.0, 4.2, 5.3, 6.4, 7.4], [hw, hw, 2.0, 1.85, 1.85, 1.7, 1.2])
        j = np.clip(np.floor((lx + hw) / (2 * lw)), 0, NL - 1).astype(int)
        fr = (lx - np.asarray(cxs)[j]) / lw
        hem = np.asarray(zend)[j] + config.fdm_pick(1.0, 0.35) * fr * fr  # FDM: blunt lock ends
        yreq = np.interp(lz, [1.0, 3.0], [2.4, 1.4])  # behind the cloak and the collar
        d = np.maximum.reduce([np.abs(lx) - wid, hem - lz, lz - 7.4, yreq - ly])
        return d * s
    blo = np.min([Pc((sx, sy, sz)) for sx in (-3, 3) for sy in (-1, 5) for sz in (-1, 8)], 0)
    bhi = np.max([Pc((sx, sy, sz)) for sx in (-3, 3) for sy in (-1, 5) for sz in (-1, 8)], 0)
    def feather(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        lz = (Rc[0, 2] * (X - C0[0]) + Rc[1, 2] * (Y - C0[1]) + Rc[2, 2] * (Z - C0[2])) / s
        return np.clip(-curtain(X, Y, Z) / 0.7, 0.5, 1.0) * np.clip((7.3 - lz) / 1.6, 0.0, 1.0)  # thins into the cap over the crown
    shell_panel(f, lt, curtain, blo, bhi, k=0.18, taper=feather)
    if not config.FDM:  # strand grooves converging on each lock tip, the partings deeper
        for j in range(NL):
            for o in (-1.0, 0.0):
                if o < -0.9 and j == 0 or o > -0.9 and j % 2:
                    continue
                pts = []
                for lz in np.linspace(6.6 if o < -0.9 else 4.6, zend[j] + 0.6, 14):
                    taper = np.clip((lz - zend[j]) / 2.6, 0.15, 1.0)
                    x = cxs[j] + o * lw * (taper if o > -0.9 else 1.0) + 0.1 * math.sin(lz * 1.1 + j * 1.7)
                    q = f.surface_point(Pc((x, 0.0, lz)), Rc @ np.array([0, 1.0, 0]), t_max=6.0)
                    if q is not None:
                        pts.append(q)
                groove_line(f, pts, r=0.08 if o > -0.9 else 0.095, k=0.07, sink=0.025 if o > -0.9 else 0.035, max_gap=1.3)
    for op, q, k in ears:
        f.apply(q, op, k)
    # ---- ram horns: elliptic section, growth grooves
    INFO["horn_top"] = 0.0
    for sx in (-1, 1):
        hp, hr = horn_spine(P, sx, hs)
        f.add(horn_field(hp, hr, Rh @ np.array([sx * 1.0, 0, 0]), seed + sx), k=0.12)
        INFO["horn_top"] = max(INFO["horn_top"], float(max(q[2] + r for q, r in zip(hp, hr)) - H))
    # ---- right hand, orb and tendrils
    for op, q, k in hand_r:
        f.apply(q, op, k)
    f.add(Sphere(orb_c, R_o), k=0.0)
    if not config.FDM:  # swirling grooves running from pole to pole
        for j in range(4):
            pts = []
            for t in np.linspace(0.04, 0.96, 20):
                lat = math.pi * (t - 0.5)
                lon = 2 * math.pi * j / 4 + 2.4 * t
                pts.append(orb_c + R_o * np.array([math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat)]))
            groove_line(f, pts, r=0.075, k=0.03, sink=0.025, max_gap=1.0)
    wr_r = J[("wrist", -1)]
    u_ = _n(np.cross(rax, (0.2, 0.3, 1.0)))
    v_ = np.cross(rax, u_)
    r_hi, r_lo = config.fdm_pick(0.46, 0.56), config.fdm_pick(0.34, 0.5)
    for j in range(3):  # tendrils: streaming from the underside of the orb, spiralling round the hand to the wrist
        a0 = 2 * math.pi * j / 3
        pts = [orb_c + _n(np.array([math.cos(a0) * 0.7, math.sin(a0) * 0.7, -1.0])) * (R_o - 0.15)]
        for t in np.linspace(0, 1, 13):
            a = a0 + 2 * math.pi * 1.35 * t
            c0 = lerp(rh + rpalm * 0.75, wr_r - rax * 0.45, t)
            rr = 1.2 - 0.3 * t + 0.12 * math.sin(5 * t + j)
            pts.append(c0 + rr * (math.cos(a) * u_ + math.sin(a) * v_))
        n_ = len(pts)
        tube(f, pts, [r_hi + (r_lo - r_hi) * (i / (n_ - 1)) ** 0.7 for i in range(n_)], k=0.1)
        f.add(Cone(pts[-1], pts[-1] - rax * 0.8 + u_ * 0.1, r_lo, rf(0.14)), k=0.06)  # fading wisp end
    INFO["orb_top"] = float(orb_c[2] + R_o - H)
    # ---- left hand and the pact tome
    tome(f, bc, bfwd, bup, seed, sig=(bup, np.array([0, 0, 1.0])))
    for op, q, k in hand_l:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the horns rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tiefling_warlock.py",
#  "items": [
#   {"id": "detail:tiefling_warlock", "name": "Tiefling Warlock", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/tiefling_warlock.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "cape", "coat", "horns", "long hair", "magic effect", "pointed ears", "tail"],
#     "gear": ["orb", "pact tome"],
#     "pose": ["standing"],
#     "race": ["tiefling"],
#     "role": ["warlock"]}}
#  ]}
# ///
