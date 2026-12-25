"""Desert Oasis Town (#272): Ruined Desert Temple (`desert_ruined_temple`, #291).

A partly buried temple ruin, 2x2 squares (50.8 x 50.8 mm), one print (solid scenery):

    ruin - wind-rippled sand plate. A sandstone platform (two front steps) carries the stumps of a
           columned hall: eight drum-jointed columns in two rows, some standing to their capitals with
           an architrave block still spanning one pair, the rest broken off at jagged, sloping
           fractures. At the back, a battered sandstone wall with a doorway under a cracked lintel,
           its broken top stepping down toward the left; either side of the door a recessed panel
           with an original carved relief (a sun disc borne on spread wings; a serpent coiled
           under a crescent) and a zig-zag frieze above. An obelisk with a pyramidion stands
           slightly askew on its plinth at the front right, carved down each face with a column of
           original signs (discs and triangles only in FDM). A toppled column lies in drums in the sand at the front left. Sand drifts
           bank against the wall and pour over the platform, burying column bases and the steps.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold, Mesh

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_trim import relief
from village.desert_kit import PH, sand_base
from village.mtn_gatehouse import face_xf
from village.vkit import D, U, box, cyl

G = 25.4
H = G                                  # plate half size
ZP = PH + 3.2                          # platform top
PX0, PX1, PY0, PY1 = -21.0, 21.0, -12.0, 21.0
WY0, WY1 = 15.0, 19.5                  # back wall
COLS_X = (-15.0, -6.0, 6.0, 15.0)
COLS_Y = (-5.0, 6.0)
CR = 2.0                               # column radius


def halfspace_cut(p, n, size=80.0):
    """Big box covering the half-space above the plane through p with normal n."""
    n = np.asarray(n, float) / np.linalg.norm(n)
    ax = math.degrees(math.atan2(math.hypot(n[0], n[1]), n[2]))
    az = math.degrees(math.atan2(n[1], n[0]))
    b = box(-size, size, -size, size, 0, 2 * size).rotate((0, ax, 0)).rotate((0, 0, az))
    return b.translate(tuple(p))


def pits_spalls(pts_pits, pts_spalls, rng, rs=1.0):
    """Weathering cutters (#610): small pits and larger spalls knocked off arrises, as spheres centred
    on the given surface points. Resin only: in FDM both leave rims below two extrusion lines."""
    out = []
    if not config.FDM:
        for p in pts_pits:
            out.append(Manifold.sphere(rng.uniform(0.3, 0.5), 8).translate(tuple(p)))
    for p in (() if config.FDM else pts_spalls):          # FDM: no spalls (their rims measured thin)
        r = rng.uniform(1.0, 1.6) * rs
        out.append(Manifold.sphere(1.0, 10).scale((r, r * rng.uniform(0.7, 1.0), r * rng.uniform(0.6, 0.9))).translate(tuple(p)))
    return out


def chips(x, y, z, rng, n=4, rmax=3.6):
    """Fallen stone chips (#610): small angular hulls scattered round a point at height z."""
    out = []
    for _ in range(n):
        a, d = rng.uniform(0, 2 * math.pi), rng.uniform(CR + 0.8, rmax + CR)
        cxy = (x + d * math.cos(a), y + d * math.sin(a))
        sz = rng.uniform(1.0, 1.4)
        ch = Manifold.sphere(1.0, 6).scale((sz, sz * rng.uniform(0.7, 0.9), sz * rng.uniform(0.55, 0.7)))   # 6-segment: faceted
        out.append(ch.rotate(tuple(rng.uniform(-20, 20, 2)) + (rng.uniform(0, 180),)).translate((cxy[0], cxy[1], z - 0.1)))
    return out


def column(x, y, z0, top, rng, broken=True):
    """Drum-jointed column from z0 to top; broken ones end in two intersecting sloping fractures,
    whole ones carry a flared capital and an abacus."""
    seg = config.seg(32)
    parts = [cyl(x, y, z0 - 0.01, CR + 0.8, 1.2, seg), cyl(x, y, z0 + 1.19, CR + 0.4, 0.6, seg, r2=CR)]
    shaft = cyl(x, y, z0 + 1.0, CR, top - z0 - 1.0, seg)
    gw = fdm_pick(0.3, 0.5)
    joints = [cyl(x, y, z, CR + 1, gw, seg) - cyl(x, y, z - 1, CR - 0.25, gw + 2, seg) for z in np.arange(z0 + 5.0, top - 1.5, 4.2)]
    shaft = D(shaft, joints)
    if broken:
        # jagged break (#610): five facets at scattered tilts and heights and one scoop bitten out of
        # the rim, so the top is a ragged peak instead of two clean planes (notches cut with boxes
        # left sub-0.6 mm spikes between the facets)
        a = rng.uniform(0, 2 * math.pi)
        cuts = []
        for k in range(5):
            ak = a + k * 2 * math.pi / 5 + rng.uniform(-0.35, 0.35)
            sl = rng.uniform(0.3, 0.7) * fdm_pick(1.0, 0.7)       # FDM: gentler facets, a blunter peak
            cuts.append(halfspace_cut((x, y, top - rng.uniform(0.1, 1.2)), (math.cos(ak) * sl, math.sin(ak) * sl, 1.0)))
        ab = a + math.pi + rng.uniform(-0.5, 0.5)
        if not config.FDM:
            cuts.append(Manifold.sphere(1.2, 16).translate((x + (CR + 0.4) * math.cos(ab), y + (CR + 0.4) * math.sin(ab), top - 0.9)))
        shaft = D(shaft, cuts)
    else:
        parts.append(cyl(x, y, top - 0.01, CR, 1.4, seg, r2=CR + 1.0))
        parts.append(box(x - CR - 1.2, x + CR + 1.2, y - CR - 1.2, y + CR + 1.2, top + 1.39, top + 2.6))
    # weathering: pits over the shaft and a couple of spalls off the base torus
    pp = [(x + CR * math.cos(t), y + CR * math.sin(t), z) for t, z in zip(rng.uniform(0, 2 * math.pi, 8), rng.uniform(z0 + 2.0, top - 2.0, 8))]
    sp = [(x + (CR + 0.8) * math.cos(t), y + (CR + 0.8) * math.sin(t), z0 + 1.2) for t in rng.uniform(0, 2 * math.pi, 2)]
    return D(U(parts + [shaft]), pits_spalls(pp, sp, rng))


def platform(rng):
    top = box(PX0, PX1, PY0, PY1, PH - 0.3, ZP)
    steps = [box(PX0 + 2.0, PX1 - 2.0, PY0 - 3.2, PY0 + 0.01, PH - 0.3, PH + 1.6)]
    gw = fdm_pick(0.35, 0.55)
    # paving joints on the platform top, with a couple of cracked slabs
    cuts = []
    for x in np.arange(PX0 + 5.2, PX1 - 2.0, 5.2):
        cuts.append(box(x - gw / 2, x + gw / 2, PY0 - 1, PY1 + 1, ZP - 0.4, ZP + 1))
    for y in np.arange(PY0 + 5.0, PY1 - 2.0, 5.0):
        cuts.append(box(PX0 - 1, PX1 + 1, y - gw / 2, y + gw / 2, ZP - 0.4, ZP + 1))
    for (x, y, a) in ((-9.0, -8.0, 30), (11.0, 2.0, -50)):
        cuts.append(box(-2.4, 2.4, -gw / 2, gw / 2, ZP - 0.4, ZP + 1).rotate((0, 0, a)).translate((x, y, 0)))
    m = D(U([top] + steps), cuts)
    # a few chips knocked out of the platform edge
    chips = [Manifold.sphere(1.6, 12).translate((x, PY0, ZP)) for x in (-16.0, 8.0)]
    chips.append(Manifold.sphere(1.8, 12).translate((PX1, -3.0, ZP)))
    return D(m, chips)


# ------------------------------------------------------------------ carved reliefs (original designs)
def sun_wings(u, zc, p):
    """Sun disc borne on two spread wings with three feather steps each."""
    disc = relief([(u + 2.0 * math.cos(t), zc + 2.0 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 20, endpoint=False)], p)
    wings = []
    for s in (-1, 1):
        for k, (dz, L) in enumerate(((0.8, 4.4), (-0.4, 3.9), (-1.6, 3.2))):
            poly = [(u + s * 1.6, zc + dz + 0.9), (u + s * L, zc + dz + 0.3 + 0.5 * (2 - k)), (u + s * L, zc + dz - 0.2),
                    (u + s * 1.6, zc + dz - 0.1)]
            if s < 0:
                poly = poly[::-1]
            wings.append(relief(poly, p * 0.8))
    return U([disc] + wings)


def serpent(u, zc, p):
    """Serpent coiled in an S under a crescent moon."""
    w = fdm_pick(0.8, 1.1)
    parts = []
    pts = [(u + 3.0 * math.sin(t * 2.2), zc - 3.2 + t * 1.4) for t in np.linspace(0, 3.6, 18)]
    for (xa, za), (xb, zb) in zip(pts[:-1], pts[1:]):
        dx, dz = xb - xa, zb - za
        L = math.hypot(dx, dz)
        nx, nz = -dz / L * w / 2, dx / L * w / 2
        parts.append(relief([(xa - nx, za - nz), (xb - nx, zb - nz), (xb + nx, zb + nz), (xa + nx, za + nz)], p))
    hx, hz = pts[-1]
    parts.append(relief([(hx + 0.9 * math.cos(t), hz + 0.7 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 12, endpoint=False)], p))
    out = [(u + 2.4 * math.cos(t), zc + 3.6 + 2.4 * math.sin(t)) for t in np.linspace(-0.3, math.pi + 0.3, 12)]
    inn = [(u + 1.6 * math.cos(t), zc + 4.2 + 1.6 * math.sin(t)) for t in np.linspace(math.pi + 0.3, -0.3, 12)]
    parts.append(relief(out + inn, p))
    return U(parts)


def reeds(u, z0, p):
    """Bundle of three reeds (#610): stems fanning up from a tied base, each ending in a leaf tuft."""
    w = fdm_pick(0.7, 1.0)
    parts = [relief([(u - 1.6, z0 + 0.4), (u + 1.6, z0 + 0.4), (u + 1.2, z0 + 1.6), (u - 1.2, z0 + 1.6)], p)]   # tie
    for k, ang in enumerate((-14, 0, 14)):
        a = math.radians(ang)
        bx, bz = u + (k - 1) * 0.9, z0 + 1.2
        tx, tz = bx + 7.0 * math.sin(a), bz + 7.0 * math.cos(a)
        nx, nz = math.cos(a) * w / 2, -math.sin(a) * w / 2
        parts.append(relief([(bx - nx, bz - nz), (tx - nx, tz - nz), (tx + nx, tz + nz), (bx + nx, bz + nz)], p))
        tuft = [(tx, tz - 0.4), (tx - 1.4 + 1.6 * math.sin(a), tz + 1.6), (tx, tz + 2.4), (tx + 1.4 + 1.6 * math.sin(a), tz + 1.6)]
        parts.append(relief(tuft, p))
    return U(parts)


def back_wall(rng):
    """Battered sandstone wall with a doorway, a cracked lintel, carved panels and a zig-zag frieze;
    its top is broken away, stepping down to the left."""
    x0, x1 = -19.0, 19.0
    zt = ZP + 24.0
    wall = Manifold.batch_hull([box(x0, x1, WY0, WY1, ZP - 0.5, ZP + 0.01), box(x0 + 0.6, x1 - 0.6, WY0 + 1.0, WY1, zt - 0.01, zt)])
    # broken top: stepped notches on the left, a sloping break on the right corner
    brk = [box(x0 - 1, -8.0, WY0 - 1, WY1 + 1, ZP + 15.0, zt + 1), box(x0 - 1, -14.0, WY0 - 1, WY1 + 1, ZP + 10.0, zt + 1),
           halfspace_cut((x1, WY0, zt - 5.0), (0.7, 0.0, 1.0))]
    door = box(-4.5, 4.5, WY0 - 1, WY1 + 1, ZP - 0.1, ZP + 17.0)
    wall = D(wall, brk + [door])
    # lintel with a diagonal crack, jamb blocks
    lt = box(-6.5, 6.5, WY0 - 0.6, WY1, ZP + 17.0, ZP + 20.0)
    lt = D(lt, [box(-0.3, 0.3, WY0 - 2, WY1 + 2, ZP + 16, ZP + 21).rotate((0, 25, 0)).translate((1.0, 0, 0))])
    jambs = [box(s * 4.5 - (1.2 if s > 0 else 0.0), s * 4.5 + (1.2 if s < 0 else 0.0), WY0 - fdm_pick(0.5, 0.9), WY1, ZP - 0.1, ZP + 17.0)
             for s in (-1, 1)]
    # recessed panels with reliefs (face-local on the front face of the wall, x along the face)
    p = fdm_pick(0.6, 0.7)                                # #610: deeper-cut in resin (was 0.5 mm) and 1.15x larger figures
    zc = ZP + 9.5
    pw = 5.2                                              # frames stay 0.6 mm inside the battered corners
    fp = fdm_pick(0.4, 0.8)
    pan = [box(u - pw, u + pw, -2.5, 0.6, zc - 7.0, zc + 7.0) for u in (-12.0, 12.0)]   # open through the battered face
    fw = fdm_pick(1.0, 1.2)
    frames = [box(u - pw - fw, u + pw + fw, -fp, 0.3, zc - 7.0 - fw, zc + 7.0 + fw) - box(u - pw, u + pw, -2, 1, zc - 7.0, zc + 7.0) for u in (-12.0, 12.0)]
    fx = lambda m: face_xf(m, "front", x0, x1, WY0, WY1)
    wall = D(wall, [fx(pn.translate((0, 0.9, 0))) for pn in pan])     # panels sunk 0.9 mm (was 0.5)
    big = lambda m, u, z: m.translate((-u, 0, -z)).scale((1.15, 1.0, 1.15)).translate((u, 0, z))
    carved = [fx(big(sun_wings(-12.0, zc + 1.0, p), -12.0, zc + 1.0).translate((0, 1.4, 0))),
              fx(big(serpent(12.0, zc, p), 12.0, zc).translate((0, 1.4, 0)))]
    # zig-zag frieze above the right panel (the left one has broken away)
    zz = []
    pf = fdm_pick(0.5, 0.7)                               # frieze keeps the original depth
    for u in np.arange(4.0, 16.0, 2.4):
        if config.FDM:                                    # solid teeth: the open chevrons are too fine
            zz.append(relief([(u, ZP + 21.0), (u + 1.2, ZP + 23.0), (u + 2.4, ZP + 21.0)], pf, back=1.5))
        else:
            zz.append(relief([(u, ZP + 21.0), (u + 1.2, ZP + 23.0), (u + 2.4, ZP + 21.0), (u + 1.6, ZP + 21.0), (u + 1.2, ZP + 21.8),
                              (u + 0.8, ZP + 21.0)], pf, back=1.5))
    # the frames, reliefs and frieze break away with the wall top
    out = [D(U([wall, lt] + jambs + [fx(f) for f in frames] + carved + [fx(U(zz).translate((0, 0.6, 0)))]), brk)]
    # #610 weathering: pits over the front face, spalls off the jambs, corners and broken top
    pp = [(rng.uniform(x0 + 1, x1 - 1), WY0 + 0.05, rng.uniform(ZP + 1.0, ZP + 14.0)) for _ in range(26)]
    pp = [q for q in pp if abs(q[0]) > 6.0 and not any(abs(q[0] - u) < pw + 1.8 for u in (-12.0, 12.0))]
    sp = [(x0 + 0.3, WY0 + 0.3, ZP + 1.2), (x1 - 0.3, WY0 + 0.3, ZP + 1.4), (-8.0, WY0 + 0.8, ZP + 15.0), (-14.0, WY0 + 0.9, ZP + 10.0)]
    out[0] = D(out[0], pits_spalls(pp, sp, rng))
    # back face (#610): a recessed panel with a carved reed-bundle relief, pits and a spalled corner
    fb = lambda m: face_xf(m, "back", x0, x1, WY0, WY1)
    bpan = box(-16.0, -8.0, -2.5, 0.6, ZP + 3.0, ZP + 13.0)          # u = -12: behind the full-height right wing
    out[0] = D(out[0], [fb(bpan.translate((0, 0.9, 0)))])
    out.append(fb(reeds(-12.0, ZP + 3.0, p).translate((0, 1.4, 0))))
    bp = [(rng.uniform(x0 + 1, x1 - 1), WY1 - 0.05, rng.uniform(ZP + 1.0, ZP + 9.0)) for _ in range(14)]
    bp = [q for q in bp if abs(q[0]) > 5.5 and not (6.5 < q[0] < 17.5)]
    out[0] = D(out[0], pits_spalls(bp, [(x1 - 0.4, WY1 - 0.3, ZP + 3.0), (x0 + 0.4, WY1 - 0.3, ZP + 7.0)], rng))
    # rubble heap behind the wall: tumbled blocks half-buried
    for (x, y, a, sz) in ((11.0, 21.9, 15, 1.0), (14.6, 21.4, -25, 0.8), (12.8, 22.6, 40, 0.7), (-10.5, 21.9, -10, 0.9)):
        out.append(box(-2.2 * sz, 2.2 * sz, -1.5 * sz, 1.5 * sz, -1.3 * sz, 1.3 * sz).rotate((rng.uniform(-20, 20), rng.uniform(-15, 15), a))
                   .translate((x, y, PH + 0.6)))
    # fallen blocks at the wall foot
    for (x, y, a) in ((-13.0, WY0 - 3.0, 20), (-6.0, WY0 - 2.4, -12)):
        out.append(box(-2.4, 2.4, -1.5, 1.5, -1.4, 1.4).rotate((rng.uniform(-15, 15), 0, a)).translate((x, y, ZP + 1.2)))
    return U(out)


# ------------------------------------------------------------------ obelisk
SIGNS = ("disc", "tri", "bar", "eye", "wave")


def sign(kind, u, zc, p):
    s = 0.9
    if kind == "disc":
        return relief([(u + s * math.cos(t), zc + s * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 12, endpoint=False)], p)
    if kind == "tri":
        return relief([(u - s, zc - s), (u + s, zc - s), (u, zc + s)], p)
    if kind == "bar":
        return relief([(u - s, zc - 0.4), (u + s, zc - 0.4), (u + s, zc + 0.4), (u - s, zc + 0.4)], p)
    if kind == "eye":
        return relief([(u - 1.1, zc), (u - 0.4, zc + 0.6), (u + 0.4, zc + 0.6), (u + 1.1, zc), (u + 0.4, zc - 0.6), (u - 0.4, zc - 0.6)], p)
    return relief([(u - 1.0, zc - 0.5), (u - 0.3, zc + 0.6), (u + 0.3, zc - 0.2), (u + 1.0, zc + 0.6), (u + 1.0, zc + 0.0),
                   (u + 0.3, zc - 0.9), (u - 0.3, zc - 0.1), (u - 1.0, zc - 1.2)], p)


def obelisk(x, y, rng):
    zb = PH - 0.3
    plinth = U([box(x - 4.4, x + 4.4, y - 4.4, y + 4.4, zb, PH + 2.0),
                Manifold.batch_hull([box(x - 4.4, x + 4.4, y - 4.4, y + 4.4, PH + 1.99, PH + 2.0),
                                     box(x - 3.6, x + 3.6, y - 3.6, y + 3.6, PH + 2.8, PH + 2.81)])])
    h = 26.0
    a0, a1 = 2.4, 1.6
    shaft = Manifold.batch_hull([box(-a0, a0, -a0, a0, 0, 0.01), box(-a1, a1, -a1, a1, h - 0.01, h)])
    pyr = Manifold.batch_hull([box(-a1, a1, -a1, a1, h - 0.01, h), box(-0.05, 0.05, -0.05, 0.05, h + 2.4, h + 2.41)])
    p = fdm_pick(0.35, 0.55)
    marks = []
    for f in range(4):
        col = []
        for k, z in enumerate(np.arange(4.0, h - 4.0, 3.1)):
            a = a0 + (a1 - a0) * z / h
            kinds = ("disc", "tri") if config.FDM else SIGNS    # the finer signs are resin-only
            col.append(sign(kinds[(k + f) % len(kinds)], 0.0, z, p).translate((0, -a, 0)))
        marks.append(U(col).rotate((0, 0, 90 * f)))
    ob = U([shaft, pyr] + marks)
    # #610 weathering: spalls off the shaft arrises and pits on its faces (local frame, before the tilt)
    sp = [(sx * (a0 - (a0 - a1) * z / h), sy * (a0 - (a0 - a1) * z / h), z)
          for sx, sy, z in ((1, 1, 3.0), (-1, 1, 11.0), (-1, -1, 18.5), (1, -1, 7.5), (1, 1, 22.0))]
    pp = []                                                   # no pits: the sign columns fill the faces
    ob = D(ob, pits_spalls(pp, sp, rng, rs=0.7)).rotate((3.5, -2.0, 0)).translate((x, y, PH + 2.6))
    return U([plinth, ob])


# ------------------------------------------------------------------ sand
def drift(cx, cy, rx, ry, h, rot=0.0):
    """Wind-drifted sand (detail pass #610; was a smooth ellipsoid dome). A heightfield dune with the
    wind along +Y (across the plate's ripple crests): a long windward slope rising to a sharp crest at
    0.6 of the length, then a steeper leeward slip face; the crest bows downwind toward the flanks;
    ripples cross the windward slope, fading toward the crest and flanks. rx: half-width across the
    wind, ry: half-length along it (before `rot`)."""
    step = 0.6 if config.QUALITY == "draft" else fdm_pick(0.3, 0.5)
    amp, lam = fdm_pick((0.14, 1.3), (0.28, 2.3))
    c, s_ = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    R = math.hypot(rx, ry) * 1.25 + 1.0
    xs = np.arange(max(-H + 0.7, cx - R), min(H - 0.7, cx + R) + 1e-6, step)
    ys = np.arange(max(-H + 0.7, cy - R), min(H - 0.7, cy + R) + 1e-6, step)
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    dx, dy = X - cx, Y - cy
    v = c * dx + s_ * dy                                     # across the wind (local x)
    u = -s_ * dx + c * dy                                    # along the wind (local y, downwind +)
    sv = np.clip((v / rx) ** 2, 0, 1)
    L = ry * np.sqrt(1 - sv) + 1e-6                          # half-length at this v
    hs = h * (1 - sv) ** 0.55
    u = u - 0.35 * ry * sv                                   # horns trail downwind
    uc = 0.2 * L                                             # crest position
    t_w = np.clip((u + L) / (uc + L), 0, 1)                  # windward 0 -> 1 at the crest
    t_l = np.clip((u - uc) / (L - uc), 0, 1)                 # leeward 0 at the crest -> 1
    z = np.where(u <= uc, hs * t_w ** 0.85, hs * (1 - t_l) ** 1.25)
    z = np.where((u < -L) | (u > L) | (sv >= 1), 0.0, z)
    rip = amp * np.sin(2 * math.pi * u / lam + 0.7 * np.sin(v / 3.0)) * np.sin(math.pi * t_w) ** 2 * (u < uc) * (1 - sv)
    z = np.maximum(z + np.where(z > 2 * amp, rip, 0.0), 0.0)
    nx, ny = z.shape
    z0, zb = PH - 0.4, PH - 0.8
    top = np.stack([X.ravel(), Y.ravel(), (z0 + z).ravel()], 1)
    bot = np.stack([X.ravel(), Y.ravel(), np.full(nx * ny, zb)], 1)
    verts = np.vstack([top, bot])
    idx = np.arange(nx * ny).reshape(nx, ny)
    a_, b_, c_, d_ = idx[:-1, :-1].ravel(), idx[1:, :-1].ravel(), idx[1:, 1:].ravel(), idx[:-1, 1:].ravel()
    off = nx * ny
    tris = [np.stack([a_, b_, c_], 1), np.stack([a_, c_, d_], 1),                     # top, CCW from above
            np.stack([a_ + off, c_ + off, b_ + off], 1), np.stack([a_ + off, d_ + off, c_ + off], 1)]
    ring = list(idx[:, 0]) + list(idx[-1, 1:]) + list(idx[::-1, -1][1:]) + list(idx[0, ::-1][1:-1])
    for p_, q_ in zip(ring, ring[1:] + ring[:1]):            # side walls round the boundary
        tris.append(np.array([[p_, q_ + off, q_], [p_, p_ + off, q_ + off]]))
    f = np.vstack(tris).astype(np.uint32)
    m = Manifold(Mesh(vert_properties=np.ascontiguousarray(verts, np.float32), tri_verts=np.ascontiguousarray(f)))
    if m.volume() < 0 or m.is_empty():
        f = f[:, ::-1].copy()
        m = Manifold(Mesh(vert_properties=np.ascontiguousarray(verts, np.float32), tri_verts=np.ascontiguousarray(f)))
    return m


def fallen_column(rng):
    out = []
    seg = config.seg(32)
    x = -19.0
    for k, L in enumerate((4.0, 4.0, 3.6)):
        d = Manifold.cylinder(L, CR, CR, seg).rotate((0, 90, 0)).rotate((0, 0, 8 * k - 6)).translate((x, -19.0 + 0.6 * k, PH + CR - 0.6))
        out.append(d)
        x += L + 0.9
    cap = box(-2.8, 2.8, -2.8, 2.8, 0, 1.4).rotate((80, 0, 15)).translate((x + 2.2, -17.5, PH + 2.0))
    return U(out + [cap])


def ruin(seed=291):
    rng = np.random.default_rng(seed)
    parts = [sand_base(H, rng), platform(rng), back_wall(rng), obelisk(17.0, -18.0, rng), fallen_column(rng)]
    tops = {(-15.0, -5.0): 9.0, (-6.0, -5.0): 18.0, (6.0, -5.0): 6.0, (15.0, -5.0): 13.0,
            (-15.0, 6.0): 12.0, (-6.0, 6.0): 22.0, (6.0, 6.0): None, (15.0, 6.0): None}
    zcap = ZP + 26.0
    for (x, y), t in tops.items():
        parts.append(column(x, y, ZP, ZP + t if t else zcap, rng, broken=t is not None))
        if t is not None:
            parts += chips(x, y, ZP, rng, n=3)
    # architrave still spanning the standing pair, with a carved band
    ar = box(4.0 - 1.0, 17.0 + 1.0, 6.0 - 2.6, 6.0 + 2.6, zcap + 2.59, zcap + 5.4)
    ar = D(ar, [box(2, 19, 6.0 - 3.0, 6.0 - 2.2, zcap + 3.6, zcap + 3.6 + fdm_pick(0.4, 0.6))])
    ar = D(ar, [halfspace_cut((3.0, 6.0, zcap + 4.0), (-0.8, 0.0, 1.0))])
    parts.append(ar)
    # sand drifts
    parts += [drift(-20.0, 16.0, 13.0, 9.0, 8.5, 20.0), drift(-14.0, 4.0, 9.0, 7.0, 6.2, -10.0),
              drift(19.0, 12.0, 8.0, 12.0, 6.0), drift(0.0, -16.0, 10.0, 4.0, 3.8), drift(-6.0, -22.0, 12.0, 4.0, 3.0),
              drift(17.0, -18.0, 7.0, 6.0, 3.6), drift(6.0, WY0 - 2.0, 9.0, 3.5, 6.0)]
    return {"ruin": U(parts)}


ruin.open_view = ()

DESERT_RUIN = {
    "desert_ruined_temple": ("Ruined Desert Temple", (2, 2), ruin),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_ruin.py",
#  "items": [
#   {"id": "village:desert_ruined_temple", "name": "Ruined Desert Temple", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_ruined_temple.jpg", "function": "ruin",
#    "tags": {
#     "environment": ["desert", "ruins", "temple"],
#     "set": ["desert"]}}
#  ]}
# ///
