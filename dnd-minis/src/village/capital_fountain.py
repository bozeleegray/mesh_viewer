"""Royal Capital (#209): Fountain Plaza (`capital_fountain`, #225).

The plaza centrepiece, 2x2 squares, one print:

    - a flagstone plaza plate with a ring of radial kerb setts round the basin and four stone
      benches (moulded seats on solid end blocks) facing the fountain from the four sides;
    - a round lower basin (r 15.5 mm) with a moulded rim and a coursed outer wall, its water
      surface carrying concentric ripple rings and a few splash rings;
    - a tiered column: a fluted pedestal with a middle bowl (45-degree underside), a shorter stem
      with an upper bowl; from each bowl lip eight streams of falling water drop to the tier below
      and land in splash collars;
    - on top, a statue of original design, the Lantern Bearer: a robed figure on a round plinth,
      one arm raised holding a lantern, the other resting on a shield with the royal star;
    - detail pass: two corner lamp posts, two corner planters with clipped shrubs, and pigeons on the
      basin rim and the paving.

Frame: centred on the plate, z up; everything inside 50.8 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.mtn_gatehouse import flag_joints
from village.vkit import D, U, box, cyl, rod

G = 25.4
H = G
ZG = 2.0
RB, RBI = 15.5, 13.3             # lower basin outer / inner radius
ZRIM, ZW1 = ZG + 5.2, ZG + 3.8   # basin rim top, lower water surface
ZB2, RB2 = 18.0, 7.6             # middle bowl lip height, radius
ZB3, RB3 = 26.0, 4.2             # upper bowl lip height, radius


def ripples(cx, cy, z, r0, r1, pitch=None, extra=()):
    """Concentric ripple grooves on a water surface at z between radii r0 and r1, plus splash
    rings at the (x, y, r) points in extra. Returns the cutter."""
    seg = config.seg(96)
    gw = fdm_pick(0.4, 0.6)
    pitch = pitch or fdm_pick(1.4, 2.2)
    cuts = []
    r = r0 + pitch * 0.6
    while r < r1 - 0.6:
        cuts.append(cyl(cx, cy, z - 0.3, r + gw / 2, 1, seg) - cyl(cx, cy, z - 1, r - gw / 2, 3, seg))
        r += pitch
    for (x, y, rr) in extra:
        cuts.append(cyl(x, y, z - 0.3, rr + gw / 2, 1, 32) - cyl(x, y, z - 1, rr - gw / 2, 3, 32))
    return U(cuts)


def bowl(z_lip, r, z_water, seg):
    """Bowl with a 45-degree underside down to a stem of radius r_stem, a rim band and water."""
    depth = r - 1.6
    body = Manifold.cylinder(depth, 1.6, r, seg).translate((0, 0, z_lip - 1.0 - depth))
    rim = cyl(0, 0, z_lip - 1.0, r + 0.4, 1.0, seg)
    inside = cyl(0, 0, z_water, r - 1.0, 5, seg)
    return U([body, rim]) - inside


def water_sheet(r_top, z_top, z_bot, seg, n=8):
    """Streams of falling water spilling from a bowl lip (r_top) to the tier below: n round
    streams hanging just outside the rim, a little flattened, each landing in a splash collar."""
    rs = fdm_pick(0.6, 0.8)
    rc = r_top + 0.4 + rs * 0.6                  # stream axis: overlaps the rim band above
    out = []
    for i in range(n):
        a = math.radians(360.0 * (i + 0.5) / n)
        x, y = rc * math.cos(a), rc * math.sin(a)
        st = Manifold.cylinder(z_top - z_bot + 0.6, rs, rs, 24).scale((1, 1, 1)).translate((x, y, z_bot - 0.01))
        foot = Manifold.cylinder(0.7, rs + 0.8, rs, 24).translate((x, y, z_bot - 0.01))
        lip = Manifold.batch_hull([cyl(x, y, z_top - 0.4, rs, 0.01, 24),
                                   cyl(x * (r_top - 0.4) / rc, y * (r_top - 0.4) / rc, z_top + 0.5, rs, 0.01, 24)])
        out += [st, foot, lip]
    return U(out)


def statue(z0):
    """The Lantern Bearer (original design), standing on a round plinth at z0, facing -Y."""
    seg = config.seg(48)
    parts = [cyl(0, 0, z0 - 0.01, 2.6, 1.0, seg), Manifold.cylinder(0.6, 2.6, 2.2, seg).translate((0, 0, z0 + 0.99))]
    zf = z0 + 1.6
    robe = Manifold.cylinder(6.2, 2.1, 1.25, seg).translate((0, 0, zf - 0.01))
    fr_ = fdm_pick(0.45, 0.6)
    hem_folds = [rod((1.95 * math.cos(a), 1.95 * math.sin(a), zf), (1.05 * math.cos(a), 1.05 * math.sin(a), zf + 6.0), fr_, 12)
                 for a in np.radians([200, 240, 280, 320, 0, 40, 80, 120, 160])]
    torso = Manifold.sphere(1.0, seg).scale((1.25, 0.95, 1.9)).translate((0, 0, zf + 7.0))
    belt = cyl(0, 0, zf + 6.0, 1.3, 0.6, seg)
    head = Manifold.sphere(1.05, seg).translate((0, -0.1, zf + 9.7))
    hood = Manifold.sphere(1.2, seg).scale((1, 1, 1.1)).translate((0, 0.25, zf + 9.85)) - box(-3, 3, -3, -0.2, zf + 8, zf + 12)
    neck = cyl(0, 0, zf + 8.2, 0.6, 0.9, 16)
    # raised right arm (character's right = -X) with a lantern
    ra = config.r_haft(0.5)
    sh_r = (-1.1, 0.0, zf + 8.2)
    el_r = (-2.0, -0.3, zf + 10.2)
    hd_r = (-2.1, -0.4, zf + 12.6)
    arm_r = U([rod(sh_r, el_r, ra + 0.05), rod(el_r, hd_r, ra), Manifold.sphere(ra + 0.15, 16).translate(el_r),
               Manifold.sphere(ra + 0.2, 16).translate(hd_r)])
    lx, ly, lz = hd_r
    lantern = U([cyl(lx, ly, lz + 0.4, 0.9, 0.4, 16), box(lx - 0.75, lx + 0.75, ly - 0.75, ly + 0.75, lz + 0.8, lz + 2.6),
                 Manifold.cylinder(0.9, 1.0, 0.2, 16).translate((lx, ly, lz + 2.6)),
                 Manifold.sphere(fdm_pick(0.5, 0.6), 12).translate((lx, ly, lz + 3.6))])
    panes = [box(lx - 0.45, lx + 0.45, ly - 1.0, ly - 0.55, lz + 1.1, lz + 2.3), box(lx - 1.0, lx - 0.55, ly - 0.45, ly + 0.45, lz + 1.1, lz + 2.3)]
    lantern = D(lantern, panes if not config.FDM else [])
    # left arm down to a shield resting against the robe
    sh_l = (1.1, 0.0, zf + 8.2)
    hd_l = (1.9, -0.6, zf + 5.2)
    arm_l = U([rod(sh_l, hd_l, ra + 0.05), Manifold.sphere(ra + 0.2, 16).translate(hd_l)])
    sx, sz = 2.15, zf + 3.6
    shield = Manifold.cylinder(fdm_pick(0.6, 1.0), 1.9, 1.9, seg).rotate((0, 90, 0)).scale((1, 1, 1.25)).translate((sx - 0.2, -0.3, sz))
    star = []
    for i in range(5):
        a = math.pi / 2 + i * 2 * math.pi / 5
        star.append(rod((sx + 0.35, -0.3, sz), (sx + 0.35, -0.3 + 1.1 * math.cos(a), sz + 1.3 * math.sin(a)), 0.3, 8))
    return U(parts + [robe, torso, belt, head, hood, neck, arm_r, lantern, arm_l, shield] + hem_folds + star)


def lamp_post(x, y):
    """Corner lamp post: a moulded stone footing, a tapered iron post with two collars, a scroll bracket
    ring and a four-paned lantern with a cap and finial on top."""
    seg = config.seg(32)
    parts = [box(x - 1.5, x + 1.5, y - 1.5, y + 1.5, ZG - 0.01, ZG + 1.4),
             Manifold.batch_hull([box(x - 1.5, x + 1.5, y - 1.5, y + 1.5, ZG + 1.39, ZG + 1.4),
                                  box(x - 1.0, x + 1.0, y - 1.0, y + 1.0, ZG + 2.1, ZG + 2.11)])]
    zt = ZG + 19.0
    parts.append(Manifold.cylinder(zt - ZG - 2.0, 0.75, fdm_pick(0.5, 0.6), seg).translate((x, y, ZG + 2.0)))
    for z in (ZG + 3.2, ZG + 12.0, zt - 0.4):
        parts.append(cyl(x, y, z, 0.95, fdm_pick(0.6, 1.1), seg))
    lz = zt + 0.1
    lan = box(x - 1.0, x + 1.0, y - 1.0, y + 1.0, lz, lz + 2.6)
    if not config.FDM:                                                      # recessed panes on all four sides
        lan = D(lan, [box(x - 0.45, x + 0.45, y - 1.1, y - 0.75, lz + 0.4, lz + 2.2),
                      box(x - 0.45, x + 0.45, y + 0.75, y + 1.1, lz + 0.4, lz + 2.2),
                      box(x - 1.1, x - 0.75, y - 0.45, y + 0.45, lz + 0.4, lz + 2.2),
                      box(x + 0.75, x + 1.1, y - 0.45, y + 0.45, lz + 0.4, lz + 2.2)])
    ct = fdm_pick(0.7, 1.1)
    parts += [lan, Manifold.batch_hull([box(x - 1.35, x + 1.35, y - 1.35, y + 1.35, lz + 2.55, lz + 2.55 + ct),
                                        box(x - 0.2, x + 0.2, y - 0.2, y + 0.2, lz + 4.0, lz + 4.05)]),
              Manifold.sphere(fdm_pick(0.45, 0.6), 12).translate((x, y, lz + 4.3)),
              Manifold.batch_hull([cyl(x, y, lz - 1.0, 0.7, 0.05, 16), box(x - 1.15, x + 1.15, y - 1.15, y + 1.15, lz, lz + 0.05)])]
    return U(parts)


def planter(x, y, rng):
    """Round stone planter on a footing with a moulded lip, earth and a clipped shrub of clustered domes."""
    seg = config.seg(48)
    w = fdm_pick(0.8, 1.1)
    pot = Manifold.cylinder(3.6, 2.2, 2.7, seg).translate((x, y, ZG + 0.6))
    pot = U([cyl(x, y, ZG - 0.01, 2.5, fdm_pick(0.7, 1.1), seg), pot, cyl(x, y, ZG + 3.6, 3.0, fdm_pick(0.8, 1.2), seg)])
    pot = pot - cyl(x, y, ZG + 3.4, 3.0 - w, 3, seg)
    parts = [pot, cyl(x, y, ZG + 3.3, 3.0 - w + 0.05, 0.6, seg)]
    for _ in range(9):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.0, 1.3)
        z = ZG + 4.6 + rng.uniform(0.0, 2.6)
        parts.append(Manifold.sphere(1.0, 20).scale((1.3, 1.3, 1.1)).translate((x + r * math.cos(a), y + r * math.sin(a), z)))
    parts.append(Manifold.sphere(1.5, 20).translate((x, y, ZG + 6.8)))
    return U(parts)


def pigeon(x, y, z, ang):
    """A pigeon standing at z facing +X before rotation: body, raised head, beak and a wedge tail."""
    body = Manifold.sphere(1.0, 16).scale((0.95, 0.6, 0.6)).translate((0, 0, 0.6))
    head = Manifold.sphere(fdm_pick(0.38, 0.5), 12).translate((0.85, 0, 1.15))
    beak = Manifold.batch_hull([Manifold.sphere(fdm_pick(0.25, 0.4), 8).translate((0.95, 0, 1.1)),
                                Manifold.sphere(fdm_pick(0.18, 0.35), 6).translate((1.3, 0, 1.05))])
    tw = fdm_pick(0.5, 1.0)
    tail = Manifold.batch_hull([box(-0.6, -0.5, -0.35, 0.35, 0.5, 0.5 + tw), box(-1.5, -1.45, -0.5, 0.5, 0.65, 0.65 + tw)])
    legs = [cyl(0.0, 0.0, -0.05, fdm_pick(0.35, 0.5), 0.4, 8)]
    k = fdm_pick(1.0, 1.25)                                                 # FDM birds a size up
    return U([body, head, beak, tail] + legs).scale((k, k, k)).rotate((0, 0, ang)).translate((x, y, z))


def bench(cx, cy, along_x):
    """Stone bench: two solid end blocks and a moulded seat slab (0.5 mm nosing)."""
    L, Wd = 12.0, 3.6
    parts = []
    for s in (-1, 1):
        a = s * (L / 2 - 1.4)
        parts.append(box(a - 0.9, a + 0.9, -Wd / 2 + 0.4, Wd / 2 - 0.4, ZG - 0.01, ZG + 3.2))
    parts.append(box(-L / 2, L / 2, -Wd / 2, Wd / 2, ZG + 3.2, ZG + 4.4))
    parts.append(box(-L / 2 + 0.4, L / 2 - 0.4, -Wd / 2 + 0.4, Wd / 2 - 0.4, ZG + 3.0, ZG + 3.21))
    m = U(parts)
    if not along_x:
        m = m.rotate((0, 0, 90))
    return m.translate((cx, cy, 0))


def fountain(seed=225):
    rng = np.random.default_rng(seed)
    seg = config.seg(128)
    plate = Manifold.batch_hull([box(-H, H, -H, H, 0, ZG - 0.6), box(-H + 0.6, H - 0.6, -H + 0.6, H - 0.6, ZG - 0.01, ZG)])
    plate = D(plate, flag_joints(-H + 0.8, H - 0.8, -H + 0.8, H - 0.8, ZG, rng, size=6.0,
                                 skip=[cyl(0, 0, -1, RB + 3.4, 10, seg)]))
    # kerb ring of radial setts round the basin
    kerb = cyl(0, 0, ZG - 0.1, RB + 3.0, 0.5, seg) - cyl(0, 0, -1, RB - 0.5, 5, seg)
    gw = fdm_pick(0.35, 0.55)
    kj = [box(RB, RB + 3.4, -gw / 2, gw / 2, ZG + 0.1, ZG + 1).rotate((0, 0, a)) for a in np.arange(0, 360, 360 / 40)]
    kerb = D(kerb, kj)
    # lower basin: coursed wall, moulded rim, water
    wall = cyl(0, 0, ZG - 0.01, RB, ZRIM - ZG - 0.8, seg)
    plinth = Manifold.cylinder(1.0, RB + 0.8, RB, seg).translate((0, 0, ZG - 0.01))
    rb_ = fdm_pick(0.8, 1.2)
    rim = cyl(0, 0, ZRIM - rb_ - 0.01, RB + 0.6, rb_, seg) + Manifold.cylinder(0.6, RB, RB + 0.6, seg).translate((0, 0, ZRIM - rb_ - 0.6))
    basin = U([wall, plinth, rim]) - cyl(0, 0, ZW1, RBI, 10, seg)
    jw = fdm_pick(0.35, 0.55)
    joints = [cyl(0, 0, ZG + 2.6, RB + 1, jw, seg) - cyl(0, 0, 0, RB - 0.3, 10, seg)]
    for i, z0 in enumerate((ZG + 1.0, ZG + 2.6 + jw)):
        for a in np.arange(0, 360, 20) + (10 if i else 0):
            joints.append(box(RB - 0.3, RB + 1, -jw / 2, jw / 2, z0, z0 + 1.6).rotate((0, 0, a)))
    basin = D(basin, joints)
    # pedestal with flutes, middle bowl, stem, upper bowl
    ped = cyl(0, 0, ZW1 - 0.01, 2.2, ZB2 - ZW1, seg) + Manifold.cylinder(1.2, 3.2, 2.2, seg).translate((0, 0, ZW1 - 0.01))
    if not config.FDM:
        ped = D(ped, [cyl(2.25 * math.cos(a), 2.25 * math.sin(a), ZW1 + 1.6, 0.35, ZB2 - ZW1 - 7.0, 12) for a in np.radians(np.arange(0, 360, 45))])
    b2 = bowl(ZB2, RB2, ZB2 - 0.8, seg)
    stem = cyl(0, 0, ZB2 - 1.0, 1.4, ZB3 - ZB2, seg)
    b3 = bowl(ZB3, RB3, ZB3 - 0.8, seg)
    sheets = [water_sheet(RB2, ZB2 - 1.0, ZW1, seg), water_sheet(RB3, ZB3 - 1.0, ZB2 - 0.8, seg)]
    top = statue(ZB3 - 0.8)
    m = U([plate, kerb, basin, ped, b2, stem, b3, top] + sheets)
    m = U([m] + [bench(0, s * 20.5, True) for s in (-1, 1)] + [bench(s * 20.5, 0, False) for s in (-1, 1)])
    # detail pass: corner lamp posts and planters, pigeons on the basin rim and the paving
    zr = ZRIM - 0.02
    birds = [pigeon(14.6 * math.cos(math.radians(a)), 14.6 * math.sin(math.radians(a)), zr, a + d)
             for a, d in ((-118, 90), (-62, 160), (40, -80))]
    birds += [pigeon(-9.5, -21.6, ZG - 0.02, 20), pigeon(12.0, 20.0, ZG - 0.02, 200)]
    m = U([m, lamp_post(-21.0, -21.0), lamp_post(21.0, 21.0), planter(21.0, -21.0, rng), planter(-21.0, 21.0, rng)] + birds)
    # ripples on the three water surfaces
    splash = [(x, y, 0.8) for (x, y) in ((-6.0, -10.0), (10.5, 3.0), (-3.0, 11.0))]
    m = D(m, [ripples(0, 0, ZW1, RB2 + 2.4, RBI, extra=splash), ripples(0, 0, ZB2 - 0.8, RB3 + 2.2, RB2 - 1.0, pitch=fdm_pick(1.3, 2.2))])
    return {"plaza": m}


CAPITAL_FOUNTAIN = {
    "capital_fountain": ("Fountain Plaza", (2, 2), fountain),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_fountain.py",
#  "items": [
#   {"id": "village:capital_fountain", "name": "Fountain Plaza", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_fountain.jpg", "function": "fountain",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
