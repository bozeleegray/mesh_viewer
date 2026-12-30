"""Japan-Inspired Village (#230): Teahouse (#238, `jp_teahouse`, 2x2).

A small timber-and-plaster teahouse set in the back right of its square, under a removable tiled
hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof, #136). Guests come up a
stepping-stone path through a raked-gravel garden, past a stone lantern, rinse at a low stone basin
fed by a bamboo spout, and crawl in through a low guest entrance under its own small pent roof. A
plank veranda runs along the front with a full-height sliding lattice screen (the doorway a Medium
mini fits through). Inside: a tatami floor with a sunken hearth and kettle, and a raised alcove with a
hanging scroll and a vase. An oni has come to tea: too big for the low entrance, it sits on the veranda
with a bowl far too small for it, its club put aside and its sandals off, as manners ask. The samurai who
was there first leaves through the low entrance on his hands and knees, a finger on his lips. Two pieces: walls (with base, garden and interior) and the roof.
Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_teahouse():
    return rustmodel.pieces("jp_teahouse")


jp_teahouse.open_view = (("roof",),)

JP_TEAHOUSE = {
    "jp_teahouse": ("Teahouse", (2, 2), jp_teahouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_teahouse.py",
#  "items": [
#   {"id": "village:jp_teahouse", "name": "Teahouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "jp_teahouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
