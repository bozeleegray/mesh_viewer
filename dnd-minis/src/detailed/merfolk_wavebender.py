"""Merfolk Wavebender, Medium, 25 mm base: a merfolk sea-mage risen out of the swell on her own tail, drawing one long
ribbon of water out of the sea. It climbs past her lowered left palm, sweeps round behind her shoulders and breaks over
her raised right hand in a crest of foam claws.

Body: an analytic torso (elliptical sections along height) running into a scaled tail (`_scaled_tube`: overlapping
scales in arc length and angle round a curved axis) that dives into the swell and lifts a rayed fluke behind her right
side. She wears a bodice of the same scales with a scalloped neckline, a belt of pearls with a shell clasp, a
necklace, and a crown of branching coral. Fins: ears, forearms, hips. Head, hands and hair cap from the Rusalka's kit.

Base: open sea with ripple rings round everything that breaks the surface, a reef rock with coral, a starfish and a
scallop, and a leaping fish.

No SRD stat block, so the base is engraved with the name only. The sculpt is original.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side; z = 0 is the base top until the end of `build`.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import FAR, Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smin
from detailed.canine import _n
from detailed.folk import Torus
from detailed.imp import Panel
from detailed.membrane import polyline
from detailed.rusalka import _hair_cap, _hand, _head_ops, _limb, _pc
from detailed.undead import spline

META = {"name": "Merfolk Wavebender", "diam": 25.0, "size": "M", "height": 26.0, "color": (70, 138, 150)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "elemental", "role": "caster",
        "weapons": ["water ribbon"], "gear": ["coral crown", "pearl belt", "shell necklace", "scale bodice"], "armor": "none",
        "features": ["fish tail", "fluke", "fin ears", "forearm fins", "scales", "long hair", "water magic"],
        "pose": "risen from the swell, sweeping a ribbon of water round her and over her raised hand"}
HEAD_TOP = None
W = 0.75  # water level above the base top
A = np.array

# torso sections by height: half width, half depth, centre
_RX = _pc((6.5, 2.35), (8.6, 2.6), (9.8, 2.35), (11.3, 1.78), (12.8, 2.0), (14.2, 2.3), (15.2, 2.15), (16.0, 1.25), (16.8, 0.84), (18.6, 0.82))
_RY = _pc((6.5, 2.2), (8.6, 2.1), (9.8, 1.8), (11.3, 1.38), (12.8, 1.55), (14.2, 1.6), (15.2, 1.35), (16.0, 1.0), (16.8, 0.84), (18.6, 0.82))
_CX = _pc((6.5, 0.55), (8.6, 0.6), (11.3, 0.3), (13.5, -0.1), (16.0, -0.1), (18.6, -0.2))
_CY = _pc((6.5, 1.5), (8.6, 1.35), (11.3, 0.7), (13.5, 0.75), (16.0, 0.8), (18.6, 0.35))

TAIL = [(0.6, 1.35, 9.0), (0.6, 1.55, 6.6), (0.2, 1.5, 4.2), (-1.6, 2.0, 2.2), (-4.2, 3.9, 1.5), (-6.2, 5.3, 3.0), (-6.5, 5.5, 5.8)]
TAIL_R = [2.3, 2.3, 2.0, 1.75, 1.3, 0.95, 0.68]
ENTRY = [(0.0, 1.6, 3.6), (-5.9, 5.1, 2.0), (7.4, -4.6, 1.8)]  # where tail and ribbon break the surface: x, y, ripple start


def _scales(s, a, n, pitch, amp):
    """Height of overlapping scales at arc length s (growing toward the fluke) and angle a; n scales round."""
    q = s / pitch
    k = np.floor(q)
    fr = q - k
    xx = lambda kk: 2 * np.mod(n * a / (2 * np.pi) + 0.5 * np.mod(kk, 2), 1.0) - 1  # noqa: E731
    lip = 0.92 * np.sqrt(np.clip(1 - xx(k - 1) ** 2, 0, 1))  # rounded rim of the scale one row up
    return amp * np.where(fr < lip, (1 + fr) / 1.95, fr / 1.95)


def _surf(a, z, lift=0.0):
    """Point on the torso at angle a (0 = front, positive toward her left)."""
    return A([_CX(z) + (_RX(z) + lift) * math.sin(a), _CY(z) - (_RY(z) + lift) * math.cos(a), z])


def _torso():
    amp, n, pitch = config.fdm_pick(0.2, 0.24), config.fdm_pick(16, 11), config.fdm_pick(0.88, 1.3)

    def fn(X, Y, Z):
        z = np.clip(Z, 6.5, 18.6)
        rx, ry = _RX(z), _RY(z)
        x, y = X - _CX(z), Y - _CY(z)
        k0 = np.sqrt((x / rx) ** 2 + (y / ry) ** 2) + 1e-6
        k1 = np.sqrt((x / rx ** 2) ** 2 + (y / ry ** 2) ** 2) + 1e-6
        d = k0 * (k0 - 1) / k1
        a = np.arctan2(x / rx, -y / ry)
        neck = 14.15 + 0.5 * np.abs(np.sin(1.5 * a)) - 0.5 * np.exp(-(a / 0.35) ** 2)
        body = np.clip((neck - Z) / 0.12, 0, 1)
        d = d - body * (0.12 + _scales(20.0 - Z, a, n, pitch, amp))
        d = d + 0.1 * np.exp(-(x / 0.35) ** 2) * (y > 0) * np.clip((Z - 14.2) / 0.5, 0, 1)  # spine
        return np.maximum(np.maximum(d * 0.8, 6.6 - Z), Z - 17.6)
    return Func(fn, (-3.4, -2.4, 6.6), (4.0, 4.6, 17.6))


def _scaled_tube(pts, rs, amp, n, pitch):
    """Tail: a tube with overlapping scales, by the nearest point of its axis."""
    Q = A(spline([A(p, float) for p in pts], 40))
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    R = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs)
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    U = np.zeros_like(Q)
    u = A([0, -1.0, 0])
    for i, t in enumerate(T):  # parallel transport, so the rows do not twist
        u = _n(u - t * (u @ t))
        U[i] = u
    V = np.cross(T, U)
    tree = cKDTree(Q)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = tree.query(P, distance_upper_bound=4.0)
        out = np.full(len(P), FAR, np.float32)
        ok = np.isfinite(dist)
        P, i = P[ok], i[ok]
        o = P - Q[i]
        t = (o * T[i]).sum(1)
        end = np.where((i == 0) | (i == len(Q) - 1), np.abs(t), 0.0)
        u, v = (o * U[i]).sum(1), (o * V[i]).sum(1)
        r = np.sqrt(u * u + v * v + end * end)
        out[ok] = (r - R[i] - _scales(L[i] + t, np.arctan2(v, u), n, pitch, amp * np.clip(R[i] / 1.4, 0.55, 1))) * 0.85
        return out.reshape(X.shape)
    m = max(rs) + amp + 0.1
    return Func(fn, Q.min(0) - m, Q.max(0) + m), Q


def _fan(root, tips, t, hint, scallop=0.16, ray=0.4):
    """Fin: panels between rays from one root (or a list of roots) to the tips, each ray a tapering spine."""
    roots = root if isinstance(root, list) else [root] * len(tips)
    ops = []
    for i in range(len(tips) - 1):
        ops += Panel(polyline([roots[i], tips[i]]), polyline([roots[i + 1], tips[i + 1]]), t, 7, 4, scallop, 0.0, hint).ops()
    for r, q in zip(roots, tips):
        ops.append(("add", Cone(r, q + _n(q - r) * 0.25, config.fdm_pick(ray + 0.06, 0.62), config.fdm_pick(0.34, 0.54)), 0.12))
    return ops


def _sea(seed):
    n1, n2 = Noise2(3.4, seed), Noise2(1.1, seed + 1)

    def fn(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        h = W + 0.16 * n1(X, Y) + 0.05 * n2(X, Y)
        for x, y, r0 in ENTRY:
            q = np.sqrt((X - x) ** 2 + (Y - y) ** 2) + 0.3 * n1(X + 9, Y)
            h = h + 0.2 * np.cos(2 * np.pi * (q - r0) / 1.7) * np.exp(-np.maximum(q - r0, 0) / 2.4) * np.clip(q / r0, 0, 1)
            h = h + 0.75 * np.exp(-(np.maximum(q - 0.62 * r0, 0) / 0.8) ** 2)  # the water heaped up round it
        fade = np.clip((11.5 - r) / 1.3, 0, 1)
        return (Z - ((h + 0.25) * fade * fade * (3 - 2 * fade) - 0.25)) * 0.6
    return Func(fn, (-11.6, -11.6, -0.7), (11.6, 11.6, 2.6))


def _coral(base, d, ln, rng, r=0.52, depth=2):
    """Branching coral twig."""
    base, d = A(base, float), _n(d)
    tip = base + d * ln
    r1 = max(r * 0.85, config.fdm_pick(0.36, 0.55))
    ops = [("add", Cone(base, tip, r, r1), 0.12), ("add", Sphere(tip, r1 * 1.12), 0.08)]
    if depth:
        sd = _n(np.cross(d, rng.normal(size=3)))
        for g, u in ((-1, 0.5), (1, 0.72)):
            ops += _coral(base + d * ln * u, d * 0.75 + sd * g * 0.8, ln * 0.55, rng, r1, depth - 1)
    return ops


def _fish(c, rz, tilt, s):
    M = Local(c, rot_matrix(0, 0, rz) @ rot_matrix(0, tilt, 0), s)  # swims along local +x
    t = config.fdm_pick(0.34, 0.52) / s
    ops = [("add", M.ell((0, 0, 0), (1.55, 0.62, 0.8)), 0.0), ("add", M.cone((-1.2, 0, 0), (-1.9, 0, 0), 0.42, 0.36), 0.2)]
    for g in (-1, 1):
        ops.append(("add", M.ell((-2.4, 0, g * 0.52), (0.85, t, 0.42), rot_matrix(0, g * 42, 0)), 0.1))
        ops.append(("sub", M.sphere((0.95, g * 0.56, 0.18), 0.17), 0.03))
        ops.append(("sub", M.cone((0.5, g * 0.72, 0.45), (0.5, g * 0.72, -0.4), 0.1), 0.04))
    ops.append(("add", M.ell((-0.1, 0, 0.8), (0.75, t, 0.5), rot_matrix(0, -14, 0)), 0.12))
    return ops


def build(seed=1143):
    global HEAD_TOP
    _, H, R_top = base_dims(META["diam"])
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 28.5), config.vox(0.088))
    ft = pick(0.62, 1.0)  # fin thickness
    # ---- tail and torso
    tail, Q = _scaled_tube(TAIL, TAIL_R, pick(0.22, 0.26), pick(15, 11), pick(0.95, 1.35))
    f.add(tail)
    f.add(_torso(), k=0.12)
    for s in (-1, 1):
        f.add(Ellipsoid(_surf(s * 0.52, 13.15, -0.42), (0.92, 0.8, 0.9)), k=0.45)  # bust under the scales
        f.add(_limb([_surf(s * 0.18, 15.75, -0.1), _surf(s * 0.9, 15.6, 0.0), A([s * 2.2 - 0.1, 0.75, 15.35])], [0.3, 0.32, 0.36], 4), k=0.3)  # collarbone
    # fluke: two rayed lobes in the plane across the radius
    e, td = Q[-1], _n(Q[-1] - Q[-12])
    sd = _n(A([0.62, 0.78, 0.0]))
    nr = np.cross(td, sd)
    for g in (-1, 1):
        tips = [e + sd * g * x + td * z + nr * b for x, z, b in ((0.35, 2.3, 0), (1.7, 4.8, 0.2), (3.2, 4.5, 0.4), (3.9, 2.6, 0.6))]
        f.apply_ops(_fan([e + sd * g * 0.12, e + sd * g * 0.2, e + sd * g * 0.25, e + sd * g * 0.2 - td * 0.35], tips, ft, nr, 0.12))
    f.add(Sphere(e, 0.82), k=0.3)
    # hip fins, swept back
    for s in (-1, 1):
        b = [_surf(s * 1.6, 9.2, -0.2), _surf(s * 1.65, 8.3, -0.2), _surf(s * 1.7, 7.4, -0.2)]
        tp = [b[0] + A([s * 1.7, 1.6, 0.3]), b[1] + A([s * 2.3, 1.8, -1.2]), b[2] + A([s * 1.6, 1.3, -2.0])]
        f.apply_ops(_fan(b, tp, ft, (0, -1, 0), 0.14))
    # dorsal fin down the back of the tail
    bk = [A([0.6, 3.5, 8.3]), A([0.6, 3.7, 7.0]), A([0.45, 3.6, 5.6]), A([0.2, 3.4, 4.4])]
    f.apply_ops(_fan(bk, [p + A(o) for p, o in zip(bk, ((0, 1.1, 0.0), (0, 2.0, -0.7), (0, 1.8, -1.0), (0, 1.0, -0.9)))], ft, (1, 0, 0), 0.12))
    # ---- arms
    sh = {-1: A([-2.35, 0.95, 14.95]), 1: A([2.2, 0.95, 14.8])}
    el = {-1: A([-5.3, 0.6, 16.6]), 1: A([4.6, -0.3, 12.0])}
    wr = {-1: A([-5.6, -1.4, 20.0]), 1: A([5.6, -4.0, 11.9])}
    for s in (-1, 1):
        f.add(_limb([sh[s], (sh[s] + el[s]) / 2, el[s]], [1.05, 0.88, 0.72]), k=0.5)
        f.add(_limb([el[s], el[s] * 0.65 + wr[s] * 0.35, wr[s]], [0.72, 0.78, 0.5]), k=0.25)
        d = _n(wr[s] - el[s])
        o = A([0.75 * s, 0.6, 0.3]) if s < 0 else A([0.55, 0.15, -0.9])
        o = _n(o - d * (o @ d))
        at = lambda u, r: el[s] + (wr[s] - el[s]) * u + o * r  # noqa: E731
        f.apply_ops(_fan([at(0.05, 0.4), at(0.3, 0.4), at(0.62, 0.3)], [at(-0.35, 1.9), at(0.05, 2.2), at(0.5, 1.4)], ft, np.cross(d, o), 0.14))
        f.add(Torus(at(0.84, 0), d, 0.56, pick(0.3, 0.42)), k=0.08)  # bracelet
        mid = sh[s] + (el[s] - sh[s]) * 0.5
        f.add(Torus(mid, _n(el[s] - sh[s]), 0.86, pick(0.3, 0.42)), k=0.08)
    # ---- head
    head = Local((-0.25, -0.05, 19.0), rot_matrix(0, 0, 10) @ rot_matrix(4, -7, 0), 1.0)
    f.add(Cone(_surf(0, 15.6, -0.9), head.p((0, 0.45, -0.8)), 0.84, 0.8), k=0.3)
    for s in (-1, 1):  # neck cords
        f.add(Cone(_surf(s * 0.2, 15.7, -0.15), head.p((s * 1.0, 0.2, -1.2)), 0.27, 0.3), k=0.25)
    hf = Field(head.c - 3.2, head.c + 3.2, f.h)
    hf.apply_ops(_head_ops(head))
    f.apply(Func(lambda X, Y, Z: hf.sample(np.stack([q.ravel() for q in np.broadcast_arrays(X, Y, Z)], 1)).reshape(np.broadcast_shapes(X.shape, Y.shape, Z.shape)), head.c - 2.9, head.c + 2.9), k=0.15)
    f.add(_hair_cap(head), k=0.03)
    # hair: streaming back and toward her left, as if under water
    n = pick(13, 8)
    for i in range(4):
        b = -0.75 + 0.5 * i
        f.add(_limb([head.p((1.3 * math.sin(b), 0.6 + 1.3 * math.cos(b), 0.6)), head.p((1.5 * math.sin(b), 0.8 + 1.4 * math.cos(b), -1.2)),
                     A([1.5 * b, 3.3, 15.4]), A([1.4 * b + 0.5, 3.9, 13.4]), A([1.1 * b + 1.3, 4.4, 11.6])], [0.9, 0.95, 0.9, 0.8, 0.55]), k=0.4)
    for i in range(n):
        b = -1.25 + 2.5 * i / (n - 1)
        ph, dp = rng.uniform(0, 6.28), 0.45 * (i % 2)
        P = [head.p((1.65 * math.sin(b), 0.45 + 1.8 * math.cos(b), 1.0)), head.p((2.0 * math.sin(b), 0.6 + 1.95 * math.cos(b), -0.8))]
        for j, z in enumerate((16.2, 14.4, 12.6, 10.9, 9.7)):
            P.append(A([1.75 * b * (1 - 0.06 * j) + 0.12 * j * j + 0.22 * math.sin(1.5 * j + ph), 3.75 + 0.45 * j * (1 + 0.1 * j) + dp - 0.35 * b * b, z + 0.8 * (i % 3) * j / 4]))
        P.append(P[-1] + A([0.3 + 0.2 * b, 0.45, -1.1 - 0.35 * (i % 2)]))
        r = pick(rng.uniform(0.4, 0.5), 0.62)
        f.add(_limb(P, [r] * 6 + [pick(0.4, 0.58), pick(0.33, 0.52)], 5), k=0.08)
    for s in (-1, 1):  # a lock before each ear, lying on the collarbone
        f.add(_limb([head.p((s * 1.35, -0.35, 1.2)), head.p((s * 1.75, -0.35, -0.2)), head.p((s * 1.75, -0.2, -1.9)), _surf(s * 1.0, 15.3, 0.3), _surf(s * 0.85, 13.9, 0.5), _surf(s * 1.0, 12.6, 0.55)],
                    [pick(0.42, 0.58)] * 4 + [pick(0.4, 0.56), pick(0.33, 0.52)], 5), k=0.12)
        r0 = head.p((s * 1.6, 0.1, -0.3))  # fin ears
        f.apply_ops(_fan(r0, [head.p((s * 3.1, 1.3, 1.5)), head.p((s * 3.5, 1.3, 0.2)), head.p((s * 2.8, 0.9, -1.0))], ft, (0, -1, 0), 0.2))
    # crown of coral
    ring = lambda a, up=0.0: head.p((1.86 * math.sin(a), 0.42 - 1.98 * math.cos(a), 1.35 + 0.25 * math.cos(a) + up))  # noqa: E731
    f.add(_limb([ring(a) for a in np.linspace(0, 2 * math.pi, 33)], [pick(0.33, 0.48)] * 33, 2), k=0.06)
    up = head.R @ A([0, 0, 1.0])
    for a, ln in ((0.55, 1.7), (-0.55, 1.7), (1.35, 1.9), (-1.35, 1.9), (2.3, 1.6), (-2.3, 1.6)):
        out = head.R @ A([math.sin(a), -math.cos(a), 0])
        f.apply_ops(_coral(ring(a), up + out * 0.35, ln, rng, pick(0.42, 0.56), pick(1, 0)))
    f.add(Cone(ring(0), ring(0, 1.9), pick(0.5, 0.6), pick(0.36, 0.54)), k=0.12)
    f.add(Sphere(ring(0, 0.1) + head.R @ A([0, -0.2, 0]), 0.52), k=0.03)
    # ---- necklace of pearls with a shell, belt of pearls with a shell clasp
    m = pick(13, 9)
    for i in range(m):
        a = -1.25 + 2.5 * i / (m - 1)
        f.add(Sphere(_surf(a, 15.45 - 0.75 * math.cos(a * 1.2), 0.05), pick(0.31, 0.44)), k=0.04)
    m = pick(26, 17)
    for i in range(m):
        a = 2 * math.pi * i / m
        f.add(Sphere(_surf(a, 9.6 - 0.75 * math.cos(a), 0.22), pick(0.4, 0.5)), k=0.06)
    for z0, r in ((14.35, 0.85), (8.75, 1.15)):  # scallop shells
        c = _surf(0, z0, 0.2)
        for j in range(5):
            a = math.radians(-60 + 30 * j)
            f.add(Cone(c + A([0, 0, 0.35 * r]), c + A([r * math.sin(a), -0.12, 0.35 * r - r * 1.15 * math.cos(a)]), 0.26 * r + 0.04, pick(0.3, 0.42) * max(r, 1)), k=0.06)
    # ---- the ribbon of water: strands twisting round one another along the sweep
    path = [(7.3, -4.8, 0.2), (7.7, -4.7, 4.0), (7.9, -4.0, 8.0), (9.0, -0.8, 11.6), (7.2, 4.6, 14.2), (1.8, 7.4, 16.4), (-4.4, 6.6, 18.8),
            (-8.6, 2.6, 21.6), (-8.4, -2.2, 24.4), (-5.4, -4.6, 25.4), (-3.2, -5.2, 24.0)]
    C = A(spline([A(p, float) for p in path], 6))
    T = np.gradient(C, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    u_, fr = A([0, 1.0, 0]), []
    for t in T:
        u_ = _n(u_ - t * (u_ @ t))
        fr.append((u_, np.cross(t, u_)))
    w = np.linspace(0, 1, len(C))
    size = np.interp(w, [0, 0.1, 0.3, 0.75, 1], [1.6, 1.05, 0.9, 1.0, 0.62])
    f.add(_limb(list(C), list(size * 0.72), 2), k=0.5)
    ns = pick(5, 4)
    strands = []
    for j in range(ns):
        ph = 2 * math.pi * j / ns
        P = [C[i] + (fr[i][0] * math.cos(ph + 7.5 * w[i]) + fr[i][1] * math.sin(ph + 7.5 * w[i])) * size[i] * 0.72 for i in range(len(C))]
        strands.append(P)
        f.add(_limb(P, list(np.maximum(size * 0.46, pick(0.32, 0.5))), 2), k=0.12)
    for i in range(16, len(C) - 6, 5):  # spray leaping off the outer side
        o = _n(C[i] * (1, 1, 0) + A([0, 0, 4.0]))
        if np.hypot(*C[i][:2]) > 9.0:
            o = _n(A([-0.2 * C[i][0] / 9, -0.2 * C[i][1] / 9, 1.0]) + T[i] * 0.8)
        a = C[i] + o * size[i] * 0.8
        b = a + _n(o + T[i] * 0.9) * 1.3
        f.add(_limb([a - o * 0.4, a + o * 0.5, b], [0.6, pick(0.42, 0.55), pick(0.36, 0.52)], 3), k=0.25)
        f.add(Sphere(b, pick(0.46, 0.58)), k=0.08)
    for i0, sp, ln in ((-15, -1.0, 2.4), (-11, 1.0, 2.6), (-8, -0.8, 2.5), (-5, 0.9, 2.3), (-3, -0.2, 2.2), (-1, 0.5, 1.7)):  # foam claws on the crest
        p, t = C[i0], T[i0]
        o = _n(A([0, 0, 1.0]) - t * t[2]) * 0.55 + np.cross(t, (0, 0, 1.0)) * sp * 0.8
        q = p + _n(o + t * 0.6) * ln * 0.7
        f.add(_limb([p, q, q + _n(t + o * 0.1 - A([0, 0, 0.35])) * ln * 0.55, q + _n(t * 0.7 - A([0, 0, 1.1])) * ln * 0.75],
                    [0.75, 0.6, pick(0.45, 0.56), pick(0.34, 0.52)], 4), k=0.25)
    # ---- hands: the right raised under the crest, the left palm down over the rising ribbon
    f.apply_ops(_hand(wr[-1], (-0.1, -0.35, 1.0), (0.25, -1.0, 0.1), (28, 20, 26, 40), spread=0.22, thumb=1))
    f.apply_ops(_hand(wr[1], (0.45, -1.0, 0.12), (0.45, -0.1, -1.0), (30, 24, 28, 38), spread=0.2, thumb=-1))
    # ---- the sea
    g = Field((-R_top, -R_top, -0.7), (R_top, R_top, 8.0), f.h)
    g.add(_sea(seed))
    for (x, y, r0), m in zip(ENTRY, (9, 7, 7)):  # splash crowns
        for j in range(m):
            a = 2 * math.pi * (j + rng.uniform(-0.2, 0.2)) / m
            o = A([math.cos(a), math.sin(a), 0])
            p = A([x, y, W + 0.2]) + o * r0 * 0.82
            if np.hypot(*(p + o * 1.6)[:2]) > 10.6:
                continue
            z = rng.uniform(1.1, 1.9)
            g.add(_limb([p, p + o * 0.55 + (0, 0, z * 0.7), p + o * 1.3 + (0, 0, z)], [0.75, 0.5, pick(0.36, 0.54)], 4), k=0.35)
    rk, nz = A([-4.6, -6.6, 0.7]), Noise3(1.2, seed)
    for c, ee, rz in (((0, 0, 0.4), (2.3, 1.7, 1.7), 25), ((1.7, -0.7, -0.1), (1.4, 1.2, 1.1), 0), ((-1.9, 1.1, 0), (1.3, 1.2, 1.2), 50)):
        g.add(Displace(Ellipsoid(rk + c, ee, rot_matrix(10, -8, rz)), lambda X, Y, Z: 0.22 * nz(X, Y, Z), 0.24), k=0.2)
    for x, y, d, ln in ((-0.9, 0.5, (-0.35, 0.1, 1.0), 2.3), (0.3, 0.8, (0.3, 0.2, 1.0), 1.9), (-2.2, 1.2, (-0.5, 0.1, 1.0), 1.5)):
        g.apply_ops(_coral(rk + (x, y, 1.5), d, ln, rng, pick(0.5, 0.62), pick(2, 1)))
    sc = rk + A([0.75, -1.1, 1.5])  # starfish on the rock
    tn = _n(A([0.3, -0.75, 1.0]))
    t1 = _n(np.cross(tn, (0, 1.0, 0)))
    t2 = np.cross(tn, t1)
    for j in range(5):
        a = 2 * math.pi * j / 5 + 0.3
        g.add(Cone(sc, sc + (t1 * math.cos(a) + t2 * math.sin(a)) * 1.35 - tn * 0.25, 0.46, pick(0.31, 0.5)), k=0.12)
    sh_c = A([2.4, -9.0, W + 0.25])  # scallop washed up on the swell
    for j in range(7):
        a = math.radians(-66 + 22 * j)
        g.add(Cone(sh_c + (0, 0.8, 0.05), sh_c + (1.35 * math.sin(a), 0.8 - 1.7 * math.cos(a), 0.3), 0.3, pick(0.33, 0.46)), k=0.08)
    fc = A([5.3, 6.6, 4.9])  # leaping fish on a spout
    g.add(_limb([(4.0, 8.4, 0.4), (4.0, 8.4, 1.7), (4.4, 7.8, 3.7)], [1.15, 0.65, 0.5]), k=0.4)
    g.apply_ops(_fish(fc, -52, -35, 1.2))
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = smin(f.d[sl], g.d, 0.15)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(head.p((0, 0.3, 2.35))[2])
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
        m = max(parts, key=lambda q: q.volume())
    return m.simplify(config.vox(0.004))


def measure_height(m):
    """Top of the skull above the base top (crown and water excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk_wavebender.py",
#  "items": [
#   {"id": "detail:merfolk_wavebender", "name": "Merfolk Wavebender", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/merfolk_wavebender.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["coast", "water"],
#     "features": ["fin ears", "fish tail", "fluke", "forearm fins", "long hair", "scales", "water magic"],
#     "gear": ["coral crown", "pearl belt", "scale bodice", "shell necklace"],
#     "pose": ["risen from the swell, sweeping a ribbon of water round her and over her raised hand"],
#     "race": ["merfolk"],
#     "role": ["caster"],
#     "weapons": ["water ribbon"]}}
#  ]}
# ///
