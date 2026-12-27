"""Steppe Nomad Camp (#162), batch 1: three round felt tents on grass plates, built on the set kit
(village/steppe_kit.py).

  steppe_felt_tent   Family Felt Tent (#163, 2x2): felt wall with skirt, upper felt layer, stitched
                     panel seams and three rope bands; inner lattice wall; a painted door frame with
                     double leaves opened inward; inside a hearth with a pot on a tripod, two painted
                     beds, two horse-panel chests, a low table, rugs, a saddle and a folded saddle
                     blanket in a ring layout. Pieces: base, roof (domed, open crown ring).
  steppe_small_tent  Herder's Small Tent (#164, 1x1): low felt wall with a rolled door flap, a
                     conical roof with a crown ring; inside a bedroll, a saddle and a pot on the
                     hearth; a bow and a quiver at the door and a tether line on pegs behind.
                     Pieces: base, roof.
  steppe_great_tent  Khan's Great Tent (#165, 3x3): felt wall and door as the family tent; a
                     two-tier roof with a windowed drum and a decorated crown; inside a stepped
                     dais with a throne and two banner standards, four carved posts, two feast
                     tables with cushions, a guard rack with spears and shields, a brazier and a
                     runner rug; a two-wheeled cart and a standard outside. Pieces: base, roof.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import cushion, lip_gap
from village.steppe_kit import (GP, bed, bedroll, bow, bowl, cart2, chest, cloud_scroll, eagle_relief, felt_roof,
                                felt_rug, frame, grass_plate, hearth_ring, low_table, pot_tripod, quiver, roof_profile,
                                rope_coil, round_rug, saddle, saddle_blanket, standard, tent_wall)
from village.vkit import G, T, U, box, cyl, rod
from village.vkit_fit import make_room


def _clip(m, h):
    return m ^ box(-h, h, -h, h, 0, 300)


# ================================================================== #163 Family Felt Tent
def felt_tent(seed=163):
    rng = np.random.default_rng(seed)
    hp = G
    R, hw, dw, dh = 22.6, 34.0, 13.0, 30.2
    ri, zt = R - T, GP + hw
    wall, _ = tent_wall(R, hw, dw, dh, rng)
    keep = cyl(0, 0, -1, R + 1.0, 60, config.seg(64)) + box(-dw / 2 - 2.5, dw / 2 + 2.5, -R - 2.2, 0, -1, 60)
    plate = grass_plate(hp, hp, rng, keep, tufts=12, stones=3,
                        trampled=[(-20.5, -20.5, 3.6, 3.6), (20.0, 20.5, 3.4, 3.2)],
                        prints=[(-24.0, -16.5, -16.5, -24.0), (17.0, 24.0, 24.2, 17.0)])
    z = GP
    inside = [hearth_ring(0, 0, z, 2.6, rng), pot_tripod(0, 0, z, 7.0),
              bed(-13.6, 1.5, z, 12.0, 5.4), bed(13.6, 1.5, z, 12.0, 5.4),
              chest(-5.4, 14.6, z, 7.0, 3.6, 4.6, motif="horse"), chest(5.4, 14.6, z, 7.0, 3.6, 4.6, motif="horse"),
              low_table(0, 8.6, z, 6.0, 3.4), bowl(-1.6, 8.6, z + 2.8), bowl(1.4, 8.9, z + 2.8, 0.9),
              felt_rug(-10.4, -4.6, -4.5, 6.5, z), felt_rug(4.6, 10.4, -4.5, 6.5, z), felt_rug(-5.5, 5.5, -16.0, -8.0, z),
              saddle(12.4, -9.4, z, ang=60.0), saddle_blanket(-12.4, -9.6, z, ang=-30.0), rope_coil(-15.6, -4.6, z)]
    base = _clip(U([plate, wall] + inside), hp)
    prof = roof_profile(ri, zt, 5.7, (56.0, 45.0))
    roof, _, _ = felt_roof(ri, R, zt, prof, t=2.0, eave=1.4, ropes=8, poles=24, scrolls=8)
    return {"base": base, "roof": _clip(roof, hp)}


# ================================================================== #164 Herder's Small Tent
def _tether(xa, xb, y, rng):
    """Tether line between two pegs, sagging to lie on the grass, with tie loops along it."""
    pr = config.r_haft(fdm_pick(0.6, 0.7))
    rr = fdm_pick(0.42, 0.55)
    zp = GP + 2.6
    parts = []
    for x in (xa, xb):
        parts += [cyl(x, y, GP - 0.2, pr, 3.0, 12), Manifold.sphere(pr * 1.4, 12).scale((1, 1, 0.7)).translate((x, y, GP + 2.8))]
    xs = np.linspace(xa, xb, 15)
    half = (xb - xa) / 2
    pts = []
    for x in xs:
        d = abs(x - (xa + xb) / 2)
        f = max(0.0, (d - half * 0.55) / (half * 0.45))
        pts.append((x, y + 0.12 * math.sin(x), GP + rr - 0.1 + f * f * (zp - GP - rr)))
    parts += [rod(p, q, rr, 8) for p, q in zip(pts[:-1], pts[1:])] + [Manifold.sphere(rr, 8).translate(p) for p in pts[1:-1]]
    for x in (xa + half * 0.6, xa + half, xa + half * 1.4):      # tie loops
        lr = Manifold.revolve(CrossSection.circle(rr, 8).translate((1.0, 0)), 16).rotate((90, 0, 0))
        parts.append(lr.translate((x, y - 0.6, GP + 1.0)))
    return U(parts)


def small_tent(seed=164):
    rng = np.random.default_rng(seed)
    hp = G / 2
    R, hw, dw, dh = 9.2, 12.0, 5.0, 10.0
    ri, zt = R - T, GP + hw
    wall, _ = tent_wall(R, hw, dw, dh, rng, seams=4, bands=(0.3, 0.75), leaves=False)
    wall = wall ^ box(-20, 20, -20, 20, -1, zt)          # the door frame is taller than this low wall: level under the roof (#1649)
    # rolled felt door flap tied up over the opening
    fr = fdm_pick(1.0, 1.2)
    flap = Manifold.cylinder(dw + 1.6, fr, fr, 16).rotate((0, 90, 0)).translate((-dw / 2 - 0.8, -R - 1.1, GP + dh - 0.6))
    tw = fdm_pick(0.35, 0.55)
    ties = [box(sx * 2.0 - tw, sx * 2.0 + tw, -R - 2.3, -R - 0.6, GP + dh - 1.9, GP + dh + 0.6) for sx in (-1, 1)]
    keep = cyl(0, 0, -1, R + 1.0, 40, config.seg(64)) + box(-6.5, 8.5, -12.7, -6.0, -1, 40) + box(-12.7, 12.7, 9.4, 12.7, -1, 40)
    plate = grass_plate(hp, hp, rng, keep, tufts=6, stones=1, trampled=[(-9.0, -9.2, 1.8, 1.8)],
                        prints=[(-11.6, -5.0, -5.0, -11.6)])
    z = GP
    # bow leaning on the wall left of the door, quiver right of it
    bp = np.array([-6.9, -8.4, GP + 4.6])
    rad = bp[:2] / np.linalg.norm(bp[:2])
    tang = np.array([rad[1], -rad[0], 0.0])
    up = np.array([-rad[0] * 0.28, -rad[1] * 0.28, 1.0])
    outside = [bow(bp, up / np.linalg.norm(up), tang, L=8.6),
               quiver(6.6, -8.5, GP - 0.3, L=6.4, lean=(-14.0, 0.0, 0.0), az=37.0),
               _tether(-10.6, 10.6, 10.9, rng)]
    inside = [hearth_ring(0.2, 1.8, z, 1.5, rng, n=6),
              cyl(0.2, 1.8, z + 0.6, 0.9, 1.6, 16, r2=1.1),                               # pot on the hearth stones
              bedroll(-3.6, 0.4, z, 5.4, r=1.0, ang=90.0),
              saddle(3.8, -0.2, z, ang=90.0, s_=0.75),
              felt_rug(-2.2, 2.4, -4.6, -1.4, z, motif=False)]
    base = _clip(U([plate, wall, flap] + ties + outside + inside), hp)
    prof = roof_profile(ri, zt, 3.0, (50.0, 48.0))
    roof, _, _ = felt_roof(ri, R, zt, prof, t=1.6, eave=1.0, ropes=4, poles=12, scrolls=0)
    return {"base": base, "roof": _clip(roof, hp)}


# ================================================================== #165 Khan's Great Tent
def _carved_post(x, y, z0, z1):
    """Carved post: square plinth, twisted fluted shaft between turned bands, 45-degree flared capital."""
    parts = [box(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z0 - 0.1, z0 + 1.4)]
    star = CrossSection([[(math.cos(math.pi * k / 8) * (1.45 if k % 2 == 0 else 1.15),
                           math.sin(math.pi * k / 8) * (1.45 if k % 2 == 0 else 1.15)) for k in range(16)]])
    zs, ze = z0 + 3.0, z1 - 4.0
    parts.append(Manifold.extrude(star, ze - zs, 40, 540.0).translate((x, y, zs)))
    parts.append(cyl(x, y, z0 + 1.3, 1.3, 1.8, 20))
    for zb in (z0 + 2.2, zs - 0.3, (zs + ze) / 2 - 0.6, ze - 0.3):
        parts.append(cyl(x, y, zb, 1.75, 0.9, 20))
    parts.append(cyl(x, y, ze, 1.3, 1.2, 20))
    parts.append(cyl(x, y, ze + 1.1, 1.4, 1.4, 20, r2=2.8))
    parts.append(cyl(x, y, ze + 2.5, 2.8, z1 - ze - 2.5, 20))
    return U(parts)


def _throne(z):
    """Stepped dais with the throne: seat, arms, a tall back with an eagle and a cushion."""
    parts = [box(-11.0, 11.0, 17.0, 28.4, z - 0.1, z + 2.0), box(-7.6, 7.6, 20.2, 28.4, z + 1.9, z + 4.0)]
    for x in (-6.4, 6.4):
        parts.append(cloud_scroll(frame((x, 17.0, z + 1.0), (1, 0, 0), (0, 0, 1)), 5.0, turns=fdm_pick(1.0, 0.7)))
    zs = z + 4.0
    parts += [box(-4.2, 4.2, 22.0, 27.0, zs - 0.1, zs + 3.4),
              box(-4.8, 4.8, 27.0, 28.4, zs - 0.1, zs + 12.0)]
    tip = Manifold.batch_hull([box(-4.8, 4.8, 27.0, 28.4, zs + 11.9, zs + 12.0), box(-1.6, 1.6, 27.0, 28.4, zs + 14.6, zs + 14.7)])
    parts.append(tip)
    parts.append(Manifold.sphere(1.0, 16).translate((0, 27.7, zs + 15.3)))
    for sx in (-1, 1):
        parts.append(box(sx * 3.6 - 0.7, sx * 3.6 + 0.7, 22.0, 27.0, zs + 3.3, zs + 6.0))
        parts.append(cyl(sx * 3.6, 22.3, zs + 5.4, 0.9, 1.0, 16))
    parts.append(eagle_relief(frame((0, 27.0, zs + 8.4), (1, 0, 0), (0, 0, 1)), 8.0))
    parts.append(cushion(0, 24.4, zs + 3.4, sx=7.0, sy=4.4, h=1.4))
    return U(parts)


def _feast_table(x, y, z, rng):
    """Long low table along Y with platters, bowls, a roast and a jug, and cushions on its inner side."""
    L, W = 15.0, 5.0
    parts = [low_table(x, y, z, W, L, H=3.0)]
    zt = z + 3.0
    for k, yy in enumerate(np.linspace(y - L / 2 + 1.8, y + L / 2 - 1.8, 5)):
        if k == 2:
            parts.append(cyl(x, yy, zt - 0.1, 1.9, 0.4, 24))
            roast = Manifold.batch_hull([Manifold.sphere(1.0, 14).scale((1.0, 1.5, 0.8)).translate((x, yy, zt + 0.7)),
                                         Manifold.sphere(0.7, 12).translate((x, yy + 1.0, zt + 0.9))])
            parts.append(roast)
        elif k % 2:
            parts.append(bowl(x, yy, zt, 1.1, 0.9))
        else:
            parts.append(cyl(x + 0.8 * (1 if x < 0 else -1), yy, zt - 0.1, 0.8, 2.2, 16, r2=0.55))   # jug
            parts.append(bowl(x - 0.9 * (1 if x < 0 else -1), yy, zt, 0.8, 0.7))
    sx = 1 if x < 0 else -1
    for yy in np.linspace(y - L / 2 + 2.2, y + L / 2 - 2.2, 3):
        parts.append(cushion(x + sx * 5.0, yy, z, sx=3.4, sy=4.2, h=1.5))
    return U(parts)


def _guard_rack(x, y, z, ang):
    """Weapon rack: two posts and two rails, three spears leaning in it and two round shields at its foot;
    its front faces -Y before rotation by ang."""
    pr = config.r_haft(0.6)
    parts = []
    for sx in (-1, 1):
        parts += [box(sx * 3.4 - 0.6, sx * 3.4 + 0.6, -0.6, 0.6, z - 0.1, z + 11.0),
                  box(sx * 3.4 - 1.2, sx * 3.4 + 1.2, -1.4, 1.4, z - 0.1, z + 0.8)]
    for zr in (z + 4.2, z + 9.6):
        parts.append(box(-4.0, 4.0, -0.5, 0.5, zr - 0.5, zr + 0.5))
    for xs in (-2.0, 0.0, 2.0):
        foot, top = (xs + 0.3, -1.6, z - 0.1), (xs, 0.2, z + 15.0)
        parts.append(rod(foot, top, pr, 10))
        parts.append(Manifold.cylinder(2.6, fdm_pick(0.7, 0.8), fdm_pick(0.0, 0.5), 4).translate((xs, 0.31, z + 14.9)))
    st = fdm_pick(0.8, 1.1)
    for xs in (-2.0, 2.0):
        sh = cyl(0, 0, 0, 2.3, st, 28) + cyl(0, 0, st - 0.1, 0.8, 0.6, 16)
        sh = sh.rotate((90 - 14, 0, 0)).translate((xs, -1.9, z + 2.4))
        parts.append(sh)
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _brazier(x, y, z, rng):
    parts = []
    lr = config.r_haft(0.55)
    for k in range(3):
        a = math.radians(90 + 120 * k)
        parts.append(rod((x + 2.6 * math.cos(a), y + 2.6 * math.sin(a), z - 0.1), (x + 1.6 * math.cos(a), y + 1.6 * math.sin(a), z + 3.4), lr, 10))
    b = cyl(x, y, z + 3.0, 1.6, 2.0, 28, r2=3.0) - cyl(x, y, z + 4.2, fdm_pick(2.4, 1.8), 2, 28)
    parts.append(b)
    for _ in range(6):
        ex, ey = rng.uniform(-1.4, 1.4, 2)
        parts.append(Manifold.sphere(0.7, 10).translate((x + ex, y + ey, z + 4.2)))
    return U(parts)


def _decorated_crown(crown_z, cav):
    """Crown drum with lotus petals, a bead ring, an onion knob and a spire, trimmed by the roof cavity."""
    parts = [cyl(0, 0, crown_z - 9.0, 5.4, 10.4, 48)]
    for k in range(10):
        a = 2 * math.pi * k / 10
        pet = Manifold.sphere(1.0, 14).scale((1.0, 1.6, 0.5)).rotate((62, 0, 0)).rotate((0, 0, math.degrees(a) - 90))
        parts.append(pet.translate((5.2 * math.cos(a), 5.2 * math.sin(a), crown_z + 0.8)))
    br = fdm_pick(0.45, 0.6)
    parts.append(Manifold.revolve(CrossSection.circle(br, 10).translate((5.5, 0)), 48).translate((0, 0, crown_z + 1.4)))
    s = Manifold.sphere(1.0, 32)
    knob = Manifold.batch_hull([s.scale((3.2, 3.2, 2.2)).translate((0, 0, crown_z + 3.4)), cyl(0, 0, crown_z + 5.6, 0.7, 2.6, 16)])
    parts += [cyl(0, 0, crown_z + 1.0, 3.0, 1.4, 32), knob, cyl(0, 0, crown_z + 8.0, 1.1, 0.8, 16),
              Manifold.cylinder(4.0, 0.8, 0.25, 12).translate((0, 0, crown_z + 8.7)), Manifold.sphere(0.9, 14).translate((0, 0, crown_z + 9.4))]
    return U(parts) - cav


@make_room(("base", "roof"))
def great_tent(seed=165):
    rng = np.random.default_rng(seed)
    hp = 1.5 * G
    R, hw, dw, dh = 34.0, 34.0, 15.0, 31.0
    ri, zt = R - T, GP + hw
    wall, _ = tent_wall(R, hw, dw, dh, rng, seams=10, bands=(0.2, 0.5, 0.8))
    keep = (cyl(0, 0, -1, R + 1.0, 80, config.seg(64)) + box(-dw / 2 - 2.5, dw / 2 + 2.5, -R - 2.2, 0, -1, 80)
            + box(-38.1, -20.0, 18.0, 38.1, -1, 80) + cyl(30.5, -30.5, -1, 3.0, 80, 24))
    plate = grass_plate(hp, hp, rng, keep, tufts=18, stones=4,
                        trampled=[(-29.0, -29.0, 5.0, 4.0), (0.0, -36.5, 7.0, 1.2), (30.5, -30.5, 3.0, 3.0)],
                        prints=[(-36.0, -21.0, -21.0, -36.0), (26.0, 36.0, 36.0, 26.0)])
    z = GP
    rz = 5.0
    load = U([Manifold.sphere(1.0, 16).scale((2.0, 1.4, 1.3)).translate((sx * 1.3, sy * 1.8, 1.0)) for sx in (-1, 1) for sy in (-1, 1)])
    outside = [cart2(-30.4, 26.2, z, -45.0, L=8.0, W=5.0, r=3.0, shaft=5.6, load=load),
               standard(30.5, -30.5, z, 22.0, rng)]
    banner_l = standard(-12.6, 24.0, z, 32.0, rng, banner=(5.6, 10.0))
    banner_r = banner_l.mirror((1, 0, 0))
    inside = [_throne(z), banner_l, banner_r,
              _feast_table(-20.5, -1.0, z, rng), _feast_table(20.5, -1.0, z, rng),
              _guard_rack(-19.0, -21.5, z, 141.0),
              felt_rug(-4.2, 4.2, -30.0, 16.6, z), round_rug(0, 0, z + 0.6, 6.0), _brazier(0, 0, z + 1.1, rng)]
    # four carved posts holding the upper tier, ending under the drum
    prof = roof_profile(ri, zt, 2.2, (52.0, 45.0), drum=(17.6, 11.0))
    iv = next(i for i in range(len(prof) - 1) if abs(prof[i][0] - prof[i + 1][0]) < 1e-9)
    z1, z2 = prof[iv][1], prof[iv + 1][1]
    posts = [_carved_post(sx * 9.4, sy * 9.4, z, z1 - 0.6) for sx in (-1, 1) for sy in (-1, 1)]
    base = _clip(U([plate, wall] + outside + inside + posts), hp)
    t = 2.2
    roof, crown_z, cav = felt_roof(ri, R, zt, prof, t=t, eave=1.6, ropes=8, poles=16, scrolls=8, open_crown=False)
    r1 = prof[iv][0] - (lip_gap() + 0.9)          # felt_roof moves the profile in by this ledge
    e = 1.8
    eave = [(r1 + 0.3, z2 - 1.2 - e), (r1 + t + e, z2 - 1.2), (r1 + t + e, z2 + 0.4), (r1 + 0.3, z2 + 0.4 + t + e - 0.3)]
    roof = roof + Manifold.revolve(CrossSection([eave]), config.seg(128))
    wins = []
    za, zb = z1 + 3.4, z2 - 3.4
    for k in range(8):
        a = 22.5 + 45.0 * k
        cs = CrossSection([[(-1.2, za), (1.2, za), (1.2, zb - 1.2), (0.0, zb), (-1.2, zb - 1.2)]])
        w = Manifold.extrude(cs, t + 1.8).rotate((90, 0, 0)).translate((0, r1 + t + 0.3, 0)).rotate((0, 0, a - 90))
        wins.append(w)
    roof = roof - U(wins) + _decorated_crown(crown_z, cav)
    return {"base": base, "roof": _clip(roof, hp)}


STEPPE_TENTS = {
    "steppe_felt_tent": ("Family Felt Tent", (2, 2), felt_tent),
    "steppe_small_tent": ("Herder's Small Tent", (1, 1), small_tent),
    "steppe_great_tent": ("Khan's Great Tent", (3, 3), great_tent),
}

felt_tent.open_view = (("roof",),)
small_tent.open_view = (("roof",),)
great_tent.open_view = (("roof",),)
felt_tent.open_el = small_tent.open_el = great_tent.open_el = 72.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_tents.py",
#  "items": [
#   {"id": "village:steppe_felt_tent", "name": "Family Felt Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_felt_tent.jpg", "function": "felt_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_great_tent", "name": "Khan's Great Tent", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/steppe_great_tent.jpg", "function": "great_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_small_tent", "name": "Herder's Small Tent", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_small_tent.jpg", "function": "small_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
