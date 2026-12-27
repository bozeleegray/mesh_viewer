"""Royal Capital (#209): Grand Townhouse (`capital_townhouse`, #214) and Row-House Terrace
(`capital_row_houses`, #215).

`capital_townhouse` (2x2, 50.8 x 50.8 mm) - four prints:
    ground  - a flagstone plate and the ashlar ground storey (quoins), the shop: a 16 mm shop
              window with mullion and transom, a stone lintel, a painted fascia board above, a
              stall board on 45-degree brackets set out with crates and a bolt of cloth, an
              arched door with a voussoir ring and a plank leaf standing open inward, and a hanging
              sign (coin emblem) on an iron bracket. Inside: flagstones, a counter with scales, a
              till box and a ledger, three shelves on 45-degree cleats with jars, two barrels, a
              stack of cloth bolts, and a ladder up to a trap hatch in the first-storey floor.
    first   - the removable first storey, jettied 2 mm out over the street on joist-end corbels:
              timber framing with plaster panels on a floor slab with a locating lip, a canted
              oriel bay window (leaded panes, 45-degree corbel under it, lead roof on top),
              shuttered windows, floorboards, a table and two stools, the trap hatch (curb, open
              lid) and a dresser with a plate rack.
    second  - the removable second storey, jettied another 2 mm; shuttered windows, floorboards,
              a bed, a chest, a washstand with basin and jug, and a wardrobe.
    roof    - the removable slate gable roof, gable to the street (timber gable with a shuttered
              window), a gabled dormer on each side slope and a chimney; lip into the second storey.

`capital_row_houses` (3x1, 76.2 x 25.4 mm) - seven prints:
    base    - a cobbled plate and the ground storeys of three narrow houses (party walls between),
              each with a raised floor, a hearth, a table with stools, a shelf of jars, a door leaf
              standing open inward and its own front: A dressed ashlar with an
              arched door and a window; B banded rustication with a square-headed door and a
              window; C ashlar with a door between two engaged columns under a coved entablature.
              Each door has a three-step stoop with railings, newel posts and ball finials.
              Pilaster strips divide the fronts; downpipes run up the back at the party walls.
    upper_a, upper_b, upper_c
            - the removable upper storeys (lip, floorboards, a bed, a chest, a side table with
              a candle, a stool), each a different height:
              A ashlar with two dressed windows, B smooth stucco with pedimented windows and a
              string course, C ashlar with an arcade of three round-arched windows; cornices;
              downpipes with hopper heads on A and C.
    roof_a  - crow-stepped front gable (ashlar steps, oculus) over a slate gable roof.
    roof_b  - plain stucco front gable with a round window and a ball finial, slate roof.
    roof_c  - side-gabled slate roof behind a balustraded parapet, with a gabled dormer; the
              stone gable end rises over roof B. Rooflines step: A 89 mm, B 80 mm, C 88 mm.
              Each roof carries a brick chimney above its house's hearth.

Frame: x across, y deep (front -Y), z up, mm; everything stays inside its footprint box."""
from manifold3d import Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_pick
from village.vkit import D, U, box, cyl, cyl_x, prism


def win(kind, u, z0, w, h, **kw):
    o = {"kind": kind, "u": u, "z0": z0, "w": w, "h": h}
    o.update(kw)
    return o


def shelf(x0, x1, yw, z, depth=2.0, side=+1):
    """Wall shelf on a 45-degree cleat; the wall face is y = yw, the shelf runs away from it toward
    -side*y (side=+1: wall behind at +y)."""
    s = side
    poly = [(yw + 0.3 * s, z - depth), (yw + 0.3 * s, z + 1.0), (yw - depth * s, z + 1.0), (yw - depth * s, z),
            (yw, z - depth)]
    return prism(poly, x0, x1)


def jar(x, y, z, r=1.0, h=2.4):
    return U([cyl(x, y, z - 0.01, r, h, config.seg(24)), cyl(x, y, z + h - 0.02, r * 0.6, 0.8, config.seg(16))])


def table(x, y, z, w, d, h):
    leg = fdm_pick(1.0, 1.2)
    parts = [box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z + h - 1.0, z + h)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            lx, ly = x + sx * (w / 2 - 0.9), y + sy * (d / 2 - 0.9)
            parts.append(box(lx - leg / 2, lx + leg / 2, ly - leg / 2, ly + leg / 2, z - 0.4, z + h - 0.99))
    return U(parts)


def stool(x, y, z, h=4.5):
    return U([cyl(x, y, z + h - 1.0, 1.6, 1.0, config.seg(24)), cyl(x, y, z - 0.4, 0.9, h - 0.6, config.seg(16)), cyl(x, y, z - 0.4, 1.3, 1.4, config.seg(24))])


def bed(x0, x1, y0, y1, z):
    """Box bed with a headboard at y1 and a pillow."""
    parts = [box(x0, x1, y0, y1, z - 0.4, z + 3.0),
             box(x0, x1, y1 - 1.2, y1, z - 0.4, z + 6.0),
             box(x0 + 0.8, x1 - 0.8, y1 - 4.2, y1 - 1.2, z + 2.9, z + 3.9)]
    xm = (x0 + x1) / 2
    blanket = box(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 4.6, z + 2.9, z + 3.5)
    return U(parts + [blanket, box(xm - 0.3, xm + 0.3, y0 - 0.01, y0 + 0.4, z, z + 3.0)])


def chest(x0, x1, y0, y1, z, h=4.0):
    lid = Manifold.batch_hull([box(x0, x1, y0, y1, z + h - 0.01, z + h), box(x0 + 0.6, x1 - 0.6, y0, y1, z + h + 0.8, z + h + 0.81)])
    band = fdm_pick(0.8, 1.0)
    straps = [box(x - band / 2, x + band / 2, y0 - 0.3, y1 + 0.3, z, z + h) for x in (x0 + 1.4, x1 - 1.4)]
    return U([box(x0, x1, y0, y1, z - 0.4, z + h), lid] + straps)


def hearth(x, yw, z, side=+1):
    """Fireplace against a wall at y = yw (side=+1: wall behind at +y): breast, mantel, firebox."""
    s = side
    ya, yb = sorted((yw + 0.3 * s, yw - 2.4 * s))
    body = box(x - 4.0, x + 4.0, ya, yb, z - 0.4, z + 9.0)
    fire = box(x - 2.4, x + 2.4, ya - 1, yb + 1, z - 0.3, z + 5.0)
    fire = D(fire, [box(x - 3, x + 3, *sorted((yw + 0.31 * s, yw - 1.0 * s)), z - 1, z + 6)])
    ma, mb = sorted((yw + 0.3 * s, yw - 3.0 * s))
    mantel = box(x - 4.8, x + 4.8, ma, mb, z + 9.0, z + 10.0)
    corb = [prism([(yw, z + 9.0 - 0.6), (yw, z + 9.01), (yw - 0.6 * s, z + 9.01)], x + dx - 0.6, x + dx + 0.6)
            for dx in (-4.2, 4.2)]
    logs = [cyl_x(yw - 1.2 * s, z + 0.8, 0.6, x - 1.6, x + 1.6)]
    return U([D(body, [fire]), mantel] + corb + logs)


def townhouse():
    """Grand Townhouse (#214), 2x2. See the module docstring."""
    return rustmodel.pieces("capital_townhouse")


townhouse.open_view = (("second", "roof"), ("first", "second", "roof"))   # first storey and shop (the sheet holds two pairs)
townhouse.open_el = 60.0


def row_houses():
    """Row-House Terrace (#215), 3x1. See the module docstring."""
    return rustmodel.pieces("capital_row_houses")


row_houses.open_view = (("roof_a", "roof_b", "roof_c"),
                        ("upper_a", "upper_b", "upper_c", "roof_a", "roof_b", "roof_c"))
row_houses.open_el = 60.0

CAPITAL_HOUSES = {
    "capital_townhouse": ("Grand Townhouse", (2, 2), townhouse),
    "capital_row_houses": ("Row-House Terrace", (3, 1), row_houses),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_houses.py",
#  "items": [
#   {"id": "village:capital_row_houses", "name": "Row-House Terrace", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/capital_row_houses.jpg", "function": "row_houses",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_townhouse", "name": "Grand Townhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_townhouse.jpg", "function": "townhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
