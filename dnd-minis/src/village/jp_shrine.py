"""Japan-Inspired Village (#230): Shrine (#233, `jp_shrine`, 2x3).

A small shrine compound on a raked-gravel plate. At the front stands the worship hall: a
timber-framed white-plaster hall on a dressed-stone plinth, wider than deep, under a removable
round-tile hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof, #136). A
plank veranda runs across its front under a board porch roof on two posts; on the veranda sits a
slatted offering box, and from the porch beam hangs a round bell with a thick twisted bell rope
that falls to the deck in front of the box. The wide front opening has two lattice screens slid
aside; inside are floorboards, an offering table with three stands of offerings and a drum on a
stand. Behind it, on a stone platform, the inner sanctuary stands on a raised floor carried on a
grid of posts, ringed by a railed veranda and reached by a straight stair. Its plank walls have
double doors standing open onto an altar dais with a small closed shrine cabinet, a round mirror
on a stand and two branch vases. The sanctuary's removable straight thatch gable roof carries
crossed ridge timbers rising past the ridge at both gables and five round billets laid across
the ridge. A pair of stone lanterns flanks the sanctuary platform. Three pieces: walls (plate,
both buildings, interiors), hall_roof and sanctuary_roof. Original design; not a copy of a
specific building."""
from detailkit import rustmodel


def jp_shrine():
    return rustmodel.pieces("jp_shrine")


jp_shrine.open_view = (("hall_roof", "sanctuary_roof"),)

JP_SHRINE = {
    "jp_shrine": ("Shrine", (2, 3), jp_shrine),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_shrine.py",
#  "items": [
#   {"id": "village:jp_shrine", "name": "Shrine", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_shrine.jpg", "function": "jp_shrine",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
