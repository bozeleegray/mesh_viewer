"""Village terrain props (#76): 1 x 1 square each, on a thin bevelled plate.
Organic props (haystack, tree, campfire, dry-stone wall, rocks) are SDF-modelled; the rest are CSG."""
from detailkit import rustmodel

# ------------------------------------------------------------------ barrels
def barrels():
    """Barrels (1x1): a dwarf has hacked the lid off a barrel of ale, leaned in to fill a tankard and fallen in head first.
    The seat of the patched trousers fills the mouth of the barrel, two hobnailed boots kick the air, and one hand holds
    the full tankard up over the rim. A second barrel lies on chocks; its tap drips into the mouth of a rat that lies on
    its back. The third is a table for the dwarf's horned helmet and a candle. On the ground the split lid with the axe in
    it, spare staves and a hoop. One piece."""
    return rustmodel.pieces("barrels")


# ------------------------------------------------------------------ crates
def crates():
    """Crate Stack (1x1): a dragon's egg was shipped in the top crate and has hatched on the way. The wyrmling looks out
    with the lid still on its head, two small wings half folded, its claws hooked over the rim and its tail down the side.
    The lower half of the eggshell lies on the crate next to it, a coil of rope on the small crate, and the crowbar that was
    not needed leans against the stack. FDM builds have two claws to a paw instead of three, no nostrils, slit pupils or
    nail heads. One piece."""
    return rustmodel.pieces("crates")


# ------------------------------------------------------------------ hand cart
def cart():
    """Hand Cart (1x1): the butcher's cart, taken over by the pigs. The sow sits in it in the butcher's straw hat, the price
    still round her neck, her feet up on the front board. She eats the apple meant for her own roast and holds a carrot on a
    stick before the piglet that pulls between the shafts. A second piglet trots off with the cleaver, a third one is getting
    out of its sack. The tailboard carries the butcher's sign, a pig with the cuts marked on it; the butcher himself has left
    a clog. FDM builds have no nostrils on the piglets, no lettering on the price tag, no cuts on the sign, no joints in the
    wheel rims and no tracks. One piece."""
    return rustmodel.pieces("cart")


# ------------------------------------------------------------------ haystack
def haystack():
    """Haystack (1x1): a goblin has stolen a hen and hides in the hay. Its head looks out from under the cap of the stack,
    one hand holds the hen's beak shut, and its feet stick out at the bottom. The farmer's fork has just missed its ear.
    The hen's chick has followed the trail of feathers from the nest and calls; the goblin lays a finger on its lips. The
    stack is built round a pole, its combed cap held down by ropes with stones; behind it a rake and a jug. One piece."""
    return rustmodel.pieces("haystack")


# ------------------------------------------------------------------ fence and dry-stone wall segments
def fence():
    """Fence Segment (1x1): a kobold has stolen an egg from a goose nest and got no farther than the middle post. It balances
    there on one foot and screams; the gander, wings raised, has it by the tail, and the goose hisses up at it. The egg is
    held out of reach, but it is hatching: the gosling looks out at the first face it sees. In front another gosling drags
    off the empty sack by its cord, behind the fence are the robbed nest with two eggs and two more goslings. One rail is
    broken and tied together. The end posts and the ends of the rails are where they were, so segments line up. FDM builds
    have fewer wing feathers, less straw, no pegs in the rails, no tongue in the goose's bill and no nostrils, frill or belly
    scutes on the kobold. One piece."""
    return rustmodel.pieces("fence")


def stone_wall():
    """Dry-Stone Wall Segment (1x1): the wall has a sheep creep, a low hole under a lintel, and a ewe in full fleece is stuck
    in it. In front she chews a thistle, not worried. Behind the wall a lamb pushes with its head; the other lamb has simply
    climbed over, stands on the coping and eats the shepherd's hat. The stoat that lives in the wall stands next to it, paws
    on its hips: the ewe blocks its front door. The shepherd has taken one coping stone off and gone for help; the crook
    leans against the wall. On the back a snail goes over the top. The wall runs to both edges at the same thickness, and
    only the middle of the plate is wider, so segments line up. FDM builds have larger stones and curls, no clefts in the
    hooves, no nostrils, no brows on the stoat and no horns or whorl on the snail. One piece."""
    return rustmodel.pieces("stone_wall")


# ------------------------------------------------------------------ tree
def tree():
    """Tree (1x1): a knight has climbed up to rescue a cat and is stuck. The ladder has fallen, one rung broken, and the
    knight clings to the trunk with arms and legs, eyes wide, and calls for help. A hound with its forepaws on the trunk
    has torn the end off the cloak. The cat came down long ago, as its claw marks in the bark show: it sits on the knight's
    helmet and washes a paw. An owl on a dead branch has been woken by the noise. Furrowed bark, six roots, bracket fungi,
    and a crown of overlapping leaves. FDM builds have larger leaves, two fingers to a hand instead of three, no claw marks,
    no pupils, no lames on the feet and no breathing holes in the helmet. One piece."""
    return rustmodel.pieces("tree")


# ------------------------------------------------------------------ campfire
def campfire():
    """Campfire (1x1): the night watch has fallen asleep, and a vixen has taken over the cooking. The dwarf snores on a seat
    log in a blanket, the helmet down to the nose and the hands folded on the beard. On the other log the vixen turns the
    spit with one paw on the guard: it is the dwarf's own sword, with a goose on it. One cub waits with a tin plate in its
    mouth, the other one is head first in the cooking pot. By the dwarf the empty scabbard and a jug, at the back a stack of
    firewood. FDM builds have two fingers to a hand instead of four, no rivets on the helmet, no wire on the grip, a closed
    scabbard, no hollows in the ears and no rings on the sawn logs. One piece."""
    return rustmodel.pieces("campfire")


# ------------------------------------------------------------------ chest
def chest():
    """Treasure Chest (1x1): a rat has moved into the open chest and made itself king of it. It sits on the gold in front of
    the thrown-back lid, a crown over one ear, a goblet raised and one paw on a coin with a rat's head; its tail hangs over
    the rim beside the lock. A guard with a thimble for a helmet, a needle for a spear and a coin for a shield keeps watch in
    front, and a subject bows over the cheese it has brought. The thief has gone: half the pick is still in the lock, the
    bag stands full beside the chest. In the hoard a dagger, a cut stone and a string of pearls. FDM builds have two toes to
    a foot instead of three, a crown with four points, plain coins, no fur, no rivets and no dimples in the thimble. One
    piece."""
    return rustmodel.pieces("chest")


# ------------------------------------------------------------------ gravestones
def gravestones():
    """Gravestones (1x1): the grave in front of the large headstone opens from below. A skeleton has its skull, its ribs and
    both arms out of the broken earth: one hand pushes against the ground, the other one reaches up. The sexton is gone; his
    spade still stands in the ground and his hat lies in front. A crow on the stone cross looks down and caws. The large
    headstone carries a winged skull and worn lettering, and has lost a shoulder; the small one leans over a quiet grave with
    a bunch of flowers on it. FDM builds have two pairs of ribs instead of three, one bone in each forearm, no teeth, and
    coarser lettering. One piece."""
    return rustmodel.pieces("gravestones")


# ------------------------------------------------------------------ signpost
def signpost():
    """Signpost (1x1): a halfling is lost at the crossroads. He studies his map with worried brows and holds it upside down:
    the castle on it is the right way up only for the viewer. His own bare footprints already run round the post twice. Two
    crows on the signpost show him the way, each with a wing in the opposite direction, and shout at each other. A snail with
    a bundle on a stick overtakes him. The boards are carved with a tankard, a crown and a skull for those who cannot read;
    his pack with bedroll and frying pan and his stick lean at the foot of the post. FDM builds have two toes to a foot
    instead of four, no toes in the footprints, a simpler map, no pupils, no buttons and no grain on the boards. One piece."""
    return rustmodel.pieces("signpost")


# ------------------------------------------------------------------ rocks
def rocks():
    """Rocks (1x1): a gnome prospector has driven his pick into the wrong boulder. It is alive and has woken up: cheek on its
    fist, heavy lids, it looks up at the pick in its forehead. The gnome leans back on the haft, one boot against the stone
    and his eyes squeezed shut, and has not noticed that he stands in an open hand whose fingers begin to close. A marmot on
    top covers its eyes. Behind it the flag of his claim on a small cairn, in front his lantern and his sack, in which two
    samples are awake as well. The other rocks are only rocks. FDM builds have two fingers to the gnome's hands instead of
    three, no cracks round the pick, no lids and no gaps between the teeth in the gnome's face, no front teeth on the marmot
    and no pupils on the samples. One piece."""
    return rustmodel.pieces("rocks")


PROPS = {
    "barrels": ("Barrels", (1, 1), barrels),
    "crates": ("Crate Stack", (1, 1), crates),
    "cart": ("Hand Cart", (1, 1), cart),
    "haystack": ("Haystack", (1, 1), haystack),
    "fence": ("Fence Segment", (1, 1), fence),
    "stone_wall": ("Dry-Stone Wall Segment", (1, 1), stone_wall),
    "tree": ("Tree", (1, 1), tree),
    "campfire": ("Campfire", (1, 1), campfire),
    "chest": ("Treasure Chest", (1, 1), chest),
    "gravestones": ("Gravestones", (1, 1), gravestones),
    "signpost": ("Signpost", (1, 1), signpost),
    "rocks": ("Rocks", (1, 1), rocks),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/props.py",
#  "items": [
#   {"id": "village:barrels", "name": "Barrels", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "barrels",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:campfire", "name": "Campfire", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "campfire",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:cart", "name": "Hand Cart", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "cart",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:chest", "name": "Treasure Chest", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "chest",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:crates", "name": "Crate Stack", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "crates",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:fence", "name": "Fence Segment", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "fence",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:gravestones", "name": "Gravestones", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "gravestones",
#    "tags": {
#     "environment": ["tomb"]}},
#   {"id": "village:haystack", "name": "Haystack", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "haystack",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:rocks", "name": "Rocks", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "rocks",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:signpost", "name": "Signpost", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "signpost",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:stone_wall", "name": "Dry-Stone Wall Segment", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "stone_wall",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:tree", "name": "Tree", "kind": "prop", "grid_w": 1, "grid_h": 1, "function": "tree",
#    "tags": {
#     "environment": ["forest"]}}
#  ]}
# ///
