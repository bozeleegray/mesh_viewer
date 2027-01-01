"""Jungle Temple City (#120): shared set kit.

  jungle_plate            forest-floor ground plate (SDF): lumpy soil, level areas for buildings and paths.
  Surface                 ray caster on a finished solid, so overgrowth follows whatever it grows on.
  vine, root, leaf        creepers with leaves, strangler roots, single leaves lying on a surface.
  litter                  fallen leaves scattered on a plate.
  bloom                   free-standing flower.
  tier                    one platform step, sloped base under a framed panel with carved studs.
  stair                   steep temple stair between sloped balustrades.
  corbel                  stepped (corbelled) opening outline, 45 degrees or steeper; corbel_frame = its surround.
  course_joints           staggered block joints cut into a flat wall face; ring_joints = the same round a tower.
  flags                   flagstone joints cut into a floor.
  sun_disk, jaguar_mask, serpent_band, step_fret     carved motifs in face-local relief (original designs).
  serpent_head            balustrade-foot serpent head.
  rring                   rounded-rectangle (or stadium) outlines.

The parts that only ported buildings use (plants, furnishings, thatch, cables) are in kits::jungle (dnd-models).

FDM (--fdm): leaves, fronds and blades are at least 1.2 to 1.6 mm thick and fern fronds have blunt notches; jars get a
plain collar instead of a flared lip, bands and mouth; small jaguar masks (under 3.2) keep a closed snarl without spots;
corbel courses are at least 0.8 mm; hooks whose bars would be under 1 mm become studs; ring_joints are V-shaped;
sun-disk rays have blunter tips and the brows are at least 1.2 mm tall.

Face-local frame: u along +X, outward -Y, face plane y = 0. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit.config import fdm_pick
from detailkit.sdf import Func, Noise3
from village.ud_deepworks import frustum, hull, inset, on_side, side_len  # noqa: F401  (part of this kit's interface)
from village.ud_kit import PH, ball, rock
from village.vkit import G, D, U, box, cyl_y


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
