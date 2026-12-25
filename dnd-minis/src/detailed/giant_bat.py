"""Giant Bat (#70), Medium, 25 mm base: a big carnivorous bat (spectral-bat / flying-fox build) swoops
onto a stalagmite, wings raised in a V, mouth open in a screech.

Realism pass: the wing is a hand. A short, thick humerus runs back and out from the shoulder to the
elbow, the long forearm runs forward and up to the wrist; the clawed thumb sits on the leading edge
at the wrist and digits 2-5 radiate from it, each a long metacarpal and two phalanges with knuckle
swellings, bowed a little toward the underside, digit 2 short along the leading edge, digit 3 to the
wing tip, 4 and 5 spread back. The membrane (propatagium in front of the arm, chiropatagium between
the digits, plagiopatagium from the forearm and fifth digit to the ankle, uropatagium between the
legs with the calcar and a short tail) is a smooth, finely sampled sheet, cupped between the bones,
with a scalloped trailing edge between the finger tips and a slightly thickened rim; fine elastin
stretch lines run across it between the digits and branching veins run out from the body. The membrane
is at least 0.85 mm thick (1.1 mm with --fdm). Compact, deep-chested body with short directional lock
fur, a denser mantle and ruff over the shoulders and nape; a long, pointed muzzle with a lancet nose
leaf over a horseshoe, nostrils, lips, an open mouth with long upper and lower canines, incisors and
cheek teeth; small beady eyes; large rounded ears ribbed across the inside, with a pointed tragus.
Hind legs turned out at the knee, the five-toed hind feet hooking their claws over the stalagmite tip.
The stalagmite rises from a cave-floor base with flowstone tiers, drip flutes and small satellite
stalagmites at its foot.

Conventions: millimetres, Z up, the bat faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import FlatCone, _basis, _n, _tip, fur_pass
from detailed.membrane import Slab, polyline
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube

META = {"name": "Giant Bat", "diam": 25.0, "size": "M", "height": 31.0, "color": (104, 90, 84)}
TAGS = {"category": "monster", "race": "giant bat", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["stalagmite"], "armor": "none", "features": ["open mouth", "fangs", "tail", "wings", "claws", "fur"],
        "pose": "swooping"}
HEAD_TOP = None


def lerp(a, b, t):
    a = np.asarray(a, float)
    return a + (np.asarray(b, float) - a) * t


def chain_ops(pts, radii, k=0.05):
    """Tapered tube through pts: one primitive (undead.Tube, exact round cones), so the bone or line is
    smooth through its joints. Blending each short cone on its own left a bead at every joint, and the
    finger bones, rims and stretch lines read as strings of pearls."""
    return [("add", Tube([np.asarray(p, float) for p in pts], list(radii), exact=True), k)]


# ------------------------------------------------------------------ membrane (local copy of membrane.py,
# finer and with surface lines)
class Panel:
    """Membrane between edge curves A(u) and B(u) that start together. Surface point S(s, v): s in
    [0, 1] runs to the free edge, which is scalloped inward by `scallop` (fraction of u) at mid v; v
    runs from A to B. The sheet billows by `sag` along its normal toward `hint`."""

    def __init__(self, A, B, t, scallop=0.0, sag=0.0, hint=(0, 0, 1), closed=False):
        self.A, self.B, self.t = A, B, float(t)
        self.scallop, self.sag, self.closed = scallop, sag, closed
        n = np.cross(A(0.6) - A(0.0), B(0.6) - A(0.0))
        n = _n(n) if np.linalg.norm(n) > 1e-9 else np.array([0, 0, 1.0])
        self.n = -n if n @ np.asarray(hint, float) < 0 else n

    def S(self, s, v):
        u = s * (1.0 - self.scallop * math.sin(math.pi * v))
        prof = math.sin(math.pi * u) if self.closed else math.sin(0.5 * math.pi * min(1.0, u * 1.25))
        return (1 - v) * self.A(u) + v * self.B(u) + self.n * self.sag * math.sin(math.pi * v) * prof

    def slab_ops(self, nu, nv, k=0.05):
        Q = np.array([[self.S(i / nu, j / nv) for j in range(nv + 1)] for i in range(nu + 1)])
        ops = []
        for i in range(nu):
            for j in range(nv):
                for tri in ((Q[i, j], Q[i + 1, j], Q[i + 1, j + 1]), (Q[i, j], Q[i + 1, j + 1], Q[i, j + 1])):
                    if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                        ops.append(("add", Slab(*tri, self.t), k))
        return ops

    def line_ops(self, sv, r0, r1=None, n=10, k=0.03):
        """Raised line on the sheet through parameter points sv [(s, v), ...] (centred in the sheet,
        so it stands proud on both faces): veins, elastin stretch lines, the trailing-edge rim."""
        sv = np.asarray(sv, float)
        L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(sv, axis=0), axis=1))]
        L /= L[-1]
        ts = np.linspace(0, 1, n)
        pts = [self.S(np.interp(t, L, sv[:, 0]), np.interp(t, L, sv[:, 1])) for t in ts]
        r1 = r0 if r1 is None else r1
        rs = [r0 + (r1 - r0) * t for t in ts]
        return chain_ops(pts, rs, k)


# ------------------------------------------------------------------ head
def head_ops(c, R, jaw_open=32.0):
    """Bat head. c: cranium centre; R: local-to-world rotation (local -Y forward).
    Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)
    hinge = np.array([0, -0.2, -0.85])
    Rj = rot_matrix(jaw_open, 0, 0)
    J = lambda q: P(hinge + Rj @ (np.asarray(q, float) - hinge))
    EJ = lambda q, rad: Ellipsoid(J(q), rad, R @ Rj)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", E((0, 0.35, 0.25), (1.6, 1.65, 1.45)), 0.0))  # domed braincase
    body.append(("add", E((0, -0.9, -0.1), (1.2, 1.1, 1.0)), 0.6))  # forehead falling to the muzzle
    body.append(("add", E((0, -1.85, -0.35), (0.85, 1.25, 0.72), rot_matrix(-6, 0, 0)), 0.45))  # long muzzle
    body.append(("add", E((0, -2.85, -0.38), (0.55, 0.55, 0.5)), 0.3))  # snout tip
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.05, -0.35, -0.5), (0.72, 0.95, 0.75)), 0.45))  # masseter / cheek
        body.append(("add", E((sx * 0.55, -2.25, -0.72), (0.34, 1.0, 0.3), rot_matrix(-8, 0, sx * 6)), 0.2))  # upper lip
    body.append(("sub", E((0, -2.1, -1.0), (0.62, 1.55, 0.28), rot_matrix(jaw_open * 0.45, 0, 0)), 0.1))  # gape
    body.append(("add", EJ((0, -1.4, -1.38), (0.72, 1.45, 0.36)), 0.3))  # lower jaw
    body.append(("add", EJ((0, -2.55, -1.32), (0.45, 0.45, 0.3)), 0.2))  # chin
    body.append(("add", EJ((0, -1.6, -1.12), (0.4, 1.0, 0.18)), 0.08))  # tongue
    # ---- crisp details (after the fur pass)
    det.append(("add", E((0, -3.28, -0.3), (0.5, 0.2, 0.32)), 0.1))  # nose pad
    det.append(("add", E((0, -3.22, -0.55), (0.55, 0.22, 0.12)), 0.08))  # horseshoe below the nostrils
    for sx in (-1, 1):
        det.append(("add", E((sx * 0.46, -3.15, -0.3), (0.12, 0.2, 0.3)), 0.06))  # horseshoe sides
        det.append(("sub", Ellipsoid(P((sx * 0.2, -3.5, -0.32)), (0.11, 0.2, 0.13), R @ rot_matrix(0, 0, -sx * 25)), 0.03))  # nostrils
    lt = config.fdm_pick(0.65, 1.1)
    side = R @ np.array([1.0, 0, 0])
    det.append(("add", FlatCone(P((0, -3.32, -0.1)), P((0, -3.24, 0.7)), 0.4, _tip(0.08), lt, side=side, rr=0.25 * lt), 0.1))  # lancet
    det.append(("add", Cone(P((0, -3.38, -0.05)), P((0, -3.32, 0.45)), rf(0.14), rf(0.1)), 0.05))  # its midrib
    for sx in (-1, 1):
        # long upper canines, lower canines, small incisors between, cheek teeth behind
        det.append(("add", Cone(P((sx * 0.46, -2.75, -0.8)), P((sx * 0.42, -2.85, -1.75)), rf(0.25), _tip(0.1)), 0.04))
        det.append(("add", Cone(J((sx * 0.38, -2.45, -1.15)), J((sx * 0.36, -2.55, -0.4)), rf(0.22), _tip(0.1)), 0.04))
        det.append(("add", Cone(P((sx * 0.16, -2.92, -0.82)), P((sx * 0.16, -2.95, -1.12)), rf(0.15), rf(0.12)), 0.03))
        for kk in range(3):
            y = -2.25 + 0.45 * kk
            det.append(("add", Cone(P((sx * 0.6, y, -0.82)), P((sx * 0.6, y, -1.12)), rf(0.19), rf(0.14)), 0.03))
            det.append(("add", Cone(J((sx * 0.52, y + 0.15, -1.2)), J((sx * 0.52, y + 0.15, -0.92)), rf(0.18), rf(0.14)), 0.03))
        # ears: large, rounded, cupped forward and out, with transverse ribs inside, a thick rim and a
        # pointed tragus in front of the opening
        b0 = P((sx * 1.05, 0.45, 1.0))
        mid = P((sx * 1.85, 0.35, 2.85))
        tip = P((sx * 2.35, 0.95, 4.35))
        opening = R @ _n((sx * 0.45, -1.0, 0.05))
        sd = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.85, 1.2)
        det.append(("add", FlatCone(b0, mid, 1.45, 1.2, t, side=sd, rr=0.35 * t), 0.35))
        det.append(("add", FlatCone(mid, tip, 1.2, rf(0.42), t, side=sd, rr=0.35 * t), 0.35))
        cut = opening * (t * 0.5 + 0.18)
        det.append(("sub", FlatCone(b0 + (mid - b0) * 0.1 + cut, mid + cut, 1.0, 0.86, 0.7, side=sd), 0.25))
        det.append(("sub", FlatCone(mid + cut, mid + (tip - mid) * 0.78 + cut, 0.86, 0.3, 0.7, side=sd), 0.25))
        ax = _n(tip - b0)
        wv = _n(sd - ax * (sd @ ax))
        L = float(np.linalg.norm(tip - b0))
        for kk in range(config.fdm_pick(5, 3)):  # transverse ribs, arched toward the tip
            f = 0.24 + kk * config.fdm_pick(0.12, 0.2)
            q = b0 + ax * L * f + opening * 0.3
            hw = (1.0 - 0.8 * f) * 0.85
            det += bezier_tube_ops(q - wv * hw * 0.8 - ax * 0.08, q + ax * 0.32, q + wv * hw * 0.8 - ax * 0.08, rf(0.14), rf(0.14), n=6, k=0.05)
        trag0 = b0 + opening * 0.45 - ax * 0.15 + wv * 0.6
        det.append(("add", FlatCone(trag0, trag0 + ax * 0.8 + wv * 0.1 + opening * 0.2, 0.36, _tip(0.06), config.fdm_pick(0.6, 1.0), side=sd), 0.12))  # tragus
    eyes = [(P((sx * 0.62, -1.05, 0.3)), R @ _n((sx * 0.75, -0.7, 0.25))) for sx in (-1, 1)]
    info = {"eyes": eyes, "skull": P((0, 0.4, 0.3)), "crown": P((0, 0.6, 1.3)), "muzzle0": P((0, -1.2, -0.3)),
            "muzzle1": P((0, -3.0, -0.4)), "jaw0": J((0, -1.0, -1.4)), "jaw1": J((0, -2.6, -1.35))}
    return body, det, info


def eye_details(f, info):
    for o, d in info["eyes"]:
        p = f.surface_point(o, d)
        if p is None:
            continue
        n = _n(d)
        Re = _basis(n, (0, 0, 1))
        f.sub(Ellipsoid(p + n * 0.05, np.array([0.36, 0.3, 0.3]), Re), k=0.08)  # socket
        f.add(Sphere(p - n * 0.16, 0.26), k=0.03)  # small beady eye, set in the fur


# ------------------------------------------------------------------ wings
def wing(sx, H):
    """One wing (sx = +1 left, -1 right). Returns (bone ops, membrane ops, leg joints)."""
    rf = config.r_feature
    z = lambda x, y, zz: np.array([sx * x, y, H + zz])
    sh, el, wr = z(1.55, -0.3, 25.3), z(4.3, 1.7, 26.6), z(7.5, -0.9, 30.6)
    hip, knee, ank = z(1.1, 1.9, 20.5), z(2.3, 3.4, 19.7), z(0.85, 2.4, 17.95)
    # digits 2-5: wrist, metacarpal-phalangeal knuckle, interphalangeal knuckle, tip; bowed a little
    # toward the underside (-Y) so the sheet between them cups
    D = [[wr, z(8.7, -1.95, 33.1), z(9.35, -2.05, 34.3), z(9.7, -1.95, 34.95)],  # short, along the leading edge
         [wr, z(9.55, -1.75, 33.9), z(10.75, -1.8, 36.1), z(11.4, -1.1, 37.7)],
         [wr, z(10.1, -0.3, 32.3), z(11.2, 0.5, 31.9), z(11.55, 1.6, 30.9)],
         [wr, z(9.35, 1.35, 29.2), z(10.15, 2.8, 27.6), z(10.4, 4.1, 26.2)]]
    t_mem = config.fdm_pick(0.85, 1.1)
    hint = (0, 1.0, -0.2)
    bones, mem = [], []
    # humerus (thick, with the deltoid crest), elbow, long forearm swelling near the elbow, wrist
    bones += chain_ops([sh, lerp(sh, el, 0.45) + np.array([0, 0, 0.15]), el], [0.82, 0.62, 0.5], 0.3)
    bones.append(("add", Ellipsoid(el, (0.55, 0.5, 0.5)), 0.2))
    bones += chain_ops([el, lerp(el, wr, 0.3), wr], [config.r_haft(0.55), config.r_haft(0.45), config.r_haft(0.42)], 0.15)
    bones.append(("add", Ellipsoid(lerp(el, wr, 0.22), (0.6, 0.6, 0.6)), 0.35))  # forearm muscles
    bones.append(("add", Ellipsoid(wr, (0.5, 0.5, 0.62), _basis(wr - el, (0, 1.0, 0))), 0.15))  # wrist, drawn out along the forearm
    # thumb: short metacarpal and phalanx forward of the wrist, ending in a hooked claw
    th0 = wr + np.array([sx * 0.15, -0.55, 0.35])
    th1 = wr + np.array([sx * 0.3, -1.25, 0.8])
    bones += chain_ops([wr, th0, th1], [0.42, rf(0.36), rf(0.32)], 0.08)
    bones.append(("add", Sphere(th0, rf(0.4)), 0.06))
    bones += bezier_tube_ops(th1, th1 + np.array([sx * 0.05, -0.55, 0.15]), th1 + np.array([0, -0.65, -0.45]),
                             rf(0.3), _tip(0.12), n=6, k=0.04)
    # fingers: tapered bones with knuckle swellings
    # (the bones stand proud of the membrane on both faces: radius over half its thickness)
    rb = t_mem / 2
    for i, dg in enumerate(D):
        r0 = rb + (0.22 if i else 0.18)
        rs = [r0, rb + 0.13, rb + 0.1, rb + 0.04]
        bones += chain_ops(dg, rs, 0.06)
        for j, (dr, k) in ((1, (0.13, 0.12)), (2, (0.09, 0.1))):  # knuckles: low swellings drawn out along the bone
            ax = _n(dg[j + 1] - dg[j - 1])
            bones.append(("add", Ellipsoid(dg[j], (rs[j] + dr, rs[j] + dr, rs[j] + 0.32), _basis(ax, (0, 1.0, 0))), k))
    # membranes
    dpl = [polyline(dg) for dg in D]
    panels = []
    front = lerp(sh, wr, 0.5) + np.array([0, -0.35, 0.65])
    pro = Panel(polyline([sh, front, wr]), polyline([sh, el, wr]), t_mem, sag=0.2, hint=hint, closed=True)
    mem += pro.slab_ops(8, 3)
    mem += pro.line_ops([(0.08, 0.0), (0.5, 0.0), (0.92, 0.0)], t_mem / 2 + 0.12, n=8)  # leading-edge rim
    dmin = Panel(dpl[0], polyline(D[1][:3]), t_mem, scallop=0.05, sag=0.1, hint=hint)
    mem += dmin.slab_ops(8, 2)
    for i in (1, 2):
        panels.append(Panel(dpl[i], dpl[i + 1], t_mem, scallop=0.32, sag=0.55, hint=hint))
    for p in panels:
        mem += p.slab_ops(16, 8)
    plag = Panel(polyline([sh, el, wr] + D[3][1:]), polyline([sh, z(1.65, 0.6, 23.0), hip, knee, ank]), t_mem,
                 scallop=0.26, sag=1.0, hint=hint)
    mem += plag.slab_ops(20, 9)
    panels.append(plag)
    # trailing-edge rim, elastin stretch lines across the sheet, veins
    rim = t_mem / 2 + 0.1
    line = t_mem / 2 + 0.08
    for p in panels:
        mem += p.line_ops([(1.0, v) for v in np.linspace(0.04, 0.96, 9)], rim, n=14)
    for p in panels[:2]:
        for s in (0.42, 0.56, 0.7, 0.84):
            mem += p.line_ops([(s, 0.08), (s + 0.03, 0.5), (s, 0.92)], line, n=9)
        mem += p.line_ops([(0.12, 0.5), (0.45, 0.42), (0.75, 0.55)], line + 0.03, line, n=8)  # vein
    for s in (0.5, 0.62, 0.74, 0.86):  # plagiopatagium: stretch lines along the span
        mem += plag.line_ops([(s, 0.1), (s + 0.02, 0.5), (s, 0.9)], line, n=12)
    for v0, v1 in ((0.75, 0.35), (0.85, 0.6)):  # veins running out from the flank, branching
        mem += plag.line_ops([(0.3, 0.95), (0.42, (v0 + 0.95) / 2), (0.55, v0)], line + 0.04, line, n=9)
        mem += plag.line_ops([(0.55, v0), (0.7, v1), (0.82, v1 - 0.12)], line, line, n=8)
        mem += plag.line_ops([(0.55, v0), (0.72, v0 + 0.08)], line, line, n=5)
    return bones, mem, (hip, knee, ank)


def foot_ops(sx, ank, top):
    """Hind foot gripping the stalagmite tip: short sole, five equal toes curled over the rim, each
    with a knuckle and a strongly hooked, laterally flattened claw."""
    rf = config.r_feature
    ops = [("add", Ellipsoid(ank + np.array([sx * 0.25, 0, -0.3]), (0.55, 0.7, 0.42)), 0.2)]
    for yk in (-0.6, -0.3, 0.0, 0.3, 0.6):
        b = ank + np.array([sx * 0.3, yk * 0.75, -0.4])
        e = np.array([sx * 1.3, top[1] + yk * 1.2, top[2] - 0.7])
        kn = (b + e) / 2 + np.array([sx * 0.1, 0, 0.35])
        ops += chain_ops([b, kn, e], [rf(0.3), rf(0.29), rf(0.27)], 0.06)
        ops.append(("add", Sphere(kn, rf(0.32)), 0.04))
        c1 = e + np.array([sx * 0.28, yk * 0.1, -0.4])
        c2 = e + np.array([sx * -0.1, yk * 0.1, -0.95])
        ops += bezier_tube_ops(e, c1, c2, rf(0.27), _tip(0.11), n=7, k=0.04)
    return ops


def stalagmite_ops(H, seed):
    """Stalagmite rising from the base to the bat's feet: a leaning, slightly sinuous dripstone with
    flowstone growth tiers, vertical drip flutes and a draped skirt, satellite stalagmites at its foot."""
    n1, n2, n3 = Noise3(1.4, seed), Noise3(0.5, seed + 1), Noise3(3.0, seed + 2)
    axis = [((0.0, 0.5, H - 0.6), 3.7), ((0.3, 0.9, H + 3.5), 2.55), ((-0.1, 1.5, H + 8.0), 2.0),
            ((0.15, 2.05, H + 12.5), 1.6), ((0.0, 2.3, H + 16.0), 1.35)]
    za = np.array([a[2] for a, _ in axis])
    xa = np.array([a[0] for a, _ in axis])
    ya = np.array([a[1] for a, _ in axis])

    def disp(X, Y, Z):
        cx, cy = np.interp(Z, za, xa), np.interp(Z, za, ya)
        th = np.arctan2(Y - cy, X - cx)
        w = n3(X, Y, Z * 0.4)
        # irregular flowstone growth tiers: soft lips that come and go round the column
        lip = np.clip(n2(X * 0.6, Y * 0.6, Z * 0.3) + 0.3, 0.0, 1.0)
        tiers = -0.2 * lip * np.sin(Z * 1.25 + 2.4 * w) ** 4
        flutes = 0.1 * np.abs(np.sin(3.5 * th + 1.6 * n1(X * 0.5, Y * 0.5, Z * 0.12)))  # drip flutes
        return tiers + flutes - 0.22 * n3(X * 0.5, Y * 0.5, Z * 0.35) + 0.08 * n1(X, Y, Z)

    ops = []
    for (a, ra), (b, rb) in zip(axis[:-1], axis[1:]):
        ops.append(("add", Displace(Cone(a, b, ra, rb), disp, 0.45), 0.7))
    ops.append(("add", Displace(Sphere(axis[-1][0], 1.38), disp, 0.45), 0.4))  # rounded tip
    for th, rr in ((0.3, 1.3), (1.9, 1.1), (3.4, 1.4), (4.8, 1.0)):  # flowstone skirt lobes
        c = (math.cos(th) * 3.0, 0.5 + math.sin(th) * 3.0, H + 0.1)
        ops.append(("add", Displace(Ellipsoid(c, (rr, rr, 0.75), rot_matrix(0, 0, math.degrees(th))), disp, 0.45), 0.9))
    for (x, y, h, r) in ((4.0, -2.6, 3.4, 1.15), (-3.8, 2.9, 5.0, 1.3), (1.6, 5.3, 2.4, 0.95), (-5.0, -1.4, 1.8, 0.85)):
        a, m, b = (x, y, H - 0.3), (x * 1.01, y * 1.01, H + h * 0.4), (x * 1.03, y * 1.03, H + h)
        ops.append(("add", Displace(Cone(a, m, r, r * 0.62), disp, 0.45), 0.5))
        ops.append(("add", Displace(Cone(m, b, r * 0.62, max(0.32, r * 0.3)), disp, 0.45), 0.35))
    return ops


# ------------------------------------------------------------------ model
def build(seed=7):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.09)
    ops, det = [], []
    # ---- torso: compact, deep flight chest with big pectorals, short abdomen tucked toward the hips
    ops += [("add", Ellipsoid((0, -0.15, H + 23.9), (2.05, 1.8, 2.3), rot_matrix(22, 0, 0)), 0.0),  # chest
            ("add", Ellipsoid((0, -0.7, H + 24.2), (2.15, 1.35, 1.7)), 0.7),  # pectorals
            ("add", Ellipsoid((0, 1.2, H + 21.5), (1.45, 1.35, 1.9), rot_matrix(28, 0, 0)), 0.8),  # abdomen
            ("add", Ellipsoid((0, -1.05, H + 26.2), (1.45, 1.35, 1.3)), 0.7)]  # neck
    for sx in (-1, 1):
        ops.append(("add", Sphere((sx * 1.5, -0.3, H + 25.3), 0.95), 0.6))  # shoulder joints
    head_c = np.array([0.0, -2.0, H + 28.4])
    head_R = rot_matrix(-12, 0, 0)
    hb, hd, info = head_ops(head_c, head_R)
    ops += hb
    det += hd
    legs = []
    for sx in (-1, 1):
        bones, mem, (hip, knee, ank) = wing(sx, H)
        legs.append((hip, knee, ank))
        ops.append(("add", Cone(hip, knee, 0.6, 0.45), 0.3))  # thigh, in the plagiopatagium
        det += [("add", Cone(knee, ank, config.r_haft(0.45), config.r_haft(0.45)), 0.15),
                ("add", Ellipsoid(knee, (0.5, 0.5, 0.5)), 0.15)]
        det += bones + mem
        det += foot_ops(sx, ank, np.array([0.0, 2.3, H + 17.35]))
    # uropatagium between the legs, the calcar spurs along its edge and a short tail down its middle
    (hl, kl, al), (hr, kr, ar) = legs
    t_mem = config.fdm_pick(0.85, 1.1)
    uro = Panel(polyline([hl, kl, al]), polyline([hr, kr, ar]), t_mem, scallop=0.22, sag=0.4, hint=(0, 1, 0))
    det += uro.slab_ops(10, 10)
    det += uro.line_ops([(1.0, v) for v in np.linspace(0.04, 0.96, 9)], t_mem / 2 + 0.1, n=12)
    for s in (0.45, 0.65):
        det += uro.line_ops([(s, 0.1), (s - 0.08, 0.5), (s, 0.9)], t_mem / 2 + 0.08, n=9)
    for a in (al, ar):
        det += uro.line_ops([(1.0, 0.0 if a is al else 1.0), (0.97, 0.18 if a is al else 0.82)],
                            config.r_feature(0.3), config.r_feature(0.22), n=4)  # calcar
    det += bezier_tube_ops((0, 2.6, H + 20.2), (0, 3.4, H + 19.4), (0, 3.25, H + 18.4), 0.48, config.r_haft(0.45), n=6, k=0.15)
    spire = stalagmite_ops(H, seed)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det + spire if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    f = Field(lo, hi, h)
    f.apply_ops(ops)  # windows sized to the largest later blend radius (#99)
    # ---- directional lock fur on the body and head (membranes, ears and feet are added afterward, bare)
    hR = head_R
    neck = [((0, -1.3, H + 26.6), (0, 0.2, H + 25.2), 2.2)] + [((sx * 1.5, -0.3, H + 25.3), (sx * 0.4, 0.6, H + 25.6), 1.5) for sx in (-1, 1)]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.2)], hR @ np.array([0, 1.0, 0.25]), 0.22, 0.38, 0.04, seed),  # face: very short
        LockFur([(info["muzzle0"], info["skull"], 1.9)], hR @ np.array([0, 1.0, 0.4]), 0.3, 0.6, 0.08, seed + 1),  # crown: back
        LockFur(neck, (0, 0.55, -0.83), 0.42, 0.95, 0.15, seed + 2),  # mantle and ruff: longer, back and down
        LockFur([((0, -1.5, H + 25.0), (0, -0.9, H + 21.8), 1.9)], (0, 0.2, -1.0), 0.28, 0.55, 0.07, seed + 3),  # chest: down
    ]
    body_fur = LockFur([], (0, 0.45, -0.9), 0.26, 0.48, 0.07, seed + 4)
    quiet = [(info["muzzle0"] + hR @ np.array([0, -0.9, 0]), info["muzzle1"], 0.7), (info["jaw0"], info["jaw1"], 0.55)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in spire:
        f.apply(p, op, k)
    for op, p, k in det:
        f.apply(p, op, k)
    eye_details(f, info)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(head_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_bat.py",
#  "items": [
#   {"id": "detail:giant_bat", "name": "Giant Bat", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/giant_bat.jpg", "hp": 22, "armor_class": 13, "challenge": 0.25, "stat_block": "Giant Bat (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "underdark"],
#     "features": ["claws", "fangs", "fur", "open mouth", "tail", "wings"],
#     "gear": ["stalagmite"],
#     "pose": ["swooping"],
#     "race": ["giant bat"],
#     "role": ["animal"]}}
#  ]}
# ///
