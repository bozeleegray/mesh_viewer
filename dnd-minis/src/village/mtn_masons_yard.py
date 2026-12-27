"""Mountain Stone Town (#167): Stonemason's Yard (`mtn_masons_yard`, #178).

A quarry yard with a lifting crane, 2x2 squares. Two prints:

    yard       - gravel yard plate carrying everything fixed: a timber jib crane (mast on a
                 cross-foot with raking struts, a boom pivoted at the mast foot, topping and hoist
                 ropes) lifting a dressed block in iron tongs off a sledge; the treadwheel that
                 winds it (two spoked rims joined by tread slats, on A-frame trestles, with a rope
                 drum on the axle); a stack of cut ashlar blocks with mason's marks and a block
                 being split with iron wedges; a half-dressed statue on a stone banker (carved
                 robed figure above, still rough quarry block below, chisel marks and chips); a
                 dry-stone lean-to tool shed in the back-west corner (bench with mallet, chisels
                 and square, frame saw, grindstone, water bucket); a rubble pile of broken stone
                 against a low dry-stone boundary wall
    shed_roof  - the lean-to's removable 45-degree mono-pitch slate roof, located by two sloped
                 rails inside the shed's side walls

Frame: front = -Y, x along the front, z up. Everything stays inside the 50.8 mm footprint.
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def masons_yard():
    """Stonemason's Yard (#178), 2x2. See the module docstring."""
    return rustmodel.pieces("mtn_masons_yard")


masons_yard.open_view = (("shed_roof",),)

MTN_MASONS_YARD = {
    "mtn_masons_yard": ("Stonemason's Yard", (2, 2), masons_yard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_masons_yard.py",
#  "items": [
#   {"id": "village:mtn_masons_yard", "name": "Stonemason's Yard", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_masons_yard.jpg", "function": "masons_yard",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
