"""Abura-sumashi, Small, 25 mm base: the oil-presser of Japanese folklore (Kumamoto), a squat little yokai
with a head like a potato or a lumpy stone, wrapped in a straw raincoat, said to be the ghost of a thief who
stole lamp oil from shrines. It appears on the Kusazumi mountain pass when someone mentions it. It stands on
the stony pass in its long straw mino, a lumpy head with a sly grin poking out of the top, a stolen jar of
lamp oil clutched in its stubby hands, a weathered stone pass marker beside it.

Built directly as one signed-distance field in the 25 mm frame: a straw raincoat of four overlapping, tilted
tiers of ragged straw clumps (uneven lengths, bulging bundles, wavy strand grooves) with long uneven strands
trailing below the hem, a shaggy straw collar and a straw-rope tie knotted at the neck; a potato head of a few
big lumps with two sprouting "eyes", heavy brows, beady eyes, puffed cheeks, a broad nose and a wide sly grin
with teeth; stubby hands whose fingers and thumbs wrap round a glazed oil jar (spout, cord, a drop at the
spout and a run of oil down its side); a weathered stone pass marker with chipped flat faces, lichen patches
and a carved inscription panel, on footing stones; pebbles and a spilled slick of oil on the path.

Base (rocky): a mountain pass.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Abura-sumashi", "diam": 25.0, "size": "S", "height": 13.0, "color": (160, 140, 96)}
TAGS = {"category": "monster", "race": "abura-sumashi", "creature_type": "fey", "role": "thief",
        "weapons": [], "gear": ["straw raincoat", "oil jar", "straw-rope tie"], "armor": "none",
        "features": ["potato head", "straw cape", "sly grin", "teeth", "sprouting eyes", "stone pass marker", "inscription", "lichen", "pebbles", "spilled oil"],
        "pose": "standing on a mountain pass clutching a jar of lamp oil"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class _Tier(Func):
    """One tier of the straw raincoat: a flaring solid bell from z_top to z_bot hung with straw clumps of
    uneven length (ragged, rounded hem), bulging bundles, wavy strand grooves and a slight tilt so the tiers
    are not even rings."""

    def __init__(self, c, z_top, z_bot, r_top, r_bot, n_clump, ragged, tilt, seed, nz):
        c = np.asarray(c, float)
        rng = np.random.default_rng(seed)
        L = rng.uniform(0.0, 1.0, n_clump) ** 0.7 * ragged  # clump lengths below the hem
        B = rng.uniform(0.0, 0.16, n_clump)  # bundles bulging out
        ph = rng.uniform(0, 2 * math.pi)
        kk = config.fdm_pick(0.3, 0.5)

        def fn(X, Y, Z):
            x, y = X - c[0], Y - c[1]
            r = np.sqrt(x * x + y * y)
            th = np.arctan2(y, x)
            tz = tilt * np.cos(th - ph)
            t = np.clip((z_top + tz - Z) / (z_top - z_bot), 0.0, 1.6)
            q = (th + math.pi) / (2 * math.pi) * n_clump
            i = np.floor(q).astype(int) % n_clump
            fr = q - np.floor(q)
            rad = r_top + (r_bot - r_top) * t ** 0.85 + B[i] * np.sin(math.pi * fr) * np.clip(t, 0, 1)
            rad = rad - 0.09 * np.abs(np.sin(th * 40 + 2.5 * nz(X, Y, Z * 0.4)))  # strand grooves
            a = (r - rad) * 0.8
            rim = np.clip((r - (r_bot - 1.0)) / 0.6, 0.0, 1.0)  # clumps hang only at the rim, a flat underside inside
            hem = z_bot + tz - (L[i] + 0.22 * np.sin(math.pi * fr) ** 0.5) * rim  # each clump hangs to a rounded tip
            b = hem - Z
            w = np.clip(0.5 + 0.5 * (a - b) / kk, 0, 1)
            return np.maximum(a * w + b * (1 - w) + kk * w * (1 - w), Z - z_top - tz)
        m = r_bot + 1.2
        super().__init__(fn, np.array([c[0] - m, c[1] - m, z_bot - ragged - tilt - 0.6]),
                         np.array([c[0] + m, c[1] + m, z_top + tilt + 0.2]))


def build(seed=3131):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.6, seed)
    nzb = Noise3(1.7, seed + 7)  # broad, low-frequency lumps
    rng = np.random.default_rng(seed)
    G = H + 0.3
    # ---- stubby toes under the hem
    for sx in (-1, 1):
        for j in range(3):
            f.add(Ellipsoid(np.array([sx * 1.3 + (j - 1) * 0.45, -2.6, G + 0.35]), (0.3, 0.5, 0.32)), k=0.1)
        f.add(Ellipsoid(np.array([sx * 1.3, -1.8, G + 0.45]), (0.9, 1.0, 0.5)), k=0.2)  # foot
        f.add(Cone(np.array([sx * 1.2, -1.4, G + 0.6]), np.array([sx * 1.0, -0.6, G + 2.8]), 0.75, 0.85), k=0.3)  # stubby leg
    # ---- straw raincoat: four overlapping, tilted tiers of ragged straw clumps, longest at the hem
    f.add(Ellipsoid(np.array([0, 0, G + 3.6]), (2.9, 2.5, 3.2)), k=0.5)  # body filling the bell
    tiers = [(8.1, 6.1, 1.9, 3.2, 26, 0.45, 0.15), (6.7, 4.4, 2.5, 3.7, 30, 0.55, 0.2),
             (5.0, 2.8, 2.9, 4.1, 34, 0.6, 0.22), (3.4, 1.5, 3.3, 4.35, 38, 0.8, 0.18)]
    for j, (zt, zb, rt, rb, nc, rg, tl) in enumerate(tiers):
        f.add(_Tier((0, 0), G + zt, G + zb, rt, rb, nc, rg, tl, seed + 11 * j, nz), k=0.12)
    for j in range(30):  # long, uneven strands trailing below the hem, splayed and some dragging on the path
        a = j * 2 * math.pi / 30 + rng.uniform(-0.08, 0.08)
        if abs(math.sin(a) + 0.9) < 0.15 and abs(math.cos(a)) < 0.5:
            continue  # leave the feet clear
        d = np.array([math.cos(a), math.sin(a), 0])
        p0 = d * 4.0 + np.array([0, 0, G + 1.6])
        drop = rng.uniform(0.5, 1.3)
        p1 = d * (4.3 + rng.uniform(0.2, 0.6)) + np.array([rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), G + 1.6 - drop])
        p1[2] = max(p1[2], G - 0.15)
        f.add(Cone(p0, p1, rf(0.34), rf(0.3)), k=0.12)
    for j in range(26):  # shaggy straw collar over the shoulders, uneven lengths
        a = j * 2 * math.pi / 26 + rng.uniform(-0.06, 0.06)
        d = np.array([math.cos(a), math.sin(a), 0])
        p0 = np.array([0, 0, G + 8.4]) + d * 1.4
        ln = rng.uniform(0.8, 1.3)
        f.add(Cone(p0, p0 + d * 1.3 * ln + np.array([0, 0, -1.6 * ln]), 0.34, rf(0.3)), k=0.1)
    # straw-rope tie at the neck: a twisted cord, a knot at the front and two short hanging ends
    nc_ = np.array([0, -0.1, G + 8.05])
    for j in range(2):
        rope = [nc_ + np.array([2.0 * math.cos(t), 1.95 * math.sin(t), 0.1 * math.sin(3 * t + j * math.pi)])
                for t in np.linspace(0, 2 * math.pi, 25)]
        f.add(Tube(rope, [rf(0.2)] * 25), k=0.05)
    kn = nc_ + np.array([0.3, -1.95, -0.05])
    f.add(Sphere(kn, 0.36), k=0.08)  # knot
    for sx in (-1, 1):
        f.add(Tube(spline([kn, kn + np.array([sx * 0.35, -0.25, -0.5]), kn + np.array([sx * 0.45, -0.25, -1.0])], 3),
                   [rf(0.26)] * 7), k=0.06)
    # ---- potato head: a few big lumps, low-frequency surface, two sprouting "eyes"
    hc = np.array([0.0, -0.3, G + 10.2])
    hR = rot_matrix(0, 8, 10)
    f.add(Displace(Ellipsoid(hc, (2.1, 1.9, 2.3), hR), lambda X, Y, Z: 0.3 * nzb(X, Y, Z) + 0.03 * nz(X * 2, Y * 2, Z * 2), 0.34), k=0.4)
    for off, rad in (((-1.2, 0.6, 1.2), (1.0, 0.9, 0.9)), ((1.3, 0.8, 0.6), (0.9, 1.0, 1.0)),
                     ((0.2, 1.2, 1.6), (1.1, 0.9, 0.8)), ((-1.0, 0.9, -0.6), (0.8, 0.9, 0.9))):
        f.add(Ellipsoid(hc + np.array(off), rad), k=0.6)  # big potato lumps (back, sides, crown)
    HEAD_TOP = float(hc[2] + 2.6 - H)
    for p, dv, curl in (((-0.9, 0.3, 2.0), (-0.4, 0.1, 1.0), (-0.6, -0.2, 0.0)), ((1.6, 0.4, 0.9), (1.0, 0.1, 0.5), (0.2, 0.0, 0.6))):
        p = hc + np.array(p)
        dv = _n(dv)
        f.sub(Sphere(p + dv * 0.25, 0.3), k=0.1)  # shallow eye-pit of the potato
        sp = [p - dv * 0.1, p + dv * 0.3, p + dv * 0.45 + np.array(curl) * 0.25]
        f.add(Tube(spline(sp, 3), [rf(0.34), rf(0.32), rf(0.31), rf(0.3), rf(0.3), rf(0.3), rf(0.3)]), k=0.12)  # sprout
        f.add(Sphere(sp[-1] + np.array(curl) * 0.15, rf(0.34)), k=0.08)  # sprout bud
    fy = hc[1] - 1.85
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.78, fy + 0.32, hc[2] + 0.5])
        f.add(Ellipsoid(e + np.array([sx * 0.05, -0.05, 0.42]), (0.7, 0.32, 0.24), rot_matrix(0, sx * 12, 0)), k=0.12)  # heavy slanted brow
        f.add(Ellipsoid(np.array([hc[0] + sx * 1.15, fy + 0.45, hc[2] - 0.45]), (0.6, 0.45, 0.45)), k=0.3)  # puffed cheek
    f.add(Ellipsoid(np.array([hc[0], fy - 0.08, hc[2] - 0.05]), (0.8, 0.55, 0.5)), k=0.2)  # broad flat nose
    # ---- stubby hands with fingers wrapped round the oil jar
    jc = np.array([0.0, -3.1, G + 5.2])
    jr = (1.15, 1.05, 1.3)

    def jar_pt(ang, dz, out):
        s = math.sqrt(max(1 - (dz / jr[2]) ** 2, 0.05))
        return jc + np.array([(jr[0] * s + out) * math.cos(ang), (jr[1] * s + out) * math.sin(ang), dz])
    f.add(Ellipsoid(jc, jr), k=0.1)  # jar body
    f.add(Cone(jc + np.array([0, 0, 1.0]), jc + np.array([0, 0, 1.7]), 0.6, 0.48), k=0.15)  # neck
    f.add(Torus(jc + np.array([0, 0, 1.7]), (0, 0, 1.0), 0.48, 0.16), k=0.05)  # lip
    sp_a, sp_b = jc + np.array([0.1, -0.7, 0.6]), jc + np.array([0.15, -1.6, 1.0])
    f.add(Cone(sp_a, sp_b, 0.32, rf(0.3)), k=0.12)  # spout
    f.add(Torus(jc + np.array([0, 0, 1.25]), (0, 0, 1.0), 0.66, 0.13), k=0.04)  # cord round the neck
    f.add(Torus(jc + np.array([0, 0, -0.2]), (0, 0, 1.0), 1.12, 0.1), k=0.03)  # glaze line
    f.add(Cone(sp_b + np.array([0.02, -0.05, -0.15]), sp_b + np.array([0.05, -0.1, -0.55]), rf(0.3), rf(0.32)), k=0.1)  # oil drop at the spout
    f.add(Sphere(sp_b + np.array([0.05, -0.1, -0.62]), rf(0.34)), k=0.08)
    drip = [jar_pt(-2.2, 0.95, 0.0), jar_pt(-2.25, 0.4, 0.05), jar_pt(-2.3, -0.2, 0.08), jar_pt(-2.32, -0.6, 0.1)]
    f.add(Tube(drip, [rf(0.3), rf(0.3), rf(0.31), rf(0.34)]), k=0.08)  # oil run down the jar
    for sx in (-1, 1):
        a0 = 0.0 if sx > 0 else math.pi
        sl = np.array([sx * 2.0, -1.0, G + 7.0])
        palm = jar_pt(a0 + sx * 0.25, 0.0, 0.25) + np.array([0, 0.05, 0])
        f.add(Tube(spline([sl, (sl + palm) / 2 + np.array([sx * 0.4, -0.3, 0.2]), palm + np.array([sx * 0.35, 0.3, 0.1])], 3),
                   [0.75, 0.7, 0.65, 0.6, 0.56, 0.52, 0.5]), k=0.3)  # straw-sleeved arm
        f.add(Ellipsoid(palm, (0.42, 0.5, 0.55)), k=0.15)  # palm on the jar
        for i, dz in enumerate((0.5, -0.1, -0.7)):  # three stubby fingers curling round the front
            sweep = (0.95, 1.05, 0.85)[i]
            pts = [jar_pt(a0 - sx * (0.15 + sweep * u), dz - 0.06 * u, 0.2 - 0.07 * u) for u in np.linspace(0, 1, 5)]
            f.add(Tube(pts, [rf(0.32), rf(0.31), rf(0.3), rf(0.3), rf(0.3)]), k=0.04)
            f.add(Sphere(pts[-1], rf(0.3)), k=0.03)  # fingertip
        th0 = jar_pt(a0 - sx * 0.5, 0.85, 0.15)
        f.add(Tube([palm + np.array([0, -0.1, 0.35]), th0, jar_pt(a0 - sx * 0.8, 1.05, 0.05)], [rf(0.34), rf(0.32), rf(0.3)]), k=0.06)  # thumb over the shoulder
    # ---- weathered stone pass marker: chipped flat faces, lichen, a carved inscription panel
    mc = np.array([5.6, 3.6, G])
    Rm = rot_matrix(0, 4, -20)

    def M(p):
        return mc + Rm @ np.asarray(p, float)
    f.add(Displace(Box(M((0, 0, 3.2)), np.array([1.2, 0.9, 3.3]), 0.22, Rm),
                   lambda X, Y, Z: 0.07 * nzb(X * 1.3, Y * 1.3, Z * 0.6) + 0.015 * nz(X * 3, Y * 3, Z * 3), 0.09), k=0.2)
    f.add(Displace(Ellipsoid(M((0, 0, 6.4)), (1.18, 0.88, 0.9), Rm), lambda X, Y, Z: 0.05 * nzb(X, Y, Z), 0.06), k=0.35)  # worn domed top
    for p, e, r in (((1.15, -0.85, 5.9), (0.45, 0.45, 0.6), (0, 0, 45)), ((-1.2, 0.9, 1.6), (0.4, 0.4, 0.9), (0, 0, 45)),
                    ((1.2, 0.85, 3.6), (0.35, 0.35, 0.7), (0, 0, 45)), ((-1.15, -0.9, 4.6), (0.3, 0.3, 0.5), (0, 20, 45))):
        f.sub(Box(M(p), np.array(e), 0.1, Rm @ rot_matrix(*r)), k=0.1)  # chipped edges
    nl = Noise3(0.35, seed + 3)
    for p, s, ax in (((0.85, -0.9, 1.4), 0.6, 1), ((-1.2, -0.2, 2.6), 0.7, 0), ((0.5, 0.9, 4.8), 0.55, 1),
                     ((1.2, 0.1, 1.0), 0.6, 0), ((-0.8, -0.9, 5.6), 0.45, 1), ((-0.3, 0.9, 1.8), 0.65, 1)):
        rad = [s, s * 0.8, s * 1.2]
        rad[ax] = 0.28  # lichen: a thin crusty patch lying on the stone face
        q = M(np.array(p) - np.sign(p[ax]) * 0.16 * (np.arange(3) == ax))
        f.add(Displace(Ellipsoid(q, rad, Rm), lambda X, Y, Z: 0.05 * nl(X, Y, Z), 0.05), k=0.1)
    for j in range(5):  # footing stones
        a = j * 2 * math.pi / 5 + 0.4
        q = M((1.5 * math.cos(a), 1.3 * math.sin(a), 0.15))
        f.add(Displace(Ellipsoid(q, (rng.uniform(0.6, 0.9), rng.uniform(0.5, 0.7), 0.45), rot_matrix(0, 0, rng.uniform(0, 180))),
                       lambda X, Y, Z: 0.05 * nzb(X * 2, Y * 2, Z * 2), 0.06), k=0.15)
    # ---- pebbles scattered on the path and a spilled slick of oil under the spout
    n_peb = 0
    while n_peb < 13:
        r_ = rng.uniform(4.9, R_top - 1.6)
        a = rng.uniform(0, 2 * math.pi)
        q = np.array([r_ * math.cos(a), r_ * math.sin(a), H + 0.05])
        if np.linalg.norm(q[:2] - mc[:2]) < 2.8 or np.linalg.norm(q[:2] - np.array([0.3, -5.3])) < 1.8:
            continue
        s = rng.uniform(0.35, 0.75)
        f.add(Ellipsoid(q, (s, s * rng.uniform(0.6, 0.9), max(0.4, s * 0.6)), rot_matrix(0, 0, rng.uniform(0, 180))), k=0.05)
        n_peb += 1
    f.add(Ellipsoid(np.array([0.35, -5.3, H + 0.1]), (1.4, 0.95, 0.32), rot_matrix(0, 0, 15)), k=0.2)  # oil slick
    for q, s in (((1.6, -4.5), 0.42), ((-0.7, -5.9), 0.36), ((0.2, -4.2), 0.34)):
        f.add(Ellipsoid(np.array([q[0], q[1], H + 0.02]), (s, s, 0.3)), k=0.1)  # spattered drops
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- fine cuts last (after the FDM growth so they stay open): eyes, nostrils, wide toothy grin, inscription
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.78, fy + 0.32, hc[2] + 0.5])
        if config.FDM:  # FDM: a plain, broad eye pit (no bead inside it, no nostrils), so no thin socket rims
            f.sub(Sphere(e + np.array([0, -0.15, -0.05]), 0.48), k=0.15)
            continue
        f.sub(Sphere(e, 0.36), k=0.06)  # deep eye socket
        f.add(Sphere(e + np.array([0, 0.14, -0.02]), 0.24), k=0.02)  # small beady eye
        f.sub(Sphere(np.array([hc[0] + sx * 0.32, fy - 0.5, hc[2] - 0.25]), 0.18), k=0.03)  # nostril

    def face_y(x):
        return hc[1] - 1.9 * 0.89 * math.sqrt(max(1 - (x / 2.1) ** 2, 0.05))  # head front at the grin's height
    gx = np.linspace(-1.55, 1.55, 9)
    grin = [np.array([x, face_y(x) + 0.08, hc[2] - 1.05 + 0.5 * (x / 1.55) ** 4 + 0.08 * x]) for x in gx]
    gr = config.fdm_pick(0.36, 0.42)
    f.sub(Tube(grin, [gr * (0.55 + 0.45 * (1 - (x / 1.55) ** 2)) for x in gx]), k=0.05)  # wide lopsided grin
    tw = config.fdm_pick(0.3, 0.34)
    for x, z0, z1 in ((-0.75, -0.2, 1.3), (0.0, -0.3, 1.3), (0.75, -0.15, 1.3), (1.2, -1.3, -0.35)):
        zc = hc[2] - 1.05 + 0.5 * (x / 1.55) ** 4 + 0.08 * x
        h = gr * (0.55 + 0.45 * (1 - (x / 1.55) ** 2))
        f.add(Box(np.array([x, face_y(x) + 0.45, zc + h * (z0 + z1) / 2]), np.array([tw, 0.3, h * (z1 - z0) / 2]), 0.1), k=0.03)  # three upper teeth and a snaggle tooth from below
    tg = config.fdm_pick(0.12, 0.25)
    f.sub(Box(M((0, -0.95, 3.4)), np.array([0.7, 0.22, 2.3]), 0.08, Rm), k=0.04)  # recessed inscription panel
    grng = np.random.default_rng(seed + 5)
    strokes = [((0, 0, 0.32), (0.34, tg, 0)), ((0, 0, -0.32), (0.36, tg, 0)), ((0, 0, 0), (tg, 0.38, 1)),
               ((-0.18, 0, 0.0), (0.22, tg, 0)), ((0.2, 0, -0.05), (tg, 0.26, 1)), ((-0.12, 0, -0.1), (tg, 0.3, 2)),
               ((0.12, 0, 0.12), (tg, 0.26, 3))]
    n_gl = config.fdm_pick(4, 3)
    for g in range(n_gl):
        gz = 3.4 + 2.3 - 0.6 - g * (4.4 / n_gl) - (0.0 if n_gl == 4 else 0.25)
        sc = 1.0 if n_gl == 4 else 1.35
        for si in (grng.choice(len(strokes), 3, replace=False) if n_gl == 4 else grng.choice(3, 2, replace=False)):
            (ox, _, oz), (ex, ez, kind) = strokes[si]
            ang = {0: 0, 1: 0, 2: 35, 3: -35}[kind]
            e = np.array([tg, 0.15, ez * sc]) if kind else np.array([ex * sc, 0.15, tg])
            f.sub(Box(M((ox * sc, -0.73, gz + oz * sc)), e, 0.03, Rm @ rot_matrix(0, ang, 0)), k=0.02)  # carved glyph stroke
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 0.05]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the potato head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abura_sumashi.py",
#  "items": [
#   {"id": "detail:abura_sumashi", "name": "Abura-sumashi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/abura_sumashi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["inscription", "lichen", "pebbles", "potato head", "sly grin", "spilled oil", "sprouting eyes", "stone pass marker", "straw cape", "teeth"],
#     "gear": ["oil jar", "straw raincoat", "straw-rope tie"],
#     "origin": ["japanese"],
#     "pose": ["standing on a mountain pass clutching a jar of lamp oil"],
#     "race": ["abura-sumashi"],
#     "role": ["thief"]}}
#  ]}
# ///
