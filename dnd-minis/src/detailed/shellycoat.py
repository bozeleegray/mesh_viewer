"""Shellycoat, Small, 25 mm base: the bogle of the burns and rivers of Scottish folklore, known also on the
Northumbrian side of the Border, a stream spirit that wears a coat of shells that clatter as it moves. It
was said to cry out from the water like a drowning man, so that travellers searched the bank in the dark
and wandered off the road after it, and then it laughed at them. Here it stands knee-deep in a burn,
hunched under its coat of shells, one hand cupped to its mouth to call and the other beckoning.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) at a lean, long-armed bogle's
proportions, stooped forward and turned a little to its right.
- Head: a long, gaunt face with a long drooping nose, large round eyes under a heavy brow, hollow cheeks,
  the mouth open wide to call, a pointed chin; strands of lank river weed for hair hang from under the hood.
- The coat: a hooded cape over its back and shoulders, falling past its knees, open at the front over a
  thin, ribbed chest, covered in overlapping scallop and cockle shells (`_Scallop`: a domed fan with radial
  ribs and hinge ears, backed solid into the coat), tilted so their lips stand proud like scales; limpets on the crown of the hood; strings of
  mussel shells hang rattling from the hem and the elbows.
- Hands: the Ghoul's long, bony hands; the right one cupped beside its open mouth, the left held out low
  with the fingers curled, beckoning.
- Legs: thin shanks disappearing into the water, ripple rings round them.

Base (rocky): a burn runs across the base, its surface rippled, with a wake curling round the bogle's legs;
pebbles and a mossy boulder on the banks, rushes on the far bank, a flat stepping stone, and on the near
bank the lantern a traveller dropped while looking for the drowning man.

FDM: thicker shells, mussels, cords, weed strands and lantern bail; shell ribs are coarser.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube, spline

META = {"name": "Shellycoat", "diam": 25.0, "size": "S", "height": 21.0, "color": (150, 138, 118)}
TAGS = {"category": "monster", "race": "shellycoat", "creature_type": "fey", "role": "trickster",
        "weapons": ["claws"], "gear": ["coat of shells", "hood"], "armor": "scale",
        "features": ["coat of shells", "scallop shells", "mussel shells", "limpets", "long nose", "river weed hair",
                     "long fingers", "burn", "dropped lantern"],
        "pose": "knee-deep in a burn, one hand cupped to its mouth calling, the other beckoning"}
HEAD_TOP = None


class _Scallop(Func):
    """Scallop or cockle shell at c: a domed fan in the plane (u, v) with outward normal n. The hinge is at the
    top (-v), the lip at +v; a half-width a, half-length b, half-thickness t, a dome of height `dome` and
    `ribs` radial ribs raised `rib` above the outer face, fanning from the hinge; two small ears at the hinge."""

    def __init__(self, c, u, v, n, a, b, t, dome, ribs, rib):
        c, u, v, n = (np.asarray(q, float) for q in (c, u, v, n))
        r = min(a, b)

        def fn(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            uu = px * u[0] + py * u[1] + pz * u[2]
            vv = px * v[0] + py * v[1] + pz * v[2]
            ww = px * n[0] + py * n[1] + pz * n[2]
            q = (uu / a) ** 2 + (vv / b) ** 2
            # fan outline: narrowing toward the hinge
            wid = a * np.clip(0.55 + 0.45 * (vv + b) / (1.3 * b), 0.5, 1.0)
            e = (np.sqrt((uu / wid) ** 2 + (vv / b) ** 2) - 1.0) * r * 0.8
            wc = ww - dome * np.clip(1.0 - q, 0.0, 1.0)
            phi = np.arctan2(uu, vv + b * 1.05)
            fall = np.clip((vv + b) / (0.6 * b), 0.0, 1.0)  # the ribs fade out at the hinge
            outer = wc - t - rib * fall * (0.5 + 0.5 * np.cos(phi * ribs))
            inner = -wc - t - 0.6  # solid behind: the shell is backed down into the coat, no free-standing lip
            plate = np.maximum(e, np.maximum(outer, inner))
            # ears at the hinge
            ear = np.maximum(np.maximum(np.abs(uu) - a * 0.5, np.abs(vv + b * 0.8) - b * 0.3), np.abs(ww - dome * 0.1) - t)
            return np.minimum(plate, ear)
        m = max(a, b) + t + dome + rib + 0.3
        super().__init__(fn, c - m, c + m)


def _gradient(f, p, e=0.12):
    """Outward normal of the field at p, by central differences."""
    p = np.asarray(p, float)
    pts = np.array([p + d for d in (np.eye(3) * e)] + [p - d for d in (np.eye(3) * e)])
    v = f.sample(pts)
    g = np.array([v[0] - v[3], v[1] - v[4], v[2] - v[5]])
    n = np.linalg.norm(g)
    return g / n if n > 1e-9 else None


def _mussel(f, c, d, L, fp, rf):
    """A mussel shell hanging along d: a long, slightly curved, keeled ellipsoid."""
    d = _n(d)
    side = _n(np.cross(d, (0.3, 0.7, 0.2)))
    nn = np.cross(d, side)
    M = np.stack([side, d, nn], 1)
    f.add(Ellipsoid(c, np.array([fp(0.42, 0.6) * L / 1.6, L / 2, fp(0.4, 0.55) * L / 1.6]), M), k=0.06)
    f.add(Cone(c - d * L * 0.35 + nn * 0.12, c + d * L * 0.35 + nn * 0.18, rf(0.14), rf(0.12)), k=0.06)  # keel


def build(seed=1707):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    h = config.vox(fp(0.105, 0.105))
    W = H + 1.0  # water surface
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    nz = Noise3(0.7, seed)
    S = 0.74
    pose = {"scale": S, "pelvis": (0.4, 1.4, Z(9.0)), "pelvis_rot": (14, 0, -12), "chest_rot": (24, 0, -6),
            "head_rot": (-30, 0, 4), "span_mul": 0.86, "head_scale": 1.12, "arm_mul": 1.3, "leg_mul": 1.05,
            "ankle": {-1: (-1.8, 2.2, Z(1.0)), 1: (2.4, 0.0, Z(1.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.3), 1: (0.7, -1.0, 0.3)},
            "hand": {-1: (-2.6, -4.6, Z(15.0)), 1: (5.6, -5.4, Z(9.4))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.8), 1: (1.0, 0.4, -0.5)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(21.0)), h)
    ops = torso_ops(J, belly=-0.4, chest_mul=0.86)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.78, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.7)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    skin = Noise3(1.1, seed + 1)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.035 * skin(Xb, Yb, Zb)).astype(np.float32)
    chest, pel = J["chest"], J["pelvis"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    Pc = lambda q: chest + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    # ---- thin, ribbed chest showing where the coat is open
    for z in (-1.6, -0.8, 0.0):
        for sg in (-1, 1):
            arc = [Pc((sg * math.sin(t) * 2.5, -math.cos(t) * 1.85, z - 0.25 * abs(math.sin(t)))) for t in np.linspace(0.25, 1.0, 4)]
            f.sub(Tube(arc, [0.18 * s] * 4), k=0.08)
    # ---- head: long gaunt face, drooping nose, big eyes, mouth open to call
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    # ---- the coat: a hooded cape over the back and shoulders, falling past the knees, open at the front
    hem_z = Z(4.6)
    cape = OpList()
    cape.add(Ellipsoid(Pc((0, 1.3, 0.3)), np.array([3.3, 2.2, 2.7]) * s, Rc), k=0.4)  # shoulders and back
    for sx in (-1, 1):
        cape.add(Ellipsoid(J[("sh", sx)] + upc * 0.2 * s - fwd_c * 0.3 * s, np.array([1.5, 1.4, 1.2]) * s, Rc), k=0.5)  # shoulder capes
    hood_c = P((0, 0.5, 0.6))
    cape.add(Ellipsoid(hood_c, np.array([2.45, 2.55, 2.45]) * hs, Rh), k=0.5)  # hood
    cape.add(Cone(P((0, 1.8, 1.9)), P((0.4, 3.2, 2.6)), 0.9 * hs, rf(0.35)), k=0.4)  # hood point drooping back
    back = Rp @ np.array([0, 1.0, 0])
    for j in range(9):  # the skirts of the coat, flaring to the hem round the back and sides
        a = math.radians(-160 + 140 * j / 8)
        d = Rp @ np.array([math.cos(a), -math.sin(a) * 0.9, 0])
        top = pel + d * 1.6 * s + np.array([0, 0, 2.6])
        bot = np.array([pel[0], pel[1], hem_z]) + d * (2.9 + 0.3 * rng.uniform()) + np.array([0, 0, rng.uniform(-0.3, 0.3)])
        cape.add(Cone(top, bot, 1.3, 0.95), k=0.6)
    cape.add(Ellipsoid(Pc((0, 1.2, -2.2)), np.array([3.0, 1.9, 3.2]) * s, Rc), k=0.6)  # back fill
    for op, q, k in cape.ops:
        f.apply(q, op, k)
    f.sub(E((0, -1.5, -0.4), (1.75, 1.7, 2.1)), k=0.2)  # open face of the hood
    f.add(Cone(J["neck"] - upc * 0.4, C - up_h * 0.8 * hs, 0.9 * s, 0.85 * s), k=0.3)  # thin neck
    f.add(E((0, 0.3, 0.4), (1.85, 2.0, 1.9)), k=0.2)  # cranium
    f.add(E((0, -1.0, -1.3), (1.3, 1.25, 1.35)), k=0.45)  # long jaw
    f.add(E((0, -1.5, -2.35), (0.5, 0.55, 0.45)), k=0.3)  # pointed chin
    f.add(E((0, -1.9, 0.55), (1.35, 0.45, 0.32)), k=0.2)  # heavy brow
    nose = [P((0, -2.1, 0.3)), P((0, -3.0, -0.2)), P((0, -3.5, -0.9)), P((0, -3.4, -1.35))]
    f.add(Tube(nose, [0.42 * hs, 0.38 * hs, 0.36 * hs, 0.32 * hs]), k=0.15)  # long drooping nose
    f.add(Sphere(P((0, -3.35, -1.3)), 0.4 * hs), k=0.1)
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.75, -2.05, 0.05)), 0.5 * hs), k=0.08)  # eye sockets
        f.add(Sphere(P((sx * 0.75, -1.85, 0.05)), 0.42 * hs), k=0.04)  # large round eyes
        f.sub(Sphere(P((sx * 0.78, -2.25, 0.08)), rf(0.13 * hs)), k=0.02)  # pupils
        f.sub(Sphere(P((sx * 1.25, -1.6, -1.0)), 0.48 * hs), k=0.2)  # hollow cheeks
        f.add(Cone(P((sx * 1.6, 0.1, 0.1)), P((sx * 3.0, 0.9, 0.8)), 0.55 * hs, rf(0.2)), k=0.15)  # pointed ears
    f.sub(E((0, -2.05, -1.75), (0.62, 0.6, 0.55)), k=0.1)  # mouth open wide, calling
    for sx in (-0.4, 0.0, 0.4):  # a few peg teeth
        b = P((sx, -2.25, -1.3))
        f.add(Cone(b, b - up_h * 0.3 * hs, rf(0.12 * hs), rf(0.08)), k=0.03)
    # ---- shells over the coat: rows from the hem up, lips proud like scales
    t_sh = fp(0.48, 0.68)
    rib = fp(0.1, 0.14)
    shells = []
    axis_lo, axis_hi = np.array([pel[0], pel[1], hem_z + 0.4]), Pc((0, 0.3, 2.0))
    rows = 9
    for i in range(rows):
        tt = i / (rows - 1)
        ctr = axis_lo + (axis_hi - axis_lo) * tt
        n_ang = 15 - int(4 * tt)
        for j in range(n_ang):
            a = math.radians(-195 + 210 * (j + 0.5 * (i % 2)) / (n_ang - 0.5)) + rng.uniform(-0.08, 0.08)
            d = Rp @ np.array([math.cos(a), -math.sin(a), 0.0])
            if np.dot(d, back) < -0.55:  # leave the front opening bare
                continue
            p = f.surface_point(ctr, d + np.array([0, 0, 0.15]), t_max=8.0)
            if p is None:
                continue
            shells.append((p, 1.0 - 0.25 * tt))
    for j in range(22):  # the hood: two rings round its back and crown
        a = 2 * math.pi * (j % 12) / 12 + (0.26 if j >= 12 else 0.0)
        lift = 0.2 if j < 12 else 1.1
        d = Rh @ np.array([math.cos(a), 0.7 + math.sin(a) * 0.5, lift + 0.3 * math.sin(a)])
        p = f.surface_point(hood_c, d, t_max=6.0)
        if p is not None and np.dot(_n(p - hood_c), fwd_h) < 0.1:
            shells.append((p, 0.75))
    for sx in (-1, 1):
        for t in (0.15, 0.45):
            q = J[("sh", sx)] + (J[("elbow", sx)] - J[("sh", sx)]) * t
            for a in (0, 2.1, 4.2):
                d = _n(np.cross(J[("elbow", sx)] - J[("sh", sx)], (math.cos(a), math.sin(a), 0.3)))
                p = f.surface_point(q, d, t_max=4.0)
                if p is not None:
                    shells.append((p, 0.62))
    sh_ops = []
    for p, sc in shells:
        nrm = _gradient(f, p)
        if nrm is None:
            continue
        down = np.array([0, 0, -1.0]) - nrm * (-nrm[2])
        if np.linalg.norm(down) < 0.2:
            down = np.cross(nrm, (1.0, 0, 0))
        down = _n(down)
        th = math.radians(24)
        v = down * math.cos(th) + nrm * math.sin(th)
        n2 = nrm * math.cos(th) - down * math.sin(th)
        u = _n(np.cross(v, n2))
        a_ = rng.uniform(1.0, 1.25) * sc
        kind = rng.uniform()
        ribs = 7 if kind < 0.6 else 9  # scallop or cockle
        c = p + n2 * (t_sh * 0.5) + v * 0.15
        sh_ops.append(("add", _Scallop(c, u, v, n2, a_, a_ * 0.95, t_sh, fp(0.3, 0.25) * sc, fp(ribs, 6), rib), 0.04))
    f.apply_ops(sh_ops)
    # limpets on the crown of the hood
    for q in ((0.0, 0.2, 2.35), (0.9, 0.7, 2.0), (-0.9, 0.9, 2.0), (0.2, 1.4, 1.95)):
        p = f.surface_point(hood_c, P(q) - hood_c, t_max=6.0)
        if p is not None:
            nrm = _gradient(f, p)
            if nrm is not None:
                f.add(Cone(p - nrm * 0.1, p + nrm * 0.45, 0.7, rf(0.22)), k=0.08)
    # ---- river-weed hair hanging from under the hood
    for j in range(7):
        a = math.radians(-50 + 100 * j / 6)
        r0 = P((math.sin(a) * 1.7, -0.4 + abs(math.sin(a)) * 0.6, 1.0))
        dn = -up_h * (2.4 + rng.uniform(0, 1.2)) + Rh @ np.array([math.sin(a) * 0.6, 0.3, 0])
        Q = spline([r0, r0 + dn * 0.5 + fwd_h * 0.15, r0 + dn], 3)
        f.add(Displace(Tube(Q, list(np.linspace(fp(0.3, 0.5), rf(fp(0.2, 0.42)), len(Q)))),
                       lambda X, Y, Z: 0.04 * nz(X * 3, Y * 3, Z * 3), 0.05), k=0.12)
    # ---- strings of mussels hanging from the hem and the elbows
    hangs = []
    for j in range(6):
        a = math.radians(-170 + 160 * j / 5)
        d = Rp @ np.array([math.cos(a), -math.sin(a) * 0.9, 0])
        q = np.array([pel[0], pel[1], hem_z + 0.6]) + d * 3.0
        p = f.surface_point(np.array([pel[0], pel[1], hem_z + 0.6]), d, t_max=6.0)
        if p is not None:
            hangs.append((p - d * 0.2, d, 1))
    for sx in (-1, 1):
        el = J[("elbow", sx)]
        hangs.append((el + np.array([0, 0.3, -0.5]), np.array([sx * 0.4, 0.3, 0]), 2))
    r_cord = config.r_haft(fp(0.25, 0.5))
    for p0, d, nm in hangs:
        d = _n(d)
        p1 = p0 + d * 0.6 + np.array([0, 0, -1.0])
        f.add(Cone(p0, p1, r_cord, r_cord), k=0.05)
        for m in range(nm):
            c = p0 + (p1 - p0) * (0.45 + 0.55 * m / max(1, nm - 1)) + d * 0.35 * (1 if m % 2 else -1)
            _mussel(f, c, _n((p1 - p0) + d * 0.6 * (1 if m % 2 else -1)), 1.4, fp, rf)
    # ---- hands: right cupped beside its open mouth, left held out low, beckoning
    for sx, palm, curl, spread in ((-1, np.array([0.8, -0.2, 0.2]), 48.0, 6.0), (1, np.array([0.0, 0.2, 1.0]), 62.0, 12.0)):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], J[("hand", sx)] - J[("elbow", sx)], palm, s=0.66, spread=spread, curl=curl, talon=0.7)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # thin feet under the water
    for sx in (-1, 1):
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        f.add(Ellipsoid(an + tf * 0.8 - np.array([0, 0, 0.4]), (0.7, 1.4, 0.5)), k=0.3)
    HEAD_TOP = float(f.surface_point(hood_c, (0, 0, 1.0), t_max=8.0)[2] - H)
    # ---- clip to the base
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- the burn: a rippled stream across the base, banks, stones, rushes and the dropped lantern
    gops = []
    water = Noise3(0.9, seed + 9)
    stone = crust_fn(seed + 2, amp=0.15, crack=0.06, cell=1.2)

    def burn(X, Y, Z):
        yc = 1.2 + 0.18 * X  # the burn's centre line, running across the base
        hw = 5.4 + 0.6 * np.sin(X * 0.35)
        top = W + 0.08 * water(X, Y, Z) + 0.06 * np.sin(X * 2.2 + Y * 1.4)
        return np.maximum(np.abs(Y - yc) - hw, np.maximum(Z - top, (H - 0.4) - Z))
    gops.append(("add", Func(burn, np.array([-R_top, -R_top, H - 0.5]), np.array([R_top, R_top, W + 0.4])), 0.4))
    for sx in (-1, 1):  # ripple rings round the legs, the wake trailing downstream (+x)
        an = J[("ankle", sx)]
        for j, rr in enumerate((1.4, 2.1)):
            gops.append(("add", Torus(np.array([an[0] + 0.3 * j, an[1], W + 0.1]), (0, 0, 1.0), rr, rf(0.2)), 0.04))
    for j in range(3):  # ripples running downstream
        gops.append(("add", Torus(np.array([5.5 + 1.2 * j, 2.4, W + 0.1]), (0.2, 0, 1.0), 0.9 + 0.4 * j, rf(0.18)), 0.03))
    # far bank (+y): rushes and a mossy boulder; near bank (-y): pebbles and the lantern
    gops.append(("add", Displace(Ellipsoid((-6.8, 8.4, H + 0.9), (2.4, 1.8, 1.7)), stone, 0.25), 0.3))
    for c in ((-3.2, 9.6), (-1.6, 10.0), (4.6, 9.0), (6.2, 8.2), (2.8, 10.2)):
        b = np.array([c[0], c[1], H])
        for _ in range(3):
            tip = b + np.array([rng.uniform(-0.8, 0.8), rng.uniform(-0.4, 0.8), rng.uniform(3.5, 5.5)])
            gops.append(("add", Cone(b, tip, fp(0.3, 0.5), rf(0.2)), 0.05))
    gops.append(("add", Displace(Ellipsoid((-6.8, 0.6, W - 0.2), (1.8, 1.4, 0.55)), stone, 0.15), 0.2))  # stepping stone
    for c, r in (((3.4, -8.8), 0.7), ((-2.0, -9.6), 0.55), ((7.6, -5.4), 0.8), ((-8.6, -4.0), 0.75), ((0.6, -10.4), 0.5)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.2), (r * 1.2, r, r * 0.7)), stone, 0.1), 0.15))
    # the dropped lantern, lying on its side on the near bank
    lc = np.array([-4.6, -7.4, H + 1.1])
    la = _n(np.array([1.0, 0.35, 0.0]))
    gops.append(("add", Cone(lc - la * 1.2, lc + la * 1.0, 1.05, 1.05), 0.05))  # body
    gops.append(("add", Cone(lc - la * 1.6, lc - la * 1.1, 1.25, 1.25), 0.05))  # base
    gops.append(("add", Cone(lc + la * 1.0, lc + la * 2.2, 1.2, 0.35), 0.05))  # cap
    for a in range(4):  # frame bars round the glass
        ang = math.pi / 4 + a * math.pi / 2
        side = _n(np.cross(la, (0, 0, 1.0)))
        up = np.cross(side, la)
        off = (side * math.cos(ang) + up * math.sin(ang)) * 1.1
        gops.append(("add", Cone(lc - la * 1.2 + off, lc + la * 1.0 + off, rf(0.24), rf(0.24)), 0.03))
    gops.append(("add", Torus(lc + la * 2.5, np.cross(la, (0, 0, 1.0)), 0.7, config.r_haft(fp(0.2, 0.5))), 0.03))  # bail
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zgg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zgg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the hood above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shellycoat.py",
#  "items": [
#   {"id": "detail:shellycoat", "name": "Shellycoat", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/shellycoat.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills", "water"],
#     "features": ["burn", "coat of shells", "dropped lantern", "limpets", "long fingers", "long nose", "mussel shells", "river weed hair", "scallop shells"],
#     "gear": ["coat of shells", "hood"],
#     "origin": ["britannic", "scottish"],
#     "pose": ["knee-deep in a burn, one hand cupped to its mouth calling, the other beckoning"],
#     "race": ["shellycoat"],
#     "role": ["trickster"],
#     "weapons": ["claws"]}}
#  ]}
# ///
