"""Surface-detail library: displacement fields (mm) for sdf.displace().

Every function maps world points P (N,3) to an outward displacement. Fields that
follow a body part take a frame (origin, axis); u is arc length around the axis
at the nominal radius R0 and v runs DOWN the axis, so overlapping elements
(scales, feathers) overlap toward the ground the way real ones do.
Relief amplitudes default to 0.15-0.4 mm (the printable range for resin minis).
"""
import numpy as np

from sdf import fbm, unit, vnoise


def _frame(axis, ref=(0, -1, 0)):
    a = unit(axis)
    r = np.asarray(ref, float)
    r = r - a * (r @ a)
    if np.linalg.norm(r) < 1e-6:
        r = np.array([1.0, 0, 0]) - a * a[0]
    e1 = unit(r)
    e2 = np.cross(a, e1)
    return a, e1, e2


def cyl_uv(P, origin, axis, R0, ref=(0, -1, 0)):
    """(u, v, rho): u = angle * R0 (0 at ref direction), v = distance down the axis."""
    a, e1, e2 = _frame(axis, ref)
    Q = P - np.asarray(origin, float)
    z = Q @ a
    x, y = Q @ e1, Q @ e2
    th = np.arctan2(y, x)
    return th * R0, -z, np.sqrt(x * x + y * y)


# ------------------------------------------------------------------ organic
def fur(flow=(0, 0, -1), amp=0.25, size=0.55, seed=3):
    """Clumped fur: ridged, elongated noise aligned with the flow direction."""
    a, e1, e2 = _frame(flow, (1, 0, 0) if abs(flow[0]) < 0.9 else (0, 1, 0))

    def fn(P):
        Q = np.stack([P @ a / (size * 2.8), P @ e1 / size, P @ e2 / size], 1)
        n = fbm(Q, 2, seed)
        ridge = 1.0 - np.abs(2.0 * n - 1.0)
        return amp * ridge ** 1.6

    return fn


def spots(scale=1.6, amp=0.1, seed=11, thresh=0.62):
    """Coat pattern (spots/stripes) as a shallow 0.1 mm plateau so it reads under paint."""
    def fn(P):
        n = vnoise(P / scale * np.array([1.0, 1.0, 0.55]), seed)
        return amp * np.clip((n - thresh) * 12.0, 0, 1)

    return fn


def scales(origin, axis, R0, size=1.2, amp=0.25, ref=(0, -1, 0)):
    """Overlapping roof-tile scales pointing down the axis."""
    h = size * 0.72

    def fn(P):
        u, v, _ = cyl_uv(P, origin, axis, R0, ref)
        row = np.floor(v / h)
        uu = u / size + 0.5 * (row % 2)
        fu = uu - np.floor(uu)
        fv = v / h - row
        cx = (fu - 0.5) * 2.0
        edge = 1.0 - 0.38 * cx * cx  # rounded lower edge of each scale
        t = np.clip(fv / edge, 0, 1)
        t = np.where(fv > edge, 0.0, t)
        ridge = 0.25 * np.clip(1 - np.abs(cx) * 3, 0, 1) * t
        return amp * (t ** 0.7 * 0.8 + ridge)

    return fn


def mail(origin, axis, R0, pitch=0.9, amp=0.15, ref=(0, -1, 0), fdm=False):
    """Chainmail: staggered rows of raised rings.
    fdm=True: the rings (0.25 mm bands at the resin pitch) are below a 0.4 mm nozzle, so they become
    staggered domed studs at least 1.8 mm apart and about 1.2 mm across, which still read as mail rows (#86)."""
    if fdm:
        pitch = max(pitch, 1.8)
    r0, w = pitch * 0.33, pitch * 0.14

    def ring(du, dv):
        rho = np.sqrt(du * du + dv * dv)
        if fdm:
            return np.clip(1 - (rho / (r0 + w)) ** 2, 0, 1) ** 0.5
        return np.clip(1 - ((rho - r0) / w) ** 2, 0, 1) ** 0.5

    def fn(P):
        u, v, _ = cyl_uv(P, origin, axis, R0, ref)
        hrow = pitch * 0.5
        row = np.floor(v / hrow)
        best = np.zeros(len(P))
        for dr in (0, 1):
            rr = row + dr
            cu = (np.floor(u / pitch - 0.5 * (rr % 2)) + 0.5 + 0.5 * (rr % 2)) * pitch
            for dc in (-pitch, 0.0, pitch):
                best = np.maximum(best, ring(u - (cu + dc), v - (rr * hrow)))
        return amp * best

    return fn


def quilt(origin, axis, R0, cell=1.4, amp=0.2, ref=(0, -1, 0)):
    """Quilted gambeson: diamond pillows separated by sunken stitch lines."""
    def fn(P):
        u, v, _ = cyl_uv(P, origin, axis, R0, ref)
        a = (u + v) / cell
        b = (u - v) / cell
        fa = 2 * np.abs(a - np.floor(a) - 0.5)
        fb = 2 * np.abs(b - np.floor(b) - 0.5)
        pillow = np.clip((1 - fa ** 4) * (1 - fb ** 4), 0, 1)
        return amp * pillow ** 0.5

    return fn


def cloth_folds(origin, axis, R0, n=9, amp=0.35, top=None, length=10.0, seed=5, wind=0.0, ref=(0, -1, 0)):
    """Vertical folds hanging from `top` (distance down the axis where folds start).

    Amplitude grows toward the hem; `wind` skews the folds sideways (radians of
    twist per unit length) to suggest movement.
    """
    def fn(P):
        u, v, _ = cyl_uv(P, origin, axis, R0, ref)
        s = np.clip((v - (top or 0.0)) / length, 0, 1)
        th = u / R0 + wind * v
        wob = 1.2 * (vnoise(np.stack([th * 1.5, v * 0.25, np.zeros_like(v)], 1), seed) - 0.5)
        f = 0.5 + 0.5 * np.sin(n * th + wob * 3.0 + 0.7 * np.sin(v * 0.4))
        return amp * (0.25 + 0.75 * s ** 0.8) * f ** 1.4

    return fn


def wood_grain(a, b, amp=0.05, seed=7):
    """Longitudinal grain lines on a haft from a to b."""
    a = np.asarray(a, float)
    ax = unit(np.asarray(b, float) - a)

    def fn(P):
        Q = P - a
        t = Q @ ax
        perp = Q - np.outer(t, ax)
        q = np.concatenate([perp * 6.0, (t * 0.35)[:, None]], 1)
        n = fbm(q, 2, seed)
        return amp * (0.5 + 0.5 * np.sin(n * 30.0))

    return fn


def wrap(a, b, pitch=0.45, amp=0.12, ref=(1, 0, 0)):
    """Spiral leather/rope wrap along a grip from a to b."""
    a = np.asarray(a, float)
    ax = np.asarray(b, float) - a

    def fn(P):
        u, v, _ = cyl_uv(P, a, ax, 1.0, ref)
        ph = -v / pitch + u / (2 * np.pi)
        return amp * np.abs(np.sin(np.pi * ph)) ** 0.5

    return fn


def hammered(amp=0.04, size=0.5, seed=9):
    """Faint planishing dents for metal surfaces."""
    def fn(P):
        return -amp * vnoise(P / size, seed)

    return fn


def masked(fn, mask_fn):
    """Apply fn only where mask_fn(P) (soft 0..1) is nonzero."""
    def g(P):
        w = mask_fn(P)
        out = np.zeros(len(P))
        nz = w > 0
        if nz.any():
            out[nz] = fn(P[nz]) * w[nz]
        return out

    return g


def add(*fns):
    def g(P):
        return sum(f(P) for f in fns)

    return g
