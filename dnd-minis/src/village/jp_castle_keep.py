"""Japan-Inspired Village (#230): Castle Keep (#237, `jp_castle_keep`, 3x3).

A three-storey castle keep on a battered stone base in a raked-gravel square. The base is a
truncated pyramid of stepped stone courses with staggered vertical joints; a stair is cut into its
front up to the keep door. Each storey is a white plaster shell with a dark board band at its foot,
square, round and triangular loopholes, and barred windows on the upper storeys; the ground storey
has projecting stone-drop bays at the front corners (45-degree undersides with a drop slot in the
floor of each). The pieces stack like the pagoda's: each tier is a round-tile hip roof with lifted
corners (curved roof kit, village_hip::hip_roof, #136) carrying a triangular front gable with board
grooves, plus the storey standing on it, and drops onto the storey below on the roof's locating lip.
The top roof is a round-tile hip-and-gable roof whose ridge ends carry curling scroll ornaments
(an original design: a rising wave-scroll on a block, ending in a bead). Inside: floorboards,
a stair block and weapon racks on the ground floor, chests and a table above. Four pieces: base
(plate, stone base and ground storey), tier1, tier2 and top. Original design; not a copy of a
specific building.

Detail pass (#575): concave battered base with V-cut irregular joints, side gables on tier1, a cusped
(bell) front gable on tier2, larger ridge ornaments with scales and a fin row, plank shutters on the
upper windows, an outer gallery round the top storey, and a low outer wall with a gateway."""
from detailkit import rustmodel


def jp_castle_keep():
    return rustmodel.pieces("jp_castle_keep")


jp_castle_keep.open_view = (("top",), ("top", "tier2"), ("top", "tier2", "tier1"))

JP_CASTLE_KEEP = {
    "jp_castle_keep": ("Castle Keep", (3, 3), jp_castle_keep),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_castle_keep.py",
#  "items": [
#   {"id": "village:jp_castle_keep", "name": "Castle Keep", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_castle_keep.jpg", "function": "jp_castle_keep",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
