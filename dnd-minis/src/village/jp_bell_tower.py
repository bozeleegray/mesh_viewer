"""Japan-Inspired Village (#230): Temple Bell Tower (#243, `jp_bell_tower`, 1x1).

An open bell pavilion: four splayed timber posts rise from a stone platform with a flight of stone
steps, braced by two levels of penetrating tie beams and capped by a tie-beam ring that seats a tiled
hip-and-gable roof (curved roof kit, vkit_hip.hip_roof, #136). A bronze bell hangs from a crossbeam
resting in notches in the ring, with a log striker slung on two ropes. Three pieces: the base (with
platform and posts), the bell with its crossbeam, and the roof. Detail pass: bell ribs and bosses, striker
bindings, platform coping, bracket blocks, an offering box, a water basin and a signboard.
Original design; not a copy of a specific building."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min
from village.jp_farmhouse import _pits
from village.vkit import D, U, box, cyl, cyl_x, on_face, prism, rod
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import ashlar_texture

CY = 1.0                               # pavilion centre y
HW = 32.0                              # top of the tie-beam ring
ZP = 4.5                               # platform top
RW = 14.4                              # roof footprint (square)
RI, RO = 4.8, 7.2                      # ring inner / outer half-size


def _posts():
    """Splayed post end points (bottom, top) for the four corners."""
    return [(np.array([sx * 7.8, CY + sy * 7.8, ZP - 0.3]), np.array([sx * 6.0, CY + sy * 6.0, HW - 0.5]))
            for sx in (-1, 1) for sy in (-1, 1)]


def _walls(rng):
    plate = box(-12.5, 12.5, -12.5, 12.5, 0, 1.0) - _pits(-12.0, 12.0, -12.0, 12.0, 1.0, rng, density=0.2)
    platform = box(-9.5, 9.5, CY - 9.5, CY + 9.5, 0, ZP)
    texs = []
    for i, face in enumerate(("front", "right", "back", "left")):
        tex = ashlar_texture(19.0, 0.0, ZP, rng, parity=i % 2, quoins=False, drafted=False, course=(2.1, 2.4))
        texs.append(on_face(tex, face, 19.0, 19.0).translate((0, CY, 0)))
    platform = U([platform] + texs)
    steps = [box(-4, 4, -12.4, -8.5, 0, 1.5), box(-4, 4, -11.1, -8.5, 0, 3.0), box(-4, 4, -9.8, -8.5, 0, ZP)]

    posts, bases = [], []
    for sx in (-1, 1):
        for sy in (-1, 1):
            b = (sx * 7.8, CY + sy * 7.8, ZP - 0.3)
            t = (sx * 6.0, CY + sy * 6.0, HW - 0.5)
            posts.append(rod(b, t, 1.15, seg=8))
            bases.append(cyl(sx * 7.8, CY + sy * 7.8, ZP - 0.2, 1.9, 1.4, r2=1.5))

    pts = _posts()
    order = {(-1, -1): 0, (-1, 1): 1, (1, -1): 2, (1, 1): 3}
    pairs = [((-1, -1), (1, -1)), ((-1, 1), (1, 1)), ((-1, -1), (-1, 1)), ((1, -1), (1, 1))]
    beams = []
    for z in (13.0, 22.0):
        at = []
        for b, t in pts:
            f = (z - b[2]) / (t[2] - b[2])
            at.append(b + f * (t - b))
        for ka, kb in pairs:
            p1, p2 = at[order[ka]].copy(), at[order[kb]].copy()
            d = (p2 - p1) / np.linalg.norm(p2 - p1)
            beams.append(rod(p1 - 1.5 * d, p2 + 1.5 * d, 0.75, seg=8))

    ring = box(-RO, RO, CY - RO, CY + RO, HW - 4.0, HW) - box(-RI, RI, CY - RI, CY + RI, HW - 5, HW + 1)
    ring = ring - box(-RO - 0.1, RO + 0.1, CY - 1.3, CY + 1.3, HW - 2.5, HW + 1)
    return U([plate, platform] + steps + posts + bases + beams + [ring] + _grounds(rng))


def _grounds(rng):
    """Detail pass: platform coping, bracket blocks under the ring, an offering box under the bell, a stone
    water basin with a ladle and a signboard with raised abstract marks (not real characters)."""
    parts = []
    # coping band round the platform top, 0.35 mm proud, with the step flight left open
    cp = box(-9.85, 9.85, CY - 9.85, CY + 9.85, ZP - fdm_min(0.7, 1.2), ZP) - box(-9.45, 9.45, CY - 9.45, CY + 9.45, ZP - 1, ZP + 1)
    parts.append(cp - box(-4.0, 4.0, -12.0, CY - 9.3, ZP - 1, ZP + 1))
    # bracket blocks capping each post under the tie-beam ring
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * 6.0, CY + sy * 6.0
            parts.append(box(x - 1.4, x + 1.4, y - 1.4, y + 1.4, HW - 5.4, HW - 3.95))
            parts.append(Manifold.batch_hull([box(x - 0.9, x + 0.9, y - 0.9, y + 0.9, HW - 6.6, HW - 6.5),
                                              box(x - 1.4, x + 1.4, y - 1.4, y + 1.4, HW - 5.45, HW - 5.4)]))
    # offering box under the bell: a slatted top over a panelled chest on two runners
    ob = box(-2.2, 2.2, CY - 6.0, CY - 3.6, ZP + 0.6, ZP + 3.0)
    if not config.FDM:
        ob = D(ob, [box(x - 0.15, x + 0.15, CY - 5.8, CY - 3.8, ZP + 2.7, ZP + 3.2) for x in np.arange(-1.6, 1.7, 0.8)] +
               [box(-2.3, 2.3, CY - 6.1, CY - 5.85, ZP + 1.0, ZP + 1.25)])
    parts += [ob, box(-2.1, -2.1 + fdm_min(0.8, 1.1), CY - 6.0, CY - 3.6, ZP - 0.1, ZP + 0.65),
              box(2.1 - fdm_min(0.8, 1.1), 2.1, CY - 6.0, CY - 3.6, ZP - 0.1, ZP + 0.65)]
    # stone water basin with a ladle in the front-left corner of the plate
    bx, by = -8.0, -10.6
    w = config.fdm_pick(0.8, 1.1)
    basin = box(bx - 1.9, bx + 1.9, by - 1.5, by + 1.5, 0.9, 3.4) - box(bx - 1.9 + w, bx + 1.9 - w, by - 1.5 + w, by + 1.5 - w, 2.6, 4)
    parts += [basin, box(bx - 1.9 + w - 0.05, bx + 1.9 - w + 0.05, by - 1.5 + w - 0.05, by + 1.5 - w + 0.05, 2.4, 2.75)]
    rl = config.r_haft(0.4)
    parts.append(rod((bx - 0.6, by, 3.2), (bx + 2.6, by + 0.2, 3.55), rl))
    cup = cyl(bx - 1.0, by, 2.75, 0.75, 1.0, config.seg(16))                  # ladle cup (solid in FDM)
    if not config.FDM:
        cup = cup - cyl(bx - 1.0, by, 3.2, 0.15, 1, config.seg(16))
    parts.append(cup)
    # signboard on a post in the front-right corner, with raised abstract marks
    sx_, sy_ = 8.3, -10.8
    parts.append(box(sx_ - 0.5, sx_ + 0.5, sy_ - 0.5, sy_ + 0.5, 0.9, 9.0))
    bt = config.fdm_pick(0.8, 1.1)
    parts.append(box(sx_ - 1.8, sx_ + 1.8, sy_ - 0.5 - bt, sy_ - 0.5, 4.2, 8.4))
    parts.append(Manifold.batch_hull([box(sx_ - 2.2, sx_ + 2.2, sy_ - 1.6, sy_ + 0.6, 8.4, 8.4 + fdm_min(0.6, 1.0)),
                                      box(sx_ - 0.4, sx_ + 0.4, sy_ - 1.6, sy_ + 0.6, 9.4, 9.5)]))          # little gable cap
    mk = config.fdm_pick(0.35, 0.6)
    for k in range(5 if not config.FDM else 0):
        z = 7.6 - k * 0.7
        L = rng.uniform(0.6, 1.4)
        xo = rng.uniform(-0.6, 0.2)
        parts.append(box(sx_ + xo, sx_ + xo + L, sy_ - 0.5 - bt - 0.25, sy_ - 0.5 - bt + 0.05, z - mk / 2, z + mk / 2))
    return parts


def _bell():
    beam = box(-RO, RO, CY - 1.0, CY + 1.0, HW - 2.5, HW)
    hanger = cyl(0, CY, HW - 3.7, 0.9, 1.4)
    zt = HW - 3.5
    prof = [(0, zt), (2.4, zt), (2.9, zt - 1.2), (3.0, zt - 7.5), (3.4, zt - 10.2), (3.6, zt - 10.6), (3.0, zt - 11.0), (0, zt - 11.0)]
    body = Manifold.revolve(CrossSection([[list(p) for p in reversed(prof)]]), config.seg(48)).translate((0, CY, 0))
    bh = fdm_min(0.6, 1.0)
    bands = [cyl(0, CY, zt - 3.2, 3.15, bh), cyl(0, CY, zt - 8.2, 3.25, bh)]
    boss = Manifold.sphere(1.0, config.seg(24)).scale((1, 0.6, 1)).translate((0, CY - 3.1, zt - 8.8))
    # detail pass: four vertical ribs and two rows of small bosses in each panel of the upper zone
    rw = fdm_min(0.8, 1.0)
    ribs = [box(-rw / 2, rw / 2, 2.6, 3.25, zt - 8.0, zt - 1.0).rotate((0, 0, a)).translate((0, CY, 0)) for a in (0, 90, 180, 270)]
    br = config.fdm_pick(0.4, 0.5)
    knobs = []
    for a0 in (0, 90, 180, 270):
        for da in (-27, -9, 9, 27):
            ar = math.radians(a0 + 45 + da)
            for z, rr in ((zt - 1.9, 2.85), (zt - 2.7, 2.95)):
                knobs.append(Manifold.sphere(br, config.seg(10)).translate((rr * math.cos(ar), CY + rr * math.sin(ar), z)))
    body = U([body] + bands + [boss] + ribs + knobs) - cyl(0, CY, zt - 11.1, config.fdm_pick(2.0, 1.4), 4.0, r2=0.1)
    log = cyl_x(CY + 5.8, HW - 12.5, 1.0, -4.0, 4.0)
    log = U([log] + [cyl_x(CY + 5.8, HW - 12.5, 1.2, sx * 3.0 - fdm_min(0.4, 0.6), sx * 3.0 + fdm_min(0.4, 0.6)) for sx in (-1, 1)] +
            [cyl_x(CY + 5.8, HW - 12.5, 1.15, sx * 4.0 - (fdm_min(0.6, 1.1) if sx > 0 else 0.0), sx * 4.0 + (fdm_min(0.6, 1.1) if sx < 0 else 0.0)) for sx in (-1, 1)])
    ropes = [rod((sx * 3.0, CY + 0.4, HW - 2.6), (sx * 3.0, CY + 5.8, HW - 12.0), config.r_haft(0.45)) for sx in (-1, 1)]
    return U([beam, hanger, body, log] + ropes)


def _roof(seed):
    roof, info = hip_roof(RW, RW, HW, np.random.default_rng(seed + 1), kind="tile", gable=7.5, oe=3.8,
                          s0=0.5, s1=1.5, p=1.6, lift=1.4, ridge_rise=1.6, dress=0.0)
    roof = roof - box(-RO - 1, RO + 1, -1.3, 1.3, HW - 4.0, HW + 0.05)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    gw = config.fdm_pick(0.34, 0.6)
    cuts = []
    for s in (-1, 1):
        xo = s * Xg
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.4, B - 1.0, 2.4):
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zg + 40) ^ gp)
    return D(roof, cuts).translate((0, CY, 0))


def jp_bell_tower(seed=243):
    rng = np.random.default_rng(seed)
    return {"walls": _walls(rng), "bell": _bell(), "roof": _roof(seed)}


jp_bell_tower.open_view = (("roof",), ("roof", "bell"))

JP_BELL_TOWER = {
    "jp_bell_tower": ("Temple Bell Tower", (1, 1), jp_bell_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_bell_tower.py",
#  "items": [
#   {"id": "village:jp_bell_tower", "name": "Temple Bell Tower", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_bell_tower.jpg", "function": "jp_bell_tower",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
