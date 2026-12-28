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

from detailed.biped import lerp
from detailed.canine import _n
from detailed.human import Diff, Inter, Plane, Union
from detailed.tailor import groove_line, ridge_line, surface_path
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Func, Noise2, Sphere

META = {"name": "Halfling Rogue", "diam": 25.0, "size": "S", "height": 20.0, "color": (130, 122, 112)}
TAGS = {"category": "hero", "race": "halfling", "creature_type": "humanoid", "role": "rogue",
        "weapons": ["dagger", "throwing knife"], "gear": ["bandolier", "belt pouches"], "armor": "leather",
        "features": ["hood", "pointed ears", "short hair", "cloak", "cape", "barefoot"],
        "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("halfling_rogue", INFO)  # dnd-models/src/models/halfling_rogue.rs


# used by other Python models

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


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 0.5 mm above it)."""
    return INFO.get("crown")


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
