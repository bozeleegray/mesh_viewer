"""Tabaxi Rogue (#33), Medium, 25 mm base: a lithe cat-folk swashbuckler in a fencing lunge, the left foot
forward, the right leg stretched back, the right arm thrusting a curved scimitar and the left hand held
back at the hip with a reversed main-gauche parrying dagger.

Head: a feline skull with a short muzzle (two whisker pads, a philtrum groove, a triangular nose pad with
nostril dimples, a small chin), big almond eyes with lids and slit pupils, a brow ridge, cheek ruffs of
tapered fur tufts, whisker roots, and tall cupped ears with inner fur tufts (a gold hoop in the left
one). A knotted bandana: a cloth cap with its edge across the forehead above the brows, in front of the
ears and under them at the back, holes cut round the ears, and two tails streaming back and resting on
the shoulders. Digitigrade legs (thigh, knee, raised hock, long foot) in loose trousers tucked into
wraps at the hock, with leather foot-wraps, toe pads and claws. A linen shirt open at the neck over
chest fur, a leather vest open at the front with a stitched edge and hanging strap tabs, a wide belt
with a square buckle, a pouch and an empty curved scabbard. Furred forearms and hands with claws, tabby
stripes, and a raised, curling, furred tail. Flagstone base.

Realism pass: muscled arms and legs from the bandit kit (detailed/bandit_kit.py), slimmed for a lithe build
(arms sleeve=0.84, legs trouser=0.82), under the shirt and trousers; the cat head and long feet are unchanged.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Prim, Sphere, rot_matrix
from detailed.biped import grad, lerp, limb_ops, tube
from detailed.canine import FlatCone, FurRegion, _basis, _n, fur_pass
from detailed import bandit_kit as kit
from detailed.folk import Torus
from detailed.human import (Blade, Diff, add_strap, dagger_ops, fist_ops, grip_wrap, sleeve_folds, solve_pose,
                            surface_ring, torso_ops)

META = {"name": "Tabaxi Rogue", "diam": 25.0, "size": "M", "height": 32.0, "color": (150, 130, 100)}
TAGS = {"category": "hero", "race": "tabaxi", "creature_type": "humanoid", "role": "rogue",
        "weapons": ["scimitar", "dagger"], "gear": ["belt", "pouch", "scabbard", "earring"], "armor": "leather",
        "features": ["bandana", "whiskers", "fur", "stripes", "claws", "tail", "digitigrade"],
        "pose": "lunging"}
INFO = {}
CROWN = 32.0
CRANIUM = (1.75, 1.85, 1.6)
HEAD_SC = 1.05
S = 1.12


def rf(r):
    return config.r_feature(r)


# ------------------------------------------------------------------ pose
def level_head(J, pitch=2.0, yaw=0.0):
    """Head frame held level and facing forward whatever the torso does; cat head centre and crown."""
    J = dict(J)
    hs = J["hs"]
    Rh = rot_matrix(pitch, 0, yaw)
    J["Rh"] = Rh
    J["head"] = J["neck"] + Rh @ np.array([0, -0.15, 0.55 * J["s"] + 2.05 * hs])
    sc = hs * HEAD_SC
    C = J["head"] + Rh @ np.array([0, -0.1 * hs, -0.45 * hs])
    ext = math.sqrt(sum((Rh[2, i] * r) ** 2 for i, r in enumerate(CRANIUM))) * sc
    J["cat_c"], J["cat_s"] = C, sc
    J["crown"] = np.array([C[0], C[1], C[2] + ext])
    return J


def make_J(p):
    return level_head(solve_pose(p))


def pose(H):
    g = H - 0.15
    zh = g + 2.76  # hock centre: the heel is 2.2 mm above the ground
    p = {"scale": S, "pelvis": (0.0, 2.0, 0.0), "pelvis_rot": (4, 0, 8), "chest_rot": (11, 0, 12),
         "head_rot": (0, 0, 0),
         "ankle": {1: (2.0, -3.2, zh), -1: (-2.2, 7.8, zh)},
         "toe": {1: (0, -1, 0), -1: (0, -1, 0)},
         "knee_pole": {1: (0.05, -1.0, 0.0), -1: (-0.05, -0.5, -0.4)},
         "hand": {1: (3.5, 2.6, H + 13.0), -1: (-2.8, -5.0, H + 18.5)},
         "elbow_pole": {1: (0.7, 1.0, -0.4), -1: (-0.6, 0.2, -0.6)}}
    J0 = make_J(p)
    p["pelvis"] = (0.0, 2.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ head
def cat_head_ops(c, R, s):
    """Feline head (local -Y forward, +X the figure's left). Returns (body ops, detail ops, ear/fur ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ (np.asarray(q, float) * s)
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * s, R if rr is None else R @ rr)
    body = [("add", E((0, 0, 0), CRANIUM), 0.0),  # rounded cranium
            ("add", E((0, -0.75, -0.95), (1.2, 1.15, 0.7)), 0.5 * s),  # jaw mass
            ("add", E((0, -1.5, 0.62), (1.3, 0.45, 0.28)), 0.3 * s),  # brow ridge
            ("add", E((0, -1.8, -0.3), (0.5, 0.6, 0.5)), 0.3 * s),  # nose bridge
            ("add", E((0, -1.8, -1.28), (0.5, 0.45, 0.35)), 0.25 * s)]  # chin
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.98, -0.8, -0.78), (0.85, 0.95, 0.75)), 0.5 * s))  # cheeks
        body.append(("add", E((sx * 0.55, -1.95, -0.72), (0.62, 0.55, 0.5)), 0.2 * s))  # whisker pads
        body.append(("add", E((sx * 0.85, -1.45, 0.58), (0.55, 0.38, 0.2), rot_matrix(0, -sx * 14, 0)), 0.2 * s))  # brow arches
    det = []
    # nose pad with nostril dimples; philtrum and the Y of the mouth
    det.append(("add", E((0, -2.5, -0.42), (0.35, 0.25, 0.22)), 0.1 * s))
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.14, -2.72, -0.46)), 0.1), 0.04))
    det.append(("sub", Cone(P((0, -2.62, -0.58)), P((0, -2.5, -1.0)), 0.08), 0.05))
    for sx in (-1, 1):
        det.append(("sub", Cone(P((0, -2.5, -1.0)), P((sx * 0.55, -2.25, -1.12)), 0.06), 0.04))
    eyes = []
    for sx in (-1, 1):
        sl = rot_matrix(0, -sx * 15, 0)  # almond slant: outer corner up
        ec = P((sx * 0.82, -1.5, 0.12))
        eyes.append(ec)
        det.append(("sub", E((sx * 0.82, -1.58, 0.12), (0.62, 0.34, 0.36), sl), 0.1))  # almond socket
        det.append(("add", Sphere(ec, 0.42 * s * 0.95), 0.03))  # eyeball
        det.append(("add", E((sx * 0.82, -1.7, 0.44), (0.58, 0.28, 0.15), sl), 0.07))  # upper lid
        det.append(("add", E((sx * 0.82, -1.69, -0.2), (0.5, 0.25, 0.1), sl), 0.06))  # lower lid
        if not config.FDM:  # vertical slit pupil (too fine for FDM)
            det.append(("sub", Cone(P((sx * 0.82, -1.93, -0.12)), P((sx * 0.82, -1.93, 0.38)), 0.07), 0.03))
        # whisker roots: three tiny dots on each pad
        for dv in ((0.55, -0.8, 0.25), (0.85, -0.5, -0.1), (0.5, -0.8, -0.45)):
            dv = _n(np.array([dv[0] * sx, dv[1], dv[2]]) / np.array([0.62, 0.55, 0.5]))
            q = np.array([sx * 0.55, -1.95, -0.72]) + dv * np.array([0.62, 0.55, 0.5])
            det.append(("add", Sphere(P(q), rf(0.1)), 0.02))
    fx = []
    # cheek ruffs: four tapered fur tufts per side flaring out and down below the ears
    for sx in (-1, 1):
        for i in range(4):
            b = (sx * (1.3 + 0.02 * i), -0.45 - 0.1 * i, -0.2 - 0.28 * i)
            tp = (sx * (2.3 + 0.18 * (i % 2) - 0.1 * i), -0.15 + 0.3 * i, -0.75 - 0.4 * i)
            fx.append(("add", Cone(P(b), P(tp), rf(0.35), rf(0.2)), 0.1))
    # ears: tall flat triangles, cupped, with inner tufts
    ear_t = config.fdm_min(0.82, 1.2)
    ears = []
    fwd = R @ np.array([0, -1.0, 0])
    for sx in (-1, 1):
        a_l = _n(np.array([sx * math.sin(math.radians(20)), -0.12, math.cos(math.radians(20))]))
        b0 = P((sx * 0.95, 0.25, 0.85))
        ax = R @ a_l
        tip = b0 + ax * 1.9 * s
        wd = R @ np.array([1.0, 0, 0])
        ne = _basis(tip - b0, wd)[:, 0]
        if ne @ fwd < 0:
            ne = -ne
        fx.append(("add", FlatCone(b0, tip, 0.75 * s, rf(0.2), ear_t, side=wd, rr=0.3 * ear_t), 0.2))
        cup_c = b0 + ax * 0.95 * s + ne * (ear_t / 2 + 0.14)
        fx.append(("sub", Ellipsoid(cup_c, np.array([0.4 * s, 0.26, 0.8 * s]), _basis(ax, ne)), 0.1))
        for j, (hh, wx) in enumerate(((0.5, -0.1), (0.9, 0.08), (1.3, -0.05))):  # inner fur tufts
            q0 = b0 + ax * hh * s + wd * wx * s + ne * (ear_t / 2 - 0.1)
            fx.append(("add", Cone(q0, q0 + ax * 0.45 * s + ne * 0.15, rf(0.32), rf(0.15)), 0.08))
        ears.append({"sx": sx, "b0": b0, "tip": tip, "ax": ax, "wd": wd, "ne": ne, "t": ear_t})
    # small gold hoop hanging from the lower rim of the left ear
    e = ears[1]
    rim = e["b0"] + e["ax"] * 0.2 * s + e["wd"] * 0.62 * s
    fx.append(("add", Torus(rim - e["ax"] * 0.22, e["wd"], 0.4, max(0.3, rf(0.18))), 0.1))
    info = {"P": P, "eyes": eyes, "nose": P((0, -2.5, -0.42)), "ears": ears, "C": C, "R": R, "s": s,
            "skull": P((0, 0.8, 0.1)), "muzzle": P((0, -2.0, -0.7))}
    return body, det, fx, info


class Bandana(Prim):
    """Cloth cap over the top and back of the skull: the outer skull ellipsoid pushed out by `off`, kept above
    a plane tilted from the forehead (above the brows) to the nape, with a hole cut round each ear."""

    def __init__(self, C, R, s, off, cutters, zf=0.98, yf=-1.7, slope=-0.44):
        self.C, self.R, self.s, self.off = np.asarray(C, float), np.asarray(R, float), float(s), float(off)
        self.rad = np.array(CRANIUM) * s + off
        self.cutters, self.zf, self.yf, self.slope = cutters, zf, yf, slope

    def bbox(self):
        e = self.rad.max() + 0.3
        return self.C - e, self.C + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.C[0], Y - self.C[1], Z - self.C[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        a, b, c = self.rad
        k0 = np.sqrt((lx / a) ** 2 + (ly / b) ** 2 + (lz / c) ** 2)
        k1 = np.sqrt((lx / a ** 2) ** 2 + (ly / b ** 2) ** 2 + (lz / c ** 2) ** 2) + 1e-9
        d = k0 * (k0 - 1.0) / k1
        zp = (self.zf + self.slope * (ly / self.s - self.yf)) * self.s
        d = np.maximum(d, (zp - lz) / math.sqrt(1 + self.slope ** 2))
        for cu in self.cutters:
            d = np.maximum(d, -cu(X, Y, Z))
        return d


def bandana_rim(C, R, s, off, zf=0.98, yf=-1.7, slope=-0.44, n=48):
    """Points round the bandana edge (plane x offset skull ellipsoid) with their azimuth."""
    a, b, c = np.array(CRANIUM) * s + off
    pts = []
    for ph in np.linspace(0, 2 * math.pi, n, endpoint=False):
        y = b * math.sin(ph)
        for _ in range(8):
            z = (zf + slope * (y / s - yf)) * s
            r = math.sqrt(max(1 - (z / c) ** 2, 0.05))
            y = b * r * math.sin(ph)
        x = a * r * math.cos(ph)
        pts.append((np.asarray(C, float) + R @ np.array([x, y, z]), ph))
    return pts


# ------------------------------------------------------------------ tail
TAIL_YZ = [(0, 0), (1.2, 0.2), (2.4, 0.9), (3.1, 2.0), (3.4, 3.3), (3.1, 4.6), (2.4, 5.7), (1.6, 6.4), (0.7, 6.6), (0.1, 6.2)]


def tail_points(J):
    pel, Rp, s = J["pelvis"], J["Rp"], J["s"]
    root = pel + (Rp @ np.array([0.0, 2.0, 0.7])) * s
    pts = []
    for i, (y, z) in enumerate(TAIL_YZ):
        pts.append(root + np.array([-0.3 * math.sin(i * 0.7), y, z]))
    return pts


# ------------------------------------------------------------------ weapons
def scimitar(f, c, d, blade_len):
    """Scimitar gripped at c with the blade along d; returns the tip. Applied to field f.
    The blade plane is tilted 45 degrees so its width shows from the front and the side and its curve
    deflects the tip toward the spine."""
    d = _n(d)
    up = np.array([0, 0, 1.0])
    w = _n(np.cross(up, d))  # toward +x: the spine side
    e = _n(w + up)  # in-plane curve direction
    nrm = _n(np.cross(d, e))
    vw = _n(np.cross(nrm, d))  # blade width direction
    g0 = c + d * 1.05
    rh = config.r_haft(0.45)
    f.add(Cone(c - d * 1.2, g0, rh * 0.95, rh), k=0.05)  # grip
    grip_wrap(f, c - d * 0.1, d, 2.1, rh, turns=4)
    f.add(Sphere(c - d * 1.4, 0.55), k=0.08)  # round pommel
    # crossguard: a 2.2 mm bar with quillons curving toward the blade
    f.add(Cone(g0 - vw * 1.1, g0 + vw * 1.1, rf(0.3)), k=0.08)
    for sg in (-1, 1):
        e0 = g0 + vw * sg * 1.1
        f.add(Cone(e0, e0 + vw * sg * 0.15 + d * 0.5, rf(0.3), rf(0.3)), k=0.06)
    t_ = config.fdm_min(0.62, 1.1)
    ts = np.linspace(0, 1, 7)
    pts = [g0 + d * 0.12 + d * blade_len * u + e * (2.12 * u ** 2) for u in ts]
    hwm = config.fdm_pick(0.0, 0.55)
    hw = [max(x, hwm) for x in (0.45, 0.62, 0.8, 0.92, 1.0, 0.62, 0.0)]
    f.add(Blade(pts, hw, t_, nrm), k=0.04)
    if not config.FDM:  # fuller grooves on both faces over the first 60 %
        for sg in (-1, 1):
            a = pts[0] + d * 0.3 + nrm * sg * (t_ / 2 + 0.05)
            b = pts[3] + nrm * sg * (t_ / 2 + 0.05)
            f.sub(Cone(a, b, 0.12), k=0.03)
    return pts[-1]


def main_gauche(c, ax, flat):
    """Reversed parrying dagger with a wide guard and a side ring; returns ops."""
    ax = _n(ax)
    ops = dagger_ops(c, ax, flat, blade=3.5, s=1.0, guard=False)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    g0 = np.asarray(c, float) + ax * 1.0
    ops.append(("add", Cone(g0 - wd * 1.4, g0 + wd * 1.4, rf(0.3)), 0.08))
    for sg in (-1, 1):
        ops.append(("add", Sphere(g0 + wd * sg * 1.42, rf(0.36)), 0.06))
    ops.append(("add", Torus(g0 + wd * 1.55 + ax * 0.15, ax, 0.5, rf(0.17)), 0.06))  # side ring
    return ops


def shoulder_fix(J, ops, s_used, r_arm):
    """Drop the shared kit's deltoid spheres and trapezius ellipsoid; add a sloping shoulder: an ellipsoid at
    each shoulder joint and a trapezius cone from the neck base."""
    s = J["s"]
    keep = []
    for i, (op, q, k) in enumerate(ops):
        if i == 3:
            continue
        if isinstance(q, Sphere) and any(np.linalg.norm(q.c - J[("sh", sx)]) < 0.6 for sx in (-1, 1)):
            continue
        if i in (5, 8) and isinstance(q, Ellipsoid):  # flatter pectorals
            q = Ellipsoid(q.c + J["Rc"] @ np.array([0, 0.3, 0.0]) * s, q.rad * np.array([1.0, 0.55, 0.75]), q.R)
        keep.append((op, q, k))
    nb = J["neck"] - J["Rc"] @ np.array([0, 0, 0.4])
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        inward = _n(J["neck"] - sh)
        c = sh + np.array([0, 0, -0.25]) + inward * 0.2
        keep.append(("add", Ellipsoid(c, np.array([0.95, 0.85, 0.75]) * 1.3 * r_arm, J["Rc"]), 0.6))
        keep.append(("add", Cone(nb, sh, 0.9 * s_used, 0.8 * s_used), 0.8))
    return keep


# ------------------------------------------------------------------ model
def build(seed=33):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.103))
    p, g = pose(H)
    J = make_J(p)
    s = J["s"]
    Rp, Rc, Rh = J["Rp"], J["Rc"], J["Rh"]
    pel, chest = J["pelvis"], J["chest"]
    Pc = lambda q: chest + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    fwd_c = Rc @ np.array([0, -1.0, 0])
    up_c = Rc @ np.array([0, 0, 1.0])
    lo = np.array([-R_top - 1.0, -R_top - 1.0, H - 1.0])
    hi = np.array([R_top + 1.0, R_top + 1.0, H + 36.5])
    fA = Field(lo, hi, h)  # skin, fur
    fB = Field(lo, hi, h)  # clothing, gear

    def run(f, ops, pad=2.5):
        for op, q, k in ops:
            q.pad = max(q.pad, pad)
            f.apply(q, op, k)

    # =============================================================== skin layer (A)
    skin = []
    skin += shoulder_fix(J, torso_ops(J, belly=0.0, chest_mul=0.85)[:-1], s, 0.75 * s)
    neck_a = J["neck"] + (Rh @ np.array([0, 0.05, 1.1])) * s
    skin.append(("add", Cone(Pc((0, 0.35, 2.4)), neck_a, 1.02 * s, 0.92 * s), 0.5))  # slim cat neck
    legs = {}
    for sx in (-1, 1):
        hp, kn, hk = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        fw = _n(np.array([0.1 * sx, -1.0, 0.0]))
        ball = np.array([hk[0] + fw[0] * 1.9, hk[1] + fw[1] * 1.9, g + 0.5])
        legs[sx] = (hp, kn, hk, ball, fw)
        # realism pass: the bandit kit's muscled leg (quadriceps, hamstrings, kneecap, calf, Achilles)
        # from the hip to the raised hock, slimmed for a lithe cat; the long foot stays a tapered limb
        skin += kit.leg_ops(J, sx, trouser=0.82)
        skin += limb_ops([hk, ball], [0.5 * s, 0.45 * s], k=0.4)
    # arms
    rh_c, lh_c = J[("hand", -1)], J[("hand", 1)]
    for sx in (-1, 1):
        sh, el, wr, hd = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        # realism pass: the bandit kit's arm (deltoid heads, biceps, triceps, olecranon, forearm groups,
        # flattened wrist) in place of plain cones, slimmed (sleeve < 1) for a lithe build
        skin += kit.arm_ops(J, sx, sleeve=0.84, bare_forearm=False)
        skin.append(("add", Cone(wr, hd, 0.45 * s, 0.42 * s), 0.2))
    # sword hand direction and the length that keeps the tip inside the base
    yaw, elev = math.radians(30), math.radians(22)
    dB = np.array([math.sin(yaw) * math.cos(elev), -math.cos(yaw) * math.cos(elev), math.sin(elev)])
    blen = 8.0
    wB = _n(np.cross((0, 0, 1.0), dB))
    while blen > 7.5:
        tip = rh_c + dB * (1.2 + blen) + wB * 1.5
        if math.hypot(tip[0], tip[1]) < R_top - 1.0:
            break
        blen -= 0.25
    blen = max(blen, 7.5)
    INFO["blade_len"] = blen
    bkR = _n(np.array([-0.7, 0.0, 0.7]))
    fb_r, fd_r = fist_ops(rh_c, dB, bkR, s=0.9)
    dL = _n(np.array([0.55, 0.75, 0.45]))
    bkL = _n(np.array([1.0, 0.0, 0.4]))
    fb_l, fd_l = fist_ops(lh_c, dL, bkL, s=0.9)
    skin += fb_r + fb_l
    # head and ears
    hc, hsc = J["cat_c"], J["cat_s"]
    hb, hdet, hfx, hinfo = cat_head_ops(hc, Rh, hsc)
    skin += hb
    # tail
    tpts = tail_points(J)
    n_t = len(tpts)
    trad = [max(0.75 - 0.25 * (i / (n_t - 1)), config.r_haft(0.5)) for i in range(n_t)]
    skin += limb_ops(tpts, trad, k=0.15, knuckle=1.0)
    skin.append(("add", Sphere(tpts[-1], config.r_haft(0.5)), 0.1))
    run(fA, skin)
    # ---- fur
    P = hinfo["P"]
    regions = [FurRegion([(P((0, 1.0, 0.2)), P((0, -1.8, -0.5)), 2.9 * hsc), (P((0, -1.9, -0.7)), P((0, -2.3, -0.8)), 1.4 * hsc)],
                         Rh @ np.array([0, 1.0, 0.3]), 0.36, 2.4, 0.10, seed),
               FurRegion([(J[("sh", sx)], J[("hand", sx)], 1.4 * s) for sx in (-1, 1)], (0, 0.2, -1.0), 0.4, 2.6, 0.14, seed + 1),
               FurRegion([(Pc((0, -1.9, 2.4)), Pc((0, -2.2, 0.2)), 1.1 * s)], (0, 0.2, -1.0), 0.36, 2.4, 0.08, seed + 5),
               FurRegion([(tpts[i], tpts[i + 1], trad[i] + 0.6) for i in range(n_t - 1)],
                         tpts[-1] - tpts[0], 0.4, 2.6, 0.14, seed + 2),
               FurRegion([(legs[sx][2], legs[sx][3], 1.3 * s) for sx in (-1, 1)], (0, -0.4, -1.0), 0.4, 2.4, 0.14, seed + 3)]
    body_fur = FurRegion([], (0, 0.3, -1.0), 0.45, 2.4, 0.0, seed + 4)
    quiet = [(e, e, 0.8 * hsc) for e in hinfo["eyes"]] + [(hinfo["nose"], hinfo["nose"], 0.7 * hsc)]
    fur_pass(fA, regions, body_fur, quiet=quiet, band=0.9)
    run(fA, hdet + hfx + fd_r + fd_l, pad=1.0)
    # claws on the fingertips
    for (c_, ax_, bk_) in ((rh_c, dB, bkR), (lh_c, dL, bkL)):
        bk2 = _n(bk_ - ax_ * (bk_ @ ax_))
        fw2 = np.cross(ax_, bk2)
        for i in range(4):
            z = (-0.68 + 0.45 * i) * 0.9
            t0 = c_ + ax_ * z + fw2 * 0.55 * 0.9 - bk2 * 0.6 * 0.9
            dv = _n(-fw2 * 0.3 - bk2 * 0.8)
            fA.add(Cone(t0, t0 + dv * 0.5, rf(0.34), rf(0.12)), k=0.04)
    # feet: toe pads and claws on the skin layer (pads sunk 40 %)
    for sx in (-1, 1):
        hp, kn, hk, ball, fw = legs[sx]
        side = np.cross(fw, (0, 0, 1.0))
        for j, x in enumerate((-0.62, -0.21, 0.21, 0.62)):
            c0 = ball + fw * (1.35 * s) + side * x * s
            c0[2] = g + 0.34
            fA.add(Sphere(c0, rf(0.32)), k=0.1)
            if j in (1, 2):
                q0 = c0 + fw * 0.3
                fA.add(Cone(q0, q0 + fw * 0.45 + np.array([0, 0, -0.12]), rf(0.34), rf(0.12)), k=0.04)
    # =============================================================== clothing layer (B)
    shirt = shoulder_fix(J, torso_ops(J, belly=0.0, chest_mul=0.85)[:-1], s, 0.75 * s)
    run(fB, shirt)
    # open V neck over the chest fur
    fB.sub(Cone(Pc((0, -2.1, 2.9)), Pc((0, -2.45, 0.3)), 0.95 * s, 0.1 * s), k=0.25)
    fB.add(Torus(J["neck"] - up_c * 0.7 * s, _n(up_c + fwd_c * 0.15), 1.3 * s, rf(0.28)), k=0.2)  # collar
    # ---- leather vest
    vest_pass(fB, J)
    # ---- sleeves to a rolled cuff on the forearm, folds at the elbow
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        cuff = lerp(el, wr, 0.62)
        axs = _n(cuff - el)
        fB.add(Cone(sh + np.array([0, 0, -0.3]), el, 0.92 * s, 0.92 * s), k=0.5)
        fB.add(Sphere(el, 0.92 * s), k=0.4)
        fB.add(Cone(el, cuff, 0.95 * s, 0.9 * s), k=0.35)
        fB.add(Torus(cuff, axs, 0.9 * s, rf(0.28)), k=0.12)  # rolled cuff
        sleeve_folds(fB, el - axs * 0.9 * s, cuff, 0.97 * s, n=3, s=s * 0.95, side=(0, 1, 0))
    # ---- trousers, wraps at the hock, foot wraps
    for sx in (-1, 1):
        hp, kn, hk, ball, fw = legs[sx]
        axl = _n(hk - kn)
        fB.add(Cone(hp, kn, 1.55 * s, 1.1 * s), k=0.6)
        fB.add(Ellipsoid(lerp(hp, kn, 0.38), np.array([1.5, 1.55, 2.5]) * s, _basis(kn - hp, (0, -1, 0))), k=0.6)
        fB.add(Sphere(kn, 1.08 * s), k=0.5)
        top = lerp(kn, hk, 0.92)
        fB.add(Cone(kn, top, 1.08 * s, 0.82 * s), k=0.4)
        sleeve_folds(fB, kn + axl * 0.1, hk, 1.06 * s, n=3, s=s, side=(0, 1, 0))
        for i in range(3):  # leather wraps tucking the trouser leg in at the hock
            q = lerp(hk, kn, 0.05 + 0.1 * i)
            fB.add(Torus(q, axl + np.array([0, 0.12 * (-1) ** i, 0]), 0.78 * s - 0.03 * i, rf(0.2)), k=0.12)
        # foot wraps from the hock to the ball
        axf = _n(ball - hk)
        fB.add(Cone(lerp(hk, ball, 0.05), ball + fw * 0.2, 0.66 * s, 0.7 * s), k=0.25)
        fB.add(Ellipsoid(ball + fw * 0.45 * s + np.array([0, 0, 0.1]), np.array([0.74, 0.95, 0.55]) * s, _basis((0, 0, 1), fw)), k=0.25)
        for i in range(3):
            q = lerp(hk, ball, 0.22 + 0.24 * i)
            fB.add(Torus(q, axf + np.array([0.18 * (-1) ** i, 0, 0.0]), 0.68 * s, rf(0.2)), k=0.1)
    # ---- belt, buckle, pouch, scabbard
    waist = Pp((0, 0, 1.3))
    belt = surface_ring(fB, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.1)
    add_strap(fB, belt, waist, 1.1, config.fdm_min(0.5, 1.0), k=0.14)
    fdir = Rp @ np.array([0, -1.0, 0])
    bq = fB.surface_point(waist, fdir, t_max=8.0)
    if bq is not None:
        nb = grad(fB, bq)
        Mb = _basis(nb, (0, 0, 1))
        frame_b = Diff(Box(bq + nb * 0.2, (0.62, 0.62, 0.28), 0.1, Mb), Box(bq + nb * 0.2, (0.36, 0.36, 0.5), 0.05, Mb), 0.03)
        fB.add(frame_b, k=0.05)
        fB.add(Cone(bq + nb * 0.38 - Mb[:, 0] * 0.35, bq + nb * 0.38 + Mb[:, 0] * 0.1, rf(0.1)), k=0.03)  # prong
    pq = fB.surface_point(waist, Rp @ _n((-1.0, 0.45, 0.0)), t_max=8.0)
    if pq is not None:
        npq = grad(fB, pq)
        Mp = _basis(npq, (0, 0, 1))
        c_p = pq + npq * 0.15 - np.array([0, 0, 0.9])
        fB.add(Box(c_p, (0.78, 0.82, 0.5), 0.2, Mp), k=0.1)  # pouch
        fB.add(Box(c_p + np.array([0, 0, 0.35]) + npq * 0.14, (0.84, 0.46, 0.5), 0.15, Mp), k=0.06)  # flap
        fB.sub(Cone(c_p - Mp[:, 0] * 0.7 + npq * 0.55 + Mp[:, 1] * (-0.1), c_p + Mp[:, 0] * 0.7 + npq * 0.55 + Mp[:, 1] * (-0.1), 0.07), k=0.03)
        fB.add(Sphere(c_p + npq * 0.6 - np.array([0, 0, 0.1]), rf(0.16)), k=0.04)  # button
    lq = fB.surface_point(waist, Rp @ _n((1.0, 0.15, 0.0)), t_max=8.0)
    if lq is not None:
        scabbard(fB, lq)
    # ---- vest edge, hanging strap tabs
    vest_trim(fB, J, up_c, fwd_c)
    # ---- bandana
    bandana(fB, hc, Rh, hsc, hinfo)
    # ---- weapons
    tip = scimitar(fB, rh_c, dB, blen)
    INFO["blade_tip"] = tuple(np.round(tip, 2))
    run(fB, main_gauche(lh_c, dL, (0, 0, 1.0)), pad=1.0)
    # =============================================================== combine
    fA.d = np.minimum(fA.d, fB.d)
    del fB
    f = fA
    # tail support: a web from the lower tail curve down into the back of the rear thigh / hem
    th = legs[-1][0]
    q = f.surface_point(lerp(th, legs[-1][1], 0.2), np.array([0.0, 1.0, 0.0]), t_max=6.0)
    if q is not None:
        f.add(Cone(tpts[2] + np.array([0, 0.2, -0.2]), q, 0.5, 0.6), k=0.3)
    f.add(Cone(tpts[1], tpts[3] + np.array([0, 0, -1.0]), 0.55, 0.45), k=0.3)
    bandana_tails(f, hinfo, J)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


# ------------------------------------------------------------------ clothing helpers
def vest_gap(lz, s):
    return 2.0 + 1.0 * np.clip((2.4 * s - lz) / (8.7 * s), 0.0, 1.0)


def vest_pass(f, J):
    """Leather vest: the shirt surface pushed out 0.3 mm over the torso from the shoulders to the hips, open at
    the front (2.0 mm gap widening to 3.0 at the hem), with armholes and a neck opening."""
    s, Rc, c = J["s"], J["Rc"], J["chest"]
    lo = np.minimum(J["pelvis"], c) - 7.0
    hi = np.maximum(J["pelvis"], c) + 7.0
    i0, i1 = f._window(lo, hi)
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    X, Y, Z = f.grid(i0, i1)
    dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
    lx = dx * Rc[0, 0] + dy * Rc[1, 0] + dz * Rc[2, 0]
    ly = dx * Rc[0, 1] + dy * Rc[1, 1] + dz * Rc[2, 1]
    lz = dx * Rc[0, 2] + dy * Rc[1, 2] + dz * Rc[2, 2]
    mask = np.maximum(lz - 2.65 * s, np.maximum((-6.3 * s - 0.3 * s * np.clip(-ly / (2 * s), 0, 1)) - lz, np.abs(lx) - 3.5 * s))
    hole_neck = np.maximum(np.sqrt(lx ** 2 + (ly - 0.2 * s) ** 2) - 1.6 * s, 0.6 * s - lz)
    mask = np.maximum(mask, -hole_neck)
    gapw = vest_gap(lz, s)
    mask = np.maximum(mask, -np.maximum(np.abs(lx) - gapw / 2, ly - 0.3 * s))
    for sx in (-1, 1):
        d_arm = np.sqrt((lx - sx * 4.05 * s) ** 2 + (ly - 0.15 * s) ** 2 + (lz - 2.35 * s) ** 2) - 1.9 * s
        mask = np.maximum(mask, -d_arm)
    Sd = f.d[sl].copy()
    new = np.maximum(Sd - 0.3, mask)
    f.d[sl] = np.minimum(Sd, new).astype(np.float32)


def vest_trim(f, J, up_c, fwd_c):
    """Raised stitched edge along the front edges and hem of the vest; three unbuckled strap tabs."""
    s, Rc, c = J["s"], J["Rc"], J["chest"]
    L = lambda q: c + Rc @ np.asarray(q, float)
    r_t = rf(0.22)
    for sx in (-1, 1):
        pts = []
        for lz in np.linspace(2.0 * s, -6.0 * s, 20):
            lx = sx * (float(vest_gap(lz, s)) / 2 + 0.12)
            q = f.surface_point(L((lx, 0.5 * s, lz)), fwd_c, t_max=7.0)
            if q is not None:
                pts.append(q)
        tube(f, pts, r_t, k=0.08)
        if not config.FDM:  # stitches
            for a_, b_ in zip(pts[:-1], pts[1:]):
                f.sub(Sphere((a_ + b_) / 2 + fwd_c * r_t * 0.8, 0.08), k=0.03)
    hem_pts = surface_ring(f, c + Rc @ np.array([0, 0.3 * s, -6.0 * s]), up_c, fwd_c, 0.3, n=64, t_max=8.0, out=0.0)
    seg = []
    for q in hem_pts:
        l = Rc.T @ (q - c)
        front = l[1] < 0.0 and abs(l[0]) < float(vest_gap(l[2], s)) / 2 + 0.25
        if front:
            if len(seg) > 1:
                tube(f, seg, r_t, k=0.08)
            seg = []
        else:
            seg.append(q)
    if len(seg) > 1:
        tube(f, seg, r_t, k=0.08)
    # three strap tabs hanging unbuckled at the front edges
    wd = config.fdm_min(0.7, 1.0)
    th = config.fdm_min(0.62, 1.0)
    for lz in (1.0 * s, -1.6 * s, -4.0 * s):
        for sx in (-1, 1):
            gw = float(vest_gap(lz, s)) / 2 + 0.1
            q = f.surface_point(L((sx * gw, 0.5 * s, lz)), fwd_c, t_max=7.0)
            if q is None:
                continue
            n_ = grad(f, q)
            ln = 1.2 if sx == 1 else 1.0
            ctr = q - up_c * (ln / 2 - 0.1) - Rc[:, 0] * sx * 0.35 + n_ * 0.1
            f.add(Box(ctr, (wd / 2, th / 2, ln / 2), 0.1, _basis(up_c, n_)), k=0.06)
            if sx == 1:  # little square buckle on the left tab
                Mb = _basis(n_, up_c)
                cb = ctr - up_c * (ln / 2 - 0.2) + n_ * 0.1
                f.add(Diff(Box(cb, (0.45, 0.45, 0.17), 0.06, Mb), Box(cb, (0.22, 0.22, 0.4), 0.03, Mb), 0.02), k=0.04)


def scabbard(f, top):
    """Empty curved scabbard hanging diagonally from the left hip, tip back and down."""
    ds = _n(np.array([0.12, 0.6, -0.8]))
    side = _n(np.cross(ds, (0, 0, 1.0)))
    L = 9.0
    pts = [top + ds * L * u + side * (0.7 * math.sin(math.pi * u)) + np.array([0.5 * u, 0, 0]) for u in np.linspace(0, 1, 7)]
    nrm = _n(np.cross(ds, side))
    t = config.fdm_min(1.1, 1.1)
    hw = [0.75, 0.74, 0.72, 0.68, 0.62, 0.55, 0.42]
    hwm = config.fdm_pick(0.0, 0.5)
    f.add(Blade(pts, [max(x, hwm) for x in hw], t, nrm, rr=0.3), k=0.08)
    a0 = _n(pts[1] - pts[0])
    f.add(Box(pts[0] + a0 * 0.35, (hw[0] + 0.12, t / 2 + 0.12, 0.3), 0.1, _basis(a0, nrm)), k=0.06)  # throat ring
    f.sub(Box(pts[0] - a0 * 0.05, (hw[0] - 0.35, t / 2 - 0.28, 0.4), 0.05, _basis(a0, nrm)), k=0.04)  # open mouth
    a1 = _n(pts[-1] - pts[-2])
    f.add(Cone(pts[-1] - a1 * 1.1, pts[-1] + a1 * 0.2, 0.62, rf(0.28)), k=0.06)  # chape
    f.add(Box(top + np.array([0, 0.1, 0.3]), (0.4, 0.25, 0.7), 0.1, _basis((0, 0, 1), (0, 1, 0))), k=0.1)  # frog strap


def bandana(f, hc, Rh, hsc, hinfo):
    """Cloth cap offset 0.3 mm from the skull with holes round the ears, a rolled edge and a knot."""
    cut = []
    for e in hinfo["ears"]:
        cut.append(FlatCone(e["b0"] - e["ax"] * 0.3 * hsc, e["tip"] + e["ax"] * 0.6 * hsc, 0.75 * hsc + 0.4, 0.5,
                            e["t"] + 0.9, side=e["wd"], rr=0.2))
    cap = Bandana(hc, Rh, hsc, 0.3, cut)
    cap.pad = 1.0
    f.add(cap, k=0.0)
    rim = bandana_rim(hc, Rh, hsc, 0.3)
    pts = [q for q, ph in rim]
    tube(f, pts + pts[:1], rf(0.24), k=0.1)
    back = Rh @ np.array([0, 1.0, 0])
    up = Rh @ np.array([0, 0, 1.0])
    K = rim[len(rim) // 4][0]
    hinfo["knot"] = K
    f.add(Ellipsoid(K + back * 0.15, (0.65, 0.5, 0.45), _basis(back, up)), k=0.15)
    f.add(Ellipsoid(K + back * 0.5 + up * 0.1, (0.45, 0.4, 0.35), _basis(back, up)), k=0.12)


def bandana_tails(f, hinfo, J):
    """Two tails hanging from the knot about 3 mm down the back of the neck, lying on the surface."""
    Rh = hinfo["R"]
    K = hinfo["knot"]
    back = Rh @ np.array([0, 1.0, 0])
    side = Rh @ np.array([1.0, 0, 0])
    ch, nk = J["chest"], J["neck"]
    wd = config.fdm_min(0.7, 1.0)
    th = config.fdm_min(0.62, 1.0)
    for sg in (-1, 1):
        pts = [K + back * 0.3]
        for i, dz in enumerate(np.linspace(0.5, 3.3, 6)):
            z = K[2] - dz
            u = (nk[2] - z) / max(nk[2] - ch[2], 1e-6)
            ax = nk + (ch - nk) * u
            x = ax[0] + sg * (0.35 + 0.1 * i)
            q = f.surface_point(np.array([x, ax[1], z]), np.array([0.0, 1.0, 0.0]), t_max=6.0)
            if q is None:
                q = np.array([x, K[1] + 0.3, z])
            pts.append(q + grad(f, q) * 0.1 if q is not None else q)
        for i, (a, b) in enumerate(zip(pts[:-1], pts[1:])):
            Lb = float(np.linalg.norm(b - a))
            if Lb < 1e-6:
                continue
            nn = grad(f, b)
            fl = 1.0 + 0.1 * i
            f.add(Box((a + b) / 2, (wd * fl / 2, th / 2, Lb / 2 + 0.1), 0.1, _basis(b - a, nn)), k=0.15)
        e = pts[-1]
        nn = grad(f, e)
        for t_ in (-1, 1):  # notched, flared end
            f.add(Cone(e - np.array([0, 0, 0.1]), e + np.array([t_ * 0.3, 0, -0.45]), rf(0.2), rf(0.18)), k=0.05)


def measure_height(m):
    """Crown of the skull (ears excluded) above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tabaxi_rogue.py",
#  "items": [
#   {"id": "detail:tabaxi_rogue", "name": "Tabaxi Rogue", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/tabaxi_rogue.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bandana", "claws", "digitigrade", "fur", "stripes", "tail", "whiskers"],
#     "gear": ["belt", "earring", "pouch", "scabbard"],
#     "pose": ["lunging"],
#     "race": ["tabaxi"],
#     "role": ["rogue"],
#     "weapons": ["dagger", "scimitar"]}}
#  ]}
# ///
