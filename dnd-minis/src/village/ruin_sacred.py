"""Fallen City and Sewers (#211), batch 3: Fallen Temple (#216), Broken Statue Plaza (#217) and Plundered Tomb
Row (#218). Three places of one forgotten cult: the sign of its god, a weeping eye in a ring (`eye`), is on the
temple's pediment and statue plinth, on the plinth of the colossus and on the tombs. Shared helpers: ruin_kit.py.

`ruin_fallen_temple` (3x3) - one print:
    temple  - a podium with three front steps. Porch of four columns: two whole ones still carry a piece of the
              architrave, one is broken off, one is a stump; four more columns inside, one of them fallen in
              drums. Cella walls high at the back left, stepping down to one course on the right. In the nave a round
              offering well with old gifts at the bottom, fed by a groove from the plinth of a headless robed
              statue that holds a bowl. The pediment lies on the steps in two fragments.
`ruin_statue_plaza` (2x2) - one print, solid scenery:
    plaza   - radial paving around a moulded plinth with an inscription in invented marks. The sandaled feet of
              a colossus stand on it, broken off at the ankles; head, hand and a piece of the shin lie on the
              ground. A dry round basin full of weeds.
`ruin_necropolis` (3x1) - two prints:
    tombs   - left: stepped-roof tomb with a door slab that robbers have smashed at the foot. Middle: open tomb with
              a 30 mm doorway; inside, a sarcophagus with the lid pushed aside and a shelf of urns. Right: collapsed
              tomb with its burial niches laid open. In front: spade, pick, crowbar, lantern, rope, sack,
              bones and broken urns.
    roof    - gabled slab roof of the middle tomb; it lifts off.

Frame: front = -Y, z up."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold, OpType

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, smax, smin
from village.desert_ruin import halfspace_cut, pits_spalls
from village.hell_kit import bone
from village.ruin_houses import _campfire, _jar, _pebbles, place
from village.ruin_kit import (PH, STOREY, block, column_stump, course, crack, creeper, drum, flags, gap, mound, paving_plate, rubble,
                              sector, tuft, wall)
from village.steppe_kit import rope_coil
from village.vkit import G, T, D, U, bevel_plate, box, cyl, cyl_y, prism, rod
from village.vkit_masonry import ashlar_texture


# ------------------------------------------------------------------ shared: marks, sculpture
def hull(*ms):
    return Manifold.batch_hull(list(ms))


def _strokes(lines, w):
    """Polylines [(x, y), ...] as a CrossSection of strokes w wide."""
    return CrossSection.batch_boolean(
        [CrossSection([[(xa + nx, ya + ny), (xa - nx, ya - ny), (xb - nx, yb - ny), (xb + nx, yb + ny)]]) + CrossSection.circle(w / 2, 12).translate((xa, ya))
         + CrossSection.circle(w / 2, 12).translate((xb, yb))
         for pts in lines for (xa, ya), (xb, yb) in zip(pts[:-1], pts[1:])
         for nx, ny in [((ya - yb) / math.hypot(xb - xa, yb - ya) * w / 2, (xb - xa) / math.hypot(xb - xa, yb - ya) * w / 2)]], OpType.Add)


def _arc(cx, cy, r, a0, a1, n=9):
    return [(cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a))) for a in np.linspace(a0, a1, n)]


# invented marks on a cell 2 wide and 3 high, origin at the lower left
MARKS = (
    [_arc(1, 3.0, 0.95, 195, 345), _arc(1, 0.75, 0.65, 0, 360, 17)],          # bowl over a ring
    [_arc(1, 2.05, 0.9, 0, 360, 21), [(0.75, 1.15), (0.1, 0)], [(1.25, 1.15), (1.9, 0)]],     # ring on two feet
    [[(0, 1.7), (1, 2.9), (2, 1.7)], [(0, 0.1), (1, 1.3), (2, 0.1)]],         # two peaks
    [[(0, 2.2), (0.55, 2.8), (1.45, 1.9), (2, 2.5)], [(0, 0.5), (0.55, 1.1), (1.45, 0.2), (2, 0.8)]],     # two waves
    [[(1, 3), (1.9, 2.0), (1, 1.0), (0.1, 2.0), (1, 3)], [(0.3, 0.1), (1.7, 0.1)]],     # lozenge on a bar
    [_arc(1, 1.5, 1.0, -20, 250, 14), [(1, 1.5), (1, 0.0)]],                    # bow over a post
    [[(0, 1.5), (2, 1.5)], [(1, 3), (1, 2.4)], [(1, 0.6), (1, 0)]],             # bar between two drops
)


def inscription(u0, u1, z0, rows, rng, h=3.0, y=0.0):
    """Cutter for worn marks on the face plane y (front): rows of MARKS from z0 upward, h high, unevenly deep,
    some lost."""
    w = fdm_pick(0.42, 0.6)
    s = h / 3.0
    step = 2 * s + fdm_pick(1.15, 1.6)
    n = int((u1 - u0 + step - 2 * s) / step)
    off = (u1 - u0 - (n * step - (step - 2 * s))) / 2
    out = []
    for r in range(rows):
        k0 = int(rng.integers(0, len(MARKS)))
        for i in range(n):
            if rng.uniform() < 0.1:
                continue
            cs = _strokes([[(x * s, z * s) for x, z in p] for p in MARKS[(k0 + 3 * i + r) % len(MARKS)]], w)
            d = rng.uniform(0.28, 0.5)
            m = Manifold.extrude(cs, d + 1.0).rotate((90, 0, 0)).translate((u0 + off + i * step, y + d, z0 + r * (h + 1.3)))
            out.append(m)
    return U(out)


def eye(r, p, tears=True):
    """The god's sign as relief on the face plane y = 0, proud by p: an eye in a ring, weeping three drops. Centred on
    the origin; the drops hang below the ring."""
    w = max(0.16 * r, fdm_pick(0.6, 1.1))
    s = 48
    ring = CrossSection.circle(r, s) - CrossSection.circle(r - w, s)
    a, q = r - w * 0.7, 0.62 * r                                # lens: two circles through (+-a, 0), q high
    R = (a * a + q * q) / (2 * q)
    lens = CrossSection.circle(R, 96).translate((0, q - R)) ^ CrossSection.circle(R, 96).translate((0, R - q))
    lw = w * 0.9
    if config.FDM:                                              # a plain raised eye
        cs = ring + lens.offset(-0.12 * r, JoinType.Round)
    elif r < 3.0:                                               # small: a raised eye with a drilled pupil
        cs = ring + lens.offset(-0.18 * r, JoinType.Round) - CrossSection.circle(max(0.2 * r, 0.45), 20)
    else:
        cs = ring + (lens - lens.offset(-lw, JoinType.Round)) + CrossSection.circle(0.26 * r, 24)
    if tears:
        q = fdm_pick(0.5, 0.64) * r
        for x, L in ((-q, 0.75), (0, 1.05), (q, 0.75)):
            t = max(0.17 * r, fdm_pick(0.34, 0.76))
            z = -math.sqrt(r * r - x * x) + 0.1
            cs = cs + _strokes([[(x, z), (x, z - L * 0.8 * r)]], 1.5 * t) + CrossSection.circle(t * fdm_pick(1.25, 1.05), 16).translate((x, z - L * 0.8 * r))
    return Manifold.extrude(cs, p + 0.3).rotate((90, 0, 0)).translate((0, 0.3, 0))


def _skull(x, y, z, s, ang=0.0):
    """Human skull on z, facing -Y, about 1.9 s wide. Too small for separate teeth."""
    b = lambda u, v, w, r, k=(1, 1, 1): Manifold.sphere(r * s, 20).scale(k).translate((u * s, v * s, w * s))
    m = U([b(0, 0.15, 1.25, 1.0, (0.92, 1.08, 0.92)), hull(b(-0.42, -0.62, 0.95, 0.3), b(0.42, -0.62, 0.95, 0.3), b(-0.28, -0.62, 0.22, 0.24), b(0.28, -0.62, 0.22, 0.24), b(0, 0.1, 0.45, 0.4))])
    m = D(m, [b(q * 0.38, -0.95, 1.12, 0.27, (1, 1.3, 0.95)) for q in (-1, 1)] + [hull(b(0, -1.0, 0.82, 0.1), b(-0.09, -1.0, 0.62, 0.09), b(0.09, -1.0, 0.62, 0.09))])
    return m.rotate((0, 0, ang)).translate((x, y, z))


def _field(ops, h, pad=0.8):
    lo = np.min([p.bbox()[0] for o, p, _ in ops if o == "add"], 0) - pad
    hi = np.max([p.bbox()[1] for o, p, _ in ops if o == "add"], 0) + pad
    f = Field(lo, hi, config.vox(h))
    f.apply_ops(ops)
    return f


def _straps(f, bands, p):
    """Raised bands on a sculpted field: the surface offset by p inside each band fn(X, Y, Z) <= 0."""
    X, Y, Z = f.grid()
    d0 = f.d.copy()
    for fn in bands:
        f.d = smin(f.d, smax(d0 - p, np.broadcast_to(fn(X, Y, Z), f.d.shape), 0.3), 0.12).astype(np.float32)


def _largest(m):
    return max(m.decompose(), key=lambda q: q.volume())


def _fracture(p, n, rng, k=3, spread=0.45, drop=0.8):
    """Cutters for a broken-off end: k half-spaces scattered around the normal n at the point p."""
    n = np.asarray(n, float) / np.linalg.norm(n)
    e = np.cross(n, (0.31, 0.77, 0.55))
    e /= np.linalg.norm(e)
    g = np.cross(n, e)
    a = rng.uniform(0, 2 * math.pi)
    return [halfspace_cut(np.asarray(p, float) - n * rng.uniform(0, drop),
                          n + spread * (math.cos(a + i * 2 * math.pi / k) * e + math.sin(a + i * 2 * math.pi / k) * g)) for i in range(k)]


# ------------------------------------------------------------------ Fallen Temple
HT = 1.5 * G                        # plate half size
RISE, TREAD = 1.6, 4.0              # front steps
ZP = PH + 3 * RISE                  # podium top
PXW = 33.0                          # podium half width
PYF, PYB = -25.0, 33.0              # podium front edge and back
CY0 = -6.0                          # outer face of the cella front wall
CR = 2.7                            # column radius
CH = 32.0                           # shaft height of a whole column
WELL = (0.0, 3.4, 5.0)              # offering well: x, y, inner radius


def _column(x, y, rng):
    """Whole column: moulded base, fluted shaft with three drum joints, ring, bell capital and abacus."""
    s = config.seg(48)
    d = 0.35
    fl = [] if config.FDM else [cyl((CR + d * 0.5) * math.cos(a), (CR + d * 0.5) * math.sin(a), 2.0, d * 1.6, CH - 3.6, 12)
                                for a in np.linspace(0, 2 * math.pi, 10, endpoint=False)]
    g = gap() / 2
    fl += [cyl(0, 0, z - g, CR + 1, 2 * g, s) - cyl(0, 0, z - 1, CR - 0.35, 3, s) for z in (10.2, 18.6, 26.4)]
    shaft = D(cyl(0, 0, 0, CR, CH, s, r2=CR - 0.25), fl)
    ab = CR + 1.5
    m = U([shaft, box(-CR - 0.7, CR + 0.7, -CR - 0.7, CR + 0.7, -0.4, 0.9), cyl(0, 0, 0.8, CR + 0.6, 0.8, s, r2=CR + 0.1),
           cyl(0, 0, CH - 1.4, CR + 0.25, 0.8, s), cyl(0, 0, CH - 0.1, CR - 0.25, 1.8, s, r2=CR + 1.3), box(-ab, ab, -ab, ab, CH + 1.6, CH + 3.0)])
    pp = [(CR * math.cos(t), CR * math.sin(t), z) for t, z in zip(rng.uniform(0, 6.28, 8), rng.uniform(3, CH - 3, 8))]
    sp = [(sx * ab, sy * ab, CH + 1.7) for sx, sy in ((1, -1),)]
    return D(m, pits_spalls(pp, sp, rng)).rotate((0, 0, rng.uniform(-3, 3))).translate((x, y, ZP - 0.2))


def _architrave(rng):
    """What is left of the entablature over the two left porch columns: two fasciae, a frieze with discs, broken
    off toward the middle in block steps."""
    x0, x1, y, z = -32.6, -8.0, -20.0, ZP + CH + 2.8
    m = U([box(x0, x1, y - 2.5, y + 2.5, z - 0.05, z + 2.0), box(x0, x1, y - 2.8, y + 2.8, z + 1.9, z + 4.0),
           hull(box(x0, x1, y - 2.8, y + 2.8, z + 3.9, z + 4.0), box(x0 - 0.7, x1, y - 3.6, y + 3.6, z + 4.8, z + 5.6))])
    r = fdm_pick(0.8, 1.0)
    for x in np.arange(x0 + 2.4, x1 - 2.0, 3.6):
        m = m + U([cyl_y(x, z + 2.95, r, y - 3.2, y + 3.2, config.seg(24))])
    cuts = [box(-9.6, 0, y - 9, y + 9, z + 1.9, z + 9), box(-12.8, 0, y - 9, y + 9, z + 4.4, z + 9)]
    cuts += _fracture((-8.3, y, z + 1), (1, 0, -0.2), rng, spread=0.3)
    cuts += [crack([(-22.4, z + 6), (-21.4, z + 3.6), (-23.0, z + 1.8), (-22.2, z - 0.5)], y=y - 2.8), box(-20.3 - gap() / 2, -20.3 + gap() / 2, y - 9, y - 2.35, z - 1, z + 4)]
    cuts += [box(-20.3 - gap() / 2, -20.3 + gap() / 2, y + 2.35, y + 9, z - 1, z + 4)]
    return D(m, cuts)


def _statue(rng):
    """Headless robed figure, 25 mm to the broken neck, standing on z = 0 and facing -Y: a bowl in the right hand, the
    left arm broken off, a mantle over the left shoulder."""
    zs = [0, 1.0, 6.0, 12.0, 15.5]
    rs = [5.0, 4.8, 4.1, 3.3, 3.3]
    amp = fdm_pick(0.34, 0.42)
    nf = fdm_pick(13, 9)

    def robe(X, Y, Z):
        R = np.interp(Z, zs, rs)
        th = np.arctan2(Y / 0.8, X)
        fold = amp * np.cos(nf * th + 0.9 * np.sin(Z * 0.33) + 0.5 * np.sin(3 * th)) * np.interp(Z, [0, 9, 14.5], [1.0, 0.8, 0.0])
        d = (np.sqrt(X ** 2 + (Y / 0.8) ** 2) - R - fold) * 0.82
        return np.maximum(np.maximum(d, Z - 15.5), -Z - 0.3)
    ops = [("add", Func(robe, (-6, -5, -0.4), (6, 5, 15.6)), 0.0), ("add", Ellipsoid((0, 0, 17.0), (3.7, 2.6, 5.2)), 1.2),
           ("add", Cone((-3.4, 0.1, 20.6), (3.4, 0.1, 20.6), 1.8), 1.0), ("add", Cone((0, 0, 21), (0, -0.2, 26), 1.55), 0.8),
           ("add", Cone((-4.6, 0, 20.4), (-5.6, -0.8, 15.4), 1.55, 1.35), 0.6), ("add", Cone((-5.6, -0.8, 15.4), (-1.6, -4.4, 15.0), 1.3, 1.0), 0.3),
           ("add", Ellipsoid((-0.9, -4.7, 15.1), (1.6, 1.2, 0.9)), 0.4),
           ("add", Cone((4.6, 0, 20.4), (5.7, -0.3, 16.0), 1.55, 1.45), 0.6)]
    for q in (-1, 1):                                           # toes under the hem
        ops.append(("add", Ellipsoid((q * 1.7, -4.2, 0.5), (1.2, 1.6, 0.9)), 0.2))
    w = fdm_pick(0.5, 0.9)
    for k, (dz, dy) in enumerate(((0, 0), (-1.7, 0.0), (-3.4, 0.1))):    # mantle folds from the left shoulder to the right hip
        a, b, c = np.array((4.2 - 0.3 * k, -1.0, 21.8 + dz)), np.array((0.8 - 0.4 * k, -2.75 + dy, 18.0 + dz * 0.8)), np.array((-3.3, -1.9, 13.6 + dz * 0.55))
        ops += [("add", Cone(a, b, w, w * 1.15), 0.35), ("add", Cone(b, c, w * 1.15, w), 0.35)]
    for x in (1.2, 2.6, -1.5):                                   # the mantle's folds down the back
        ops.append(("add", Cone((x * 0.8, 2.0, 21.0), (x, 0.8 * math.sqrt(4.2 ** 2 - x * x) - 0.1, 5.0), w, w * 1.3), 0.5))
    m = _field(ops, 0.22).to_manifold()
    m = D(m, _fracture((0, 0, 24.4), (0.1, -0.2, 1), rng, spread=0.4) + [c ^ box(4.2, 20, -9, 9, 13.5, 18.5) for c in _fracture((5.4, -0.2, 16.6), (0.25, 0, -1), rng, spread=0.3)])
    s = config.seg(32)
    bowl = D(cyl(0, 0, 0, 1.1, 1.7, s, r2=2.4) + cyl(0, 0, 1.69, 2.4, 0.5, s), [cyl(0, 0, 0.9, 0.9, 1.4, s, r2=fdm_pick(1.75, 1.35))])
    return U([_largest(m), bowl.translate((-0.7, -5.0, 15.5)), hull(cyl(-0.7, -5.0, 15.4, 1.1, 0.2, s), Manifold.sphere(0.5, 12).translate((-0.7, -3.0, 12.6)))]) ^ box(-9, 9, -9, 9, -0.3, 40)


def _plinth(rng):
    """Statue plinth: base step, die with a line of marks in front and the eye on both sides, cap."""
    a, b = 6.4, 5.8
    m = U([box(-a - 0.8, a + 0.8, -b - 0.8, b + 0.8, -0.4, 1.4), box(-a, a, -b, b, 0, 7.0),
           hull(box(-a, a, -b, b, 5.4, 5.5), box(-a - 0.8, a + 0.8, -b - 0.8, b + 0.8, 6.3, 7.4))])
    m = D(m, [inscription(-5.6, 5.6, 2.2, 1, rng, h=2.4, y=-b)] 
          + [box(-4.4, 4.4, -a - 1, -a + 0.4, 2.2, 5.0).rotate((0, 0, r)) for r in (90, 270)]
          + [halfspace_cut((-a + 0.2, -b, 7.4), (-1, -0.8, 1.2), 20.0)])
    return U([m] + [eye(1.35, 0.4, tears=False).translate((0, -a + 0.4, 3.6)).rotate((0, 0, r)) for r in (90, 270)])


def _pediment(rng):
    """The whole pediment lying face up: base line on y = 0, apex at +Y, underside at z = 0."""
    W, H_, t = 23.0, 13.0, 3.0
    tri = CrossSection([[(-W, 0), (W, 0), (W, 0.9), (0, H_), (-W, 0.9)]])
    inner = CrossSection([[(-W + 6.6, 2.0), (W - 6.6, 2.0), (0, H_ - 3.0)]])
    m = Manifold.extrude(tri, t + 1.2) - Manifold.extrude(inner, 5).translate((0, 0, t))
    step = tri.offset(-0.9, JoinType.Miter)                       # raking cornice in two fillets
    m = D(m, [Manifold.extrude(tri - step, 1.0).translate((0, 0, t + 0.6))])
    # eye() is a relief on a front face: laid on its back it looks up
    e = eye(fdm_pick(2.5, 2.7), 0.7, tears=False).rotate((-90, 0, 0)).translate((0, 5.3, t))
    rays = [prism([(0.0, -0.3), (0.0, 0.6), (4.6, 0.6), (4.6, -0.3)], -fdm_pick(0.4, 0.6), fdm_pick(0.4, 0.6)).rotate((0, 0, a)).translate((0, 5.3, t))
            for a in (-75, -98, 75, 98)]
    dent = [box(x - 0.6, x + 0.6, 1.9, 2.0 + fdm_pick(0.8, 1.1), t - 0.1, t + 0.7) for x in np.arange(-13.2, 13.3, fdm_pick(2.2, 3.3)) if abs(x) > 3.2]
    dent = [d ^ Manifold.extrude(inner.offset(0.2, JoinType.Miter), 9) for d in dent]
    disc = U([cyl(0, H_ - 0.2, 0, 2.0, t + 0.4, config.seg(32)), cyl(0, H_ - 0.2, 0, 1.1, t + 1.1, config.seg(24))])
    rays = [r ^ Manifold.extrude(inner, 9) for r in rays]
    return U([m, e, disc] + rays + dent)


def _pediment_parts(rng):
    m = _pediment(rng)
    # jagged break lines in plan
    ja = [(-60, -5), (-4.6, -5), (-3.4, 1.8), (-6.0, 4.2), (-4.2, 7.4), (-5.4, 10.0), (-3.8, 20), (-60, 20)]
    jb = [(-10.4, -5), (-11.6, 1.6), (-9.6, 3.4), (-11.0, 5.6), (-9.8, 20), (60, 20), (60, -5)]
    A = D(m, [Manifold.extrude(CrossSection([ja[::-1]] if CrossSection([ja]).area() <= 0 else [ja]), 9).translate((0, 0, -1)), box(-22.0, 21.2, -9, 40, 9, 10),
              box(21.6, 40, -9, 40, -1, 9)])
    B = D(m, [Manifold.extrude(CrossSection([jb[::-1]] if CrossSection([jb]).area() <= 0 else [jb]), 9).translate((0, 0, -1))])
    sl = math.degrees(math.atan2(RISE, TREAD))
    A = A.rotate((sl, 0, 0)).translate((16.2, -37.3, PH - 0.35))
    B = B.translate((16, 0, 0)).rotate((0, 0, -16)).rotate((sl, 0, 4)).translate((2.4, -35.9, PH - 0.2))
    return [A, B]


def _podium(rng):
    """Stepped podium: ashlar sides with a base and a cap moulding, three front steps of jointed blocks, flagged top."""
    g = gap()
    parts = [box(-PXW, PXW, PYF, PYB, PH - 0.5, ZP - 0.6), flags(-PXW, PXW, PYF, PYB, ZP - 0.7, ZP, rng, 7.4)]
    c = fdm_pick(1.9, 3.8)
    for face, L, cx, cy in (("left", PYB - PYF, -PXW, (PYB + PYF) / 2), ("right", PYB - PYF, PXW, (PYB + PYF) / 2), ("back", 2 * PXW, 0, PYB)):
        tex = ashlar_texture(L, PH, PH + 3.8, rng, quoins=False, drafted=False, course=(c, c), length=(6.0, 9.0))
        cap = hull(box(-L / 2 - 0.7, L / 2 + 0.7, -0.7, 0.2, ZP - fdm_pick(0.7, 1.05), ZP - 0.05), box(-L / 2, L / 2, -0.01, 0.2, ZP - fdm_pick(1.5, 1.85), ZP - 1.4))
        parts += [place(tex, face, cx, cy), place(cap, face, cx, cy)]
    for k in (1, 2):
        y = PYF - TREAD * (3 - k)
        st = box(-PXW, PXW, y, PYF + 0.5, PH - 0.5, PH + RISE * k)
        xs = np.arange(-PXW + rng.uniform(5, 9), PXW - 4, 10.5)
        st = D(st, [box(x - g / 2, x + g / 2, y - 1, y + TREAD - 0.02, PH + RISE * (k - 1) + 0.2, 20) for x in xs])
        parts.append(st)
    chips = [(x, PYF - TREAD * (3 - k), PH + RISE * k) for x, k in ((-26, 1), (-12.4, 2), (-19.6, 2), (-5.4, 1), (-30, 3), (-9, 3), (4, 3))]
    return D(U(parts), pits_spalls([], chips, rng))


def _well(rng):
    """(cutter, kerb and contents) of the offering well."""
    x, y, r = WELL
    s = config.seg(64)
    cut = cyl(x, y, 1.3, r, 20, s)
    g = math.degrees(gap() / (r + 1)) / 2
    kerb = [sector(r - 0.01, r + 2.0, a + g, a + 45 - g, ZP - 0.5, ZP + 1.9) for a in np.arange(8, 368, 45)]
    kerb = U(kerb + [cyl(0, 0, ZP - 0.5, r + 1.7, 2.1, s) - cyl(0, 0, 0, r + 0.3, 20, s)]).translate((x, y, 0))
    kerb = D(kerb, [halfspace_cut((x + 4.6, y - 5.2, ZP + 0.9), (0.7, -0.8, 1.0), 20.0)])
    z = 1.3
    # masonry rings of the shaft, coins, a bowl, a cup and bones
    ring = [cyl(x, y, zz - 0.15, r + 0.3, fdm_pick(0.3, 0.5), s) for zz in (3.4, 5.3)]
    gifts = [cyl(0, 0, -0.3, fdm_pick(0.75, 0.95), 0.8, 16).rotate((rng.uniform(-20, 20), rng.uniform(-20, 20), 0)).translate((x + q * math.cos(a), y + q * math.sin(a), z + 0.1))
             for q, a in zip(rng.uniform(0.6, 4.0, fdm_pick(16, 9)), rng.uniform(0, 6.28, 16))]
    gifts += [_jar(x + 2.4, y + 1.8, z, 1.4, 3.6, 0, rng), _skull(x - 1.8, y + 1.0, z - 0.2, 1.5, 15), bone((x - 3, y - 2.2, z + 0.5), (x + 1.4, y - 2.9, z + 0.6), 0.5)]
    pool = [Manifold.sphere(1.0, s).scale((3.4, 3.0, 0.9)).translate((x + 0.6, y - 0.4, z))]
    return U([cut] + ring), [kerb], U(gifts + pool) ^ cyl(x, y, 1.0, r + 0.2, 9, s)


def fallen_temple(seed=216):
    rng = np.random.default_rng(seed)
    c = course()
    n = int(round(STOREY / c))
    top = ZP + n * c
    parts = [paving_plate(HT, HT, rng, 7.4), _podium(rng)]
    Ls, ym = PYB - CY0, (PYB + CY0) / 2
    back = wall(2 * PXW, ZP, n, rng, parity=1, prof=[(-33, ZP + 7), (-24, ZP + 9), (-15, ZP + 16), (-9, ZP + 27), (-4, ZP + 33), (3, top), (33, top)],
                ops=[dict(u=17.0, z0=ZP + 9.0, w=7.0, h=17.0, arch=True)], cracks=[[(4, top), (5.6, top - 7), (3.4, top - 13), (5.2, top - 20), (4.0, top - 25)],
                                                                          [(-12, ZP + 18), (-10.4, ZP + 12), (-12.6, ZP + 6), (-11.0, ZP + 1)]])
    left = wall(Ls, ZP, n, rng, parity=2, prof=[(-19.5, top), (-4, top), (1, ZP + 31), (6, ZP + 22), (12, ZP + 13), (19.5, ZP + 9)],
                ops=[dict(u=-7.0, z0=ZP + 9.0, w=7.0, h=17.0, arch=True)], cracks=[[(-14, top), (-15.4, top - 8), (-13.4, top - 15), (-15, top - 22)]])
    right = wall(Ls, ZP, 4, rng, prof=[(-19.5, ZP + 3), (-8, ZP + 6), (0, ZP + 3), (8, ZP + 8), (13, ZP + 5), (19.5, ZP + 8)])
    front = wall(2 * PXW, ZP, 5, rng, parity=1, prof=[(-33, ZP + 10), (-27, ZP + 9), (-22, ZP + 6), (-15.6, ZP + 4), (-15.4, ZP), (15.4, ZP), (15.6, ZP + 4), (33, ZP + 4)])
    parts += [place(back, "back", 0, PYB), place(left, "left", -PXW, ym), place(right, "right", PXW, ym), place(front, "front", 0, CY0)]
    # columns: porch, then cella
    parts += [_column(-28.4, -20, rng), _column(-16.2, -20, rng), _architrave(rng), column_stump(16.2, -20, ZP - 0.2, 20.0, CR, rng), column_stump(28.4, -20, ZP - 0.2, 6.0, CR, rng),
              column_stump(-24, 3, ZP - 0.2, 25.0, CR, rng), _column(-24, 18, rng), column_stump(24, 3, ZP - 0.2, 4.2, CR, rng), column_stump(24, 18, ZP - 0.2, 14.0, CR, rng)]
    # the fallen column of the right row, in drums toward the porch
    d0, yaw = np.array((20.4, -1.2)), 214.0
    e = np.array((math.cos(math.radians(yaw)), math.sin(math.radians(yaw))))
    for off, L, dy in ((0.0, 6.2, 0), (7.4, 5.4, 5), (13.9, 3.6, -7)):
        p = d0 + e * off
        parts.append(drum(p[0], p[1], ZP - 0.2, CR, L, yaw + dy, rng))
    cap = U([cyl(0, 0, 0, CR - 0.25, 1.8, config.seg(48), r2=CR + 1.3), cyl(0, 0, -1.6, CR - 0.3, 1.7, config.seg(48)), box(-CR - 1.5, CR + 1.5, -CR - 1.5, CR + 1.5, 1.7, 3.1)])
    parts.append(cap.rotate((112, 0, 0)).rotate((0, 0, 24)).translate((3.6, -14.6, ZP + 3.4)) ^ box(-60, 60, -60, 60, ZP - 0.4, 90))
    # statue, well and the groove between them
    parts += [U([_plinth(rng), _statue(rng).translate((0, 0.8, 7.3))]).translate((0, 23.2, ZP))]
    cut, kerb, gifts = _well(rng)
    parts += kerb
    groove = [box(-0.8, 0.8, WELL[1] + WELL[2] - 1, 16.6, ZP - 0.6, ZP + 3)]
    # rubble: under the broken back wall inside, outside the right wall, in front of the front left corner
    parts.append(rubble(mound(27.0, 28.0, 14.0, 11.0, 5.0), (11.5, 31.0, 19.6, 31.0), rng, n=fdm_pick(26, 14), z=ZP, size=(2.0, 3.8), spots=[]))
    parts.append(rubble(mound(35.0, 17.0, 5.0, 15.0, 4.0), (33.4, 37.9, 2.0, 32.0), rng, n=fdm_pick(18, 10), size=(1.8, 2.6)))
    parts.append(rubble(mound(12.0, 36.0, 16.0, 4.5, 3.4), (-3.0, 28.0, 33.4, 37.9), rng, n=fdm_pick(18, 10), size=(1.8, 2.6)))
    parts += [block(x, y, z, s, rng) for x, y, z, s in ((12.6, 15.0, ZP + 0.8, 3.2), (15.6, 11.4, ZP + 0.6, 2.6), (28.6, 9.0, ZP + 1.0, 3.6), (20.8, -14.0, ZP + 0.7, 3.0), (31.0, -14.0, ZP + 0.7, 2.8),
                                                       (24.0, -12.0, ZP + 0.4, 2.0), (-29.0, 26.5, ZP + 0.8, 3.0), (-13.2, 26.8, ZP + 0.6, 2.4))]
    parts += _pebbles([(-36, -30), (-30, -36), (-14.6, -36.2), (36, -20), (-35.6, 4), (-35.8, 22), (-20, 35.8), (36, -8)], rng, (1.6, 2.6))
    parts += _pediment_parts(rng)
    # a camp in the shelter of the high corner
    parts.append(_campfire(-14.4, 11.6, ZP, rng))
    # growth
    parts += [place(creeper([(22.6, ZP), (23.8, ZP + 6), (22.0, ZP + 13), (24.4, ZP + 20), (23.4, ZP + 27), (25.4, ZP + 32)], rng), "back", 0, PYB),
              place(creeper([(-4.6, ZP), (-5.4, ZP + 7), (-3.6, ZP + 13)], rng), "back", 0, PYB),
              place(creeper([(5.4, ZP), (6.6, ZP + 6), (4.8, ZP + 12), (5.8, ZP + 17)], rng), "left", -PXW, ym),
              place(creeper([(-17.0, ZP), (-16.2, ZP + 8), (-17.6, ZP + 15), (-16.4, ZP + 23)], rng), "left", -PXW, ym)]
    parts += [tuft(x, y, PH, rng) for x, y in ((-35.8, -14), (-35.6, 13), (-35.8, 30), (-10, 35.8), (-30, 35.8), (36, -30), (35.8, -3), (-22, -35.8))]
    parts += [tuft(x, y, ZP, rng, 2.3) for x, y in ((-28.8, 9.6), (28.6, 13.0), (-9.6, 28.0), (9.4, 21.0), (-29, -11), (11.0, -9.2))]
    m = D(U(parts), [cut] + groove)
    return {"temple": U([m, gifts]) ^ box(-HT, HT, -HT, HT, 0, 120)}


fallen_temple.open_view = ((),)


# ------------------------------------------------------------------ Broken Statue Plaza
H = G                               # plate half size
PC = (-6.0, 7.4)                    # plinth centre and centre of the paving
ZL = 13.8                           # plinth top


def _radial_paving(rng):
    """Bevelled plate paved in rings around PC: staggered radial joints, sunken and cracked flags, and long cracks
    running out from the place where the head struck."""
    g, dep = gap(), fdm_pick(0.4, 0.45)
    cx, cy = PC
    cuts = []
    rs = [13.0 + fdm_pick(4.7, 7.0) * k for k in range(11)]
    for k, (r0, r1) in enumerate(zip(rs[:-1], rs[1:])):
        cuts.append(cyl(0, 0, PH - dep, r0 + g / 2, 2, config.seg(128)) - cyl(0, 0, PH - 1, r0 - g / 2, 4, config.seg(128)))
        n = int(round(2 * math.pi * (r0 + r1) / 2 / fdm_pick(6.4, 11.0)))
        off = rng.uniform(0, 360 / n)
        for j in range(n):
            a = off + 360.0 * j / n
            cuts.append(box(r0, r1, -g / 2, g / 2, PH - dep, PH + 1).rotate((0, 0, a)))
            q = rng.uniform()
            if q < 0.12:
                cuts.append(sector(r0, r1, a, a + 360 / n, PH - dep, PH + 1))
            elif q < 0.34 and not config.FDM:
                pa, pb = a + rng.uniform(0.2, 0.5) * 360 / n, a + rng.uniform(0.5, 0.8) * 360 / n
                P, Q = [(r * math.cos(math.radians(t)), r * math.sin(math.radians(t))) for r, t in ((r0, pa), (r1, pb))]
                L = math.hypot(Q[0] - P[0], Q[1] - P[1])
                cuts.append(box(0, L, -g / 2, g / 2, PH - dep, PH + 1).rotate((0, 0, math.degrees(math.atan2(Q[1] - P[1], Q[0] - P[0])))).translate((P[0], P[1], 0)))
    cuts = [U(cuts).translate((cx, cy, 0))]
    w = fdm_pick(0.6, 0.8)
    for a, L in ((-150, 16), (-108, 12), (62, 15), (10, 14), (120, 13))[:fdm_pick(5, 2)]:
        p = np.array((13.0, -12.0))
        for i in range(int(L / 3)):
            t = math.radians(a + rng.uniform(-32, 32))
            q = p + 3.4 * np.array((math.cos(t), math.sin(t)))
            cuts.append(box(-w / 2, 3.4 + w / 2, -w / 2, w / 2, PH - 0.7, PH + 1).rotate((0, 0, math.degrees(t))).translate((p[0], p[1], 0)))
            p = q
    m = 0.9
    return D(bevel_plate(-H, H, -H, H, PH, 0.6), [U(cuts) ^ box(-H + m, H - m, -H + m, H - m, 0, 9)])


def _colossus_foot(side, h, rng):
    """Sandaled foot of the colossus, 16 mm long, toes toward -Y, sole on z = 0, broken off h above it. side: +1 = big toe
    at +X."""
    ops = [("add", Ellipsoid((0, 4.2, 2.9), (2.9, 3.2, 3.0)), 0.0), ("add", Cone((0, 3.0, 4.2), (0.2 * side, -5.0, 2.2), 2.9, 2.3), 1.0),
           ("add", Ellipsoid((0.2 * side, -4.6, 1.9), (3.5, 3.4, 2.1)), 1.0), ("add", Cone((0, 3.2, 4.5), (0, 3.6, h + 4), 2.75, 3.1), 1.4)]
    ops += [("add", Sphere((q * 2.5, 2.8, 6.0), 1.15), 0.6) for q in (-1, 1)]
    for x, y, r, L in ((2.45, -8.6, 1.3, 2.2), (0.75, -8.7, 0.95, 2.0), (-0.75, -8.2, 0.9, 1.9), (-2.1, -7.4, 0.85, 1.8), (-3.2, -6.3, 0.8, 1.6)):
        ops.append(("add", Ellipsoid((x * side, y, r + 0.75), (r, L, r)), 0.25))
        if not config.FDM:
            ops.append(("add", Ellipsoid((x * side, y - L * 0.55, 2 * r + 0.45), (r * 0.6, 0.65, 0.35)), 0.05))      # nail
    f = _field(ops, 0.2)
    b = fdm_pick(0.75, 0.9)
    _straps(f, [lambda X, Y, Z: np.abs(Y + 0.35 * Z + 4.2) - b, lambda X, Y, Z: np.abs(Z - 7.9 + 0.12 * Y) - b,
                lambda X, Y, Z: np.maximum(np.abs(X - 0.9 * side) - b, np.maximum(Y - 1.2, -Y - 7.6 - 0.1 * Z)),
                lambda X, Y, Z: np.abs(0.8 * Y + 0.6 * Z - 3.5) - b], fdm_pick(0.45, 0.6))
    m = f.to_manifold()
    sole = hull(cyl(0, 4.4, 0, 3.3, 1.1, 32), cyl(0.3 * side, -4.4, 0, 4.0, 1.1, 32), cyl(1.7 * side, -8.6, 0, 2.2, 1.1, 24))
    m = U([m ^ box(-9, 9, -20, 20, 0.4, 60), sole])
    dowel = cyl(0, 3.6, h - 3.0, fdm_pick(0.8, 0.9), 9, 20)
    return D(m, _fracture((0, 3.5, h + 0.6), (rng.uniform(-0.2, 0.2), 0.3, 1), rng, k=4, spread=0.28, drop=1.2) + ([] if config.FDM else [dowel]))


def _colossus_head(rng):
    """Head of the colossus, 18 mm from chin to crown, upright and facing -Y about the origin: blind eyes, broken
    nose, a diadem with the god's eye, hair in long locks, broken neck."""
    ops = [("add", Ellipsoid((0, 1.0, 3.2), (5.5, 6.5, 5.9)), 0.0), ("add", Ellipsoid((0, -1.5, -1.6), (4.5, 4.7, 6.6)), 1.6),
           ("add", Cone((-2.1, -2.7, -5.9), (2.1, -2.7, -5.9), 1.9), 1.2), ("add", Sphere((0, -4.7, -7.0), 1.45), 1.0),
           ("add", Cone((0, 1.0, -4), (0, 1.6, -13), 3.3, 3.5), 1.2)]
    for q in (-1, 1):
        ops += [("sub", Ellipsoid((q * 2.15, -6.6, 0.0), (1.75, 1.7, 1.15)), 0.5), ("add", Ellipsoid((q * 2.05, -4.75, -0.05), (1.45, 1.1, 0.85)), 0.1),
                ("add", Cone((q * 3.9, -4.1, 1.2), (q * 2.2, -5.75, 1.75), fdm_pick(0.55, 0.75), fdm_pick(0.6, 0.8)), 0.4), ("add", Cone((q * 2.2, -5.75, 1.75), (q * 0.7, -6.05, 1.2), fdm_pick(0.6, 0.8), fdm_pick(0.6, 0.8)), 0.4),
                ("add", Ellipsoid((q * 2.9, -4.4, -2.6), (1.5, 1.2, 1.3)), 1.0), ("add", Sphere((q * 0.75, -6.35, -2.45), 0.62), 0.3),
                ("add", Ellipsoid((q * 5.0, 0.2, -0.6), (0.8, 1.4, 2.0)), 0.3), ("sub", Ellipsoid((q * 5.9, -0.1, -0.4), (0.5, 0.7, 1.1)), 0.2)]
    ops += [("add", Cone((0, -5.8, 1.3), (0, -7.4, -1.9), 0.65, 0.95), 0.4),
            ("add", Cone((-1.6, -5.35, -4.15), (0, -6.15, -3.85), 0.4, 0.55), 0.25), ("add", Cone((1.6, -5.35, -4.15), (0, -6.15, -3.85), 0.4, 0.55), 0.25),
            ("add", Cone((-1.1, -5.6, -5.0), (1.1, -5.6, -5.0), 0.6, 0.6), 0.25)]
    # hair: a mass over the nape and the temples, combed into locks
    ops += [("add", Ellipsoid((0, 2.3, 0.0), (5.5, 5.3, 5.6)), 0.4), ("add", Cone((0, 3.4, -2), (0, 3.2, -6.4), 4.0, 3.3), 0.8)]
    r = fdm_pick(0.7, 0.95)
    for a in np.arange(-14, 195, fdm_pick(14.9, 20.8)):
        t = math.radians(a)
        ct, st = math.cos(t), max(-0.3, math.sin(t))
        p = [np.array(q) for q in ((5.2 * ct, 1.6 + 5.9 * st, 3.4), (5.3 * ct, 2.2 + 5.2 * st, 0.2), (4.6 * ct, 2.8 + 4.2 * st, -3.4), (3.6 * ct, 3.0 + 3.4 * st, -6.0 - 0.5 * math.sin(a)))]
        ops += [("add", Cone(u, v, r, r), 0.2) for u, v in zip(p[:-1], p[1:])]
    f = _field(ops, 0.2)
    b = fdm_pick(0.9, 1.0)
    _straps(f, [lambda X, Y, Z: np.abs(Z - 4.0 - 0.10 * Y) - b], 0.75)
    if not config.FDM:                                                # combed crown
        X, Y, Z = f.grid()
        th = np.arctan2(Y - 1.0, X)
        up = np.clip((Z - 5.4) / 0.6, 0, 1) * np.clip((np.hypot(X, Y - 1.0) - 1.2) / 1.5, 0, 1)
        f.d = (f.d + 0.2 * np.cos(17 * th + 0.35 * Z) * up).astype(np.float32)
    pts = [f.surface_point((x, 0, z), (0, -1, 0)) for x, z in ((3.2, 2.9), (3.8, 1.0), (3.0, -1.4), (3.6, -3.2), (2.6, -5.0))]
    for p, q in zip(pts[:-1], pts[1:]):                               # crack over brow and cheek
        f.sub(Cone(p, q, 0.4), 0.1)
    m = _largest(f.to_manifold())
    m = U([m, eye(1.9, 1.0, tears=False).rotate((6, 0, 0)).translate((0, -5.75, 3.8))])
    cuts = _fracture((0, 1.5, -10.6), (0.1, 0.1, -1), rng, k=4, spread=0.45) + [halfspace_cut((0, -7.3, -1.9), (0.35, -1.0, -0.35), 6.0) ^ box(-2, 2, -12, -5, -3.4, 0.4)]
    cuts += [cyl(0, 1.5, -20, 0.9, 11.8, 20)]
    return D(m, cuts)


def _colossus_hand(rng):
    """Left hand of the colossus lying palm up on z = 0, fingers half closed, broken at the wrist (+Y) and with one
    finger lost."""
    ops = [("add", Box((0, 0, 1.7), (2.9, 3.3, 1.4), 1.2), 0.0), ("add", Cone((0, 3.0, 1.9), (0.1, 8.0, 2.2), 1.9, 2.1), 1.0),
           ("add", Ellipsoid((-2.2, 0.8, 2.5), (1.4, 2.4, 1.3)), 0.6)]
    for i, (x, L) in enumerate(((-2.25, 3.6), (-0.75, 4.1), (0.75, 3.8), (2.2, 3.0))):
        r = 0.95 - 0.06 * i
        a, b = np.array((x, -3.0, 1.7)), np.array((x * 1.1, -3.0 - L * 0.75, 2.3))
        ops.append(("add", Cone(a, b, r, r * 0.95), 0.2))
        if i != 2:
            q = b + (0, -L * 0.18, L * 0.55)
            ops += [("add", Cone(b, q, r * 0.95, r * 0.88), 0.1), ("add", Cone(q, q + (0, L * 0.38, L * 0.28), r * 0.88, r * 0.8), 0.1)]
    t0, t1 = np.array((-2.7, 0.8, 2.6)), np.array((-4.3, -2.2, 3.6))
    ops += [("add", Cone(t0, t1, 1.2, 1.0), 0.3), ("add", Cone(t1, t1 + (0.9, -1.8, 1.2), 1.0, 0.85), 0.1)]
    f = _field(ops, 0.2)
    m = f.to_manifold()
    return D(m, _fracture((0, 6.6, 2), (0.1, 1, 0.1), rng, spread=0.4))


def _colossus_shin(rng):
    """Piece of the shin, 13 mm long, lying along X on z = 0, with a greave: ridge, borders and knee disc."""
    f = _field([("add", Cone((-9, 0, 3.0), (9, 0, 3.7), 3.0, 3.9), 0.0), ("add", Cone((-9, -2.9, 4.3), (9, -3.6, 5.4), 0.8, 1.0), 0.5)], 0.25)
    b = fdm_pick(0.6, 0.75)
    _straps(f, [lambda X, Y, Z: np.abs(X + 3.6) - b, lambda X, Y, Z: np.abs(X - 1.2) - b, lambda X, Y, Z: np.abs(X - 3.4) - b], fdm_pick(0.45, 0.6))
    m = f.to_manifold()
    return D(m, _fracture((-6.6, 0, 3), (-1, 0.1, 0.1), rng, k=4, spread=0.35) + _fracture((6.6, 0, 3), (1, -0.1, 0.2), rng, k=4, spread=0.35) + ([] if config.FDM else [cyl(0, 0, 0, 0.9, 30, 20).rotate((0, 90, 0)).translate((3.8, 0, 3.4))]))


def _great_plinth(rng):
    """Plinth of the colossus about the z axis: two steps, base moulding, die with the inscription in front, the eye on
    both sides and a panel at the back, cornice. A corner is knocked off."""
    a = 10.4
    z0, z1 = PH + 2.2, ZL - 2.6
    m = [box(-a - 2.4, a + 2.4, -a - 2.4, a + 2.4, PH - 0.5, PH + 1.2), box(-a - 1.2, a + 1.2, -a - 1.2, a + 1.2, PH, z0),
         hull(box(-a - 0.9, a + 0.9, -a - 0.9, a + 0.9, z0 - 0.1, z0 + 0.4), box(-a, a, -a, a, z0 + 1.2, z0 + 1.3)), box(-a, a, -a, a, z0, z1 + 1),
         hull(box(-a, a, -a, a, z1 - 0.1, z1), box(-a - 1.2, a + 1.2, -a - 1.2, a + 1.2, z1 + 1.2, z1 + 1.8)), box(-a - 1.2, a + 1.2, -a - 1.2, a + 1.2, z1 + 1.7, ZL)]
    zc = (z0 + 1.3 + z1) / 2
    cuts = []
    for r in (0, 180):                                                      # sunk panels
        cuts.append(box(-a + 1.4, a - 1.4, -a - 1, -a + 0.35, z0 + 1.6, z1 - 0.5).rotate((0, 0, r)))
    m = D(U(m), cuts)
    m = D(m, [inscription(-a + 1.8, a - 1.8, z0 + fdm_pick(1.95, 2.2), fdm_pick(2, 1), rng, h=fdm_pick(1.75, 3.6), y=-a + 0.35)])
    sign = U([eye(2.5, 0.6, tears=False).translate((0, 0, zc))] + [box(q * 6.4 - 1.9, q * 6.4 + 1.9, -0.55, 0.3, zc - 0.55 + d, zc + 0.55 + d) for q in (-1, 1) for d in (-1.6, 1.6)])
    m = U([m] + [sign.translate((0, -a, 0)).rotate((0, 0, r)) for r in (90, 270)] + [sign.translate((0, -a + 0.35, 0)).rotate((0, 0, 180))])
    ck = [] if config.FDM else [crack([(5.0, ZL + 1), (4.0, ZL - 3), (5.6, z0 + 3), (4.4, PH + 1)], y=-a + 0.2, dep=2.0)]
    g = gap() / 2                                                           # joints of the cornice and the steps
    ck += [box(x - g, x + g, -a - 9, -a - 0.4, PH - 1, PH + 2.2).rotate((0, 0, r)) for r in (0, 90, 180, 270) for x in (-6.4, 2.6)]
    ck += [box(x - g, x + g, -a - 1.25, -a - 0.8, z1 + 1.8, ZL + 1).rotate((0, 0, r)) for r in (0, 90, 180, 270) for x in (-4.0, 4.6)]
    return D(m, ck + [halfspace_cut((a + 1.2, -a - 1.2, ZL - 4.4), (1.0, -0.9, 0.8), 30.0) ^ box(0, 40, -40, 0, PH + 2.3, 60)])


def _basin(x, y, rng):
    """Dry round basin: moulded rim with a broken gap, cracked floor, a dead spout in the middle, weeds."""
    s = config.seg(96)
    R, z = 8.4, PH + 3.4
    m = U([cyl(0, 0, PH - 0.5, R, 1.3, s), cyl(0, 0, PH, R - 0.7, 2.4, s), hull(cyl(0, 0, z - fdm_pick(1.4, 2.0), R - 0.7, 0.1, s), cyl(0, 0, z - fdm_pick(0.6, 1.2), R, fdm_pick(0.6, 1.2), s))])
    m = D(m, [cyl(0, 0, PH + 0.6, R - 2.3, 9, s)])
    g = gap() / 2
    cuts = [box(R - 2.6, R + 1, -g, g, PH + 0.9, z + 1).rotate((0, 0, a)) for a in np.arange(12, 372, fdm_pick(45, 90))]
    cuts += [sector(R - 3, R + 2, 205, 246, PH + 1.3, z + 2), halfspace_cut((0, R, z - 0.4), (0.3, 1.0, 1.3), 6.0) ^ box(-2, 4, 5, 12, 0, 20)]
    fl = [(0.6, -5.8), (-0.8, -3), (1.4, -0.4), (0.2, 2.8), (1.6, 5.8)]
    for (xa, ya), (xb, yb) in zip(fl[:-1], fl[1:]):
        cuts.append(box(0, math.hypot(xb - xa, yb - ya), -g, g, PH + 0.1, PH + 1).rotate((0, 0, math.degrees(math.atan2(yb - ya, xb - xa)))).translate((xa, ya, 0)))
    spout = U([cyl(0, 0, PH, 1.9, 1.6, 32, r2=1.4), cyl(0, 0, PH + 1.5, 1.2, 2.6, 24)])
    spout = D(spout, [halfspace_cut((0, 0, PH + 3.8), (0.5, 0.2, 1.0), 20.0)] + ([] if config.FDM else [cyl(0, 0, PH + 2.4, 0.5, 5, 16)]))
    m = U([D(m, cuts), spout])
    zf = PH + 0.6
    m = U([m, _dirt(-2.4, 2.6, zf, 3.0, 2.4, 0.9), _dirt(3.0, -2.2, zf, 2.4, 2.8, 0.8)]
          + [_weed(a, b, zf + 0.4, rng, h) for a, b, h in ((-2.6, 2.6, 4.2), (-4.0, 0.4, 3.0), (3.2, -2.4, 4.4), (3.6, 1.8, 3.2), (-0.6, -4.4, 3.4), (0.6, 4.4, 3.0), (-3.4, -2.6, 2.6))])
    out = [block(6.4 * math.cos(math.radians(a)) * 1.55, 6.4 * math.sin(math.radians(a)) * 1.55, PH + 0.5, 2.0, rng) for a in (214, 236)]
    return U([m] + out).translate((x, y, 0))


def _weed(x, y, z, rng, h=4.0, n=5):
    """Dry weed: blades that bow outward from one root."""
    r0, r1, r2 = fdm_pick((0.55, 0.47, 0.36), (0.95, 0.85, 0.7))
    ball = lambda p, r: Manifold.sphere(r, 10).translate(tuple(p))
    out = [Manifold.sphere(1.0, 12).scale((1.2, 1.2, 0.6)).translate((x, y, z))]
    for k in range(fdm_pick(n, n - 1)):
        a = 2 * math.pi * k / fdm_pick(n, n - 1) + rng.uniform(-0.35, 0.35)
        d, q = np.array((math.cos(a), math.sin(a), 0.0)), h * rng.uniform(0.75, 1.1)
        p = [np.array((x, y, z)) + d * u * q + (0, 0, v * q) for u, v in ((0.02, 0.0), (0.16, 0.6), (0.48, 1.0))]
        out += [hull(ball(p[0], r0), ball(p[1], r1)), hull(ball(p[1], r1), ball(p[2], r2))]
    return U(out)


def _dirt(x, y, z, rx, ry, h):
    return Manifold.sphere(1.0, config.seg(32)).scale((rx, ry, h)).translate((x, y, z))


def statue_plaza(seed=217):
    rng = np.random.default_rng(seed)
    parts = [_radial_paving(rng), _great_plinth(rng).translate((PC[0], PC[1], 0))]
    parts += [_colossus_foot(1, 8.6, rng).rotate((0, 0, -5)).translate((PC[0] - 4.8, PC[1] + 0.6, ZL - 0.1)),
              _colossus_foot(-1, 13.0, rng).rotate((0, 0, 6)).translate((PC[0] + 4.8, PC[1] + 2.6, ZL - 0.1))]
    # the head on its side, crown to the left, looking up to the front, sunk in the paving
    hd = _colossus_head(rng).rotate((0, 0, 38)).rotate((0, -68, 0)).rotate((0, 0, 8))
    hd = hd.translate((11.2, -13.6, PH + 4.2))
    parts.append(hd ^ box(-H, H, -H, H, PH - 0.6, 60))
    parts.append((_colossus_hand(rng).rotate((0, 0, 28)).translate((15.2, 2.0, PH - 0.4))))
    parts.append(_colossus_shin(rng).rotate((0, 0, 64)).translate((15.4, 17.6, PH - 0.5)))
    parts.append(_basin(-15.8, -15.8, rng))
    # rubble under the broken corner and round the fragments
    parts.append(rubble(mound(8.6, -5.4, 4.4, 4.2, 2.2), (4.2, 13.0, -9.6, -1.2), rng, n=fdm_pick(9, 6), size=(1.7, 2.8)))
    parts.append(rubble(mound(23.6, 11.0, 3.0, 7.0, 1.8), (21.0, 25.2, 4.0, 18.0), rng, n=fdm_pick(8, 5), size=(1.6, 2.4)))
    parts += _pebbles([(-22, 0), (-23.0, 20), (-4, 23.2), (9.6, 23.4), (-3.4, -9.0), (3.0, -22.8), (22.6, -3.0), (8.8, 10.0), (-4.4, -22.0), (23, 22.6)], rng, (1.4, 2.6))
    parts += [block(PC[0] - 8.6, PC[1] - 7.4, ZL + 0.5, 2.2, rng), block(PC[0] + 0.4, PC[1] + 8.8, ZL + 0.6, 2.6, rng), block(PC[0] - 3.0, PC[1] + 9.0, ZL + 0.4, 1.8, rng)]
    # growth: the plinth's back and left side, joints of the paving
    a = 10.4
    parts += [creeper([(6.6, PH + 1.4), (7.4, PH + 5), (5.8, PH + 9), (7.4, PH + 11.6)], rng).rotate((0, 0, 180)).translate((PC[0], PC[1] + a, 0)),
              creeper([(-7.4, PH + 2), (-8.2, PH + 6), (-6.8, PH + 9)], rng).rotate((0, 0, -90)).translate((PC[0] - a, PC[1], 0))]
    parts += [tuft(x, y, PH, rng, h) for x, y, h in ((-23.4, 9, 2.8), (-12, 23.4, 2.8), (9.4, 15.4, 3.0), (23.2, -22.8, 3.2), (-23, -4.4, 2.6), (3.6, -17.0, 2.4), (2.0, 23.4, 2.4))]
    parts.append(tuft(PC[0] + 9.6, PC[1] + 9.4, ZL, rng, 2.4))
    return {"plaza": U(parts) ^ box(-H, H, -H, H, 0, 90)}


statue_plaza.open_view = ((),)
statue_plaza.open_el = 40.0


# ------------------------------------------------------------------ Plundered Tomb Row
NX, NY = 1.5 * G, 0.5 * G           # plate half sizes
TW = 23.6                           # width of a tomb
ZF = PH + 1.0                       # tomb floors
YB = 12.0                           # back faces
LIPR = 2.0                          # lip under the lift-off roof
FITR = 0.55                         # its clearance to the wall core (inner stones stand 0.2 mm proud)


def _sealed_tomb(rng):
    """Left: tomb with pilasters, a stepped roof and a stone door that robbers broke at the foot."""
    c = course()
    w, yf = TW / 2 - 0.5, -4.0
    n = fdm_pick(8, 7)
    z1 = PH + n * c
    d, ym = YB - yf, (YB + yf) / 2
    body = [box(-w, w, yf, YB, PH - 0.5, z1)]
    tex = lambda L, q, dr=True: ashlar_texture(L, PH, z1, rng, parity=q, quoins=q > 0 and not config.FDM, drafted=dr, course=(c, c), length=fdm_pick((5.4, 8.0), (7.6, 10.5)))
    front = D(tex(2 * w, 0), [box(-fdm_pick(8.3, 20), fdm_pick(8.3, 20), -3, 3, 0, 28.6)])
    body += [place(front, "front", 0, yf), place(tex(d, 1), "left", -w, ym), place(tex(d, 2), "right", w, ym), place(tex(2 * w, 1), "back", 0, YB)]
    # frame of the door: pilasters, lintel with marks
    zd = ZF + 23.0
    body += [box(q * 7.3 - 1.4, q * 7.3 + 1.4, yf - 1.1, yf + 0.3, PH - 0.2, zd + 0.1) for q in (-1, 1)]
    body += [box(q * 7.2 - 1.8, q * 7.2 + 1.8, yf - 1.5, yf + 0.3, PH - 0.2, PH + 1.8) for q in (-1, 1)]
    lin = hull(box(-9.0, 9.0, yf - 1.1, yf + 0.3, zd, zd + 0.1), box(-9.6, 9.6, yf - 1.6, yf + 0.3, zd + 0.5, z1 - 0.4))
    body.append(D(lin, [inscription(-8.4, 8.4, zd + fdm_pick(0.9, 0.7), 1, rng, h=min(2.4, z1 - 1.6 - zd), y=yf - 1.55)]))
    body.append(box(-9.8, 9.8, yf - 2.0, yf + 0.3, PH - 0.5, ZF))                       # sill
    # roof: cornice, three steps, broken urn
    a, b = w + 1.0, d / 2 + 0.9
    hi = [hull(box(-w, w, -d / 2, d / 2, z1 - 0.9, z1 - 0.8), box(-a, a, -b, b, z1 + 0.1, z1 + 1.4))]
    z = z1 + 1.3
    for k in range(3):
        q = 2.4 + 2.5 * k
        hi.append(box(-a + q, a - q, -b + q, b - q, z, z + 2.3))
        hi.append(box(-a + q - 0.35, a - q + 0.35, -b + q - 0.35, b - q + 0.35, z + 1.5, z + 2.3) if not config.FDM else None)
        z += 2.25
    s = config.seg(32)
    urn = D(U([cyl(0, 0, z - 0.2, 1.7, 1.0, s, r2=1.0), cyl(0, 0, z + 0.7, 1.0, 2.4, s, r2=2.2), cyl(0, 0, z + 3.05, 2.2, 1.6, s, r2=1.7)]),
            [halfspace_cut((0.2, 0, z + 3.6), (0.7, -0.4, 1.0), 20.0), cyl(0, 0, z + 2.6, fdm_pick(1.0, 0.6), 5, s)])
    hi = D(U(hi), [halfspace_cut((a - 0.4, -b, z1 + 1.4), (1, -1.1, 1.3), 20.0)])
    body.append(U([hi, urn]).translate((0, ym, 0)))
    m = U(body)
    # chamber with a pyramid ceiling, and the hole in the door
    ch = U([box(-7.6, 7.6, yf + 2.6, YB - 2.4, ZF, 18.0), hull(box(-7.6, 7.6, yf + 2.6, YB - 2.4, 17.9, 18.0), box(-2.2, 2.2, yf + 7.6, YB - 7.0, 23.4, 23.5))])
    recess = box(-5.9, 5.9, yf - 3, yf + 0.7, ZF, zd)
    hole = Manifold.extrude(CrossSection([[(-5.9, 0), (3.2, 0), (2.0, 3.0), (3.4, 5.6), (0.8, 7.2), (0.6, 10.2), (-2.0, 9.4), (-3.4, 12.6), (-5.9, 11.8)]]), 8).rotate((90, 0, 0)).translate((0, yf + 4.0, ZF))
    m = D(m, [ch, recess, hole])
    # door slab: two leaves with borders and a sign each, cracks running up from the hole
    zz = zd - 6.4
    door = [box(-5.0, 5.0, yf + 0.45, yf + 0.9, 16.6, zd - 1.0) - box(-4.0, 4.0, yf, yf + 2, 17.6, zd - 2.0), eye(fdm_pick(2.5, 2.6), 0.5, tears=False).translate((0, yf + 0.7, zz))]
    m = U([m] + door)
    m = D(m, [crack([(-2.4, ZF + 9), (-1.2, ZF + 14), (-3.0, ZF + 17), (-2.0, zd)], y=yf + 0.6), crack([(2.6, ZF + 5), (4.4, ZF + 8.4), (3.6, ZF + 12.6), (5.6, ZF + 15)], y=yf + 0.6),
              None if config.FDM else crack([(-w + 1, 27), (-w + 2.2, 22), (-w + 0.8, 16)], y=yf)])
    # what lies behind the hole
    m = U([m, _skull(-2.6, yf + 5.4, ZF - 0.1, 1.7, -14), bone((-5.6, yf + 3.8, ZF + 0.5), (-0.4, yf + 3.2, ZF + 0.6), 0.55), bone((0.0, yf + 6.0, ZF + 0.5), (4.6, yf + 4.6, ZF + 0.5), 0.55)])
    return m


def _open_tomb(rng):
    """Middle: tomb with an arched doorway 30 mm high; roof is a separate print. Sarcophagus along the back wall."""
    c = course()
    n = int(round(STOREY / c))
    w, yf = TW / 2, -5.6
    d, ym = YB - yf, (YB + yf) / 2
    door = dict(u=0.0, z0=ZF, w=13.0, h=30.4, arch=True, door=True)
    front = wall(2 * w, PH, n, rng, ops=[door], cracks=[[(7.2, 37.9), (8.4, 33), (7.4, 29)]], quoins=False)
    back = wall(2 * w, PH, n, rng, parity=1, cracks=[[(-4, 37.9), (-2.6, 31), (-4.6, 25), (-3.2, 19), (-5, 13)]])
    left, right = wall(d, PH, n, rng, parity=2), wall(d, PH, n, rng, parity=1)
    parts = [flags(-w + 1, w - 1, yf + 0.6, YB - 1, PH - 0.5, ZF, rng, 5.2), box(-w + 1, w - 1, yf - 0.6, yf + 1, PH - 0.5, ZF)]
    parts += [place(front, "front", 0, yf), place(back, "back", 0, YB), place(left, "left", -w, ym), place(right, "right", w, ym)]
    # engaged half-columns beside the door, with block capitals under the eaves
    for q in (-1, 1):
        x = q * 9.9
        parts += [box(min(q * 8.1, q * w), max(q * 8.1, q * w), yf - 0.6, yf + 0.3, PH - 0.2, 35.4), cyl(x, yf, PH - 0.2, 1.3, 33.0, config.seg(32)) ^ box(-30, 30, -30, yf + 0.5, 0, 60), box(x - 1.7, x + 1.7, yf - 1.7, yf + 0.3, PH - 0.2, PH + 1.8),
                  hull(cyl(x, yf, 33.4, 1.3, 0.1, 32) ^ box(-30, 30, -30, yf + 0.5, 0, 60), box(x - 1.7, x + 1.7, yf - 1.7, yf + 0.3, 35.0, 36.4))]
    # sarcophagus
    sx, sy, sz, yc = 7.6, 3.1, 6.4, YB - T - 3.5
    chest = U([box(-sx - 0.6, sx + 0.6, yc - sy - 0.6, yc + sy + 0.6, ZF - 0.3, ZF + 1.1), box(-sx, sx, yc - sy, yc + sy, ZF, ZF + sz)])
    chest = D(chest, [box(-sx + 1.2, sx - 1.2, yc - sy + 1.2, yc + sy - 1.2, ZF + 1.6, ZF + 9)] + [box(x - 1.6, x + 1.6, yc - sy - 1, yc - sy + 0.35, ZF + 2.0, ZF + sz - 0.9) for x in (-5.0, 5.0)])
    parts += [chest, eye(1.9, 0.5, tears=False).translate((0, yc - sy, ZF + 3.8))]
    parts += [_skull(5.0, yc + 0.2, ZF + 2.4, 1.4, 20), bone((-5.4, yc - 0.7, ZF + 2.0), (2.6, yc - 0.3, ZF + 2.1), 0.55), bone((-5.6, yc + 0.8, ZF + 2.0), (0.6, yc + 0.5, ZF + 2.1), 0.55),
              box(-sx + 1, 4.4, yc - 1.4, yc + 1.4, ZF + 1.2, ZF + 1.9)]
    # its lid: pushed off to the front left, one end on the floor
    lid = hull(box(-sx - 0.4, sx + 0.4, -sy - 0.4, sy + 0.4, 0, 1.1), box(-sx + 1.2, sx - 1.2, -0.7, 0.7, 2.4, 2.5))
    lid = D(lid, [halfspace_cut((sx - 0.6, -sy, 0.6), (1.0, -0.9, 0.3), 20.0), box(1.2 - gap() / 2, 1.2 + gap() / 2, -9, 9, 0.6, 9).rotate((0, 0, 12))])
    parts.append(lid.rotate((-34, 0, 0)).rotate((0, 0, 9)).translate((-0.6, yc - 3.2, ZF + sz - 1.9)) ^ box(-w + 1, w - 1, yf + 2, YB, ZF - 0.3, 60))
    # shelf with urns on the back wall
    yi = YB - T + 0.1
    parts.append(prism([(yi, 24.0), (yi - 4.0, 24.0), (yi - 4.0, 22.7), (yi - 0.2, 18.8), (yi, 18.8)], -8.4, 8.4))
    for x, r, h, br in ((-6.0, 1.4, 4.4, 0), (-2.2, 1.6, 3.6, 0), (2.4, 1.3, 4.6, 1), (6.2, 1.5, 4.0, 0)):
        parts.append(_jar(x, yi - 2.1, 24.0, r, h, br, rng))
    # the bronze-bound door leaf, forced open to the street, its top broken off
    leaf = box(7.0, 8.7, yf - 6.2, yf + 0.2, PH - 0.3, 25.0)
    leaf = D(leaf, _fracture((7.8, yf - 3.0, 23.4), (0.1, -0.5, 1), rng, spread=0.3) + [box(6, 7.35, yf - 5.2, yf - 1.4, z0, z0 + 6.4) for z0 in (PH + 2.4, PH + 11.0)]
             + [box(8.35, 10, yf - 5.2, yf - 1.4, z0, z0 + 6.4) for z0 in (PH + 2.4, PH + 11.0)])
    parts.append(leaf)
    return U(parts)


def _tomb_roof(rng):
    """Gabled slab roof of the middle tomb: overlapping slabs on 45-degree slopes, gables with the god's eye, corner blocks,
    hollow inside; a lip drops into the walls."""
    w, yf = TW / 2, -5.6
    z0 = PH + STOREY
    a, ya, yb = w + 1.0, yf - 1.8, YB + 0.7                              # eaves, gable faces
    zt = z0 + 2.0                                                        # top of the cornice
    pr = lambda x, y0, y1, b=0.0: Manifold.extrude(CrossSection([[(-x, 0), (x, 0), (x, b), (0, x + b), (-x, b)]]), y1 - y0).rotate((90, 0, 0)).translate((0, y1, 0))
    m = [box(-w - 0.4, w + 0.4, yf - 1.2, YB + 0.1, z0, z0 + 1.0), box(-a, a, ya, yb, z0 + fdm_pick(0.9, 0.0), zt), pr(a - 1.6, yf - 0.6, YB - 0.4).translate((0, 0, zt - 0.05))]
    # slabs: rows of wedges, each lapping over the one below
    k = fdm_pick(4, 3)
    L = (a - 0.2) * math.sqrt(2) / k
    th = fdm_pick(1.0, 0.8)
    for q in (-1, 1):
        for i in range(k):
            s0, s1 = i * L, (i + 1) * L + (0.6 if i < k - 1 else 0)
            row = prism([(s0, -0.8), (s1, -0.8), (s1, th * 0.35), (s0, th)], ya, yb)                 # (a, b, e) -> y, z, x
            ys = [ya + (yb - ya) * f for f in ((0.34, 0.68) if i % 2 else (0.5,)) if not (config.FDM and i != 1)]
            row = D(row, [box(y - gap() / 2, y + gap() / 2, s0 - 0.1, s0 + L, th - fdm_pick(0.75, 0.6), 3) for y in ys])
            row = row.transform([[0, 1, 0, 0], [1, 0, 0, 0], [0, 0, 1, 0]])   # x = up the slope, y along the ridge
            row = row.rotate((0, -45, 0)).translate((-a + 0.9, 0, zt))
            m.append(row if q < 0 else row.scale((-1, 1, 1)))
    zr = zt + a - 0.9
    m.append(box(-1.3, 1.3, ya, yb, zr - 1.6, zr + 1.2))
    m += [box(q * (a - 1.6) - 1.6, q * (a - 1.6) + 1.6, y0, y0 + 3.4, zt - 0.1, zt + 3.0) for q in (-1, 1) for y0 in (ya, yb - 3.4)]
    m += [Manifold.sphere(1.5, config.seg(24)).translate((q * (a - 1.6), y0 + 1.7, zt + 3.7)) for q, y0 in ((-1, ya), (1, yb - 3.4), (-1, yb - 3.4))]
    # raking cornice and sign on both gables
    for y, r in ((yf - 0.6, 0), (YB - 0.4, 180)):
        e = eye(3.0, 0.7, tears=not config.FDM).translate((0, 0, zt + fdm_pick(5.4, 4.4)))
        m.append(e.rotate((0, 0, r)).translate((0, y, 0)))
    m = U(m)
    hollow = pr(a - 5.6, yf + 2.9, YB - 3.1, 1.0).translate((0, 0, z0 - 0.01))
    ix, y0, y1 = w - T - FITR, yf + T + FITR, YB - T - FITR
    lip = box(-ix, ix, y0, y1, z0 - LIPR, z0 + 0.1) - box(-ix + 1.5, ix - 1.5, y0 + 1.5, y1 - 1.5, z0 - 9, z0 + 1)
    m = U([D(m, [hollow]), lip])
    return D(m, [crack([(6.4, zt + 4.4), (5.4, zt + 2.6), (6.8, zt)], y=yf - 0.6), halfspace_cut((a - 0.6, ya, zt + 3.0), (1.0, -1.0, 0.9), 20.0) ^ box(a - 4, a + 5, ya - 3, ya + 6, zt, zt + 20)])


def _ruined_tomb(rng):
    """Right: collapsed tomb. Its back wall of burial niches is laid open over a slope of rubble."""
    c = course()
    n = int(round(STOREY / c))
    top = PH + n * c
    w, yf = TW / 2 - 0.4, -4.6
    d, ym = YB - yf, (YB + yf) / 2
    back = wall(2 * w, PH, n, rng, parity=1, quoins=not config.FDM, prof=[(-12, PH + 19), (-7, PH + 26), (-1, PH + 31), (4, top), (12, top)], cracks=[[(3, 36), (1.6, 30), (3.4, 24), (1.8, 17), (3, 9)]])
    left = wall(d, PH, n, rng, parity=2, quoins=not config.FDM, prof=[(-9, top), (-4, PH + 30), (0, PH + 24), (4, PH + 17), (9, PH + 14)])
    right = wall(d, PH, n, rng, parity=1, quoins=not config.FDM, prof=[(-9, PH + 3), (-3, PH + 7), (3, PH + 11), (9, PH + 19)])
    front = wall(2 * w, PH, n, rng, quoins=not config.FDM, prof=[(-12, PH + 14), (-8.4, PH + 11), (-6.2, PH + 7), (-5.8, PH), (5.4, PH), (5.8, PH + 4), (12, PH + 4)])
    parts = [flags(-w + 1, w - 1, yf + 0.6, YB - 1, PH - 0.5, ZF, rng, 5.2),
             place(front, "front", 0, yf), place(back, "back", 0, YB), place(left, "left", -w, ym), place(right, "right", w, ym)]
    # niche block: two columns, three rows (the lowest behind the rubble), its broken top following the wall
    y0, y1 = YB - T - 5.0, YB - T + 0.2
    ix = w - T + 0.1
    nb = box(-ix, ix, y0, y1, ZF - 0.3, PH + 27.5)
    nw, rows = 6.8, ((8.4, 6.4), (18.0, 6.4))
    cuts, fill = [], []
    for j, (z, h) in enumerate(rows):
        for i, x in enumerate((-4.3, 4.3)):
            shape = [(x - nw / 2, z), (x + nw / 2, z), (x + nw / 2, z + h - 2.2), (x + nw / 2 - 2.6, z + h + 0.4), (x - nw / 2 + 2.6, z + h + 0.4), (x - nw / 2, z + h - 2.2)]
            fr = CrossSection([shape])
            cuts.append(Manifold.extrude(fr, 9).rotate((90, 0, 0)).translate((0, y0 + 4.2, 0)))
            fill.append(Manifold.extrude(fr.offset(0.9, JoinType.Miter) - fr, 0.8).rotate((90, 0, 0)).translate((0, y0 + 0.3, 0)))
    cuts += [box(5.0, 20, y0 - 5, y1 + 1, PH + 25.4, 60)]
    g = gap() / 2
    cuts += [box(-20, 20, y0 - 1, y0 + 0.35, z - g, z + g) for z in (6.8, 16.6)]
    parts.append(U([D(nb, cuts)] + fill))
    s0 = 1.45
    parts += [_skull(-6.0, y0 + 2.0, 8.3, s0, 12), bone((-4.6, y0 + 1.4, 8.9), (-1.4, y0 + 1.6, 9.0), 0.5), bone((-4.4, y0 + 2.8, 8.9), (-1.6, y0 + 2.6, 9.0), 0.5),
              _jar(3.0, y0 + 2.0, 8.4, 1.4, 4.2, 0, rng), _jar(5.9, y0 + 2.2, 8.4, 1.3, 3.4, 1, rng),
              _skull(5.9, y0 + 2.0, 17.9, s0, -16), _skull(3.0, y0 + 2.0, 17.9, s0, 10)]
    # top left niche still closed by its slab
    sl = box(-4.3 - nw / 2 - 0.1, -4.3 + nw / 2 + 0.1, y0 - 0.1, y0 + 4.4, 17.8, 24.0)
    sl = D(sl, [box(-9, 0, y0 - 1, y0 + 9, 23.0, 40), inscription(-7.2, -1.4, 18.8, 1, rng, h=fdm_pick(3.0, 3.0), y=y0 - 0.1)])
    parts.append(sl)
    # rubble from the roof, spilling through the front; the lintel and a roof slab on it
    parts.append(rubble(lambda x, y: 4.4 * (1 - (x / 12.0) ** 2 * 0.55) * np.clip((y + 13.5) / 9.0, 0, 1) * np.clip((9 - y) / 4.0, 0.45, 1), (-w + T - 0.2, w - T + 0.2, yf + 0.2, y0 + 0.4), rng, n=fdm_pick(20, 11), size=(1.8, 3.2)))
    parts.append(rubble(lambda x, y: 2.6 * (1 - ((x - 0.4) / 7.5) ** 2) * (1 - ((y + 4.2) / 7.6) ** 2), (-6.6, 7.4, -12.4, yf + 0.6), rng, n=fdm_pick(12, 7), size=(1.6, 2.6)))
    lint = D(box(-7.6, 7.6, -1.5, 1.5, -1.6, 1.6), ([] if config.FDM else [inscription(-6.8, 6.8, -1.1, 1, rng, h=2.2, y=-1.5)]) + _fracture((7.2, 0, 0), (1, 0.1, 0.3), rng, spread=0.35))
    parts.append(lint.rotate((0, -24, 0)).rotate((0, 0, 14)).translate((1.4, -4.6, PH + 6.0)))
    slab = D(box(-4.2, 4.2, -3.6, 3.6, -0.7, 0.8), _fracture((3.6, 1, 0), (1, 0.4, 0), rng, spread=0.4) + [box(-9, 9, -g, g, 0.4, 3)])
    parts.append(slab.rotate((26, 14, 30)).translate((-4.0, 0.8, PH + 5.4)))
    parts += [place(creeper([(6.0, PH), (7.0, PH + 7), (5.2, PH + 13), (7.2, PH + 20), (6.0, PH + 27)], rng), "back", 0, YB), tuft(w - 1.2, YB - 3.0, PH + 14.2, rng, 2.2)]
    return U(parts)


def _spade(foot, tip, w=3.4, L=4.6):
    """Spade with its blade down at foot, leaning to tip, D-less plain crutch handle."""
    foot, tip = np.asarray(foot, float), np.asarray(tip, float)
    ax = (tip - foot) / np.linalg.norm(tip - foot)
    side = np.cross(ax, (0.0, 1.0, 0.0))
    side /= np.linalg.norm(side)
    fwd = np.cross(ax, side)
    t = fdm_pick(0.8, 1.2)
    bl = hull(box(-w / 2, w / 2, -t / 2, t / 2, 1.0, L), box(-w / 4, w / 4, -t / 2, t / 2, 0, 0.1))
    bl = U([bl, hull(box(-w / 2, w / 2, -t / 2, t / 2, L - 0.4, L), box(-0.7, 0.7, -0.7, 0.7, L + 1.0, L + 1.2))])
    bl = bl.transform(np.hstack([np.column_stack([side, fwd, ax]), foot.reshape(3, 1)]))
    r = fdm_pick(0.55, 0.7)
    return U([bl, rod(foot + ax * (L - 0.5), tip, r, 12), rod(tip - side * 1.7, tip + side * 1.7, r, 12)] + [Manifold.sphere(r * 1.15, 12).translate(tuple(tip + q * side * 1.7)) for q in (-1, 1)])


def _pickaxe(foot, tip, ang=0.0):
    """Pickaxe standing on its haft end at foot, head at tip: a bowed two-pointed iron."""
    foot, tip = np.asarray(foot, float), np.asarray(tip, float)
    r = fdm_pick(0.55, 0.7)
    a = math.radians(ang)
    s = np.array((math.cos(a), math.sin(a), 0.0))
    ax = (tip - foot) / np.linalg.norm(tip - foot)
    out = [rod(foot, tip + ax * 1.0, r, 12)]
    p = [tip + s * q * 1.0 for q in (-1, 1)]
    ball = lambda c, rr: Manifold.sphere(rr, 14).translate(tuple(c))
    out.append(hull(ball(p[0], 0.95), ball(p[1], 0.95)))
    for q, c in zip((-1, 1), p):
        out.append(hull(ball(c, 0.9), ball(c + s * q * 2.2 - ax * 0.6, 0.72)))
        out.append(hull(ball(c + s * q * 2.2 - ax * 0.6, 0.72), ball(c + s * q * 4.0 - ax * 1.8, fdm_pick(0.42, 0.6))))
    return U(out)


def _storm_lantern(x, y, z):
    """Lantern standing on z: four-sided light in a frame, cap and carrying ring."""
    s = 1.5
    m = U([box(-s - 0.2, s + 0.2, -s - 0.2, s + 0.2, -0.2, 0.8), box(-s, s, -s, s, 0.7, 4.0), hull(box(-s - 0.3, s + 0.3, -s - 0.3, s + 0.3, 3.9, 4.4), box(-0.6, 0.6, -0.6, 0.6, 5.6, 5.7))])
    e = fdm_pick(0.6, 0.9)
    pan = box(-s + e, s - e, -s - 1, -s + fdm_pick(0.6, 0.4), 1.3, 3.5)
    flame = hull(cyl(0, 0, 1.0, 0.7, 0.8, 12), cyl(0, 0, 3.2, 0.3, 0.2, 12))
    r, t = fdm_pick(1.1, 1.35), fdm_pick(0.4, 0.55)
    ring = Manifold.revolve(CrossSection.circle(t, 12).translate((r, 0)), 28).rotate((90, 0, 0)).translate((0, 0, 5.5 + r))
    return U([D(m, [pan.rotate((0, 0, 90 * k)) for k in range(4)]), flame, ring]).rotate((0, 0, 24)).translate((x, y, z))


def _loot_sack(x, y, z, rng):
    """Slumped cloth sack, open at the top, with coins and a cup in the mouth and more coins beside it."""
    zs, rs = [-0.3, 0.7, 2.0, 3.2, 3.9, 5.2], [2.5, 3.0, 2.8, 1.9, 1.5, 2.3]

    def cloth(X, Y, Z):
        X, Y = X - 0.07 * Z ** 2 * 0.4, Y * 1.12
        th = np.arctan2(Y, X)
        f = np.interp(Z, [0.5, 3.0, 4.0], [0.05, 0.14, fdm_pick(0.24, 0.14)]) * np.cos(8 * th + 0.7 * np.sin(2 * th) + 0.4 * Z)
        d = (np.sqrt(X ** 2 + Y ** 2) - np.interp(Z, zs, rs) - f) * 0.8
        return np.maximum(np.maximum(d, Z - 5.1), -Z - 0.2)
    m = _field([("add", Func(cloth, (-3.6, -3.6, -0.3), (4.0, 3.6, 5.2)), 0.0), ("add", Ellipsoid((0.75, 0, 5.0), (1.5, 1.4, 0.8)), 0.0)], 0.2).to_manifold()
    s = config.seg(24)
    cup = U([cyl(0, 0, 0, fdm_pick(0.55, 0.8), 1.4, s), cyl(0, 0, 1.3, fdm_pick(0.6, 0.8), 1.1, s, r2=1.1)]).rotate((18, 24, 0)).translate((0.5, 0.2, 5.0))
    cr, ch = fdm_pick(0.75, 0.95), fdm_pick(0.6, 0.8)
    coins = [cyl(0, 0, 0, cr, ch, 16).rotate((a, b, 0)).translate((u, v, w)) for u, v, w, a, b in
             ((1.4, -0.7, 5.2, 24, 20), (2.9, -1.6, -0.1, 8, 5), (2.2, -2.7, -0.1, -9, 4), (3.6, -0.2, -0.1, 5, -12))]
    return U([m, None if config.FDM else cup] + coins).rotate((0, 0, rng.uniform(-10, 10))).translate((x, y, z))


def _shards(x, y, z, rng):
    """Broken urn: the lower half still standing, sherds beside it."""
    s = config.seg(28)
    r, q = 1.9, fdm_pick(0.75, 1.1)
    pot = D(U([cyl(0, 0, -0.1, r * 0.6, 2.2, s, r2=r), cyl(0, 0, 2.0, r, 1.6, s, r2=r * 0.8)]), [cyl(0, 0, 0.9, r * 0.62 - fdm_pick(0.3, 0.6), 1.2, s, r2=r - q), cyl(0, 0, 2.05, r - q, 4, s)]
            + _fracture((0, 0, 3.0), (0.4, -0.5, 1), rng, spread=0.45))
    sh = []
    for u, v, a in ((2.7, -0.7, 20), (2.0, 1.4, 130), (-0.6, -2.3, 250)):
        b = sector(1.0, fdm_pick(1.8, 2.1), -45, 45, 0, 2.2).rotate((0, -72, 0)).rotate((0, 0, a))
        sh.append(b.translate((u, v, -b.bounding_box()[2] - 0.2)))
    return U([pot] + sh).translate((x, y, z))


def necropolis(seed=218):
    rng = np.random.default_rng(seed)
    parts = [paving_plate(NX, NY, rng, 6.4)]
    parts += [_sealed_tomb(rng).translate((-G, 0, 0)), _open_tomb(rng), _ruined_tomb(rng).translate((G + 0.2, 0, 0))]
    # robbers' work in front of the left tomb: spoil under the hole, tools
    x = -G
    parts.append(rubble(mound(x - 2.2, -6.6, 5.0, 3.8, 1.9), (x - 7.0, x + 3.4, -10.4, -5.0), rng, n=fdm_pick(9, 5), size=(1.4, 2.2)))
    parts.append(_spade((x + 6.4, -10.0, PH - 0.5), (x + 7.4, -5.6, PH + 17.5)))
    parts.append(_pickaxe((x - 9.4, -10.2, PH - 0.4), (x - 7.0, -5.9, PH + 13.4), 8))
    cb = fdm_pick(0.6, 0.75)                                                     # crowbar left in the breach
    parts += [rod((x + 0.6, -10.8, PH + 0.6), (x - 0.6, -2.4, ZF + 6.4), cb, 12), hull(Manifold.sphere(cb, 12).translate((x + 0.6, -10.8, PH + 0.6)), Manifold.sphere(cb, 12).translate((x + 2.2, -11.4, PH + 0.5)))]
    parts += [_loot_sack(-14.0, -9.2, PH, rng), _storm_lantern(-8.7, -10.2, PH), rope_coil(-31.4, -10.5, PH + 0.1, fdm_pick(1.7, 1.9), 2)]
    parts += [_shards(11.8, -9.6, PH, rng), _jar(0, 0, 0, 1.5, 4.4, 0, rng).rotate((84, 0, 40)).translate((14.8, -8.4, PH + 1.1)) ^ box(-40, 40, -13, 13, PH - 0.3, 20)]
    parts += [_skull(34.0, -9.8, PH - 0.1, 1.8, 25), bone((30.6, -8.2, PH + 0.5), (34.6, -6.6, PH + 0.6), 0.55), bone((16.4, -11.2, PH + 0.5), (20.0, -9.6, PH + 0.6), 0.55), bone((9.6, -11.7, PH + 0.5), (5.2, -11.0, PH + 0.5), 0.5)]
    parts += [tuft(a, b, PH, rng, h) for a, b, h in ((-37, -9.4, 2.6), (-13.0, 10.6, 3.2), (12.9, 10.4, 3.0), (37, -11.4, 2.4), (37.0, 6.0, 2.4), (-13.0, 2.0, 2.4))]
    parts += [place(creeper([(-4.6, PH), (-5.6, PH + 6), (-3.8, PH + 12), (-5.4, PH + 19), (-4.2, PH + 25)], rng), "back", -G, YB),
              place(creeper([(5.6, PH), (6.8, PH + 8), (5.0, PH + 14), (6.2, PH + 22)], rng), "back", 0, YB)]
    return {"tombs": U(parts) ^ box(-NX, NX, -NY, NY, 0, 90), "roof": _tomb_roof(rng) ^ box(-NX, NX, -NY, NY, 0, 120)}


necropolis.open_view = (("roof",),)
necropolis.open_el = 48.0


RUIN_SACRED = {
    "ruin_fallen_temple": ("Fallen Temple", (3, 3), fallen_temple),
    "ruin_statue_plaza": ("Broken Statue Plaza", (2, 2), statue_plaza),
    "ruin_necropolis": ("Plundered Tomb Row", (3, 1), necropolis),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_sacred.py",
#  "items": [
#   {"id": "village:ruin_fallen_temple", "name": "Fallen Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/ruin_fallen_temple.jpg", "function": "fallen_temple",
#    "tags": {
#     "environment": ["ruins", "sewer", "temple"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_necropolis", "name": "Plundered Tomb Row", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/ruin_necropolis.jpg", "function": "necropolis",
#    "tags": {
#     "environment": ["ruins", "sewer", "tomb"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_statue_plaza", "name": "Broken Statue Plaza", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_statue_plaza.jpg", "function": "statue_plaza",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
