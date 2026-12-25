"""Mountain Stone Town (#167): Stone Arch Bridge (`mtn_stone_bridge`, #173).

A single-arch dressed-stone bridge over a chasm, 3x1 squares, laid along X. One print:

    bridge - two craggy rock outcrops (one under each end, falling steeply into the chasm) carrying
             ashlar end abutments; a segmental arch of radial voussoirs with a proud, carved
             keystone springs from them, its soffit jointed in staggered barrel courses. Ashlar
             spandrels rise to a projecting string course carved with a chevron band; above it a
             flagstone deck runs between two parapets with weep holes at deck level, capped with
             jointed, weathered coping, and ends in four terminal piers with pyramid caps.

The deck is flat and level with the top of the outcrops' cliff edges in a chasm layout, so it butts
against rock-face or cliff-top pieces at each end. Frame: front = -Y, x along the bridge, z up.
Everything stays inside the 76.2 x 25.4 mm footprint.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Displace, Ellipsoid, field_from_ops, rot_matrix
from village.mountain import rune_band
from village.mtn_mine import _crag
from village.vkit import G, D, U, box, cyl_y, prism, stone_texture

XE = 1.5 * G - 0.7                 # masonry end faces (quoins stand 0.5 proud of them)
EY = G / 2                         # footprint half-width
WY = 11.6                          # spandrel / parapet outer faces
PY = 9.6                           # parapet inner faces: 19.2 mm clear deck between them
XS, ZS = 16.0, 10.0                # abutment inner faces and springing line
RISE = 12.5                        # intrados rise above the springing
R = (XS ** 2 + RISE ** 2) / (2 * RISE)
ZC = ZS + RISE - R                 # arch centre (below the springing: a segmental arch)
VD = 4.2                           # voussoir ring depth
ZD = 30.0                          # deck top
ZP = ZD + 11.0                     # parapet top (coping sits on it)
ZB = 3.0                           # bottom of the masonry (bedded into the rock)
PX = 5.0                           # terminal pier length along X

XZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)   # prism: profile in XZ, extruded along Y
YZ = np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0]], float)   # prism: profile in YZ, extruded along X
PHI = math.asin((ZS - ZC) / R)     # springing angle above the arch centre's horizontal


def _arch_void(r_grow=0.0, y=20.0):
    """The opening under the arch: the segmental intrados above the springing and the straight
    abutment faces below it, grown outward by r_grow (radially and sideways)."""
    up = cyl_y(0, ZC, R + r_grow, -y, y, config.seg(160)) ^ box(-60, 60, -y, y, ZS, 80)
    low = box(-XS - r_grow, XS + r_grow, -y, y, -5, ZS + 0.01)
    return up + low


def _wedge(a0, a1, r0, r1, y0, y1):
    """Arch segment between angles a0..a1 (radians, from +X) and radii r0..r1, extruded y0..y1."""
    n = max(2, int(math.degrees(a1 - a0) / 3) + 1)
    outer = [(r1 * math.cos(a), ZC + r1 * math.sin(a)) for a in np.linspace(a0, a1, n)]
    inner = [(r0 * math.cos(a), ZC + r0 * math.sin(a)) for a in np.linspace(a1, a0, n)]
    return prism(outer + inner, y0, y1, A=XZ)


# ------------------------------------------------------------------ rock outcrops
def rock(seed):
    """Two craggy outcrops, one under each end: a low ledge running into the chasm under the
    springing, a higher shoulder further out and a crag rising against the end face, with a few
    boulders at their feet. One SDF mesh, clipped to the footprint."""
    rng = np.random.default_rng(seed)
    crag = _crag(seed)
    A = 2.0
    ops = []
    for s in (-1, 1):
        ops.append(("add", Displace(Box((s * 27.0, 0, 3.0), (11.5, 11.2, 3.0), r=1.5), crag, A), 2.0))
        ops.append(("add", Displace(Box((s * 31.0, 0, 7.0), (7.5, 10.8, 7.0), r=2.5), crag, A), 2.5))
        ops.append(("add", Displace(Ellipsoid((s * 35.5, rng.uniform(-2, 2), 11.0), (5.0, 12.5, 11.0),
                                              rot_matrix(0, s * 10, 0)), crag, A), 2.5))
        # crag lumps along both faces and the chasm edge, at varied heights
        for k in range(7):
            x = s * rng.uniform(16.5, 36.0)
            sy = rng.choice((-1, 1))
            zc = rng.uniform(3.0, 4.0 + 10.0 * (abs(x) - 16.0) / 20.0)
            c = (x, sy * rng.uniform(8.5, 10.5), zc)
            ops.append(("add", Displace(Ellipsoid(c, (rng.uniform(3.0, 4.5), rng.uniform(2.5, 3.5), rng.uniform(3.0, 5.0)),
                                                  rot_matrix(rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(0, 180))),
                                        crag, A), 1.5))
        for sy in (-1, 1):   # a fallen boulder at the foot of each chasm face
            c = (s * rng.uniform(15.0, 17.5), sy * rng.uniform(6.0, 9.5), 1.8)
            ops.append(("add", Displace(Ellipsoid(c, (2.4, 2.2, 2.2), rot_matrix(0, 0, rng.uniform(-30, 30))), crag, A), 1.0))
    m = field_from_ops(ops, config.vox(0.3), pad=0.8).to_manifold()
    m = m ^ box(-1.5 * G + 0.05, 1.5 * G - 0.05, -EY + 0.05, EY - 0.05, 0.0, ZD - 3.0)
    return m - (_arch_void() ^ box(-60, 60, -30, 30, ZS - 1.0, 80))   # keep the springing clear


# ------------------------------------------------------------------ arch
def voussoirs(rng):
    """Radial voussoirs proud of both faces, an odd number so a keystone sits at the crown; the
    keystone is taller (it rises into the spandrel) and stands further out, with a carved lozenge.
    Returns (ring stones, keystone carving cutters, joint angles)."""
    span = math.pi - 2 * PHI
    n = 13
    da = span / n
    gap = 0.42 / R                                    # joint width at the intrados (radians)
    stones, cuts = [], []
    joints = [PHI + k * da for k in range(1, n)]
    for k in range(n):
        a0, a1 = PHI + k * da, PHI + (k + 1) * da
        key = k == n // 2
        r1 = R + VD + (1.6 if key else rng.uniform(-0.25, 0.25))
        p = 1.0 if key else rng.uniform(0.55, 0.75)
        for s in (-1, 1):
            y0, y1 = (-WY - p, -WY + 0.3) if s < 0 else (WY - 0.3, WY + p)
            st = _wedge(a0 + gap / 2, a1 - gap / 2, R - 0.01, r1, y0, y1)
            # bevelled face: the outermost 0.3 mm stepped in round the edges
            face = _wedge(a0 + gap / 2 + 0.25 / R, a1 - gap / 2 - 0.25 / R, R + 0.25, r1 - 0.25,
                          *((y0, y0 + 0.3) if s < 0 else (y1 - 0.3, y1)))
            body = _wedge(a0 + gap / 2, a1 - gap / 2, R - 0.01, r1, *((y0 + 0.3, y1) if s < 0 else (y0, y1 - 0.3)))
            stones.append(body + face)
            if key and not config.FDM:   # incised lozenge on the keystone face
                zc = ZC + R + (VD + 1.6) / 2
                g, dep = 0.4, 0.35
                yf = y0 if s < 0 else y1
                ya, yb = (yf - 0.5, yf + dep) if s < 0 else (yf - dep, yf + 0.5)
                sq = lambda h: box(-h, h, ya, yb, -h, h)
                cuts.append((sq(1.5) - sq(1.5 - g)).rotate((0, 45, 0)).translate((0, 0, zc)))
    return U(stones), cuts, joints


def soffit_joints(joints, rng):
    """Cutters for the soffit (the underside of the arch barrel): radial joints running through
    the barrel at each voussoir joint, and staggered circumferential joints between them so the
    barrel reads as coursed stones."""
    g, dep = fdm_pick(0.4, 0.8), fdm_pick(0.35, 0.5)
    cuts = []
    for a in joints:
        c = box(R - 1.0, R + dep, -WY + 0.6, WY - 0.6, -g / 2, g / 2).rotate((0, -math.degrees(a), 0))
        cuts.append(c.translate((0, 0, ZC)))
    edges = [PHI] + joints + [math.pi - PHI]
    for k in range(len(edges) - 1):
        a0, a1 = edges[k] + 0.02, edges[k + 1] - 0.02
        off = rng.uniform(0.0, 2.0) + (k % 2) * 2.6
        for y in np.arange(-WY + 3.0 + off, WY - 2.0, 5.2):
            cuts.append(_wedge(a0, a1, R - 1.0, R + dep, y - g / 2, y + g / 2))
    return cuts


# ------------------------------------------------------------------ deck, parapets, piers
def string_course(rng):
    """Projecting band on both faces just under the deck, 45-degree weathered underside, its face
    carved with the chevron band (resin) and jointed into blocks."""
    z0, z1 = ZD - 2.6, ZD - 0.2
    out = 0.7
    parts, cuts = [], []
    for s in (-1, 1):
        prof = [(s * (WY - 0.3), z0 - out), (s * (WY + out), z0), (s * (WY + out), z1), (s * (WY - 0.3), z1)]
        parts.append(prism(prof, -XE, XE, A=YZ))
        if not config.FDM:
            rb = rune_band(-XE + 6.5, XE - 6.5, z0 + 0.05, z1 - 0.05, 0.0, pitch=2.8)
            rb = rb.translate((0, -(WY + out), 0)) if s < 0 else rb.rotate((0, 0, 180)).translate((0, WY + out, 0))
            cuts.append(rb)
        x = -XE + rng.uniform(5.0, 8.0)
        while x < XE - 4.0 and not config.FDM:
            cuts.append(box(x - 0.2, x + 0.2, s * (WY + out) - 0.45, s * (WY + out) + 0.45, z0 - out - 1, z1 + 0.1))
            x += rng.uniform(7.0, 10.0)
    return U(parts), cuts


def deck_joints(rng):
    """Flagstone joints cut into the deck between the parapets: courses across the bridge with
    staggered splits, so the flags vary in size."""
    g, dep = fdm_pick(0.4, 0.8), fdm_pick(0.35, 0.5)
    cuts = []
    x = -XE
    while x < XE - 2.0:
        w = rng.uniform(3.8, 5.6)
        xb = min(x + w, XE)
        if x > -XE:
            cuts.append(box(x - g / 2, x + g / 2, -PY - 0.1, PY + 0.1, ZD - dep, ZD + 1))
        y = -PY + rng.uniform(3.5, 8.5)
        while y < PY - 3.0 and not config.FDM:     # FDM: whole-width flags only
            cuts.append(box(x, xb, y - g / 2, y + g / 2, ZD - dep, ZD + 1))
            y += rng.uniform(5.0, 9.0)
        x = xb
    return cuts


def coping(s):
    """Weathered coping along one parapet: overhangs both faces on 45-degree undersides, its top
    falling either way from a central arris."""
    ym = s * (PY + WY) / 2
    a, b = s * PY, s * WY
    o = 0.45 * s
    prof = [(a, ZP - 0.45), (b, ZP - 0.45), (b + o, ZP), (b + o, ZP + 1.4), (ym, ZP + 2.3), (a - o, ZP + 1.4), (a - o, ZP)]
    return prism(prof, -XE + PX, XE - PX, A=YZ)


def terminal_pier(sx, sy, rng):
    """Square terminal pier at one corner of the deck: plinth course, a shaft with a carved band
    on the face toward the deck, a projecting cap course and a low pyramid cap."""
    x0, x1 = (XE - PX, XE) if sx > 0 else (-XE, -XE + PX)
    y0, y1 = (PY - 0.8, WY + 0.3) if sy > 0 else (-WY - 0.3, -PY + 0.8)
    zt = ZP + 3.4
    shaft = box(x0, x1, y0, y1, ZD - 2.6, zt)
    o = 0.4
    capc = Manifold.batch_hull([box(x0 + 0.2, x1 - 0.2, y0 + 0.2, y1 - 0.2, zt - 0.4, zt - 0.39),
                                box(x0 - (o if sx < 0 else 0), x1 + (o if sx > 0 else 0), y0 - (o if sy < 0 else 0),
                                    y1 + (o if sy > 0 else 0), zt + 0.4, zt + 1.4)])
    pyr = Manifold.batch_hull([box(x0, x1, y0, y1, zt + 1.39, zt + 1.4),
                               box((x0 + x1) / 2 - 0.5, (x0 + x1) / 2 + 0.5, (y0 + y1) / 2 - 0.5, (y0 + y1) / 2 + 0.5,
                                   zt + 4.0, zt + 4.01)])
    plinth = Manifold.batch_hull([box(x0, x1, y0 - 0.4 * (sy > 0), y1 + 0.4 * (sy < 0), ZD, ZD + 2.0),
                                  box(x0, x1, y0, y1, ZD + 2.4, ZD + 2.41)])
    pier = U([shaft, capc, pyr, plinth])
    if not config.FDM:
        # chevron band across the shaft's deck-facing face, and a joint line splitting the shaft
        xc = (x0 + x1) / 2
        rb = rune_band(-PX / 2 + 0.1, PX / 2 - 0.1, ZD + 6.0, ZD + 9.0, 0.0, pitch=2.2)
        yf = y0 if sy > 0 else y1
        rb = rb.translate((xc, yf, 0)) if sy > 0 else rb.rotate((0, 0, 180)).translate((xc, yf, 0))
        jz = ZD + rng.uniform(4.0, 5.0)
        j2 = ZD + rng.uniform(11.5, 12.5)
        joints = [box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, z - 0.2, z + 0.2) - box(x0 + 0.35, x1 - 0.35, y0 + 0.35, y1 - 0.35, 0, 80)
                  for z in (jz, j2)]
        pier = D(pier, [rb] + joints)
    return pier


def parapet_faces(rng):
    """Ashlar on the four parapet faces (outer faces continue the spandrel stonework)."""
    L = 2 * (XE - PX)
    out = []
    for s in (-1, 1):
        for inner in (False, True):
            t = stone_texture(L, ZD, ZP - 0.45, rng, parity=int(inner), quoins=False, proud=(0.12, 0.3),
                              gap=fdm_pick(0.35, 0.7))
            if (s < 0) != inner:      # facing -Y
                y = -WY if s < 0 else PY
                out.append(t.translate((0, y, 0)))
            else:
                y = WY if s > 0 else -PY
                out.append(t.rotate((0, 0, 180)).translate((0, y, 0)))
    return out


def weep_holes():
    """Small drain openings through the foot of both parapets either side of the crown."""
    w, h = fdm_pick(1.6, 2.0), fdm_pick(1.2, 1.6)
    return [box(x - w / 2, x + w / 2, s * (PY - 0.5), s * (WY + 0.5), ZD - 0.01, ZD + h) if s > 0 else
            box(x - w / 2, x + w / 2, -WY - 0.5, -PY + 0.5, ZD - 0.01, ZD + h)
            for x in (-12.0, 12.0) for s in (-1, 1)]


# ------------------------------------------------------------------ builder
def stone_bridge(seed=173):
    """Stone Arch Bridge (#173), 3x1. See the module docstring."""
    rng = np.random.default_rng(seed)
    # ---- masonry core: abutments and spandrels in one block, the arch opening cut through it
    core = box(-XE, XE, -WY, WY, ZB, ZD)
    # ashlar on both long faces and both end faces, kept clear of the voussoir ring
    ring_clear = _arch_void(VD + 0.35) + box(-2.6, 2.6, -30, 30, ZC + R, ZC + R + VD + 2.2)
    tex = []
    for s in (-1, 1):
        t = stone_texture(2 * XE, ZB, ZD - 2.6, rng, parity=(s > 0), proud=(0.15, 0.4), gap=fdm_pick(0.35, 0.7),
                          quoins=not config.FDM)
        t = t.translate((0, -WY, 0)) if s < 0 else t.rotate((0, 0, 180)).translate((0, WY, 0))
        tex.append(D(t, [ring_clear]))
        e = stone_texture(2 * WY, ZB, ZD - 2.6, rng, parity=(s > 0), quoins=False, proud=(0.15, 0.4), gap=fdm_pick(0.35, 0.7))
        e = e.rotate((0, 0, -90)).translate((-XE, 0, 0)) if s < 0 else e.rotate((0, 0, 90)).translate((XE, 0, 0))
        tex.append(e)
    ring, key_cuts, joints = voussoirs(np.random.default_rng(seed + 1))
    masonry = D(U([core] + tex), [_arch_void()])
    masonry = U([masonry, ring])
    if not config.FDM:     # soffit joints read only on resin; on FDM they leave slivers between grooves
        masonry = D(masonry, soffit_joints(joints, np.random.default_rng(seed + 2)) + key_cuts)

    # ---- deck level: string course, parapets, coping, terminal piers
    sc, sc_cuts = string_course(np.random.default_rng(seed + 3))
    par = [box(-XE + PX - 0.1, XE - PX + 0.1, s * PY if s > 0 else -WY, WY if s > 0 else -PY, ZD - 0.5, ZP)
           for s in (-1, 1)]
    cop = [coping(s) for s in (-1, 1)]
    cop_cuts = []
    if not config.FDM:
        crng = np.random.default_rng(seed + 4)
        x = -XE + PX + crng.uniform(4.0, 6.0)
        while x < XE - PX - 3.0:
            for s in (-1, 1):
                cop_cuts.append(box(x - 0.2, x + 0.2, s * (PY + WY) / 2 - 2.0, s * (PY + WY) / 2 + 2.0, ZP + 0.6, ZP + 4))
            x += crng.uniform(6.0, 8.0)
    piers = [terminal_pier(sx, sy, np.random.default_rng(seed + 10 + 2 * (sx > 0) + (sy > 0)))
             for sx in (-1, 1) for sy in (-1, 1)]
    upper = U([sc] + par + parapet_faces(np.random.default_rng(seed + 5)) + [D(U(cop), cop_cuts)] + piers)
    bridge = U([masonry, upper])
    bridge = D(bridge, sc_cuts + deck_joints(np.random.default_rng(seed + 6)) + weep_holes())

    # ---- rock outcrops under both ends
    bridge = U([bridge, rock(seed + 7)])
    return {"bridge": bridge}


MTN_BRIDGE = {
    "mtn_stone_bridge": ("Stone Arch Bridge", (3, 1), stone_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_bridge.py",
#  "items": [
#   {"id": "village:mtn_stone_bridge", "name": "Stone Arch Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/mtn_stone_bridge.jpg", "function": "stone_bridge",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
