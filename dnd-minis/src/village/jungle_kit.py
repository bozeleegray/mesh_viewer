"""Jungle Temple City (#120): shared set kit.

  jungle_plate            forest-floor ground plate (SDF): lumpy soil, level areas for buildings and paths.
  Surface                 ray caster on a finished solid, so overgrowth follows whatever it grows on.
  vine, root, leaf        creepers with leaves, strangler roots, single leaves lying on a surface.
  litter                  fallen leaves scattered on a plate.
  broadleaf, fern, bloom  free-standing plants and flowers; garland = flower cord through points.
  tier                    one platform step, sloped base under a framed panel with carved studs.
  stair                   steep temple stair between sloped balustrades.
  corbel                  stepped (corbelled) opening outline, 45 degrees or steeper; corbel_frame = its surround.
  course_joints           staggered block joints cut into a flat wall face; ring_joints = the same round a tower.
  flags                   flagstone joints cut into a floor.
  sun_disk, jaguar_mask, serpent_band, step_fret     carved motifs in face-local relief (original designs).
  serpent_head            balustrade-foot serpent head.
  brazier, bowl, jar      furnishings.
  rring, rpath            rounded-rectangle (or stadium) outlines and samples round them.
  palm_thatch             steep sawtooth palm-thatch roof over a rounded plan, with the matching wall-top kerb.
  pole_daub_wall          pole-and-daub wall: daub with fallen patches, bare poles under the eave, pole ribs inside.
  three_stone_hearth, metate    hearth and grinding stone.

FDM (--fdm): leaves, fronds and blades are at least 1.2 to 1.6 mm thick and fern fronds have blunt notches; jars get a
plain collar instead of a flared lip, bands and mouth; small jaguar masks (under 3.2) keep a closed snarl without spots;
corbel courses are at least 0.8 mm; hooks whose bars would be under 1 mm become studs; ring_joints are V-shaped;
sun-disk rays have blunter tips and the brows are at least 1.2 mm tall.

Face-local frame: u along +X, outward -Y, face plane y = 0. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Func, Noise3
from village.ud_deepworks import frustum, hull, inset, on_side, side_len  # noqa: F401  (part of this kit's interface)
from village.ud_kit import PH, ball, lathe, polar, rock, turn
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_y


# ------------------------------------------------------------------ ground
def jungle_plate(nx, ny, seed, flat=(), ops=(), rough=0.8, margin=0.2, dips=(), h=0.3):
    """Forest floor of nx x ny squares. flat: areas level at PH, (x, y, r) discs or (x0, x1, y0, y1)
    rectangles. ops: extra SDF ops in the same mesh. dips: (x, y, rx, ry, depth) shallow pools or ruts.
    h: voxel edge of the mesh (finer for carved ops such as a face)."""
    hx, hy = nx * G / 2 - margin, ny * G / 2 - margin
    n1, n2 = Noise3(6.0, seed), Noise3(2.4, seed + 1)

    def fn(X, Y, Z):
        z0 = np.zeros_like(X + Y)
        b = rough * (0.6 + 0.7 * n1(X, Y, z0) + 0.35 * n2(X, Y, z0))
        for f in flat:
            if len(f) == 3:
                e = np.sqrt((X - f[0]) ** 2 + (Y - f[1]) ** 2) - f[2]
            else:
                e = np.maximum(np.maximum(f[0] - X, X - f[1]), np.maximum(f[2] - Y, Y - f[3]))
            b = b * np.clip(e / 1.6, 0, 1)
        h = PH + b
        for x, y, rx, ry, dep in dips:
            q = np.sqrt(((X - x) / rx) ** 2 + ((Y - y) / ry) ** 2)
            s = np.clip((1.12 - q) / 0.24, 0, 1)
            h = h * (1 - s) + (PH - dep) * s
        ed = np.minimum(hx - np.abs(X), hy - np.abs(Y))
        return np.maximum(np.maximum((Z - h) * 0.8, (Z - (PH - 0.8) - ed) * 0.7), -ed)
    allops = [("add", Func(fn, (-hx, -hy, -1.0), (hx, hy, PH + 2.0)), 0.0)] + list(ops)
    return rock(allops, h) ^ box(-hx, hx, -hy, hy, 0.0, 400.0)


# ------------------------------------------------------------------ overgrowth
class Surface:
    """Casts rays at a solid. side(...) looks at it horizontally from a face, down(...) from above."""

    def __init__(self, m):
        me = m.to_mesh()
        self.v = np.asarray(me.vert_properties, float)[:, :3][np.asarray(me.tri_verts)]
        n = np.cross(self.v[:, 1] - self.v[:, 0], self.v[:, 2] - self.v[:, 0])
        self.n = n / np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]

    def cast(self, O, d):
        """First hit (point, normal) of each parallel ray from the origins O along d, or None."""
        d = np.asarray(d, float) / np.linalg.norm(d)
        e = np.cross(d, (0, 0, 1.0) if abs(d[2]) < 0.9 else (1.0, 0, 0))
        e /= np.linalg.norm(e)
        B = np.stack([e, np.cross(d, e), d], axis=1)
        keep = np.nonzero(self.n @ d < -1e-6)[0]
        T = self.v[keep] @ B
        lo, hi = T[:, :, :2].min(1), T[:, :, :2].max(1)
        out = []
        for o in np.atleast_2d(np.asarray(O, float)):
            q = o @ B
            c = np.nonzero((lo[:, 0] <= q[0]) & (hi[:, 0] >= q[0]) & (lo[:, 1] <= q[1]) & (hi[:, 1] >= q[1]))[0]
            t = T[c]
            u, w, r = t[:, 1, :2] - t[:, 0, :2], t[:, 2, :2] - t[:, 0, :2], q[:2] - t[:, 0, :2]
            det = u[:, 0] * w[:, 1] - u[:, 1] * w[:, 0]
            det = np.where(np.abs(det) < 1e-12, 1e-12, det)
            a, b = (r[:, 0] * w[:, 1] - r[:, 1] * w[:, 0]) / det, (u[:, 0] * r[:, 1] - u[:, 1] * r[:, 0]) / det
            z = t[:, 0, 2] + a * (t[:, 1, 2] - t[:, 0, 2]) + b * (t[:, 2, 2] - t[:, 0, 2])
            ok = (a >= -1e-9) & (b >= -1e-9) & (a + b <= 1 + 1e-9) & (z > q[2])
            if not ok.any():
                out.append(None)
                continue
            k = np.nonzero(ok)[0][np.argmin(z[ok])]
            out.append((o + d * (z[k] - q[2]), self.n[keep[c[k]]]))
        return out

    def side(self, pts, ang=0.0, far=80.0):
        """pts: (u, z) in the face-local frame of the view direction ang (0 = front, 90 = right side)."""
        a = math.radians(ang)
        r = np.array([[math.cos(a), -math.sin(a)], [math.sin(a), math.cos(a)]])
        O = [np.append(r @ (u, -far), z) for u, z in pts]
        return self.cast(O, np.append(r @ (0.0, 1.0), 0.0))

    def path(self, pts, ang=None, step=1.6):
        """Dense hits along a polyline of (u, z) seen from ang, or (x, y) from above; where a side view jumps over
        a ledge, extra points follow the ledge."""
        P = _dense(list(pts), step)
        H = [h for h in (self.down(P) if ang is None else self.side(P, ang)) if h]
        if ang is None or len(H) < 2:
            return H
        out = [H[0]]
        for a, b in zip(H[:-1], H[1:]):
            gap = math.hypot(*(b[0] - a[0])[:2])
            if gap > 1.5 * step:
                k = int(math.ceil(gap / step))
                z = max(a[0][2], b[0][2]) + 0.4
                zl = min(a[0][2], b[0][2]) - 1.5
                mid = self.cast([(*(a[0] + (b[0] - a[0]) * i / k)[:2], z) for i in range(1, k)], (0, 0, -1))
                out += [h for h in mid if h and h[0][2] > zl]
            out.append(b)
        return out

    def down(self, pts, top=200.0):
        return self.cast([(x, y, top) for x, y in pts], (0, 0, -1))


def leaf(p, n, d, L=3.2, W=2.0, h=None):
    """Pointed leaf lying on a surface at p with outward normal n, tip towards d: ridged, embedded foot."""
    n = np.asarray(n, float) / np.linalg.norm(n)
    d = np.asarray(d, float) - np.dot(d, n) * n
    if np.linalg.norm(d) < 1e-6:
        d = np.cross(n, (1.0, 0.3, 0.2))
    d /= np.linalg.norm(d)
    s = np.cross(n, d)
    h = h or fdm_pick(0.85, 1.3)
    q = lambda a, b, c: tuple(np.asarray(p, float) + a * L * d + b * W * s + c * n)
    rim = [(0.62, 0.0), (0.22, 0.42), (-0.12, 0.5), (-0.38, 0.22), (-0.38, -0.22), (-0.12, -0.5), (0.22, -0.42)]
    return hull([q(a * 0.9, b * 0.9, -0.9) for a, b in rim] + [q(a, b, h * 0.45) for a, b in rim] + [q(-0.3, 0, h), q(0.3, 0, h)])


def _dense(pts, step):
    out = [pts[0]]
    for a, b in zip(pts[:-1], pts[1:]):
        k = max(1, int(math.ceil(math.dist(a, b) / step)))
        out += [tuple(np.asarray(a) + (np.asarray(b) - np.asarray(a)) * i / k) for i in range(1, k + 1)]
    return out


def _tube(pts, rs, seg=10):
    b = [ball(*p, r, seg=seg) for p, r in zip(pts, rs)]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]) if len(b) > 1 else U(b)


def vine(surf, pts, rng, ang=None, r=None, every=2, L=3.0, step=1.6):
    """Creeper through (u, z) points seen from direction ang, or (x, y) points seen from above (ang None),
    with leaves alternating left and right."""
    r = r or fdm_pick(0.6, 0.75)
    H = surf.path(pts, ang, step)
    if len(H) < 2:
        return Manifold()
    c = [q + n * r * 0.15 for q, n in H]
    out = [_tube(c, [r] * len(c))]
    for k in range(1, len(H) - 1, every):
        t = c[k + 1] - c[k - 1]
        n = H[k][1]
        s = np.cross(n, t)
        if np.linalg.norm(s) < 1e-6:
            continue
        s = s / np.linalg.norm(s) * (1 if (k // every) % 2 else -1)
        a = s + 0.5 * t / np.linalg.norm(t) + rng.normal(0, 0.15, 3)
        g = L * rng.uniform(0.85, 1.15)
        out.append(leaf(H[k][0] + s * g * 0.34, n, a, g, g * 0.72))
    return U(out)


def root(surf, pts, ang=None, r0=1.7, r1=0.8, step=1.8, sink=0.25):
    """Strangler root through (u, z) or (x, y) points on a surface, tapering from r0 to r1."""
    H = surf.path(pts, ang, step)
    r1 = max(r1, fdm_pick(0.6, 0.8))
    rs = np.linspace(r0, r1, len(H))
    return _tube([q - n * r * sink for (q, n), r in zip(H, rs)], rs, 12)


def litter(surf, areas, n, rng, L=(2.6, 3.8)):
    """n fallen leaves on the ground inside the rectangles (x0, x1, y0, y1)."""
    A = np.array([(a[1] - a[0]) * (a[3] - a[2]) for a in areas])
    xy = []
    for _ in range(n):
        a = areas[rng.choice(len(areas), p=A / A.sum())]
        xy.append((rng.uniform(a[0], a[1]), rng.uniform(a[2], a[3])))
    out = []
    for h in surf.down(xy):
        if h and h[1][2] > 0.8 and h[0][2] < PH + 2.2:
            g = rng.uniform(*L)
            out.append(leaf(h[0], h[1], (rng.normal(), rng.normal(), 0), g, g * rng.uniform(0.5, 0.7)))
    return U(out) if out else Manifold()


def _blade(L, W, t, el, droop):
    """Upright leaf blade from the origin along +Y: rises at el degrees, then droops towards a blunt tip."""
    a = math.radians(el)
    m = (0.0, L * 0.58 * math.cos(a), L * 0.58 * math.sin(a))
    e = (0.0, m[1] + L * 0.42 * math.cos(a - droop), m[2] + L * 0.42 * math.sin(a - droop))
    v = lambda e: t / max(math.cos(e), 0.45)                          # vertical thickness that gives t across the blade
    row = lambda p, w, k, e=a: [(s * w, p[1], p[2] + z) for s in (-1, 1) for z in (-v(e) / 2 - k, v(e) / 2 - k)] + [(0, p[1], p[2] + v(e) / 2 + 0.25)]
    q = (0.0, m[1] * 0.4, m[2] * 0.4)
    return U([hull(row((0, 0, 0), t * 0.5, 0) + row(q, W * 0.42, 0)), hull(row(q, W * 0.42, 0) + row(m, W * 0.5, 0.1)), hull(row(m, W * 0.5, 0.1) + row(e, t * 0.5, 0, a - droop))])


def broadleaf(x, y, z, L, rng, n=6, W=None, el=52.0):
    """Clump of broad pointed leaves on short stems, inner ones steeper."""
    t = fdm_pick(0.9, 1.6)
    W = W or L * 0.5
    out = [lathe([(0, -0.8), (1.5, -0.8), (1.3, 0.4), (0.9, 1.2), (0, 1.2)], x, y, z, 12)]
    a0 = rng.uniform(0, 360)
    for k in range(n):
        g = L * rng.uniform(0.85, 1.1)
        out.append(_blade(g, W, t, el + rng.uniform(-3, 5), 0.75).rotate((0, 0, a0 + 360 * k / n + rng.uniform(-8, 8))).translate((x, y, z + 0.4)))
    out.append(_blade(L * 0.8, W * 0.8, t, 80, 0.5).rotate((0, 0, a0 + 40)).translate((x, y, z + 0.4)))
    return U(out)


def fern(x, y, z, L, rng, n=8):
    """Fern crown: narrow arching fronds with stepped edges round a scaly heart."""
    t = fdm_pick(0.9, 1.2)
    out = [ball(x, y, z + 0.5, 1.4, (1, 1, 1.1), 10)]
    a0 = rng.uniform(0, 360)
    for k in range(n):
        g, el = L * rng.uniform(0.85, 1.1), math.radians(56 if k % 2 else 48)
        fr, p, a = [], np.zeros(3), el
        if config.FDM:                                                # shared node sections (no steps between segments), blunt notches
            W0 = [max(t * 0.6, g * (0.17 - 0.03 * i)) for i in range(4)]
            W1 = [max(t * 0.5, g * (0.09 - 0.02 * i)) for i in range(4)]
            WN = [max(W1[min(j, 3)], W1[max(j - 1, 0)], 0.75 * max(W0[min(j, 3)], W0[max(j - 1, 0)])) for j in range(5)]
            AN = [el] + [el - 0.24 * j + 0.12 for j in range(1, 4)] + [el - 0.24 * 3]
            VN = [t / max(math.cos(e), 0.45) for e in AN]
        for i in range(4):
            q = p + g * 0.27 * np.array([0, math.cos(a), math.sin(a)])
            w0, w1 = max(t * 0.6, g * (0.17 - 0.03 * i)), max(t * 0.5, g * (0.09 - 0.02 * i))
            v = t / max(math.cos(a), 0.45)
            sec = ((p, w1, v), (p * 0.55 + q * 0.45, w0, v), (q, w1, v)) if not config.FDM else ((p, WN[i], VN[i]), (p * 0.55 + q * 0.45, w0, v), (q, WN[i + 1], VN[i + 1]))
            fr.append(hull([(s * w, *(c[1:] + (0, dz))) for c, w, vv in sec for s in (-1, 1) for dz in (-vv / 2, vv / 2)]))
            p, a = q, a - 0.24
        out.append(U(fr).rotate((0, 0, a0 + 360 * k / n)).translate((x, y, z + 0.6)))
    return U(out)


def bloom(p, n, r=1.5):
    """Five-petalled flower on a surface point p facing n."""
    n = np.asarray(n, float) / np.linalg.norm(n)
    u = np.cross(n, (0.0, 0.0, 1.0) if abs(n[2]) < 0.9 else (1.0, 0.0, 0.0))
    u /= np.linalg.norm(u)
    v = np.cross(n, u)
    p = np.asarray(p, float)
    pt = [ball(*(p + r * 0.62 * (math.cos(a) * u + math.sin(a) * v)), r * 0.52, seg=10) for a in np.arange(5) * 2 * math.pi / 5 + 0.3]
    return U(pt + [ball(*(p + n * r * 0.3), r * 0.55, seg=12)])


def garland(pts, n, every=2, r=None):
    """Cord of buds through points, with a flower facing n at every `every`-th point."""
    r = r or fdm_pick(0.65, 0.75)
    return U([_tube([tuple(p) for p in pts], [r] * len(pts), 8)] + [bloom(p, n, 1.35) for p in pts[::every]] + [ball(*p, r * 1.4, seg=10) for p in pts[1::every]])


def sag(a, b, drop, k=6):
    a, b = np.asarray(a, float), np.asarray(b, float)
    return [a + (b - a) * t - np.array([0, 0, 4 * drop * t * (1 - t)]) for t in np.linspace(0, 1, k + 1)]


# ------------------------------------------------------------------ stonework
def flags(x0, x1, y0, y1, z, rng, size=7.0, g=None, dep=0.4):
    """Cutters: joints of a flagged floor whose top is at z."""
    g = g or fdm_pick(0.35, 0.55)
    n = max(1, int(round((y1 - y0) / size)))
    ys = np.linspace(y0, y1, n + 1)
    out = [box(x0, x1, y - g / 2, y + g / 2, z - dep, z + 1) for y in ys[1:-1]]
    for a, b in zip(ys[:-1], ys[1:]):
        x = x0 + rng.uniform(0.45, 1.0) * size
        while x < x1 - 0.4 * size:
            out.append(box(x - g / 2, x + g / 2, a, b, z - dep, z + 1))
            x += rng.uniform(0.8, 1.35) * size
    return U(out) if out else Manifold()


def course_joints(L, z0, z1, rng, course=4.4, length=8.0, dep=0.35, slope=0.0, g=None):
    """Cutters: block joints in a face (face-local), which may recede by slope per mm of height."""
    g = g or fdm_pick(0.35, 0.55)
    n = max(1, int(round((z1 - z0) / course)))
    zs = np.linspace(z0, z1, n + 1)
    Y = lambda z: slope * (z - z0)
    bar = lambda ua, ub, za, zb: hull([(u, y + Y(z), z) for u in (ua, ub) for z in (za, zb) for y in (-1.5, dep)])
    out = [bar(-L / 2 - 1, L / 2 + 1, z - g / 2, z + g / 2) for z in zs[1:-1]]
    for i, (a, b) in enumerate(zip(zs[:-1], zs[1:])):
        u = -L / 2 + length * (0.5 if i % 2 else 0.95) * rng.uniform(0.85, 1.15)
        while u < L / 2 - 2.2:
            out.append(bar(u - g / 2, u + g / 2, a, b))
            u += length * rng.uniform(0.85, 1.2)
    return U(out) if out else Manifold()


def ring_joints(x, y, r, z0, z1, rng, course=4.4, n=14, dep=0.35):
    """Cutters: block joints round a cylindrical wall of radius r."""
    g = fdm_pick(0.35, 0.55)
    k = max(1, int(round((z1 - z0) / course)))
    zs = np.linspace(z0, z1, k + 1)
    if config.FDM:                                                    # FDM: V joints, as in course_joints
        d = max(dep, 0.45)
        out = [lathe([(r - d, z), (r + 2, z - 2 - d), (r + 2, z + 2 + d)], x, y, 0, 96) for z in zs[1:-1]]
        for i, (a, b) in enumerate(zip(zs[:-1], zs[1:])):
            for j in range(n):
                out.append(turn(hull([(e, q, zz) for zz in (a, b) for q, e in ((-r + d, 0.0), (-r - 2, -2 - d), (-r - 2, 2 + d))]), x, y, 360 / n * (j + 0.5 * (i % 2)) + rng.uniform(-3, 3)))
        return U(out)
    out = [cyl(x, y, z - g / 2, r + 2, g, config.seg(96)) - cyl(x, y, z - g, r - dep, 2 * g, config.seg(96)) for z in zs[1:-1]]
    for i, (a, b) in enumerate(zip(zs[:-1], zs[1:])):
        for j in range(n):
            out.append(turn(box(-g / 2, g / 2, -r - 2, -r + dep, a, b), x, y, 360 / n * (j + 0.5 * (i % 2)) + rng.uniform(-3, 3)))
    return U(out)


def step_fret(u, z, s, y0, y1, flip=1):
    """Stepped hook motif, about 2 s wide and 1.6 s tall, centred on (u, z)."""
    b = lambda a0, a1, c0, c1: box(u + min(flip * a0, flip * a1) * s, u + max(flip * a0, flip * a1) * s, y0, y1, z + c0 * s, z + c1 * s)
    if 0.5 * s < fdm_pick(0.7, 1.1):                                  # too small for three bars: two
        return U([b(-1.0, 1.0, -0.8, 0.05), b(0.1, 1.0, 0.04, 0.8)])
    return U([b(-1.0, 1.0, -0.8, -0.3), b(-0.35, 1.0, -0.31, 0.22), b(0.35, 1.0, 0.21, 0.8)])


def tier(r, z0, z1, motif="stud", rng=None, skip=(), talud=0.4, sides=("front", "right", "back", "left")):
    """Platform step on rectangle r from z0 to z1: sloped, jointed base; projecting panel with a sunk field of
    carved studs or stepped hooks. skip: {side: (u0, u1)} stretches left plain behind a stair."""
    rng = rng or np.random.default_rng(1)
    skip = dict(skip)
    h = z1 - z0
    zt = z0 + talud * h
    a = 0.45 * (zt - z0)
    rb, rt = inset(r, a), inset(r, max(0.0, a - 0.9))
    m = U([box(*r, z0 - 0.3, z0 + 0.8), frustum(r, z0 + 0.79, rb, zt), frustum(rb, zt - 0.01, rt, zt + 0.9), box(*rt, zt + 0.89, z1)])
    cuts, adds = [], []
    za, zb = zt + 1.8, z1 - 1.2
    for s in sides:
        L = side_len(s, rt)
        spans = [(-L / 2 + 1.5, L / 2 - 1.5)]
        if s in skip:
            c, d = skip[s]
            spans = [(-L / 2 + 1.5, c), (d, L / 2 - 1.5)]
        cuts.append(on_side(course_joints(side_len(s, r), z0 + 0.8, zt, rng, 99, 7.5, 0.35, a / (zt - z0 - 0.8)), s, r))
        for c, d in spans:
            if d - c < 4:
                continue
            cuts.append(on_side(box(c, d, -1, 0.7, za, zb), s, rt))
            k = max(1, int(round((d - c) / ((zb - za) * 2.0))))
            for i in range(k):
                u = c + (i + 0.5) * (d - c) / k
                q = (zb - za) / 2
                fret = motif == "fret" or (motif == "mixed" and i % 2)
                if fret and 0.76 * q / 0.8 * 0.98 >= fdm_pick(0.0, 1.05):   # FDM: hooks with bars under 1 mm become studs
                    p = step_fret(u, (za + zb) / 2, q / 0.8 * 0.98, 0.1, 1.0, 1 if u > 0 else -1)
                else:
                    p = cyl_y(u, (za + zb) / 2, q * 0.86, 0.1, 1.0, 20)
                    if 0.5 * q > fdm_pick(0.65, 1.05):
                        p = p - cyl_y(u, (za + zb) / 2, q * 0.36, -1, 0.45, 12)
                adds.append(on_side(p, s, rt))
    return U([D(m, cuts)] + adds)


def stair(x, w, y0, z0, y1, z1, n, bal=2.4, up=1.5):
    """Stair rising towards +Y from (y0, z0) to (y1, z1) in n steps, w wide between sloped balustrades."""
    dy, dz = (y1 - y0) / n, (z1 - z0) / n
    nose = fdm_pick(0.3, 0.4)
    st = [box(x - w / 2 - 0.1, x + w / 2 + 0.1, y0 + k * dy, y1 + 0.5, z0 - 0.4, z0 + (k + 1) * dz) for k in range(n)]
    cut = [box(x - w / 2, x + w / 2, y0 + (k + 1) * dy - nose, y0 + (k + 1) * dy, z0 + (k + 1) * dz - 0.3, z0 + (k + 1) * dz + 0.01) for k in range(n - 1)]
    out = [D(U(st), cut) if dy > 1.9 else U(st)]
    for s in (-1, 1):
        a, b = sorted((x + s * w / 2, x + s * (w / 2 + bal)))
        out.append(hull([(q, y, z) for q in (a, b) for y, z in ((y0 - 0.8, z0 - 0.4), (y0 - 0.8, z0 + dz + up), (y1 - 2.0, z1 + up), (y1 + 0.5, z1 + up), (y1 + 0.5, z0 - 0.4))]))
        c = (a + b) / 2
        out.append(hull([(c + q * 0.6, y, z + e) for q in (-1, 1) for y, z in ((y0 + 0.4, z0 + dz + up), (y1 - 2.0, z1 + up)) for e in (-0.5, 0.45)]))      # raised spine
    return U(out)


def corbel(u, z0, w, h, y0, y1, grow=0.0, n=4, top=None):
    """Corbelled opening: jambs, then n courses stepping in (2 up for 1.2 in at least) under a flat capstone."""
    a = w / 2 + grow
    top = (top if top is not None else w * 0.3) / 2 + grow * 0.6
    if config.FDM:                                                    # FDM: no courses narrower than 0.8 mm
        n = max(1, min(n, int((a - top) / 0.8)))
    dx = (a - top) / n
    dz = max(1.35 * dx, 1.2)
    zj = z0 + h - n * dz
    m = [box(u - a, u + a, y0, y1, z0, zj + grow * 0.5)]
    for k in range(n):                                                # each step's soffit is chamfered at 45 degrees
        o, i = a - k * dx, a - (k + 1) * dx
        zk = zj + k * dz + grow * 0.5
        m.append(hull([(u + s * q, y, z) for s in (-1, 1) for y in (y0, y1) for q, z in ((o, zk - 0.01), (o, zk + dz - dx), (i, zk + dz))]))
    return U(m) if grow == 0 else U(m + [box(u - top, u + top, y0, y1, z0, z0 + h + grow)])


def corbel_frame(u, z0, w, h, y0, y1, p=0.8, t=2.0, rng=None, sill=False):
    """Raised block surround of a corbelled opening, with joints and a carved lintel disc; cut the opening after."""
    m = corbel(u, z0, w, h, y0 - p, y1, grow=t)
    g = fdm_pick(0.35, 0.55)
    js = [box(u - w, u + w, y0 - p - 1, y0 - p + 0.4, z - g / 2, z + g / 2) for z in np.arange(z0 + 4.4, z0 + h - w * 0.35, 4.4)]
    m = D(m, js)
    return U([m, box(u - w / 2 - t - 0.6, u + w / 2 + t + 0.6, y0 - p - 0.5, y1, z0 - 1.6, z0 + 0.02)]) if sill else m


# ------------------------------------------------------------------ carvings (face-local, y0 = front, y1 = back)
def sun_disk(u, z, r, y0, y1, rays=16):
    """Sun: blunt rays round a rim, and a calm face with heavy lids and a ring in the nose."""
    m = [cyl_y(u, z, r * 0.74, y0 + 0.4, y1, config.seg(48))]
    wm = fdm_pick(0.5, 0.75)
    rays = min(rays, 2 * int(math.pi * 0.75 * r / (3.4 * wm)))
    for k in range(rays):
        a = 2 * math.pi * k / rays
        l = r if k % 2 == 0 else r * 0.9
        wd = r * (0.13 if k % 2 == 0 else 0.1)
        wd = max(wd, wm)
        c, s = math.cos(a), math.sin(a)
        wt = wd * fdm_pick(0.72, 0.95)                                # FDM: blunter tips
        m.append(hull([(u + q * c - e * s, y, z + q * s + e * c) for y in (y0 + 0.5, y1) for q, e in ((r * 0.6, wd * 1.2), (r * 0.6, -wd * 1.2), (l, wt), (l, -wt))]))
    m.append(cyl_y(u, z, r * 0.74, y0, y1, config.seg(48)) - cyl_y(u, z, r * 0.74 - max(fdm_pick(0.75, 1.1), r * 0.1), y0 - 1, y1 + 1, config.seg(48)))
    if r < fdm_pick(3.2, 5.6):                                        # small suns: a plain boss for the face
        return U(m + [ball(u, y0 + 0.5, z, r * 0.36, (1, 0.8, 1), 16)])
    f = max(r * 0.075, fdm_pick(0.45, 0.6))
    bt = max(0.0, fdm_pick(0.0, 1.2) / r - 0.1)                       # FDM: brows at least 1.2 mm tall
    e = [hull([(u + s * a * r, y, z + b * r) for y in (y0 - 0.2, y1) for a, b in ((0.1, 0.2), (0.42, 0.26), (0.42, 0.36 + bt), (0.1, 0.34 + bt))]) for s in (-1, 1)]        # brows
    e += [cyl_y(u + s * r * 0.26, z + r * 0.06, f * 1.3, y0 - 0.2, y1, 14) for s in (-1, 1)]
    e += [hull([(u + a * r, y, z + b * r) for y in (y0 - 0.4, y1) for a, b in ((-0.07, 0.24), (0.07, 0.24), (0.13, -0.16), (-0.13, -0.16))])]
    e += [box(u - r * 0.26, u + r * 0.26, y0 - 0.1, y1, z - r * 0.42, z - r * 0.42 + 2 * f)]
    return U(m + e)


def jaguar_mask(u, z, s, y0, y1):
    """Jaguar face, about 2 s wide: round ears, heavy brow, spotted cheeks, open snarl with fangs."""
    cb = -0.76 - max(0.14, fdm_pick(0.0, 1.2) / s)                    # chin under the snarl: at least 1.2 mm in FDM
    m = [hull([(u + a * s, y, z + b * s) for y in (y0 + 0.5, y1) for a, b in ((-0.9, 0.55), (0.9, 0.55), (1.0, -0.1), (0.6, cb), (-0.6, cb), (-1.0, -0.1))])]
    m += [cyl_y(u + q * s * 0.78, z + s * 0.72, s * 0.33, y0 + 0.4, y1, 18) for q in (-1, 1)]
    if 0.2 * s > fdm_pick(0.6, 1.05):
        m = [D(U(m), [cyl_y(u + q * s * 0.78, z + s * 0.74, s * 0.13, y0 - 1, y0 + 0.9, 12) for q in (-1, 1)])]
    bh = max(0.0, fdm_pick(0.35, 0.55) - 0.1 * s) / s
    m += [hull([(u + q * a * s, y, z + b * s) for y in (y0, y1) for a, b in ((0.14, 0.22 + bh), (0.8, 0.46 + bh), (0.8, 0.26 - bh), (0.14, 0.0 - bh))]) for q in (-1, 1)]                 # brows
    m += [hull([(u + a * s, y, z + b * s) for y, k in ((y0 - 0.5, 1.0), (y1, 1.1)) for a, b in ((-0.3 * k, 0.05), (0.3 * k, 0.05), (0.42 * k, -0.36), (-0.42 * k, -0.36))])]          # muzzle
    m += [ball(u + q * s * 0.44, y0 + 0.3, z + s * 0.02, max(0.55, s * 0.13), (1, 1, 1), 12) for q in (-1, 1)]                                              # eyes
    small = config.FDM and s < 3.2                                    # FDM: small masks keep a closed snarl and no spots
    m += [] if small else [ball(u + q * a * s, y0 + 0.5, z + b * s, max(fdm_pick(0.5, 0.65), s * 0.1), (1, 0.8, 1), 10) for q in (-1, 1) for a, b in ((0.76, -0.2), (0.62, -0.52))]
    mouth = hull([(u + a * s, y, z + b * s) for y in (y0 - 2, y0 + 1.0) for a, b in ((-0.44, -0.44), (0.44, -0.44), (0.34, -0.76), (-0.34, -0.76))])
    fw = max(0.13 * s, fdm_pick(0.5, 0.65))
    fang = [hull([(u + q * 0.3 * s + a * fw, y, z + b * s) for y in (y0 + 0.1, y1) for a, b in ((-1, -0.4), (1, -0.4), (0.8, -0.78), (-0.8, -0.78))]) for q in (-1, 1)]
    return U([U(m) if small else D(U(m), [mouth])] + (fang if s > fdm_pick(1.6, 3.0) else []))


def serpent_band(u0, u1, z, h, y0, y1, flip=1):
    """Undulating serpent relief filling a strip u0..u1, h tall and centred on z, head at the u1 end (flip = 1)."""
    L = u1 - u0
    r = max(h * 0.17, fdm_pick(0.6, 0.75))
    k = max(1, int(round(L / (h * 1.9))))
    t = np.linspace(0, 1, 12 * k + 1)
    pt = [((u0 + r + (L - 2.6 * r) * q) if flip > 0 else (u1 - r - (L - 2.6 * r) * q), z + (h / 2 - r) * math.sin(2 * math.pi * k * q + 0.3)) for q in t]
    seg = [cyl_y(a, b, r, y0, y1, 12) for a, b in pt]
    m = [Manifold.batch_hull([a, b]) for a, b in zip(seg[:-1], seg[1:])]
    a, b = pt[-1]
    m.append(hull([(a + flip * c * r, y, b + e * r) for y in (y0 - 0.4, y1) for c, e in ((-1.4, -1.5), (-1.4, 1.7), (0.4, 1.5), (1.5, 0.5), (1.5, -0.9), (0, -1.5))]))
    m.append(ball(a - flip * 0.2 * r, y0 - 0.3, b + 0.5 * r, max(0.45, 0.4 * r), seg=10))
    return U(m)


def serpent_head(x, y, z, s=1.0, ang=0.0):
    """Serpent head at the foot of a balustrade, snout towards local -Y: open jaws, fangs, plumed crest. The foot
    of the neck is at y, about 6 s long, 5 s wide and 6 s tall."""
    P = lambda pts: hull([(q * a * s, b * s, c * s) for q in (-1, 1) for a, b, c in pts])
    m = [P([(2.0, 1.5, -0.3), (2.0, 1.5, 5.0), (2.0, -1.2, 5.2), (2.2, -1.6, 2.4), (2.2, -1.6, -0.3)]),                                  # skull and neck
         P([(2.0, -1.0, -0.3), (1.6, -5.4, -0.3), (1.6, -5.4, 0.9), (2.0, -1.0, 1.5)]),                                             # lower jaw
         P([(2.0, -1.0, 5.0), (2.1, -1.0, 2.6), (1.7, -4.6, 2.7), (1.5, -5.6, 3.3), (1.3, -5.6, 4.6), (1.6, -3.0, 4.7)]),                      # upper jaw
         P([(1.2, -1.0, 1.0), (1.2, -1.0, 3.0), (0.8, -3.2, 2.9), (0.8, -4.0, 0.7)])]                                               # tongue and throat
    m += [ball(q * 1.75 * s, -2.2 * s, 4.5 * s, 0.85 * s, seg=14) for q in (-1, 1)] + [ball(q * 0.7 * s, -5.2 * s, 4.6 * s, 0.6 * s, seg=12) for q in (-1, 1)]
    m += [hull([((q * 1.25 + a) * s, b * s, c * s) for a, b, c in ((-0.45, -5.2, 3.2), (0.45, -5.2, 3.2), (-0.45, -4.3, 3.0), (0.45, -4.3, 3.0), (-0.35, -5.1, 0.6), (0.35, -5.1, 0.6), (0.35, -4.5, 0.6), (-0.35, -4.5, 0.6))]) for q in (-1, 1)]
    for k, (a, h) in enumerate(((-62, 2.6), (-31, 3.2), (0, 3.6), (31, 3.2), (62, 2.6))):                                                 # crest plumes
        m.append(hull([(w, b, c) for w, b, c in ((-0.6, -0.4, 0), (0.6, -0.4, 0), (-0.6, 1.2, 0), (0.6, 1.2, 0), (-0.75, 0.1, h * 0.65), (0.75, 0.1, h * 0.65), (-0.75, 1.3, h * 0.65), (0.75, 1.3, h * 0.65), (0, 0.6, h), (0, 1.3, h))]).rotate((0, a, 0)).scale((s, s, s)).translate((0, 0, 3.9 * s)))
    return turn(U(m).translate((0, 0, 0)), 0, 0, ang).translate((x, y, z))


# ------------------------------------------------------------------ furnishings
def bowl(x, y, z, r=2.0, h=1.7, fill="fruit"):
    """Offering bowl heaped with fruit or maize dough balls."""
    m = [lathe([(0, -0.3), (r * 0.62, -0.3), (r * 0.6, 0.3), (r, h * fdm_pick(0.6, 0.35)), (r, h), (0, h)], x, y, z, 20)]
    q = max(r * 0.42, fdm_pick(0.6, 0.75))
    m += [ball(x + 0.48 * r * math.cos(a), y + 0.48 * r * math.sin(a), z + h + q * 0.25, q, seg=10) for a in np.arange(4) * math.pi / 2 + 0.4] + [ball(x, y, z + h + q * 0.95, q, seg=10)]
    return U(m)


def jar(x, y, z, r=2.0, h=5.0):
    """Painted jar: round belly, two carved bands, thick lip."""
    if config.FDM:                                                    # straight collar: no flared lip, bands or mouth thinner than 1 mm
        return lathe([(0, -0.3), (r * 0.6, -0.3), (r * 0.95, h * 0.28), (r, h * 0.45), (r * 0.85, h * 0.68), (r * 0.62, max(h * 0.72, h - 1.2)), (r * 0.62, h), (0, h)], x, y, z, 24)
    m = lathe([(0, -0.3), (r * 0.6, -0.3), (r * 0.95, h * 0.28), (r, h * 0.45), (r * 0.85, h * 0.68), (r * 0.55, h * 0.8), (r * 0.6, h * 0.9), (r * 0.78, h), (0, h)], x, y, z, 24)
    return D(m, [cyl(x, y, z + h * c, r * 2, 0.35, 24) - cyl(x, y, z + h * c - 1, r - 0.25, 3, 24) for c in ((0.34, 0.56) if h * 0.22 > 1.0 else (0.42,))] + [lathe([(0, 0), (r * 0.3, 0), (r * 0.42, 1.3), (0, 1.3)], x, y, z + h - 1.0, 14)])


def brazier(x, y, z, h=7.0, r=2.8, rng=None):
    """Stone brazier: waisted pedestal, bowl with a studded rim, blunt flame tongues."""
    m = [lathe([(0, -0.3), (r * 0.8, -0.3), (r * 0.8, 0.8), (r * 0.5, 1.6), (r * 0.5, h - r * 0.75), (r, h - r * 0.2), (r, h + 0.7), (0, h + 0.7)], x, y, z, 24)]
    m += [ball(*polar(x, y, r, a), z + h + 0.2, fdm_pick(0.55, 0.7), seg=10) for a in range(0, 360, 60)]
    for k, (a, d, f) in enumerate(((0, 0.0, 5.6), (20, 0.42, 3.8), (140, 0.42, 4.4), (260, 0.42, 3.4))):
        px, py = polar(x, y, d * r, a)
        qx, qy = polar(x, y, d * r * 1.35, a + 50)
        m.append(Manifold.batch_hull([ball(px, py, z + h + 0.7, 1.15, seg=10), ball((px + qx) / 2, (py + qy) / 2, z + h + 0.7 + f * 0.5, 1.0, seg=10), ball(qx * 0.4 + px * 0.6, qy * 0.4 + py * 0.6, z + h + 0.7 + f, fdm_pick(0.45, 0.6), seg=8)]))
    return U(m)


# ------------------------------------------------------------------ pole-and-thatch dwellings (batch 3)
def rring(cx, cy, ax, ay, d, z, k=8):
    """Points at height z of the plan outline offset by d from the core rectangle |x| <= ax, |y| <= ay (centred on
    (cx, cy)): a rounded rectangle for d > 0 (a stadium when ay = 0), the shrunk rectangle for d < 0."""
    if d <= 0:
        bx, by = max(ax + d, 0.0), max(ay + d, 0.0)
        return [(cx + sx * bx, cy + sy * by, z) for sx in (-1, 1) for sy in (-1, 1)]
    out = []
    for sx, sy, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for i in range(k + 1):
            a = math.radians(a0 + 90 * i / k)
            out.append((cx + sx * ax + d * math.cos(a), cy + sy * ay + d * math.sin(a), z))
    return out


def rpath(cx, cy, ax, ay, d, step):
    """(x, y, nx, ny) samples about `step` apart round the outline rring(..., d), with outward normals."""
    segs = []
    for (sx, sy, a0) in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        segs.append(("arc", sx * ax, sy * ay, a0))
    out = []
    for i, (_, x0, y0, a0) in enumerate(segs):
        n = max(1, int(round(d * math.pi / 2 / step)))
        for j in range(n):
            a = math.radians(a0 + 90 * j / n)
            out.append((cx + x0 + d * math.cos(a), cy + y0 + d * math.sin(a), math.cos(a), math.sin(a)))
        a1 = math.radians(a0 + 90)
        nx, ny = math.cos(a1), math.sin(a1)
        _, x1, y1, _ = segs[(i + 1) % 4]
        L = math.hypot(x1 - x0, y1 - y0)
        m = int(L // step)
        for j in range(m):
            t = (j + 0.5) / m
            out.append((cx + x0 + (x1 - x0) * t + d * nx, cy + y0 + (y1 - y0) * t + d * ny, nx, ny))
    return out


def _slab(cx, cy, ax, ay, d, z0, z1, k=8):
    return hull(rring(cx, cy, ax, ay, d, z0, k) + rring(cx, cy, ax, ay, d, z1, k))


def palm_thatch(cx, cy, ax, ay, ri, zw, H, rng, wall=3.0, oe=3.0, course=3.2, top=None, fronds=0.0):
    """Steep palm-thatch roof over a wall whose inner face is rring(..., ri) and whose top is at zw (wall >= 2.8 thick).
    Returns (roof, kerb, info). kerb: ring to add on the wall top (1.4 wide, upright to 1.0 mm, then a 45-degree
    chamfer); the roof's hollow fits over it and then keeps narrowing at 45 degrees, so the roof centres itself and
    prints upright. The eave soffit rises at 45 degrees from the wall face; the roof is laid in sawtooth courses whose
    butts are bevelled underneath at 45 degrees and end in a short upright drip face. H: eave to ridge. top: outline offset at the
    ridge (default: a 1 mm ridge round the core, or a blunt point over a square core). fronds: spacing of palm leaflets laid
    down-slope on each course (0 = none)."""
    g = CLEAR + 0.1
    ro = ri + wall
    kb = 1.4
    kerb = U([_slab(cx, cy, ax, ay, ri + kb, zw - 0.01, zw + 1.0), hull(rring(cx, cy, ax, ay, ri + kb, zw + 0.99) + rring(cx, cy, ax, ay, ri + kb - 0.4, zw + 1.4))]) \
        - _slab(cx, cy, ax, ay, ri, zw - 1, zw + 2)
    rh = ri + kb + g
    ze, re = zw + oe, ro + oe
    rt = top if top is not None else (1.0 - min(ax, ay))
    zr = ze + H
    a, dr = 0.9, fdm_pick(0.5, 0.8)                                   # butt overhang, upright drip face
    S = lambda z: re - a + (rt - re) * (z - ze) / H                   # thatch under the butts; the butts reach out to re
    core = hull((rring(cx, cy, ax, ay, ro, zw) if oe > 0 else []) + rring(cx, cy, ax, ay, S(ze), ze) + rring(cx, cy, ax, ay, rt, zr))
    n = max(2, int(round(H / fdm_pick(course, course + 0.6))))
    zs = [ze + H * i / n for i in range(n + 1)]
    crs = []
    for z0, z1 in zip(zs[:-2], zs[1:-1]):                             # 45-degree bevel, drip face, then up to the next course
        crs.append(hull(rring(cx, cy, ax, ay, S(z0), z0) + rring(cx, cy, ax, ay, S(z0) + a, z0 + a) + rring(cx, cy, ax, ay, S(z0) + a, z0 + a + dr) +
                        rring(cx, cy, ax, ay, S(z1), z1)))
    cut = []
    hol = U([_slab(cx, cy, ax, ay, rh, zw - 1.0, zw + 1.0), hull(rring(cx, cy, ax, ay, rh, zw + 0.99) + rring(cx, cy, ax, ay, -min(ax, ay) + 0.0, zw + 1.0 + rh + min(ax, ay)))])
    lv = []
    if fronds:
        for z0, z1 in zip(zs[:-2], zs[1:-1]):
            dR, dZ = S(z0) + a - S(z1), z1 - (z0 + a + dr)
            rm, zm = (S(z0) + a + S(z1)) / 2 - 0.15, (z0 + a + dr + z1) / 2
            if rm <= 0.6:
                continue
            k = math.hypot(dR, dZ)
            for x, y, nx, ny in rpath(cx, cy, ax, ay, rm, fronds):
                n = (nx * dZ / k, ny * dZ / k, dR / k)
                d = (nx * dR + rng.normal(0, 0.15), ny * dR + rng.normal(0, 0.15), -dZ)
                lv.append(leaf((x - nx * 0.08 * dR, y - ny * 0.08 * dR, zm + 0.12 * dZ), n, d, k * 0.7, fdm_pick(1.9, 2.3)))
    roof = D(U([core] + crs + lv), cut + [hol])
    info = {"ze": ze, "zr": zr, "re": re, "S": S, "a": a, "zs": zs}
    return roof, kerb, info


def pole_daub_wall(cx, cy, ax, ay, ri, ro, z0, z1, rng, band=7.0, keep=None):
    """Pole-and-daub wall between outlines ri and ro from z0 to z1: smooth daub with fallen patches below, a band of
    bare upright poles under the eave, pole ribs on the inner face. keep(x, y): False where no rib groove may go (doors)."""
    m = _slab(cx, cy, ax, ay, ro, z0, z1) - _slab(cx, cy, ax, ay, ri, z0 - 1, z1 + 1)
    rp = fdm_pick(0.75, 0.85)
    zb = z1 - band
    cuts = [_slab(cx, cy, ax, ay, ro + 2, zb, z1 + 1) - _slab(cx, cy, ax, ay, ro - 2 * rp + 0.2, zb - 1, z1 + 2)]
    poles = [cyl(x - nx * rp, y - ny * rp, zb - 0.5, rp, z1 - zb + 0.5, 12) for x, y, nx, ny in rpath(cx, cy, ax, ay, ro, 2 * rp + fdm_pick(0.35, 0.5))]
    for x, y, nx, ny in rpath(cx, cy, ax, ay, ri, fdm_pick(2.4, 3.0)):  # pole ribs inside: grooves between them
        if keep is not None and not keep(x, y):
            continue
        g = fdm_pick(0.4, 0.55)
        cuts.append(hull([(x + nx * e - ny * w, y + ny * e + nx * w, z) for e in (-1.0, 0.35) for w in (-g / 2, g / 2) for z in (z0 + 0.4, z1 - 0.6)]))
    pts = rpath(cx, cy, ax, ay, ro, 9.0)
    for i in rng.choice(len(pts), size=min(5, len(pts)), replace=False):  # daub fallen away in patches
        x, y, nx, ny = pts[i]
        zc = rng.uniform(z0 + 4, zb - 4)
        w, h = rng.uniform(2.4, 3.6), rng.uniform(2.2, 3.4)
        cuts.append(hull([(x + nx * e - ny * u * w, y + ny * e + nx * u * w, zc + v * h) for e in (-0.5, 1.0)
                          for u, v in ((-1, 0), (-0.5, 0.8), (0.6, 0.9), (1, 0.1), (0.4, -0.8), (-0.6, -0.7))]))
    return U([D(m, cuts)] + poles)


def three_stone_hearth(x, y, z, r=3.2, rng=None):
    """Three hearth stones round a bed of ash and embers, a clay griddle resting on them."""
    rng = rng or np.random.default_rng(3)
    m = [cyl(x, y, z - 0.3, r * 0.95, 0.75, 24)]
    a0 = rng.uniform(0, 120)
    m += [ball(*polar(x, y, r * 0.78, a0 + 120 * k), z + 0.9, 1.25, (1.1, 1.0, 1.0), 14) for k in range(3)]
    m += [ball(x + rng.uniform(-1, 1), y + rng.uniform(-1, 1), z + 0.3, fdm_pick(0.55, 0.7), seg=8) for _ in range(4)]
    m.append(lathe([(0, 0), (r * 0.9, 0), (r * 0.95, 0.7), (r * 0.85, 1.4), (0, 1.2)], x, y, z + 2.0, 28))   # griddle
    return U(m)


def metate(x, y, z, ang=0.0, L=7.0):
    """Grinding stone on three stubby legs with its hand stone lying on it, rising towards the back."""
    s = hull([(a, b, c) for a, b, c in ((-L / 2, -2.4, 1.6), (L / 2, -2.4, 1.6), (-L / 2, 2.4, 2.4), (L / 2, 2.4, 2.4),
                                         (-L / 2 + 0.5, -2.0, 0.2), (L / 2 - 0.5, -2.0, 0.2), (-L / 2 + 0.5, 2.0, 0.8), (L / 2 - 0.5, 2.0, 0.8))])
    legs = [lathe([(0, -0.2), (1.0, -0.2), (0.8, 1.6), (0, 1.6)], q, w, 0, 12) for q, w in ((-L / 2 + 1.2, -1.4), (L / 2 - 1.2, -1.4), (0, 1.6))]
    mano = Manifold.batch_hull([ball(-L / 2 + 0.6, 0.2, 2.7, 0.85, seg=12), ball(L / 2 - 0.6, 0.2, 2.7, 0.85, seg=12)])
    return U([s] + legs + [mano]).rotate((0, 0, ang)).translate((x, y, z))


# ------------------------------------------------------------------ batch 5: cables and heads
def liana(pts, r=None, strands=2, pitch=3.6, step=0.45, seg=8):
    """Twisted liana cable through 3D points: `strands` strands twisted round the path, about 2 r thick. Each strand is
    at least 1.0 mm thick in FDM mode and the strands overlap, so the cable is one body."""
    r = r or fdm_pick(0.95, 1.1)
    rs = max(0.6 * r, fdm_pick(0.45, 0.55))
    off = max(r - rs, 0.2)
    P = np.array(_dense([tuple(map(float, p)) for p in pts], step))
    T = np.gradient(P, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1), 1e-9)[:, None]
    S = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    out = []
    for k in range(strands):
        Q = []
        for p, t, s in zip(P, T, S):
            e1 = np.cross(t, (0.0, 0.0, 1.0) if abs(t[2]) < 0.9 else (1.0, 0.0, 0.0))
            e1 /= np.linalg.norm(e1)
            e2 = np.cross(t, e1)
            a = 2 * math.pi * (s / pitch + k / strands)
            Q.append(tuple(p + off * (math.cos(a) * e1 + math.sin(a) * e2)))
        out.append(_tube(Q, [rs] * len(Q), seg))
    return U(out)


def stone_head(x, y, z, s=4.0, ang=0.0):
    """Carved stone head (original design) with its chin at z, face to local -Y (turned by ang), about 2.2 s wide and
    2.4 s tall: broad flat face, helmet with a studded forehead band and ear flaps with spools, heavy brows, sunken
    almond eyes, a broad nose and thick lips."""
    fy = -0.84 * s                                                    # face plane
    bh = max(0.2, fdm_pick(0.65, 1.1) / s)                            # brow height, at least 1.1 mm in FDM
    bt = max(1.52, 1.34 + bh)                                         # brow top: the brow stays clear of the eyes
    m = [ball(0, 0, 1.15 * s, s, (0.98, 0.9, 1.18), 40) ^ box(-2 * s, 2 * s, fy, 2 * s, -s, 3 * s)]
    cap = ball(0, 0.04 * s, 1.2 * s, s, (1.06, 0.98, 1.16), 40) ^ box(-2 * s, 2 * s, -2 * s, 2 * s, 1.62 * s, 3 * s)
    m.append(Manifold.batch_hull([cap, m[0] ^ box(-2 * s, 2 * s, -2 * s, 2 * s, 1.3 * s, 1.63 * s)]))                         # helmet, rim chamfered
    m.append(box(-0.94 * s, 0.94 * s, fy - 0.18 * s, 0, 1.52 * s, 1.92 * s) ^ ball(0, 0, 1.2 * s, s, (1.08, 1.06, 1.2), 40))   # forehead band
    rs = max(0.11 * s, fdm_pick(0.4, 0.55))
    m += [ball(u * s, -0.95 * s + 0.08 * abs(u) * s, 1.72 * s, rs, (1, 0.8, 1), 12) for u in (-0.32, 0.0, 0.32)]
    for q in (-1, 1):
        m.append(hull([(q * a * s, b * s, c * s) for a in (0.8, 1.13) for b, c in ((-0.46, 1.5), (0.4, 1.5), (0.36, 0.62), (-0.2, 0.44), (-0.46, 0.62))]))   # ear flap
        m.append(Manifold.cylinder(max(0.14 * s, fdm_pick(0.6, 1.0)), 0.26 * s, 0.26 * s, config.seg(24)).rotate((0, 90 * q, 0)).translate((q * 1.11 * s, -0.04 * s, 1.0 * s)))  # spool
        m.append(hull([(q * a * s, y_, b * s) for y_ in (fy - 0.22 * s, fy + 0.1) for a, b in ((0.08, bt - bh), (0.8, bt - bh), (0.8, bt), (0.08, bt))]))     # brow
    nose = [(q * a * s, fy + b * s, c * s) for q in (-1, 1) for a, b, c in ((0.12, 0.05, 1.38), (0.12, -0.12, 1.3), (0.36, -0.4, 0.8), (0.38, 0.05, 0.72), (0.2, -0.36, 0.7))]
    m.append(hull(nose))
    up = [(q * a * s, fy + b * s, c * s) for q in (-1, 1) for a, b, c in ((0.48, 0.08, 0.56), (0.36, -0.24, 0.64), (0.06, -0.3, 0.68), (0.3, -0.22, 0.5), (0.44, 0.08, 0.48))]
    lo = [(q * a * s, fy + b * s, c * s) for q in (-1, 1) for a, b, c in ((0.42, 0.08, 0.48), (0.3, -0.24, 0.48), (0.06, -0.28, 0.46), (0.24, -0.2, 0.28), (0.36, 0.08, 0.26))]
    parted = not config.FDM and s >= 4.5
    m += [hull(up), hull(lo)] if parted else [hull(up + lo)]                                                                     # lips
    m.append(hull([(q * a * s, b * s, c * s) for q in (-1, 1) for a, b, c in ((0.62, -0.84, 0.1), (0.66, -0.84, 1.05), (0.92, -0.2, 0.3), (0.95, -0.2, 1.05), (0.6, 0.4, 0.0), (0.7, 0.4, 0.9))]))   # jaw: a flat lower face
    m.append(ball(0, fy + 0.2 * s, 0.2 * s, 0.32 * s, (1.3, 0.8, 0.7), 20))                                                     # chin
    m.append(Manifold.batch_hull([m[0] ^ box(-2 * s, 2 * s, -2 * s, 2 * s, 0.25 * s, 0.5 * s), box(-0.75 * s, 0.75 * s, -0.7 * s, 0.7 * s, -0.3 * s, -0.29 * s)]))   # neck
    g = fdm_pick(0.35, 0.55)
    cut = [] if not parted else [box(-0.42 * s, 0.42 * s, fy - s, fy + 0.15 * s, 0.49 * s - g / 2, 0.49 * s + g / 2)]          # lips parted (closed in FDM and on small heads)
    if not config.FDM:                                                # FDM: raised almond eyes instead of sunken ones with pupils
        cut += [ball(q * 0.4 * s, fy, 1.18 * s, 0.26 * s, (1.3, 0.75, 0.55), 20) for q in (-1, 1)]                               # sunken eyes
    else:
        m_eyes = [ball(q * 0.4 * s, fy, 1.18 * s, 0.24 * s, (1.3, 0.6, 0.6), 20) for q in (-1, 1)]
    if 0.09 * s > fdm_pick(0.3, 0.5) and not config.FDM:
        cut += [ball(q * 0.21 * s, fy - 0.37 * s, 0.74 * s, 0.09 * s, seg=10) for q in (-1, 1)]                                  # nostrils
    head = D(U(m), cut)
    if config.FDM:
        return turn(U([head] + m_eyes), x, y, ang).translate((0, 0, z))
    head = U([head] + [ball(q * 0.4 * s, fy + 0.16 * s, 1.18 * s, max(0.1 * s, fdm_pick(0.35, 0.5)), (1.1, 0.8, 1.0), 12) for q in (-1, 1)])   # pupils
    return turn(head, x, y, ang).translate((0, 0, z))
