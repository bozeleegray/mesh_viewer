"""Shojo, Medium, 25 mm base: the red-haired sea sprites of Japanese folklore and Noh theatre, ape-like beings with
bright red faces and long flowing red hair who live in the sea and love sake above all; an honest man's bottomless
sake jar is their gift. A shojo dances on a wave-washed rock beside a great sake jar, red hair streaming down its
back, a ladle raised to its laughing lips, its other hand fanning, the waves curling round the rock.

Built directly as one signed-distance field in the 25 mm frame: a rock in a low sea swell, ringed by Hokusai-style
crests (sheets that rise, roll over a deep hollow and curl down, their lips breaking into claw-like fingers of foam,
with beads of spray); the shojo: an ape-like figure with a furred rim round its red face, a heavy brow and muzzle,
laughing eyes and a broad smile, long shaggy arms and legs with gripping feet, in a short kimono with an obi and wide
hanging sleeves, patterned in the Noh karaori manner with raised roundels and lozenges and gold-banded sleeves; the
ladle is lifted to the corner of its mouth so the smile reads from the front, a fan held high in the other hand; the
mane parts into three broad wind-swept tresses that stream back and out to its right and pool over the rock; a big
glazed sake jar with a lid and a rope tie.

Base (rocky): a wave-washed shore rock.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import smax, Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Shojo", "diam": 25.0, "size": "M", "height": 15.0, "color": (190, 70, 60)}
TAGS = {"category": "monster", "race": "shojo", "creature_type": "fey", "role": "sea sprite",
        "weapons": [], "gear": ["sake ladle", "fan", "sake jar"], "armor": "none",
        "features": ["long red hair", "wind-swept mane", "ape-like", "furred face", "long arms", "karaori kimono", "sake", "curling waves"],
        "pose": "dancing on a rock with a sake ladle"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=10909):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp_ = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.085))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- the sea: a low swell over the plate, out of which the crests rise
    def sea(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        top = H + 0.35 + 0.18 * np.sin(3.0 * np.arctan2(Y, X) + 1.7 * r) - 0.75 * np.clip((r - (R_top - 2.8)) / 1.8, 0.0, 1.0)  # thins out into the rim
        return np.maximum(np.maximum(Z - top, (H - 0.65) - Z), r - (R_top - 0.9))
    f.add(Func(sea,
               (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 0.6)), k=0.0)
    # ---- wave-washed rock
    rock = Displace(Ellipsoid(np.array([0, 0.5, G]), (6.5, 5.5, 2.2)), lambda X, Y, Z: 0.3 * nz(X * 1.2, Y * 1.2, Z * 1.2), 0.35)
    f.add(rock, k=0.3)

    def z_rock(x, y):
        q = 1.0 - (x / 6.5) ** 2 - ((y - 0.5) / 5.5) ** 2
        return G + 2.2 * math.sqrt(max(q, 0.0))

    # ---- Hokusai-style curling crests closing on the rock from both sides and from behind: each is a sheet that
    # rises from the sea on its back, rolls forward over a deep hollow and curls down, its lip breaking into
    # claw-like fingers of foam; the crest lines run across the line of sight, so the curls read in profile
    PROF = [((1.0, 0.0), 0.4), ((0.8, 0.45), 0.33), ((0.55, 0.95), 0.27), ((0.25, 1.35), 0.22), ((-0.15, 1.55), 0.19),
            ((-0.55, 1.47), 0.17), ((-0.88, 1.27), 0.16), ((-1.02, 1.02), 0.16)]
    FILL = [((1.0, 0.0), (0.15, 0.0), 0.25)]
    rmin = fp_(0.58, 0.65)
    pp = spline([np.array([a[0], a[1], r]) for a, r in PROF], 3)  # smooth the profile and its taper
    segs = [((pp[i][0], pp[i][1]), (pp[i + 1][0], pp[i + 1][1]), pp[i][2], pp[i + 1][2]) for i in range(len(pp) - 1)]
    segs += [(A, B, rr, rr) for A, B, rr in FILL]

    def wave(C, tdir, L, gmax, ns):
        C = np.array([C[0], C[1], 0.0])
        tv = _n([tdir[0], tdir[1], 0.0])
        ev = np.array([-tv[1], tv[0], 0.0])

        def g_of(w):  # a short length of crest, highest in the middle, its broken ends showing the curl end-on
            t = np.clip(1.0 - (w / L) ** 2, 0.0, 1.0)
            return gmax * (0.78 + 0.22 * t), H + 0.25

        def to_xyz(w, u, v):
            g, z0 = g_of(w)
            q = C + tv * (u * g) + ev * w
            return np.array([q[0], q[1], z0 + v * g])

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            u = (X - C[0]) * tv[0] + (Y - C[1]) * tv[1]
            w = (X - C[0]) * ev[0] + (Y - C[1]) * ev[1]
            g, z0 = g_of(w)
            pu, pv = -u / g, (Z - z0) / g
            d = None
            for A, B, ra, rb in segs:
                bx, by = B[0] - A[0], B[1] - A[1]
                h = np.clip(((pu - A[0]) * bx + (pv - A[1]) * by) / (bx * bx + by * by), 0.0, 1.0)
                dd = g * np.sqrt((pu - A[0] - h * bx) ** 2 + (pv - A[1] - h * by) ** 2) - np.maximum((ra + (rb - ra) * h) * g, rmin) \
                    - 0.05 * np.sin(5.5 * w + 3.0 * pv)  # streaming water lines
                d = dd if d is None else np.minimum(d, dd)
            return smax(d, np.abs(w) - L, 0.2).astype(np.float32)

        P = np.array([C + tv * a * gmax * 1.6 + ev * b * L for a in (-1, 1) for b in (-1, 1)])
        lo = np.array([P[:, 0].min() - 0.6, P[:, 1].min() - 0.6, H - 0.7])
        hi = np.array([P[:, 0].max() + 0.6, P[:, 1].max() + 0.6, H + 0.5 + 1.9 * gmax])
        f.add(Func(fn, lo, hi), k=0.25)
        # claw-like foam fingers hanging from the lip (u is negated: the crest travels along +tdir)
        nfing = int(2 * (L - 0.55) / fp_(0.95, 1.2)) + 1
        for i in range(nfing):
            w = -(L - 0.55) + 2 * (L - 0.55) * (i + 0.5) / nfing  # clear of the broken ends
            g, z0 = g_of(w)
            jit = 0.08 * math.sin(7.0 * i + C[0])
            Q = [to_xyz(w, 1.02, 1.02), to_xyz(w + jit, 1.12, 0.82), to_xyz(w + 2 * jit, 1.06, 0.67), to_xyz(w + 2 * jit, 0.9, 0.64)]
            f.add(Tube(Q, [fp_(0.4, 0.5), fp_(0.39, 0.5), fp_(0.38, 0.48), fp_(0.37, 0.45)]), k=0.2)
            if i % 2 and gmax > 2.0 and abs(w + 0.47) < L - 0.55 and not config.FDM:  # shorter claws between, from higher on the lip
                Q = [to_xyz(w + 0.47, 0.9, 1.3), to_xyz(w + 0.47, 1.08, 1.15), to_xyz(w + 0.47, 1.13, 0.96)]
                f.add(Tube(Q, [0.38, 0.37, 0.36]), k=0.2)
        for i in range(3):  # beads of spray flung off the crest
            f.add(Sphere(to_xyz(ns * L * (-0.4 + 0.4 * i), 0.45, 1.72), fp_(0.32, 0.5)), k=0.1)

    wave((-8.1, -0.6), (1, 0.05), 2.6, 2.5, 1)  # its right: rolling in toward the rock
    wave((8.3, -1.2), (-1, 0.1), 2.4, 2.3, -1)  # its left, past the sake jar
    wave((-0.6, 8.4), (0, -1), 2.8, 2.5, -1)  # behind, under the spreading mane
    wave((-6.0, 6.6), (0.7, -0.7), 1.6, 1.9, 1)  # smaller crests between
    wave((6.3, 5.8), (-0.7, -0.7), 1.5, 1.8, 1)
    T = G + 2.0
    c = np.array([-0.8, 0.0])

    # ---- red-and-gold karaori pattern: roundels and lozenges raised 0.12 mm off a garment surface
    def karaori(prim, cx, cy, lo, hi, pitch=0.9, rr=0.26, planar=False):
        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            a = (Y - cy) if planar else np.arctan2(X - cx, -(Y - cy)) * 1.4
            row = np.round(Z / pitch)
            sh = np.mod(row, 2) * pitch * 0.5
            col = np.round((a - sh) / pitch)
            du, dv = a - sh - col * pitch, Z - row * pitch
            ring = np.abs(np.sqrt(du * du + dv * dv) - rr) - fp_(0.1, 0.2)
            hishi = (np.abs(du) + np.abs(dv)) - 0.26
            m = np.where(np.mod(row, 2) == 0, ring, hishi)
            q = np.clip(-m / 0.1, 0.0, 1.0)
            return prim(X, Y, Z) - fp_(0.12, 0.15) * q * q * (3 - 2 * q)  # raised along the surface normal, soft-edged
        f.add(Func(fn, lo, hi), k=0.0)

    # ---- the shojo dancing: bare, shaggy ape-like legs with long gripping feet
    nf = Noise3(0.22, seed + 7)
    fur = lambda X, Y, Z: fp_(0.12, 0.08) * nf(X * 1.0, Y * 1.0, Z * 0.35)  # coarse fur, streaked along the limb
    for (sx, dy, lift) in ((-1, -0.5, 0.0), (1, 0.6, 1.0)):
        ft = np.array([c[0] + sx * 0.9, c[1] + dy, T + lift])
        kn = np.array([c[0] + sx * 1.25, c[1] + dy - 0.7, T + 2.2 + lift * 0.5])
        hp = np.array([c[0] + sx * 0.6, c[1] + 0.2, T + 4.2])
        f.add(Displace(Tube([hp, kn, ft + np.array([0, 0, 0.3])], [0.6, 0.47, 0.4]), fur, 0.15), k=0.2)
        f.add(Ellipsoid(ft + np.array([0, -0.5, 0.15]), (0.5, 1.0, 0.3)), k=0.08)
        f.add(Ellipsoid(ft + np.array([sx * -0.35, -0.9, 0.12]), (0.22, 0.4, 0.2)), k=0.05)  # splayed great toe
    dr = Dress((c[0], c[1], T + 3.4), 1.4, 1.2, T + 6.8, T + 3.4, flare=0.25, folds=(0.2, 9), hem_amp=0.2, bead=0.3, seed=seed)
    f.add(dr, k=0.2)  # short kimono
    dlo, dhi = dr.bbox()
    karaori(dr, c[0], c[1], np.array([dlo[0], dlo[1], T + 3.85]), dhi - np.array([0, 0, 0.5]))
    tc = np.array([c[0], c[1], T + 7.3])
    torso = Ellipsoid(tc, (1.3, 1.0, 1.4))
    f.add(torso, k=0.5)
    karaori(torso, c[0], c[1], tc - np.array([1.5, 1.2, 1.2]), tc + np.array([1.5, 1.2, 0.6]))
    f.add(Torus(np.array([c[0], c[1], T + 6.6]), (0, 0, 1), 1.3, 0.35), k=0.2)  # obi
    for sx in (-1, 1):
        f.add(Tube([tc + np.array([sx * 0.6, -0.8, 1.0]), tc + np.array([-sx * 0.2, -1.0, -0.4])], [0.22, 0.22]), k=0.08)  # collar
    # long ape arms in wide sleeves: the right lifts a ladle to the corner of the mouth, the left fans high
    hc = tc + np.array([0, -0.3, 2.4])
    sh_r = tc + np.array([-1.3, 0, 0.8])
    el_r = sh_r + np.array([-1.5, -0.7, -0.9])
    hd_r = hc + np.array([-1.65, -0.75, -0.95])
    sh_l = tc + np.array([1.3, 0, 0.8])
    el_l = sh_l + np.array([1.7, -0.3, -0.3])
    hd_l = el_l + np.array([0.7, -0.4, 2.0])
    for sh, el, hd, sx in ((sh_r, el_r, hd_r, -1), (sh_l, el_l, hd_l, 1)):
        f.add(Tube([sh, el], [0.6, 0.55]), k=0.2)
        sa, sb = el + np.array([0, 0.1, -0.1]), el + np.array([sx * 0.1, 0.45, -1.7])
        f.add(Cone(sa, sb, 0.6, 0.85), k=0.25)  # wide sleeve hanging from the elbow
        f.add(Torus(sb + _n(sb - sa) * 0.05, sb - sa, 0.78, 0.14), k=0.05)  # gold sleeve hem band
        sc = 0.5 * (sa + sb) + np.array([sx * 0.72, 0, 0])
        f.add(Torus(sc, (1, 0, 0), 0.3, 0.1), k=0.03)  # a gold roundel on the sleeve
        f.add(Displace(Tube([el, hd], [0.38, 0.32]), fur, 0.15), k=0.1)  # long, shaggy forearm
        f.add(Ellipsoid(hd, (0.42, 0.4, 0.5)), k=0.08)  # big hand
    cup = hc + np.array([-0.85, -1.2, -0.6])
    hdir = _n(hd_r - cup)
    f.add(Tube([cup + hdir * 0.3, hd_r, hd_r + hdir * 1.4], [fp_(0.3, 0.5)] * 3), k=0.03)  # long ladle handle through the fist
    f.add(Sphere(cup, 0.45), k=0.03)  # ladle bowl at the mouth corner
    f.sub(Sphere(cup + np.array([0.25, -0.12, 0.3]), 0.34), k=0.02)  # tipped toward the lips
    fp = hd_l + np.array([0.1, -0.2, 0.3])
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Y - fp[1]) - 0.36, np.sqrt((X - fp[0]) ** 2 + (Z - fp[2]) ** 2) - 1.6),
                                          np.maximum(-(Z - fp[2]), np.abs(np.arctan2(X - fp[0], Z - fp[2])) - 0.85)),
               fp - np.array([1.8, 0.5, 0.2]), fp + np.array([1.8, 0.5, 1.8])), k=0.03)  # open fan
    # head: round face with an ape's heavy brow and muzzle, a broad open smile, rosy cheeks
    f.add(Tube([tc + np.array([0, 0, 1.2]), hc + np.array([0, 0.2, -0.8])], [0.45, 0.45]), k=0.2)
    f.add(Ellipsoid(hc, (1.05, 1.0, 1.15)), k=0.2)
    f.add(Tube([hc + np.array([-0.6, -0.72, 0.5]), hc + np.array([0, -0.88, 0.54]), hc + np.array([0.6, -0.72, 0.5])], [0.28] * 3), k=0.12)  # heavy brow ridge
    f.add(Ellipsoid(hc + np.array([0, -0.8, -0.35]), (0.62, 0.38, 0.42)), k=0.15)  # muzzle
    for sx in (-1, 1):
        f.sub(Tube([hc + np.array([sx * 0.2, -0.95, 0.1]), hc + np.array([sx * 0.37, -1.0, 0.17]), hc + np.array([sx * 0.54, -0.93, 0.1])], [rf(0.09)] * 3), k=0.01)  # laughing eyes under the brow
        f.add(Sphere(hc + np.array([sx * 0.58, -0.78, -0.15]), 0.28), k=0.1)  # rosy cheeks
    f.add(Sphere(hc + np.array([0, -1.08, -0.05]), 0.2), k=0.05)  # flat nose
    f.sub(Tube([hc + np.array([-0.46, -1.02, -0.22]), hc + np.array([-0.25, -1.14, -0.44]), hc + np.array([0, -1.18, -0.52]),
                hc + np.array([0.25, -1.14, -0.44]), hc + np.array([0.46, -1.02, -0.22])], [rf(0.11)] * 5), k=0.03)  # broad smile
    # furred rim round the face
    for i in range(18):
        a = 2 * math.pi * i / 18
        p = hc + np.array([0.98 * math.sin(a), -0.45, 1.05 * math.cos(a)])
        dvec = _n([math.sin(a), -0.35, math.cos(a) - 0.2])
        f.add(Cone(p, p + dvec * 0.5, 0.34, fp_(0.27, 0.4)), k=0.08)
    # flowing, wind-swept mane: locks of three merged strands lift off the head, billow back and spread over the rock
    f.add(Ellipsoid(hc + np.array([0, 0.25, 0.4]), (1.15, 1.0, 0.85)), k=0.15)
    # the mane parts into three great wind-swept tresses that stream back and out to its right and pool on the rock
    j = 0
    for bc in (-118.0, -62.0, -8.0):
        ec = np.array([math.sin(math.radians(bc)), math.cos(math.radians(bc)), 0])
        for m in range(3):
            a = math.radians(-115 + 230 * j / 8)
            d = np.array([math.sin(a), math.cos(a), 0])
            p0 = hc + d * 0.85 + np.array([0, 0.15, 0.35])
            b = math.radians(bc + (m - 1) * 15)
            eb = np.array([math.sin(b), math.cos(b), 0])
            Re = 3.9 + 0.7 * math.sin(2.3 * j)
            ex, ey = c[0] + Re * eb[0], c[1] + 0.8 + Re * eb[1]
            end = np.array([ex, ey, z_rock(ex, ey) - 0.3])
            p1 = p0 + d * 0.4 + np.array([0, 0.5, -0.3])
            p2 = hc + ec * 1.8 + eb * 0.3 + np.array([-0.4, 0.9, -1.4 - 0.3 * m])  # flung out on the wind
            p3 = np.array([c[0] + 0.6 * Re * ec[0] + 0.25 * eb[0], c[1] + 0.8 + 0.6 * Re * ec[1] + 0.25 * eb[1], 0.0])
            p3[2] = z_rock(p3[0], p3[1]) + 1.5 + 0.3 * math.cos(2.1 * j)
            sd = _n(np.cross(eb, [0, 0, 1]))
            tip = end + eb * 0.8 + sd * 0.6 * (1 if j % 2 else -1)
            tip[2] = z_rock(tip[0], tip[1]) - 0.15
            Q = spline([p0, p1, p2, p3, end, tip], 4)
            side = _n(np.cross(end - p0, [0, 0, 1]))
            for o, rr in ((-0.55, 0.3), (-0.18, 0.32), (0.18, 0.32), (0.55, 0.3)):  # a broad, flattened tress
                Qo = [q + side * o * (0.5 + 0.9 * k / len(Q)) for k, q in enumerate(Q)]
                f.add(Tube(Qo, np.linspace(rr, fp_(0.3, 0.45), len(Qo)).tolist()), k=0.12)
            Qb = [q - np.array([0, 0, 0.3]) for q in Q[len(Q) // 2:]]  # bed the tress into the rock (no trapped voids)
            f.add(Tube(Qb, [fp_(0.35, 0.6)] * len(Qb)), k=0.1)
            j += 1
    HEAD_TOP = float(hc[2] + 1.3 - H)
    # ---- the big glazed sake jar
    jc = np.array([3.6, 2.6, T - 0.3])
    f.add(Ellipsoid(jc + np.array([0, 0, 2.0]), (1.9, 1.9, 2.2)), k=0.1)
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - jc[0]) ** 2 + (Y - jc[1]) ** 2) - 0.9, np.maximum(Z - (jc[2] + 4.8), (jc[2] + 3.6) - Z)),
               jc + np.array([-1.0, -1.0, 3.5]), jc + np.array([1.0, 1.0, 4.9])), k=0.2)  # neck
    f.add(Torus(jc + np.array([0, 0, 4.2]), (0, 0, 1), 0.95, 0.22), k=0.05)  # rope tie
    f.add(Ellipsoid(jc + np.array([0, 0, 4.95]), (1.1, 1.1, 0.35)), k=0.05)  # lid
    # ---- clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of its head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shojo.py",
#  "items": [
#   {"id": "detail:shojo", "name": "Shojo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/shojo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["ape-like", "curling waves", "furred face", "karaori kimono", "long arms", "long red hair", "sake", "wind-swept mane"],
#     "gear": ["fan", "sake jar", "sake ladle"],
#     "origin": ["japanese"],
#     "pose": ["dancing on a rock with a sake ladle"],
#     "race": ["shojo"],
#     "role": ["sea sprite"]}}
#  ]}
# ///
