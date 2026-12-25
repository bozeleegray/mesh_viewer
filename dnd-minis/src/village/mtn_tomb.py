"""Mountain Stone Town (#167): Ancestral Tomb Entrance (`mtn_tomb`, #186).

A rock-cut tomb front on a 2x2 footprint: a dressed, recessed facade in the mountain with a
carved door frame, a sunk-roundel frieze and a stepped cornice, two guardian statues in niches
either side of the door, a flagged passage with a sun-disc relief on its back wall, and a flagstone
path from the threshold to the front edge with a clay bowl and a candle stub. Two prints:

    tomb - gravel plate, rock face, facade, frame, frieze, niches, statues, passage and path
    door - the loose sealed stone door that seats in the opening (hidden in the open preview)

Frame: front = -Y, x across the facade, z up. The dressed facade stands at y = 2.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Displace, Ellipsoid, field_from_ops, rot_matrix
from village.mountain import rune_band
from village.mtn_cliff import flags, tool_marks
from village.mtn_mine import _crag, _gravel
from village.mtn_shrine import _post_carving, band_cut, statue
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_x, cyl_y

ZG = 3.0                      # ground top
YF = 2.0                      # dressed facade plane
XF = 19.0                     # half-width of the facade recess (widened for the statue niches)
Z2 = 46.0                     # top of the vertical facade
DW, DH = 14.0, 30.0           # door opening
YP = 14.0                     # back of the passage
SX = 14.8                     # statue centre |x|
NW = 3.8                      # niche half-width
ZF = ZG + DH                  # lintel seat


def ground_and_rock(seed):
    """Gravel plate and the rock face across the back half as one SDF mesh, clipped to the 2x2 footprint."""
    rng = np.random.default_rng(seed)
    crag, grav = _crag(seed), _gravel(seed + 10)
    A = 2.1
    E = G - 0.6
    top = 52.0
    ops = [("add", Displace(Box((0, 0, (ZG - 0.3) / 2), (E + 1, E + 1, (ZG - 0.3) / 2)), grav, 0.5), 0.0),
           ("add", Box((0, 0, 0.6), (E + 1, E + 1, 0.6)), 0.0),
           ("add", Displace(Box((0, 12.0, top / 2), (E - 1.0, 11.0, top / 2), r=2.0), crag, A), 1.5)]
    for k in range(5):  # skyline crags
        x = -16.0 + k * 8.0 + rng.uniform(-2.0, 2.0)
        ops.append(("add", Displace(Ellipsoid((x, rng.uniform(9.0, 13.0), top - 1.0),
                                              (rng.uniform(5.0, 6.5), rng.uniform(5.5, 7.5), rng.uniform(5.0, 8.0)),
                                              rot_matrix(rng.uniform(-12, 12), rng.uniform(-15, 15), 0)), crag, A), 2.0))
    for sx in (-1, 1):  # rock shoulders either side of the facade
        ops.append(("add", Displace(Ellipsoid((sx * 19.0, 2.0, 16.0), (6.0, 5.0, 17.0)), crag, A), 2.5))
    for c, r in (((-21.0, -3.0, 2.0), (2.8, 2.4, 3.0)), ((17.0, -5.0, 2.0), (2.4, 2.0, 2.6)), ((-9.0, -18.0, 1.8), (1.8, 1.6, 2.0))):
        ops.append(("add", Displace(Ellipsoid(c, r, rot_matrix(0, 0, rng.uniform(-30, 30))), crag, A), 1.0))
    m = field_from_ops(ops, config.vox(0.3), pad=0.8).to_manifold()
    return m ^ box(-E, E, -E, E, 0.0, 200.0)


def facade_cut():
    """Recess: flat facade plane at YF, sloping back at 45 degrees above Z2 so the crag prints."""
    return Manifold.batch_hull([box(-XF, XF, -30, YF, ZG - 0.2, Z2), box(-XF - 0.01, XF + 0.01, -30, YF - 6.0, ZG - 0.2, Z2 + 6.0)])


# ------------------------------------------------------------------ door frame, frieze, cornice
def door_frame():
    """Two carved posts, a carved lintel stone and a threshold slab."""
    parts = []
    pw = 3.6
    for s in (-1, 1):
        xa, xb = sorted((s * DW / 2, s * (DW / 2 + pw)))
        post = box(xa, xb, YF - 1.0, YF + 0.3, ZG, ZF)
        if config.FDM:
            post = D(post, _post_carving(xa, xb, ZG + 2.0, ZF - 0.5, YF - 1.0))
        else:
            post = D(post, [box(xa + 0.6, xb - 0.6, YF - 2.0, YF - 1.0 + 0.4, ZG + 0.6, ZF - 0.6)])
        parts.append(post)
    x0, x1 = -DW / 2 - 5.2, DW / 2 + 5.2
    yl = YF - 2.1
    lint = Manifold.batch_hull([box(x0, x1, YF - 1.5, YF + 0.3, ZF, ZF + 5.0),
                                box(x0 + 0.6, x1 - 0.6, yl, YF + 0.3, ZF + 0.6, ZF + 4.4)])
    if config.FDM:
        lint = D(lint, [box(x, x + 1.6, yl - 0.7, yl + 0.6, ZF + 1.4, ZF + 3.6) for x in np.arange(x0 + 1.6, x1 - 2.6, 3.0)])
    else:
        lint = D(lint, [rune_band(x0 + 1.0, x1 - 1.0, ZF + 0.6, ZF + 4.4, yl, pitch=2.8)])
    thr = box(-DW / 2 - pw, DW / 2 + pw, YF - 3.0, YF + 0.3, ZG - 0.3, ZG + 1.0)
    return U(parts + [lint, thr])


def frieze():
    """Proud carved band above the lintel with five sunk roundels, and the stepped cornice over it."""
    xa, xb = -XF + 0.5, XF - 0.5
    z0, z1 = ZF + 6.5, ZF + 12.5
    yfc = YF - 0.9
    slab = box(xa, xb, yfc, YF + 0.3, z0, z1)
    cuts = []
    xs = np.linspace(xa, xb, 7)[1:-1:1][:5] if False else [(xa + xb) / 2 + k * 7.4 for k in (-2, -1, 0, 1, 2)]
    zc = (z0 + z1) / 2
    band = band_cut(xa, xb, z0, z1, yfc, 3.6)
    if config.FDM:
        cuts.append(band)
    else:
        band = D(band, [box(x - 2.2, x + 2.2, yfc - 2, yfc + 1, z0 - 1, z1 + 1) for x in xs])
        cuts.append(band)
        for x in xs:
            cuts.append(cyl_y(x, zc, 1.6, yfc - 1.0, yfc + 0.4, 40) - cyl_y(x, zc, 1.6 - 0.45, yfc - 2.0, yfc + 1.0, 40))
    slab = D(slab, cuts)
    corn = Manifold.batch_hull([box(xa, xb, yfc, YF + 0.3, z1, z1 + 0.01),
                                box(-XF - 0.3, XF + 0.3, YF - 2.3, YF + 0.3, ZF + 13.9, ZF + 15.0)])
    return U([slab, corn])


# ------------------------------------------------------------------ statues, path, offerings
def niche_cut(x):
    return U([box(x - NW, x + NW, YF - 1.0, YF + 3.0, ZG + 1.8, ZG + 24.0), cyl_y(x, ZG + 24.0, NW, YF - 1.0, YF + 3.0, config.seg(48))])


def guardians():
    out = []
    for s in (-1, 1):
        x = s * SX
        out.append(statue(x, YF + 3.0, ZG))
        out.append(box(x - 3.8, x + 3.8, YF - 2.6, YF + 0.3, ZG - 0.3, ZG + 1.8))
    return U(out)


def sun_disc():
    """Raised roundel on the passage back wall with a rim groove and (resin) eight rays."""
    zd = ZG + 18.0
    y0, y1 = YP - 0.8, YP + 0.3
    disc = cyl_y(0, zd, 4.0, y0, y1, config.seg(64))
    cut = [cyl_y(0, zd, 3.4, y0 - 1, y0 + 0.4, config.seg(64)) - cyl_y(0, zd, 3.4 - fdm_pick(0.45, 0.6), y0 - 2, y0 + 1, config.seg(64))]
    if not config.FDM:
        for k in range(8):
            ray = box(-0.28, 0.28, y0 - 1, y0 + 0.4, 1.3, 2.9).rotate((0, 45 * k, 0))
            cut.append(ray.translate((0, 0, zd)))
    disc = D(disc, cut)
    boss = cyl_y(0, zd, 0.9, y0 - 0.3, y0 + 0.1, 24)
    return U([disc, boss])


def path_and_offerings(rng):
    E = G - 0.6
    zt = ZG + fdm_pick(0.4, 0.9)
    slab = box(-8.0, 8.0, -E, YF - 2.5, ZG - 0.4, zt)
    if not config.FDM:
        slab = D(slab, [flags(-8.0, 8.0, -E, YF - 3.0, zt, rng)])
    bowl = cyl(-3.0, -8.0, zt - 0.1, 1.6, 1.1, config.seg(32), r2=1.7)
    bowl = bowl - cyl(-3.0, -8.0, zt + 0.4, 1.6 - fdm_min(0.6, 0.8), 1.0, config.seg(32), r2=1.7 - fdm_min(0.6, 0.8))
    rc = fdm_min(0.6, 0.7)
    candle = U([cyl(3.4, -6.5, zt - 0.1, 1.1, 0.5, config.seg(24)), cyl(3.4, -6.5, zt + 0.3, rc, 1.8, config.seg(20))])
    return U([slab, bowl, candle])


# ------------------------------------------------------------------ door piece
def door():
    """Sealed stone door, one body, seated in the opening with CLEAR each side."""
    hw = DW / 2 - CLEAR
    yb, yt = YF - 0.6, YF + 1.8
    z0 = ZG + 1.1
    z1 = ZF - CLEAR
    h = z1 - z0
    ch = 0.6
    body = U([Manifold.batch_hull([box(-hw + ch, hw - ch, yb + ch, yt - ch, z0, z0 + 0.01),
                                   box(-hw, hw, yb, yt, z0 + ch, z0 + ch + 0.01)]),
              box(-hw, hw, yb, yt, z0 + ch, z1)])
    bw = 1.6
    border = box(-hw, hw, yb - 0.6, yb + 0.1, z0 + 0.6, z1) - box(-hw + bw, hw - bw, yb - 1.0, yb + 1.0, z0 + 0.6 + bw, z1 - bw)
    zr = z0 + h * 0.72
    gw = fdm_min(0.45, 0.6)
    groove = cyl_y(0, zr, 3.6, yb - 1.0, yb + 0.4, config.seg(48)) - cyl_y(0, zr, 3.6 - gw, yb - 2.0, yb + 1.0, config.seg(48))
    la = 1.7
    loz = box(-la / 2, la / 2, yb - 1.0, yb + 0.4, -la / 2, la / 2).rotate((0, 45, 0)).translate((0, 0, zr))
    body = D(body + border, [groove, loz])
    rw = fdm_min(0.6, 1.0)
    pulls = []
    for sx in (-1, 1):
        x, z = sx * 3.2, z0 + DH * 0.45
        ring = cyl_y(x, z, 1.8, yb - 0.6, yb + 0.4, config.seg(32)) - cyl_y(x, z, 1.8 - rw, yb - 2, yb + 2, config.seg(32))
        boss = cyl_y(x, z + 1.8 - rw / 2, 1.0, yb - 0.6, yb + 0.4, config.seg(20))
        pulls += [ring, boss]
    out = U([body] + pulls)
    for L in (2.0, 1.4, 1.0, 0.7):  # small piece: refine flat faces so the mesh meets the triangle floor
        if out.num_tri() >= 3000:
            break
        out = out.refine_to_length(L)
    return out


# ------------------------------------------------------------------ builder
def mtn_tomb(seed=186):
    """Ancestral Tomb Entrance (#186), 2x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    base = ground_and_rock(seed) - facade_cut()
    skip = [(-DW / 2 - 3.6, DW / 2 + 3.6, ZG, ZF + 5.0), (-XF, XF, ZF + 6.5, Z2 + 1.0)]
    skip += [(s * SX - NW, s * SX + NW, ZG, ZG + 28.0) for s in (-1, 1)]
    marks = tool_marks(-XF, XF, ZG, Z2, rng, skip=skip).translate((0, YF, 0))
    cuts = [marks, box(-DW / 2, DW / 2, -5.0, YP, ZG + 0.1, ZF)] + [niche_cut(s * SX) for s in (-1, 1)]
    base = D(base, cuts)
    floor = box(-DW / 2 - 0.3, DW / 2 + 0.3, YF - 1.0, YP + 0.5, ZG - 0.6, ZG + 0.1)
    if not config.FDM:
        floor = D(floor, [flags(-DW / 2, DW / 2, YF + 0.5, YP - 1.0, ZG + 0.1, rng, size=4.0)])
    parts = [base, floor, door_frame(), frieze(), guardians(), sun_disc(), path_and_offerings(rng)]
    return {"tomb": U(parts), "door": door()}


mtn_tomb.open_view = (("door",),)

MTN_TOMB = {
    "mtn_tomb": ("Ancestral Tomb Entrance", (2, 2), mtn_tomb),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_tomb.py",
#  "items": [
#   {"id": "village:mtn_tomb", "name": "Ancestral Tomb Entrance", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_tomb.jpg", "function": "mtn_tomb",
#    "tags": {
#     "environment": ["mountain", "tomb"],
#     "set": ["mountain"]}}
#  ]}
# ///
