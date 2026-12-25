"""Troglodyte, Medium, 25 mm base: a squat, stinking cave reptile lunging out of the dark on a rocky
cave floor, hunched low over bent legs, jaws gaping in a hiss, the left claw raised high to rake and
the right reaching forward with its talons splayed; a crest of tall spines stands up from its brow
and runs down the neck and back to the tail.

Body (on the Lizardfolk realism kit, `lizardfolk.py`): limbs as swept elliptical sections
(`leg_ops`, `arm_ops`): heavy, bowed thighs on a deep crouch with the left foot forward, calves
bulging behind the shins, deltoid-capped arms; plantigrade feet with four splayed, knuckled toes,
instep scutes, curved talons and a dewclaw (`foot_ops`); long bony clawed hands (`ghoul._hand`). A
stocky, pot-bellied trunk leaning 30 degrees forward with a hump of muscle over the shoulders, a thick
short neck and a heavy tail that leaves the hips low, tapers steadily (no sausage-thick middle) and
sweeps back and round the figure's right side on the ground (a third support). Skin: the Lizardfolk regional scalation (`scale_pass`, laid out along the body axis
by `Spine`): paired rows of keeled osteoderms down the back, ringed whorls round the tail, broad
shingled belly scutes, granules with scattered tubercles on the flanks and limbs, fine granules on
the head, hands and feet.

Head: blunter and deeper than the lizardfolk's crocodile head: a domed braincase with a flat skull
table, a short, deep snout ending in a blunt rostrum with nostrils on raised bosses, bulging jaw
muscles, and the lower jaw dropped open about 30 degrees round the hinge; a hollow mouth with a
thick tongue, a row of hooked teeth along each jaw (fewer, thicker fangs in FDM); deep-set eyes
under a heavy bony brow with lids and slit pupils (resin); a rimmed tympanum. The head crest: a
fan of tall keeled spines (`lizardfolk.Scute`) rising from the brow over the crown, tallest above
the back of the skull, narrow-based so they stand apart as separate quills, splayed alternately, and two backswept rows of short spikes along each cheek behind the jaw hinge.
The crest carries on down the neck and back, then as a double row merging into one along the tail.

Gear: a ragged hide loincloth (front and rear flaps, `ghoul._flap`) on a twisted rope belt with a
knot and hanging tails, and a necklace of stone beads with three fangs.

Base (rocky cave floor): a stalagmite with drip rings behind the left shoulder, a gnawed femur and
a split rib bone in front, a cluster of cave mushrooms by the tail, pebbles.

Engraved HP 13 (SRD 5.1 Troglodyte).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.biped import lerp, rays_points, rope_ops
from detailed.canine import _basis, _n, _smoothstep, _tip
from detailed.ghoul import _flap, _hand
from detailed.kobold import capsule_w, catmull
from detailed.lizardfolk import Scute, Spine, _perp, arm_ops, foot_ops, leg_ops, scale_pass

META = {"name": "Troglodyte", "diam": 25.0, "size": "M", "height": 24.0, "color": (118, 124, 98)}
TAGS = {"category": "monster", "race": "troglodyte", "creature_type": "humanoid", "role": "brute",
        "weapons": [], "gear": ["necklace", "rope belt", "bones", "stalagmite", "mushrooms"],
        "armor": "none",
        "features": ["loincloth", "scales", "claws", "tail", "crest", "spines", "fangs", "open mouth"],
        "pose": "hunched lunge, claw raised"}
HEAD_TOP = None
INFO = {}


# ------------------------------------------------------------------ head
def _jaw(q, hinge, Rj):
    """Local point q of the lower jaw, swung open by Rj about the hinge."""
    q = np.asarray(q, float)
    return hinge + Rj @ (q - hinge)


def head_ops(c, R, gape=30.0):
    """Blunt, deep reptile head, local -Y forward: braincase, skull table, short deep snout and blunt
    rostrum, jaw muscles, and a lower jaw swung open by `gape` degrees. Returns (body, cut, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)  # noqa: E731
    hinge = np.array([0.0, 0.75, -0.55])
    Rj = rot_matrix(gape, 0, 0)
    J = lambda q: _jaw(q, hinge, Rj)  # noqa: E731
    body = [("add", E((0, 0.6, 0.3), (1.75, 1.7, 1.4)), 0.0),                      # domed braincase
            ("add", E((0, 0.05, 0.9), (1.45, 1.65, 0.6)), 0.5),                     # flat skull table
            ("add", E((0, -1.65, 0.05), (1.18, 1.95, 0.78), rot_matrix(-5, 0, 0)), 0.6),  # short deep snout
            ("add", E((0, -3.15, 0.05), (0.92, 0.62, 0.64)), 0.35),                 # blunt rostrum
            ("add", E((0, 0.55, -0.6), (1.62, 1.3, 1.0)), 0.5)]                    # jaw muscles
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.3, 0.7, -0.45), (0.55, 0.95, 0.75)), 0.3))  # angular bone at the hinge
    body.append(("add", E(J((0, -1.45, -0.95)), (1.0, 2.0, 0.52), Rj), 0.2))       # lower jaw, dropped open
    body.append(("add", E(J((0, -3.0, -0.9)), (0.74, 0.52, 0.5), Rj), 0.2))        # chin
    body.append(("add", E(J((0, 0.0, -1.35)), (0.72, 1.1, 0.7), rot_matrix(gape * 0.5, 0, 0)), 0.45))  # throat
    # mouth: a hollow between the open jaws, wedged like the gape
    Rm = rot_matrix(gape * 0.5, 0, 0)
    cut = [("sub", E(_jaw((0, -1.75, -0.72), hinge, Rm), (0.74, 1.85, 0.24 + 0.009 * gape), Rm), 0.12)]
    info = {"P": P, "J": J, "Rj": Rj, "hinge": P(hinge), "crown": P((0, 0.8, 1.6)),
            "head": (P((0, 0.6, 0.2)), P((0, -3.2, -0.3)), 1.9)}
    return body, cut, info


def head_details(f, c, R, info):
    """Features traced onto the finished head: tongue, teeth on both jaws, nostrils, brows, eyes with
    lids and slit pupils, tympana."""
    P, J, Rj = info["P"], info["J"], info["Rj"]
    up, fw = R @ np.array([0, 0, 1.0]), R @ np.array([0, -1.0, 0])
    upj = R @ Rj @ np.array([0, 0, 1.0])
    rf = config.r_feature
    # thick tongue lying in the floor of the mouth
    f.add(Ellipsoid(P(J((0, -1.2, -0.62))), (0.5, 1.3, 0.3), R @ Rj), k=0.1)
    for sx in (-1, 1):
        sd = R @ np.array([sx * 1.0, 0, 0])
        # ---- upper teeth: hooked, hanging from the lip of the upper jaw
        n_up = config.fdm_pick(5, 3)
        for j, y in enumerate(np.linspace(-3.3, -0.6, n_up)):
            q = f.surface_point(P((0, y, -0.45)), sd, t_max=3.0)
            if q is None:
                continue
            ln = (0.72 if j in (1, 3) else 0.5) * config.fdm_pick(1.0, 1.2)
            f.add(Cone(q + up * 0.1 - sd * 0.18, q - up * ln - sd * 0.08 + fw * 0.05, rf(0.36), _tip(0.1)), k=0.04)
        # ---- lower teeth: standing up from the rim of the dropped jaw
        n_lo = config.fdm_pick(4, 2)
        for j, y in enumerate(np.linspace(-3.0, -0.9, n_lo)):
            q = f.surface_point(P(J((0, y, -0.68))), sd, t_max=3.0)
            if q is None:
                continue
            ln = (0.6 if j == 0 else 0.42) * config.fdm_pick(1.0, 1.25)
            f.add(Cone(q - upj * 0.12 - sd * 0.18, q + upj * ln - sd * 0.08, rf(0.34), _tip(0.1)), k=0.04)
        # ---- nostrils on raised bosses at the tip of the snout
        q = f.surface_point(P((sx * 0.38, -3.3, 0.0)), up, t_max=2.5)
        if q is not None:
            f.add(Ellipsoid(q - up * 0.05, (0.3, 0.38, 0.22), R), k=0.12)
            f.sub(Sphere(q + up * 0.14 - fw * 0.05, config.fdm_pick(0.14, 0.22)), k=0.05)
        # ---- eye, deep set under a heavy brow
        ne = _n(R @ np.array([sx * 1.0, -0.35, 0.4]))
        q = f.surface_point(P((sx * 0.3, -0.45, 0.5)), ne, t_max=3.0)
        if q is not None:
            f.add(Ellipsoid(q + up * 0.5 - ne * 0.05 - fw * 0.05, (0.55, 0.38, 1.05), _basis(fw, up)), k=0.18)  # brow
            f.sub(Sphere(q + ne * 0.12, 0.5), k=0.08)  # socket
            ec = q - ne * 0.2
            f.add(Sphere(ec, config.fdm_pick(0.42, 0.46)), k=0.03)  # eyeball
            if not config.FDM:
                f.add(Ellipsoid(ec + up * 0.3 + ne * 0.12, (0.26, 0.24, 0.48), _basis(fw, up)), k=0.08)  # upper lid
                f.add(Ellipsoid(ec - up * 0.32 + ne * 0.1, (0.22, 0.2, 0.42), _basis(fw, up)), k=0.08)  # lower lid
                f.sub(Cone(ec + ne * 0.42 + up * 0.26, ec + ne * 0.42 - up * 0.26, 0.05), k=0.02)  # slit pupil
        # ---- tympanum behind the eye
        nt = _n(R @ np.array([sx * 1.0, 0.25, 0.1]))
        q = f.surface_point(P((sx * 0.4, 1.25, 0.15)), nt, t_max=3.0)
        if q is not None:
            Mt = _basis(nt, up)
            f.add(Ellipsoid(q - nt * 0.12, (0.62, 0.56, 0.24), Mt), k=0.12)
            f.sub(Ellipsoid(q + nt * 0.22, (0.44, 0.4, 0.3), Mt), k=0.05)
    # ---- a low median ridge down the snout
    a, b = f.surface_point(P((0, -0.6, 0)), up, t_max=3.0), f.surface_point(P((0, -2.9, 0)), up, t_max=3.0)
    if a is not None and b is not None:
        f.add(Cone(a - up * 0.12, b - up * 0.12, rf(0.3), rf(0.25)), k=0.25)


# ------------------------------------------------------------------ props
def _bone(ops, a, b, r=0.3):
    """Long bone with knobbed ends lying on the ground."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = _n(b - a)
    sd = np.cross(d, _perp(np.array([0, 0, 1.0]), d))
    ops.append(("add", Cone(a, b, config.r_feature(r), config.r_feature(r * 0.85)), 0.05))
    for p in (a, b):
        for sg in (-1, 1):
            ops.append(("add", Sphere(p + sd * sg * r * 0.7, config.r_feature(r * 1.15)), 0.06))


def _mushroom(ops, c, h, rc, lean, H):
    """Cave mushroom: a tapering stem leaning a little, a domed cap with a rolled rim."""
    c = np.asarray(c, float)
    top = np.array([c[0] + lean[0], c[1] + lean[1], H + h])
    rs = config.fdm_pick(0.34, 0.55) * (0.6 + 0.4 * rc)
    ops.append(("add", Cone(np.array([c[0], c[1], H - 0.2]), top, rs * 1.25, rs), 0.15))
    ax = _n(top - np.array([c[0], c[1], H]))
    ops.append(("add", Ellipsoid(top + ax * 0.15, (rc, rc, max(0.45 * rc, config.fdm_pick(0.35, 0.55))), _basis(ax, (1, 0, 0))), 0.15))


# ------------------------------------------------------------------ build
def build(seed=1313):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.115))
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    g = H + 0.05
    ops = []
    lean = rot_matrix(30, 0, 0)
    pc = Z(0, 1.6, 10.4)
    tor = lambda q: pc + lean @ np.asarray(q, float)  # noqa: E731
    # ---- torso: stocky and pot-bellied, leaning well forward, a hump of muscle over the shoulders
    ops += [("add", Ellipsoid(tor((0, 0, 0)), (3.0, 2.4, 2.2), lean), 0.0),                 # pelvis
            ("add", Ellipsoid(tor((0, -0.6, 2.9)), (3.0, 2.6, 2.5), lean), 1.3),            # pot belly
            ("add", Ellipsoid(tor((0, -0.25, 6.2)), (3.7, 2.65, 2.75), lean), 1.4),         # chest
            ("add", Ellipsoid(tor((0, 1.15, 7.0)), (3.4, 2.1, 2.5), lean), 1.2)]           # shoulder hump
    sh = {sx: tor((sx * 3.85, 0.15, 7.7)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 1.6), 1.0))
        ops.append(("add", Ellipsoid(tor((sx * 1.7, -2.05, 6.7)), (1.65, 0.8, 1.35), lean @ rot_matrix(10, 0, sx * 14)), 0.8))
    neck0 = tor((0, -0.1, 8.7))
    hc = Z(0.0, -5.9, 19.6)
    hR = rot_matrix(-12, 0, -8)
    neck1 = hc + hR @ np.array([0, 1.4, -0.55])
    ops.append(("add", Cone(neck0, neck1, 2.15, 1.75), 0.9))
    hb, hcut, hinfo = head_ops(hc, hR)
    ops += hb
    # ---- legs: a deep, bow-legged crouch, left foot forward
    legs = {1: [tor((2.3, 0.1, -0.4)), Z(4.3, -3.5, 6.5), Z(3.9, -1.6, 1.95)],
            -1: [tor((-2.3, 0.1, -0.4)), Z(-4.5, -0.7, 6.3), Z(-4.1, 2.0, 1.95)]}
    fwd = {1: (0.3, -1.0, 0), -1: (-0.35, -1.0, 0)}
    post = []
    for sx, J in legs.items():
        ops += leg_ops(J, sx)
        b_, c_ = foot_ops(J[2], fwd[sx], g, s=1.0)
        ops += b_
        post += c_
    # ---- tail: thick and heavy, sweeping back and curling round the right side on the ground
    tail_ctrl = [tor((0, 2.0, -0.6)), Z(-0.4, 5.5, 5.6), Z(-1.3, 7.8, 2.5), Z(-3.6, 8.7, 1.45), Z(-6.5, 7.3, 1.0),
                 Z(-8.5, 4.6, 0.95), Z(-9.0, 1.6, 0.9)]
    tail_pts = catmull(tail_ctrl, 6)
    n = len(tail_pts)
    tr = [max(1.95 * (1 - i / (n - 1)) ** 0.95, config.r_haft(0.0) + 0.12) for i in range(n)]
    for i in range(n - 1):
        ops.append(("add", Cone(tail_pts[i], tail_pts[i + 1], tr[i], tr[i + 1]), 0.6 if i < 4 else 0.15))
    # ---- arms: the left raised high to rake, the right reaching forward, talons splayed
    arms = {-1: [sh[-1], Z(-6.6, -3.0, 14.2), Z(-5.6, -6.5, 15.4)],
            1: [sh[1], Z(7.0, -2.2, 18.2), Z(6.4, -4.4, 21.6)]}
    for sx, J in arms.items():
        ops += arm_ops(J, np.array([0.0, -1.0, 0.3]))
    f = field_from_ops(ops, h, pad=2.5)
    for op, p, k in hcut:
        f.apply(p, op, k)
    # ---- regional scales along the body axis
    L_tail = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(tail_pts, axis=0), axis=1))]

    def R_fn(s_, s_root):
        if s_ < s_root:
            return 2.7
        return float(np.interp(s_ - s_root, L_tail, tr))

    def pitch_fn(s_, s_root, R_):
        if s_ < s_root:
            return lerp(0.72, 1.0, float(_smoothstep(-0.5, 1.0, s_ - s_neck_est)))
        return float(np.clip(0.5 * R_, 0.42, 1.0)) * config.fdm_pick(1.0, 1.25)

    spine_ctrl = [neck1, lerp(neck0, neck1, 0.5), neck0, tor((0, 0.3, 6.3)), tor((0, 0.15, 3.1)), tor((0, 0.6, 0.4))]
    s_neck_est = float(np.sum(np.linalg.norm(np.diff(np.array(spine_ctrl[:3]), axis=0), axis=1))) + 0.6
    sp = Spine(spine_ctrl + tail_ctrl, len(tail_ctrl), R_fn, lean @ np.array([0, 1.0, 0]), pitch_fn)
    sp.s_neck = sp.s_of(lerp(neck0, tor((0, 0.3, 6.3)), 0.4))
    limb_caps = [(legs[sx][0] + np.array([sx * 0.6, 0, -0.6]), legs[sx][1], 2.0) for sx in (-1, 1)] \
        + [(legs[sx][1], legs[sx][2], 1.6) for sx in (-1, 1)] \
        + [(legs[sx][2], legs[sx][2] + _n(np.array([*fwd[sx][:2], 0.0])) * 3.5 + np.array([0, 0, -1.2]), 1.6) for sx in (-1, 1)] \
        + [(arms[sx][0] + _n(arms[sx][1] - arms[sx][0]) * 0.8, arms[sx][1], 1.5) for sx in (-1, 1)] \
        + [(arms[sx][1], arms[sx][2], 1.2) for sx in (-1, 1)]
    head_cap = [hinfo["head"]]
    fine = [hinfo["head"]] \
        + [(legs[sx][2] + np.array([0, 0, 1.0]), legs[sx][2] + _n(np.array([*fwd[sx][:2], 0.0])) * 4.0 + np.array([0, 0, -1.5]), 1.5) for sx in (-1, 1)] \
        + [(lerp(arms[sx][1], arms[sx][2], 0.75), arms[sx][2] + _n(arms[sx][2] - arms[sx][1]) * 2.0, 1.0) for sx in (-1, 1)] \
        + [(tail_pts[int(n * 0.8)], tail_pts[-1], 1.2)]
    scale_pass(f, sp, lambda X: capsule_w(X, limb_caps), lambda X: capsule_w(X, head_cap), lambda X: capsule_w(X, fine), seed)
    head_details(f, hc, hR, hinfo)
    top = f.surface_point(hinfo["crown"] + np.array([0, 0, -1.0]), (0, 0, 1))  # before the crest goes on
    HEAD_TOP = float(top[2] - H) if top is not None else None
    for op, p, k in post:
        f.apply(p, op, k)
    # ---- hands: long, bony and taloned, fingers splayed
    hl = OpList()
    _hand(hl, arms[-1][2], _n(arms[-1][2] - arms[-1][1]) + np.array([0, -0.2, 0.25]), np.array([0.5, 0.1, -1.0]),
          s=1.3, spread=17.0, curl=34.0, talon=0.95, thumb_curl=26.0)
    _hand(hl, arms[1][2], np.array([0.05, -0.55, 1.0]), np.array([-0.2, -1.0, 0.1]),
          s=1.3, spread=19.0, curl=30.0, talon=0.95, thumb_curl=22.0)
    for op, p, k in hl.ops:
        f.apply(p, op, k)

    # ---- crest: a fan of tall spines on the head, then down the neck and back and along the tail
    rng = np.random.default_rng(seed + 11)
    t_bl = config.fdm_pick(0.82, 1.08)
    crest = []

    def add_scute(q, outw, tg, hh, step, lat, lean_b, wf=0.28):
        tip = q + _n(outw + tg * lean_b) * hh + lat * rng.uniform(-0.06, 0.06)
        r0 = step * 0.5 + wf * hh
        t0 = config.fdm_pick(0.95, 1.2) + 0.06 * min(hh, 1.6)
        f.add(Scute(q - outw * 0.45 - tg * step * 0.1, tip, r0, config.fdm_pick(0.36, 0.5), t0, t_bl, t_bl,
                    side=tg + lat * rng.uniform(-0.1, 0.1), rr=0.1), k=0.18)
        if not config.FDM and 0.9 < hh < 1.4:  # growth striations down each face of the mid-height spines
            for sg in (-1, 1):
                for o in (-0.22, 0.2):
                    a0 = q + outw * 0.15 + tg * (o * step) + lat * sg * (t0 * 0.42)
                    f.sub(Cone(a0, lerp(a0, tip, 0.7) + lat * sg * (-0.12), 0.06), k=0.02)

    # head fan: from the brow back over the crown, tallest above the back of the skull
    P = hinfo["P"]
    hup, hfw = hR @ np.array([0, 0, 1.0]), hR @ np.array([0, -1.0, 0])
    hlat = hR @ np.array([1.0, 0, 0])
    # (narrow bases, so the spines stand apart as separate quills joined only low down by skin; each
    # splayed a little to alternate sides like a real reptile's crest)
    for j, (y, hh) in enumerate(((-0.75, 0.9), (-0.05, 1.5), (0.65, 2.1), (1.35, 2.5), (2.05, 2.2))):
        q = f.surface_point(P((0, y, 0.0)), hup, t_max=4.0)
        if q is not None:
            outw = _n(hup - hfw * 0.1 + hlat * (0.07 if j % 2 else -0.07))
            crest.append((q, outw, -hfw, hh * (1 + rng.uniform(-0.05, 0.05)), 0.5, hlat, 0.6 + 0.12 * y, 0.13))
    # cheek spikes: two backswept rows behind the jaw hinge on each side
    for sx in (-1, 1):
        sd = hR @ np.array([sx * 1.0, 0, 0])
        for j, (y, z, hh) in enumerate(((1.1, 0.35, 0.9), (1.75, 0.2, 1.1), (2.3, 0.0, 0.8), (1.2, -0.55, 0.7), (1.85, -0.75, 0.75))):
            q = f.surface_point(P((sx * 0.5, y, z)), _n(sd + hup * 0.15), t_max=3.5)
            if q is None:
                continue
            outw = _n(sd * 0.85 + hup * 0.25)
            crest.append((q, outw, _n(-hfw - hup * 0.1), hh, 0.6, hup, 1.1))
    sig_s = 0.5
    while True:  # neck and back: one per osteoderm row, on the midline
        s_ = float(np.interp(sig_s, sp.sig, sp.S))
        if s_ > sp.s_root - 0.3:
            break
        i = int(np.searchsorted(sp.S, s_))
        p, tg, outw, lat = sp.P[i], sp.T[i], sp.D[i], sp.L[i]
        u = s_ / sp.s_root
        q = f.surface_point(p, outw, t_max=5.0)
        if q is not None and s_ > 0.6:
            hh = float(np.interp(u, (0.0, 0.15, 0.35, 0.6, 1.0), (1.8, 1.7, 1.3, 1.0, 0.85))) * (1 + rng.uniform(-0.1, 0.1))
            crest.append((q, outw, tg, hh, sp.ps[i], lat, 0.5 + 0.35 * u))
        sig_s += 1.0
    n_col = config.fdm_pick(14, 10)
    s_end = sp.S[-1]
    while True:  # tail: paired on the two dorsal-most columns, merging into one row
        s_ = float(np.interp(sig_s, sp.sig, sp.S))
        if s_ > s_end - 1.5:
            break
        i = int(np.searchsorted(sp.S, s_))
        p, tg, D_, L_ = sp.P[i], sp.T[i], sp.D[i], sp.L[i]
        u = (s_ - sp.s_root) / (s_end - sp.s_root)
        if sp.R[i] < config.fdm_pick(0.7, 0.85):
            break
        hh = float(np.interp(u, (0.0, 0.15, 0.5, 1.0), (0.95, 1.15, 0.8, 0.55))) * (1 + rng.uniform(-0.08, 0.08))
        for sg in ((0.0,) if u > 0.45 else (-1.0, 1.0)):
            ang = sg * math.pi / n_col
            d = _n(math.cos(ang) * D_ + math.sin(ang) * L_)
            q = f.surface_point(p, d, t_max=5.0)
            if q is None:
                continue
            outw = _n(D_ + d * 0.6)
            crest.append((q, outw, tg, hh * (0.85 if sg else 1.0), sp.ps[i], _n(np.cross(tg, outw)), 0.6 + 0.3 * u))
        sig_s += 1.0
    for c_ in crest:  # placed first, added after: a spine leaning over the next station would catch its ray
        add_scute(*c_)

    # ---- hide loincloth on a rope belt
    belt_c = tor((0, 0.0, 1.1))
    belt = rays_points(f, [(belt_c, lean @ np.array([math.cos(a), math.sin(a), 0.0])) for a in np.radians(np.arange(0, 360, 12))],
                       off=-0.05, t_max=7.0)
    th = config.fdm_pick(0.9, 1.3)
    ftop = f.surface_point(belt_c + np.array([0, 0, -0.4]), (0, -1.0, 0), t_max=7.0)
    hide = []
    if ftop is not None:
        hide.append(_flap(ftop + np.array([0, -0.05, 0]), np.array([1.0, 0, 0]), np.array([0, -1.0, 0]), 3.6, 1.6, 2.1, th,
                          config.fdm_pick(0.32, 0.25), 2.2, seed + 7, cup=0.07, lean=0.25, jag=config.fdm_pick(0.45, 0.3)))
    rtop = f.surface_point(belt_c + np.array([1.5, 0, -0.4]), _n((0.45, 1.0, 0)), t_max=7.0)
    if rtop is not None:
        hide.append(_flap(rtop, _n((1.0, -0.45, 0)), _n((0.45, 1.0, 0)), 3.4, 1.0, 1.35, th,
                          config.fdm_pick(0.28, 0.22), 1.6, seed + 9, cup=0.12, lean=0.18, jag=config.fdm_pick(0.4, 0.3)))
    for hd in hide:
        f.add(hd, k=0.12)
    loop = [p for p, _n_ in belt] + [belt[0][0]]
    for op, p, k in rope_ops(loop, config.fdm_pick(0.42, 0.6), twist=3.2):
        f.apply(p, op, k)
    kn = f.surface_point(belt_c, (0.6, -1.0, 0))
    if kn is not None:
        f.add(Sphere(kn + _n((0.6, -1.0, 0)) * 0.3, 0.75), k=0.15)
        for dx in (-0.35, 0.35):
            for op, p, k in rope_ops([kn + np.array([dx, -0.35, -0.3]), kn + np.array([dx * 1.5, -0.9, -2.4])], config.r_feature(0.36)):
                f.apply(p, op, k)
    # ---- necklace of stone beads with three fangs, hanging forward off the leaning chest
    neck_c = lerp(neck0, neck1, 0.1)
    nl = rays_points(f, [(neck_c, _n((math.cos(a) * 1.0, -0.35 + math.sin(a) * 0.95, -0.7 + 0.2 * math.sin(a))))
                         for a in np.radians(np.arange(195, 346, 10))], off=0.1, t_max=6.0)
    if len(nl) > 2:
        for op, p, k in rope_ops([p for p, _n_ in nl], config.fdm_pick(0.32, 0.55), twist=3.0):
            f.apply(p, op, k)
        mid = len(nl) // 2
        for i, (p, nv) in enumerate(nl[1:-1], start=1):
            down = _n(np.array([0, 0, -1.0]) + nv * 0.6)
            if i in (mid - 3, mid, mid + 3):
                ln = 1.0 + (0.35 if i == mid else 0.0)
                m1 = p + down * ln * 0.55 + nv * 0.12
                t1 = m1 + _n(down + nv * 0.7) * ln * 0.5
                f.add(Cone(p + down * 0.1, m1, config.r_feature(0.42), config.r_feature(0.33)), k=0.04)
                f.add(Cone(m1, t1, config.r_feature(0.33), _tip(0.18)), k=0.02)
            elif i % 2 == 0:  # knobbly stone beads
                f.add(Ellipsoid(p + nv * 0.14 + down * 0.12, (config.r_feature(0.4), config.r_feature(0.34), config.r_feature(0.36)),
                                rot_matrix(i * 37, i * 19, 0)), k=0.04)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()

    # ---- ground: stalagmite, bones, cave mushrooms, pebbles
    rng = np.random.default_rng(seed)
    stone = Noise3(0.6, seed + 5)
    gops = []
    sx_, sy_ = 7.2, 4.6
    tip = np.array([sx_ - 0.3, sy_ + 0.2, H + 7.5])
    gops.append(("add", Displace(Cone((sx_, sy_, H - 0.2), tip, 1.7, config.r_feature(0.45)), lambda X, Y, Z_: 0.08 * stone(X, Y, Z_), 0.08), 0.0))
    gops.append(("add", Ellipsoid((sx_, sy_, H + 0.15), (2.3, 2.0, 0.6)), 0.4))
    for t in (0.22, 0.47):
        c = np.array([sx_ - 0.3 * t, sy_ + 0.2 * t, H + 7.5 * t])
        rr = 1.7 * (1 - t) + 0.1
        ring = [c + np.array([rr * math.cos(q), rr * math.sin(q), 0.0]) for q in np.linspace(0, 2 * math.pi, 15)]
        for a_, b_ in zip(ring[:-1], ring[1:]):
            gops.append(("add", Cone(a_, b_, config.fdm_pick(0.28, 0.5)), 0.08))
    _bone(gops, (-1.8, -7.6, H + 0.32), (2.0, -9.2, H + 0.32), 0.34)        # gnawed femur
    _bone(gops, (-3.6, -5.2, H + 0.25), (-5.6, -7.6, H + 0.25), 0.24)       # rib
    for (x, y, hh, rc, ln) in ((-1.6, 6.0, 1.6, 0.85, (0.2, -0.1)), (-0.6, 6.9, 1.1, 0.65, (0.25, 0.2)),
                               (0.4, 5.9, 0.8, 0.5, (0.2, -0.2)), (-2.3, 7.2, 0.7, 0.5, (-0.2, 0.15))):
        _mushroom(gops, (x, y), hh, rc, ln, H)
    for (x, y, r) in [(-9.6, -4.6, 0.9), (-8.4, -6.6, 0.6), (9.6, -3.4, 0.7), (4.6, 9.2, 0.75), (2.6, -6.2, 0.5), (8.6, 0.4, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H - 0.1), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.12), pad=0.8)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (crest spines excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/troglodyte.py",
#  "items": [
#   {"id": "detail:troglodyte", "name": "Troglodyte", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/troglodyte.jpg", "hp": 13, "armor_class": 11, "challenge": 0.25, "stat_block": "Troglodyte (Monster Manual 2014)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing", "slashing"],
#     "environment": ["caves", "underdark"],
#     "features": ["claws", "crest", "fangs", "loincloth", "open mouth", "scales", "spines", "tail"],
#     "gear": ["bones", "mushrooms", "necklace", "rope belt", "stalagmite"],
#     "pose": ["hunched lunge, claw raised"],
#     "race": ["troglodyte"],
#     "role": ["brute"]}}
#  ]}
# ///
