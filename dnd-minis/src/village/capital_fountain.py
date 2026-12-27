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
from detailkit import config, rustmodel
from detailkit.config import fdm_pick
from village.vkit import U, cyl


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


def fountain():
    return rustmodel.pieces("capital_fountain")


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
