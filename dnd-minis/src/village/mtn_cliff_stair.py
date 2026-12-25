"""Mountain Stone Town (#167): Cliff Stair and Landing (`mtn_cliff_stair`, #182).

A flight of steps cut into a rock face, 2x1 squares, one print laid along X:

    stair - a gravel strip at the foot of a craggy cliff (one SDF: stratified rock from
            `mtn_mine._crag`, skyline crags, a rough rock spur under the flight, scree at the foot).
            Seven dressed treads climb left to right out of the spur to a flagged landing at the
            right end. Behind the flight the cliff is cut back to a flat dressed face that follows
            the stair line, with diagonal pick marks; above it the rough rock stands back. On the
            landing a round-headed bench niche is cut into the face under a carved chevron lintel
            band, with a stone bench (slab seat on two carved legs). An iron chain handrail runs on
            stanchions along the open edge of the flight and the landing; an iron lantern hangs on
            a bracket at the head of the stair; a carved waymarker stone stands at the foot.

Modular joins: both end faces are flat at x = +-(G - 0.3). The rock-face profile shared with
other rock-face terrain pieces is: ground (gravel) top at ZG, a dressed face at y = YW, the backing
running to the back edge, the cliff crest at about ZT. The landing at ZL runs out of the right
end face so a ledge or cliff-top piece can continue it. Each end face carries two blind dowel
sockets (DOWEL_D x DOWEL_DEPTH) at y = YD, z = ZD_LO and ZD_HI, for 3 mm dowels or 3 x 3 mm
magnets, so neighbouring pieces line up.

Frame: front = -Y, x along the cliff, z up.
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Displace, Ellipsoid, field_from_ops, rot_matrix
from village.mountain import rune_band
from village.mtn_mine import _crag, _gravel
from village.vkit import G, D, U, box, cyl, cyl_x, cyl_y, prism, rod
from village.vkit_terrain import engrave_key, rock_face_ops

EX = G - 0.3                 # end faces (flat, butt joins)
EY = G / 2 - 0.4             # front / back edges
ZG = 2.5                     # ground (gravel) top
YW = 3.0                     # dressed rock face plane
ZT = 50.0                    # cliff crest
N = 7                        # treads below the landing
RISE, RUN = 2.75, 3.3        # riser height and tread run
X0 = -20.0                   # foot of the first riser
XL = X0 + N * RUN            # front of the landing
ZL = ZG + (N + 1) * RISE     # landing top
HB = 21.0                    # dressed band height above the stair line
YP = -6.6                    # stanchion line (open edge of the flight)
YD, ZD_LO, ZD_HI = 8.0, 7.0, 19.0  # end-face dowel sockets
DOWEL_D, DOWEL_DEPTH = 3.2, 3.5
NX0, NX1 = 9.5, 21.0         # bench niche
NH, NDEP = 11.0, 4.2         # niche straight height, depth into the face

XZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)   # prism: profile in XZ, extruded along Y


def tread(i):
    """(x0, x1, z_top) of tread i = 1..N, and of the landing for i = N + 1."""
    x0 = X0 + (i - 1) * RUN
    x1 = x0 + RUN if i <= N else EX + 5.0
    return x0, x1, ZG + i * RISE


def stair_z(x):
    """Walking surface height at x (ground left of the flight)."""
    if x < X0:
        return ZG
    return tread(min(N + 1, int((x - X0) // RUN) + 1))[2]


# ------------------------------------------------------------------ rock
def rock(seed):
    """Ground strip, cliff backing, spur under the flight and scree as one SDF mesh."""
    rng = np.random.default_rng(seed)
    crag, grav = _crag(seed), _gravel(seed + 10)
    A = 2.1
    yb0 = YW + 2.0                                     # rough face: noise brings it forward to ~YW
    ops = [("add", Displace(Box((0, 0, (ZG - 0.3) / 2), (EX + 1, EY + 1, (ZG - 0.3) / 2)), grav, 0.5), 0.0),
           ("add", Box((0, 0, 0.6), (EX + 1, EY + 1, 0.6)), 0.0)]
    ops += rock_face_ops(EX + 1, yb0, EY + 1, ZT, crag, rng, crest_y=(8.5, 10.0))   # cliff and skyline crags
    # the spur the flight is cut from: one block per tread, standing a little above it, then the landing
    yf = -9.0
    for i in range(1, N + 2):
        x0, x1, z = tread(i)
        x1 = min(x1, EX + 1)
        ops.append(("add", Displace(Box(((x0 + x1) / 2, (yf + YW + 1) / 2, (z + 1.5) / 2),
                                        ((x1 - x0) / 2 + 0.6, (YW + 1 - yf) / 2, (z + 1.5) / 2), r=0.8), crag, A), 1.2))
    # boulder at the foot of the spur, scree in front of the first treads
    ops.append(("add", Displace(Ellipsoid((X0 - 1.0, -8.6, 1.8), (2.6, 2.2, 2.6), rot_matrix(0, 0, 25)), crag, A), 1.0))
    for _ in range(6):
        c = (rng.uniform(-24.0, -12.0), rng.uniform(-11.5, -9.5), ZG - 0.4)
        ops.append(("add", Ellipsoid(c, (rng.uniform(0.7, 1.3), rng.uniform(0.6, 1.0), rng.uniform(0.5, 0.8)),
                                     rot_matrix(0, 0, rng.uniform(0, 180))), 0.4))
    m = field_from_ops(ops, config.vox(0.3), pad=0.8).to_manifold()
    return m ^ box(-EX, EX, -EY, EY, 0.0, 200.0)


def backing():
    """Plain block behind the dressed face: following the stair line up to HB above it, so the cut
    leaves one clean face; its top edge is a straight raking line parallel to the flight (the rough
    rock above stands back of it, leaving an upward-facing ledge)."""
    pts = [(-EX - 1, 0.0), (EX + 1, 0.0), (EX + 1, ZL + HB), (XL, ZL + HB), (X0, ZG + HB), (-EX - 1, ZG + HB)]
    return prism(pts, YW - 1.0, EY + 1.0, A=XZ)


def stair_cut():
    """Everything in front of the dressed face above each tread and the landing; at the foot of
    the flight only the strip next to the face (the scree further out is kept)."""
    cuts = []
    for i in range(1, N + 2):
        x0, x1, z = tread(i)
        cuts.append(box(x0, x1, -30, YW, z, 300))
    cuts.append(box(-EX - 5, X0, -4.0, YW, ZG + 0.6, 300))
    return U(cuts)


def niche_cut():
    """Round-headed bench niche cut into the dressed face on the landing."""
    r = (NX1 - NX0) / 2
    xc = (NX0 + NX1) / 2
    return box(NX0, NX1, YW - 3, YW + NDEP, ZL - 0.1, ZL + NH) + \
        (cyl_y(xc, ZL + NH, r, YW - 3, YW + NDEP, config.seg(64)) ^ box(NX0, NX1, YW - 3, YW + NDEP, ZL + NH, ZL + NH + r + 1))


def tool_marks(rng):
    """Diagonal pick marks on the dressed face, inside the band, clear of the niche (cutters)."""
    if config.FDM:
        return Manifold()
    cuts = []
    for x in np.arange(-EX + 1.2, EX - 1.0, 2.2):
        zs = stair_z(x)
        ztop = ZG + HB + (ZL - ZG) * min(1.0, max(0.0, (x - X0) / (XL - X0)))
        for z in np.arange(zs + 1.6, ztop - 1.2, 2.6):
            xx, zz = x + rng.uniform(-0.4, 0.4), z + rng.uniform(-0.4, 0.4)
            if NX0 - 1.2 < xx < NX1 + 1.2 and zz > ZL - 1:
                continue
            if abs(xx - 4.5) < 2.2 and zz > ZL + 11:   # lantern bracket plate
                continue
            g = box(-0.55, 0.55, -1, 0.12, -0.12, 0.12).rotate((0, rng.uniform(30, 50), 0))
            cuts.append(g.translate((xx, YW, zz)))
    return U(cuts)


def tread_wear(rng):
    """Shallow worn hollows in the middle of each tread (cutters, resin only)."""
    if config.FDM:
        return Manifold()
    out = []
    for i in range(1, N + 1):
        x0, x1, z = tread(i)
        s = Manifold.sphere(1.0, config.seg(32)).scale((1.0, 2.6, 0.25))
        out.append(s.translate(((x0 + x1) / 2 + rng.uniform(-0.2, 0.2), -2.2 + rng.uniform(-0.6, 0.6), z + 0.02)))
    return U(out)


def landing_flags(rng):
    """Flagstone joints on the landing (cutters)."""
    gw = fdm_pick(0.35, 0.7)
    cuts = []
    xs = [XL + 0.4] + list(np.arange(XL + 5.0, EX - 2.0, 5.2)) + [EX + 1]
    for xa, xb in zip(xs[:-1], xs[1:]):
        cuts.append(box(xb - gw / 2, xb + gw / 2, -30, YW - 0.2, ZL - 0.35, ZL + 0.1))
        y = -3.5 + rng.uniform(-1.0, 1.0)
        cuts.append(box(xa, xb, y - gw / 2, y + gw / 2, ZL - 0.35, ZL + 0.1))
    return U(cuts[:-1])


def dowel_sockets():
    out = []
    for s in (-1, 1):
        for z in (ZD_LO, ZD_HI):
            x0, x1 = (s * EX - s * DOWEL_DEPTH, s * EX + s * 2.0)
            out.append(cyl_x(YD, z, DOWEL_D / 2, min(x0, x1), max(x0, x1), config.seg(32)))
    return U(out)


# ------------------------------------------------------------------ fittings
def lintel_band():
    """Carved band over the niche (cutters into the dressed face)."""
    z0, z1 = ZL + NH + (NX1 - NX0) / 2 + 1.0, ZL + NH + (NX1 - NX0) / 2 + 4.2
    if not config.FDM:
        return rune_band(NX0 - 1.0, NX1 + 1.0, z0, z1, YW, pitch=2.8)
    gw = 0.7
    cuts = [box(NX0 - 0.4, NX1 + 0.4, YW - 1, YW + 0.5, z, z + gw) for z in (z0 + 0.3, z1 - 0.3 - gw)]
    cuts += [box(x, x + 1.2, YW - 1, YW + 0.5, z0 + 1.2, z1 - 1.2) for x in np.arange(NX0, NX1 - 1.0, 2.4)]
    return U(cuts)


def bench():
    """Stone bench in the niche: a slab seat with a rounded front arris on two legs with 45-degree
    corbelled tops and an incised lozenge on each leg front."""
    yb = YW + NDEP + 0.1
    yf = YW - 2.2
    zs = ZL + 5.4
    seat = box(NX0 + 0.6, NX1 - 0.6, yf, yb, zs, zs + 1.5)
    seat = seat + cyl_x(yf + 0.6, zs + 0.9, 0.6, NX0 + 0.6, NX1 - 0.6, config.seg(20))
    legs = []
    for xa, xb in ((NX0 + 1.1, NX0 + 3.2), (NX1 - 3.2, NX1 - 1.1)):
        leg = box(xa, xb, yf + 0.5, yb, ZL - 0.3, zs - 1.0)
        cap = Manifold.batch_hull([box(xa, xb, yf + 0.5, yb, zs - 1.01, zs - 1.0),
                                   box(xa - 0.6, xb + 0.6, yf + 0.2, yb, zs + 0.01, zs + 0.02)])
        if not config.FDM:  # incised lozenge on the leg front
            xc, zc = (xa + xb) / 2, (ZL + zs - 1) / 2
            outer = box(-0.7, 0.7, -1, 0.35, -0.7, 0.7).rotate((0, 45, 0)).scale((1.0, 1.0, 1.5))
            inner = box(-0.4, 0.4, -2, 2, -0.4, 0.4).rotate((0, 45, 0)).scale((1.0, 1.0, 1.5))
            leg = leg - (outer - inner).translate((xc, yf + 0.5, zc))
        legs += [leg, cap]
    return U([seat] + legs)


def _link(rw, rc, s):
    """Stadium chain link in the XY plane, long along X: centre-line radius rc, straights 2s."""
    tor = Manifold.revolve(CrossSection.circle(rw, config.seg(16)).translate((rc, 0)), config.seg(24))
    ends = [(tor ^ box(0, 9, -9, 9, -9, 9)).translate((s, 0, 0)), (tor ^ box(-9, 0, -9, 9, -9, 9)).translate((-s, 0, 0))]
    sides = [cyl_x(y, 0, rw, -s - 0.01, s + 0.01, config.seg(16)) for y in (-rc, rc)]
    return U(ends + sides)


def chain(a, b, sag):
    """Hanging chain from a to b: alternate links turned 90 degrees, each touching its neighbours."""
    rw, rc, s = fdm_pick(0.36, 0.5), fdm_pick(0.62, 0.85), fdm_pick(0.38, 0.5)
    pitch = 2 * (rc + s)
    a, b = np.asarray(a, float), np.asarray(b, float)
    u = np.linspace(0, 1, 400)
    P = a[None] + (b - a)[None] * u[:, None]
    P[:, 2] -= 4 * sag * u * (1 - u)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    sl = np.concatenate([[0], np.cumsum(seg)])
    n = max(2, int(math.ceil(sl[-1] / pitch)))
    step = sl[-1] / n
    link = _link(rw, rc, s)
    out = []
    for k in range(n + 1):
        t = min(sl[-1], k * step)
        j = min(len(P) - 2, int(np.searchsorted(sl, t)))
        c = np.array([np.interp(t, sl, P[:, q]) for q in range(3)])
        tv = P[j + 1] - P[max(0, j - 1)]
        tv /= np.linalg.norm(tv)
        n1 = np.cross(tv, (0, 0, 1.0))
        n1 /= np.linalg.norm(n1)
        n2 = np.cross(n1, tv)
        yv = n2 if k % 2 == 0 else n1
        R = np.column_stack([tv, yv, np.cross(tv, yv)])
        out.append(link.transform(np.hstack([R, c.reshape(3, 1)])))
    return U(out)


def handrail():
    """Iron stanchions leaded into the treads along the open edge, with chain swags between them."""
    ps = fdm_pick(1.0, 1.3)
    hp = 11.0
    xs = [(tread(i)[0] + tread(i)[1]) / 2 for i in (1, 3, 5, 7)] + [12.5, EX - 1.4]
    out, tops = [], []
    for x in xs:
        z = stair_z(x)
        out.append(box(x - ps / 2, x + ps / 2, YP - ps / 2, YP + ps / 2, z - 1.0, z + hp))
        out.append(cyl(x, YP, z - 0.2, ps * 0.95, 0.6, config.seg(24)))                       # lead socket
        out.append(Manifold.sphere(ps * 0.8, config.seg(24)).translate((x, YP, z + hp + 0.2)))  # knop
        tops.append((x, YP, z + hp - 0.6))
    for p, q in zip(tops[:-1], tops[1:]):
        out.append(chain(p, q, sag=1.6))
    return U(out)


def lantern_bracket():
    """Iron lantern on a wall bracket at the head of the stair."""
    x, z = 4.5, ZL + 16.0
    ra = config.r_haft(0.45)
    plate = box(x - 1.0, x + 1.0, YW - 0.5, YW + 0.3, z - 5.0, z + 1.2)
    arm = rod((x, YW - 0.2, z), (x, YW - 4.6, z), ra, 12)
    strut = rod((x, YW - 0.2, z - 4.4), (x, YW - 3.6, z), ra, 12)
    curl = Manifold.sphere(ra * 1.4, 16).translate((x, YW - 4.6, z))
    yl = YW - 3.8
    hook = rod((x, yl, z), (x, yl, z - 2.0), ra, 10)
    body = cyl(x, yl, z - 5.5, 1.3, 3.0, config.seg(24))
    roof = cyl(x, yl, z - 2.5, 1.6, 0.8, config.seg(24), r2=0.6)
    base = cyl(x, yl, z - 6.0, 1.5, 0.6, config.seg(24))
    if not config.FDM:
        body = body - U([box(x - 2, x + 2, yl - 0.35, yl + 0.35, z - 5.1, z - 2.9),
                         box(x - 0.35, x + 0.35, yl - 2, yl + 2, z - 5.1, z - 2.9)])
        body = body + cyl(x, yl, z - 5.5, 0.8, 3.0, config.seg(16))
    return U([plate, arm, strut, curl, hook, body, roof, base])


def waymarker():
    """Carved standing stone at the foot of the flight: tapered shaft, pyramid cap, chevron band."""
    xc, yc = -22.4, -8.0
    shaft = Manifold.batch_hull([box(xc - 1.8, xc + 1.8, yc - 1.6, yc + 1.6, 0.0, 0.01),
                                 box(xc - 1.5, xc + 1.5, yc - 1.35, yc + 1.35, 12.0, 12.01)])
    cap = Manifold.batch_hull([box(xc - 1.5, xc + 1.5, yc - 1.35, yc + 1.35, 12.0, 12.01),
                               box(xc - 0.2, xc + 0.2, yc - 0.2, yc + 0.2, 13.6, 13.61)])
    m = shaft + cap
    yface = yc - 1.42
    if not config.FDM:
        m = m - rune_band(xc - 1.45, xc + 1.45, 7.0, 10.0, yface, pitch=1.4)
    else:
        m = m - U([box(xc - 2, xc + 2, yface - 1, yface + 0.5, z, z + 0.7) for z in (7.2, 9.6)])
    return m


# ------------------------------------------------------------------ builder
def cliff_stair(seed=182):
    """Cliff Stair and Landing (#182), 2x1. See the module docstring."""
    rng = np.random.default_rng(seed)
    m = (rock(seed) + (backing() ^ box(-EX, EX, -EY, EY, 0, 200))) - stair_cut()
    m = D(m, [niche_cut(), tool_marks(rng), tread_wear(rng), landing_flags(rng), lintel_band()])
    m = U([m, bench(), handrail(), lantern_bracket(), waymarker()])
    m = m - dowel_sockets()
    return {"stair": engrave_key(m ^ box(-EX, EX, -EY, EY, 0, 200), "mtn_cliff_stair", 2 * G, G)}


MTN_CLIFF_STAIR = {
    "mtn_cliff_stair": ("Cliff Stair and Landing", (2, 1), cliff_stair),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_cliff_stair.py",
#  "items": [
#   {"id": "village:mtn_cliff_stair", "name": "Cliff Stair and Landing", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/mtn_cliff_stair.jpg", "function": "cliff_stair",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
