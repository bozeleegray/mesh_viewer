"""Steppe Nomad Camp (#162), batch 4: the horn-bow maker's tent, the field forge and the mare's milk
dairy and the felt-making yard, built on the set kit (dnd-models/src/kits/steppe_camp.rs).

  steppe_bowyer       Horn-Bow Maker (#177, 2x2): a felt tent set back in one corner; inside, two bows
                      lashed onto curved wooden forms, a glue pot with a brush on a hearth, a stock
                      rack with wood staves, horns and hanks of sinew, and two finished bows on the
                      wall; outside, a coiled straw target with arrows, a stack of split staves, a
                      hewing stump with an adze and a heap of horns. A yak has come to get its horns back:
                      one is tied on again with sinew; the bowyer kneels behind the target with the other
                      behind his back. Pieces: base, roof.
  steppe_field_forge  Field Forge (#178, 2x1): a clay hearth with a pair of skin bellows, an anvil on a
                      stump, lamellar armor and a helmet on a stand, a quenching tub, charcoal and two
                      spears, inside a felt wind screen on poles. A dragon has hatched in the coals and
                      holds on to the smith's beard; a second egg opens in the charcoal basket. One piece.
  steppe_dairy_tent   Mare's Milk Dairy (#179, 2x2): a felt tent with curd-drying boards on its roof;
                      inside, a leather milk skin with a paddle hung in a frame, a churn, jars, a ladle
                      rack, a low table and a cauldron on the hearth; outside, a milking stand with a
                      stool and a bucket, a foal line and two storage jars. Pieces: base, roof.
  steppe_felt_yard    Felt-Making Yard (#180, 2x2): fleece laid out on a reed mat with two beating sticks and a
                      sprinkling jug; a felt roll lashed round its pole, drag ropes run out to a toggle bar;
                      a cauldron of dye over a fire with a felt half lifted out, two cold dye pots; a stack
                      of finished felts with a cloud scroll; a patterned felt drying on a frame. The felter lies
                      rolled up in his own felt, half his head shorn; a shorn ewe rolls him along, the shorn
                      ram lies on the stack in his hat, a lamb sleeps in the fleece. One piece.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def bowyer():
    """Horn-Bow Maker (2x2): a yak wants its horns back, the bowyer hides behind his target. Base and roof."""
    return rustmodel.pieces("steppe_bowyer")


def field_forge():
    """Field Forge (2x1): a dragon has hatched in the coals and has the smith by the beard. One piece."""
    return rustmodel.pieces("steppe_field_forge")


def dairy_tent():
    return rustmodel.pieces("steppe_dairy_tent")


# ================================================================== #180 Felt-Making Yard
def felt_yard():
    """Felt-Making Yard (2x2): the sheep have rolled the felter up in his own felt. One piece."""
    return rustmodel.pieces("steppe_felt_yard")


STEPPE_CRAFTS = {
    "steppe_felt_yard": ("Felt-Making Yard", (2, 2), felt_yard),
    "steppe_bowyer": ("Horn-Bow Maker", (2, 2), bowyer),
    "steppe_field_forge": ("Field Forge", (2, 1), field_forge),
    "steppe_dairy_tent": ("Mare's Milk Dairy", (2, 2), dairy_tent),
}

bowyer.open_view = dairy_tent.open_view = (("roof",),)
field_forge.open_view = felt_yard.open_view = ((),)
bowyer.open_el = dairy_tent.open_el = 74.0
field_forge.open_el = 45.0
felt_yard.open_el = 50.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_crafts.py",
#  "items": [
#   {"id": "village:steppe_bowyer", "name": "Horn-Bow Maker", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "bowyer",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_dairy_tent", "name": "Mare's Milk Dairy", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "dairy_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_felt_yard", "name": "Felt-Making Yard", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "felt_yard",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_field_forge", "name": "Field Forge", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "field_forge",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
