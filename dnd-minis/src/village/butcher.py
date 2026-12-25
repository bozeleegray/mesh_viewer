"""Rustic Town Butcher's Shop (#153, set #146). Open-fronted shop with a fold-down shutter counter, an outside
rail of meat hooks (two hams and a dressed pig carcass) and a chopping block with a cleaver inside.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_y, floor_flags, gable_roof, on_face, prism, rod, walls


def _ell(x, y, z, rx, ry, rz, seg=40):
    return Manifold.sphere(1.0, config.seg(seg)).scale((rx, ry, rz)).translate((x, y, z))


def _shutter_counter(u0, u1, z0, depth=8.5):
    """Fold-down shutter (face-local, wall at y = 0, outside at -y): the lower shutter of the shop
    opening, hinged at the sill and lowered flat to make a counter. Plank top, ledges underneath on
    three 45-degree brackets, iron hinge straps at the wall edge, and a chain from each outer corner
    up to the wall beside the opening's head."""
    th = fdm_min(1.2, 1.4)
    board = box(u0, u1, -depth, 0.3, z0 - th, z0)
    parts = []
    if not config.FDM:  # plank joints running out from the wall, as the shutter is planked upright
        board = D(board, [box(x - 0.17, x + 0.17, -depth - 1, 0.0, z0 - 0.3, z0 + 1)
                          for x in np.arange(u0 + 2.75, u1 - 1.0, 2.75)])
    # ledges (the battens on the shutter's inner face, now underneath) and the brackets that carry them
    for x in (u0 + 1.6, (u0 + u1) / 2, u1 - 1.6):
        parts.append(box(x - 0.7, x + 0.7, -depth + 0.6, 0.3, z0 - th - 0.8, z0 - th + 0.05))
        parts.append(prism([(0.3, z0 - th - 0.75), (-depth + 1.2, z0 - th - 0.75), (0.3, z0 - th - depth + 0.4)],
                           x - 0.6, x + 0.6))
    # hinge straps on the top face, lapping onto the sill
    hs = fdm_pick(0.3, 0.5)
    for x in (u0 + 3.0, u1 - 3.0):
        parts.append(box(x - 0.7, x + 0.7, -4.0, 0.3, z0 - 0.05, z0 + hs))
        parts.append(cyl(x, -0.2, z0 - 0.4, 0.9, 0.8 + hs, 16))  # hinge knuckle at the wall edge
    # chains: a rod from each outer corner to an eye on the wall, with link bumps along it
    rc = config.r_haft(0.4)
    zt = z0 + 13.0
    for x in (u0 + 0.8, u1 - 0.8):
        a, b = np.array([x, -depth + 0.8, z0 - 0.1]), np.array([x, -0.2, zt])
        parts.append(rod(tuple(a), tuple(b), rc))
        if not config.FDM:
            for f in np.linspace(0.12, 0.88, 6):
                p = a + (b - a) * f
                parts.append(_ell(p[0], p[1], p[2], 0.55, 0.55, 0.55, 16))
        parts.append(box(x - 0.9, x + 0.9, -0.5, 0.3, zt - 1.2, zt + 1.2))  # wall plate with the eye
    return U([board] + parts)


def _ham(x, y, ztop, rng, lying=False):
    """Ham (cured hind leg): a teardrop of meat with a rind band and the shank bone knuckle at the
    narrow end. Hanging: bone up with its top at ztop; the fat end hangs below."""
    r = 2.1 * rng.uniform(0.95, 1.05)
    L = 5.2
    meat = Manifold.batch_hull([_ell(0, 0, 0, r, r * 0.85, r * 1.05), _ell(0, 0, L - 0.8, 0.85, 0.75, 0.85, 24)])
    bone = cyl(0, 0, L - 1.6, config.r_haft(0.45), 2.6, 16)
    knob = _ell(0, 0, L + 1.0, 0.75, 0.7, 0.6, 16)
    h = U([meat, bone, knob])
    if not config.FDM:  # string tie below the knuckle and a skin crease round the fat end
        h = h + cyl(0, 0, L - 0.9, 0.95, 0.45, 20)
        h = D(h, [cyl(0, 0, -0.5, r + 1, 0.3, 40) - cyl(0, 0, -1, r - 0.3, 2, 40)])
    if lying:  # on a table: rotate to lie along X, flattened face down
        h = h.rotate((0, 90, 0)) ^ box(-20, 20, -20, 20, -r * 0.8, 20)
        return h.translate((x, y, ztop + r * 0.8))
    return h.translate((x, y, ztop - L - 1.6))


def _pig(x, y, ztop):
    """Dressed pig carcass hung head-down by its hind legs from a gambrel stick (ztop = stick top):
    split belly, trotters on the hind legs, front legs folded at the shoulders, head with ears and
    snout. The back rests against the wall (the carcass is built with its back at y ~ 0)."""
    rl = config.r_haft(0.55)
    gz = ztop - 0.6
    gambrel = rod((x - 2.9, y, gz), (x + 2.9, y, gz), config.r_haft(0.5))
    zb_top = gz - 3.3                        # top of the haunches
    rz = 6.2
    zc = zb_top - rz
    body = _ell(x, y, zc, 3.0, 2.4, rz, 48)
    haunch = [_ell(x + s * 1.4, y, zb_top - 1.6, 1.7, 1.9, 2.0, 32) for s in (-1, 1)]
    legs = [rod((x + s * 1.6, y, zb_top - 1.0), (x + s * 2.5, y, gz - 0.1), rl) for s in (-1, 1)]
    trot = [_ell(x + s * 2.6, y, gz + 0.1, 0.75, 0.7, 0.85, 16) for s in (-1, 1)]
    shoulder_z = zc - rz + 2.2
    front = [rod((x + s * 2.0, y - 0.4, shoulder_z + 1.5), (x + s * 2.6, y - 1.0, shoulder_z - 2.2), rl) for s in (-1, 1)]
    ftrot = [_ell(x + s * 2.6, y - 1.0, shoulder_z - 2.4, 0.7, 0.7, 0.8, 16) for s in (-1, 1)]
    hz = zc - rz - 1.0
    head = Manifold.batch_hull([_ell(x, y - 0.2, hz + 1.2, 2.1, 1.9, 1.6, 32), _ell(x, y - 0.4, hz - 1.7, 1.1, 1.1, 1.0, 24)])
    snout = cyl(x, y - 0.4, hz - 2.9, 0.95, 0.6, 24)
    ears = [Manifold.batch_hull([_ell(x + s * 1.7, y - 0.3, hz + 1.6, 0.4, 0.6, 0.4, 12),
                                 _ell(x + s * 2.4, y - 0.9, hz + 0.1, 0.35, 0.55, 0.35, 12)]) for s in (-1, 1)]
    pig = U([gambrel, body, head, snout] + haunch + legs + trot + front + ftrot + ears)
    if not config.FDM:
        cuts = [box(x - 0.2, x + 0.2, y - 3.0, y - 1.9, zc - rz + 2.6, zc + rz - 1.0)]   # split belly
        cuts += [cyl_y(x + s * 0.35, hz - 2.9, 0.18, y - 2, y + 1, 12) for s in (-1, 1)]  # nostrils
        cuts += [cyl_y(x + s * 1.0, hz + 0.3, 0.2, y - 3, y - 1.0, 12) for s in (-1, 1)]   # eyes
        pig = D(pig, cuts)
    return pig


def _rail(u0, u1, z, y=-3.4):
    """Iron hook rail on two wall brackets (face-local), each with a 45-degree brace."""
    rr = config.r_haft(0.5)
    parts = [rod((u0, y, z), (u1, y, z), rr)]
    for x in (u0 + 0.6, u1 - 0.6):
        parts.append(box(x - 1.0, x + 1.0, -0.5, 0.3, z - 4.6, z + 1.2))       # wall plate
        parts.append(rod((x, 0.0, z), (x, y, z), rr))
        parts.append(rod((x, -0.3, z - 3.8), (x, y + 0.4, z - 0.4), rr))       # brace
    return U(parts)


def _hook(x, y, z_rail, z_end):
    """S-hook hanging from the rail down to z_end."""
    rh = config.r_haft(0.35)
    return U([rod((x, y, z_rail + 0.3), (x, y, z_end), rh), _ell(x, y, z_end, rh * 1.6, rh * 1.6, rh * 1.6, 12)])


def _block(x, y, r, z0, z1, rng):
    """Butcher's block: a log round standing on end, with bark grooves round its side, growth rings and
    a couple of chop marks on the top."""
    b = cyl(x, y, z0, r, z1 - z0, config.seg(64))
    if config.FDM:
        return b
    cuts = []
    for a in np.linspace(0, 2 * np.pi, 22, endpoint=False):
        a2 = a + rng.uniform(-0.08, 0.08)
        cuts.append(box(-0.17, 0.17, -0.5, 0.5, z0 + 0.8, z1 - 0.7).translate((r, 0, 0)).rotate((0, 0, np.degrees(a2))).translate((x, y, 0)))
    for rr in (r * 0.35, r * 0.65):
        cuts.append(cyl(x, y, z1 - 0.25, rr + 0.15, 1, 48) - cyl(x, y, z1 - 1, rr - 0.15, 3, 48))
    for k in range(3):
        ang = rng.uniform(0, 180)
        cuts.append(box(-r * 0.6, r * 0.6, -0.15, 0.15, -0.3, 0.3).rotate((0, 0, ang)).translate((x + rng.uniform(-1, 1), y + rng.uniform(-1, 1), z1)))
    return D(b, cuts)


def _cleaver(x, y, z_top, bury=1.3, tilt=18.0):
    """Cleaver stuck edge-down in a block top at z_top: broad blade with a hanging hole, riveted handle
    rising from the back corner."""
    bt = fdm_min(0.7, 1.0)
    blade = box(0, 4.6, -bt / 2, bt / 2, 0, 3.3)
    if True:
        blade = D(blade, [cyl_y(3.9, 2.6, fdm_pick(0.4, 0.6), -1, 1, 16)])
    rh = config.r_haft(0.55)
    handle = rod((4.4, 0, 2.4), (8.6, 0, 2.4), rh)
    ferrule = rod((4.4, 0, 2.4), (5.2, 0, 2.4), rh + 0.2)
    cl = U([blade, handle, ferrule]).rotate((0, -tilt, 0))
    return cl.translate((x, y, z_top - bury))


def _sausages(x, y, z_top, n, link=1.7):
    """A string of sausage links hanging straight down from z_top: overlapping ellipsoids pinched at
    each twist."""
    r = fdm_pick(0.55, 0.65)
    return U([_ell(x, y, z_top - link * (k + 0.5), r, r, link * 0.62, 16) for k in range(n)])


def _wall_rail_x(xw, y0, y1, z, rng, off=3.2):
    """Iron meat rail along the west wall (inner face at x = xw, room at +x) on two braced brackets,
    hung with a ham on an S-hook and two strings of sausages either side of the window."""
    rr = config.r_haft(0.5)
    xr = xw + off
    parts = [rod((xr, y0, z), (xr, y1, z), rr)]
    for y in (y0 + 0.6, y1 - 0.6):
        parts.append(box(xw - 0.3, xw + 0.5, y - 1.0, y + 1.0, z - 4.6, z + 1.2))           # wall plate
        parts.append(rod((xw, y, z), (xr, y, z), rr))
        parts.append(rod((xw + 0.3, y, z - 3.8), (xr - 0.4, y, z - 0.4), rr))               # brace
    rh = config.r_haft(0.35)
    hy = y0 + 2.8
    parts += [rod((xr, hy, z + 0.3), (xr, hy, z - 1.4), rh), rod((xr, hy, z - 1.4), (xr + 1.2, hy, z - 2.6), rh),
              _ham(xr + 1.2, hy, z - 2.4, rng)]
    for ys in (y1 - 2.6, y1 - 4.4):
        parts.append(rod((xr, ys, z + 0.3), (xr, ys, z - 0.9), rh))
        parts.append(_sausages(xr, ys, z - 0.6, 5 if ys == y1 - 2.6 else 4))
    return U(parts)


def _knife_board(x0, x1, yw, z):
    """Knife rack on the back wall (inner face at y = yw, room at -y): a board with a slot strip and
    four knife handles; the blades below the strip are resin only."""
    bt = fdm_pick(0.8, 1.2)
    parts = [box(x0, x1, yw - bt, yw + 0.3, z - 3.0, z + 1.0), box(x0, x1, yw - bt - 1.0, yw - bt + 0.01, z - 0.6, z + 0.4)]
    rh = config.r_haft(0.45)
    xs = np.linspace(x0 + 1.4, x1 - 1.4, 4)
    for k, x in enumerate(xs):
        yk = yw - bt - 0.5
        parts.append(rod((x, yk, z + 0.3), (x, yk, z + 2.6 + 0.4 * (k % 2)), rh))
        if not config.FDM:
            parts.append(box(x - 0.45 - 0.2 * (k % 2), x + 0.45, yk - 0.3, yk + 0.3, z - 3.0 - 0.8 * (k % 2), z - 0.5))
    return U(parts)


def _offal_bucket(x, y, r, h):
    """Stave bucket beside the block, two hoops, a rope bail; open with a shallow fill of offal."""
    wt = fdm_min(0.7, 1.1)
    b = cyl(x, y, FLOOR - 0.4, r, h + 0.4, config.seg(40), r2=r + 0.5)
    b = D(b, [cyl(x, y, FLOOR + 1.2, r - wt, h, config.seg(40), r2=r + 0.5 - wt)])
    hoops = [cyl(x, y, FLOOR + z, r + 0.5 + 0.5 * z / h, fdm_min(0.6, 0.9), config.seg(40)) for z in ((0.8, h - 1.6) if not config.FDM else ())]   # 0.5 mm proud; FDM: none
    fill = cyl(x, y, FLOOR + 1.1, r + 0.1, h - 2.4, config.seg(40))     # offal up to 1.3 mm below the rim
    fill = fill ^ cyl(x, y, FLOOR, r + 0.5 - wt * 0.5, h, config.seg(40))
    lumps = [_ell(x + dx, y + dy, FLOOR + h - 1.3, 0.9, 0.7, 0.45, 12) for dx, dy in ((-0.6, 0.3), (0.7, -0.4))]
    return U([b, fill] + hoops + lumps)


def _crate(x0, x1, y0, y1, h):
    """Plank crate with a loose lid board laid across it (plank joints resin only)."""
    c = box(x0, x1, y0, y1, FLOOR - 0.4, FLOOR + h)
    lid = box(x0 - 0.3, x1 + 0.3, (y0 + y1) / 2 - 1.6, (y0 + y1) / 2 + 1.6, FLOOR + h - 0.01, FLOOR + h + fdm_pick(0.7, 1.0))
    if config.FDM:
        return c + lid
    joints = [box(x0 - 0.1, x1 + 0.1, y0 - 0.1, y1 + 0.1, z - 0.15, z + 0.15) - box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z - 1, z + 1)
              for z in (FLOOR + h / 3, FLOOR + 2 * h / 3)]
    return D(c, joints) + lid


def butcher(seed=153):
    """Half-timber butcher's shop on a fieldstone plinth under a steep, removable shingle roof. The street
    front is a wide shop opening whose lower shutter is let down on chains as the cutting counter;
    beside it an iron rail on braced brackets carries two hams and a dressed pig carcass on hooks.
    Inside are a log chopping block with a cleaver stuck in it, a back bench with a ham and chops,
    a salt barrel, a meat rail with a ham and sausages, a knife rack, an offal bucket and a crate. The door
    is in the east end wall. Two pieces: walls and roof."""
    rng = np.random.default_rng(seed)
    w, d = 42.8, 34.0
    yc = 4.0                                   # body set back: front wall at y = -13, leaving 12 mm for the counter
    hw = 36.0
    plinth = 6.0
    sh_u, sh_w, sh_z, sh_h = -7.0, 22.0, 12.0, 14.0
    faces = {"front": [{"kind": "window", "u": sh_u, "z0": sh_z, "w": sh_w, "h": sh_h, "shutters": False}],
             "right": [{"kind": "door", "u": 5.0, "z0": FLOOR, "w": 11.0, "h": 31.0, "leaf": "left"}],
             "left": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 8.0, "h": 10.0, "shutters": True}],
             "back": [{"kind": "window", "u": 8.0, "z0": 17.0, "w": 8.0, "h": 9.0, "shutters": True}]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=plinth)
    body = body - floor_flags(w, d, FLOOR, rng, size=4.6)
    # the shop opening has no glazing bars: clear the window's mullion and transom
    body = body - on_face(box(sh_u - sh_w / 2, sh_u + sh_w / 2, -0.1, T + 0.1, sh_z, sh_z + sh_h), "front", w, d)
    front = [_shutter_counter(sh_u - sh_w / 2 - 0.2, sh_u + sh_w / 2 + 0.2, sh_z)]
    # goods on the counter: a ham lying on its side and a row of chops
    rng_g = np.random.default_rng(seed + 5)
    front.append(_ham(sh_u - 5.5, -4.6, sh_z, rng_g, lying=True))
    for k in range(3):
        cx = sh_u + 2.5 + k * 2.6
        front.append(Manifold.batch_hull([_ell(cx, -4.4, sh_z + 0.25, 1.1, 1.5, 0.45, 20),
                                          _ell(cx + 0.4, -6.0, sh_z + 0.25, 0.6, 0.6, 0.45, 12)]) ^ box(-50, 50, -50, 50, sh_z, 50))

    # hook rail right of the opening, under the front eave, with two hams and the pig
    zr = 31.0
    ru0, ru1 = 6.4, 21.0
    yr = -3.4
    front.append(_rail(ru0, ru1, zr, yr))
    pig_x = 14.0
    front.append(_hook(pig_x, yr, zr, zr - 1.4))
    front.append(rod((pig_x, yr, zr - 1.4), (pig_x, -2.0, zr - 2.0), config.r_haft(0.35)))
    front.append(_pig(pig_x, -2.0, zr - 1.4))
    for hx in (8.9, 19.1):
        front.append(_hook(hx, yr, zr, zr - 1.4))
        front.append(rod((hx, yr, zr - 1.4), (hx, -2.2, zr - 2.6), config.r_haft(0.35)))
        front.append(_ham(hx, -2.0, zr - 2.4, rng_g))
    body = body + on_face(U(front), "front", w, d)

    # ---- interior (centred coords): chopping block and cleaver behind the counter, back bench, salt barrel
    iy0 = -d / 2 + T
    bx, by, br = -7.0, iy0 + 7.5, 4.3
    bz = FLOOR + 9.5
    inside = [_block(bx, by, br, FLOOR - 0.3, bz, rng), _cleaver(bx - 2.0, by, bz)]
    tz = FLOOR + 10.0
    tt = fdm_min(1.2, 1.4)
    tx0, tx1, ty0, ty1 = -6.0, 8.0, d / 2 - T - 6.0, d / 2 - T + 0.1
    inside.append(box(tx0, tx1, ty0, ty1, tz - tt, tz))
    inside += [box(x - 0.7, x + 0.7, ty0 + 0.3, ty0 + 1.7, FLOOR - 0.3, tz - tt + 0.05) for x in (tx0 + 1.0, tx1 - 1.0)]
    inside.append(box(tx0 + 0.6, tx1 - 0.6, ty0 + 0.6, ty0 + 1.6, FLOOR + 2.5, FLOOR + 3.7))      # stretcher
    inside.append(_ham(tx0 + 4.0, ty0 + 3.0, tz, rng_g, lying=True))
    inside.append(box(tx1 - 5.0, tx1 - 1.0, ty0 + 1.0, ty0 + 4.5, tz - 0.05, tz + fdm_min(0.6, 1.0)))  # meat tray
    ix1 = -w / 2 + T
    sx, sy, sr = ix1 + 3.6, d / 2 - T - 3.6, 3.0
    barrel = cyl(sx, sy, FLOOR - 0.3, sr, 8.0, config.seg(48))
    hoops = [cyl(sx, sy, z, sr + 0.3, fdm_min(0.6, 1.0), config.seg(48)) for z in (FLOOR + 1.0, FLOOR + 6.0)]
    barrel = D(U([barrel] + hoops), [cyl(sx, sy, FLOOR + 6.9, sr - fdm_min(0.6, 1.0), 2, config.seg(48))])
    salt = cyl(sx, sy, FLOOR + 6.8, sr - 0.5, 0.6, config.seg(48))
    inside += [barrel, salt]
    # meat rail on the west wall over the window, knife rack over the bench, offal bucket by the block,
    # a crate in the east-front corner (the door swing, x > 9 and y > -0.5, stays clear)
    inside.append(_wall_rail_x(-w / 2 + T, -12.5, 6.0, FLOOR + 27.0, rng_g))
    inside.append(_knife_board(tx0 + 1.0, tx0 + 8.0, d / 2 - T, tz + 7.0))
    inside.append(_offal_bucket(bx + 7.5, by - 1.5, 1.9, 4.2))
    inside.append(_crate(w / 2 - T - 7.0, w / 2 - T - 0.6, iy0 + 0.6, iy0 + 6.0, 5.0))
    walls_piece = U([body, U(inside)]).translate((0, yc, 0))

    # ---- roof: steep wooden shingles over timber gables
    rng_r = np.random.default_rng(seed + 1)
    roof, _ = gable_roof(w, d, hw, rng_r, pitch=50, kind="shingle", gable="timber")
    return {"walls": walls_piece, "roof": roof.translate((0, yc, 0))}


butcher.open_view = (("roof",),)
butcher.open_el = 72.0


BUTCHER = {
    "rustic_butcher": ("Butcher's Shop", (2, 2), butcher),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/butcher.py",
#  "items": [
#   {"id": "village:rustic_butcher", "name": "Butcher's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_butcher.jpg", "function": "butcher",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
