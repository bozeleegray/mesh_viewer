"""Kit for the upright myth figures of #172 (Anubis, Sobek, Pazuzu, Lamashtu, Kusarikku, Humbaba): one
builder for a human-kit body with a swapped head and feet, plus parts several of them share: a placed
(rotated, scaled) primitive, a pair of feathered wings, eagle talons and a scorpion's tail.

Conventions: millimetres, Z up, figures face -Y, x > 0 is the figure's left side.
"""
import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Prim, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import bare_foot_ops
from detailed.griffon import talon_ops
from detailed.gynosphinx import feather_wing_ops
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops


class Xf(Prim):
    """Primitive p placed by world = c + s * R @ local (R a rotation)."""

    def __init__(self, p, R, c, s=1.0):
        self.p, self.R, self.c, self.s = p, np.asarray(R, float), np.asarray(c, float), float(s)
        self.pad = getattr(p, "pad", 0.0) * self.s

    def bbox(self):
        lo, hi = (np.asarray(v, float) for v in self.p.bbox())
        corners = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
        w = self.c + self.s * corners @ self.R.T
        return w.min(0), w.max(0)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X - self.c[0], Y - self.c[1], Z - self.c[2]], -1) @ self.R / self.s
        return self.p(q[..., 0], q[..., 1], q[..., 2]) * self.s


def wing_ops(sx, root, R=np.eye(3), s=1.0, grow=0.14):
    """The Gynosphinx's feathered wing (raised, spread to the side) rooted at `root`, turned by R about the
    root and scaled by s; feather blades thickened by `grow`."""
    out = []
    thick = lambda X, Y, Z: np.full(np.broadcast(X, Y, Z).shape, -grow, np.float32)  # noqa: E731
    for op, p, k in feather_wing_ops(sx, np.zeros(3)):
        if op == "add":
            p = Displace(p, thick, grow + 0.02)
        out.append((op, Xf(p, R, root, s), k * s))
    return out


def talon_feet(J, ground, s=1.0):
    """Eagle feet (`griffon.talon_ops`) under the ankles, with a scaly shank down to them."""
    body = []
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        c = np.array([an[0], an[1], ground + 0.55 * s])
        body.append(("add", Cone(an, c, 0.55 * s, 0.5 * s), 0.2))
        tf = J[("toe", sx)]
        body += [(op, Xf(p, np.eye(3), c, s) if s != 1.0 else p, k) for op, p, k in
                 talon_ops(np.zeros(3) if s != 1.0 else c, tf, False)]
    return body, []


def bare_feet(J, ground, s=0.95):
    body, det = [], []
    for sx in (-1, 1):
        fb, fd = bare_foot_ops(J[("ankle", sx)], J[("toe", sx)], ground, s=s)
        body += fb
        det += fd
    return body, det


def scorpion_tail(root, pts, r0=0.9, r1=0.5):
    """Segmented scorpion tail from root through pts (the last is the base of the sting): a chain of
    swollen segments, a bulb and a curved sting. Returns ops."""
    P = [np.asarray(root, float)] + [np.asarray(p, float) for p in pts]
    ops = []
    n = len(P) - 1
    for i in range(n):
        a, b = P[i], P[i + 1]
        r = r0 + (r1 - r0) * i / max(n - 1, 1)
        ops.append(("add", Cone(a, b, r * 0.8, r * 0.8), 0.15))
        ops.append(("add", Ellipsoid((a + b) / 2, (r, r, np.linalg.norm(b - a) / 2 + r * 0.3), _frame(b - a)), 0.2))
    d = _n(P[-1] - P[-2])
    bulb = P[-1] + d * r1 * 1.2
    ops.append(("add", Ellipsoid(bulb, (r1 * 1.15, r1 * 1.15, r1 * 1.5), _frame(d)), 0.2))
    hook = _n(np.cross(d, np.cross((0, 0, 1.0), d)) if abs(d[2]) < 0.9 else np.array([0, -1.0, 0]))
    st = bulb + d * r1 * 1.3
    ops.append(("add", Cone(st, st + d * 0.6 * r1 * 2 - hook * 0.9 * r1 * 2, r1 * 0.55, config.r_haft(0.16)), 0.08))
    return ops


def _frame(d):
    w = _n(d)
    u = _n(np.cross(w, (0, 0, 1.0)) if abs(w[2]) < 0.95 else np.cross(w, (1.0, 0, 0)))
    return np.stack([u, np.cross(w, u), w], 1)


def figure_build(pose, head_fn, seed, D=25.0, feet=bare_feet, extras=(), ground_ops=None, base_style="flagstone",
                 skin=(0.04, 1.8), skin_fn=None, z_top=36.0, h=0.08, arm_sleeve=0.9, leg_trouser=0.94, body_extra=None):
    """Human-kit figure: torso, bare arms and legs, feet(J, ground) -> (body, det), the head from
    head_fn(J) -> (body, det, P, crown point). body_extra(J) -> more body ops; extras: callables
    e(f, J, P) applied to the field in turn; ground_ops(H, rng) -> ops for the scenery.
    Returns (manifold, head-top height above the base top, J)."""
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    J = solve_pose(pose)
    ops = torso_ops(J, belly=-0.4, chest_mul=1.02)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=arm_sleeve, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=leg_trouser)
    fb, fd = feet(J, H - 0.05)
    ops += fb
    det += fd
    hb, hd, P, crown = head_fn(J)
    ops += hb
    det += hd
    if body_extra is not None:
        ops += body_extra(J)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + z_top), config.vox(h))
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    tex = skin_fn if skin_fn is not None else (lambda X, Y, Z, n=Noise3(skin[1], seed): skin[0] * n(X, Y, Z))
    f.d[band] = (f.d[band] + tex(Xb, Yb, Zb)).astype(np.float32)
    for op, q, k in det:
        f.apply(q, op, k)
    for e in extras:
        e(f, J, P)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    top = float(crown[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, base_style, seed=seed)
    gops = ground_ops(H, rng) if ground_ops is not None else []
    if gops:
        ground = field_from_ops(gops, config.vox(max(h, 0.08)), pad=0.6)
        Xg, Yg, Zg = ground.grid()
        ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
        ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
        base = base + ground.to_manifold()
    return base + m_fig, top, J


def sphere_ring(c, n, R, r, count):
    """Beads round a ring (centre c, axis n, radius R): ops."""
    n = _n(n)
    u = _n(np.cross(n, (0.3, 0.2, 1.0)))
    v = np.cross(n, u)
    return [("add", Sphere(c + (u * np.cos(t) + v * np.sin(t)) * R, r), 0.03) for t in np.linspace(0, 2 * np.pi, count, endpoint=False)]
