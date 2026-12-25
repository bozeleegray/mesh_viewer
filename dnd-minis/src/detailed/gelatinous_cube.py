"""Gelatinous Cube (new monster), Large, 50 mm base. A ten-foot cube of transparent jelly sliding
down a dungeon corridor; on a solid print the transparency is told by what it has swallowed, which
shows where it breaks the faces.

Body: a cube about 33 mm on a side with softly rounded edges and a smooth, slightly domed top. Its faces wobble:
a bulge at the lower third and a few broad sag lobes on each (`Sag`), over a slumped foot. Wide, low blisters of
trapped air, singly and in clusters, two burst craters on top, and a dozen slime rivulets of uneven length, each one
smooth tapering tube that swells into its drop (`_drip`).

Engulfed, the jelly drawn up round each in a raised lip (`_ring`) or a concave flare (`_cusp`): a human skull in the
front face; a longsword driven in from the top and a dead torch; a goblin's round shield and a dagger in the left
face; a great helm in the back face; a femur, and a spine and ribs dimly raising the skin of the right face, their
lowest ribs breaking it; coins.

Base: flagstone (a dungeon corridor), a slime sheet with a beaded edge round the cube and a dissolving boot in it, and
behind the cube a pitted channel etched into the stones with strings of slime in it. Engraved HP 84 (SRD 5.1
Gelatinous Cube).

Scale: a ten-foot cube is two squares, 50.8 mm, on the 1 in grid. This one is under-scale on purpose: 33 mm leaves
room for the slime and the protruding items inside the round 50 mm base that the other Large monsters use. At 34 mm
above the base it still tops a 28-32 mm figure. A full-size cube would need a 2x2 square base, which the kit does not have.

Conventions: millimetres, Z up, the cube advances toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.arms import longsword
from detailed.canine import _n
from detailed.goblin_boss import shield_ops
from detailed.imp import _Cyl
from detailed.parts import bone_ops, skull_ops
from detailed.undead import HardUnion, RoundCone, Tube

META = {"name": "Gelatinous Cube", "diam": 50.0, "size": "L", "height": 38.0, "color": (150, 178, 160)}
TAGS = {"category": "monster", "race": "gelatinous cube", "creature_type": "ooze", "role": "monster",
        "weapons": ["sword"], "gear": ["skull", "shield", "helmet", "dagger", "torch", "femur", "ribs", "coins", "boot"], "armor": "none",
        "features": ["engulfed items", "drips", "bubbles", "slime puddle", "acid-etched trail"], "pose": "sliding"}
HALF = 16.5  # half side of the cube
TOP = None
FACES = {"front": (0, -1), "back": (0, 1), "left": (1, 0), "right": (-1, 0)}  # outward normals of the side faces


class Sag:
    """Wobbling jelly: displacement of the side faces only. A bulge peaks at the lower third and dies out
    toward the corners; on it hang a few broad sag lobes per face, (face, u, z, su, sz, amp), each drawn out
    above its centre and turned under more steeply below, as a slumping gel hangs."""

    def __init__(self, z0, a, lobes, bulge=1.1):
        self.z0, self.a, self.lobes, self.bulge = z0, a, lobes, bulge

    def __call__(self, X, Y, Z):
        a = self.a
        out = 0.0
        for name, (nx, ny) in FACES.items():
            s = X * nx + Y * ny  # distance out along the face normal
            u = X * -ny + Y * nx  # along the face
            on = np.clip((s - 0.55 * a) / (0.35 * a), 0.0, 1.0)
            on = on * on * (3 - 2 * on) * np.clip(1.0 - (u / (a + 1.5)) ** 4, 0.0, 1.0)
            v = self.bulge * np.exp(-((Z - self.z0 - 0.62 * a) / (0.62 * a)) ** 2)
            for face, uc, zc, su, sz, amp in self.lobes:
                if face == name:
                    dz = Z - self.z0 - zc
                    v = v + amp * np.exp(-((u - uc) / su) ** 2 - (dz / np.where(dz > 0, sz, 0.55 * sz)) ** 2)
            out = out + on * v
        return -out


def _ring(f, c, nrm, ru, rv, up=(0, 0, 1.0), r=0.55, k=1.0, n=32, lift=0.0, mound=True):
    """Raised meniscus: the jelly drawn up round an engulfed item, on an ellipse of half axes ru (across) and rv
    (along up) about the axis through c: a low mound, then an uneven lip on it that hugs the item."""
    nrm = _n(nrm)
    v = _n(np.asarray(up, float) - nrm * (np.asarray(up, float) @ nrm))
    u = np.cross(v, nrm)
    pts, rs = [], []
    for t in np.linspace(0, 2 * math.pi, n, endpoint=False):
        w = 1.0 + 0.05 * math.sin(3 * t + ru) + 0.03 * math.sin(5 * t + 2 * rv)
        q = f.surface_point(np.asarray(c, float) - nrm * 5.0 + w * (u * ru * math.cos(t) + v * rv * math.sin(t)), nrm, t_max=14.0)
        if q is not None:
            pts.append(q + nrm * lift)
            rs.append(r * (1.0 + 0.22 * math.sin(2 * t + 3 * ru) + 0.12 * math.sin(3 * t)))
    if len(pts) > 3:
        if mound:
            m = np.mean(pts, axis=0)
            f.add(Ellipsoid(m - nrm * 0.4, (ru * 1.3, rv * 1.3, 0.9), np.stack([u, v, nrm], 1)), k=2.0)
        f.add(Tube(pts + pts[:1], rs + rs[:1]), k=k)


def _cusp(f, p, ax, nrm, r0, r1, L, k=0.8):
    """Jelly drawn up a blade or haft standing at p along ax: a concave flare, radius r0 where it leaves the
    surface (normal nrm) falling off to r1 at height L. Its sections stay parallel to the surface, so a leaning
    blade gets an even foot."""
    p, nrm = np.asarray(p, float), _n(nrm)
    ax = np.asarray(ax, float) / float(np.asarray(ax, float) @ nrm)  # one unit of height along the normal
    lam = 0.3 * L

    def fn(X, Y, Z):
        px, py, pz = X - p[0], Y - p[1], Z - p[2]
        z = px * nrm[0] + py * nrm[1] + pz * nrm[2]
        zc = np.clip(z, -1.2, L)
        qx, qy, qz = px - ax[0] * zc - nrm[0] * (z - zc), py - ax[1] * zc - nrm[1] * (z - zc), pz - ax[2] * zc - nrm[2] * (z - zc)
        rad = np.sqrt(qx * qx + qy * qy + qz * qz)
        e = (r0 - r1) * np.exp(-np.clip(z + 0.3, 0.0, None) / lam)
        return np.maximum((rad - r1 - e) / np.sqrt(1.0 + (e / lam) ** 2), np.maximum(z - L, -1.2 - z))
    m = np.full(3, r0 + 1.6 * L + 1.2)
    f.add(Func(fn, p - m, p + m), k=k)


def _on(f, face, u, z, a):
    """Point of the jelly surface on a side face at lateral u and height z, and the face normal."""
    nx, ny = FACES[face]
    nrm = np.array([nx, ny, 0.0])
    return f.surface_point(np.array([-ny * u, nx * u, z]), nrm, t_max=a + 8.0), nrm


def _drip(f, face, u, L, r, a, ztop, wander=0.5, seed=0):
    """One slime rivulet: a single smooth tapering tube from the rounded top edge down a face, thinning along its
    run and swelling into a hanging drop."""
    pts = []
    for t in np.linspace(0, 1, 70):
        p, nrm = _on(f, face, u + wander * math.sin(2.6 * t + seed) * t, ztop - L * t, a)
        if p is not None:
            pts.append(p)
    P = np.array(pts)
    for _ in range(12):  # iron out voxel steps
        P[1:-1] = (P[:-2] + 2 * P[1:-1] + P[2:]) / 4
    t = np.linspace(0, 1, len(P))
    drop = np.exp(-((t - 0.95) * L / (1.9 * r)) ** 2)
    rs = r * (1.25 * (1 - t) ** 3 + 0.72 + 0.85 * drop)
    sink = r * (0.3 + 1.1 * np.exp(-(t * L / 1.8) ** 2) - 0.35 * drop)  # rises out of the edge, hangs clear at the drop
    P = P - np.array(nrm) * sink[:, None]
    f.add(Tube(P, list(rs), exact=True), k=0.35)


def _slime(T, a, seed):
    """Slime sheet round the foot of the cube, (X, Y) -> thickness above the floor plane T: an irregular rounded
    square, longer ahead (-Y), its edge standing up in a bead as surface tension holds it."""
    def fn(X, Y, Z):
        th = np.arctan2(Y, X)
        r = np.sqrt(X * X + Y * Y) + 1e-6
        c, s = np.abs(np.cos(th)), np.abs(np.sin(th))
        sq = (a + 4.2) / (c ** 5 + s ** 5) ** 0.2
        R = np.minimum(sq, 22.6)
        R = R + 1.1 * np.sin(3 * th + 0.6) * (R < 21.5) + 0.6 * np.sin(7 * th + 1.9) + 0.35 * np.sin(13 * th + seed)
        R = R + 1.9 * np.exp(-((th + 1.95) / 0.16) ** 2) + 1.5 * np.exp(-((th + 1.15) / 0.13) ** 2)  # runs ahead
        R = np.minimum(R, 23.2)
        w = np.clip((9.6 - np.abs(X)) / 1.6, 0.0, 1.0) * (Y > 0)  # drawn back from the etched trail
        R = R * (1 - w) + w * np.minimum(R, (a + 2.0) / np.maximum(s, 0.5))
        e = R - r  # inside the edge
        top = 0.42 + 0.42 * np.exp(-((e - 0.75) / 0.6) ** 2)
        d = np.maximum(Z - T - top, -e)
        q = np.maximum(Z - T - top + 0.4, 0.0), np.maximum(0.4 - e, 0.0)  # rounded lip
        return np.maximum(d * 0.7, np.sqrt(q[0] ** 2 + q[1] ** 2) - 0.4)
    return Func(fn, (-23.6, -23.6, T - 1.4), (23.6, 23.6, T + 1.2))


def _etch(H, a, seed):
    """Channel eaten into the flagstones behind the cube (+Y), its floor pitted, its sides ragged."""
    n = Noise3(1.7, seed)
    n2 = Noise3(4.5, seed + 1)

    def fn(X, Y, Z):
        zf = np.zeros_like(X + Y + Z) + H
        w = 8.6 + 1.3 * n2(X * 0 + 3.0 * np.sign(X), Y, zf * 0) + 0.8 * n(X * 0 + np.sign(X), Y, zf * 0)
        floor = H - 0.62 + 0.18 * n(X, Y, zf)
        return np.maximum(np.maximum(np.abs(X) - w + 0.6 * (H - Z), floor - Z), np.maximum(a - 2.0 - Y, np.sqrt(X * X + Y * Y) - 22.7 - 0.5 * n(X, Y, zf)))
    return Func(fn, (-12.0, a - 2.0, H - 0.9), (12.0, 26.0, H + 1.2))


def _helmet(f, c, ax, fwd):
    """Great helm: a flat-topped barrel along ax, a riveted cross of iron bands over its face (toward fwd), an eye
    slit either side of the nasal and breaths punched below."""
    ax = _n(ax)
    fwd = _n(np.asarray(fwd, float) - ax * (np.asarray(fwd, float) @ ax))
    sd = np.cross(ax, fwd)
    r, hz = 3.0, 3.1
    f.add(_Cyl(c, ax, r, hz, 0.45), k=0.0)
    f.add(RoundCone(c + ax * (hz - 1.4), c + ax * (hz + 0.1), r - 0.3, r - 1.4), k=0.3)  # crown
    P = lambda t, z, o=0.0: c + (sd * math.sin(t) + fwd * math.cos(t)) * (r + o) + ax * z  # noqa: E731
    bw = config.fdm_pick(0.5, 0.6)
    arc = np.linspace(-1.9, 1.9, 25)
    for sz in (-1, 1):  # sights: a slit each side of the nasal
        f.sub(Tube([P(sz * t, 0.95, 0.15) for t in np.linspace(0.3, 1.0, 7)], [config.fdm_pick(0.42, 0.5)] * 7), k=0.05)
    f.add(Tube([P(t, 0.0, -0.12) for t in arc], [bw] * 25), k=0.1)  # cross bar below the sights
    f.add(Tube([P(t, 1.95, -0.12) for t in arc], [bw] * 25), k=0.1)  # brow band
    f.add(Tube([P(t, -hz + 0.35, -0.05) for t in arc], [bw] * 25), k=0.1)  # rolled lower edge
    f.add(Cone(P(0, -hz + 0.4, -0.12), P(0, hz - 0.5, -0.12), bw * 1.15), k=0.1)  # nasal
    for t in (0.42, 0.72, 1.02):
        for z in (-0.95, -1.75):
            for sz in (-1, 1):
                f.sub(Sphere(P(sz * t, z, 0.1), config.fdm_pick(0.3, 0.36)), k=0.04)  # breaths


def _ribcage(f, a, zc):
    """Spine and ribs just under the skin of the right face (-X): vertebrae down a curve and five pairs of ribs
    curving away from it, sunk so only their backs lift the jelly; the lowest two ribs break the surface."""
    yc = lambda z: -4.5 + 0.9 * math.sin((z - zc) * 0.25)  # noqa: E731
    prims = []
    for z in np.arange(zc - 3.6, zc + 11.6, 1.45):
        p, nrm = _on(f, "right", -yc(z), z, a)
        if p is not None:
            prims.append(Ellipsoid(p - nrm * 0.15, (0.75, 0.95, 0.52)))
            prims.append(Cone(p, p + nrm * 0.2 + (0, 0, -0.35), 0.4))  # spinous process
    f.add(HardUnion(prims), k=0.35)
    for i in range(5):
        z0 = zc + 9.6 - 2.5 * i
        W = (4.6, 6.0, 6.6, 6.4, 5.4)[i]
        for sg in (-1, 1):
            pts, rs = [], []
            for t in np.linspace(0, 1, 13):
                y = yc(z0) + sg * W * math.sin(t * 1.45)
                p, nrm = _on(f, "right", -y, z0 + 0.7 * math.sin(math.pi * t) - 2.7 * t * t, a)
                if p is None:
                    continue
                sink = -0.12 + 0.55 * t ** 3 if i < 3 else -0.3
                pts.append(p - nrm * sink)
                rs.append(config.fdm_pick(0.5, 0.58) * (1 - 0.18 * t))
            f.add(Tube(pts, rs), k=0.45 if i < 3 else 0.2)


def _dagger(f, p, ax, flat):
    """Dagger sunk to a third of its blade at p, hilt out along ax."""
    ax = _n(ax)
    wd = _n(np.cross(ax, flat))
    nn = np.cross(wd, ax)
    M = np.stack([wd, nn, ax], 1)
    f.add(Box(p - ax * 0.6, (0.85, config.fdm_pick(0.36, 0.55), 3.2), 0.18, M), k=0.0)
    g = p + ax * 2.5
    f.add(Tube([g + wd * x + ax * 0.1 * x * x for x in np.linspace(-1.9, 1.9, 9)], [config.fdm_pick(0.42, 0.55)] * 9), k=0.08)
    f.add(Cone(g, g + ax * 2.6, 0.5, 0.55), k=0.08)
    if not config.FDM:
        for t in (0.8, 1.3, 1.8, 2.3):
            f.add(_Cyl(g + ax * t, ax, 0.66, 0.14, 0.12), k=0.06)
    f.add(Sphere(g + ax * 3.0, 0.85), k=0.12)


def _torch(f, p, ax, seed):
    """Dead torch: a wooden haft and a cloth-bound head with a charred, broken top."""
    ax = _n(ax)
    u = _n(np.cross(ax, (0.3, 1.0, 0)))
    v = np.cross(ax, u)
    f.add(Cone(p - ax * 4.0, p + ax * 3.4, 0.62, 0.72), k=0.0)
    f.add(RoundCone(p + ax * 2.7, p + ax * 5.6, 0.95, 1.45), k=0.25)
    for z0, tl in ((3.0, 0.25), (3.9, -0.22), (4.8, 0.2)):  # cloth turns
        rr = 1.0 + (z0 - 2.7) * 0.16
        f.add(Tube([p + ax * (z0 + tl * math.cos(t)) + rr * (u * math.cos(t) + v * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 25)],
                   [config.fdm_pick(0.34, 0.5)] * 25), k=0.12)
    rng = np.random.default_rng(seed)
    for t in np.linspace(0, 2 * math.pi, 5, endpoint=False):  # charred stubs
        q = p + ax * 5.9 + 0.7 * (u * math.cos(t) + v * math.sin(t))
        f.add(RoundCone(q, q + ax * rng.uniform(0.7, 1.5), 0.62, config.fdm_pick(0.35, 0.5)), k=0.15)


def build(seed=84):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.15)
    a = HALF
    zc = H + a + 0.4
    # ---- jelly body: rounded cube, slumped skirt onto the floor, then the sagging displacement of its faces
    body = [("add", Box((0, 0, zc), (a, a, a), 4.6), 0.0),
            ("add", Ellipsoid((0, 0, zc + a - 2.2), (a - 2.0, a - 2.0, 2.9)), 2.5),  # a smooth, slightly domed top
            ("add", Ellipsoid((0, 0, H + 0.3), (a + 1.6, a + 1.6, 2.4)), 3.2)]  # meniscus skirt
    ax = _n((0.35, 0.25, 1.0))
    tip = np.array([7.0, -1.5, zc + a - 13.0])
    body.append(("add", Sphere(tip + ax * 25.0, 0.3), 0.0))  # inside the grip: extends the grid over the hilt
    f = field_from_ops(body, h, pad=7.5)
    lobes = [("front", -7.5, 24.0, 6.0, 7.5, 1.16), ("front", 5.0, 18.0, 6.5, 8.5, 1.47), ("front", 10.0, 7.5, 5.0, 5.5, 0.93),
             ("front", -9.5, 8.5, 5.5, 6.0, 0.85),
             ("back", 6.0, 23.0, 6.5, 7.0, 1.32), ("back", -6.5, 17.0, 6.0, 8.5, 1.40), ("back", 9.5, 9.0, 5.0, 5.5, 0.85),
             ("left", -8.0, 21.0, 6.0, 8.0, 1.40), ("left", 8.0, 24.0, 5.5, 6.5, 1.08), ("left", 9.0, 9.0, 5.5, 6.0, 1.01),
             ("right", 9.0, 22.0, 5.5, 7.5, 1.24), ("right", -8.5, 20.0, 5.0, 8.0, 1.24), ("right", 0.0, 7.0, 7.5, 5.5, 0.85)]
    X, Y, Z = f.grid()
    f.d = (f.d + Sag(H, a, lobes)(X, Y, Z)).astype(np.float32)
    # ---- blisters: wide, low domes of trapped air, singly and in small clusters, and two burst craters on top
    for face, u, z, r in (("front", -10.5, 23.5, 1.7), ("front", -8.3, 22.1, 1.1), ("front", -10.4, 20.9, 0.9), ("front", 9.6, 16.5, 1.8),
                          ("left", -10.5, 26.0, 1.6), ("left", -8.2, 25.3, 1.0), ("left", -9.6, 23.6, 0.8), ("left", 10.5, 9.5, 1.9),
                          ("back", 9.5, 25.5, 1.8), ("back", 11.3, 23.4, 1.0), ("back", 8.6, 23.0, 1.1), ("back", -11.0, 9.0, 1.6),
                          ("right", -10.5, 27.0, 1.5), ("right", -11.6, 24.9, 0.9)):
        p, nrm = _on(f, face, u, H + z, a)
        if p is not None:
            f.add(Ellipsoid(p - nrm * 0.1, (r if not nrm[0] else 0.42 * r, r if not nrm[1] else 0.42 * r, r)), k=0.5)
    for (x, y, r) in ((-9.0, -8.5, 2.0), (-6.4, -10.2, 1.2), (-10.6, -5.9, 1.0), (10.5, 9.5, 1.7), (8.2, 11.4, 1.0), (1.0, 11.0, 1.3)):
        p = f.surface_point((x, y, zc), (0, 0, 1), t_max=a + 6)
        if p is not None:
            f.add(Ellipsoid(p - (0, 0, 0.1), (r, r, 0.42 * r)), k=0.5)
    for (x, y) in ((-1.5, -9.0), (3.0, 7.0)):
        p = f.surface_point((x, y, zc), (0, 0, 1), t_max=a + 6)
        if p is not None:
            _ring(f, p, (0, 0, 1), 1.35, 1.2, up=(0, 1, 0), r=0.42, k=0.6)
            f.sub(Ellipsoid(p + (0, 0, 0.25), (1.05, 0.95, 0.8)), k=0.2)
    # ---- slime rivulets, one smooth tube each
    for i, (face, u, L, r) in enumerate((("front", -13.0, 15.0, 0.75), ("front", -4.6, 7.5, 0.6), ("front", 3.0, 11.5, 0.85), ("front", 12.8, 20.0, 0.7),
                                         ("left", -13.2, 11.0, 0.7), ("left", -3.2, 6.5, 0.8), ("left", 12.8, 18.0, 0.75),
                                         ("back", -12.6, 17.0, 0.8), ("back", -7.0, 8.0, 0.6), ("back", 3.5, 12.5, 0.75),
                                         ("right", -13.0, 9.0, 0.65), ("right", 12.6, 14.0, 0.8))):
        _drip(f, face, u, L, r, a, zc + a - 1.3, seed=i)
    # ---- engulfed things, each half out of the jelly inside a raised meniscus
    skz = zc - 6.0
    p, nrm = _on(f, "front", -3.5, skz, a)
    sk = p + nrm * 0.6
    _ring(f, sk, nrm, 3.7, 3.8, r=0.55)
    helm_p, helm_n = _on(f, "back", -2.0, zc - 5.5, a)  # u runs toward -X on the back face
    helm_ax = _n(helm_n * 0.3 + np.array([0.32, 0, 0.9]))
    _ring(f, helm_p, helm_n, 3.3, 3.7, up=helm_ax, r=0.55)
    shp, shn = _on(f, "left", 2.5, zc - 4.0, a)
    _ring(f, shp, shn, 4.8, 4.8, r=0.55)
    dgp, dgn = _on(f, "left", -7.0, zc + 3.0, a)
    dga = _n(dgn + np.array([0, -0.2, 0.85]))
    _cusp(f, dgp, dga, dgn, 1.9, 0.8, 1.5)
    top_of = lambda x, y: f.surface_point((x, y, zc), (0, 0, 1), t_max=a + 6)  # noqa: E731
    tcp, tca = top_of(-7.5, 5.5), _n((-0.45, 0.3, 1.0))
    _cusp(f, tcp, tca, (0, 0, 1), 2.8, 0.75, 2.4)
    _ribcage(f, a, zc)
    # longsword driven in point first, a cone of jelly drawn up the blade
    sp = tip + ax * 13.0
    q = top_of(sp[0], sp[1])
    sp = tip + ax * ((q[2] - tip[2]) / ax[2])
    _cusp(f, sp, ax, (0, 0, 1), 3.0, 0.75, 3.4)
    longsword(f, tip, ax, (1.0, -0.6, 0.0), blade=22.0, grip=3.6)
    for op, prim, k in skull_ops(sk, yaw=14.0, pitch=-6.0, roll=-12.0, scale=1.75, jaw=True, decay_seed=seed):
        f.apply(prim, op, k)
    _helmet(f, helm_p + helm_n * 0.1, helm_ax, helm_n + np.array([-0.25, 0, 0]))
    sops, _M, _t = shield_ops(shp + shn * 0.95, (1.0, -0.12, 0.2), (0, 0.35, 1), R=4.2)
    for op, prim, k in sops:
        f.apply(prim, op, k)
    _dagger(f, dgp, dga, (0, 1.0, 0.3))
    _torch(f, tcp, tca, seed)
    # femur out of the right face, a collar of jelly round it
    b0, b1 = np.array([-a + 3.0, 7.5, zc - 9.5]), np.array([-a - 4.6, 4.5, zc - 6.5])
    bp = f.surface_point(b0, b1 - b0, t_max=8.0)
    if bp is not None:
        _cusp(f, bp, _n(b1 - b0), (-1, 0, 0), 2.3, 0.85, 1.6)
    for op, prim, k in bone_ops(b0, b1, r=0.8, knob=1.2):
        f.apply(prim, op, k)
    # coins stuck to the top and the faces
    ct = config.fdm_pick(0.32, 0.55)  # half thickness
    for (x, y, tx, ty) in ((-3.8, -4.6, 0.3, 0.1), (-5.6, -3.4, -0.1, 0.25), (10.5, -9.0, 0.1, -0.2), (-3.0, 12.6, 0.0, 0.3)):
        p = top_of(x, y)
        if p is not None:
            f.add(_Cyl(p + (0, 0, 0.12), _n((tx, ty, 1.0)), 1.05, ct, 0.08), k=0.12)
    for face, u, z in (("front", 8.0, zc - 10.0), ("front", 6.2, zc - 8.4), ("back", 9.0, zc - 11.0)):
        p, nrm = _on(f, face, u, z, a)
        if p is not None:
            f.add(_Cyl(p + nrm * 0.12, _n(nrm + np.array([0.15, 0, 0.3])), 1.05, ct, 0.08), k=0.12)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.8) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    t = f.surface_point((-1.0, 2.0, zc), (0, 0, 1), t_max=a + 6)
    TOP = float(t[2] - H) if t is not None else None
    m_body = f.to_manifold()
    # ---- floor: a beaded slime sheet with a dissolving boot, slime strings in the etched trail, coins
    T = H + 0.15
    gops = [("add", _slime(T, a, seed), 0.0)]
    boot = np.array([7.2, -a - 3.6, T + 0.75])
    Rb = rot_matrix(0, 0, 62)
    P = lambda q: boot + Rb @ np.asarray(q, float)  # noqa: E731
    gops += [("add", Ellipsoid(P((0, -1.5, 0.35)), (1.15, 1.9, 0.95), Rb), 0.0),  # vamp and toe
             ("add", Ellipsoid(P((0, 0.9, 0.45)), (1.05, 1.15, 1.0), Rb), 0.4),  # heel
             ("add", RoundCone(P((0, 0.8, 0.9)), P((0.5, 1.5, 3.0)), 1.05, 1.2), 0.4),  # slumped shaft
             ("add", _Cyl(P((0.55, 1.55, 3.3)), _n(Rb @ np.array([0.2, 0.3, 1.0])), 1.45, 0.42, 0.25), 0.15),  # turned-down cuff
             ("sub", RoundCone(P((0.6, 1.6, 3.4)), P((0.75, 1.75, 4.6)), 0.75, 0.9), 0.1),  # its mouth
             ("add", Box(P((0, -0.7, -0.35)), (1.2, 2.75, 0.32), 0.25, Rb), 0.08),  # sole
             ("sub", Sphere(P((0.75, -2.6, 0.95)), 0.8), 0.25)]  # dissolved toe
    for x0, w in ((-5.0, 1.0), (0.8, 1.4), (5.6, 0.9)):  # slime strings lying in the etched channel
        gops.append(("add", Tube([np.array([x0 + 0.7 * math.sin(0.9 * y + x0), y, H - 0.35]) for y in np.linspace(a + 1.0, 21.8, 12)],
                                 list(np.linspace(w, 0.6, 12))), 0.3))
    for (x, y) in ((-10.6, -19.6), (-12.4, -18.6), (20.6, 7.0), (-21.0, -4.0)):
        gops.append(("add", _Cyl(np.array([x, y, T + 0.75]), _n((0.12, 0.1, 1.0)), 1.05, 0.55, 0.08), 0.15))
    gf = field_from_ops(gops, config.vox(0.14), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.8) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    ef = field_from_ops([("add", _etch(H, a, seed), 0.0)], config.vox(0.14), pad=0.3)
    return (base - ef.to_manifold()) + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the jelly above the base top (sword hilt excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gelatinous_cube.py",
#  "items": [
#   {"id": "detail:gelatinous_cube", "name": "Gelatinous Cube", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/gelatinous_cube.jpg", "hp": 84, "armor_class": 6, "challenge": 2.0, "stat_block": "Gelatinous Cube (SRD 5.1)", "engraved": "HP 84",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid"],
#     "environment": ["caves", "plane-of-water", "ruins", "sewer", "underdark", "water"],
#     "features": ["acid-etched trail", "bubbles", "drips", "engulfed items", "slime puddle"],
#     "gear": ["boot", "coins", "dagger", "femur", "helmet", "ribs", "shield", "skull", "torch"],
#     "pose": ["sliding"],
#     "race": ["gelatinous cube"],
#     "role": ["monster"],
#     "weapons": ["sword"]}}
#  ]}
# ///
