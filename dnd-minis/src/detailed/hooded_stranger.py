"""Hooded Stranger (#44), Medium, 25 mm base: a cloaked traveller leaning on a staff, weight on the left
leg, right ankle crossed in front, the left hand resting on a sword hilt that shows through the opening
of the cloak.

Built on the clothed human kit (`human.py`) and the bandit realism kit (`bandit_kit.py`): muscled arms
and legs under the sleeves and trousers, a naturalistic head and gloved, knuckled hands.

Hood: a cloth hood sitting a cloth thickness off the skull, its brim overhanging the brow and reaching
just past the face, so the face sits recessed in a deep, shadowed opening with a rolled hem; the slack
cloth gathers behind the crown into a soft point lying down the back along a centre seam, and the sides
fall into a cowl over the shoulders, with drape folds running down the sides of the hood and hanging
round the cowl. Face (inside the hood, head pitched only slightly down so it stays legible): a lean,
weathered face with a square, stubbled jaw, hollow cheeks, a thin mouth with a scar through the lip and
a second scar down the right cheek. Shoulder cape under the cowl; cloak: a full-length open shell
hanging from the cape in irregular folds (three fold frequencies) that deepen toward the hem, the front
edges rolled and falling outward with long folds beside them, a stitched hem band and a weathered hem
with frayed V notches; a ring brooch with a pin at the throat; two sewn patches and a darned tear on the
back. Under it: a belted tunic with a short skirt and trousers; on the belt a flap pouch and a dagger in
a tooled sheath tucked slantwise through it; gloves with flared, seamed cuffs; boots with turned-down
cuffs, criss-cross laces up the front and stitched soles. Staff: a gently bowed natural staff with grain
lines, branch scars, a gnarled root head with a broken twig, a leather grip under the hand with a
spiral strap edge, end bindings and a hanging tie, a waterskin lashed below the head and an iron
ferrule. Sword: a cross-guard and leather-wrapped grip under the left hand, the scabbard pressing out
the cloak behind the hip. Cobbled road base with a still puddle between the cobbles, a fallen leaf with
veins and a stalk, and a few loose stones.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed import bandit_kit as bk
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.cultist import fold_path
from detailed.folk import Torus, cloth_noise
from detailed.goblin import texture
from detailed.human import (Diff, Inter, Plane, Skirt, Union, add_strap, grip_wrap, sleeve_folds, solve_pose,
                            surface_ring, torso_ops)

META = {"name": "Hooded Stranger", "diam": 25.0, "size": "M", "height": 31.0, "color": (118, 112, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "stranger",
        "weapons": ["staff", "sword", "dagger"], "gear": ["pouch", "waterskin", "brooch", "gloves"], "armor": "none",
        "features": ["hood", "cloak", "tunic", "boots", "scar", "stubble"], "pose": "leaning"}
INFO = {}
CROWN = 30.4
V3 = lambda *a: np.array(a, float)
HOOD_OC, HOOD_ORAD = V3(0, -3.25, -0.5), V3(1.42, 1.55, 1.85)  # face opening of the hood (head-local)


def pose(H):
    s = 1.12
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.6, 0.6, 0.0), "pelvis_rot": (0, -6, 10), "chest_rot": (4, 9, -16),
         "head_rot": (5, 0, 6),
         "ankle": {1: (1.9, 0.5, za), -1: (0.55, -2.6, za + 0.55)},
         "toe": {1: (0.3, -1.0, 0), -1: (0.35, -1.0, -0.35)},
         "knee_pole": {1: (0.25, -1.0, 0.0), -1: (0.3, -1.0, 0.0)},
         "hand": {1: (3.0, -3.0, H + 14.0), -1: (-5.2, -3.6, H + 19.2)},
         "elbow_pole": {1: (1.0, 0.6, -0.4), -1: (-1.0, 0.4, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.6, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ hood
def hood_ops(J):
    """Cloth hood a cloth thickness off the skull: a brim reaching just past the face, a soft peak behind
    the crown drooping down the back, sides falling into a cowl over the shoulders, open at the face and
    the throat. Returns (ops, detail ops)."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up_w = V3(0, 0, 1)
    Rc, sc = J["Rc"], J["s"]
    fw = R @ V3(0, -1, 0)
    fw = _n(fw - up_w * (fw @ up_w))
    hc = J["head"]
    outer = Union([E((0, 0.4, 0.12), (2.3, 2.55, 2.38)),  # over the skull, a cloth thickness off it
                   E((0, 2.45, 1.05), (1.05, 0.75, 1.0)),  # slack cloth gathered behind the crown
                   E((0, 2.75, -0.35), (0.8, 0.5, 1.35)),  # its soft point, lying down the back of the hood
                   E((0, -1.3, -0.25), (2.3, 2.1, 2.6)),  # brim, overhanging the brow just past the face
                   E((0, 0.15, -1.35), (2.5, 2.35, 1.55)),  # fuller round the jaw
                   Cone(hc - fw * 0.5 * s + up_w * 0.1 * s, J["neck"] - fw * 0.35 * s - up_w * 1.2 * sc, 2.25 * s, 2.55 * sc),  # sides fall to the shoulders
                   Ellipsoid(J["neck"] + Rc @ (V3(0, 0.3, 0.05) * sc), V3(3.75, 3.0, 1.35) * sc, Rc)],  # cowl on the shoulders
                  k=0.85 * s)
    opening = Union([E(HOOD_OC, HOOD_ORAD), Cone(P((0, -3.1, -1.7)), P((0, -3.6, -4.2)), 1.2 * s, 1.55 * s)], k=0.4 * s)
    ops = [("add", Diff(outer, opening, 0.16 * s), 0.3)]
    det = []
    seam = [P((0, 0.4 + 2.53 * math.sin(t), 0.12 + 2.36 * math.cos(t))) for t in np.linspace(0.15, 0.62, 4)] + \
           [P((0, 2.6, 1.6)), P((0, 3.15, 0.6)), P((0, 3.2, -0.6)), P((0, 2.95, -1.5))]
    for a, b in zip(seam[:-1], seam[1:]):  # centre-back seam over the crown to the peak
        det.append(("add", Cone(a, b, config.r_feature(0.12 * s)), 0.06 * s))
    return ops, det


def hood_hem(f, J):
    """Rolled hem round the face opening: for each angle round the opening axis, scan from the front of
    the brim backward and take the first slice that holds hood material."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    ys = np.arange(HOOD_OC[1] - HOOD_ORAD[1], HOOD_OC[1] + 0.85, 0.05)
    ts = np.arange(0.6, 2.8, 0.05)
    rim = []
    for a in np.radians(np.arange(-112, 113, 8)):
        d = V3(math.sin(a), 0.0, math.cos(a))
        for y in ys:
            pts = np.array([P(V3(0, y, HOOD_OC[2]) + d * t) for t in ts])
            ins = np.nonzero(f.sample(pts) < 0)[0]
            if len(ins):
                rim.append(P(V3(0, y + 0.12, HOOD_OC[2]) + d * (ts[ins[0]] + 0.08)))
                break
    rr = config.fdm_pick(0.3, 0.6)
    for a, b in zip(rim[:-1], rim[1:]):
        if np.linalg.norm(b - a) < 1.5 * s:
            f.add(Cone(a, b, rr), k=0.12 * s)


def hood_folds(f, J):
    """Drape folds: grooves radiating back from the opening over the crown and sides, and folds hanging
    from the cowl over the shoulders, all laid on the built surface."""
    hs, R, s, Rc = J["hs"], J["Rh"], J["s"], J["Rc"]
    gw = config.fdm_pick(1.0, 1.35)
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * hs)
    for sx, y0, w in ((-1, -0.9, 1.0), (-1, 0.1, 0.8), (1, -0.8, 1.0), (1, 0.2, 0.8)):
        us = np.linspace(0.0, 1.0, 7)  # down the side of the hood from near the crown toward the nape
        cs = [P((0, y0 + 1.9 * u, 1.1 - 2.5 * u)) for u in us]
        ds = [R @ _n(V3(sx, 0.1, 0.55 - 0.7 * u)) for u in us]
        fold_path(f, cs, ds, 0.07 * gw * w, 0.22 * gw * w, 0.25)
    up_c = Rc @ V3(0, 0, 1)
    c0 = J["neck"] + Rc @ (V3(0, 0.3, 0.05) * s)
    for a in (-120, -88, -58, -30, 34, 62, 92, 124, 158, -155, 180):
        ar = math.radians(a)
        d = Rc @ V3(math.sin(ar), -math.cos(ar), 0.0)
        zs = np.linspace(0.75, -1.25, 5)
        fold_path(f, [c0 + up_c * z * s for z in zs], [_n(d - up_c * 0.35)] * len(zs), 0.1 * gw, 0.34 * gw, 0.2, t_max=7.0)


# ------------------------------------------------------------------ cloak
def cape_ops(J):
    """Shoulder cape the cloak hangs from: a rounded shell over the shoulders and upper arms, its lower
    edge sloping down toward the back, open in a V at the throat."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ V3(0, 0, 1)
    fwd = Rc @ V3(0, -1, 0)
    outer = Union([E((0, 0.35, 1.3), (4.95, 3.45, 2.45)), E((0, 1.05, 0.1), (4.55, 2.95, 2.5))], k=0.8 * s)
    m = Inter(outer, Plane(Pc((0, 0, -0.85)), -_n(up + fwd * 0.25)), 0.12 * s)
    v = Cone(Pc((0, -3.5, -0.9)), Pc((0, -2.6, 2.2)), 0.55 * s, 1.15 * s)
    return [("add", Diff(m, v, 0.25 * s), 0.35)]


class Cloak(Skirt):
    """Open cloak shell (Skirt) with irregular folds: three fold frequencies with their own phases, so
    the folds vary in width and depth round the body instead of an even ripple, deepening toward the
    hem; a slightly ragged hem line."""

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - self.c[0], Y - self.c[1]
        th = np.arctan2(x, -y) - self.yaw
        th = (th + np.pi) % (2 * np.pi) - np.pi
        depth = np.clip(self.zt - Z, 0.0, None)
        amp, nf = self.folds
        frac = np.clip(depth / max(self.zt - self.zb, 1e-6), 0.0, 1.0)
        half_open = self.o0 + (self.o1 - self.o0) * frac
        edge = np.clip(1.0 - (np.abs(th) - half_open) / 0.7, 0.0, 1.0)  # fuller folds where the front edges hang
        env = np.clip(depth / 4.0, 0.0, 1.0) * (0.55 + 0.45 * frac) * (1.0 + 0.6 * edge)
        ripple = (np.sin(nf * th + 0.7) + 0.55 * np.sin((nf - 4) * th + 2.3 + 0.8 * frac) +
                  0.3 * np.sin((nf + 5) * th + 4.1)) * env / 1.3
        r0 = 1.0 / np.sqrt((np.sin(th) / self.rx) ** 2 + (np.cos(th) / self.ry) ** 2)
        rc = r0 + self.flare * depth + amp * ripple + 0.9 * edge ** 2 * np.clip(depth / 5.0, 0.0, 1.0)  # front edges fall outward
        r = np.sqrt(x * x + y * y)
        d_shell = np.abs(r - rc) - 0.5 * self.t
        zb = self.zb + self.hem_amp * (np.sin(5 * th + 1.3) + 0.4 * np.sin(13 * th + 0.4))
        d_z = np.maximum(Z - self.zt, zb - Z)
        d_open = (half_open - np.abs(th)) * rc
        d = np.maximum(np.maximum(d_shell, d_z), d_open)
        rb = 0.62 * self.t
        bead_hem = np.maximum(np.sqrt((r - rc) ** 2 + (Z - zb - 0.3 * self.t) ** 2) - rb, d_open)
        rbo = 0.75 * self.t  # rolled front edges: a fuller bead than the hem
        bead_open = np.maximum(np.sqrt((r - rc + 0.15 * self.t) ** 2 + (d_open + 0.35 * self.t) ** 2) - rbo, d_z)
        return np.minimum(d, np.minimum(bead_hem, bead_open))


def cloak_details(f, J, cloak, g, H, rng):
    """Stitched hem band, frayed V notches in the hem, two sewn patches and a darned tear on the back."""
    pel = J["pelvis"]
    c = np.array([cloak.c[0], cloak.c[1], 0.0])
    up = V3(0, 0, 1)
    # long folds falling beside each front edge, widening toward the hem
    zs = np.linspace(cloak.zt - 4.5, cloak.zb + 1.2, 9)
    for sg in (-1, 1):
        for dl, w in ((0.32, 1.0), (0.8, 0.8)):
            ds = []
            for z in zs:
                frac = (cloak.zt - z) / (cloak.zt - cloak.zb)
                th = sg * (cloak.o0 + (cloak.o1 - cloak.o0) * frac + dl) + cloak.yaw
                ds.append(V3(math.sin(th), -math.cos(th), 0.0))
            fold_path(f, [np.array([c[0], c[1], z]) for z in zs], ds, 0.3 * w, 0.8 * w, 0.15, t_max=12.0, gap=3.5)
    hem = []
    for a in np.radians(np.arange(-180, 180, 6)):
        th = a - cloak.yaw
        if abs(th) < cloak.o1 + 0.12:
            continue
        d = V3(math.sin(a), -math.cos(a), 0.0)
        zb = cloak.zb + cloak.hem_amp * (math.sin(5 * th + 1.3) + 0.4 * math.sin(13 * th + 0.4))
        q = f.surface_point(np.array([c[0], c[1], zb + 0.9]), d, t_max=12.0)
        if q is not None:
            hem.append((q, d, zb))
    for i, (q, d, zb) in enumerate(hem):
        if not config.FDM:  # stitches along the hem band
            f.sub(Sphere(q + up * 0.25, 0.09), k=0.02)
        if i % 5 == 2:  # frayed V notch cut up from the hem
            b = np.array([q[0], q[1], zb])
            f.sub(Cone(b - up * 0.4, b + up * (0.75 + 0.35 * rng.random()), config.fdm_pick(0.34, 0.5), 0.05), k=0.05)
    # patches and a darned tear on the back of the cloak
    for (az, z, w, hh, rot) in ((172, 12.5, 2.0, 1.7, 0.2), (-128, 6.5, 1.6, 1.4, -0.25)):
        a = math.radians(az)
        d = V3(math.sin(a), -math.cos(a), 0.0)
        q = f.surface_point(np.array([pel[0], pel[1] + 0.35, H + z]), d, t_max=11.0)
        if q is not None:
            patch(f, q, grad(f, q), w, hh, rot)
    a = math.radians(140)
    d = V3(math.sin(a), -math.cos(a), 0.0)
    pts = []
    for z in np.linspace(7.6, 10.4, 7):
        q = f.surface_point(np.array([pel[0], pel[1] + 0.35, H + z]), d, t_max=11.0)
        if q is not None:
            pts.append(q)
    for a_, b_ in zip(pts[:-1], pts[1:]):  # the tear: a sewn-up seam with cross stitches
        f.sub(Cone(a_, b_, 0.1), k=0.03)
    if not config.FDM:
        for q in pts[1:-1]:
            n = grad(f, q)
            sd = _n(np.cross(n, up))
            f.add(Cone(q - sd * 0.35 + up * 0.12, q + sd * 0.35 - up * 0.12, 0.09), k=0.03)


def patch(f, p, n, w, hgt, rot, th=0.22, emb=0.25):
    """Stitched patch at surface point p (normal n): a thin rounded plate with a row of stitch holes."""
    u = _n(np.cross((0, 0, 1.0), n))
    v = np.cross(n, u)
    u, v = math.cos(rot) * u + math.sin(rot) * v, -math.sin(rot) * u + math.cos(rot) * v
    th = config.fdm_min(th, 0.4)
    f.add(Box(p + n * (th - emb) / 2, (w / 2, hgt / 2, (th + emb) / 2), 0.12, np.stack([u, v, n], 1)), k=0.08)
    if config.FDM:
        return
    for a in np.radians(np.arange(0, 360, 24)):
        q = p + u * (w / 2 - 0.22) * math.cos(a) * 1.08 + v * (hgt / 2 - 0.22) * math.sin(a) * 1.08 + n * th
        f.sub(Sphere(q, 0.09), k=0.02)


def brooch(f, J):
    """Ring brooch pinning the cloak at the throat: a penannular ring, a pin across it and a boss."""
    s, Rc = J["s"], J["Rc"]
    fwd, up = Rc @ V3(0, -1, 0), Rc @ V3(0, 0, 1)
    q = f.surface_point(J["chest"] + up * 1.1 * s, _n(fwd + up * 0.1), t_max=8.0)
    if q is None:
        return
    n = grad(f, q)
    rf = config.r_feature
    c = q + n * 0.1
    f.add(Torus(c, n, 0.6, rf(0.17)), k=0.05)
    sd = _n(np.cross(n, up))
    dp = _n(sd + up * 0.5)
    f.add(Cone(c - dp * 1.0 + n * 0.12, c + dp * 1.05 + n * 0.12, rf(0.13), rf(0.1)), k=0.04)  # pin across the ring
    f.add(Sphere(c - dp * 0.05 + n * 0.12, rf(0.2)), k=0.04)  # the pin's hinge loop


# ------------------------------------------------------------------ belt gear
def _belt_point(f, J, ang, dz=0.0):
    """Surface point on the belt line at angle `ang` (degrees, 0 = front, 90 = the figure's left)."""
    s, Rp = J["s"], J["Rp"]
    wc = J["pelvis"] + Rp @ (V3(0, 0, 1.3) * s) + V3(0, 0, dz)
    a = math.radians(ang)
    d = Rp @ V3(math.sin(a), -math.cos(a), 0.0)
    return f.surface_point(wc, d, t_max=8.0), d


def belt_gear(f, J):
    """Flap pouch (front right of the buckle) and a dagger in a tooled sheath tucked slantwise through the
    belt (front left)."""
    rf = config.r_feature
    up = V3(0, 0, 1)
    q, d = _belt_point(f, J, -20, dz=-0.15)
    if q is not None:  # flap pouch hanging from the belt
        tg = _n(np.cross(up, d))
        M = np.stack([tg, d, up], 1)
        c = q + d * 0.5 - up * 0.95
        f.add(Box(c, V3(0.9, 0.5, 0.95), 0.3, M), k=0.12)
        f.add(Box(c + d * 0.42 + up * 0.35, V3(0.95, 0.25, 0.65), 0.2, M), k=0.1)  # flap
        f.add(Sphere(c + d * 0.68 - up * 0.2, rf(0.22)), k=0.05)  # button
        if not config.FDM:
            for x in np.linspace(-0.7, 0.7, 6):
                f.sub(Sphere(c + d * 0.67 + tg * x + up * 0.82, 0.08), k=0.02)
    q, d = _belt_point(f, J, 13)
    if q is not None:  # dagger: the sheath runs down and to the left under the belt, the hilt rises above it
        tg = _n(np.cross(up, d))
        ax = _n(-up + tg * 0.55)  # blade direction
        top = q + d * 0.45 + up * 0.15
        tipp = top + ax * 3.6
        tube(f, [top, tipp - ax * 0.4], [0.48, 0.34], k=0.05)  # sheath
        f.add(Cone(tipp - ax * 0.6, tipp, 0.38, 0.24), k=0.05)  # chape
        f.add(Cone(top - ax * 0.05, top + ax * 0.45, 0.54), k=0.04)  # throat
        gq = top - ax * 0.2
        gx = _n(np.cross(ax, d))
        f.add(Cone(gq - gx * 0.8, gq + gx * 0.8, rf(0.22)), k=0.04)  # guard
        f.add(Cone(gq, gq - ax * 1.4, config.r_haft(0.3)), k=0.04)  # grip
        f.add(Sphere(gq - ax * 1.6, 0.4), k=0.05)  # pommel
        if not config.FDM:
            for t in (0.35, 0.75, 1.15):
                f.add(Torus(gq - ax * t, ax, config.r_haft(0.3), 0.07), k=0.02)  # grip binding
            f.sub(Cone(top + ax * 1.0 + d * 0.46, tipp - ax * 0.9 + d * 0.34, 0.06), k=0.02)  # tooling line


def waterskin(f, c, out, rf=config.r_feature):
    """Leather waterskin hanging on a cord from c, on the `out` side: a plump bag with a side seam, a
    bound neck and a stopper."""
    up = V3(0, 0, 1)
    tg = _n(np.cross(up, out))
    neck = c + out * 0.35 - up * 0.9
    body = neck + out * 0.25 - up * 1.75
    f.add(Cone(c, neck + up * 0.2, config.fdm_pick(0.3, 0.5)), k=0.05)  # cord
    f.add(Ellipsoid(body, V3(0.95, 0.7, 1.3), np.stack([tg, out, up], 1)), k=0.2)
    f.add(Cone(neck - up * 0.1, body + up * 0.9, 0.36, 0.58), k=0.15)  # neck
    f.add(Torus(neck - up * 0.05, up, 0.38, rf(0.14)), k=0.04)  # binding round the neck
    f.add(Cone(neck, neck + up * 0.4 + out * 0.2, 0.28, 0.24), k=0.04)  # stopper
    if not config.FDM:  # side seam
        f.sub(Cone(body + tg * 0.9 + up * 0.85, body + tg * 0.88 - up * 1.05, 0.07), k=0.03)


# ------------------------------------------------------------------ legs and boots
def boot_laces(f, J, sx):
    """Criss-cross laces up the front of the boot shaft, under the turned-down cuff."""
    if config.FDM:
        return
    K, A = J[("knee", sx)], J[("ankle", sx)]
    ax = _n(K - A)
    fw = _n(J[("toe", sx)] - ax * (J[("toe", sx)] @ ax))
    sd = _n(np.cross(ax, fw))
    tp = A + (K - A) * 0.42
    rows = []
    for t in np.linspace(0.05, 0.72, 5):
        c = A + (tp - A) * t
        row = []
        for sg in (-1, 1):
            q = f.surface_point(c, _n(fw + sd * sg * 0.38), t_max=3.5)
            row.append(q)
        if all(p is not None for p in row):
            rows.append(row)
    for (a0, a1), (b0, b1) in zip(rows[:-1], rows[1:]):
        for p, q in ((a0, b1), (a1, b0)):
            f.add(Cone(p, q, 0.1), k=0.03)
    for row in rows:
        for p in row:
            f.sub(Sphere(p, 0.11), k=0.02)  # eyelets


# ------------------------------------------------------------------ staff
def staff(f, B, sd, L, rs, rh, seed):
    """Natural walking staff: a gentle bow, grain lines, branch scars, a gnarled root head, a leather grip
    bound round the hand with a hanging tie, and an iron ferrule."""
    rng = np.random.default_rng(seed)
    side = _n(np.cross(sd, (0, 0, 1.0)))
    up2 = np.cross(side, sd)
    bow = lambda t: B + sd * t + side * 0.35 * math.sin(math.pi * t / L) + up2 * 0.12 * math.sin(2 * math.pi * t / L)
    ts = np.linspace(0, L, 14)
    pts = [bow(t) for t in ts]
    rad = [rs * (0.9 + 0.2 * t / L) for t in ts]  # thicker toward the head
    tube(f, pts, rad, k=0.05)
    axis = lambda t: _n(bow(min(t + 0.2, L)) - bow(max(t - 0.2, 0)))
    if not config.FDM:  # grain: shallow lines running along the shaft, drifting slightly round it
        for j in range(7):
            ph = 2 * math.pi * j / 7 + rng.uniform(-0.2, 0.2)
            gp = []
            for t in np.linspace(1.4, L - 2.6, 16):
                a = ph + 0.04 * t
                d = math.cos(a) * side + math.sin(a) * up2
                q = f.surface_point(bow(t), d, t_max=2.0)
                if q is not None:
                    gp.append(q)
            for a_, b_ in zip(gp[:-1], gp[1:]):
                if np.linalg.norm(b_ - a_) < 3.0:
                    f.sub(Cone(a_, b_, 0.055), k=0.02)
    for t, a in ((6.0, 0.6), (13.5, 3.2), (23.0, 1.9)):  # branch scars: an oval boss with a cut stub
        d = math.cos(a) * side + math.sin(a) * up2
        c = bow(t) + d * rs * 0.55
        M = _basis(d, axis(t))
        f.add(Ellipsoid(c, V3(rs * 0.6, rs * 0.85, rs * 0.55), M), k=0.15)
        if not config.FDM:
            f.sub(Ellipsoid(c + d * rs * 0.55, V3(0.16, 0.26, 0.12), M), k=0.05)
    top = bow(L)
    hd = axis(L)
    f.add(Ellipsoid(top - hd * 0.2, V3(rs * 1.3, rs * 1.2, rs * 1.7), _basis(hd, side)), k=0.25)  # gnarled root head
    f.add(Ellipsoid(top + hd * 0.6 + side * 0.35, V3(rs * 0.95, rs * 0.85, rs * 1.15), _basis(_n(hd + side * 0.5), up2)), k=0.25)
    f.add(Ellipsoid(top + hd * 0.2 - side * 0.3 - up2 * 0.25, V3(rs * 0.8, rs * 0.75, rs * 1.0), _basis(_n(hd - side * 0.6), up2)), k=0.2)
    f.add(Cone(top + hd * 0.6 + side * 0.35, top + hd * 1.3 + side * 1.05 + up2 * 0.1, config.r_haft(rs * 0.55), config.r_haft(rs * 0.45)), k=0.12)  # broken twig
    # leather grip round the hand: a sleeve, a binding at each end, and a tie hanging below
    th_ = float((np.asarray(rh) - B) @ sd)
    g0, g1 = th_ - 2.2, th_ + 2.0
    gpts = [bow(t) for t in np.linspace(g0, g1, 6)]
    tube(f, gpts, [rs + 0.14] * 6, k=0.04)
    if not config.FDM:  # the strap's spiral edge
        u0 = side
        for i in range(48):
            t = g0 + (g1 - g0) * i / 47
            a = 2 * math.pi * 4 * i / 47
            dd = math.cos(a) * u0 + math.sin(a) * up2
            f.sub(Sphere(bow(t) + dd * (rs + 0.16), 0.07), k=0.02)
    for t in (g0, g1):
        f.add(Torus(bow(t), axis(t), rs + 0.16, config.r_feature(0.2)), k=0.04)
    kn = bow(g0 - 0.15) + side * (rs + 0.25)
    f.add(Sphere(kn, config.r_feature(0.32)), k=0.05)
    tie = [kn, kn - V3(0, 0, 1.2) + side * 0.3, kn - V3(0, 0, 2.3) + side * 0.25]
    for a_, b_ in zip(tie[:-1], tie[1:]):
        f.add(Cone(a_, b_, config.fdm_pick(0.3, 0.5)), k=0.05)
    f.add(Torus(bow(L - 3.6), axis(L - 3.6), rs + 0.06, config.r_feature(0.16)), k=0.04)  # cord lashed round the staff
    waterskin(f, bow(L - 3.6) + _n(V3(-0.7, -0.7, 0)) * (rs + 0.1), _n(V3(-0.7, -0.7, 0)))  # hung on the staff
    # iron ferrule at the foot
    f.add(Cone(B - sd * 0.1, B + sd * 1.1, rs * 1.08, rs * 1.0), k=0.03)
    f.add(Torus(bow(1.1), sd, rs * 1.02, config.r_feature(0.14)), k=0.03)


# ------------------------------------------------------------------ base
def base_props(H, seed):
    """A shallow puddle between the cobbles, a fallen leaf and a few loose stones."""
    ops = []
    pc = V3(4.0, -6.6, H - 0.7)
    blobs = [Ellipsoid(pc, V3(2.6, 1.6, 0.95)), Ellipsoid(pc + V3(1.6, 0.8, 0), V3(1.5, 1.2, 0.95)),
             Ellipsoid(pc + V3(-1.5, 0.6, 0), V3(1.3, 1.0, 0.95))]
    ops.append(("add", Inter(Union(blobs, k=0.6), Plane(V3(0, 0, H + 0.13), V3(0, 0, 1)), 0.05), 0.15))  # still water
    # fallen leaf: a flat oval blade, lifted at the tip, with a midrib, veins and a stalk
    lc = V3(-2.6, -8.6, H + 0.24)
    ld = _n(V3(1.0, 0.45, 0.0))
    ls = _n(np.cross(V3(0, 0, 1), ld))
    lt = config.fdm_pick(0.3, 0.5)
    M = np.stack([ls, ld, V3(0, 0, 1)], 1)
    ops.append(("add", Ellipsoid(lc, V3(1.25, 2.1, lt), M), 0.1))
    ops.append(("add", Ellipsoid(lc + ld * 1.35 + V3(0, 0, 0.18), V3(0.75, 0.95, lt * 0.9), _basis(_n(V3(0, 0, 1) - ld * 0.3), ld)), 0.25))
    ops.append(("add", Cone(lc - ld * 1.95, lc - ld * 2.8 + ls * 0.25 - V3(0, 0, 0.1), config.r_feature(0.16)), 0.04))  # stalk
    if not config.FDM:
        ops.append(("sub", Cone(lc - ld * 1.9 + V3(0, 0, lt), lc + ld * 1.9 + V3(0, 0, lt + 0.12), 0.07), 0.02))  # midrib groove
        for t in (-1.1, -0.4, 0.3, 1.0):
            for sg in (-1, 1):
                a0 = lc + ld * t + V3(0, 0, lt * 0.95)
                ops.append(("sub", Cone(a0, a0 + ls * sg * 0.95 + ld * 0.55 - V3(0, 0, 0.05), 0.05), 0.02))
    rng = np.random.default_rng(seed + 9)
    for (x, y, r) in ((8.6, -5.6, 0.65), (9.7, -3.6, 0.45), (-5.9, -9.2, 0.6), (0.9, -10.3, 0.45), (-9.9, 3.2, 0.55)):
        ax = _n(rng.normal(0, 1, 3) * V3(1, 1, 0.3) + V3(0, 0, 0.2))
        ops.append(("add", Ellipsoid(V3(x, y, H + 0.05), V3(r * 1.3, r, r * 0.75), _basis(V3(0, 0, 1), ax)), 0.12))
    return ops


# ------------------------------------------------------------------ model
def build(seed=44):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.135)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    ops += torso_ops(J)
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.25)
        ops += bk.leg_ops(J, sx, trouser=1.1)
        b, d = bk.boot_ops(J, sx, ground=g, top=0.42)
        ops += b
        det += d
    hb, hd, P = bk.head_ops(J, hair=None, ears=False, jaw=1.1, age=0.7)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    # a square, stubbled jaw; a scar through the lip and another down the right cheek
    face = [("add", E((0, -1.3, -1.55), (1.4, 1.0, 0.85)), 0.4),
            ("sub", Cone(P((0.18, -2.4, -1.05)), P((0.4, -2.25, -1.85)), 0.06 * hs), 0.03),
            ("sub", Cone(P((-0.55, -2.18, -0.3)), P((-1.2, -1.68, -1.35)), 0.065 * hs), 0.03)]
    for sx in (-1, 1):
        face.append(("sub", E((sx * 1.15, -1.75, -1.0), (0.38, 0.45, 0.45)), 0.35))  # lean cheek under the cheekbone
    hood, hood_det = hood_ops(J)
    pel = J["pelvis"]
    zt = J["chest"][2] + 0.9 * s
    cloak = Cloak((pel[0] - 0.2, pel[1] + 0.55, 0), 3.85 * s, 3.15 * s, zt, g + 1.15, config.fdm_pick(1.0, 1.45),
                  flare=0.2, open0=0.46, open1=0.86, folds=(config.fdm_pick(0.7, 0.6), 11), hem_amp=0.22, vent=0.0, yaw=6)
    cape = cape_ops(J)
    # ---- right hand on the staff
    rh = J[("hand", -1)]
    B = V3(-7.6, -4.6, H - 0.2)
    sd = _n(rh - B)
    L = 31.0
    rs = config.r_haft(0.56)
    hand_r = bk.grip_ops(rh, sd, (-0.85, 0.35, 0.2), rs + 0.14, s=s * 0.95, thumb_end=1, nails=False)
    # ---- left hand on the sword hilt; scabbard angled down and back under the cloak
    lh = J[("hand", 1)]
    d_s = _n((0.3, 0.85, -1.0))
    hand_l = bk.grip_ops(lh, -d_s, (0.9, 0.0, 0.45), 0.45, s=s * 0.95, thumb_end=-1, nails=False)
    guard = lh + d_s * 1.35
    props = base_props(H, seed)
    allops = ops + det + hood + cape + hb + face + [("add", cloak, 0)] + hand_r + hand_l + props
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], B[2] + sd[2] * L + 2.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    # tunic belt with a buckle, sleeve and trouser folds
    Rp = J["Rp"]
    wc = pel + Rp @ (V3(0, 0, 1.3) * s)
    belt = surface_ring(f, wc, Rp @ V3(0, 0, 1), Rp @ V3(0, -1, 0), 0.4 * s, n=40, out=0.1)
    add_strap(f, belt, wc, 0.75 * s, config.fdm_min(0.38 * s, 1.0), k=0.1)
    fp = Rp @ V3(0, -1, 0)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ V3(0, 1, 0)))
        Mb = _basis(fp, Rp @ V3(0, 0, 1))[:, [0, 2, 1]]
        f.add(Box(front + fp * 0.22 * s, np.array([0.5 * s, config.fdm_min(0.2 * s, 0.5), 0.45 * s]), 0.1 * s, Mb), k=0.06)
        f.sub(Box(front + fp * 0.42 * s, np.array([0.28, 0.2, 0.25]) * s, 0.05 * s, Mb), k=0.04)
    for sx in (-1, 1):
        sleeve_folds(f, J[("elbow", sx)], J[("sh", sx)], 1.1 * s, n=2, s=s, side=J[("wrist", sx)] - J[("elbow", sx)])
        boot_laces(f, J, sx)
    # tunic hem: a short skirt below the belt, with a stitched edge
    tunic = Skirt((pel[0], pel[1] + 0.05, 0), 3.15 * s, 2.3 * s, pel[2] + 0.9 * s, pel[2] - 1.9 * s, config.fdm_pick(0.7, 1.1),
                  flare=0.15, open0=0.0, open1=0.0, folds=(0.18, 9), hem_amp=0.12, vent=0.0)
    f.add(tunic, k=0.3)
    belt_gear(f, J)
    # sword: scabbard (pressing the cloak out behind the hip), guard, wrapped grip, pommel
    throat = guard + d_s * 0.25
    tip = throat + d_s * 10.5
    tube(f, [throat, tip - d_s * 0.6], [0.62, 0.48], k=0.05)
    f.add(Cone(tip - d_s * 0.9, tip, 0.58, 0.36), k=0.06)  # chape
    f.add(Cone(throat - d_s * 0.05, throat + d_s * 0.7, 0.72), k=0.05)  # locket
    gx = _n(np.cross(d_s, (0, -1.0, 0.25)))
    f.add(Cone(guard - gx * 1.5, guard + gx * 1.5, config.r_feature(0.3)), k=0.06)  # cross-guard
    for sg in (-1, 1):
        f.add(Sphere(guard + gx * sg * 1.55 + d_s * 0.12, config.r_feature(0.4)), k=0.05)  # quillon finials
    f.add(Cone(guard - d_s * 0.1, lh - d_s * 1.35, 0.42, 0.4), k=0.04)  # grip
    grip_wrap(f, lh - d_s * 0.2, d_s, 2.2, 0.42, turns=5, s=1.0)
    f.add(Sphere(lh - d_s * 1.65, 0.62), k=0.06)  # pommel
    f.add(Cone(lh - d_s * 1.4, lh - d_s * 1.9, 0.35), k=0.04)
    # cloak; it falls over the right arm where the arm pushes out through it
    f.apply(cloak, "add", 0.3)
    for op, q, k in cape:
        f.apply(q, op, k)
    sh_r, el_r = J[("sh", -1)], J[("elbow", -1)]
    f.add(Cone(sh_r + V3(0, 0, 0.3), lerp(sh_r, el_r, 0.8) + V3(0, 0, 0.1), 1.7 * s, 1.35 * s), k=0.5)
    f.add(Cone(lerp(sh_r, el_r, 0.3) + V3(0, 0.3, -0.6), lerp(sh_r, el_r, 0.75) + V3(0, 0.4, -2.2), 0.95 * s, 0.7 * s), k=0.6)
    cloth_noise(f, J, seed, amp=config.fdm_pick(0.05, 0.03), cell=1.6, keep_clear=[(J["head"], 3.2 * hs), (lh, 1.6), (rh, 1.6)])
    cloak_details(f, J, cloak, g, H, rng)
    texture(f, lambda Pk: Pk[:, 2] < J["neck"][2] - 1.5, config.fdm_pick(0.03, 0.0), 0.28, seed + 3, stretch=(1.0, 1.0, 0.35))
    # ---- face, then the hood round it (the face's temple hollows must not cut the hood)
    for op, q, k in hb + face + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in hood + hood_det:
        f.apply(q, op, k)
    hood_hem(f, J)
    hood_folds(f, J)
    brooch(f, J)
    if not config.FDM:  # stubble on the jaw, chin and upper lip
        C = J["head"]

        def jaw(Pk):
            ql = (Pk - C) @ Rh / hs
            return (ql[:, 1] < -0.9) & (ql[:, 2] < -0.95) & (ql[:, 2] > -2.6)
        texture(f, jaw, 0.03, 0.1, seed + 6, band=0.2)
    # ---- staff and hands; gloves with flared cuffs
    staff(f, B, sd, L, rs, rh, seed)
    for op, q, k in hand_r + hand_l:
        f.apply(q, op, k)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(wr + ax * 0.35, wr - ax * 0.75, 0.6 * s, 0.8 * s), k=0.15)  # glove cuff, flaring over the sleeve
        if not config.FDM:
            f.sub(Torus(wr - ax * 0.55, ax, 0.8 * s, 0.06), k=0.02)  # cuff seam
    for op, q, k in props:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hooded_stranger.py",
#  "items": [
#   {"id": "detail:hooded_stranger", "name": "Hooded Stranger", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/hooded_stranger.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["urban"],
#     "features": ["boots", "cloak", "hood", "scar", "stubble", "tunic"],
#     "gear": ["brooch", "gloves", "pouch", "waterskin"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["stranger"],
#     "weapons": ["dagger", "staff", "sword"]}}
#  ]}
# ///
