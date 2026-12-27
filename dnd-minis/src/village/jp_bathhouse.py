"""Japan-Inspired Village (#230): Bathhouse (#240, `jp_bathhouse`, 3x2).

A timber-and-plaster bathing hall with an outdoor hot-spring pool. The hall stands on the left of a
packed-earth plate under a removable round-tile hip-and-gable roof with lifted corners (curved roof
kit, village_hip::hip_roof, #136). Its front entrance is hung with a two-panel split curtain
(`jp_shop._curtain`); a plank door slid open on the right face leads out over a duckboard walk to
the pool. Inside: a plank floor with a drain channel, a large hooped wooden tub of steaming water
(plank grooves, two iron hoops, a rim board and a step), low stools, buckets, a water trough with a
bamboo spout, and a changing corner with a shelf of baskets and a bench. Outside: an irregular
hot-spring pool sunk into the plate, edged with weathered rocks, a water spout of stacked stones and
ripples, enclosed by a bamboo fence (close-set canes on posts with two binding rails) on the three
outer sides, with an opening at the front.
Detail pass (#568): node rings on the canes, a roofed lintel over the yard opening and a bamboo privacy
screen inside it; varied edging rocks with a few boulders and moss patches; steam wisps and more ripple
rings on the water; a bamboo pipe on a post at the spout; a pent roof on brackets over the side
door; a stone pedestal lantern in the yard. Two pieces: walls (plate, pool, fence, hall and interior)
and roof. Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_bathhouse():
    return rustmodel.pieces("jp_bathhouse")


jp_bathhouse.open_view = (("roof",),)

JP_BATHHOUSE = {
    "jp_bathhouse": ("Bathhouse", (3, 2), jp_bathhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_bathhouse.py",
#  "items": [
#   {"id": "village:jp_bathhouse", "name": "Bathhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_bathhouse.jpg", "function": "jp_bathhouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
