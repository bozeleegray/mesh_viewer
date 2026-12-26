"""Rustic Town Brewhouse (#165, set #146). A 2x2 village brewhouse: a half-timber brewing hall on a fieldstone
plinth with a wide pair of open plank doors in the front wall, beside a fieldstone malt kiln with a pyramidal
shingle roof, a louvred cowl, a fire arch and a perforated drying floor. In the hall stand a brick furnace
carrying a copper kettle with a flue into the back wall, an open mash tun with a paddle, a cooling tray on
legs and two barrels; in the yard stand barrels, a pyramid of lying barrels on chocks and a small cask, and
an ale-stake sign (a leafy bush on a pole above a hanging tankard board) projects from the front wall. Detail
pass (#1737): grain sacks, split firewood, a wall shelf with tankards and a jug, a hop pole with hop bunches, a malt
shovel and mash rake, wort in the cooling tray, a fire in the kiln arch, and a yard bench, spent-grain tub and sack. The
hall carries a removable thatch gable roof. Builder returns {piece_name: Manifold} in assembled position and
is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.carpenter import _earth, _ell
from village.cooper import BASE, _barrel, _hull, _ring, _wall
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, gable_roof, on_face, prism, rod, stone_texture
from village.vkit_fit import make_room

A_XZY = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)


def _louvred_cowl(h_post):
    """Cowl of 5 x 5 mm at the origin (z = 0 up): four corner posts, a core, three louvre slats per side and
    a pyramidal hat. Returns (manifold, height)."""
    pw = fdm_min(1.0, 1.2)
    v = fdm_pick(2.4, 2.8)                      # vertical thickness of a slat (tilted 45 degrees)
    pitch = v + 0.9
    zt0 = 2.0 + v
    H = zt0 + 2 * pitch + 0.4
    parts = [box(-2.0, 2.0, -2.0, 2.0, -0.2, H)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(box(min(sx * 2.5, sx * (2.5 - pw)), max(sx * 2.5, sx * (2.5 - pw)),
                             min(sy * 2.5, sy * (2.5 - pw)), max(sy * 2.5, sy * (2.5 - pw)), -0.2, H))
    for k in range(4):
        for i in range(3):
            zt = zt0 + i * pitch
            # lower outer edge cut square, not a 45-degree knife edge (#1410)
            slat = prism([(-1.8, zt), (-3.6, zt - 1.8), (-3.6, zt - 1.0 - v), (-3.2, zt - 1.4 - v), (-1.8, zt - v)],
                         -2.4, 2.4, A=A_XZY)
            parts.append(slat.rotate((0, 0, 90 * k)))
    parts.append(_hull(box(-3.3, 3.3, -3.3, 3.3, H - 0.2, H + 0.6), box(-0.6, 0.6, -0.6, 0.6, H + 1.6, H + 2.0)))
    return U(parts), H + 2.0


def _kiln_roof(z_e, rng):
    """Pyramidal shingle roof of the kiln (solid), with horizontal shingle-course grooves on resin."""
    ex0, ex1, ey0, ey1 = 4.0, 21.0, 6.0, 24.0
    cx, cy = (ex0 + ex1) / 2, (ey0 + ey1) / 2
    top = 7.2
    def hullof(i):
        return _hull(box(ex0 + i, ex1 - i, ey0 + i, ey1 - i, z_e - 0.2, z_e + 0.8),
                     box(cx - 2.5 + i, cx + 2.5 - i, cy - 2.5 + i, cy + 2.5 - i, z_e + top - 0.8, z_e + top))
    roof = hullof(0)
    if False:   # shingle-course grooves proved too thin for validation
        inner = hullof(0.3)
        cuts = []
        z = z_e + 1.6
        while z < z_e + top - 1.0:
            cuts.append((roof ^ box(0, 30, 0, 30, z, z + 0.3)) - inner)
            z += 2.2
        roof = D(roof, cuts)
    return roof, z_e + top, (cx, cy)


def _sack(x, y, z, a, b, h, yaw=0.0):
    """Grain sack standing on its base at (x, y, z): a hull of a broad flattened bottom and a narrower
    shoulder, a gathered neck tied with a cord and a short flared ear of cloth above the tie."""
    body = _hull(_ell(0, 0, 0.9, a, b, 0.9, 24), _ell(0, 0, h - 1.6, a * 0.8, b * 0.8, 1.1, 24)) ^ box(-9, 9, -9, 9, 0, 20)
    neck = cyl(0, 0, h - 1.0, 0.9, 1.2, 20)
    tie = cyl(0, 0, h - 0.6, 1.15, fdm_min(0.6, 1.0), 20)
    ear = _ell(0, 0, h + 0.5, 1.2, 0.9, 0.7, 16)
    return U([body, neck, tie, ear]).rotate((0, 0, yaw)).translate((x, y, z - 0.25))


def _lying_sack(x, y, z, L, r, yaw=0.0):
    """Grain sack lying on its side along local X, its tied neck at +X."""
    body = _hull(_ell(-L / 2 + r * 0.8, 0, r * 0.75, r * 0.8, r, r * 0.75, 24),
                 _ell(L / 2 - r - 0.6, 0, r * 0.7, r * 0.8, r * 0.9, r * 0.7, 24))
    neck = cyl_x(0, r * 0.7, 0.85, L / 2 - r - 0.8, L / 2 - 0.4, 20)
    tie = cyl_x(0, r * 0.7, 1.1, L / 2 - 1.2, L / 2 - 1.2 + fdm_min(0.6, 1.0), 20)
    ear = _ell(L / 2 - 0.1, 0, r * 0.7, 0.7, 1.1, 0.9, 16)
    return U([body, neck, tie, ear]).rotate((0, 0, yaw)).translate((x, y, z - 0.2))


def _tankard(x, y, z, r=0.9, h=2.0):
    """Wooden tankard: a straight body with a raised hoop and a solid lug handle."""
    body = cyl(x, y, z - 0.05, r, h, 20, r2=r * 0.92)
    hoop = cyl(x, y, z + h * 0.25, r + 0.2, fdm_min(0.7, 1.0), 20)
    handle = box(x + r - 0.3, x + r + 1.1, y - fdm_min(0.35, 0.5), y + fdm_min(0.35, 0.5), z + 0.2, z + h - 0.1)
    if not config.FDM:   # a 0.4 mm finger hole leaves 0.65 mm bars round it
        handle = handle - box(x + r + 0.0, x + r + 0.45, y - 1, y + 1, z + 0.85, z + h - 0.75)
    return U([body, hoop, handle])


def _jug(x, y, z, r=1.3, h=3.2):
    """Earthenware jug: a bellied body of revolution, a narrow neck with a lip and a strap handle."""
    prof = [(0.0, 0.0), (r * 0.75, 0.0), (r, h * 0.3), (r * 0.9, h * 0.6), (r * 0.5, h * 0.8), (r * 0.5, h - 0.4),
            (r * 0.62, h - 0.2), (r * 0.62, h), (0.0, h)]
    body = Manifold.revolve(CrossSection([prof]), config.seg(32)).translate((x, y, z - 0.05))
    strap = box(x - 0.45, x + 0.45, y + r * 0.5, y + r + 1.0, z + h * 0.35, z + h - 0.2)
    if not config.FDM:   # finger hole with 0.8 mm of strap round it
        strap = strap - box(x - 1, x + 1, y + r * 0.9, y + r + 0.2, z + h * 0.35 + 0.8, z + h - 1.0)
    return U([body, strap])


def _hop_bunch(x, y, zt, rng):
    """Bunch of hop cones hanging from a cord: small overlapping ellipsoids gathered into a cone."""
    cones = []
    for k, (n, dz, rad) in enumerate(((4, 0.9, 1.1), (3, 2.2, 0.85), (1, 3.3, 0.0))):
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.3, 0.3) + k
            cones.append(_ell(x + rad * math.cos(a), y + rad * math.sin(a) * 0.7, zt - 1.4 - dz,
                              0.75, 0.7, 1.0, 12))
    cord = rod((x, y, zt), (x, y, zt - 1.8), config.r_haft(0.4))
    return U(cones + [cord])


def _grain_tub(x, y, z, rng, r=3.3, h=4.4):
    """Low coopered tub heaped with spent grain: a flared body, two iron hoops, stave joints open at the
    rim (resin only; a joint that stops short of the rim leaves a thin bridge) and a domed heap."""
    body = cyl(x, y, z - 0.3, r, h + 0.3, config.seg(40), r2=r + 0.3)
    if not config.FDM:
        body = D(body, [box(-0.12, 0.12, -r - 1.0, 0.0, 0.4, h + 1.0).rotate((0, 0, 360.0 * k / 16 + rng.uniform(-4, 4)))
                        .translate((x, y, z)) ^ (cyl(x, y, z, r + 1, h + 1, 40) - cyl(x, y, z - 1, r - 0.3, h + 3, 40))
                        for k in range(16)])
    hb = fdm_min(0.7, 1.0)
    hoops = [_ring(x, y, z + zc, r + 0.3 * zc / h + 0.3, r - 0.5, hb) for zc in (0.6, h - 1.7)]
    heap = _ell(x, y, z + h - 0.2, r - 0.2, r - 0.2, 1.4, 24)
    return U([body, heap] + hoops)


def _leaning_tool(x, y, z0, length, lean, blade, holes=False):
    """Long-handled brewer's tool standing on its blade and leaning toward +X onto a wall: a haft with a
    cross grip and a flat blade (width x height) in the YZ plane; holes=True pierces the blade (mash rake)."""
    bw, bh = blade
    bt = fdm_pick(0.8, 1.1)
    rh = config.r_haft(0.5)
    b = box(-bt / 2, bt / 2, -bw / 2, bw / 2, 0, bh)
    if holes and not config.FDM:
        b = D(b, [cyl_x(0.0, zz, 0.4, -1, 1, 12) for zz in (1.0, 2.5)])
    haft = rod((0, 0, bh - 0.6), (0, 0, length), rh)
    grip = rod((0, -1.3, length), (0, 1.3, length), rh)
    return U([b, haft, grip]).rotate((0, lean, 0)).translate((x, y, z0 - 0.2))


@make_room(("house", "roof"))
def brewhouse(seed=165):
    """Brewhouse, 2x2. Half-timber hall (29 x 34 mm) with wide open front doors, a fieldstone malt kiln with a
    fixed pyramidal roof and louvred cowl on its east side, and barrels and an ale-stake sign in the yard.
    Two pieces: house and removable thatch roof."""
    rng = np.random.default_rng(seed)
    z0 = BASE
    w, d = 29.0, 34.0
    cx, cy = -9.5, 6.0
    hw = z0 + 35.0
    zp = z0 + 6.0
    rh = config.r_haft

    # ---- base slab, yard earth, cobbles before the doors
    holes = [(-24.4, 4.6, -10.4, 23.6), (4.0, 20.0, 7.0, 23.0)]
    cuts, adds = _earth(-23.4, 23.4, -23.4, 23.4, z0, rng, holes)
    parts = [D(box(-24.4, 24.4, -24.4, 24.4, 0, z0), cuts)]   # pebble adds dropped: they read as thin features
    if False:   # cobble patch dropped: flattened stones read as thin features
        for _ in range(25):
            parts.append(_ell(rng.uniform(-14, 2), rng.uniform(-23, -12), z0 - 0.1, rng.uniform(1.0, 1.4),
                              rng.uniform(0.9, 1.2), 0.35, 12))

    # ---- hall walls
    door = {"kind": "door", "u": 2.0, "z0": z0, "w": 14.0, "h": 29.5, "leaf": "both"}
    kdoor = {"kind": "door", "u": 14.0 - cy, "z0": z0, "w": 8.0, "h": 24.0}
    walls = [("front", w, [door]),
             ("back", w, [{"kind": "window", "u": -4.0, "z0": z0 + 16.0, "w": 8.0, "h": 9.0}]),
             ("left", d, [{"kind": "window", "u": -6.0, "z0": z0 + 16.0, "w": 8.0, "h": 9.0}]),
             ("right", d, [kdoor])]
    for face, L, ops in walls:
        parts.append(on_face(_wall(face, L, hw, zp, ops, rng), face, w, d).translate((cx, cy, 0)))

    # ---- malt kiln
    kx0, kx1, ky0, ky1 = 4.0, 20.0, 7.0, 23.0
    kz = z0 + 30.0
    kcx, kcy = (kx0 + kx1) / 2, (ky0 + ky1) / 2
    kiln = box(kx0, kx1, ky0, ky1, 0, kz)
    arch_cut = U([box(kcx - 3, kcx + 3, ky0 - 1, ky0 + 2.8, z0, z0 + 5.0),
                  cyl_y(kcx, z0 + 5.0, 3.0, ky0 - 1, ky0 + 2.8)])
    kiln = D(kiln, [box(6.4, 17.6, 9.4, 20.6, z0 + 1.0, kz + 0.1), arch_cut,
                    box(kx0 - 0.1, 6.6, 14.0 - 4.0, 14.0 + 4.0, z0, z0 + 24.0)])
    ktex = []
    for face, rot in (("front", None), ("right", None), ("back", None)):
        tx = stone_texture(16.0, 0, kz, rng, quoins=False)
        ktex.append(on_face(tx, face, 16.0, 16.0).translate((kcx, kcy, 0)))
    ktex = D(U(ktex), [arch_cut, box(kx0 - 0.1, 6.6, 10.0, 18.0, z0, z0 + 24.0)])
    ring = cyl_y(kcx, z0 + 5.0, 4.6, ky0 - 0.6, ky0 + 0.4) - cyl_y(kcx, z0 + 5.0, 3.0, ky0 - 2, ky0 + 2) \
        - box(kcx - 6, kcx + 6, ky0 - 2, ky0 + 2, z0 - 1, z0 + 5.0)
    jambs = [box(kcx + s * 3.0 if s > 0 else kcx - 4.6, kcx + 4.6 if s > 0 else kcx - 3.0, ky0 - 0.6, ky0 + 0.4, z0, z0 + 5.2)
             for s in (-1, 1)]
    parts += [kiln, ktex, ring] + jambs
    # drying floor
    deck = box(6.2, 17.8, 9.2, 20.8, z0 + 15.0, z0 + 16.4)
    if not config.FDM:
        deck = D(deck, [cyl(x, y, z0 + 14.0, 0.5, 3.0, 12) for x in np.arange(8.0, 16.1, 2.5) for y in np.arange(11.0, 19.1, 2.5)])
    parts.append(deck)
    roof_k, ztop, (rcx, rcy) = _kiln_roof(kz, rng)
    parts.append(roof_k)
    cowl, _ = _louvred_cowl(6.0)
    parts.append(cowl.translate((rcx, rcy, ztop - 0.2)))

    # ---- hall interior: furnace and copper
    fz = z0 + 8.0
    furnace = box(-20.0, -10.0, 10.0, 20.0, z0 - 0.1, fz)
    furnace = D(furnace, [cyl_y(-15.0, z0 + 2.2, 2.2, 9.0, 12.0), box(-17.2, -12.8, 9.0, 12.0, z0, z0 + 2.2)])
    coals = [_ell(-15.0 + dx, 11.0 + dy, z0 + 0.3, 0.9, 0.8, 0.5, 12) for dx, dy in ((-1.2, 0.0), (0.2, 0.3), (1.3, -0.1), (0.0, 0.9))]
    kprof = [(0.0, 0.0), (4.6, 0.0), (4.85, 2.0), (5.0, 3.5), (4.85, 5.5), (4.6, 7.0), (0.0, 7.0)]
    kettle = Manifold.revolve(CrossSection([kprof]), config.seg(48)).translate((-15.0, 15.0, fz - 0.1))
    zk = fz - 0.1
    hb = fdm_min(0.8, 1.0)
    bands = []
    for zb in (0.6, 2.2, 4.0, 5.8):
        r = np.interp(zb + 0.4, [p[1] for p in kprof], [p[0] for p in kprof])
        bands.append(_ring(-15.0, 15.0, zk + zb, r + 0.3, r - 0.5, hb))
    lid = _ell(-15.0, 15.0, zk + 6.9, 4.6, 4.6, 2.2)
    flue = rod((-15.0, 15.0, zk + 8.0), (-15.0, 21.0, z0 + 28.0), 1.0) + box(-16.0, -14.0, 20.5, 22.5, z0 + 27.0, z0 + 29.0)
    parts += [furnace] + coals + [kettle, lid, flue] + bands
    # mash tun and paddle
    tun = _barrel(10.0, 5.6, 6.0, rng, head=False).translate((-3.5, 5.5, z0 - 0.3))
    paddle = rod((-6.0, 4.5, z0 + 1.5), (-10.5, 4.5, z0 + 17.0), rh(0.6)) + box(-7.0, -5.0, 4.1, 4.9, z0 + 1.0, z0 + 5.0)
    parts += [tun, paddle]
    # cooling tray on legs
    tcx, tcy, tw, td = -9.5, -4.2, 11.0, 7.0
    wl = fdm_min(1.2, 1.4)
    tray = box(tcx - tw / 2, tcx + tw / 2, tcy - td / 2, tcy + td / 2, z0 + 9.0, z0 + 11.0)
    tray = D(tray, [box(tcx - tw / 2 + wl, tcx + tw / 2 - wl, tcy - td / 2 + wl, tcy + td / 2 - wl, z0 + 10.0, z0 + 11.5)])
    legs = [rod((tcx + sx * (tw / 2 - 1.1), tcy + sy * (td / 2 - 1.1), z0 - 0.3),
                (tcx + sx * (tw / 2 - 1.1), tcy + sy * (td / 2 - 1.1), z0 + 9.3), rh(0.9)) for sx in (-1, 1) for sy in (-1, 1)]
    parts += [tray] + legs
    parts.append(_barrel(11.0, 3.6, 4.2, rng).translate((-20.0, -5.5, z0 - 0.3)))

    # ---- yard barrels
    lh, lr = 11.0, 4.2
    zl = z0 + lr - 0.25
    for xb in (10.0, 18.0):
        parts.append(_barrel(lh, 3.6, lr, rng).rotate((90, 0, 0)).translate((xb, 3.0, zl)))
    parts.append(_barrel(lh, 3.6, lr, rng).rotate((90, 0, 0)).translate((14.0, 3.0, zl + math.sqrt(8.2 ** 2 - 4.0 ** 2) - 0.0)))
    for xb in (10.0, 18.0):
        for s in (-1, 1):
            for y in (-5.5, 0.5):
                parts.append(prism([(xb + s * 3.0, z0 - 0.05), (xb + s * 5.4, z0 - 0.05), (xb + s * 3.6, z0 + 2.2)], y, y + 1.6, A=A_XZY))
    parts.append(_barrel(11.0, 3.6, 4.2, rng).translate((10.0, -16.0, z0 - 0.3)))
    parts.append(_barrel(11.0, 3.6, 4.2, rng).translate((19.0, -15.0, z0 - 0.3)))

    # ---- ale-stake sign
    px, zpole = 3.5, z0 + 32.4
    pole = rod((px, -10.0, zpole), (px, -21.0, zpole), 0.9)
    brace = rod((px, -10.0, z0 + 30.7), (px, -14.5, zpole), 0.8)
    bush = U([_ell(px + dx, -21.0 + dy, zpole + dz, rr, rr, rr, 16) for dx, dy, dz, rr in
              ((0, 0, 0, 1.5), (1.0, 0.0, 0.6, 1.2), (-1.0, -0.3, 0.6, 1.2), (0.0, -1.0, 0.4, 1.3),
               (0.0, 0.8, -0.8, 1.1), (0.5, -0.6, -1.0, 1.1), (-0.5, 0.2, 1.3, 1.1))])
    bz0, bz1 = z0 + 26.0, z0 + 30.8
    board = box(px - 0.6, px + 0.6, -18.6, -14.4, bz0, bz1)
    chains = [rod((px, y, bz1 - 0.2), (px, y, zpole), rh(0.5)) for y in (-15.2, -17.8)]
    pr = fdm_pick(0.5, 1.0)
    emb = []
    for s in (-1, 1):
        xa, xb_ = (px + 0.5, px + 0.5 + pr) if s > 0 else (px - 0.5 - pr, px - 0.5)
        zc = (bz0 + bz1) / 2
        emb.append(box(xa - 0.1 * (s < 0), xb_ + 0.1 * (s > 0), -17.7, -15.5, zc - 1.5, zc + 1.5))
        handle = Manifold.cylinder(pr, 1.1, 1.1, 24).rotate((0, 90, 0)).translate((xa, -15.1, zc))
        if not config.FDM:
            handle = handle - Manifold.cylinder(pr + 1, 0.4, 0.4, 24).rotate((0, 90, 0)).translate((xa - 0.5, -15.1, zc))
        emb.append(handle)
    parts += [pole, brace, bush, board] + chains + emb

    # ---- detail pass (#1737): stores, tools and drink in the hall, fire in the kiln, a drinking bench in the yard
    drng = np.random.default_rng(seed + 7)          # separate stream: the walls' textures keep their sequence
    # grain sacks in the back-right corner, clear of the kiln doorway
    parts += [_sack(-7.0, 18.2, z0, 2.2, 1.8, 5.6, 8.0), _sack(-2.8, 18.4, z0, 2.0, 1.7, 5.0, -12.0),
              _lying_sack(-4.9, 18.3, z0 + 4.4, 6.2, 1.7, 4.0)]
    # split-log firewood between the corner barrel and the furnace (logs along Y)
    for xc, zc, ya, yb_ in ((-20.3, 1.0, 0.5, 8.6), (-18.3, 1.0, 0.5, 8.6), (-16.3, 1.0, 0.5, 8.6),
                            (-19.3, 2.7, 0.9, 8.2), (-17.3, 2.7, 0.9, 8.2), (-18.3, 4.4, 1.3, 7.8)):     # logs overlap: tangent logs leave slivers
        # split logs: plain faceted billets (bark grooves leave slivers where the logs overlap)
        parts.append(Manifold.cylinder(yb_ - ya, 1.15, 1.15, 7).rotate((0, 0, drng.uniform(0, 51)))
                     .rotate((-90, 0, 0)).translate((xc, ya, z0 + zc)))
    # wall shelf on the left wall with two tankards and a jug, on two brackets
    xw = cx - w / 2 + 2.4                            # inner face of the left wall
    st = fdm_min(0.9, 1.2)
    zs = z0 + 13.0
    parts.append(box(xw - 0.1, xw + 2.6, -1.0, 7.0, zs - st, zs))
    parts += [prism([(xw - 0.05, zs - st + 0.05), (xw + 2.2, zs - st + 0.05), (xw - 0.05, zs - 3.0)], yb, yb + fdm_min(0.8, 1.0), A=A_XZY)
              for yb in (-0.3, 5.6)]
    parts += [_tankard(xw + 1.2, 0.4, zs), _tankard(xw + 1.2, 2.6, zs), _jug(xw + 1.3, 5.0, zs, 1.1, 3.0)]
    # hop pole on two pegs along the back wall, with hop bunches hung up to dry
    yw = cy + d / 2 - 2.4                            # inner face of the back wall
    zh = z0 + 31.0
    parts += [box(x - 0.5, x + 0.5, yw - 2.0, yw + 0.1, zh - 0.6, zh) for x in (-12.0, 1.2)]
    parts.append(rod((-12.8, yw - 1.2, zh + 0.55), (2.0, yw - 1.2, zh + 0.55), 0.6))
    parts += [_hop_bunch(x, yw - 1.2, zh + 0.2, drng) for x in (-10.4, -6.9, -3.4, 0.0)]
    # malt shovel and mash rake leaning on the right wall beside the doors
    parts += [_leaning_tool(0.36, -6.4, z0, 20.0, 5.0, (3.0, 4.0)),
              _leaning_tool(0.53, -2.6, z0, 18.0, 5.0, (2.6, 3.6), holes=True)]
    # wort standing in the cooling tray
    parts.append(box(tcx - tw / 2 + wl - 0.05, tcx + tw / 2 - wl + 0.05, tcy - td / 2 + wl - 0.05, tcy + td / 2 - wl + 0.05,
                     z0 + 9.95, z0 + 10.45))
    # fire laid in the kiln's fire arch: two logs, one across them, and embers
    parts += [cyl_x(y, z0 + 0.75, 0.8, 10.0, 14.0, 20) for y in (7.6, 8.9)]
    parts.append(cyl_x(8.25, z0 + 2.1, 0.75, 10.4, 13.6, 20))
    parts += [_ell(12.0 + dx, 8.2 + dy, z0, 0.9, 0.7, 0.45, 12) for dx, dy in ((-1.6, -0.6), (-0.3, 0.7), (1.2, -0.4), (2.0, 0.6))]
    # yard west of the doors: a plank bench with tankards and a jug, a tub of spent grain and a sack
    bt_ = fdm_min(1.0, 1.2)
    zb = z0 + 5.8
    parts.append(box(-22.6, -15.8, -15.6, -13.4, zb - bt_, zb))
    parts += [box(x - 0.45, x + 0.45, -15.3, -13.7, z0 - 0.3, zb - bt_ + 0.05) for x in (-21.4, -17.0)]
    parts += [_tankard(-21.3, -14.5, zb), _tankard(-19.4, -14.3, zb), _jug(-17.2, -14.7, zb, 1.1, 3.0)]
    parts.append(_grain_tub(-19.6, -20.4, z0, drng))
    parts.append(_sack(-13.4, -19.2, z0, 1.9, 1.6, 4.6, 20.0))

    house = U(parts)
    # trim the wall-top timber that stands proud of the front and back faces so the roof's eaves clear it
    yf, yb = cy - d / 2, cy + d / 2
    house = D(house, [box(-30, 12, yf - 3.0, yf - 0.05, hw - 2.5, hw + 2.0), box(-30, 12, yb + 0.05, yb + 3.0, hw - 2.5, hw + 2.0)])

    # ---- hall roof (removable thatch gable roof)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=50, kind="thatch", gable="timber",
                         oe=1.4, og=1.0)
    return {"house": house, "roof": roof.translate((cx, cy, 0))}


brewhouse.open_view = (("roof",),)


BREWHOUSE = {
    "rustic_brewhouse": ("Brewhouse", (2, 2), brewhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/brewhouse.py",
#  "items": [
#   {"id": "village:rustic_brewhouse", "name": "Brewhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_brewhouse.jpg", "function": "brewhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
