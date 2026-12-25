"""Boar (#69), Medium, 25 mm base: charging, head lowered behind its tusks, right fore hoof striking
forward, left fore folded under, right hind driving back. Packed-earth base with clods thrown up
behind the driving hind hoof.

Realism pass: wild-boar proportions, massive wedge-shaped forequarters under a high shoulder hump,
the body laterally narrow and deep, slimmer hindquarters, the back line falling from the withers to
the rump; a long wedge head (straight profile from the crown to the snout disc, heavy jowls, a mobile
snout tapering to a rimmed, dished rhinarium with two nostrils), the upper lip flaring where the tusks
leave the mouth, long lower tusks curving up and back and short upper whetters over them, small
deep-set eyes under a brow; small, erect, leaf-shaped hairy ears set back on the crown.

Second realism pass: the dorsal mane is no longer a heap of separate capsule tufts but one bristle
crest (Crest) raised along the spine from the nape to the loin, longest over the withers and tapering
out at both ends: a narrow fin growing out of a broad ridge of hair, its bristles raked back, the top
edge torn into irregular back-raked points that lean a little left or right like a brush, both faces
scored with shallow raked grooves between the bristle bundles. The body coat is coarse bristle
(StrandFur: lock tiers streaked with strands) on the flanks, spine and rump, the rump fur now falling
straight down (no concentric tiers on the buttocks). Each leg is one seamless tapering tube through
its joints (undead.Tube: no bead or ball at the joints), the cannon and pastern waisted between the
carpus / hock, fetlock and coronet. Cloven hooves rebuilt as two hard horn claws (Claw: flat inner
faces either side of an open cleft, a straight sloping dorsal wall to a pointed toe, toes converging,
a flat sole) over soft heel bulbs, with two small pointed dewclaws tucked high behind the fetlock
instead of round knobs. The thin tail is a single tapering tube hanging in a slight S, ending in a
flattened tassel grooved into strands and drawn to a point. Ungulate legs keep their muscular upper
leg, bony carpus / hock, fetlock and Achilles tendon.

Conventions: millimetres, Z up, the boar faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Sphere, field_from_ops, rot_matrix, smax
from detailed.biped import grad
from detailed.bugbear import LockFur, StrandFur, _perp, first_hit
from detailed.canine import FlatCone, _basis, _n, _tip, fur_pass, paw_frame
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube, spline

META = {"name": "Boar", "diam": 25.0, "size": "M", "height": 15.0, "color": (128, 112, 100)}
TAGS = {"category": "monster", "race": "boar", "creature_type": "beast", "role": "animal", "weapons": [], "gear": [],
        "armor": "none", "features": ["tusks", "tail", "fur", "mane", "hooves"], "pose": "charging"}
HEAD_TOP = None


class Disc(Func):
    """Rounded cylinder: centre c, axis direction ax, radius r, half length hl, edge rounding rr."""

    def __init__(self, c, ax, r, hl, rr=0.1):
        self.c, self.ax = np.asarray(c, float), _n(ax)
        self.r, self.hl, self.rr = float(r), float(hl), float(rr)
        e = max(self.r, self.hl) + 0.05
        super().__init__(self._d, self.c - e, self.c + e)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = self.ax
        qc = dx * a[0] + dy * a[1] + dz * a[2]
        qr = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - qc * qc, 0.0))
        rr = self.rr
        d0, d1 = qr - self.r + rr, np.abs(qc) - self.hl + rr
        return np.sqrt(np.maximum(d0, 0) ** 2 + np.maximum(d1, 0) ** 2) + np.minimum(np.maximum(d0, d1), 0) - rr


def lerp(a, b, t):
    a = np.asarray(a, float)
    return a + (np.asarray(b, float) - a) * t


# ------------------------------------------------------------------ legs and hooves
def ungulate_leg_ops(J, r, k=0.3, muscles=()):
    """The leg as one seamless tapering tube through the joints (a single primitive, so no bead at each
    joint and no joint balls: the bony knobs are placed explicitly), the cannon and pastern waisted
    between their joints; plus muscle bellies [(centre, radii, R)]."""
    rh = config.r_haft
    Q, rs = [np.asarray(J[0], float)], [r[0]]
    for i in range(len(J) - 1):
        a, b = np.asarray(J[i], float), np.asarray(J[i + 1], float)
        if i >= 2:  # cannon, pastern: slim between the carpus / hock, fetlock and coronet
            Q.append((a + b) / 2)
            rs.append(rh(0.5 * (r[i] + r[i + 1]) * (0.86 if i == 2 else 0.93)))
        Q.append(b)
        rs.append(r[i + 1])
    ops = [("add", Tube(Q, rs), k)]
    for c, rad, R in muscles:
        ops.append(("add", Ellipsoid(c, rad, R), 0.5))
    return ops


def joint_knob(a, b, c, rad, k=0.15, back=0.0):
    """Slight bony swelling at joint b between segments a-b and b-c, flattened across the leg, pushed
    `back` toward the outside of the bend (point of the hock, back of the fetlock)."""
    a, b, c = (np.asarray(p, float) for p in (a, b, c))
    ax = _n(_n(c - b) - _n(a - b))  # bisector-ish: along the leg through the joint
    out = -_n(_n(a - b) + _n(c - b)) if np.linalg.norm(_n(a - b) + _n(c - b)) > 1e-3 else np.array([0, 1.0, 0])
    M = _basis(ax, out)  # columns: across, toward the outside of the bend, along the leg
    return ("add", Ellipsoid(b + out * back, np.asarray(rad, float), M), k)


class Claw(Func):
    """One horn claw of a cloven hoof, in the hoof frame M (columns side, forward, up) at sole centre c,
    scale s: a rounded horn body cut by a flat inner face along the cleft (x = sx * cleft), a straight
    dorsal wall sloping from the coronet down to the toe point, a flat sole and the coronet line, the
    cuts rounded by rr. So the two claws read as hard horn wedges with a pointed toe, not as round toes."""

    def __init__(self, c, M, s, sx, cleft, rr=0.06):
        self.c, self.M, self.s, self.sx, self.cl, self.rr = np.asarray(c, float), np.asarray(M, float), float(s), sx, cleft, rr
        self.E = Ellipsoid((sx * 0.3, -0.05, 0.36), (0.36, 0.86, 0.76), rot_matrix(0, 0, sx * 9))  # toes converging
        nw = _n((0.0, 0.88, 0.95))  # dorsal wall normal: through the toe point (0, 0.86, 0) and the coronet front
        self.nw, self.w0 = nw, nw @ np.array([0.0, 0.86, 0.0])
        e = 1.3 * s
        super().__init__(self._d, self.c - e, self.c + e)

    def _d(self, X, Y, Z):
        dx, dy, dz = (X - self.c[0]) / self.s, (Y - self.c[1]) / self.s, (Z - self.c[2]) / self.s
        M = self.M
        x = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        y = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        z = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        d = self.E(x, y, z)
        k = self.rr / self.s
        d = smax(d, self.cl / self.s - self.sx * x, k * 0.6)  # flat inner face along the cleft
        d = smax(d, self.nw[1] * y + self.nw[2] * z - self.w0, k)  # dorsal wall
        d = smax(d, z - 0.86, k)  # coronet
        d = smax(d, -z - 0.05, k)  # sole
        return d * self.s


def hoof_ops(c, f, u=(0, 0, 1), s=1.0):
    """Cloven hoof whose sole centre is c; f: toe direction, u: dorsal (up) direction.
    Two horn claws (Claw: flat inner faces either side of an open cleft, a straight sloping dorsal wall
    to a pointed toe, a flat sole), a coronet band where the hair meets the horn, soft heel bulbs, and
    two small dewclaws set high behind the fetlock, pointing down. Returns (body ops, detail ops); the
    details go on after the fur pass."""
    M = paw_frame(f, u)  # columns: side, forward, up
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    rf = config.r_feature
    body, det = [], []
    body.append(("add", Ellipsoid(P((0, -0.3, 0.8)), np.array([0.5, 0.42, 0.4]) * s, M), 0.2 * s))  # coronet / heel core
    cleft = config.fdm_pick(0.07, 0.09)
    for sx in (-1, 1):
        det.append(("add", Claw(c, M, s, sx, cleft, rr=0.06 * s), 0.1 * s))
        det.append(("add", Ellipsoid(P((sx * 0.27, -0.66, 0.26)), np.array([0.26, 0.28, 0.26]) * s, M), 0.1 * s))  # heel bulb
        # dewclaw: a small horn point behind the fetlock, close to the leg, aimed down and a little back
        det.append(("add", Cone(P((sx * 0.22, -0.55, 1.42)), P((sx * 0.3, -0.9, 1.0)), rf(0.16 * s), _tip(0.07 * s)), 0.08 * s))
    return body, det


# ------------------------------------------------------------------ head
def head_ops(c, R, s=1.0):
    """Boar head: a long wedge. c: cranium centre; R: local-to-world rotation (local -Y forward).
    Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", E((0, 0.4, 0.15), (1.8, 2.1, 1.85)), 0.0))  # cranium
    # straight nasal profile: one long taper from the poll to the snout disc
    body.append(("add", Cone(P((0, 0.5, 1.2)), P((0, -5.6, -0.45)), 1.08 * s, 0.64 * s), 0.7 * s))
    body.append(("add", E((0, -1.6, 0.25), (1.45, 1.8, 1.3)), 0.6))  # forehead
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.3, -0.5, -0.7), (1.05, 1.9, 1.3), rot_matrix(-10, 0, 0)), 0.6))  # heavy jowls
    body.append(("add", E((0, -2.9, -0.4), (1.3, 1.9, 1.2)), 0.5))  # muzzle
    body.append(("add", Cone(P((0, -3.0, -0.42)), P((0, -5.75, -0.74)), 1.25 * s, 0.64 * s), 0.45 * s))  # snout, tapering to the disc
    # lower jaw, tapering forward under the snout
    body.append(("add", E((0, -2.1, -1.45), (1.2, 2.1, 0.78)), 0.5))
    body.append(("add", E((0, -4.0, -1.38), (0.72, 1.25, 0.5)), 0.4))
    # upper lip flaring out and up where the tusks leave the mouth
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.82, -4.05, -1.12), (0.48, 0.62, 0.42)), 0.25))
        body.append(("add", E((sx * 1.02, -4.2, -0.92), (0.3, 0.5, 0.36), rot_matrix(0, sx * 25, 0)), 0.18))
    # ---- crisp details (after the fur pass)
    ax = R @ np.array([0, -1.0, 0])
    det.append(("add", Disc(P((0, -5.88, -0.74)), ax, 0.84 * s, 0.17 * s, rr=0.12 * s), 0.12 * s))  # rhinarium disc
    det.append(("sub", Sphere(P((0, -7.85, -0.74)), 1.9 * s), 0.08 * s))  # disc face dished inside its rim
    for sx in (-1, 1):
        det.append(("sub", Ellipsoid(P((sx * 0.3, -6.0, -0.72)), np.array([0.17, 0.32, 0.28]) * s, R @ rot_matrix(0, sx * 20, 0)), 0.04 * s))  # nostrils
        # mouth line from the lip flare back under the eye
        det.append(("sub", Cone(P((sx * 0.7, -4.75, -1.2)), P((sx * 1.08, -2.6, -1.1)), 0.09 * s), 0.05 * s))
        # lower tusks: out of the lip flare, curving out, up and back past the snout
        det += bezier_tube_ops(P((sx * 0.85, -4.05, -1.25)), P((sx * 1.55, -4.85, 0.0)), P((sx * 1.55, -3.95, 0.95)),
                               rf(0.44 * s), _tip(0.15 * s), n=10, k=0.06 * s)
        # upper tusks (whetters): short, curving out and up, behind the lower ones
        det += bezier_tube_ops(P((sx * 0.82, -3.65, -0.92)), P((sx * 1.3, -3.85, -0.4)), P((sx * 1.36, -3.45, 0.08)),
                               rf(0.33 * s), _tip(0.12 * s), n=7, k=0.05 * s)
        # brow ridge over the small, deep-set eye
        body.append(("add", E((sx * 1.05, -1.6, 0.85), (0.6, 0.45, 0.28)), 0.3))
    eyes = [(P((sx * 0.55, -1.3, 0.35)), R @ _n((sx * 0.82, -0.55, 0.2))) for sx in (-1, 1)]
    info = {"eyes": eyes, "s": s, "skull": P((0, 0.6, 0.6)), "snout0": P((0, -3.4, -0.5)), "snout1": P((0, -5.8, -0.74)),
            "jaw0": P((0, -2.2, -1.5)), "jaw1": P((0, -4.2, -1.4)), "brow": P((0, -1.6, 0.5)), "P": P}
    return body, det, info


def ear_ops(info, R):
    """Leaf-shaped ears set back on the crown, carried up, out and back: narrow at the root, widest a
    third of the way up, drawn to a point; cupped forward-out, with guard-hair tufts out of the cup and
    a fringe at the tip. Applied after the fur pass."""
    P, s = info["P"], info["s"]
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 1.05, 1.15, 1.3))
        tip = P((sx * 2.25, 2.3, 2.75))  # small, erect
        mid = lerp(b0, tip, 0.38)
        opening = R @ _n((sx * 0.6, -1.0, 0.3))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.72, 1.15) * s
        ops.append(("add", Ellipsoid(lerp(b0, tip, 0.06), np.array([0.62, 0.55, 0.5]) * s, R), 0.25 * s))  # root
        ops.append(("add", FlatCone(b0, mid, 0.62 * s, 0.95 * s, t, side=side, rr=0.35 * t), 0.2 * s))
        ops.append(("add", FlatCone(mid, tip, 0.95 * s, rf(0.16 * s), t, side=side, rr=0.35 * t), 0.15 * s))
        cut = opening * (t * 0.5 + 0.1 * s)
        ops.append(("sub", FlatCone(lerp(b0, tip, 0.15) + cut, lerp(b0, tip, 0.8) + cut, 0.5 * s, 0.14 * s, 0.45 * s, side=side), 0.18 * s))
        ax = _n(tip - b0)
        wv = _n(side - ax * (side @ ax))
        for o in (-0.25, 0.22):  # guard hairs rising out of the cup
            q0 = b0 + ax * 0.35 * s + wv * o * s + opening * 0.08 * s
            ops += bezier_tube_ops(q0, q0 + ax * 0.55 * s + opening * 0.06 * s, q0 + ax * 1.0 * s - wv * o * 0.3 * s,
                                   rf(0.2), rf(0.17), n=5, k=0.06)
        ops += bezier_tube_ops(tip - ax * 0.35 * s, tip + ax * 0.1 * s, tip + ax * 0.4 * s - opening * 0.15 * s,
                               rf(0.22), _tip(0.1), n=4, k=0.06)  # hair fringe drawn out past the tip
    return ops


def eye_details(f, info):
    s = info["s"]
    for o, d in info["eyes"]:
        p = f.surface_point(o, d)
        if p is None:
            continue
        n = _n(d)
        Re = _basis(n, (0, 0, 1))
        f.sub(Ellipsoid(p + n * 0.06 * s, np.array([0.42, 0.28, 0.32]) * s, Re), k=0.08 * s)  # socket
        f.add(Sphere(p - n * 0.22 * s, 0.28 * s), k=0.03 * s)  # small eyeball, set deep


# ------------------------------------------------------------------ bristles
class Crest(Func):
    """Dorsal crest of long, stiff bristles standing up along the spine, as one relief volume rather than
    a row of separate pegs: a narrow fin centred on the spine line x = xc(y), rising from below the skin
    (zs(y) - 0.6) to a height L(y) above it, slightly narrower at the top, its bristles raked back by
    `lean` (the coordinates are sheared along the spine with height). The top edge is torn into
    irregular back-raked points (a sawtooth with a random length per point) and both faces are scored
    with shallow raked grooves, so the crest reads as a brush of bristle bundles."""

    def __init__(self, ys, zs, Ls, xc, hw0, hw1, pitch, amp, lean, seed, groove=0.0, gp=0.24):
        self.ys, self.zs, self.Ls, self.xc = (np.asarray(v, float) for v in (ys, zs, Ls, xc))
        self.hw0, self.hw1, self.p, self.amp = hw0, hw1, pitch, amp
        self.tl, self.seed, self.gr, self.gp = math.tan(math.radians(lean)), seed, groove, gp
        self.splay = 2.0  # points lean well to either side, so seen end-on they do not stack into rungs
        top = float(np.max(self.zs + self.Ls)) + 0.3
        lo = (float(self.xc.min()) - hw0 - 1.0, float(self.ys[0]) - 0.3, float(self.zs.min()) - 0.9)
        hi = (float(self.xc.max()) + hw0 + 1.0, float(self.ys[-1]) + top * self.tl + 0.3, top)
        super().__init__(self._d, lo, hi)

    def _hash(self, i):
        v = np.sin(i * 12.9898 + self.seed * 78.233) * 43758.5453
        return v - np.floor(v)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        zb0 = np.interp(Y, self.ys, self.zs) - 0.6
        yp = Y - np.maximum(Z - zb0, 0.0) * self.tl  # sheared back along the spine with height
        zb = np.interp(yp, self.ys, self.zs) - 0.6
        Hh = np.interp(yp, self.ys, self.Ls, left=0.0, right=0.0) + 0.6
        q = yp / self.p + 0.35 * np.sin(yp * 1.7 + self.seed)  # irregular spacing of the points
        i = np.floor(q)
        tri = 1.0 - np.abs(2.0 * (q - i) - 1.0)  # 1 at a point, 0 between points
        top = zb + Hh * (0.7 + 0.32 * self._hash(i)) - self.amp * (0.8 + 0.4 * self._hash(i + 0.5)) * (1.0 - tri) ** 2.0
        h = np.clip((Z - zb) / np.maximum(Hh, 0.1), 0.0, 1.0)
        hw = self.hw0 + (self.hw1 - self.hw0) * h
        # the crest narrows as it shortens toward its ends, so it runs out into the coat instead of ending in a
        # broad, squared-off block (seen from behind, its stepped end read as the rungs of a ladder)
        hw = hw * np.clip((Hh - 0.6) / 0.9, 0.35, 1.0)
        xc = np.interp(yp, self.ys, self.xc)
        # each point leans a little to one side or the other, so the crest splays like a brush
        lat = (self._hash(i + 0.25) - 0.5) * 0.7 * self.splay
        xl = np.abs(X - xc - lat * (Z - zb) * h)
        dx = xl - hw
        # each point is peaked across the crest (a roof, not a flat-topped slab: seen end-on the flat tops
        # stacked into rungs)
        d = smax(smax(dx, (Z - top + 1.1 * xl) / 1.9, 0.1), zb - Z, 0.1)
        d = smax(d, np.maximum(self.ys[0] - yp, yp - self.ys[-1]), 0.35)  # nothing beyond the ends
        if self.gr > 0:  # raked grooves scored into the faces, between the bristle bundles
            ph = yp / self.gp + 0.6 * np.sin(Z * 3.1 + i) + 0.5 * np.sin(yp * 2.3 + X * 4.0)
            d = d + self.gr * (0.5 + 0.5 * np.cos(2 * np.pi * ph)) * np.clip(h * 3.0, 0.0, 1.0)
        return d


def crest_ops(f, spine, x_in, seed):
    """The dorsal crest from the nape to the loin (spine: [(y, z_inside, L)]): finds the skin along the
    spine line, then raises the bristle crest (Crest) on it, longest over the withers."""
    yk, zk, lk = (np.array([q[i] for q in spine]) for i in range(3))
    ys = np.linspace(yk[0], yk[-1], 24)
    zs, keep = [], []
    for y in ys:
        p = first_hit(f, np.array([x_in(y), y, float(np.interp(y, yk, zk))]), (0, 0, 1), t_max=8.0)
        if p is not None:
            zs.append(p[2])
            keep.append(y)
    ys = np.array(keep)
    Ls = 0.7 * np.interp(ys, yk, lk) * np.clip((ys - ys[0]) / 1.3, 0, 1) ** 0.7 * np.clip((ys[-1] - ys) / 1.6, 0, 1) ** 0.7
    xc = np.array([x_in(y) for y in ys])
    fdm = config.FDM
    return Crest(ys, np.array(zs), Ls, xc, hw0=config.fdm_pick(1.15, 1.2), hw1=config.fdm_pick(0.58, 0.62),
                 pitch=config.fdm_pick(1.0, 1.15), amp=config.fdm_pick(0.42, 0.45), lean=38.0, seed=seed,
                 groove=0.0 if fdm else 0.045)


# ------------------------------------------------------------------ model
def build(seed=41):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.09)
    rh = config.r_haft
    g = H + 0.15
    ops, det = [], []
    gb = g - 0.5  # body level
    # ---- torso: a wedge, deep and massive in front, narrow across the top, falling to a slim rump
    ops += [("add", Ellipsoid((0, -1.3, gb + 9.4), (3.25, 3.7, 4.75)), 0.0),  # forequarters, deep chest
            ("add", Ellipsoid((0, -1.1, gb + 12.8), (1.9, 3.3, 2.0)), 1.1),  # shoulder hump, narrow ridge
            ("add", Ellipsoid((0, 2.5, gb + 9.5), (2.95, 3.4, 3.85)), 1.2),  # barrel
            ("add", Ellipsoid((0, 5.9, gb + 9.6), (2.45, 2.5, 3.05)), 1.0),  # rump: slimmer, lower
            ("add", Ellipsoid((0, -4.0, gb + 10.4), (2.75, 2.4, 3.2)), 1.0),  # thick, short neck
            ("add", Ellipsoid((0, -3.6, gb + 7.2), (2.0, 1.9, 2.0)), 1.0),  # brisket / dewlap under the neck
            ("add", Ellipsoid((0, -1.6, gb + 13.9), (0.85, 5.0, 0.85), rot_matrix(-6, 0, 0)), 0.9)]  # bristle ridge along the spine
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 2.35, -1.7, gb + 8.2), (1.35, 2.3, 3.2), rot_matrix(-15, 0, 0)), 0.8))  # shoulders
        ops.append(("add", Ellipsoid((sx * 1.95, 5.8, gb + 8.2), (1.3, 2.3, 2.8), rot_matrix(20, 0, 0)), 0.8))  # hams
    # ---- head, lowered for the charge and turned a little to its right
    head_c = np.array([-0.2, -5.7, gb + 12.2])
    head_R = rot_matrix(22.0, 0.0, -8.0)
    hb, hd, info = head_ops(head_c, head_R)
    ops += hb
    det += hd
    # ---- legs: shoulder/hip, elbow/stifle, carpus/hock, fetlock, coronet
    legs = {"rf": ([(-2.15, -1.9, gb + 8.4), (-2.25, -3.0, gb + 5.5), (-2.15, -4.7, gb + 2.9), (-2.05, -5.9, g + 1.15), (-2.0, -6.45, g + 0.55)],
                   [1.9, 1.3, 0.68, 0.56, 0.52]),
            "lf": ([(2.15, -1.7, gb + 8.4), (2.3, -2.6, gb + 5.6), (2.25, -4.3, gb + 3.9), (2.2, -3.45, g + 2.75), (2.17, -2.95, g + 2.25)],
                   [1.9, 1.25, 0.66, 0.54, 0.5]),  # folded: carpus forward, cannon back under
            "rh": ([(-1.95, 6.1, gb + 9.0), (-2.1, 4.9, gb + 6.0), (-2.05, 7.9, gb + 3.6), (-2.0, 9.35, g + 1.25), (-2.0, 9.15, g + 0.55)],
                   [2.0, 1.4, 0.7, 0.56, 0.52]),
            "lh": ([(1.95, 6.1, gb + 9.0), (2.1, 4.4, gb + 6.1), (2.05, 6.6, gb + 3.4), (2.0, 6.05, g + 1.2), (2.0, 5.65, g + 0.55)],
                   [2.0, 1.4, 0.7, 0.56, 0.52])}
    mus = {"rf": [((-2.25, -2.5, gb + 6.6), (1.1, 1.2, 1.6), rot_matrix(-25, 0, 0))],  # forearm
           "lf": [((2.3, -2.2, gb + 6.7), (1.1, 1.2, 1.6), rot_matrix(-15, 0, 0))],
           "rh": [((-2.15, 5.4, gb + 7.4), (1.05, 1.45, 1.7), rot_matrix(-30, 0, 0)),  # thigh
                  ((-2.1, 5.7, gb + 5.2), (0.75, 0.95, 1.1), rot_matrix(30, 0, 0))],  # gaskin
           "lh": [((2.15, 4.9, gb + 7.5), (1.05, 1.45, 1.7), rot_matrix(-25, 0, 0)),
                  ((2.1, 5.1, gb + 5.2), (0.75, 0.95, 1.1), rot_matrix(35, 0, 0))]}
    for key, (J, r) in legs.items():
        ops += ungulate_leg_ops(J, r, k=0.3, muscles=mus[key])
        J = [np.asarray(p, float) for p in J]
        # carpus / hock: a flat bony joint just wider than the cannon; fetlock: a small knob
        ops.append(joint_knob(J[1], J[2], J[3], (0.66, 0.6, 0.62), k=0.2, back=0.08))
        ops.append(joint_knob(J[2], J[3], J[4], (0.52, 0.5, 0.5), k=0.15, back=0.04))
        if key in ("rh", "lh"):  # Achilles tendon from the gaskin to the point of the hock
            st, hk = J[1], J[2]
            back = _perp((0, 1.0, 0), hk - st)  # behind the shank
            ops.append(("add", Cone(lerp(st, hk, 0.35) + back * 0.75, hk + back * 0.45, 0.55, 0.34), 0.35))
    hooves = {"rf": ((-2.0, -6.75, g - 0.12), (0, -1, 0), (0, 0, 1)),
              "rh": ((-2.0, 8.85, g - 0.12), (0, -1, 0), (0, 0, 1)),
              "lh": ((2.0, 5.35, g - 0.12), (0, -1, 0), (0, 0, 1)),
              "lf": ((2.15, -2.65, g + 1.75), (0, 0.55, -0.83), (0, 0.83, 0.55))}  # folded: toe down, sole back
    for key, (c, fdir, u) in hooves.items():
        b, d = hoof_ops(c, fdir, u, s=1.05 if key == "lf" else 1.15)
        ops += b
        det += d
    # ---- tail: thin and naked-looking, set high, hanging in a slight S as one seamless tapering tube,
    # ending in a tassel of long bristle strands fanned round its tip
    Q = spline([(0, 7.9, gb + 10.95), (0.2, 8.75, gb + 10.75), (0.45, 9.0, gb + 9.95), (0.52, 8.98, gb + 9.0)], 5)
    m = len(Q) - 1
    det.append(("add", Tube(Q, [0.62 + (rh(0.45) - 0.62) * (i / m) ** 0.6 for i in range(m + 1)]), 0.2))
    tq = np.array((0.52, 8.98, gb + 9.2))
    tt = config.fdm_pick(0.62, 1.05)
    tdir = _n((0.05, 0.1, -1.0))
    tside = _perp((0.8, 0.6, 0.0), tdir)
    tn = np.cross(tdir, tside)
    w_t = config.fdm_pick(0.5, 0.6)
    tend = tq + tdir * 2.0
    det.append(("add", FlatCone(tq - tdir * 0.4, tq + tdir * 0.7, 0.42, w_t, tt, side=tside, rr=0.3 * tt), 0.12))  # tassel
    det.append(("add", FlatCone(tq + tdir * 0.7, tend, w_t, config.r_feature(0.1), tt, side=tside, rr=0.3 * tt), 0.06))
    if not config.FDM:  # shallow grooves on both faces part the tassel into strands
        for o in (-0.2, 0.2):
            for sg in (-1, 1):
                det.append(("sub", Cone(tq + tdir * 0.3 + tside * o * 0.7 + tn * sg * (tt / 2 + 0.03),
                                        tq + tdir * 1.7 + tside * o * 0.5 + tn * sg * (tt / 2 + 0.02), 0.09), 0.03))
    # ---- field with headroom for the mane
    los, his = zip(*[p.bbox() for op, p, _k in ops + det if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + np.array([1.0, 1.0, 3.6])
    f = Field(lo, hi, h)
    f.apply_ops(ops)  # windows sized to the largest later blend radius (#99)
    # ---- coarse directional fur: short on the face, coarse on the body, close on the lower legs
    hR = head_R
    LO = [(np.asarray(J[2], float), np.asarray(J[4], float), 0.85) for J, _ in legs.values()]
    UP = [(np.asarray(J[0], float), np.asarray(J[2], float), 1.5) for J, _ in legs.values()]
    regions = [
        LockFur([(info["snout0"], info["snout1"], 1.2)], hR @ np.array([0, 1.0, 0.25]), 0.22, 0.4, 0.05, seed),
        LockFur([(info["brow"], info["skull"], 1.9), (info["snout0"], info["brow"], 1.4)], hR @ np.array([0, 1.0, 0.3]), 0.3, 0.6, 0.09, seed + 1),
        LockFur([(head_c + (0, 0.3, -0.6), head_c + (0, 1.8, -1.2), 2.2)], hR @ np.array([0, 1.0, -0.5]), 0.38, 1.0, 0.14, seed + 2),  # jowls
        StrandFur([((0, -4.0, gb + 13.2), (0, 3.5, gb + 13.6), 1.6)], (0, 1.0, 0.35), 0.4, 1.4, 0.2, seed + 3, strand=0.26),  # along the spine
        LockFur([((0, -3.8, gb + 8.4), (0, -2.8, gb + 6.0), 2.4)], (0, 0.25, -1.0), 0.42, 1.4, 0.16, seed + 4),  # neck, chest: down
        LockFur(UP, (0, 0.15, -1.0), 0.36, 0.9, 0.13, seed + 5),  # upper legs: down
        LockFur(LO, (0, 0.05, -1.0), 0.26, 0.45, 0.05, seed + 6),  # lower legs: short and close
        StrandFur([((0, 5.5, gb + 10.0), (0, 7.5, gb + 9.5), 2.6)], (0, 0.2, -1.0), 0.42, 1.4, 0.16, seed + 7, strand=0.26),  # rump: down
    ]
    # flanks: coarse bristle in pieces along the back, each lying along the body's own line and drooping
    # over the sides (one world-fixed flow drew its tiers as long parallel bands round the barrel)
    sp = [np.array(q) for q in ((0, -4.4, gb + 10.4), (0, -2.2, gb + 11.2), (0, 0.4, gb + 10.6), (0, 3.0, gb + 10.1),
                                 (0, 5.4, gb + 9.8), (0, 7.4, gb + 9.4))]
    for i, (a, b) in enumerate(zip(sp[:-1], sp[1:])):
        flow = _n(_n(b - a) + np.array([0, 0, -0.75]))
        regions.append(StrandFur([(a, b, 3.3)], flow, 0.4 + 0.04 * (i % 2), 1.25, 0.15, seed + 20 + i, strand=0.26))
    body_fur = StrandFur([], (0, 0.8, -0.6), 0.42, 1.25, 0.14, seed + 8, strand=0.26)
    quiet = [(info["snout1"], info["snout1"] + hR @ np.array([0, 0.6, 0]), 1.0), (info["jaw0"], info["jaw1"], 0.6)]
    quiet += [(np.asarray(J[3], float), np.asarray(J[4], float), 0.6) for J, _ in legs.values()]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in det:
        f.apply(p, op, k)
    for op, p, k in ear_ops(info, head_R):
        f.apply(p, op, k)
    eye_details(f, info)
    # mane: from the nape back to the loin; longest over the withers
    spine = [(-4.4, gb + 10.5, 1.2), (-3.2, gb + 11.0, 1.75), (-1.2, gb + 12.0, 2.05), (0.6, gb + 11.6, 1.7),
             (2.2, gb + 11.2, 1.25), (3.2, gb + 11.0, 1.0)]  # longest over the withers, thinning out over the loin
    f.add(crest_ops(f, spine, lambda y: -0.15 if y < -3.5 else 0.0, seed), k=0.25)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(head_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    # ---- ground: clods of earth thrown up behind the driving hind hoof
    rng = np.random.default_rng(seed + 7)
    gops = []
    for _ in range(9):
        a, r = rng.uniform(-0.9, 0.9), rng.uniform(0.9, 2.6)
        cx, cy = -2.0 + r * math.sin(a), 9.6 + r * math.cos(a) * 0.6
        if math.hypot(cx, cy) > R_top - 1.0:
            continue
        rad = np.array([rng.uniform(0.45, 0.8), rng.uniform(0.45, 0.8), rng.uniform(0.3, 0.5)])
        gops.append(("add", Ellipsoid((cx, cy, H + 0.05), rad, rot_matrix(0, 0, rng.uniform(0, 180))), 0.15))
    # fallen acorns (what it was rooting for): nut with a pointed tip in a scaly cup
    # (lying on their sides, half sunk in the earth)
    for ax_, ay_, rz in ((5.6, -6.4, 30), (6.5, -4.6, 115), (-6.6, 2.4, 200)):
        Ra = rot_matrix(88, 0, rz)
        c0 = np.array([ax_, ay_, H + 0.35])
        gops.append(("add", Ellipsoid(c0 + Ra @ np.array([0, 0, 0.3]), (0.55, 0.55, 0.85), Ra), 0.1))  # nut
        gops.append(("add", Ellipsoid(c0 + Ra @ np.array([0, 0, -0.3]), (0.66, 0.66, 0.45), Ra), 0.12))  # cup
        gops.append(("sub", Sphere(c0 + Ra @ np.array([0, 0, -1.25]), 0.55), 0.1))  # cup hollow at the stalk scar
    clods = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + clods.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/boar.py",
#  "items": [
#   {"id": "detail:boar", "name": "Boar", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/boar.jpg", "hp": 11, "armor_class": 11, "challenge": 0.25, "stat_block": "Boar (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["fur", "hooves", "mane", "tail", "tusks"],
#     "pose": ["charging"],
#     "race": ["boar"],
#     "role": ["animal"]}}
#  ]}
# ///
