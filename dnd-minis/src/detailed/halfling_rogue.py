"""Halfling Rogue (#24), Small, 25 mm base: a halfling thief creeping forward in a deep crouch, hips pitched
forward, back hunched, head lifted to watch the way ahead, left foot placed in front of the right, a
dagger held reversed (blade back along the forearm) in each hand.

Head: round cheeks, a button nose, narrowed watchful eyes, a sly half-smile that rises on one side,
slightly pointed ears whose tips poke out through the side openings of a pulled-up hood; the hood's
front edge sits at the hairline, so the whole face is clear; a rolled hem round the opening, a short
shoulder cape and a soft point drooping down the back. Short curls at the brow and temples.
Body: a fitted leather jerkin (closure ridge down the front, rows of stitching along the closure and the
shoulder and side seams, a short skirt split at the front and back) over plain shirt sleeves with folds
and laced leather bracers; a belt with a buckle and three pouches; a bandolier of four throwing knives
from the left shoulder to the right hip. Trousers rolled at mid-shin, big bare hairy halfling feet.
Cloak: hanging from the shoulders, open at the front, trailing long behind, a rolled hem, a clasp at
the throat. Earth base (a forest path).

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nose bridge and nostrils, lips,
jaw, human ears) with halfling features: soft round cheeks, a rounded nose tip, leaf-pointed ear tips and a
half-smile that lifts the left mouth corner into a crease and a dimple. The brow curls, which read as lumps,
are tight ringlets half sunk into a hair mass under the hood's edge. Arms, legs and neck use the bandit kit's
anatomy (deltoids, biceps, triceps, forearm mass, quadriceps, kneecaps, calves, trapezius and neck cords)
instead of tubes with ball knees, and the daggers are held in knuckled gripping hands. The cloak of eleven
fused tubes (an organ-pipe skirt) is one draped shell (`CloakShell`): an elliptical arc of cloth round the
back, open at the front, that leaves the back under the shoulder cape and widens to the hem, its folds
starting as ripples under the yoke and deepening toward a rolled hem that rises toward the front edges.
FDM leaves off the smile crease and dimple.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Sphere
from detailed import bandit_kit as bk
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus, bare_foot_ops, cloth_noise, hair_clumps
from detailed.goblin_boss import Disc
from detailed.human import (Blade, Diff, Inter, Plane, Skirt, Union, add_strap, arm_ops, dagger_ops, fist_ops,
                            grip_wrap, head_ops, leg_ops, sleeve_folds, solve_pose, surface_ring, torso_ops)
from detailed.arms import Plate
from detailed.human import add_ring
from detailed.tailor import band_panel, groove_line, ridge_line, shell_panel, surface_path

META = {"name": "Halfling Rogue", "diam": 25.0, "size": "S", "height": 20.0, "color": (130, 122, 112)}
TAGS = {"category": "hero", "race": "halfling", "creature_type": "humanoid", "role": "rogue",
        "weapons": ["dagger", "throwing knife"], "gear": ["bandolier", "belt pouches"], "armor": "leather",
        "features": ["hood", "pointed ears", "short hair", "cloak", "cape", "barefoot"],
        "pose": "crouching"}
INFO = {}
CROWN = 20.0
PELVIS_XY = (0.0, 0.5)
DAG_X = 0.5


def pose(H, crown=None):
    crown = CROWN if crown is None else crown
    s = 0.8
    g = H - 0.15
    p = {"scale": s, "head_scale": 1.32, "torso_mul": 0.95, "leg_mul": 0.92, "arm_mul": 0.95, "span_mul": 0.95,
         "pelvis": (PELVIS_XY[0], PELVIS_XY[1], 0.0), "pelvis_rot": (18, 0, -10), "chest_rot": (16, 0, 8),
         "head_rot": (-26, 0, -6),
         "ankle": {1: (2.0, -3.0, g + 1.0), -1: (-2.2, 2.8, g + 1.1)},
         "toe": {1: (0.15, -1.0, 0), -1: (-0.3, -1.0, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.3), -1: (-0.2, -1.0, 0.3)},
         "hand": {1: (3.2, -3.6, H + 9.5), -1: (-3.6, -2.4, H + 8.0)},
         "elbow_pole": {1: (1.0, 0.6, -0.2), -1: (-1.0, 0.6, -0.2)}}
    J0 = solve_pose(p)
    p["pelvis"] = (PELVIS_XY[0], PELVIS_XY[1], H + crown - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ face
def face_ops(J, P):
    """Halfling features on the naturalistic head of the bandit kit (realism pass): soft round cheeks, a
    short nose with a rounded tip, a sly half-smile rising on one side, leaf-pointed ear tips."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    rf = config.r_feature
    ops = [("add", Sphere(P((0, -2.6, -0.74)), 0.31 * s), 0.12)]  # rounded nose tip
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.98, -1.68, -0.82), (0.55, 0.45, 0.45)), 0.35))  # round cheeks
        ops.append(("add", Cone(P((sx * 1.84, 0.3, 0.2)), P((sx * 2.22, 0.62, 0.95)), 0.24 * s, rf(0.11)), 0.1))  # ear tip
    if not config.FDM:
        # the left mouth corner lifts into a crease: the half-smile
        ops.append(("sub", Cone(P((0.5, -2.26, -1.44)), P((0.72, -2.08, -1.28)), 0.055 * s), 0.03))
        ops.append(("sub", Cone(P((0.8, -2.05, -1.05)), P((0.86, -1.95, -1.4)), 0.05 * s), 0.03))  # dimple
    return ops


# ------------------------------------------------------------------ hood
def hood_parts(J, P):
    """Pulled-up hood with a wide opening at the hairline, side openings for the ears, a drooping point.
    Returns (ops, plane)."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    shell = Union([E((0, 0.3, 0.25), config.fdm_pick(1.0, 1.03) * np.array([2.9, 3.0, 2.85])),
                   E((0, 0.7, -2.5), (3.3, 2.7, 1.7)),  # falls onto the neck and shoulders
                   Cone(P((0, 1.9, 0.9)), P((0, 3.7, -1.9)), 1.25 * s, config.r_feature(0.4 * s))], k=0.85 * s)  # point down the back
    o_cut = P((0, -1.2, 0.0))
    n_cut = _n(R @ np.array([0, 1.0, 0.2]))  # kept side: behind the plane (the front edge sits at the hairline)
    cavity = Union([E((0, 0.2, 0.1), config.fdm_pick(1.0, 0.82) * np.array([2.2, 2.5, 2.2])), E((0, -0.8, -0.5), (1.95, 1.9, 2.4))], k=0.4 * s)
    hood = Diff(Diff(shell, Plane(o_cut, n_cut), 0.12 * s), cavity, 0.22 * s)
    for sx in (-1, 1):  # side openings: the ear tips poke through
        hood = Diff(hood, E((sx * 2.45, 0.4, 0.15), (0.95, 0.8, 1.05)), 0.12 * s)
    return [("add", hood, 0.25)], (o_cut, n_cut)


def hood_hem(f, J, plane):
    """Rolled hem round the opening (see hooded_stranger.hood_hem)."""
    s, R = J["hs"], J["Rh"]
    o, n = plane
    u = R @ np.array([1.0, 0, 0])
    v = _n(np.cross(n, u))
    c = o + n * 0.06 + v * (0.45 * s)
    ring = []
    for a in np.radians(np.linspace(0, 360, 49)[:-1]):
        d = u * math.sin(a) + v * math.cos(a)
        ts = np.arange(0.3, 4.2 * s, f.h * 0.5)
        vals = f.sample(np.array([c + d * t for t in ts]))
        ins = np.nonzero(vals < 0)[0]
        if len(ins) == 0:
            continue
        t_in = ts[ins[0]]
        brk = np.nonzero(np.diff(ins) > 1)[0]
        t_out = ts[ins[brk[0]]] if len(brk) else ts[ins[-1]]
        t_out = min(t_out, t_in + 1.6)
        ring.append((c + d * (t_in + t_out) / 2 - n * 0.04, max(config.fdm_pick(0.34, 0.62), (t_out - t_in) / 2 + 0.1)))
    for (a, ra), (b, rb) in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(b - a) < 2.5:
            f.add(Cone(a, b, ra, rb), k=0.15)


def cape_ops(J):
    """Short shoulder cape under the hood, closed behind and over the shoulders, open at the throat."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ np.array([0, 0, 1.0])
    fwd = Rc @ np.array([0, -1.0, 0])
    outer = Union([E((0, 0.9, 1.5), (4.3, 2.8, 2.0)), E((0, 1.3, 0.3), (3.9, 2.6, 2.2)), E((0, 1.9, 1.0), (3.7, 2.9, 1.9))], k=0.8 * s)
    m = Inter(outer, Plane(Pc((0, 0, -0.2)), -_n(up + fwd * 0.3)), 0.15 * s)
    v = Cone(Pc((0, -3.0, -0.6)), Pc((0, -2.0, 2.4)), 0.6 * s, 1.25 * s)
    return [("add", Diff(m, v, 0.25 * s), 0.35)]


# ------------------------------------------------------------------ cloak
class CloakShell(Func):
    """Cloak hanging behind the figure (realism pass), described in horizontal slices round an axis that
    leans from c_top (shoulders, at z_top) to c_hem (behind the heels, at z_hem): in each slice the
    cloth's mid-line is an elliptical arc round the back, open at the front, whose radii grow from the
    shoulder yoke to the hem. Folds start as shallow ripples under the yoke and deepen and widen toward
    the hem (irregular in phase and depth); the hem rises toward the front edges; thickness t."""

    def __init__(self, c_top, c_hem, z_top, z_hem, r_top, r_hem, t, seed, open_top=125, open_hem=110,
                 n_folds=7, fold=0.55, hem_rise=2.3):
        self.ct, self.ch = np.asarray(c_top, float)[:2], np.asarray(c_hem, float)[:2]
        self.zt, self.zh, self.t = float(z_top), float(z_hem), float(t)
        self.rt, self.rh = np.asarray(r_top, float), np.asarray(r_hem, float)
        self.ot, self.oh = math.radians(open_top), math.radians(open_hem)
        self.nf, self.fold, self.rise = n_folds, float(fold), float(hem_rise)
        self.wob = Noise2(1.0, seed)
        self.rag = Noise2(1.0, seed + 3)
        m = max(self.rh) + self.fold + 2.0
        cx, cy = 0.5 * (self.ct + self.ch)
        lo = (min(self.ct[0], self.ch[0]) - m, min(self.ct[1], self.ch[1]) - m, self.zh - 0.6)
        hi = (max(self.ct[0], self.ch[0]) + m, max(self.ct[1], self.ch[1]) + m, self.zt + 0.8)
        super().__init__(self._d, lo, hi)

    def _mid(self, th, Z):
        s = np.clip((self.zt - Z) / (self.zt - self.zh), 0.0, 1.1)
        e = s ** 0.7  # the cloth leaves the back quickly under the yoke
        rx = self.rt[0] + (self.rh[0] - self.rt[0]) * e
        ry = self.rt[1] + (self.rh[1] - self.rt[1]) * e
        r = rx * ry / np.sqrt((ry * np.sin(th)) ** 2 + (rx * np.cos(th)) ** 2)
        ph = self.nf * th * (0.85 + 0.2 * s) + 1.3 * self.wob(th * 1.4, Z / 5.0)
        amp = self.fold * (0.12 + 0.88 * s ** 1.2) * (0.7 + 0.5 * self.wob(th * 2.0 + 5.0, Z / 3.0 + 2.0))
        return r + amp * np.sin(ph), s

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        s0 = np.clip((self.zt - Z) / (self.zt - self.zh), 0.0, 1.1)
        c = self.ct[None, :] + (self.ch - self.ct)[None, :] * s0.reshape(-1, 1) ** 0.85
        dx, dy = X.reshape(-1) - c[:, 0], Y.reshape(-1) - c[:, 1]
        dx, dy = dx.reshape(X.shape), dy.reshape(X.shape)
        rho = np.sqrt(dx * dx + dy * dy) + 1e-6
        th = np.arctan2(dx, dy)  # 0 straight behind (+y)
        rm, s = self._mid(th, Z)
        e = 0.02
        gth = (self._mid(th + e, Z)[0] - self._mid(th - e, Z)[0]) / (2 * e) / rho
        gz = (self._mid(th, Z + 0.05)[0] - self._mid(th, Z - 0.05)[0]) / 0.1
        # gradient-normalised distance to the mid-line; capped so the slope term cannot drive the field
        # to zero near the axis (where 1/rho blows up)
        dp = np.abs(rho - rm) / np.sqrt(1.0 + np.minimum(gth ** 2 + gz ** 2, 3.0)) - self.t / 2
        lim = self.ot + (self.oh - self.ot) * np.clip(s, 0, 1)
        da = (np.abs(th) - lim) * rho
        hem = self.zh + self.rise * (np.abs(th) / self.oh) ** 2 + 0.25 * self.rag(th * 3.0, 1.0)
        dz = np.maximum(hem - Z, Z - self.zt)
        rr = 0.35 * self.t
        q0, q1, q2 = dp + rr, da + rr, dz + rr
        out = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2 + np.maximum(q2, 0) ** 2)
        return out + np.minimum(np.maximum(np.maximum(q0, q1), q2), 0) - rr

    def hem_points(self, n=40):
        pts = []
        for th in np.linspace(-self.oh + 0.06, self.oh - 0.06, n):
            z = self.zh + self.rise * (abs(th) / self.oh) ** 2 + 0.25 * float(self.rag(np.array([th * 3.0]), np.array([1.0]))[0]) + 0.3
            s0 = np.clip((self.zt - z) / (self.zt - self.zh), 0.0, 1.1)
            c = self.ct + (self.ch - self.ct) * s0 ** 0.85
            r = float(self._mid(np.array([th]), np.array([z]))[0][0])
            pts.append(np.array([c[0] + r * math.sin(th), c[1] + r * math.cos(th), z]))
        return pts


def first_inside(f, o, d, t_max=4.0):
    """First point along o + t d (t from 0) where the field is inside; None if there is none."""
    d = _n(d)
    ts = np.arange(0.0, t_max, f.h * 0.5)
    vals = f.sample(np.asarray(o, float) + ts[:, None] * d)
    k = np.nonzero(vals < 0)[0]
    return None if len(k) == 0 else np.asarray(o, float) + d * ts[k[0]]


# ------------------------------------------------------------------ helpers
def dashes(f, pts, on=0.25, gap=0.25, r=0.05):
    """Row of short groove dashes along a dense list of surface points (spacing ~0.125 mm)."""
    if len(pts) < 2:
        return
    seg = [0.0]
    for a, b in zip(pts[:-1], pts[1:]):
        seg.append(seg[-1] + float(np.linalg.norm(b - a)))
    seg = np.array(seg)
    run = []
    for i, q in enumerate(pts):
        phase = seg[i] % (on + gap)
        if phase < on:
            run.append(q)
        else:
            if len(run) > 1:
                groove_line(f, run, r=r)
            run = []
    if len(run) > 1:
        groove_line(f, run, r=r)


def ray_line(f, origins, dirs, t_max=5.0):
    """Surface points from origin/direction pairs (None dropped)."""
    return surface_path(f, list(zip(origins, dirs)), t_max=t_max)


def stitch_lines(f, J):
    """Jerkin closure ridge, the stitching beside it and along the shoulder and side seams."""
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    pel, chest, neck = J["pelvis"], J["chest"], J["neck"]
    up_c, fwd_c, x_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    x_p, fwd_p = Rp @ np.array([1.0, 0, 0]), Rp @ np.array([0, -1.0, 0])
    wc = pel + Rp @ (np.array([0, 0, 1.55]) * s)
    low = wc - Rp @ np.array([0, 0, 0.5]) * s
    top = neck - up_c * 0.7 * s
    step = 0.125
    n = int(np.linalg.norm(top - low) / step)

    def spine(t):
        # pelvis-to-neck centre line, bent at the chest
        return lerp(low, chest, t * 2.0) if t < 0.5 else lerp(chest, top, t * 2.0 - 1.0)

    ts = np.linspace(0.0, 1.0, max(n, 8))
    orig = [spine(t) for t in ts]
    fw = [_n(lerp(fwd_p, fwd_c, t)) for t in ts]
    xs = [_n(lerp(x_p, x_c, t)) for t in ts]
    mid = ray_line(f, orig, fw)
    ridge_line(f, mid, config.r_feature(0.11), k=0.05, max_gap=0.8)
    if config.FDM:
        return
    for off in (-0.35, 0.35):
        pts = ray_line(f, [o + x * off for o, x in zip(orig, xs)], fw)
        dashes(f, pts)
    for sx in (-1, 1):  # side seams: from under the arm to the belt
        m = [i for i, t in enumerate(ts) if t < 0.46]
        pts = ray_line(f, [orig[i] for i in m], [_n(xs[i] * sx + fw[i] * 0.1) for i in m], t_max=6.0)
        dashes(f, pts)
        sh_o = [chest + x_c * sx * x * s + Rc @ np.array([0, 0.2, 1.2]) * s for x in np.arange(1.4, 3.3, 0.125 / s)]
        pts = ray_line(f, sh_o, [_n(up_c * 1.0 + fwd_c * 0.1)] * len(sh_o), t_max=4.0)
        dashes(f, pts)


# ------------------------------------------------------------------ model
def build(seed=24, crown=None):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.125)
    p, g = pose(H, crown)
    J = solve_pose(p)
    s, hs = J["s"], J["hs"]
    Rh, Rc, Rp = J["Rh"], J["Rc"], J["Rp"]
    pel, chest, neck = J["pelvis"], J["chest"], J["neck"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    up_p = Rp @ np.array([0, 0, 1.0])
    Pc = lambda q: chest + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    sf = s * 1.25  # halfling feet are big
    ops, det = [], []
    ops += torso_ops(J, belly=0.35, chest_mul=1.0) + bk.torso_extra_ops(J)
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.1)
        ops += bk.leg_ops(J, sx, trouser=1.06)  # quadriceps, kneecap, calf; trousered to mid-shin
        b, d = bare_foot_ops(J[("ankle", sx)], J[("toe", sx)], g + 0.05, s=sf)
        ops += b
        det += d
    hb, hd, P = bk.head_ops(J, ears=True, hair=None, jaw=0.95)
    face = face_ops(J, P)
    hood, plane = hood_parts(J, P)
    cape = cape_ops(J)
    # hair at the brow
    hair_all = hair_clumps(P, hs, rng, n=420, length=(0.6, 1.0), r0=0.3, lift=0.2)[1:]
    Ch = J["head"]
    hair, curls = [], []
    hair.append(("add", Ellipsoid(P((0, -0.6, 0.75)), np.array([1.75, 1.6, 0.95]) * hs, Rh), 0.3))  # hair under the hood's edge
    for i in range(0, len(hair_all), 4):  # tight ringlets at the brow and temples, half sunk into the hair
        grp = hair_all[i:i + 4]
        ql = (grp[0][1].a - Ch) @ Rh / hs
        if ql[1] < -1.0 and 0.35 < ql[2] < 1.25:
            tip = P(ql * np.array([1.0, 1.0, 1.0]) + np.array([0, -0.15, 0.05]))
            ax = _n(Rh @ np.array([rng.uniform(-0.6, 0.6), -1.0, rng.uniform(-0.6, 0.6)]))
            curls.append(("add", Torus(tip, ax, 0.17 * hs, config.fdm_pick(0.12, 0.3)), 0.04))
    # jerkin skirt and cloak
    wc = pel + Rp @ (np.array([0, 0, 1.55]) * s)
    z_mid = float(np.mean([0.5 * (J[("hip", sx)][2] + J[("knee", sx)][2]) for sx in (-1, 1)]))
    skirt = Skirt((pel[0], pel[1] - 0.3, 0), 3.7 * s, 2.8 * s, wc[2] + 0.6, z_mid, config.fdm_pick(0.7, 1.1),
                  flare=0.22, open0=0.1, open1=0.3, folds=(0.12, 9), hem_amp=0.12, vent=0.25, yaw=-10)
    # hands and daggers (reverse grip: blade back along the forearm)
    fists, daggers, hands = [], [], {}
    for sx in (-1, 1):
        hd_ = J[("hand", sx)]
        ax = _n(np.array([sx * DAG_X, 0.35, -1.0]))
        fb, fd = bk.grip_ops(hd_, -ax, (sx * 1.0, 0.0, 0.0), config.r_haft(0.45), s=s * 1.05, thumb_end=1), []
        dg = dagger_ops(hd_, ax, (0.0, -1.0, 0.0), blade=3.4, s=s)
        fists += fb + fd
        for i_, (op_, q_, k_) in enumerate(dg):
            if isinstance(q_, Blade):
                q_ = Blade(q_.p, np.maximum(q_.hw, [0.5, 0.5, 0.42, 0.0]), max(q_.t, config.fdm_pick(0.8, 1.15)), q_.n)
                dg[i_] = (op_, q_, k_)
        daggers += dg
        hands[sx] = (hd_, ax)
    allops = ops + det + hb + hd + face + hood + cape + hair + curls + fists + daggers + [("add", skirt, 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    # ---- jerkin skirt, then the jerkin shell over the torso
    f.apply(skirt, "add", 0.25)
    # FDM: the shell ends under the belt; lapping 1.2 mm over the skirt, its free lower edge was a jagged ledge (#382)
    b_pt = wc - up_p * config.fdm_pick(1.2, 0.3)
    arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]

    def region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d_top = (X - neck[0]) * up_c[0] + (Y - neck[1]) * up_c[1] + (Z - neck[2]) * up_c[2] + 0.25 * s
        d_bot = -((X - b_pt[0]) * up_p[0] + (Y - b_pt[1]) * up_p[1] + (Z - b_pt[2]) * up_p[2])
        q = np.stack([X - neck[0], Y - neck[1], Z - neck[2]], -1)
        along = q @ up_c
        perp = np.linalg.norm(q - along[..., None] * up_c, axis=-1)
        d_neck = 1.25 * s - perp
        return np.maximum(np.maximum(d_top, d_bot), d_neck)

    def taper(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w = np.ones(X.shape)
        for c, e in arms:
            ab = e - c
            tt = np.clip(((X - c[0]) * ab[0] + (Y - c[1]) * ab[1] + (Z - c[2]) * ab[2]) / float(ab @ ab), -0.3, 1.0)
            dd = np.sqrt((X - c[0] - ab[0] * tt) ** 2 + (Y - c[1] - ab[1] * tt) ** 2 + (Z - c[2] - ab[2] * tt) ** 2)
            w = np.minimum(w, np.clip((dd - 1.6 * s) / 0.7, 0.0, 1.0))
        return w
    slo = np.minimum(pel, neck) - 7.0
    shi = np.maximum(pel, neck) + 7.0
    shell_panel(f, config.fdm_pick(0.55, 0.7), region, slo, shi, k=0.06, taper=taper)
    cloth_noise(f, J, seed, amp=0.03, cell=1.1,
                keep_clear=[(J["head"], 3.4 * hs), (J[("hand", -1)], 2.0), (J[("hand", 1)], 2.0)])
    # ---- jerkin as its own layer: stand collar and a bead along the hem of the skirt
    collar = surface_ring(f, neck - up_c * 0.25 * s, up_c, fwd_c, 0.3, n=32, out=0.0, t_max=4.0)
    add_ring(f, collar, 0.35, k=0.12)
    hemb = []
    for a_ in np.radians(np.arange(-180, 180, 6)):
        d_ = np.array([math.sin(a_), -math.cos(a_), 0.0])
        q_ = f.surface_point(np.array([skirt.c[0], skirt.c[1], skirt.zb + 0.35]), d_, t_max=6.0)
        hemb.append(q_)
    for a_, b_ in zip(hemb, hemb[1:] + hemb[:1]):
        if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 1.0:
            f.add(Cone(a_, b_, rf(0.3)), k=0.1)
    # ---- sleeves: folds, laced bracers
    for sx in (-1, 1):
        el, wr, sh = J[("elbow", sx)], J[("wrist", sx)], J[("sh", sx)]
        sleeve_folds(f, el, sh, 1.05 * s, n=3, s=s, side=wr - el)
        axw = _n(wr - el)
        f.add(Torus(wr - axw * 0.05, axw, 0.66 * s + 0.05, rf(0.2)), k=0.06)  # shirt cuff
        a, b = lerp(el, wr, 0.45), lerp(el, wr, 0.9)
        f.add(Cone(a, b, 0.98 * s, 0.85 * s), k=0.06)
        ax = _n(b - a)
        for t in (0.0, 1.0):
            f.add(Torus(lerp(a, b, t), ax, (0.98 - 0.13 * t) * s - 0.03, rf(0.12)), k=0.04)
        M = _basis(ax, _n(np.array([sx * 0.7, 0.0, 1.0])))  # columns: width, thickness (outward), length
        wd, out = M[:, 0], M[:, 1]
        if not config.FDM:
            for sg in (-1, 1):
                pts = []
                for t in np.linspace(0.12, 0.88, 9):
                    c0 = lerp(a, b, t) + wd * sg * (-0.4 + 0.8 * (t - 0.12) / 0.76) * s
                    q = f.surface_point(c0, out, t_max=2.0)
                    if q is not None:
                        pts.append(q)
                groove_line(f, pts, r=0.05, max_gap=1.0)
    # ---- trouser cuffs: rolled at mid-shin
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        mid = lerp(kn, an, 0.55)
        ax = _n(kn - an)
        f.add(Torus(mid, ax, 0.98 * s * 1.0, rf(0.25)), k=0.1)
    # ---- bandolier (front only): left shoulder to right hip, ending under the belt, four throwing knives
    A = Pc((2.3, 0.0, 1.9))
    B = Pp((-2.7, 0.0, 0.2))
    C0 = 0.5 * (A + B)
    Dv = _n(B - A)
    fwq = _n(fwd_c - Dv * (fwd_c @ Dv))
    path = []
    for phi in np.linspace(math.pi * 0.9, 0.0, 36):  # from the shoulder, over the chest, to the hip
        r_ = surface_path(f, [(C0, math.cos(phi) * Dv + math.sin(phi) * fwq)], t_max=10.0)
        if r_:
            path.append(r_[0])
    sw = config.fdm_min(0.4, 0.8)
    if len(path) > 8:
        band_panel(f, path, 0.8, sw, k=0.08)
        n_p = len(path)
        picks = [int(round(x)) for x in np.linspace(0.2 * n_p, 0.8 * n_p - 1, 4)]
        tp = config.fdm_pick(0.5, 1.0)
        hh = config.fdm_pick((0.18, 0.5, 0.15), (0.5, 0.5, 0.28))  # FDM handle 1.0 mm wide (was 0.6, #382)
        for i in picks:
            q = path[i]
            T0 = path[min(i + 1, n_p - 1)] - path[max(i - 1, 0)]
            nrm = grad(f, q)
            T = _n(T0 - nrm * (T0 @ nrm))
            u = np.cross(T, nrm)
            Mk = np.stack([u, T, nrm], 1)
            base_c = q + nrm * (sw + 0.02)
            ch = base_c - T * 0.5 + nrm * hh[2] * 0.8
            f.add(Box(ch, hh, 0.08, Mk), k=0.03)  # flat handle
            if not config.FDM:  # FDM: no loop band; 0.34 mm across, it measured as a thin wall (#382)
                f.add(Box(ch, (hh[0] + 0.22, 0.17, hh[2] + 0.12), 0.08, Mk), k=0.03)  # thin loop band across it
            wb = config.fdm_pick(0.5, 0.95)
            leaf = [(0, 0), (0.5 * wb * 0.9, 0.25), (0.5 * wb, 0.7), (0.5 * wb * 0.55, 1.1), (0, 1.4),
                    (-0.5 * wb * 0.55, 1.1), (-0.5 * wb, 0.7), (-0.5 * wb * 0.9, 0.25)]
            f.add(Plate(base_c + nrm * tp * 0.45, u, T, leaf, tp, rr=0.05), k=0.03)  # leaf blade lying flat
    # ---- belt, buckle, three pouches
    belt = surface_ring(f, wc, Rp @ np.array([0, 0.12, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.1, t_max=7.0)
    add_strap(f, belt, wc, config.fdm_min(0.7, 1.2), config.fdm_min(0.6, 1.0), k=0.1)
    fp = Rp @ np.array([0, -1.0, 0])
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.22, (0.55, 0.5, config.fdm_min(0.2, 0.5)), 0.12, Mb), k=0.05)
        if not config.FDM:
            f.sub(Box(front + nq * 0.44, (0.32, 0.28, 0.2), 0.06, Mb), k=0.03)
        f.add(Cone(front + nq * 0.4 - uu * 0.3, front + nq * 0.4 + uu * 0.2, rf(0.1)), k=0.03)  # buckle tongue
    for ang in (62, -62, -150):  # left hip, right hip, back right
        a = math.radians(ang)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(wc - up_p * 0.9, d, t_max=8.0)
        if q is None:
            continue
        M = _basis(d, up_p)  # columns: side, up, out
        c = q + d * config.fdm_pick(0.4, 0.5) - up_p * 0.1
        pz = config.fdm_pick(0.45, 0.62)
        f.add(Box(c, (config.fdm_pick(0.65, 0.78), config.fdm_pick(0.75, 0.9), pz), config.fdm_pick(0.3, 0.25), M), k=0.12)  # pouch body
        f.add(Box(c + M[:, 1] * 0.55 + d * 0.1, (config.fdm_pick(0.7, 0.83), config.fdm_pick(0.4, 0.55), pz), 0.2, M), k=0.05)  # flap
        f.add(Sphere(c + M[:, 1] * 0.18 + d * (pz + 0.05), rf(0.18)), k=0.03)  # button
    # ---- cape, then the stitching (the hood and head come after)
    for op, q, k in cape:
        f.apply(q, op, k)
    stitch_lines(f, J)
    q = f.surface_point(neck - up_c * 0.3 * s + fwd_c * 0.0, fwd_c + up_c * 0.2, t_max=5.0)
    if q is not None:
        nq = grad(f, q)
        f.add(Disc(q + nq * 0.15, nq, 0.62, config.fdm_pick(0.4, 0.8), rr=0.12), k=0.05)  # round clasp
        f.add(Sphere(q + nq * 0.4, rf(0.26)), k=0.05)
        cord = []
        for x in np.linspace(-3.0, 3.0, 13):
            c0 = Pc((x, 0.0, 2.2 - 0.12 * abs(x)))
            qq = f.surface_point(c0, fwd_c + up_c * 0.4, t_max=5.0)
            if qq is not None:
                cord.append(qq + grad(f, qq) * 0.05)
        for a_, b_ in zip(cord[:-1], cord[1:]):
            if np.linalg.norm(b_ - a_) < 1.2:
                f.add(Cone(a_, b_, rf(0.16)), k=0.05)
    # ---- cloak: one draped shell from the shoulder yoke, trailing behind to a rolled hem
    top_c = Pc((0, 0.6, 2.4))
    # the yoke ring sits inside the back under the shoulder cape, so the cloth leaves the body smoothly
    cloak = CloakShell(top_c - np.array([0, 0.3, 0]), (pel[0], pel[1] + 2.2), float(top_c[2]) + 0.6, g + 0.6,
                       (3.3 * s, 1.3 * s), (5.2, 4.8), config.fdm_pick(0.8, 1.2), seed + 31,
                       fold=config.fdm_pick(0.8, 0.8), n_folds=8)
    f.add(cloak, k=0.3)
    hem = [q for q in cloak.hem_points(44) if math.hypot(q[0], q[1]) < 11.8]
    for a_, b_ in zip(hem[:-1], hem[1:]):
        if np.linalg.norm(b_ - a_) < 1.5:
            f.add(Cone(a_, b_, config.fdm_pick(0.42, 0.62)), k=0.2)  # rolled hem
    INFO["cloak_r"] = round(max(math.hypot(q[0], q[1]) for q in hem), 2) if hem else None
    # ---- bare hairy feet: 16 flattened tufts per foot in three staggered rows, pointing forward-down
    # FDM: tufts at least 1.1 mm across (two 0.4 mm lines) so they print instead of being dropped
    tuft = np.array(config.fdm_pick((0.12, 0.08, 0.35), (0.55, 0.55, 0.9)))
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        sd = np.cross(fw, (0, 0, 1.0))
        spots = []
        for row, (n_r, lat) in enumerate(((6, -0.3), (5, 0.0), (5, 0.3))):
            for j in range(n_r):
                dd = -0.2 + 2.7 * (j + (0.5 if row == 1 else 0.0) + 0.25) / n_r
                spots.append((dd, lat + rng.uniform(-0.05, 0.05)))
        for dd, lat in spots:
            o = np.array([an[0], an[1], g + 0.3]) + fw * dd * sf + sd * lat * sf
            q = f.surface_point(o, np.array([0, 0, 1.0]), t_max=3.0)
            if q is None:
                continue
            nq = grad(f, q)
            zd = _n(nq * 0.3 + fw * 0.8 + np.array([0, 0, -0.3]))
            zd = _n(zd - nq * (zd @ nq) * 0.0)
            xd = _n(np.cross(nq, zd))
            yd = np.cross(zd, xd)
            f.add(Ellipsoid(q + zd * 0.2 - nq * 0.03, tuft, np.stack([xd, yd, zd], 1)), k=0.04)
    # ---- hood, head, face, hair, hands, daggers
    for op, q, k in hood:
        f.apply(q, op, k)
    hood_hem(f, J, plane)
    for op, q, k in hb + hd + face + hair + curls:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in fists:
        f.apply(q, op, k)
    for sx in (-1, 1):
        hd_, ax = hands[sx]
        grip_wrap(f, hd_, ax, 1.7 * s, config.r_haft(0.45), s=s)
    for op, q, k in daggers:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 0.5 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/halfling_rogue.py",
#  "items": [
#   {"id": "detail:halfling_rogue", "name": "Halfling Rogue", "kind": "hero", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/halfling_rogue.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["barefoot", "cape", "cloak", "hood", "pointed ears", "short hair"],
#     "gear": ["bandolier", "belt pouches"],
#     "pose": ["crouching"],
#     "race": ["halfling"],
#     "role": ["rogue"],
#     "weapons": ["dagger", "throwing knife"]}}
#  ]}
# ///
