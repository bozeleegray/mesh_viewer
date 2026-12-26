"""Rustic Town Palisade (#166, set #146). A log palisade in three modular pieces: a gate with two log
towers carrying removable plank walkways with log parapets, a lintel between the towers, a double gate (west
leaf closed, east leaf swung open into the village) and ladders up the inner faces; a straight 2x1 wall segment
with a fire-step behind it; and a 1x1 corner segment with a taller corner post and a corner brace. All logs
are sharpened, vertical, slightly overlapping and tied with horizontal rails on the inner side. Detail pass on the
gate: strap hinges, a horned skull on the lintel, two bracket torches and a drop bar with staples. Each builder
returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min
from village.carpenter import _earth, _ell
from village.vkit import D, U, box, cyl, rod
from village.vkit_fit import make_room

BASE = 3.0          # packed-earth base slab


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _strip(x0, x1, y0, y1, rng, cuts=()):
    """Base slab with a packed-earth top."""
    base = box(x0, x1, y0, y1, 0, BASE)
    c, adds = _earth(x0 + 0.8, x1 - 0.8, y0 + 0.8, y1 - 0.8, BASE, rng)
    return [D(base, list(c) + list(cuts))] + adds


def _log(x, y, z0, h, r, rng, point=True, vary=True, tip=0.55, tl=2.4):
    """Vertical log, optionally sharpened; resin gets a bark groove."""
    if vary:
        r = r + rng.uniform(-0.15, 0.15)
        h = h + (rng.uniform(-1.2, 1.2) if point else -rng.uniform(0.0, 1.2))
    sg = config.seg(20)
    body = cyl(x, y, z0, r, h, sg)
    if not config.FDM and r >= 1.5:
        cuts = []
        for a in rng.uniform(250, 290, 1):
            g = _hull(box(r - 0.3, r - 0.29, -0.02, 0.02, z0 + 3.0, z0 + h * 0.6),         # V-section groove
                      box(r + 0.5, r + 0.51, -0.6, 0.6, z0 + 3.0, z0 + h * 0.6)).rotate((0, 0, a))
            cuts.append(g.translate((x, y, 0)))
        body = D(body, cuts)
    parts = [body]
    if point:
        parts.append(cyl(x, y, z0 + h - 0.05, r, tl * r + 0.05, sg, r2=config.r_feature(tip)))
    return U(parts)


def _wall_run(axis, a, b, c, z0, h, rng, r=1.6, point=True, rails=True, side=1):
    """Run of overlapping logs along axis ('x' or 'y') from a to b at the other coordinate c, with two rails
    on the side (+1 / -1) of the other coordinate."""
    n = int(math.ceil(abs(b - a) / (2 * r - 0.25))) + 1
    parts = []
    for t in np.linspace(a, b, n):
        x, y = (t, c) if axis == "x" else (c, t)
        parts.append(_log(x, y, z0, h, r, rng, point=point))
    if rails:
        off = side * (r + 0.5)
        for f in (0.3, 0.75):
            z = z0 + h * f
            pa, pb = ((a, c + off, z), (b, c + off, z)) if axis == "x" else ((c + off, a, z), (c + off, b, z))
            parts.append(rod(pa, pb, config.r_haft(0.9)))
    return parts


def _leaf(x0, x1):
    """Gate leaf at y = 0: a row of flattened vertical logs, two battens and a diagonal brace on +y."""
    th = fdm_min(1.4, 1.6) / 2
    z0, z1 = BASE - 0.2, BASE + 33.6
    cols = [cyl(x, 0, z0, 1.0, z1 - z0, config.seg(16)) for x in np.linspace(x0 + 1.0, x1 - 1.0, 6)]
    slab = box(x0, x1, -th, th, z0, z1)
    body = U(cols) ^ slab
    yb0, yb1 = th - 0.1, th + 0.8
    bat = [box(x0, x1, yb0, yb1, BASE + zz, BASE + zz + 2.0) for zz in (5.0, 26.0)]
    brace = _hull(box(x0, x0 + 1.6, yb0, yb1, BASE + 6.0, BASE + 7.6),
                  box(x1 - 1.6, x1, yb0, yb1, BASE + 26.4, BASE + 28.0))
    # detail pass: two iron strap hinges across the outer (-y) face, nail heads on resin
    sh = fdm_min(1.2, 1.3)
    sp = fdm_min(0.4, 0.5)
    straps = []
    for zz in (8.0, 29.0):
        zc = BASE + zz
        straps.append(box(x0 + 0.3, x1 - 0.3, -th - sp, -th + 0.05, zc - sh / 2, zc + sh / 2))
        if not config.FDM:
            straps += [Manifold.sphere(0.32, 10).translate((x, -th - sp, zc)) for x in np.linspace(x0 + 1.0, x1 - 1.0, 5)]
    return U([body] + bat + [brace] + straps)


def _skull(x, y, z):
    """Horned cattle skull hung on the front of the lintel at (x, y, z), facing -y: cranium, tapering
    muzzle, eye sockets and nasal slot (cut), and two curving horns."""
    cran = _ell(x, y - 0.6, z, 1.6, 1.1, 1.3, 20)
    muz = _hull(_ell(x, y - 0.9, z - 0.6, 1.1, 0.8, 0.8, 16), _ell(x, y - 1.2, z - 3.2, 0.7, 0.55, 0.55, 12))
    sk = U([cran, muz])
    cuts = [_ell(x + s_ * 0.7, y - 1.8, z + 0.1, 0.42, 0.5, 0.45, 12) for s_ in (-1, 1)]
    cuts.append(_ell(x, y - 1.75, z - 2.4, 0.22, 0.4, 0.5, 10))
    sk = D(sk, cuts)
    rh = config.r_haft(0.55)
    horns = []
    for s_ in (-1, 1):
        pts = [(x + s_ * 1.2, y - 0.5, z + 0.6), (x + s_ * 2.6, y - 0.7, z + 1.0), (x + s_ * 3.5, y - 0.9, z + 2.0),
               (x + s_ * 3.7, y - 1.0, z + 3.1)]
        rs = [rh + 0.25, rh + 0.15, rh + 0.05, rh]
        for (a, b), r in zip(zip(pts[:-1], pts[1:]), rs):
            horns += [rod(a, b, r), Manifold.sphere(r, 12).translate(b)]
    return U([sk] + horns)


def _torch(x, y, z):
    """Torch in an iron bracket on a wall face at y (bracket sticks out to -y): wall plate, arm, ring,
    the torch shaft tilted outward and a flame of stacked tongues."""
    rh = config.r_haft(0.45)
    parts = [box(x - 0.6, x + 0.6, y - 0.4, y + 1.8, z - 1.6, z + 1.0),
             rod((x, y - 0.2, z), (x, y - 1.6, z + 0.3), rh),
             cyl(x, y - 1.9, z - 0.1, 0.8, fdm_min(0.6, 1.0), 16) - cyl(x, y - 1.9, z - 1, 0.45, 3, 16)]
    top = (x, y - 2.5, z + 3.6)
    parts.append(rod((x, y - 1.75, z - 2.4), top, config.r_haft(0.5)))
    parts.append(_ell(top[0], top[1], top[2] + 0.3, 0.75, 0.75, 0.6, 14))                 # pitch-wrapped head
    fl = _hull(_ell(top[0], top[1], top[2] + 1.0, 0.75, 0.75, 0.7, 14),
               _ell(top[0], top[1] - 0.2, top[2] + 3.0, fdm_min(0.2, 0.5), fdm_min(0.2, 0.5), 0.3, 8))
    side = _hull(_ell(top[0] + 0.35, top[1], top[2] + 1.0, 0.45, 0.45, 0.5, 10),
                 _ell(top[0] + 0.8, top[1] - 0.1, top[2] + 2.2, fdm_min(0.2, 0.5), fdm_min(0.2, 0.5), 0.25, 8))
    return U(parts + [fl, side])


def _drop_bar():
    """Locking bar for the gate: two iron staples on the inner face of the closed west leaf and the bar
    itself leaning against that leaf beside them."""
    parts = []
    zc = BASE + 16.0
    w = fdm_min(0.8, 1.1)
    for x in (-8.2, -1.8):
        st = box(x - 1.1, x + 1.1, 0.5, 3.9, zc - 1.6, zc + 0.3) - box(x - 2, x + 2, 0.5 + w + 0.6, 3.9 - w, zc - 1.6 + w, zc + 1)
        parts.append(st)
    parts.append(_hull(box(-6.4, -4.4, 1.7, 3.7, BASE - 0.1, BASE + 0.4),
                       box(-5.9, -4.9, 1.0, 2.6, BASE + 19.0, BASE + 19.6)))
    return U(parts)


def _walk(xa, xb, rng):
    """Removable walkway deck over one tower: plank deck with post sockets and a log parapet."""
    xc = (xa + xb) / 2
    dx0, dx1, dy = xa - 3.4, xb + 3.4, 9.4
    zd0 = BASE + 36.0
    th = 2.4
    ztop = zd0 + th
    deck = box(dx0, dx1, -dy, dy, zd0, ztop)
    cuts = [cyl(px, py, zd0 - 0.1, 2.3, 1.3, config.seg(24)) for px in (xa, xb) for py in (-6.0, 6.0)]
    if not config.FDM:
        for x in np.arange(dx0 + 1.2, dx1 - 1.0, 2.4):
            cuts.append(box(x, x + 0.3, -dy - 1, dy + 1, ztop - 0.3, ztop + 0.1))
    deck = D(deck, cuts)
    parts = [deck]
    pr, ph = 1.2, 6.0
    zp = ztop - 0.2
    cr = 1.6
    corners = [(dx0 + cr, -dy + cr), (dx0 + cr, dy - cr), (dx1 - cr, -dy + cr), (dx1 - cr, dy - cr)]
    for cx, cy in corners:
        parts.append(_log(cx, cy, zp, 9.0, cr, rng, point=False, vary=False))
    def near_corner(x, y):
        return any(abs(x - cx) < 2.4 and abs(y - cy) < 2.4 for cx, cy in corners)
    pos = []
    for x in np.arange(dx0 + pr, dx1 - pr + 0.01, 2.2):
        for y in (-dy + pr, dy - pr):
            pos.append((x, y))
    for y in np.arange(-dy + pr, dy - pr + 0.01, 2.2):
        for x in (dx0 + pr, dx1 - pr):
            pos.append((x, y))
    for x, y in pos:
        if near_corner(x, y):
            continue
        if y > dy - 2 and abs(x - xc) < 3.0:      # ladder gap on the inner edge
            continue
        parts.append(_log(x, y, zp, ph, pr, rng, tip=fdm_min(0.7, 0.8), tl=1.6))
    return U(parts)


@make_room(("walk_w", "gate"), ("walk_e", "gate"))
def palisade_gate(seed=166):
    rng = np.random.default_rng(seed)
    z0 = BASE
    parts = []
    ruts = [_ell(x, 0, BASE, 1.0, 10.0, 0.4, 20) for x in (-3.5, 3.5)] if not config.FDM else []
    parts += _strip(-37.6, 37.6, -11.7, 11.7, rng, ruts)

    # palisade wall either side
    parts += _wall_run("x", -36.0, -22.0, 0.0, z0 - 0.2, 30.2, rng)
    parts += _wall_run("x", 22.0, 36.0, 0.0, z0 - 0.2, 30.2, rng)

    for s in (-1, 1):
        xa, xb = (10.0, 22.0) if s > 0 else (-22.0, -10.0)
        xc = (xa + xb) / 2
        # corner posts (stop in the deck sockets) and cladding
        for px in (xa, xb):
            for py in (-6.0, 6.0):
                parts.append(_log(px, py, z0 - 0.2, 37.2, 2.0, rng, point=False, vary=False))
        for py in (-6.0, 6.0):
            parts += _wall_run("x", xa, xb, py, z0 - 0.2, 36.2, rng, point=False, rails=False)
        xe = xb if s > 0 else xa
        parts += _wall_run("y", -6.0, 6.0, xe, z0 - 0.2, 36.2, rng, point=False, rails=False)
        # ladder on the inner face
        rr = config.r_haft(0.6)
        zt = BASE + 36.0
        yl = lambda z: 7.2 + 1.8 * (z - BASE) / 36.0
        xs = (xc - 2.2, xc + 2.2)
        for x in xs:
            parts.append(rod((x, 7.2, BASE - 0.2), (x, 9.0, zt), rr))
        for z in np.arange(BASE + 3.0, zt, 3.0):
            parts.append(rod((xs[0], yl(z), z), (xs[1], yl(z), z), config.r_haft(0.5)))

    # lintel logs between the gate-side posts
    for py in (-6.0, 6.0):
        parts.append(rod((-10.0, py, BASE + 35.4), (10.0, py, BASE + 35.4), 1.4))

    # double gate: west leaf closed, east leaf swung 80 degrees into the village
    parts.append(_leaf(-10.0, 0.0))
    east = _leaf(0.0, 10.0).translate((-10, 0, 0)).rotate((0, 0, -80)).translate((10, 0, 0))
    parts.append(east)

    # detail pass: horned skull on the front lintel, torches beside the gate, drop bar and staples
    parts += [_skull(0.0, -7.2, BASE + 34.0), _torch(-12.6, -7.7, BASE + 20.0), _torch(12.6, -7.7, BASE + 20.0),
              _drop_bar()]
    gate = U(parts)
    return {"gate": gate, "walk_w": _walk(-22.0, -10.0, rng), "walk_e": _walk(10.0, 22.0, rng)}


palisade_gate.open_view = (("walk_w", "walk_e"),)


def palisade_straight(seed=1661):
    rng = np.random.default_rng(seed)
    z0 = BASE
    parts = _strip(-25.3, 25.3, -11.7, 11.7, rng)
    parts += _wall_run("x", -23.7, 23.7, 0.0, z0 - 0.2, 30.2, rng)
    parts.append(box(-24.0, 24.0, 2.4, 6.4, z0 + 12.0, z0 + 13.4))
    for x in (-20.0, -7.0, 7.0, 20.0):
        parts.append(rod((x, 5.6, z0 - 0.2), (x, 5.6, z0 + 12.2), 0.9))
    for x in (-12.0, 12.0):
        parts.append(rod((x, 9.5, z0 - 0.2), (x, 1.8, z0 + 20.0), 0.9))
    return {"segment": U(parts)}


def palisade_corner(seed=1662):
    rng = np.random.default_rng(seed)
    z0 = BASE
    parts = _strip(-12.6, 12.6, -12.6, 12.6, rng)
    parts += _wall_run("x", -11.0, 0.0, 0.0, z0 - 0.2, 30.2, rng, side=1)
    parts += _wall_run("y", 0.0, 11.0, 0.0, z0 - 0.2, 30.2, rng, side=-1)
    parts.append(_log(0, 0, z0 - 0.2, 33.2, 2.2, rng, vary=False))
    parts.append(rod((-6.0, 6.0, z0 - 0.2), (-1.2, 1.2, z0 + 20.0), 0.9))
    return {"corner": U(parts)}


PALISADE = {
    "rustic_palisade_gate": ("Palisade Gate", (3, 1), palisade_gate),
    "rustic_palisade_straight": ("Palisade Segment (straight)", (2, 1), palisade_straight),
    "rustic_palisade_corner": ("Palisade Segment (corner)", (1, 1), palisade_corner),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/palisade.py",
#  "items": [
#   {"id": "village:rustic_palisade_corner", "name": "Palisade Segment (corner)", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/rustic_palisade_corner.jpg", "function": "palisade_corner",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_palisade_gate", "name": "Palisade Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/rustic_palisade_gate.jpg", "function": "palisade_gate",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_palisade_straight", "name": "Palisade Segment (straight)", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/rustic_palisade_straight.jpg", "function": "palisade_straight",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
