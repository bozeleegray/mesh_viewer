"""Raiju, Medium, 25 mm base: the thunder beast of Japanese folklore, the companion of the thunder god
Raijin, a lithe wolf- or weasel-like animal made of lightning that leaps down with the bolt during storms and
leaves claw marks on the trees it strikes. It crouches snarling on the stump of a tree it has just split,
its fur bristling in spikes, crackling bolts forking off its back and legs, its tail a jagged zigzag of
lightning, the stump scorched and torn open beneath its claws.

Built directly as one signed-distance field in the 25 mm frame: a split, charred stump (two halves leaning
apart, a burnt splintered crown, claw gouges, roots); a lean crouched beast (deep chest, tucked belly,
haunches, four legs with clawed paws gripping the stump, a long wolf-weasel head with pricked ears, a
snarling jaw with fangs) with bristling spike tufts along its back and cheeks, a zigzag lightning tail and
forked bolts crackling off its body; scorched ground with a few smoking embers.

Base (earth): scorched ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Raiju", "diam": 25.0, "size": "M", "height": 17.0, "color": (90, 110, 150)}
TAGS = {"category": "monster", "race": "raiju", "creature_type": "elemental", "role": "storm beast",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["lightning body", "zigzag tail", "bristling fur", "split stump"],
        "pose": "crouched snarling on a lightning-split stump"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _bolt(f, a, b, n, jag, rng, w0, w1, nrm=None, forks=2):
    """A flat, angular lightning bolt from a to b: n straight ribbon segments zigzagging in the bolt's own
    plane (normal nrm), tapering from half-width w0 to w1, ending in a branching tip of `forks` short prongs."""
    d = b - a
    dh = _n(d)
    nrm = _n(np.cross(dh, np.array([0.3, 0.2, 1.0]))) if nrm is None else _n(nrm - np.dot(nrm, dh) * dh)
    side = _n(np.cross(nrm, dh))
    th = config.fdm_pick(0.32, 0.5)
    pts = [a]
    for i in range(1, n):
        pts.append(a + d * (i / n) + side * (1 if i % 2 else -1) * rng.uniform(0.55, 1.0) * jag)
    pts.append(b)

    def seg(p, q, wa, wb):
        """A flat tapering plate from p (half-width wa) to q (half-width wb): sharp-cornered, not a rod."""
        tg = _n(q - p)
        wv = _n(np.cross(nrm, tg))
        nn = np.cross(tg, wv)
        L = float(np.linalg.norm(q - p))
        ext = 0.5 * max(wa, wb)

        def fn(X, Y, Z):
            px, py, pz = X - p[0], Y - p[1], Z - p[2]
            u = px * tg[0] + py * tg[1] + pz * tg[2]
            v = px * wv[0] + py * wv[1] + pz * wv[2]
            w = px * nn[0] + py * nn[1] + pz * nn[2]
            hw = wa + (wb - wa) * np.clip(u / L, 0.0, 1.0)
            return np.maximum(np.maximum(np.abs(u - L / 2) - L / 2 - ext * (u < L / 2), np.abs(v) - hw), np.abs(w) - th)
        m = max(wa, wb) + L + th + 0.3
        f.add(Func(fn, np.minimum(p, q) - m, np.maximum(p, q) + m), k=0.03)
    wmin = config.fdm_pick(0.2, 0.5)
    for i in range(n):
        seg(pts[i], pts[i + 1], max(w0 + (w1 - w0) * i / n, wmin), max(w0 + (w1 - w0) * (i + 1) / n, wmin))
    tip = pts[-1]
    lt = float(np.linalg.norm(d)) / n * 0.55
    for j in range(forks):  # branching tip
        ang = (j - (forks - 1) / 2) * 0.9 + rng.uniform(-0.15, 0.15)
        q = tip + (dh * math.cos(ang) + side * math.sin(ang)) * lt
        seg(tip, q, max(w1 * 0.8, wmin), wmin)
    return pts


def _top_crack(f, c, r_at, th0, z0, z1, rng, g, lift=0.05):
    """A charred bark crack zigzagging down the round stump surface at angle th0."""
    pts = []
    for i, z in enumerate(np.linspace(z1, z0, 6)):
        t = th0 + (0.12 if i % 2 else -0.12) * rng.uniform(0.5, 1.0)
        r = r_at(z) + lift
        pts.append(np.array([c[0] + r * math.cos(t), c[1] + r * math.sin(t), z]))
    f.sub(Tube(pts, [g] * len(pts)), k=0.04)


def build(seed=4141):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    bark = lambda X, Y, Z: 0.1 * nz(X * 1.5, Y * 1.5, Z * 0.5)
    # ---- the split stump: two halves split apart in a V, charred bark, splintered heartwood, a glowing seam
    ST = G + 5.6
    r_at = lambda z: 3.0 - 0.12 * (z - G)
    g0, gr = fp(0.25, 0.3), fp(0.06, 0.03)
    gap = lambda z: g0 + gr * (z - G)  # half-width of the split
    for sx in (-1, 1):
        half = Func(lambda X, Y, Z, sx=sx: np.maximum(np.maximum(np.sqrt(X ** 2 + (Y - 1.0) ** 2) - (3.0 - 0.12 * (Z - G)), sx * (-X) + g0 + gr * (Z - G)),
                                                        np.maximum(G - 0.5 - Z, Z - (ST + 0.4 * sx * X * 0.3))),
                    np.array([-3.4, -2.4, G - 0.6]), np.array([3.4, 4.4, ST + 1.5]))
        f.add(Displace(half, bark, 0.12), k=0.1)
        for j in range(6):  # splinters on the burnt crown
            x = sx * rng.uniform(0.9, 2.3)
            y = 1.0 + rng.uniform(-1.8, 1.8)
            if x * x + (y - 1.0) ** 2 > 5.0:
                continue
            p = np.array([x, y, ST - 0.2])
            f.add(Cone(p, p + np.array([sx * 0.3, 0, rng.uniform(0.8, 1.6)]), 0.35, rf(0.26)), k=0.08)
        # exposed heartwood on the split face: grain ridges and splinters along the split edge
        for y in (np.linspace(-0.6, 2.6, 5) if not config.FDM else ()):
            zt = ST - 0.3
            pts = [np.array([sx * gap(z), y + 0.15 * math.sin(z * 2.1 + y), z]) for z in np.linspace(G + 0.6, zt, 5)]
            f.add(Tube(pts, [fp(0.2, 0.34)] * len(pts)), k=0.05)
        for j in range(4):
            y = -0.8 + 3.4 * (j + rng.uniform(0.2, 0.8)) / 4
            p = np.array([sx * gap(ST), y, ST - 0.3])
            f.add(Cone(p, p + np.array([-sx * 0.25, 0.1, rng.uniform(0.9, 1.5)]), fp(0.3, 0.45), rf(0.2)), k=0.06)  # splinter
        # glowing seam: a raised zigzag ridge running down the split face
        rs = fp(0.32, 0.46)
        seam = [np.array([sx * (gap(z) + rs - 0.14), 1.0 + (0.5 if i % 2 else -0.5), z]) for i, z in enumerate(np.linspace(ST - 0.6, G + 0.3, 7))]
        f.add(Tube(seam, [rs] * len(seam)), k=0.06)  # standing 0.14 proud of the face, clear of the other half
        # charred bark cracks on the outer round surface
        for t0 in np.linspace(-math.pi / 2 + 0.6, math.pi / 2 - 0.6, fp(5, 3)):  # kept clear of the split edges
            t0 = t0 if sx > 0 else math.pi - t0
            _top_crack(f, (0, 1.0), r_at, t0 + rng.uniform(-0.1, 0.1), G + 0.5, ST - 0.4, rng, fp(0.17, 0.32), fp(0.05, 0.16))
    if config.FDM:  # the slot's lips are too thin to print: the split opens only near the crown
        zs = ST - 0.5
        core = Func(lambda X, Y, Z: np.maximum(np.maximum(np.sqrt(X ** 2 + (Y - 1.0) ** 2) - (3.0 - 0.12 * (Z - G)), np.abs(X) - 1.0),
                                               np.maximum(G - 0.5 - Z, Z - zs)),
                    np.array([-1.2, -2.4, G - 0.6]), np.array([1.2, 4.4, zs + 0.2]))
        f.add(Displace(core, bark, 0.12), k=0.3)
    for a in (-120, -40, 30, 100, 170, 240):  # roots
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        p0 = np.array([0, 1.0, G + 1.5]) + d * 2.6
        f.add(Displace(Tube(spline([p0, p0 + d * 1.8 + np.array([0, 0, -1.0]), p0 + d * 3.2 + np.array([0, 0, -1.6])], 3), [0.9, 0.75, 0.6, 0.5, 0.42, 0.38, 0.36]), bark, 0.1), k=0.5)
    for j in (range(4) if not config.FDM else (0, 3)):  # claw gouges down the front
        x = (-2.0, -1.4, 0.9, 1.5)[j]  # clear of the split
        f.sub(Cone(np.array([x, -1.9, ST - 0.6]), np.array([x - 0.1, -1.75, ST - 3.2]), fp(0.17, 0.3)), k=0.03)
    # ---- the beast, enlarged, lunging off the stump: haunches up, back arched, head thrust low
    S = 1.12
    piv = np.array([0, 1.0, ST])
    B = lambda v: piv + S * (np.asarray(v, float) - piv)
    furf = lambda X, Y, Z: 0.07 * nz(X * 2, Y * 2, Z * 2)
    ch = np.array([0, -0.8, ST + 2.4])
    hp = np.array([0, 2.9, ST + 3.0])
    f.add(Displace(Ellipsoid(B(ch), np.array([1.7, 1.9, 1.75]) * S), furf, 0.09), k=0.6)  # deep chest
    f.add(Displace(Ellipsoid(B(hp), np.array([1.65, 1.55, 1.55]) * S), furf, 0.09), k=0.6)  # raised haunches
    back = spline([B(ch + np.array([0, 0.3, 0.7])), B((ch + hp) / 2 + np.array([0, 0, 1.75])), B(hp + np.array([0, 0, 0.5]))], 3)
    f.add(Displace(Tube(back, [r * S for r in (1.4, 1.2, 1.0, 0.95, 1.0, 1.12, 1.3)]), furf, 0.09), k=0.6)  # arched back, tucked belly
    for sx in (-1, 1):
        sh = ch + np.array([sx * 1.1, -0.3, -0.5])
        pw = np.array([sx * 1.35, -1.15, ST + 0.35])
        f.add(Tube([B(q) for q in spline([sh, sh + np.array([sx * 0.25, -0.7, -0.8]), pw], 3)], [r * S for r in (0.7, 0.6, 0.52, 0.46, 0.42, 0.4, 0.4)]), k=0.35)  # foreleg reaching
        hk = hp + np.array([sx * 1.2, 0.2, -0.4])
        hpw = np.array([sx * 1.55, 2.3, ST + 0.35])
        f.add(Tube([B(q) for q in spline([hk, hk + np.array([sx * 0.35, -1.1, -1.1]), hk + np.array([sx * 0.35, 0.6, -2.0]), hpw], 3)],
                   [r * S for r in (0.9, 0.75, 0.6, 0.5, 0.45, 0.42, 0.42, 0.42, 0.42, 0.42)]), k=0.35)  # coiled hind leg
        for p in (pw, hpw):
            f.add(Ellipsoid(B(p + np.array([0, -0.25, 0])), np.array([0.45, 0.6, 0.3]) * S), k=0.15)
            for j in (-1, 0, 1):
                c0 = B(p + np.array([j * 0.25, -0.75, 0]))
                f.add(Cone(c0, c0 + np.array([0, -0.35, -0.5]), rf(0.18), rf(0.16)), k=0.04)  # claws
    # long wolf-weasel head thrust low and forward, snarling, ears pinned back
    hc = ch + np.array([0, -2.2, 0.55])
    f.add(Cone(B(ch + np.array([0, -0.8, 0.9])), B(hc + np.array([0, 0.6, 0.0])), 1.0 * S, 0.9 * S), k=0.4)  # neck
    f.add(Ellipsoid(B(hc), np.array([1.15, 1.3, 1.0]) * S), k=0.3)
    if config.FDM:  # a slot gape leaves lips too thin for FDM: an upper muzzle over a dropped lower jaw
        f.add(Cone(B(hc + np.array([0, -0.8, 0.0])), B(hc + np.array([0, -2.45, -0.3])), 0.62 * S, 0.47 * S), k=0.3)  # muzzle
        f.add(Cone(B(hc + np.array([0, -0.7, -0.55])), B(hc + np.array([0, -2.0, -1.35])), 0.55 * S, 0.47 * S), k=0.2)  # lower jaw
    else:
        f.add(Cone(B(hc + np.array([0, -0.8, -0.15])), B(hc + np.array([0, -2.45, -0.5])), 0.72 * S, 0.38 * S), k=0.3)  # muzzle
    f.add(Sphere(B(hc + np.array([0, -2.55, -0.42])), 0.35 * S), k=0.1)  # nose
    if not config.FDM:
        f.sub(Box(B(hc + np.array([0, -1.9, -0.72])), np.array([0.7, 0.9, 0.15]) * S, 0.05, rot_matrix(-16, 0, 0)), k=0.04)  # snarling gape
    for sx in (-1, 1):
        f.add(Cone(B(hc + np.array([sx * 0.38, -2.1, -0.6])), B(hc + np.array([sx * 0.36, -2.15, -1.1])), rf(0.18), rf(0.15)), k=0.03)  # fang
        f.add(Cone(B(hc + np.array([sx * 0.6, 0.3, 0.55])), B(hc + np.array([sx * 1.0, 1.6, 1.45])), 0.42 * S, rf(0.22)), k=0.15)  # ear, pinned back
        f.sub(Ellipsoid(B(hc + np.array([sx * 0.55, -0.95, 0.35])), np.array([0.32, 0.2, 0.15]) * S, rot_matrix(0, sx * -20, 0)), k=0.04)  # narrowed eye
        f.add(Ellipsoid(B(hc + np.array([sx * 0.5, -0.9, 0.6])), np.array([0.4, 0.22, 0.14]) * S, rot_matrix(0, sx * 25, 0)), k=0.06)  # scowling brow
        for j in range(3):  # cheek spikes, swept back
            p = B(hc + np.array([sx * 0.95, -0.25 - 0.3 * j, -0.2]))
            mid = p + np.array([sx * 0.5, 0.45, 0.05 + 0.1 * j]) * S
            f.add(Cone(p, mid, 0.26 * S, fp(0.2, 0.32)), k=0.06)
            f.add(Cone(mid, mid + np.array([sx * 0.25, 0.55, 0.15]) * S, fp(0.2, 0.32), rf(0.16)), k=0.03)
    HEAD_TOP = float(B(hc + np.array([0, 1.6, 1.45]))[2] + 0.3 - H)
    # crest of crackling, swept fur spikes along the spine: kinked, leaning back
    sp = spline([ch + np.array([0, 0.0, 1.6]), (ch + hp) / 2 + np.array([0, 0, 2.6]), hp + np.array([0, 0.3, 1.5])], 4)
    for i, p in enumerate(sp):
        t = i / (len(sp) - 1)
        L = (2.1 - 0.9 * t) * rng.uniform(0.85, 1.1)
        for sx in ((-1, 1) if i % 2 and not config.FDM else (0,)):
            base = B(p + np.array([sx * 0.45, 0, -0.1]))
            d1 = _n(np.array([sx * 0.35, 0.3, 1.0]))
            d2 = _n(np.array([sx * 0.45 + 0.3 * (1 if i % 3 else -1), 1.0, 0.75]))
            mid = base + d1 * L * 0.55 * S
            f.add(Cone(base, mid, 0.46 * S, fp(0.33, 0.42)), k=0.08)
            f.add(Cone(mid, mid + d2 * L * 0.5 * S, fp(0.33, 0.42), rf(0.12)), k=0.03)
    # zigzag lightning tail, broad at the root, and forked bolts crackling off the body
    tl0 = B(hp + np.array([0, 1.3, 0.4]))
    tpts = _bolt(f, tl0, tl0 + np.array([0.8, 2.4, 6.0]), 5, 0.55, rng, 1.3, 0.3, nrm=np.array([1.0, -0.3, 0]), forks=3)
    f.add(Ellipsoid(tl0, (0.9, 0.9, 0.9)), k=0.4)  # tail root
    HEAD_TOP = float(max(HEAD_TOP + H, max(q[2] for q in tpts) + 0.9) - H)
    for (a, b, nm) in ((B(ch + np.array([1.5, 0, 0.8])), B(ch + np.array([4.0, -0.6, 2.4])), (0, 1, 0)),
                       (B(ch + np.array([-1.5, 0, 0.6])), B(ch + np.array([-3.8, -0.2, 2.0])), (0, 1, 0)),
                       (B(hp + np.array([1.4, 0.4, 0.4])), B(hp + np.array([3.6, 1.2, -1.6])), (0, 1, 0.2)),
                       (B(sp[len(sp) // 2] + np.array([-0.5, 0, 0])), B(sp[len(sp) // 2] + np.array([-1.8, 0.5, 2.6])), (0, 1, 0))):
        _bolt(f, a, b, 4, 0.3, rng, fp(0.5, 0.6), fp(0.26, 0.4), nrm=np.array(nm, float), forks=2)
    # ---- scorched ground with ember clusters seated in the ground
    for j in range(6):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(5.8, 9.5)
        c = np.array([r * math.cos(a), r * math.sin(a), H])
        f.add(Ellipsoid(c, (1.2, 0.9, 0.22), rot_matrix(0, 0, math.degrees(a))), k=0.15)  # ash patch
        for k_ in range(3):
            q = c + np.array([rng.uniform(-0.6, 0.6), rng.uniform(-0.45, 0.45), 0.15])
            f.add(Sphere(q, rng.uniform(0.32, 0.42)), k=0.1)  # ember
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
        big = [p for p in parts if p.volume() > 1.0 or p.bounding_box()[2] < H + 0.05]  # keep the ash and embers on the ground
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the lightning tail or the ears, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/raiju.py",
#  "items": [
#   {"id": "detail:raiju", "name": "Raiju", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/raiju.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["forest"],
#     "features": ["bristling fur", "lightning body", "split stump", "zigzag tail"],
#     "origin": ["japanese"],
#     "pose": ["crouched snarling on a lightning-split stump"],
#     "race": ["raiju"],
#     "role": ["storm beast"]}}
#  ]}
# ///
