"""Japan-Inspired Village (#230): Merchant Townhouse (#232, `jp_townhouse`, 1x3).

A narrow, deep town house filling a 1x3 strip, street to the front (-Y). Three parts in a row on one
packed-earth plate:

* Shop block at the street (21 x 21 mm, two storeys). Ground storey: timber frame with white plaster
  panels on a stone plinth; the right of the street front is a full-height wooden lattice of close
  vertical slats on a plank sill, the left is the entrance with a two-panel split curtain and a
  lattice transom; a small tiled pent roof runs across the front between the storeys and a sign
  board hangs beside the door. Inside: an earth-floor passage down the left side running from the
  street door to the back, and on the right a raised plank shop floor with a low counter, an abacus,
  a cash box, bolts of cloth and jars by the lattice, and a chest staircase (stepped drawers with
  pulls) climbing along the right wall. Upper storey (removable, low): plaster with a slatted
  plaster window on the street, a lattice window to the courtyard, floorboards, a hatch over the
  stair and two bedding rolls. Roof (removable): round-tile hip-and-gable (`village_hip::hip_roof`).
* Inner courtyard (14 x 21 mm) between tall plastered garden walls with tile copings: raked gravel,
  a stepping-stone path from the passage to the back, a stone lantern, a water basin, a small
  cloud-pruned tree and a shoe stone at the veranda.
* Living block at the back (21 x 29.6 mm, one storey): the earth passage continues down the left
  side to a kitchen stove, a water jar and a rear door; on the right, a raised tatami floor of two
  rooms divided by a partition with a lattice transom and a wide opening. The courtyard face opens
  across a plank veranda with two lattice screens slid aside. Front room: low table, cushions,
  brazier. Back room: alcove with a hanging scroll and vase, and a clothes chest. Roof (removable):
  round-tile hip-and-gable with the ridge running front to back.
* Rear yard: a well with a curb, posts, crossbeam, pulley and bucket, and a wash tub.

Four pieces: walls (plate, both ground storeys, courtyard and yard), upper, front_roof, back_roof.
Original design inspired by traditional town houses; not a copy of a specific building."""
from detailkit import rustmodel


def jp_townhouse():
    return rustmodel.pieces("jp_townhouse")


jp_townhouse.open_view = (("front_roof", "back_roof"), ("front_roof", "back_roof", "upper"))
jp_townhouse.open_el = 68.0

JP_TOWNHOUSE = {
    "jp_townhouse": ("Merchant Townhouse", (1, 3), jp_townhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_townhouse.py",
#  "items": [
#   {"id": "village:jp_townhouse", "name": "Merchant Townhouse", "kind": "building", "grid_w": 1, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_townhouse.jpg", "function": "jp_townhouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
