"""Rustic Town Cooper's Shop (#161, set #146). A barrel-maker's shop: half-timber back and west walls on a
fieldstone plinth, the front and east (yard) sides open between a corner post, a front beam and an end tie
beam, under a removable shingle gable roof. Inside: barrels at three stages (staves raised in a raising
hoop over a cresset fire, a trussed open barrel, finished headed barrels standing and lying on chocks), a
crib-stacked pile of seasoning staves with more leaning on the wall, a hoop rack on the back wall and a
shaving horse with a stave clamped under its head. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.carpenter import _earth, _ell
from village.vkit import (T, D, U, box, cyl, gable_roof, on_face, opening_cut, opening_dress, prism, rod,
                          stone_texture, timber_texture)

BASE = 3.0          # packed-earth base slab


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _ring(x, y, z, r_out, r_in, h, seg=48):
    """Flat ring (a hoop band) lying in the XY plane from z to z + h."""
    return cyl(x, y, z, r_out, h, config.seg(seg)) - cyl(x, y, z - 1, r_in, h + 2, config.seg(seg))


def _barrel_r(z, h, r_end, r_belly):
    return r_end + (r_belly - r_end) * math.sin(math.pi * min(max(z / h, 0.0), 1.0))


def _barrel(h, r_end, r_belly, rng, head=True, n_staves=18):
    """Barrel standing on its end at the origin (z = 0 .. h): a bulged body of revolution with stave
    joints, two pairs of iron hoops (chime and bilge), and either a sunken head with its board joints and
    a bung on the belly, or (head=False) an open top showing the stave ends and the croze groove inside."""
    n = 16
    prof = [(0.0, 0.0)] + [(_barrel_r(z, h, r_end, r_belly), z) for z in np.linspace(0, h, n)] + [(0.0, h)]
    body = Manifold.revolve(CrossSection([prof]), config.seg(64))
    wall = fdm_min(1.0, 1.3)
    cuts = []
    if head:
        cuts.append(cyl(0, 0, h - 0.7, r_end - wall, 2, config.seg(48)))      # head sunk inside the chime
    else:
        inner = [(0.0, 1.2)] + [(_barrel_r(z, h, r_end, r_belly) - wall, z) for z in np.linspace(1.2, h + 0.5, n)] + [(0.0, h + 0.5)]
        cuts.append(Manifold.revolve(CrossSection([inner]), config.seg(64)))
    if not config.FDM:
        skin_in = [(0.0, -1.0)] + [(_barrel_r(z, h, r_end, r_belly) - 0.3, z) for z in np.linspace(0, h, n)] + [(0.0, h + 1.0)]
        skin = Manifold.revolve(CrossSection([prof]), config.seg(64)).scale((1.05, 1.05, 1.0)) - \
            Manifold.revolve(CrossSection([skin_in]), config.seg(64))
        grooves = []
        for k in range(n_staves):     # stave joints
            a = 360.0 * k / n_staves + rng.uniform(-3, 3)
            grooves.append(box(-0.12, 0.12, -r_belly - 1.0, 0.0, 0.4, h - 0.4).rotate((0, 0, a)))
        cuts.append(U(grooves) ^ skin)
        if head:
            for y in (-r_end * 0.35, r_end * 0.35):   # joints between the three head boards
                cuts.append(box(-r_end, r_end, y - 0.12, y + 0.12, h - 0.9, h))
    body = D(body, cuts)
    hb = fdm_min(0.7, 1.0)
    hoops = []
    for zc in (0.9, 2.6, h - 2.6 - hb, h - 0.9 - hb, ):
        r = _barrel_r(zc + hb / 2, h, r_end, r_belly)
        hoops.append(_ring(0, 0, zc, r + 0.3, r - 0.6, hb))
    for zc in (h * 0.36, h * 0.64 - hb):      # bilge hoops
        r = _barrel_r(zc + hb / 2, h, r_end, r_belly)
        hoops.append(_ring(0, 0, zc, r + 0.3, r - 0.6, hb))
    parts = [body] + hoops
    if head:   # bung plug on the belly
        parts.append(cyl(0, 0, 0, fdm_pick(0.6, 0.8), 0.6, 16).rotate((90, 0, 0)).translate((0, -r_belly + 0.2, h / 2)))
    return U(parts)


def _raised_barrel(x, y, z0, rng):
    """Staves 'raised up' in a raising hoop: the tops gathered inside two hoops, the feet splayed out in a
    skirt with gaps between them, and a cresset (iron fire basket) with flames inside to soften the wood
    before the staves are drawn in."""
    n = 16
    h = 12.0
    rt, rb = 3.9, 5.7
    st = fdm_min(0.9, 1.1)
    wt = 2 * math.pi * rt / n * 0.95
    parts = []
    for k in range(n):
        a = 360.0 * k / n + rng.uniform(-2, 2)
        top = box(rt - st / 2, rt + st / 2, -wt / 2, wt / 2, h - 0.01, h)
        bot = box(rb - st / 2, rb + st / 2, -wt / 2, wt / 2, -0.3, -0.29)
        parts.append(_hull(top, bot).rotate((0, 0, a)))
    hb = fdm_min(0.8, 1.0)
    for zt in (h - 1.4, h - 4.4):           # raising hoop and the first trussing hoop
        r = rt + (rb - rt) * (h - zt) / h
        parts.append(_ring(0, 0, zt - hb, r + st / 2 + 0.6, r + st / 2 - 0.4, hb))
    # cresset: a squat iron basket on three feet, flames licking up out of it
    cz = 1.4
    basket = _ring(0, 0, cz, 2.2, 2.2 - fdm_min(0.6, 1.0), 2.2) + cyl(0, 0, cz, 2.2, 0.6)
    feet = [rod((1.6 * math.cos(a), 1.6 * math.sin(a), cz + 0.3), (2.3 * math.cos(a), 2.3 * math.sin(a), -0.3),
                config.r_haft(0.45)) for a in (0.3, 2.4, 4.5)]
    flames = [_hull(_ell(dx, dy, cz + 1.4, 0.9, 0.9, 0.6, 16), _ell(dx * 1.2, dy * 1.2, cz + 1.4 + fh, 0.3, 0.3, 0.3, 12))
              for dx, dy, fh in ((0.0, 0.0, 4.2), (0.9, 0.5, 2.8), (-0.8, 0.7, 3.2), (0.1, -1.0, 2.5))]
    coals = [_ell(rng.uniform(-1, 1), rng.uniform(-1, 1), cz + 1.5, 0.7, 0.6, 0.5, 12) for _ in range(4)]
    parts += [basket] + feet + flames + coals
    return U(parts).translate((x, y, z0))


def _stave(L, w, t, along_x=True):
    """A single dressed stave lying flat, tapered at both ends (wider at the bilge)."""
    if along_x:
        m = _hull(box(-L / 2, -L / 2 + 0.01, -w * 0.38, w * 0.38, 0, t), box(-0.5, 0.5, -w / 2, w / 2, 0, t),
                  box(L / 2 - 0.01, L / 2, -w * 0.38, w * 0.38, 0, t))
    else:
        m = _hull(box(-w * 0.38, w * 0.38, -L / 2, -L / 2 + 0.01, 0, t), box(-w / 2, w / 2, -0.5, 0.5, 0, t),
                  box(-w * 0.38, w * 0.38, L / 2 - 0.01, L / 2, 0, t))
    return m


def _stave_crib(x0, x1, y0, y1, z0, layers, rng):
    """Seasoning stack: staves crib-stacked in alternating courses (a hollow square 'chimney') so the air
    can move through them."""
    t = fdm_min(0.9, 1.1)
    w = 1.6
    parts = []
    z = z0 - 0.05
    xc, yc = (x0 + x1) / 2, (y0 + y1) / 2
    for k in range(layers):
        if k % 2 == 0:   # course along Y
            for x in np.linspace(x0 + w / 2, x1 - w / 2, 4):
                parts.append(_stave(y1 - y0, w, t, along_x=False).translate((x + rng.uniform(-0.2, 0.2), yc + rng.uniform(-0.4, 0.4), z)))
        else:            # course along X
            for y in np.linspace(y0 + w / 2, y1 - w / 2, 4):
                parts.append(_stave(x1 - x0, w, t).translate((xc + rng.uniform(-0.4, 0.4), y + rng.uniform(-0.2, 0.2), z)))
        z += t - 0.05
    return U(parts), z


def _leaning_stave(x_wall, y, z0, ztop, lean_deg, w=1.6):
    """Stave leaning on the inner face of the west wall (wall face at x = x_wall, room at +x)."""
    t = fdm_min(0.9, 1.1)
    L = (ztop - z0) / math.cos(math.radians(lean_deg))
    s = _hull(box(0, t, -w * 0.38, w * 0.38, 0, 0.01), box(0, t, -w / 2, w / 2, L / 2 - 0.5, L / 2 + 0.5),
              box(0, t, -w * 0.38, w * 0.38, L - 0.01, L))
    s = s.rotate((0, -lean_deg, 0))           # top tips toward -x (the wall)
    dx = L * math.sin(math.radians(lean_deg))
    return s.translate((x_wall + dx - 0.2, y, z0 - 0.3))


def _hoop_rack(x0, x1, y_wall, zr, rng):
    """Peg rail on the back wall's inner face (y_wall, room at -y) with iron hoops of several sizes hung
    on its pegs."""
    rh = config.r_haft(0.45)
    rail = box(x0, x1, y_wall - 1.0, y_wall + 0.1, zr - 1.0, zr + 0.6)
    parts = [rail]
    rw = fdm_min(0.8, 1.0)
    ht = fdm_min(0.7, 1.0)
    for px, radii in zip(np.linspace(x0 + 3.0, x1 - 3.0, 3), ((6.0, 5.0), (5.4, 4.4), (4.8, 3.9))):
        parts.append(rod((px, y_wall - 0.9, zr - 0.2), (px, y_wall - 2.6, zr + 0.5), rh))
        for k, R in enumerate(radii):
            yy = y_wall - 1.0 - (k + 1) * (ht + 0.05)
            zc = zr - 0.1 - (R - rw)
            ring = (cyl(0, 0, 0, R, ht, config.seg(48)) - cyl(0, 0, -1, R - rw, ht + 2, config.seg(48))).rotate((90, 0, 0))
            parts.append(ring.translate((px + rng.uniform(-0.3, 0.3), yy + ht, zc)))
    return U(parts)


def _shaving_horse(x0, x1, yc, z0, rng):
    """Shaving horse along X: a plank seat on four splayed legs, a sloping bridge rising toward the +x
    end, and a pivoting dumb-head arm through the seat whose crosshead clamps a stave on the bridge when
    the foot bar is pushed. A drawknife lies on the seat by the cooper's place at the -x end."""
    st = fdm_min(1.4, 1.6)
    zs = z0 + 7.0
    sw = 2.6
    seat = box(x0, x1, yc - sw / 2, yc + sw / 2, zs - st, zs)
    rl = config.r_haft(0.6)
    legs = [rod((x, yc + s * 0.6, zs - st + 0.2), (x + (-1.2 if x < (x0 + x1) / 2 else 1.2), yc + s * 2.4, z0 - 0.3), rl)
            for x in (x0 + 1.5, x1 - 1.5) for s in (-1, 1)]
    # bridge: a board from the seat at xb0 rising 2.8 mm to its raised end, which sits on a block
    xb0, xb1 = x0 + 5.0, x1 - 0.6
    bt = fdm_min(1.2, 1.4)
    rise = 3.0
    ztop = lambda x: zs + bt + rise * (x - xb0) / (xb1 - xb0)
    bridge = prism([(xb0, zs - 0.05), (xb1, zs - 0.05), (xb1, ztop(xb1)), (xb0, zs + bt)], yc - 1.3, yc + 1.3,
                   A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    block = box(xb1 - 2.2, xb1, yc - 1.2, yc + 1.2, zs - 0.05, ztop(xb1) - 0.5)
    # stave clamped on the bridge
    xs0, xs1 = xb0 + 2.0, xb1 + 1.2
    t = fdm_min(0.9, 1.1)
    ang = math.degrees(math.atan2(rise, xb1 - xb0))
    stave = _stave(xs1 - xs0, 1.6, t).rotate((0, -ang, 0)).translate(((xs0 + xs1) / 2, yc, ztop((xs0 + xs1) / 2) - 0.05))
    # dumb head: arm through the bridge and seat, a crosshead bearing on the stave, foot bar below
    xa = xb0 + 0.62 * (xb1 - xb0)
    zh = ztop(xa) + t - 0.1
    aw = fdm_min(1.0, 1.2)
    arm = box(xa - aw / 2, xa + aw / 2, yc - 0.6, yc + 0.6, z0 + 1.2, zh + 1.6)
    head = box(xa - 1.0, xa + 1.0, yc - 2.4, yc + 2.4, zh, zh + 1.6)
    foot = rod((xa, yc - 3.0, z0 + 1.8), (xa, yc + 3.0, z0 + 1.8), config.r_haft(0.5))
    pin = rod((xa, yc - 1.8, zs - st / 2), (xa, yc + 1.8, zs - st / 2), config.r_haft(0.45))
    # drawknife: a curved-edge blade across the seat with a handle at each end, turned toward the cooper
    dk = fdm_min(0.6, 1.0)
    dx = x0 + 3.0
    blade = box(dx - 0.6, dx + 0.6, yc - 2.2, yc + 2.2, zs - 0.05, zs + dk)
    handles = [rod((dx, yc + s * 2.2, zs + 0.5), (dx - 2.6, yc + s * 2.6, zs + 0.5), config.r_haft(0.45)) for s in (-1, 1)]
    return U([seat, bridge, block, stave, arm, head, foot, pin, blade] + legs + handles)


def _wall(face, L, hw, zp, ops, rng):
    """Half-timber wall on a fieldstone plinth, in face-local coordinates (outer face at y = 0)."""
    lc = [opening_cut(o) for o in ops]
    tex = [stone_texture(L, 0, zp, rng, quoins=False, proud=(0.3, 0.6)), timber_texture(L, zp, hw, lc, rng)]
    wall = D(box(-L / 2, L / 2, 0, T, 0, hw), lc)
    return U([wall, D(U(tex), lc)] + [opening_dress(o, "timber") for o in ops])


def cooper(seed=161):
    """Cooper's shop, 2x2. Half-timber back and west walls on a fieldstone plinth; the front and the east
    (yard) side stand open under a front beam and an end tie beam carried on one corner post with
    45-degree knee braces. A removable 50-degree shingle gable roof with timber gables. Two pieces:
    shop and roof."""
    rng = np.random.default_rng(seed)
    w = d = 42.8
    x0, x1, y0, y1 = -w / 2, w / 2, -d / 2, d / 2
    z0 = BASE
    hw = z0 + 35.0                  # wall top / beam top; the beams' undersides clear a Medium mini by 31 mm
    zp = z0 + 6.0                   # plinth top
    bd = 3.4                        # beam depth (>= the roof's 3 mm lip)

    # ---- base slab with packed earth
    base = box(x0, x1, y0, y1, 0, z0)
    cuts, adds = _earth(x0 + T, x1 - 1.0, y0 + 1.0, y1 - T, z0, rng)
    parts = [D(base, cuts)] + adds

    # ---- walls: back (window over the barrels) and west (shuttered window)
    parts.append(on_face(_wall("back", w, hw, zp, [{"kind": "window", "u": -6.5, "z0": z0 + 15.0, "w": 8.0, "h": 9.0}], rng),
                         "back", w, d))
    parts.append(on_face(_wall("left", d, hw, zp, [{"kind": "window", "u": 5.0, "z0": z0 + 15.0, "w": 8.0, "h": 9.0}], rng),
                         "left", w, d))

    # ---- open frame: corner post, front beam, east tie beam, knee braces
    post = box(x1 - T, x1 + 0.6, y0 - 0.6, y0 + T, 0, hw)
    beam = box(x0, x1 + 0.6, y0 - 0.6, y0 + T, hw - bd, hw)
    tie = box(x1 - T, x1 + 0.6, y0 - 0.6, y1, hw - bd, hw)
    sill = box(x1 - T, x1 + 0.6, y0 - 0.6, y1, 0, z0 + 0.8) + box(x0, x1 + 0.6, y0 - 0.6, y0 + T, 0, z0 + 0.8)
    bl, bh = 7.0, 0.8
    zb = hw - bd
    braces = [_hull(box(x1 - T - bh, x1 - T, y0 - 0.3, y0 + T - 0.3, zb - bl - bh, zb - bl + bh),
                    box(x1 - T - bl - bh, x1 - T - bl + bh, y0 - 0.3, y0 + T - 0.3, zb - bh, zb)),
              _hull(box(x0 + T, x0 + T + bh, y0 - 0.3, y0 + T - 0.3, zb - bl - bh, zb - bl + bh),
                    box(x0 + T + bl - bh, x0 + T + bl + bh, y0 - 0.3, y0 + T - 0.3, zb - bh, zb)),
              _hull(box(x1 - T + 0.3, x1 + 0.3, y0 + T, y0 + T + bh, zb - bl - bh, zb - bl + bh),
                    box(x1 - T + 0.3, x1 + 0.3, y0 + T + bl - bh, y0 + T + bl + bh, zb - bh, zb)),
              _hull(box(x1 - T + 0.3, x1 + 0.3, y1 - T - bh, y1 - T, zb - bl - bh, zb - bl + bh),
                    box(x1 - T + 0.3, x1 + 0.3, y1 - T - bl - bh, y1 - T - bl + bh, zb - bh, zb))]
    frame = U([post, beam, tie, sill] + braces)
    if not config.FDM:   # adze marks along the outer faces of the beams
        frame = D(frame, [box(x0 + 1, x1 - 1, y0 - 0.7, y0 - 0.45, z, z + 0.25) for z in (hw - 2.4, hw - 1.1)] +
                  [box(x1 + 0.45, x1 + 0.7, y0 + 1, y1 - 3, z, z + 0.25) for z in (hw - 2.4, hw - 1.1)])
    parts.append(frame)

    # ---- west end: stave crib, staves leaning on the wall, a stack of loose hoops
    crib, zc_top = _stave_crib(x0 + T + 0.6, x0 + T + 11.6, 3.0, 16.0, z0, 9, rng)
    parts.append(crib)
    for k, (y, top, lean) in enumerate(((-2.5, z0 + 15.0, 14.0), (-0.4, z0 + 14.0, 16.0), (-4.6, z0 + 13.5, 18.0))):
        parts.append(_leaning_stave(x0 + T, y, z0, top, lean))
    hb = fdm_min(0.8, 1.0)
    for k, R in enumerate((4.6, 4.3, 4.6)):
        parts.append(_ring(-2.0 + 0.3 * k, 14.0 - 0.2 * k, z0 - 0.05 + k * (hb - 0.05), R, R - fdm_min(0.8, 1.0), hb))

    # ---- hoop rack on the back wall
    parts.append(_hoop_rack(-19.0, 1.0, y1 - T, z0 + 27.0, rng))

    # ---- barrels: raised staves over the cresset, a trussed open barrel, finished barrels
    parts.append(_raised_barrel(-8.5, -9.5, z0, rng))
    parts.append(_barrel(12.0, 3.9, 4.6, rng, head=False).translate((2.5, 4.0, z0 - 0.3)))
    # hoop driver and hammer resting on the trussed barrel's rim
    rh = config.r_haft(0.45)
    parts.append(box(0.2, 1.6, 6.2, 8.8, z0 + 11.5, z0 + 12.6))
    parts.append(rod((5.5, 2.0, z0 + 11.9), (5.5, 7.5, z0 + 11.9), rh) + box(4.6, 6.4, 1.0, 3.0, z0 + 11.3, z0 + 13.0))
    parts.append(_barrel(13.0, 4.0, 4.8, rng).translate((14.5, 13.0, z0 - 0.3)))
    parts.append(_barrel(11.0, 3.6, 4.2, rng).translate((6.0, 14.0, z0 - 0.3)))
    lh, lr = 13.0, 4.7
    lying = _barrel(lh, 4.0, lr, rng).rotate((90, 0, 0)).translate((14.0, -5.0 + lh, z0 + lr - 0.25))
    chocks = [prism([(14.0 + s * 3.0, z0 - 0.05), (14.0 + s * 5.4, z0 - 0.05), (14.0 + s * 3.6, z0 + 2.2)], y, y + 1.6,
                    A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
              for s in (-1, 1) for y in (-3.2, 4.6)]
    parts += [lying] + chocks

    # ---- shaving horse along the front, shavings on the floor round it
    parts.append(_shaving_horse(-1.0, 17.0, -14.5, z0, rng))
    if not config.FDM:
        for _ in range(14):
            sx, sy = rng.uniform(-2, 18), rng.uniform(-19, -9)
            parts.append(_ell(sx, sy, z0, rng.uniform(0.6, 1.1), rng.uniform(0.4, 0.7), 0.4, 12).rotate((0, 0, 0)))
    shop = U(parts)

    # ---- roof: 50-degree wooden shingles, timber gables; the east gable stands on the tie beam
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=50, kind="shingle", gable="timber")
    return {"shop": shop, "roof": roof}


cooper.open_view = (("roof",),)


COOPER = {
    "rustic_cooper": ("Cooper's Shop", (2, 2), cooper),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cooper.py",
#  "items": [
#   {"id": "village:rustic_cooper", "name": "Cooper's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_cooper.jpg", "function": "cooper",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
