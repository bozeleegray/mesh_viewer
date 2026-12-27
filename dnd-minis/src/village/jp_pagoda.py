"""Japan-Inspired Village (#230): Three-Storey Pagoda (#236, `jp_pagoda`, 2x2).

A tiered timber-and-plaster pagoda on a dressed-stone platform in a raked-gravel square. Each storey
is a square plaster-and-timber shell, smaller than the one below, under a wide round-tile hip roof
with lifted corners (curved roof kit, village_hip::hip_roof, #136). The pieces stack: each tier piece is
one roof plus the storey that stands on it, with a railed balcony round the storey's foot, and drops
onto the storey below on the roof's locating lip. A central pillar runs up through every storey; the
pillar top carries a peg that seats in a sleeve hanging under the roof above, so the tiers line up on
the pillar axis. The top roof carries a spire: a square plinth, an inverted bowl, seven rings on a
mast, a flame ornament and a jewel. Ground storey: plank double doors standing open on the front,
lattice windows on the other faces, floorboards and an offering dais round the pillar. Upper storeys:
lattice openings on all four faces and floorboards. Two stone lanterns flank the platform steps.
Four pieces: ground (plate, platform and ground storey), tier1, tier2 and top.
Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_pagoda():
    return rustmodel.pieces("jp_pagoda")


jp_pagoda.open_view = (("top",), ("top", "tier2"), ("top", "tier2", "tier1"))

JP_PAGODA = {
    "jp_pagoda": ("Three-Storey Pagoda", (2, 2), jp_pagoda),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_pagoda.py",
#  "items": [
#   {"id": "village:jp_pagoda", "name": "Three-Storey Pagoda", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_pagoda.jpg", "function": "jp_pagoda",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
