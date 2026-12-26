"""Forest Treetop Village (#314): Waterfall Bathhouse (`forest_waterfall_bath`, #327).

An open-air bath under a waterfall, 2x2 squares (50.8 x 50.8 mm), two prints:

    bath - moss plate. Along the back a cliff of bedded, jointed rock blocks, textured on all four sides, with
           moss cushions, ferns, and leafy vines and roots hanging down it. A stream wells up behind its crest and
           drops in two steps on the right: from the lip to a ledge basin, round a boulder, and on into the
           pool, with foam at both plunges and rings spreading over the water inside a rim of rounded
           stones. Two drifts of steam rise from the pool. At the front left stands the changing
           pavilion: four living-wood posts with locating pins, a plank floor that runs on behind it as the
           bathing deck, a 12 mm doorway with a curtain drawn aside, a woven bamboo panel beside the door,
           a bench with folded towels, and a low bamboo screen with a towel over it on the pool side; on the
           deck a stool, a bucket and a ladle. A tall plank screen closes the left side; the front and the right
           side of the pool have only a low woven bamboo fence, so the fall is seen from the table edge.
    roof - the removable pavilion roof: a 45-degree hip roof clad in overlapping leaf-shaped shingles
           with raised midribs, rolls along the hips and the ridge, acorn finials and a fascia band. The
           sockets for the post pins are inside the roof's own thickness.

Second detail pass (#51): new layout with the pavilion to one side and the fall in view, the cliff and the water
modelled as signed-distance fields instead of hulled ellipsoids.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Ellipsoid, Field, Noise2, Noise3, smax, smin
from village.forest_grove import PH, _leaf_shingle, _moss_plate
from village.forest_small import _bark_trunk, _roots
from village.vkit import CLEAR, D, U, _planks, box, cyl, rod
from village.vkit_organic import chain

G = 25.4
H = G
E = H - 0.3                        # rock and water stay just inside the plate edge
ZD = PH + 1.0                      # deck and pavilion floor
ZE = ZD + 34.0                     # eave / post-top height
PX0, PX1, PY0, PY1 = -20.6, 0.4, -20.6, -7.0   # pavilion post grid
PR = 1.8                           # post radius
PIN = 1.3                          # locating pin height
SX = 21.6                          # tall side screen (outer face at -SX)
ZW = PH + 1.8                      # pool water surface
POOL = (11.0, -6.6, 11.2, 11.4)    # cx, cy, rx, ry
XF = 11.0                          # centre line of the fall
ZL, ZT = 18.5, 36.0                # water level on the ledge and at the lip


# ------------------------------------------------------------------ cliff and waterfall
def _fall_front(z):
    """y of the water's front face at height z: a drop from the lip to the ledge, the ledge, and a drop to the pool."""
    upper = 11.6 - 2.2 * np.clip((ZT - z) / (ZT - ZL), 0, 1) ** 0.6
    lower = 5.6 - 2.6 * np.clip((ZL - z) / (ZL - PH), 0, 1) ** 0.6
    s = np.clip((z - ZL + 0.2) / 0.8, 0, 1)
    return lower + (upper - lower) * s


def _strata(X, Y, Z, rng, seed):
    """Relief of bedded, jointed rock: (offset in mm, crack depth in mm). Every bed is broken into blocks of its
    own by joints at random spacings along the face, each standing in or out by its own amount. The joints run
    straight into the rock: joints that slant behind the face leave thin lips and loose flakes."""
    warp = Noise2(17.0, seed)(X[:, :, 0], Y[:, :, 0]) * 1.3 + 0.035 * X[:, :, 0]
    edges = [-4.0]
    while edges[-1] < 60:
        edges.append(edges[-1] + rng.uniform(2.6, 5.6))
    edges = np.array(edges)
    zz = Z + warp[:, :, None]
    lay = np.clip(np.searchsorted(edges, zz) - 1, 0, len(edges) - 2)
    dz = np.minimum(zz - edges[lay], edges[lay + 1] - zz)      # distance to the bedding plane
    nx, ny = X.shape[:2]
    # position along the nearest face: front, back (+1000), right (+2000) or left (+3000)
    px, py = X[:, :, 0], Y[:, :, 0]
    u = np.where(py < 16.5, px, px + 1000.0)
    u = np.where(E - np.abs(px) < np.minimum(py - 8.5, E - py), py + np.where(px > 0, 2000.0, 3000.0), u).reshape(-1, 1)
    off, gap = np.zeros((len(edges), nx, ny), np.float32), np.zeros((len(edges), nx, ny), np.float32)
    for k in range(len(edges) - 1):
        pts = np.concatenate([np.arange(a, b, 6.2) + c + rng.uniform(0, 5) for a, b, c in ((-34, 32, 0), (-34, 32, 1000), (-6, 34, 2000), (-6, 34, 3000))])
        pts = (pts + rng.uniform(-2.5, 2.5, len(pts))).reshape(-1, 1)
        dd, ii = cKDTree(pts).query(u, k=2)
        val = rng.uniform(-1.0, 1.0, len(pts)) + rng.uniform(-0.35, 0.35)
        off[k] = val[ii[:, 0]].reshape(nx, ny)
        gap[k] = (0.5 * (dd[:, 1] - dd[:, 0])).reshape(nx, ny)
    I, J = np.ogrid[:nx, :ny]
    o, g = off[lay, I[:, :, None], J[:, :, None]], gap[lay, I[:, :, None], J[:, :, None]]
    w = fdm_pick(0.45, 0.6)
    crack = np.maximum(np.clip(1 - dz / w, 0, 1), 0.85 * np.clip(1 - g / w, 0, 1))
    # blocks and joints fade out at the corners, where two faces would cut a narrow block into a sliver
    c = np.minimum(np.hypot(np.abs(px) - 22.8, py - 10.5), np.hypot(np.abs(px) - 22.8, py - 23.0))
    keep = np.clip((c - 0.8) / 2.5, 0.25, 1.0)[:, :, None]
    return o * keep, 0.7 * crack * np.maximum(keep, np.where(dz < w, 1.0, 0.0))


def cliff(rng, seed=327):
    """The rock and the falling water as one field. Returns (solid, field)."""
    f = Field((-H - 1, 0.5, PH - 0.4), (H + 1, H + 1, 50.0), config.vox(fdm_pick(0.27, 0.3)))
    X, Y, Z = (np.broadcast_to(a, tuple(f.n)).astype(np.float32) for a in f.grid())
    x, y = X[:, :, :1], Y[:, :, :1]
    off, crack = _strata(X, Y, Z, rng, seed)
    fine = 0.26 * Noise3(1.7, seed + 1)(X, Y, Z) + 0.5 * Noise3(4.0, seed + 2)(X, Y, Z)
    # crest: high on the left, a saddle for the stream, a lower shoulder on the right; broken into steps
    top = 41.5 - 0.12 * np.abs(x + 12.0) + 2.2 * Noise2(6.0, seed + 3)(x, y)
    top = np.where(x > XF, 37.8 - 0.75 * np.clip(x - XF - 5.0, 0, None) + 2.0 * Noise2(5.0, seed + 4)(x, y), top)
    top = top - 0.55 * np.clip(9.5 - y, 0, None)
    # front face: battered, standing forward either side of the fall and back behind it
    in_fall = np.clip(1.0 - (np.abs(X - XF) - 3.6) / 1.6, 0, 1)
    face = 8.6 + 0.10 * (Z - PH) - 1.2 * np.exp(-((X - XF) / 9.0) ** 2)
    face = face + 1.6 * np.clip((-X - 8.0) / 14.0, 0, 1)
    behind = _fall_front(Z) + 1.1
    face = face * (1 - in_fall) + behind * in_fall
    ledge = np.maximum(np.maximum(np.abs(X - XF) - 6.6 + 0.12 * (Z - 10), 4.6 - Y + 0.12 * (Z - PH)), np.maximum(Z - ZL + 0.9, Y - 15.0))
    k = 1.2
    rock = smax(face - Y, Y - (E - 0.9 - 0.07 * (Z - PH)), k)
    rock = smax(rock, np.abs(X) - (E - 0.9 - 0.06 * (Z - PH)), k)
    rock = smax(rock, 0.8 * (Z - top), k)
    rock = smin(rock, ledge, 0.8)
    # boulders beside and in the fall
    for c, r in (((XF - 5.6, 7.4, 18.6), (2.6, 2.6, 2.3)), ((XF + 5.7, 7.6, 17.6), (2.4, 2.4, 2.7)),
                 ((XF - 5.0, 13.0, ZT + 0.2), (1.9, 2.8, 1.8)), ((XF + 5.0, 13.2, ZT), (1.8, 2.6, 1.7)),
                 ((XF - 6.6, 5.6, 4.0), (3.0, 2.6, 3.8)), ((XF + 6.9, 6.0, 3.6), (3.0, 2.6, 3.6))):
        rock = smin(rock, Ellipsoid(c, r)(X, Y, Z), 0.3)
    calm = 1.0 - 0.75 * in_fall                                # quieter blocks behind the water
    edge = np.clip((top - Z - 0.8) / 2.5, 0, 1)                 # no overhanging flakes along the crest
    rock = rock - (0.95 * off * edge + 1.25 * fine) * calm + crack * calm
    # channel for the stream, open towards the lip and closed at the back
    chan = np.maximum(np.maximum(np.abs(X - XF) - 3.7, Y - 20.0), ZT - 0.8 - Z)
    rock = smax(rock, -chan, 0.5)
    # water: a sheet with streaks that braid down the face, the stream above and the ledge basin
    hw = 3.3 + 0.9 * np.clip((ZT - Z) / (ZT - PH), 0, 1) + 0.5 * Noise2(5.0, seed + 5)(Z, 0 * Z)
    warpx = X + 0.5 * np.sin(0.33 * Z + 0.5) * np.clip((ZT - Z) / 8.0, 0, 1)
    amp, pitch = fdm_pick(0.28, 0.32), fdm_pick(1.15, 1.75)
    grow = np.clip((ZT - Z) / 2.5, 0, 1)
    streak = 0.45 * amp * np.sin(2 * math.pi * (warpx + 0.5 * Noise2(4.0, seed + 7)(X, Z / 3.0)) / pitch) * grow
    streak = streak + amp * 1.5 * Noise3(1.0, seed + 6)(warpx / (0.62 * pitch), 0 * X, Z / 5.5) * grow
    wtop = np.where(Y > _fall_front(np.float32(ZT)) - 0.4, ZT, 100.0) - 0.4 * np.clip(13.0 - Y, 0, 2.0)
    wtop = wtop + 0.13 * np.sin(2 * math.pi * (Y + 0.6 * np.cos(X)) / 2.0)
    sheet = smax((_fall_front(Z) - Y) * 0.8 - 0.8 * streak, np.abs(X - XF) - hw, 0.7)
    sheet = smax(sheet, Z - wtop, 0.7)
    sheet = np.maximum(sheet, Y - 20.6)
    f.d = smin(rock, sheet, 0.15).astype(np.float32)
    split = Ellipsoid((XF + 0.9, 5.0, ZL - 0.3), (1.4, 1.6, 1.8))       # the boulder that parts the lower fall
    f.d = smin(f.d, split(X, Y, Z) - 1.2 * fine, 0.3).astype(np.float32)
    ops = []
    for zc, yc, wx in ((ZL + 0.3, 7.9, 3.4), (ZW + 0.2, 2.9, 4.3)):     # foam at the two plunges
        for _ in range(20):
            r = float(rng.uniform(0.7, 1.3))
            ops.append(("add", Ellipsoid((XF + rng.uniform(-wx, wx), yc + rng.uniform(-1.1, 1.0), zc + rng.uniform(-0.2, 0.7)),
                                         (r, r, 0.85 * r)), 0.15))
    f.apply_ops(ops)
    # moss cushions on the crest and the ledges, each a clump of small bumps
    moss = []
    for px, py, r in ((-20, 13, 2.8), (-15, 18, 3.4), (-9, 12, 2.6), (-3.5, 17, 3.2), (2.0, 12.5, 2.2), (-22, 21, 2.4),
                      (17.5, 13, 2.4), (21, 19, 2.8), (15.5, 21, 2.4), (XF - 5.6, 7.0, 1.6), (XF + 5.8, 7.4, 1.5)):
        q = f.surface_point((px, py, 12.0), (0, 0, 1))
        if q is None:
            continue
        for _ in range(int(12 + 9 * r)):
            a, t = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1))
            bx, by = px + r * t * math.cos(a), py + 0.8 * r * t * math.sin(a)
            if abs(bx) > E - 1.8 or by > E - 1.8:
                continue
            s = f.surface_point((bx, by, 12.0), (0, 0, 1))
            if s is not None and abs(s[2] - q[2]) < 1.8:
                br = float(rng.uniform(0.55, 0.9))
                moss.append(("add", Ellipsoid((bx, by, s[2] + 0.5 * (1 - t)), (br, br, 0.75 * br)), 0.45))
    f.apply_ops(moss)
    f.d = np.maximum(f.d, np.maximum(np.maximum(np.abs(X), Y) - E, (PH - 0.3) - Z)).astype(np.float32)
    f.fill_voids()
    return f.to_manifold().simplify(0.012), f


def greenery(f, rng):
    """Leafy vines and bare roots hanging down the front and back of the cliff, following the rock, and ferns."""
    parts = []
    lt = fdm_pick(0.75, 1.5)

    def strand(x0, z0, L, side, r, leaves):
        yo, dy = (0.6, 1.0) if side < 0 else (H + 0.9, -1.0)
        ph, pts = rng.uniform(0, 6.28), []
        for t in np.arange(0.0, L, 0.9):
            x, z = x0 + 0.9 * math.sin(0.42 * t + ph) + 0.05 * t, z0 - t
            q = np.array([[x, yo + dy * u, z] for u in np.arange(0, 20.0, 0.1)])
            ins = np.nonzero(f.sample(q) < 0)[0]
            if len(ins) == 0 or z < PH + 1.0:
                continue
            if pts and abs(q[ins[0]][1] - pts[-1][1]) > 2.2:   # past a corner or an overhang: end here
                break
            pts.append(q[ins[0]] + (0, dy * 0.15 * r, 0))
        if len(pts) < 5:
            return
        P = np.array(pts)
        P[1:-1, 1] = np.minimum(P[1:-1, 1], (P[:-2, 1] + P[2:, 1]) / 2) if side < 0 else np.maximum(P[1:-1, 1], (P[:-2, 1] + P[2:, 1]) / 2)
        P[:, 1] = np.minimum(P[:, 1], E - r)
        parts.append(chain([tuple(p) for p in P], [r * (1.0 - 0.25 * i / len(P)) for i in range(len(P))], config.seg(10)))
        if leaves:
            for i in range(1, len(P) - 1, 2):
                for s in (-1, 1):
                    lf = Manifold.sphere(1.0, config.seg(12)).scale((1.15, lt / 2, 0.68)).rotate((0, s * 40, 0))
                    c = P[i] + (s * 0.95, -0.1 * dy, -0.25)
                    if abs(c[0]) < E - 1.2 and c[1] < E - lt / 2 and f.sample([c])[0] < fdm_pick(0.35, 0.15):   # not in the air past a corner
                        parts.append(lf.translate(tuple(c)))

    vr, rr = fdm_pick(0.45, 0.75), fdm_pick(0.6, 0.85)
    for x0, z0, L in ((-19.5, 38, 15), (-13.0, 39, 22), (-6.5, 39, 17), (1.2, 38, 23), (18.8, 33, 14)):
        strand(x0, z0, L, -1, vr, True)
    for x0, z0, L in ((-18.0, 38, 18), (-9.0, 38, 25), (-1.0, 39, 13), (6.0, 38, 20), (13.5, 36, 14), (20.0, 32, 19)):
        strand(x0, z0, L, 1, vr, True)
    for x0, z0, L in ((-16.3, 39, 12), (-10.0, 39, 15), (3.6, 37, 9)):
        strand(x0, z0, L, -1, rr, False)
    for x0, z0, L in ((-14.0, 38, 14), (2.5, 38, 16), (16.8, 34, 11)):
        strand(x0, z0, L, 1, rr, False)
    return U(parts)


def fern(c, a0, a1, n, reach, rise):
    """Fan of arching fronds from c between azimuths a0 and a1 (degrees): a midrib with pairs of leaflets
    that shorten towards the tip (FDM: plain pointed blades)."""
    lt = fdm_pick(0.7, 1.5)
    parts = [Manifold.sphere(0.9, config.seg(16)).translate(tuple(c)), cyl(c[0], c[1], PH - 0.3, 1.5, c[2] - PH + 0.3, config.seg(16), r2=0.8)]
    c = np.asarray(c, float)
    for k in range(n):
        a = math.radians(a0 + (a1 - a0) * k / max(1, n - 1))
        d, w = np.array([math.cos(a), math.sin(a), 0.0]), np.array([-math.sin(a), math.cos(a), 0.0])

        def at(t):
            return c + d * reach * t + np.array([0, 0, rise * math.sin(math.pi * 0.72 * t)])
        m = 8
        if config.FDM:
            for i in range(m - 1):
                bl = [Manifold.sphere(1.0, config.seg(12)).scale((0.5, max(0.55, 1.25 * math.sin(math.pi * (0.2 + 0.8 * u))), lt / 2))
                      .rotate((0, 0, math.degrees(a))).translate(tuple(at(u))) for u in (i / (m - 1), (i + 1) / (m - 1))]
                parts.append(Manifold.batch_hull(bl))
            continue
        parts.append(chain([at(t) for t in np.linspace(0, 1, m)], [0.38] * m, config.seg(10)))
        for i in range(1, m):
            t = i / m
            ln = 1.55 * math.sin(math.pi * (0.25 + 0.68 * t)) + 0.15
            for s in (-1, 1):
                e = _u(s * w + 0.55 * d + np.array([0, 0, -0.12]))
                b0 = Manifold.sphere(0.36, config.seg(10)).translate(tuple(at(t)))
                b1 = Manifold.sphere(0.31, config.seg(10)).translate(tuple(at(t) + e * ln))
                parts.append(Manifold.batch_hull([b0, b1]))
    return U(parts)


def _u(v):
    return v / np.linalg.norm(v)


# ------------------------------------------------------------------ pool
def _pool_r(x, y, seed=327):
    """Pool outline: < 1 inside a softly irregular oval."""
    cx, cy, rx, ry = POOL
    a = np.arctan2((y - cy) / ry, (x - cx) / rx)
    return np.hypot((x - cx) / rx, (y - cy) / ry) / (1.0 + 0.035 * np.sin(3 * a + 1.0) + 0.02 * np.sin(5 * a))


def pool(rng):
    """Water with rings spreading from the fall, a rim of rounded stones and two steps down into it."""
    cx, cy, rx, ry = POOL
    f = Field((cx - rx - 3.5, cy - ry - 3.5, PH - 0.4), (H, cy + ry + 3.0, PH + 6.0), config.vox(fdm_pick(0.22, 0.28)))
    X, Y, Z = f.grid()
    r = np.hypot(X - XF, Y - 3.2)
    lam, amp = fdm_pick(1.9, 2.6), fdm_pick(0.17, 0.22)
    wave = amp * np.sin(2 * math.pi * (r - 0.25 * np.sin(X * 0.8)) / lam) * np.exp(-r / 14.0) + 0.08 * Noise2(2.6, 5)(X, Y)
    f.d = np.broadcast_to(np.maximum(0.9 * (Z - ZW - wave), (_pool_r(X, Y) - 1.03) * rx), tuple(f.n)).astype(np.float32)
    ops, nz = [], Noise3(1.6, 77)
    a = 0.0
    while a < 2 * math.pi - 0.12:
        s = float(rng.uniform(1.5, 2.35))
        a += 0.88 * s / rx
        px, py = cx + (rx + 0.45) * math.cos(a), cy + (ry + 0.45) * math.sin(a)
        if not (py > 1.5 and abs(px - XF) < 5.2):              # no rim stones under the fall
            ops.append(("add", Ellipsoid((px, py, ZW - 0.2 + rng.uniform(-0.2, 0.35)), (1.05 * s, 0.85 * s, 0.72 * s),
                                         _rz(math.degrees(a) + 90 + rng.uniform(-15, 15))), 0.12))
        a += 0.88 * s / rx
    for px, py, pz, w in ((1.9, -1.8, ZD + 0.1, 2.1), (4.6, -2.6, ZW + 0.05, 2.0)):  # steps from the deck into the water
        ops.append(("add", Ellipsoid((px, py, pz), (w, w * 0.85, 0.75)), 0.12))
    f.apply_ops(ops)
    f.d = (f.d - 0.10 * nz(X, Y, Z)).astype(np.float32)
    f.d = np.maximum(f.d, np.maximum(np.abs(X) - E, (PH - 0.3) - Z)).astype(np.float32)
    f.fill_voids()
    return f.to_manifold().simplify(0.01)


def _rz(a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1.0]])


def steam():
    """Two drifts of steam: slender strands rising side by side from the water in the same slow wave, tapering
    to a point at different heights."""
    out = []
    dx = fdm_pick(1.75, 2.3)
    ra, rb = fdm_pick(0.72, 0.9), fdm_pick(0.4, 0.62)
    for x, y, hs, yaw in ((5.0, -11.6, (5.6, 7.6), 12), (17.6, -9.6, (6.4, 9.4, 7.4), -14)):
        parts = [Manifold.sphere(1.0, config.seg(24)).scale((0.5 * dx * len(hs) + 0.7, 1.5, 0.8))]
        for i, h in enumerate(hs):
            u = (i - (len(hs) - 1) / 2) * dx
            pts = [(u + 0.6 * math.sin(2 * math.pi * z / 5.2), 0.15 * (i % 2), z) for z in np.linspace(0, h, 20)]
            parts.append(chain(pts, [ra + (rb - ra) * (k / 19) ** 1.5 for k in range(20)], config.seg(14)))
        out.append(U(parts).rotate((0, 0, yaw)).translate((x, y, ZW - 0.1)))
    return U(out)


# ------------------------------------------------------------------ screens, fence and pavilion
def post(x, y, rng, top=ZE, r=PR, pin=True, roots=None):
    t = _bark_trunk(x, y, PH - 0.3, top, lambda z: r + 0.5 * max(0.0, 1.0 - (z - PH) / 6.0), rng, n_ridge=7)
    parts = [t, _roots(x, y, r, roots or [rng.uniform(0, 360) + 120 * k for k in range(3)], rng, z_top=PH + 3.0, reach=2.6)]
    if pin:
        parts.append(cyl(x, y, top - 0.01, 0.9, PIN + 0.01, config.seg(16)))
    return U(parts)


def screen_x(x0, x1, y, z0, z1):
    """Plank screen along x (face toward -y), with a top rail."""
    t = 1.4
    p = _planks(x0, x1, z0, z1, y - t / 2, y + t / 2, pitch=2.4)
    rail = box(x0, x1, y - t / 2 - 0.4, y + t / 2 + 0.4, z1 - 0.01, z1 + 1.2)
    return U([p, rail])


def bamboo_panel(L, z0, z1, solid=False):
    """Woven bamboo panel along x from 0 to L, centred on y = 0: canes between two rails, each weaver passing
    alternately before and behind the uprights. solid: a thin web closes the holes (FDM)."""
    r = fdm_pick(0.45, 0.7)
    n = max(3, int(round(L / fdm_pick(1.9, 2.6))))
    xs = [L * (i + 0.5) / n for i in range(n)]
    parts = [box(0, L, -0.75, 0.75, z0, z0 + 1.2), rod((0, 0, z1), (L, 0, z1), 0.85, config.seg(16))]
    parts += [cyl(x, 0, z0, r, z1 - z0, config.seg(12)) for x in xs]
    zs = np.arange(z0 + 1.9, z1 - 1.0, fdm_pick(1.75, 2.3))
    for j, z in enumerate(zs):
        pts = [(0.0, 0.0, z)] + [(x, (1 if (i + j) % 2 else -1) * 0.5, z) for i, x in enumerate(xs)] + [(L, 0.0, z)]
        parts.append(chain(pts, r, config.seg(12)))
    if solid:
        parts.append(box(0, L, -0.6, 0.6, z0, z1))
    return U(parts)


def towel(y0, y1, x, zt, drop_out, drop_in):
    """A towel folded over a rail along y at (x, zt), hanging against both faces of the screen below."""
    t = fdm_pick(0.75, 1.0)
    n, segs = 9, []
    for k in range(n):
        ya, yb = y0 + (y1 - y0) * k / n, y0 + (y1 - y0) * (k + 1) / n + 0.02
        w = 0.14 * math.sin(k * 2.1)
        segs += [box(x - 0.9 - t + w, x + 0.02, ya, yb, zt - drop_in, zt + 0.5), box(x, x + 0.9 + t + w, ya, yb, zt - drop_out, zt + 0.5)]
        segs.append(rod((x, ya, zt), (x, yb, zt), 0.9 + t, config.seg(20)) ^ box(x - 3, x + 3, ya, yb, zt, zt + 4))
    bands = [box(x - 0.9 - t - 0.35, x + 0.9 + t + 0.35, y0, y1, zt - min(drop_in, drop_out) + z, zt - min(drop_in, drop_out) + z + fdm_pick(0.6, 0.9))
             for z in (0.8,)]
    return U(segs + bands)


def curtain(x, y, z0, z1):
    """Doorway curtain drawn aside against the jamb at x (it hangs to the +x side), in folds, gathered by a cord."""
    zc = z0 + 0.48 * (z1 - z0)
    parts = []
    for k in range(3):
        pts = []
        for z in np.linspace(z0, z1, 15):
            pinch = math.exp(-((z - zc) / 4.0) ** 2)
            u = 0.4 + 0.8 * k * (1 - 0.6 * pinch) * (1.0 + 0.1 * math.sin(0.4 * z + k))
            pts.append((x + u, y + (0.4 if k % 2 else -0.4) * (1 - 0.6 * pinch), z))
        parts.append(chain(pts, fdm_pick(0.62, 0.75), config.seg(12)))
    parts.append(Manifold.sphere(1.0, config.seg(20)).scale((1.35, 1.3, 0.7)).translate((x + 0.6, y, zc)))
    return U(parts)


def pavilion(rng):
    # roots kept out of the doorway and off the floor
    parts = [post(x, y, rng, roots=a) for x, y, a in ((PX0, PY0, (150, 250)), (PX0, PY1, (180,)), (PX1, PY0, (-62, 20)), (PX1, PY1, (60, -30)))]
    # plank floor, running on behind the pavilion as the bathing deck up to the pool rim
    gap = fdm_pick(0.35, 0.6)
    y1 = 9.5
    deck = box(PX0 - 0.6, PX1 + 1.0, PY0 + 0.6, y1, PH - 0.3, ZD)
    cx, cy, rx, ry = POOL
    grooves = [box(-H, H, y - gap / 2, y + gap / 2, ZD - 0.4, ZD + 1) for y in np.arange(PY0 + 2.8, y1 - 1, fdm_pick(2.2, 2.9))]
    for i, y in enumerate(np.arange(PY0 + 2.8, y1 - 1, fdm_pick(2.2, 2.9))):     # butt joints, staggered
        xj = (-14.0, -6.5, -10.5)[i % 3]
        grooves.append(box(xj - gap / 2, xj + gap / 2, y, y + fdm_pick(2.2, 2.9), ZD - 0.4, ZD + 1))
    parts.append(D(deck, grooves + [cyl(0, 0, 0, 1.0, 9, config.seg(64)).scale((rx + 0.8, ry + 0.8, 1)).translate((cx, cy, 0))]))
    # tall plank screen on the left from the front post to the cliff, with a middle and an end post
    scr = screen_x(-13.0, -PY0, 0.0, PH - 0.3, PH + 25.0).rotate((0, 0, -90)).translate((-SX + 0.7, 0, 0))
    parts += [scr, post(PX0, 7.4, rng, top=PH + 27.5, pin=False),
              Manifold.sphere(2.3, config.seg(24)).scale((1, 1, 0.75)).translate((PX0, 7.4, PH + 27.8))]
    # front: a doorway 12 mm wide next to the right-hand post, a bamboo panel over planks beside it
    dx = PX1 - PR - 14.6
    zs = ZD + 13.0
    parts.append(screen_x(PX0, dx, PY0, PH - 0.3, zs))
    pan = bamboo_panel(dx - PX0, zs + 0.6, ZE - 6.2, solid=config.FDM).translate((PX0, PY0, 0))
    jamb = box(dx - 1.6, dx, PY0 - 0.9, PY0 + 0.9, PH - 0.3, ZE - 0.5)
    parts += [pan, jamb, curtain(dx - 1.45, PY0 - 1.05, PH - 0.2, ZE - 1.5)]
    # beam frame at the eaves
    parts += [box(PX0, PX1, y - 1.0, y + 1.0, ZE - 2.0, ZE) for y in (PY0, PY1)]
    parts += [box(x - 1.0, x + 1.0, PY0, PY1, ZE - 2.0, ZE) for x in (PX0, PX1)]
    # 45-degree knee braces under the beams at the posts, clear of the doorway
    for x, y, u in ((PX0, PY1, (1, 0)), (PX1, PY1, (-1, 0)), (PX0, PY1, (0, -1)), (PX1, PY1, (0, -1)), (PX1, PY0, (0, 1)), (PX0, PY0, (0, 1))):
        a = np.array([x + 1.0 * u[0], y + 1.0 * u[1], ZE - 6.0])
        parts.append(rod(a, a + np.array([5.0 * u[0], 5.0 * u[1], 5.0]), 0.85, config.seg(14)))
    # low bamboo screen on the pool side of the pavilion with a towel over it
    zl = ZD + 9.5
    parts.append(bamboo_panel(PY1 - PY0, ZD - 0.2, zl, solid=config.FDM).rotate((0, 0, 90)).translate((PX1, PY0, 0)))
    parts.append(towel(-17.4, -12.6, PX1, zl, 6.4, 5.2))
    # bench along the left with folded towels
    bx0, bx1 = PX0 + 1.0, PX0 + 5.0
    parts.append(box(bx0, bx1, PY0 + 3.0, PY1 - 2.4, ZD + 3.6, ZD + 4.6))
    parts += [box(bx0, bx1 - 0.4, y - 0.8, y + 0.8, ZD - 0.2, ZD + 3.61) for y in (PY0 + 4.2, -13.8, PY1 - 3.6)]
    for i in range(3):
        parts.append(box(bx0 + 0.7 + 0.1 * i, bx1 - 0.5, -12.6 + 0.15 * i, -10.4 - 0.1 * i, ZD + 4.5 + 0.8 * i, ZD + 5.15 + 0.8 * i))
        parts.append(box(bx0 + 1.0, bx1 - 0.8, -12.3, -10.7, ZD + 4.5, ZD + 5.3 + 0.8 * i))
    # stool, bucket and ladle on the deck
    sx, sy = -13.5, 2.2
    parts += [cyl(sx, sy, ZD + 2.6, 2.1, fdm_pick(0.9, 1.3), config.seg(32))]
    parts += [box(sx + a - 0.6, sx + a + 0.6, sy - 1.5, sy + 1.5, ZD - 0.2, ZD + 2.7) for a in (-1.0, 1.0)]
    bx, by, bi = -6.6, 1.0, fdm_pick(1.45, 1.15)
    bucket = D(cyl(bx, by, ZD - 0.2, 1.9, 4.2, config.seg(32), r2=2.3), [cyl(bx, by, ZD + 3.0, bi, 3, config.seg(32))])
    if not config.FDM:                                         # staves
        bucket = D(bucket, [box(1.9, 3.0, -0.12, 0.12, ZD - 1, ZD + 5).rotate((0, 0, a)).translate((bx, by, 0)) for a in range(0, 360, 30)])
    hoops = [cyl(bx, by, ZD + z, r, fdm_pick(0.6, 0.9), config.seg(32)) for z, r in ((0.5, 2.2), (2.6, 2.42))]
    hoops[1] = D(hoops[1], [cyl(bx, by, ZD, bi, 9, config.seg(32))])
    parts += [bucket] + hoops
    lx, ly = -10.2, -3.0
    ladle = D(cyl(lx, ly, ZD - 0.2, fdm_pick(1.25, 1.75), 1.9, config.seg(24), r2=fdm_pick(1.45, 1.9)), [cyl(lx, ly, ZD + 1.0, 0.8, 2, config.seg(24))])
    parts += [ladle, box(lx + 0.9, lx + 6.2, ly - fdm_pick(0.4, 0.55), ly + fdm_pick(0.4, 0.55), ZD - 0.2, ZD + 1.0)]
    # sandals side by side inside the doorway, a stone step in front of it
    for x in (-8.6, -6.4):
        parts.append(U([cyl(0, 0, 0, 1.0, 0.75, config.seg(24)).scale((0.75, 1.5, 1))]).translate((x, -17.2, ZD - 0.05)))
        parts.append(rod((x - 0.55, -17.5, ZD + 0.75), (x + 0.55, -17.5, ZD + 0.75), fdm_pick(0.35, 0.5), config.seg(10)))
    step = Manifold.batch_hull([box(dx + 1.4, PX1 - PR - 1.0, -24.6, PY0 + 0.7, PH - 0.3, PH + 0.5), box(dx + 1.7, PX1 - PR - 1.3, -24.3, PY0 + 0.7, PH, PH + 0.8)])
    parts.append(step)
    # low bamboo fence round the front and the right side of the pool
    fx, fy = 23.3, -21.6
    zf = PH + 8.0
    parts.append(bamboo_panel(fx - PX1 - 0.5, PH - 0.3, zf, solid=config.FDM).translate((PX1 + 0.5, fy, 0)))
    parts.append(bamboo_panel(6.8 - fy, PH - 0.3, zf, solid=config.FDM).rotate((0, 0, 90)).translate((fx, fy, 0)))
    for x, y in ((fx, fy), (12.0, fy), (fx, -7.4), (fx, 6.0)):
        parts += [cyl(x, y, PH - 0.3, 1.2, zf - PH + 1.9, config.seg(20)), Manifold.sphere(1.35, config.seg(20)).scale((1, 1, 0.75)).translate((x, y, zf + 1.6))]
    return U(parts)


def bath(seed=327):
    rng = np.random.default_rng(seed)
    keep = [(x, y, 3.0) for x in (PX0, PX1) for y in (PY0, PY1)] + [(POOL[0], POOL[1], 13.5), (-6.0, -23.0, 5.5)]
    plate = _moss_plate(H, H, rng, keep)
    rock, f = cliff(rng, seed)
    ferns = [fern((-2.0, 6.2, ZD - 0.1), -170, -40, 5, 5.2, 3.6), fern((-2.0, 6.6, ZD + 0.5), -135, -75, 2, 3.4, 5.4),
             fern((-15.6, 7.2, ZD - 0.1), -165, -15, 5, 5.2, 3.6), fern((-15.6, 7.6, ZD + 0.5), -115, -55, 2, 3.4, 5.4),
             fern((20.4, 3.6, PH + 1.6), -185, -80, 4, 4.4, 3.4)]
    parts = [plate, rock, greenery(f, rng), pool(rng), steam(), pavilion(rng)] + ferns
    m = U(parts) ^ box(-H, H, -H, H, -1, 100)              # roots trimmed at the plate edge
    return U([p for p in m.decompose() if p.volume() > 5.0])   # drops flakes the crack pattern cut loose


# ------------------------------------------------------------------ roof
def roof(rng):
    ov = 4.0
    x0, x1 = PX0 - ov, PX1 + ov
    y0, y1 = PY0 - ov, PY1 + ov
    d = (y1 - y0) / 2
    xc, yc = (x0 + x1) / 2, (y0 + y1) / 2
    zb = ZE + 0.2
    outer = Manifold.batch_hull([box(x0, x1, y0, y1, zb, zb + 0.01), box(x0 + d, x1 - d, yc - 0.01, yc + 0.01, zb + d, zb + d + 0.01)])
    th = 2.4
    inner = outer.translate((0, 0, -th))
    shell = (outer - inner) ^ box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, zb, zb + d + 1)
    fh, fi = fdm_pick(1.2, 2.0), fdm_pick(2.0, 2.8)  # FDM: a deeper fascia backs the eave-row shingle tips (#612)
    fas = box(x0, x1, y0, y1, zb, zb + fh) - box(x0 + fi, x1 - fi, y0 + fi, y1 - fi, zb - 1, zb + 3)
    parts = [shell, fas]
    # leaf shingles in rows, bottom row first, on all four slopes
    L, Wd = 3.6, 2.6
    t = fdm_pick(0.7, 1.7)                                  # FDM: thick blunt-tipped shingles (#612: 1.0 mm rims were unprintable)
    s2 = 1.0 / math.sqrt(2)
    for face in range(4):
        sg = -1 if face in (0, 2) else 1
        for k, h in enumerate(np.linspace(0.4, d - 2.2, 5)):  # h: height above the eave of the row's base line
            z = zb + h + 2.0
            half = ((x1 - x0) / 2 if face < 2 else d) - (h + 2.0)
            n = max(1, int(round((2 * half - 0.6) / Wd)))
            us = (np.arange(n) - (n - 1) / 2) * Wd
            if k % 2:
                us = (np.arange(n + 1) - n / 2) * Wd if n * Wd / 2 < half + 0.5 else (np.arange(n - 1) - (n - 2) / 2) * Wd
            for u in us:
                if face < 2:                                  # front (-y) and back (+y) slopes
                    parts.append(_leaf_shingle((xc + u, yc + sg * (d - h - 2.0), z + 0.15), (0.0, sg * s2, -s2), (0.0, sg * s2, s2), L, Wd, t))
                else:                                         # hip ends (-x, +x)
                    parts.append(_leaf_shingle((xc + sg * ((x1 - x0) / 2 - h - 2.0), yc + u, z + 0.15), (sg * s2, 0.0, -s2), (sg * s2, 0.0, s2), L, Wd, t))
    # rolls along the hips and the ridge, bound with withies, and an acorn at each end of the ridge
    zr = zb + d + 0.5
    ridge = rod((x0 + d, yc, zr), (x1 - d, yc, zr), 1.35, config.seg(20))
    trim = [ridge]
    for x in np.arange(x0 + d + 2.0, x1 - d - 1.0, 2.2):
        trim.append(rod((x - 0.35, yc, zr), (x + 0.35, yc, zr), 1.7, config.seg(20)))
    for sx in (-1, 1):
        xe, xr = (x0, x0 + d) if sx < 0 else (x1, x1 - d)
        for sy in (-1, 1):
            a = np.array([xe - sx * 0.9, yc + sy * (d - 0.9), zb + 1.1])
            b = np.array([xr, yc, zr - 0.3])
            trim.append(chain([a, b], fdm_pick(1.05, 1.5), config.seg(16)))
            if config.FDM:                                     # the bindings would be thin steps
                continue
            e = (b - a) / np.linalg.norm(b - a)
            for q in (0.06, 0.3, 0.54, 0.78):
                c = a + (b - a) * q
                trim.append(rod(c - 0.35 * e, c + 0.35 * e, fdm_pick(1.38, 1.6), config.seg(16)))
        nut = Manifold.revolve(_acorn(), config.seg(32))
        trim.append(nut.translate((xr, yc, zr + 0.6)))
    body = U(parts + trim) ^ box(-H, H, -H, H, zb, 80)
    # sockets for the post pins, inside the thickness of the roof corners
    socks = [cyl(x, y, zb, 3.2, 6.0, config.seg(24)) ^ outer for x in (PX0, PX1) for y in (PY0, PY1)]
    holes = [cyl(x, y, zb - 0.5, 0.9 + CLEAR, PIN + 0.1 + 0.3, config.seg(16)) for x in (PX0, PX1) for y in (PY0, PY1)]
    return D(U([body] + socks), holes)


def _acorn():
    """Half profile (r, z) of an acorn standing on its cup."""
    from manifold3d import CrossSection
    return CrossSection([[(0, -1.2), (1.2, -1.0), (1.9, 0.0), (2.1, 0.9), (2.0, 1.5), (1.6, 1.6), (1.55, 2.4), (1.25, 3.3), (0.75, 4.0), (0.45, 4.6), (0, 4.8)]])


def waterfall_bath(seed=327):
    rng = np.random.default_rng(seed)
    return {"bath": bath(seed), "roof": roof(rng)}


waterfall_bath.open_view = (("roof",),)
waterfall_bath.open_el = 52.0

FOREST_WATERFALL = {
    "forest_waterfall_bath": ("Waterfall Bathhouse", (2, 2), waterfall_bath),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_waterfall.py",
#  "items": [
#   {"id": "village:forest_waterfall_bath", "name": "Waterfall Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_waterfall_bath.jpg", "function": "waterfall_bath",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
