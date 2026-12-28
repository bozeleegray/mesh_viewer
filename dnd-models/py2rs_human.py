"""Draft of a Rust model for the figures that are posed people: `detailed.human` and the helpers of the undead and fiends.

`port.py draft` runs this and `py2rs.py` and keeps the draft with fewer TODOs. FN lists the shared helpers that Rust has, with
their parameters and types; add a line there when a helper is ported."""
import ast, io, re, sys, tokenize, os

KW = {"in", "as", "fn", "mod", "loop", "type", "move", "ref", "box", "use", "let", "mut", "match", "impl", "dyn", "where", "pub",
      "v", "add", "sub", "rot", "frame", "basis", "rod", "linspace", "interp", "cfg", "cuts"}
REQ = object()


def walk(n):
    """`ast.walk`, remembered on the node: the tree does not change, and the translator walks the same function thousands of times."""
    if not hasattr(n, "_walk"):
        n._walk = tuple(ast.walk(n))
    return n._walk


# name: (rust path, [(param, type, default)], return type, needs cfg)
F = lambda *a: list(a)
FN = {
    "torso_ops": ("pose::torso", F(("J", "J"), ("belly", "f", "0.0"), ("chest_mul", "f", "1.0")), "ops", 0),
    "arm_ops": ("pose::arm", F(("J", "J"), ("sx", "f"), ("sleeve", "f", "1.15"), ("bare_forearm", "b", "false")), "ops", 0),
    "leg_ops": ("pose::leg", F(("J", "J"), ("sx", "f"), ("trouser", "f", "1.08")), "ops", 0),
    "boot_ops": ("pose::boot_ops", F(("J", "J"), ("sx", "f"), ("cuff", "b", "true"), ("top", "f", "0.42"), ("ground", "f")), ("T", "ops", "ops"), 0),
    "head_ops": ("pose::head", F(("J", "J"), ("ears", "b", "true"), ("hair", "hair", "true"), ("jaw", "f", "1.0"), ("masked", "b", "false")), ("T", "ops", "ops", "P"), 1),
    "fist_ops": ("pose::fist", F(("c", "v"), ("axis", "v"), ("back", "v"), ("s", "f", "1.0"), ("rh", "skip", "")), ("T", "ops", "ops"), 1),
    "open_hand_ops": ("pose::open_hand", F(("c", "v"), ("fwd", "v"), ("palm", "v"), ("s", "f", "1.0"), ("spread", "f", "1.0")), "ops", 1),
    "surface_ring": ("pose::surface_ring", F(("f", "&"), ("center", "v"), ("axis", "v"), ("ref", "v"), ("r_tube", "skip"), ("n", "i", "36"), ("out", "f", "0.0"), ("t_max", "f", "12.0"), ("arc", "?", "None"), ("k", "skip", "")), ("L", "v"), 0),
    "add_strap": ("pose::add_strap", F(("f", "&mut"), ("pts", "&"), ("center", "v"), ("width", "f"), ("thick", "f"), ("closed", "b", "true"), ("k", "f", "0.12"), ("max_gap", "f", "2.5")), "()", 0),
    "add_ring": ("pose::add_ring", F(("f", "&mut"), ("pts", "&"), ("r", "f"), ("closed", "b", "true"), ("k", "f", "0.2")), "()", 0),
    "sleeve_folds": ("pose::sleeve_folds", F(("f", "&mut"), ("a", "v"), ("b", "v"), ("r", "f"), ("n", "i", "3"), ("s", "f", "1.0"), ("side", "v", "UP")), "()", 0),
    "grip_wrap": ("pose::grip_wrap", F(("f", "&mut"), ("c", "v"), ("axis", "v"), ("length", "f"), ("rh", "f"), ("turns", "f", "4.0"), ("s", "f", "1.0")), "()", 0),
    "two_bone": ("two_bone", F(("root", "v"), ("target", "v"), ("l1", "f"), ("l2", "f"), ("pole", "v")), ("T", "v", "v"), 0),
    "sword_ops": ("bones::sword", F(("tip", "v"), ("direction", "v"), ("blade_len", "f", "11.0"), ("spin", "f", "0.0")), "ops", 1),
    "skull_ops": ("parts::small_skull", F(("c", "v"), ("yaw", "f", "0.0"), ("pitch", "f", "0.0"), ("roll", "f", "0.0"), ("scale", "f", "1.0"), ("jaw", "b", "false"), ("decay_seed", "opt", "None")), "ops", 1),
    "bone_ops": ("bones::bone", F(("a", "v"), ("b", "v"), ("r", "f", "0.45"), ("knob", "f", "0.85")), "ops", 1),
    "rib_ops": ("bones::rib", F(("c", "v"), ("R", "m"), ("radius", "f"), ("a0", "f"), ("a1", "f"), ("r", "f", "0.35"), ("n", "skip", "")), "ops", 1),
    "_bolt": ("props::bolt", F(("pts", "&"), ("ws", "&"), ("flat", "v"), ("thick", "f", "0.62"), ("flare", "", "[1.0, 1.0]")), "prim", 1),
    "_boat": ("sea::boat", F(("c", "v"), ("M", "m"), ("L", "f", "7.4")), "ops", 1),
    "bezier_tube_ops": ("bones::bezier_tube", F(("p0", "v"), ("p1", "v"), ("p2", "v"), ("r0", "f"), ("r1", "f"), ("n", "i", "12"), ("k", "f", "0.05")), "ops", 0),
    "_hand": ("claws::hand", F(("ops", "&mut"), ("wrist", "v"), ("fwd", "v"), ("palm_n", "v"), ("s", "f", "1.0"), ("spread", "f", "12.0"), ("curl", "f", "22.0"), ("talon", "f", "1.0"), ("thumb_curl", "f", "18.0")), "()", 1),
    "eagle_head_ops": ("griffon::eagle_head_ops", F(("c", "v"), ("R", "m")), "ops", 1),
    "talon_ops": ("griffon::talon_ops", F(("c", "v"), ("fwd", "v"), ("raised", "b")), "ops", 1),
    "feather_wing_ops": ("griffon::feather_wing_ops", F(("sx", "f"), ("sh", "v")), "ops", 1),
    "LockFur": ("LockFur::new", F(("caps", ""), ("flow", "v"), ("width", "f"), ("length", "f"), ("amp", "f"), ("seed", "u")), "prim", 1),
    "FurRegion": ("FurRegion::new", F(("caps", "&"), ("flow", "v"), ("cell", "f"), ("stretch", "f"), ("amp", "f"), ("seed", "u")), "prim", 0),
    "fur_pass": ("fur_pass", F(("f", "&mut"), ("regions", "&"), ("rest", "&"), ("quiet", "&", "&[]"), ("band", "f", "0.9")), "()", 0),
    "spline": ("spline", F(("pts", "&"), ("n_per", "i", "6")), ("L", "v"), 0),
    "polyline": ("polyline", F(("pts", "&"),), "curve", 0),
    "frame": ("frame", F(("direction", "v"), ("up", "v", "UP")), ("T", "v", "v", "v"), 0),
    "frame_matrix": ("place::frame", F(("direction", "v"), ("up", "v", "UP")), "m", 0),  # made by `norm`
    "rot_matrix": ("rot", F(("rx", "f", "0.0"), ("ry", "f", "0.0"), ("rz", "f", "0.0")), "m", 0),
    "_basis": ("basis", F(("a", "v"), ("b", "v")), "m", 0),
    "crust_fn": ("crust", F(("seed", "u"), ("amp", "f", "0.12"), ("crack", "f", "0.14"), ("cell", "f", "1.1")), "crust", 0),
    "_smoothstep": ("smoothstep", F(("a", "f"), ("b", "f"), ("x", "f")), "f", 0),
    "smin": ("smin", F(("a", "f"), ("b", "f"), ("k", "f")), "f", 0),
    "smax": ("smax", F(("a", "f"), ("b", "f"), ("k", "f")), "f", 0),
    "_frame_z": ("fiend::frame_z", F(("z", "v"),), "m", 0),
    "_cubic": ("fiend::cubic", F(("c", "&"), ("t", "f")), "v", 0),
    "_tube": ("fiend::tube", F(("ops", "&mut"), ("pts", "&"), ("r0", "f"), ("r1", "f"), ("k", "f", "0.15"), ("rmin", "f", "0.3")), "()", 0),
    "lick": ("fiend::lick", F(("ops", "&mut"), ("p0", "v"), ("d0", "v"), ("length", "f"), ("r0", "f"), ("rng", "&mut"), ("curl", "v", "v(0.0, 1.0, 0.3)"), ("fork", "b", "true"), ("n", "i", "9")), "()", 1),
    "_perp": ("PERP", F(("v", "v"), ("e", "v")), "v", 0),
    "rot_axis": ("claws::rot_axis", F(("v", "v"), ("ax", "v"), ("deg", "f")), "v", 0),
    "catmull": ("catmull", F(("pts", "&"), ("n_per", "i")), ("L", "v"), 0),
    "_digit": ("claws::digit", F(("ops", "&mut"), ("base", "v"), ("d", "v"), ("curl_ax", "v"), ("lens", "&"), ("r", "f"), ("curl", "f"), ("talon", "f"), ("t_curl", "f", "40.0"), ("dorsal", "v")), "()", 1),
    "_bend_out": ("ghoul::bend_out", F(("a", "v"), ("j", "v"), ("b", "v")), "v", 0),
    "_Seg": ("ghoul::seg", F(("a", "v"), ("b", "v"), ("front", "v"), ("prof", "&4"), ("rmin", "opt", "None")), "prim", 1),
    "_chain": ("ghoul::chain", F(("ops", "&mut"), ("pts", "&"), ("r0", "f"), ("r1", "f"), ("k", "f", "0.08")), "()", 0),
    "_flap": ("ghoul::flap", F(("top", "v"), ("s", "v"), ("n", "v"), ("size", ""), ("t", "f"), ("folds", ""), ("seed", ""), ("hang", "")), "prim", 0),
    "_headstone_sdf": ("ghoul::headstone", F(("c", "v"), ("R", "m"), ("w", "f"), ("t", "f"), ("hgt", "f")), "prim", 0),
    "_sturdy": ("ghoul::sturdy", F(("ops", "&mut"), ("rmin", "f")), "()", 0),
    "_left_hand": ("ghoul::left_hand", F(("ops", "&mut"), ("wrist", "v"), ("fwd", "v"), ("palm_n", "v"), ("s", "f", "1.0"), ("spread", "f", "12.0"), ("curl", "f", "22.0"), ("talon", "f", "1.0"), ("thumb_curl", "f", "18.0")), "()", 1),
    "_arm": ("ghoul::arm", F(("ops", "&mut"), ("s0", "v"), ("e", "v"), ("w", "v"), ("skin", "?"), ("lat_ref", "v"), ("s", "f", "1.0")), "()", 1),
    "bare_foot_ops": ("human::bare_foot_ops", F(("an", "v"), ("fwd", "v"), ("ground", "f"), ("s", "f", "1.0"), ("toe_spread", "f", "1.0")), ("T", "ops", "ops"), 1),
    "muscle": ("loft::muscle", F(("a", "v"), ("b", "v"), ("ra", "f"), ("rb", "f"), ("k0", "f", "0.5")), "prim", 0),
    "cord": ("loft::cord", F(("pts", "&"), ("rs", "&")), "prim", 0),
    "_wing": ("fiend::bone_wing", F(("sx", "f"), ("root", "v"), ("rng", "&mut"), ("t_mem", "f"), ("torn", "b", "true")), ("T", "ops", ("L", ("T", "v", "f"))), 1),
    "_frame": ("fiend::frame_to", F(("ax", "v"), ("v", "v")), "m", 0),
    "_foot": ("fiend::troll_foot", F(("ops", "&mut"), ("an", "v"), ("fwd", "v"), ("s", "f")), "()", 1),
    "notch_and_rust_ops": ("fiend::notch_and_rust", F(("tip", "v"), ("direction", "v"), ("blade_len", "f"), ("seed", "u"), ("spin", "f", "0.0"), ("n_notch", "i", "5"), ("n_pit", "i", "8")), "ops", 1),
    "wrap_ops": ("fiend::wrap", F(("path", "&"), ("radii", "&"), ("rng", "&mut"), ("side", "v", "v(1.0, 0.0, 0.0)"), ("w", "f", "0.8"), ("step", "f", "0.62"), ("lift", "f", "0.2"), ("tilt_deg", "f", "13.0"), ("t0", "f", "0.0"), ("t1", "f", "1.0")), "ops", 1),
}
GHOUL = {
    "_foot": ("ghoul::foot", F(("ops", "&mut"), ("ankle", "v"), ("ball", "v"), ("fwd", "v"), ("T", "f"), ("s_side", "f")), "()", 1),
    "_frame": ("ghoul::frame", F(("z", "v"), ("y_hint", "v")), "m", 0),
    "_head": ("ghoul::head", F(("hc", "v"), ("hf", "v"), ("hu", "v"), ("skin", "?")), ("T", "ops", "ops", "ops"), 1),
}
ROBED = {
    "arm": ("robed::arm", F(("f", "&mut"), ("sh", "v"), ("el", "v"), ("wr", "v"), ("s", "f", "1.0")), "()", 0),
    "seam": ("robed::seam", F(("f", "&mut"), ("pts", "&"), ("r", "f"), ("k", "f", "0.08"), ("lift", "f", "0.0"), ("n", "i", "6")), "()", 0),
    "open_end": ("robed::open_end", F(("f", "&mut"), ("p", "v"), ("d", "v"), ("r", "f"), ("depth", "f", "1.1"), ("rag", "f", "0.55"), ("seed", "f", "0.0"), ("wall", "f", "0.0")), "()", 1),
    "rod": ("yokai::rod", F(("pts", "&"), ("rs", "&"), ("n", "i", "6")), "prim", 1),
    "axes": ("axes", F(("d", "v"), ("up", "v", "SKEW")), "m", 0),
    "on": ("on", F(("f", "&"), ("c", "v"), ("d", "v"), ("lift", "f", "0.0"), ("reach", "f", "9.0")), "v", 0),
    "lay": ("lay", F(("f", "&"), ("x", "f"), ("y", "f"), ("lift", "f", "0.0"), ("top", "f", "9.0")), "v", 0),
    "merge": ("yokai::merge", F(("f", "&mut"), ("g", "&"), ("k", "f", "0.08")), "()", 0),
    "new_field": ("yokai::new_field", F(("diam", "f"), ("top", "f"), ("h", "f", "0.088")), "field", 1),
    "finish": ("yokai::finish", F(("f", "&mut"), ("diam", "f"), ("tol", "f", "0.0")), "manifold", 1),
    "ground": ("yokai::ground", F(("R", "f"), ("style", "style"), ("seed", "u"), ("h", "f", "0.0"), ("relief", "f", "1.0")), "prim", 0),
    "_fist": ("yokai::fist", F(("f", "&mut"), ("c", "v"), ("ax", "v"), ("out", "v"), ("rh", "f"), ("thumb", "f", "1.0")), "()", 1),
    "_rock": ("yokai::rock", F(("c", "v"), ("rad", "v"), ("seed", "u"), ("n", "i", "16")), "prim", 0),
    "_limb": ("limb", F(("pts", "&"), ("rs", "&"), ("n", "i", "6")), "prim", 0),
    "_curve": ("spline", F(("pts", "&"), ("n", "i", "6")), ("L", "v"), 0),
    "_feather": ("robed::feather", F(("root", "v"), ("d", "v"), ("n", "v"), ("L", "f"), ("w", "f"), ("t", "f"), ("bend", "f", "0.0"), ("ridge", "f", "0.13"), ("barb", "f", "0.0")), "prim", 1),
    "Lock": ("limb", F(("pts", "&"), ("rs", "&"), ("n", "i", "6")), "prim", 0),
    "_hand": ("robed::hand", F(("wr", "v"), ("d", "v"), ("palm", "v"), ("curls", "arr4"), ("spread", "f", "0.12"), ("s", "f", "1.0"), ("thumb", "f", "1.0")), "ops", 1),
    "ik": ("yokai::ik", F(("a", "v"), ("b", "v"), ("l1", "f"), ("l2", "f"), ("hint", "v")), "v", 0),
    "top_at": ("yokai::lay", F(("f", "&"), ("x", "f"), ("y", "f"), ("lift", "f", "0.0"), ("reach", "f", "12.0")), "v", 0),
    "sandal_foot": ("robed::sandal_foot", F(("ankle", "v"), ("fwd", "v"), ("up", "v"), ("s", "f", "1.0")), "ops", 1),
    "grass": ("robed::grass", F(("f", "&mut"), ("rng", "&mut"), ("x", "f"), ("y", "f"), ("n", "i", "6"), ("h", "f", "1.8")), "()", 1),
    "Sheet": ("Cloth::new", F(("fn", "?"), ("half", "f"), ("size", "f")), "prim", 0),
    "Tri": ("Tri", F(("a", "v"), ("b", "v"), ("c", "v"), ("r", "f")), "prim", 0),
    "straw_hat": ("yokai::straw_hat", F(("f", "&mut"), ("c", "v"), ("R", "m"), ("r", "f", "2.7"), ("h", "f", "1.5"), ("k", "f", "0.1")), "()", 1),
    # their arguments are gathered in `robed_call`
    "leg": ("", [], "()", 0), "robe": ("", [], "prim", 0), "cloth": ("", [], "prim", 0), "_folded": ("", [], "prim", 0),
}
LIMB = {"_limb": ("limb", F(("pts", "&"), ("rs", "&"), ("n", "i", "6")), "prim", 0)}
LIMB5 = {"_limb": ("limb", F(("pts", "&"), ("rs", "&"), ("n", "i", "5")), "prim", 0)}
LOFT = {  # their arguments are gathered in `loft_call`
    "Loft": ("", [], "prim", 0),
    "_cord": ("loft::cord", F(("pts", "&"), ("rs", "&")), "prim", 0),
    "_ell": ("loft::muscle", F(("a", "v"), ("b", "v"), ("ra", "f"), ("rb", "f"), ("k0", "f", "0.5")), "prim", 0),
    "_lock": ("loft::lock", F(("p0", "v"), ("d0", "v"), ("L", "f"), ("w", "f"), ("side", "v"), ("bend", "v"), ("t", "f", "0.34"), ("wob", "f", "0.1")), "prim", 1),
}
LOFT["lock"] = LOFT["_lock"]
BIPED = {
    "tube": ("", [], "()", 0), "grad": ("", [], "v", 0),
    "rays_points": ("biped::rays_points", F(("f", "&"), ("rays", "&"), ("off", "f", "0.0"), ("t_max", "f", "15.0")), ("L", ("T", "v", "v")), 0),
    "strap": ("biped::strap", F(("f", "&mut"), ("pts_n", "&"), ("width", "f"), ("thick", "f"), ("k", "f", "0.08"), ("closed", "b", "false"), ("rivets", "i", "0"), ("rivet_r", "f", "0.28")), "()", 1),
    "rope_ops": ("biped::rope_ops", F(("pts", "&"), ("r", "f"), ("twist", "f", "3.2")), "ops", 0),
    "limb_ops": ("biped::limb_ops", F(("joints", "&"), ("radii", "&"), ("k", "f", "0.4"), ("knuckle", "f", "1.04")), "ops", 0),
    "grip_ops": ("biped::grip_ops", F(("c", "v"), ("axis", "v"), ("out", "v"), ("rh", "f"), ("s", "f", "1.0"), ("n_fingers", "i", "4"), ("spacing", "opt", "None")), "ops", 1),
}
BANDIT = {
    "grip_ops": ("human::grip_ops", F(("c", "v"), ("axis", "v"), ("out", "v"), ("rh", "f"), ("s", "f", "1.0"), ("thumb_end", "f", "1.0"), ("a1", "f", "245.0"), ("nails", "b", "true")), "ops", 1),
    "head_ops": ("bandit::head_ops", F(("J", "J"), ("masked", "b", "false"), ("hair", "hair", "true"), ("jaw", "f", "1.0"), ("age", "f", "0.0"), ("ears", "b", "true")), ("T", "ops", "ops", "P"), 1),
    "torso_extra_ops": ("bandit::torso_extra_ops", F(("J", "J"),), "ops", 0),
    "arm_ops": ("bandit::arm_ops", F(("J", "J"), ("sx", "f"), ("sleeve", "f", "1.15"), ("bare_forearm", "b", "false")), "ops", 0),
    "leg_ops": ("bandit::leg_ops", F(("J", "J"), ("sx", "f"), ("trouser", "f", "1.06")), "ops", 0),
    "boot_ops": ("bandit::boot_ops", F(("J", "J"), ("sx", "f"), ("ground", "f"), ("top", "f", "0.45"), ("cuff", "b", "true"), ("sole_fdm", "f", "0.16")), ("T", "ops", "ops"), 1),
    "garment_ops": ("bandit::garment_ops", F(("J", "J"), ("chest", "f", "1.0")), "ops", 0),
    "garment_details": ("bandit::garment_details", F(("f", "&mut"), ("J", "J"), ("seams", "b", "true"), ("back_folds", "i", "4")), "()", 1),
    "open_hand_ops": ("figure::open_hand_ops", F(("c", "v"), ("fwd", "v"), ("palm", "v"), ("s", "f", "1.0"), ("curl", "f", "0.35"), ("spread", "f", "0.12")), "ops", 1),
}
IMP = {"_Limb": ("ProfileLimb::new", F(("a", "v"), ("b", "v"), ("front", "v"), ("prof", "&row")), "prim", 1), "_seg": ("", [], "?", 0)}
TAILOR = {
    "groove_line": ("outfit::groove_line", F(("f", "&mut"), ("pts", "&"), ("r", "f", "0.07"), ("k", "f", "0.03"), ("sink", "f", "0.03"), ("max_gap", "f", "1.6")), "()", 0),
    "ridge_line": ("outfit::ridge_line", F(("f", "&mut"), ("pts", "&"), ("r", "f"), ("k", "f", "0.06"), ("max_gap", "f", "1.8")), "()", 0),
    "surface_path": ("outfit::surface_path", F(("f", "&"), ("rays", "&"), ("t_max", "f", "8.0"), ("out", "f", "0.0")), ("L", "v"), 0),
    "band_panel": ("outfit::band_panel", F(("f", "&mut"), ("pts", "&"), ("w", "f"), ("t", "f"), ("k", "f", "0.08"), ("square_ends", "b", "true")), "()", 0),
    "ring_dirs": ("outfit::ring_dirs", F(("ax", "v"), ("ref", "v"), ("a0", "f"), ("a1", "f"), ("n", "i")), ("L", "v"), 0),
    "shell_panel": ("", [], "()", 0), "mail_texture": ("", [], "()", 0),
}
GOBLIN = {
    "texture": ("outfit::texture", F(("f", "&mut"), ("where", "?"), ("amp", "f"), ("cell", "f"), ("seed", "u"), ("stretch", "v", "v(1.0, 1.0, 1.0)"), ("band", "f", "0.35")), "()", 0),
    "wraps": ("outfit::wraps", F(("f", "&mut"), ("segs", "&")), "()", 1),
    "layer": ("", [], "layer", 0),
    "pauldron": ("outfit::pauldron", F(("f", "&mut"), ("shoulder", "v"), ("out", "v"), ("up", "v", "UP"), ("r", "f", "1.75"), ("lames", "i", "2")), "()", 1),
}
SHELL = {
    "ShellCap": ("ShellCap", F(("S", "v"), ("R", "f"), ("t", "f"), ("A", "v"), ("alpha", "f")), "prim", 0),
    "vein": ("outfit::vein", F(("f", "&mut"), ("o", "v"), ("d", "v"), ("length", "f"), ("wig", ""), ("seed", "u"), ("r", "f", "0.13")), "()", 1),
    "scar": ("outfit::scar", F(("f", "&mut"), ("rays", "&"), ("r", "f", "0.13"), ("stitches", "b", "true")), "()", 1),
    "grip_hand_ops": ("outfit::clawed_grip", F(("c", "v"), ("axis", "v"), ("out", "v"), ("rh", "f"), ("a1", "f", "235.0"), ("thumb_end", "f", "1.0")), ("T", "ops", "ops"), 1),
    "SideDrape": ("", [], "prim", 0), "AxeBlade": ("", [], "prim", 0),
}
SEG = F(("a", "v"), ("b", "v"), ("t", "f"), ("radii", "v"), ("off", "v", "V3::default()"), ("up", "v", "v(0.0, -1.0, 0.0)"))
MODULES = {  # names that mean something else in other modules
    "detailed.ghoul": GHOUL, "detailed.biped": BIPED, "detailed.bandit_kit": BANDIT, "detailed.imp": {"_Limb": IMP["_Limb"]},
    "detailed.siren": {"_hand": ("claws::slim_hand", F(("ops", "&mut"), ("wrist", "v"), ("d", "v"), ("palm", "v"), ("thumb", "v"), ("curl", "f"), ("spread", "f", "1.0"), ("s", "f", "1.0")), "v", 1)},
    **{f"detailed.{m}": LIMB5 for m in ("nemean_lion", "giant_snake", "lamassu", "darkmantle", "giant_centipede", "stirge", "twig_blight", "xiezhi")},
    **{f"detailed.{m}": LIMB for m in ("thunderbird", "apep", "nekomata", "sobek", "dragon_turtle")},
    "detailed.ahuizotl": {**LOFT, "_lock": ("loft::thin_lock", F(("p0", "v"), ("d0", "v"), ("L", "f"), ("w", "f"), ("side", "v"), ("bend", "v"), ("t", "f", "0.34"), ("n", "i", "11"), ("wob", "f", "0.1")), "prim", 1)}, "detailed.lighthouse_keeper": {"Disc": ("", [], "prim", 0)},
    "detailed.arms": {"Plate": ("", [], "prim", 0)},
    "detailed.folk": {"cloth_noise": ("", [], "()", 0), "hair_clumps": ("", [], "ops", 0)},
    "detailed.tailor": TAILOR, "detailed.goblin": GOBLIN, "detailed.orc_warrior": SHELL,
    "detailed.human": {"Union": ("", [], "prim", 0), "Skirt": ("", [], "prim", 0)},
    "detailed.bugbear": {
        "_seg_ell": ("pose::seg_ell", SEG, "prim", 0),
        "Drape": ("", [], "prim", 0),
        "LockFur": ("LockFur::plain", F(("caps", "&"), ("flow", "v"), ("width", "f"), ("length", "f"), ("amp", "f"), ("seed", "u")), "prim", 0),
        "first_hit": ("fur::first_hit", F(("f", "&"), ("o", "v"), ("d", "v"), ("t_max", "f", "9.0")), "optv", 0),
        "grip_hand_ops": SHELL["grip_hand_ops"],
    },
    **{f"detailed.{m}": ROBED for m in ("yokai_kit", "yokaikit", "tengu", "rusalka", "gray_ooze")},
    "detailed.loft": {"lock": ("loft::lock", F(("p0", "v"), ("d0", "v"), ("L", "f"), ("w", "f"), ("side", "v"), ("bend", "v"), ("t", "f", "0.34"), ("wob", "f", "0.1")), "prim", 1), "Loft": LOFT["Loft"], "cord": LOFT["_cord"], "muscle": LOFT["_ell"],
                      "curve": ("monster::loft::curve3", F(("pts", "&"), ("n", "i")), ("L", "v"), 0)},
    "detailed.krampus": {"_along": ("limbs::along", F(("d", "v")), "m", 0), "_seg": ("limbs::seg", F(("a", "v"), ("b", "v"), ("r", "f")), "prim", 0)},
    "detailed.ogre": {"grip_ops": ("ogre::grip", F(("c", "v"), ("axis", "v"), ("out", "v"), ("rh", "f"), ("wrist", "v"), ("thumb_end", "f", "-1.0")), "ops", 1)},
}
for module, names in {
    "detailed.elemental": {
        "tube_ops": ("elemental::tube_ops", F(("pts", "&"), ("r0", "f"), ("r1", "f"), ("n", "i", "8"), ("k", "f", "0.1"), ("ease", "f", "1.0")), "ops", 0),
        "HexCrystal": ("elemental::crystal", F(("base", "v"), ("direction", "v"), ("L", "f"), ("r", "f"), ("tip", "f", "0.3"), ("spin", "f", "0.0")), "prim", 0)},
    "detailed.bandit_kit": {
        "open_hand_ops": ("figure::open_hand_ops", F(("c", "v"), ("fwd", "v"), ("palm", "v"), ("s", "f", "1.0"), ("curl", "f", "0.35"), ("spread", "f", "0.12")), "ops", 1),
        "grip_ops": ("figure::grip_ops_end", F(("c", "v"), ("axis", "v"), ("out", "v"), ("rh", "f"), ("s", "f", "1.0"), ("thumb_end", "f", "1.0")), "ops", 1)},
    "detailed.amabie": {"Skin": ("loft::Skin::new", F(("pts", "&"), ("rx", "&"), ("ry", "&"), ("front", "v"), ("relief", "?")), "prim", 0)},
    "detailed.hone_onna": {
        "_bone": ("boned::bone", F(("f", "&mut"), ("a", "v"), ("b", "v"), ("r", "f"), ("k", "f", "0.04"), ("knob", "f", "1.35")), "()", 1),
        "_hand": ("boned::hand", F(("f", "&mut"), ("wr", "v"), ("d", "v"), ("pn", "v"), ("r", "f"), ("spread", "f", "1.0"), ("curl", "f", "0.5"), ("L", "f", "1.0"), ("side", "f", "1.0")), "()", 1),
        "_ribs": ("boned::ribs", F(("f", "&mut"), ("L", "&"), ("rad", "v"), ("m", "i"), ("lo", "f", "-0.75"), ("hi", "f", "0.8"), ("core", "f", "0.8")), "()", 1)},
    "detailed.skeleton_mage": {"_skull": ("boned::skull", F(("f", "&mut"), ("L", "&")), "()", 1)},
    "detailed.hezrou": {"Tri": ("Tri", F(("a", "v"), ("b", "v"), ("c", "v"), ("r", "f")), "prim", 0)},
    "detailed.purple_worm": {"spike": ("spike", F(("base", "v"), ("d", "v"), ("length", "f"), ("r0", "f"), ("r1", "f"), ("bend", "v", "V3::default()")), ("L", "prim"), 0)},
    "detailed.figkit": {"feather": ("loft::vane", F(("p0", "v"), ("p1", "v"), ("w", "f"), ("side", "v"), ("th", "f"), ("sag", "f", "0.0"), ("nrm", "v", "V3::default()"), ("tip", "f", "0.55"), ("n", "i", "10")), "prim", 0)},
    "detailed.biped": {
        "rays_points": ("biped::rays_points", F(("f", "&"), ("rays", "&"), ("off", "f", "0.0"), ("t_max", "f", "15.0")), ("L", ("T", "v", "v")), 0),
        "grip_ops": ("biped::grip_ops", F(("c", "v"), ("axis", "v"), ("out", "v"), ("rh", "f"), ("s", "f", "1.0"), ("n_fingers", "i", "4"), ("spacing", "opt", "None")), "ops", 1),
        "strap": ("biped::strap", F(("f", "&mut"), ("pts_n", "&"), ("width", "f"), ("thick", "f"), ("k", "f", "0.08"), ("closed", "b", "false"), ("rivets", "i", "0"), ("rivet_r", "f", "0.28")), "()", 1),
        "rope_ops": ("biped::rope_ops", F(("pts", "&"), ("r", "f"), ("twist", "f", "3.2")), "ops", 0),
        "limb_ops": ("biped::limb_ops", F(("joints", "&"), ("radii", "&"), ("k", "f", "0.4"), ("knuckle", "f", "1.04")), "ops", 0),
        "tube": ("biped::tube", F(("f", "&mut"), ("pts", "&"), ("r", "radii"), ("k", "f", "0.08"), ("op", "cut", "false")), "()", 0),
        "fist_ops": ("biped::fist_ops", F(("c", "v"), ("fwd", "v"), ("up", "v"), ("s", "f", "1.0")), "ops", 0),
        "grad": ("human::grad", F(("f", "&"), ("p", "v")), "v", 0),
    },
    "detailed.bugbear": {
        "StrandFur": ("STRANDS", F(("caps", ""), ("flow", "v"), ("width", "f"), ("length", "f"), ("amp", "f"), ("seed", "u"), ("tier", "f", "0.8"), ("strand", "f", "0.3")), "prim", 1),
            },
    "detailed.thunderbird": {
        "_foot": ("monster::thunderbird::foot", F(("f", "skip"), ("c", "v"), ("fwd", "v"), ("up", "v"), ("s", "f"), ("toes", "&"), ("grip", "f")), "ops", 1),
        "_limb": ("limb", F(("pts", "&"), ("rs", "&"), ("n", "i", "6")), "prim", 0),
        "_feather": ("monster::thunderbird::feather", F(("p", "v"), ("d", "v"), ("nrm", "v"), ("L", "f"), ("w", "f"), ("t", "f"), ("lift", "f", "0.0"), ("sweep", "f", "0.0"), ("barbs", "f", "0.0"), ("point", "f", "4.0")), "prim", 1),
        "_shard": ("monster::thunderbird::shard", F(("c", "arr2"), ("H", "f"), ("r", "f"), ("h", "f"), ("lean", "arr2"), ("seed", "u"), ("sides", "i", "6"), ("slope", "f", "0.25")), "prim", 0),
        "_grad": ("monster::thunderbird::grad", F(("f", "&"), ("p", "v"), ("e", "f", "0.35")), "v", 0),
    },
    "detailed.nemean_lion": {
        "_limb": ("limb", F(("pts", "&"), ("rs", "&"), ("n", "i", "5")), "prim", 0),
        "_lock": ("monster::nemean_lion::lock", F(("p", "v"), ("d", "v"), ("bend", "v"), ("ln", "f"), ("r", "f"), ("tip", "opt", "None")), "prim", 1),
    },
    "detailed.unicorn": {"_curve": ("spline", F(("pts", "&"), ("n", "i", "5")), ("L", "v"), 0)},
    "detailed.young_dragon": {"catmull": ("spline", F(("pts", "&"), ("n_per", "i", "6")), ("L", "v"), 0)},
    "detailed.arms": {
        "longsword": ("arms::longsword", F(("f", "&mut"), ("tip", "v"), ("ax", "v"), ("flat", "v"), ("blade", "f", "14.0"), ("grip", "f", "3.0"), ("t", "opt", "None"), ("te", "opt", "None")), ("T", "v", "v", "v"), 1),
        "Plate": ("monster::arms::Plate::new", F(("c", "v"), ("u", "v"), ("v", "v"), ("pts", "&"), ("t", "f"), ("te", "opt", "None"), ("bevel", "f", "0.0"), ("edge_mask", "optref", "None"), ("rr", "f", "0.08")), "prim", 0),
    },
    "detailed.membrane": {
        "membrane_ops": ("membrane::membrane_ops", F(("A", "?"), ("B", "?"), ("t", "f"), ("nu", "open", "(8"), ("nv", "close", "4)"), ("scallop", "f", "0.0"), ("sag", "f", "0.0"), ("hint", "v", "UP"), ("closed", "skip"), ("k", "f", "0.04")), "ops", 0),
        "bezier": ("monster::membrane::bezier", F(("p0", "v"), ("p1", "v"), ("p2", "v")), "curve", 0),
    },
    "detailed.undead": {
        "tube_chunks": ("common::tube_chunks", F(("Q", "&"), ("rs", "&"), ("n", "i", "24"), ("exact", "b", "false")), ("L", "prim"), 0),
        "skull_ops": ("monster::undead::skull_ops", F(("c", "v"), ("R", "m"), ("s", "f", "1.0"), ("jaw_open", "f", "10.0"), ("teeth", "b", "true")), ("T", "ops", "?"), 1),
    },
}.items():
    MODULES[module] = {**MODULES.get(module, {}), **names}
CLS = {
    "Sphere": ("Sphere", F(("c", "v"), ("r", "f")), "()"),
    "Ellipsoid": ("Ellipsoid", F(("c", "v"), ("radii", "v"), ("R", "m", "M3::ID")), "()"),
    "Cone": ("Cone", F(("a", "v"), ("b", "v"), ("ra", "f"), ("rb", "f", "=ra")), "()"),
    "Box": ("Cuboid", F(("c", "v"), ("e", "v"), ("r", "f", "0.0"), ("R", "m", "M3::ID")), "()"),
    "Torus": ("Ring", F(("c", "v"), ("n", "unit"), ("R", "f"), ("r", "f")), "()"),
    "Displace": ("Displace", F(("prim", "p"), ("fn", "?"), ("amp", "f")), "()"),
    "Func": ("Func", F(("fn", "?"), ("lo", "v"), ("hi", "v")), "()"),
    "Diff": ("Diff", F(("a", "p"), ("b", "p"), ("k", "f", "0.0")), "()"),
    "Inter": ("Inter", F(("a", "p"), ("b", "p"), ("k", "f", "0.0")), "()"),
    "Slab": ("Slab", F(("a", "v"), ("b", "v"), ("c", "v"), ("t", "f")), "slab"),
    "RoundCone": ("RoundCone", F(("a", "v"), ("b", "v"), ("ra", "f"), ("rb", "f", "=ra")), "()"),
    "Plane": ("Plane", F(("p", "v"), ("n", "unit")), "()"),
}
LOCALM = {"sphere": F(("q", "v"), ("r", "f")), "ell": F(("q", "v"), ("radii", "v"), ("R", "m", "M3::ID")),
          "cone": F(("a", "v"), ("b", "v"), ("ra", "f"), ("rb", "f", "=ra")), "box": F(("q", "v"), ("e", "v"), ("r", "f", "0.0"), ("R", "m", "M3::ID")), "p": F(("q", "v"),)}
JF = {"s": "f", "hs": "f", "Rp": "m", "Rc": "m", "Rh": "m", "pelvis": "v", "chest": "v", "neck": "v", "head": "v", "crown": "v"}
CRATE_USES = [("crate::bases", ["base_dims", "bevel_base", "textured_base", "on_base", "one_body", "heightfield", "Style"]),
              ("crate::geom", ["basis", "frame", "interp", "linspace", "modulo", "rot", "smoothstep", "Pair", "tangents", "v", "M3", "UP", "V3"]),
              ("crate::kits::arthro", ["spike"]), ("crate::kits::common", ["arange", "arclen", "cubic_line", "flat_ellipse", "grain", "grounded", "over", "polyfit", "polyval", "smooth_loop", "tube_chunks"]), ("crate::kits::fur", ["fur_pass", "FurRegion", "LockFur"]), ("crate::kits::garb", ["Dress", "Gown"]),
              ("crate::kits::human", ["Pchip"]), ("crate::kits::limbs", ["FlatCone", "limb"]), ("crate::kits::monster", ["thunderbird"]), ("crate::kits::monster::num", ["Cubic", "interp3"]), ("crate::kits::monster::yokai", ["SKEW", "axes", "lay", "on", "Cloth", "Drape"]), ("crate::kits::robed", ["Folds"]), ("crate::kits::monster::imp", ["Cyl"]), ("crate::kits::monster::kobold", ["catmull"]), ("crate::kits::monster::undead", ["ik", "rf"]), ("crate::kits::parts", ["membrane", "polyline", "Band", "Panel", "Slab"]),
              ("crate::kits::place", ["two_bone", "Union"]), ("crate::kits::pose", ["Pose", "Sides", "Joints"]),
              ("crate::kits::prims", ["Diff", "Inter", "Plane", "Tri", "Blade", "Skirt"]), ("crate::kits::sculpt", ["Facets"]), ("crate::kits::undead", ["spline", "Garment"]),
              ("crate::kits::outfit", ["AxeBlade", "Layer", "ShellCap", "SideDrape", "Tufts"]), ("crate::kits::loft", ["Loft"]), ("crate::kits::snake", ["ProfileLimb"]), ("crate::kits::monster::arms", ["Plate"]), ("crate::kits::figure", ["disc"]), 
              ("crate::mesh", ["largest"]), ("crate::noise", ["crust", "Noise2", "Noise3"]), ("crate::rng", ["Rng"]),
              ("crate::sdf", ["add", "bounds", "cuts", "ops_bounds", "rod", "smax", "smin", "sub", "Cone", "Cuboid", "Displace", "Ellipsoid", "Field", "Func", "Local", "Op", "Prim", "Ring", "RoundCone", "Sphere", "Tube"]),
              ("std::f64::consts", ["PI"]), ("std::sync", ["Arc", "LazyLock"])]
P = {"or": 30, "and": 40, "cmp": 50, "add": 60, "mul": 70, "un": 80, "post": 90, "atom": 100}


def plain_args(tree):
    """`P = lambda *q: ...` and `def V(*p)` take the three numbers of a point: give them one argument, a tuple."""
    names, points = set(), set()
    for n in ast.walk(tree):
        fn = n.value if isinstance(n, ast.Assign) and isinstance(n.value, ast.Lambda) and isinstance(n.targets[0], ast.Name) else n if isinstance(n, ast.FunctionDef) else None
        if fn is None or not fn.args.vararg or fn.args.args or fn.args.kwonlyargs or fn.args.kwarg: continue
        p = fn.args.vararg.arg
        if fn is not n and re.fullmatch(rf"np\.(as)?array\({p}(, float|, dtype=float)?\)", ast.unparse(fn.body)): continue  # `Tr.points`
        names.add(n.targets[0].id if fn is not n else n.name)
        if fn is n and len(n.body) == 1 and ast.unparse(n.body[0]) in (f"return np.array({p}, float)", f"return np.array({p}, dtype=float)"): points.add(n.name)
        fn.args.args, fn.args.vararg = [ast.copy_location(ast.arg(p), fn)], None

    class Calls(ast.NodeTransformer):
        def visit_Call(self, n):
            self.generic_visit(n)
            if not isinstance(n.func, ast.Name) or n.func.id not in names or n.keywords or not n.args: return n
            one = n.args[0].value if len(n.args) == 1 and isinstance(n.args[0], ast.Starred) else ast.copy_location(ast.Tuple(n.args, ast.Load()), n)
            if n.func.id in points: n.func = ast.copy_location(ast.Attribute(ast.copy_location(ast.Name("np", ast.Load()), n), "array", ast.Load()), n)
            n.args = [one, ast.copy_location(ast.Name("float", ast.Load()), n)] if isinstance(n.func, ast.Attribute) else [one]
            return n
    tree = Calls().visit(tree)
    tree.body = [n for n in tree.body if not (isinstance(n, ast.FunctionDef) and n.name in points)]
    return tree


class Tr:
    def __init__(self, src, key):
        self.src, self.key = src, key
        self.tree = plain_args(ast.parse(src))
        self.dicts = {t.id for n in ast.walk(self.tree) if isinstance(n, ast.Assign) and isinstance(n.value, (ast.Dict, ast.DictComp)) for t in n.targets if isinstance(t, ast.Name)}
        self.comments = {}
        lines = src.split("\n")
        for t in tokenize.generate_tokens(io.StringIO(src).readline):
            if t.type == tokenize.COMMENT:
                own = lines[t.start[0] - 1][:t.start[1]].strip() == ""
                c = re.sub(r"\s*noqa.*$", "", t.string.lstrip("#").strip()).strip()
                c = re.sub(r"^-+ *|( *-+)$", "", c)
                if c:
                    self.comments[t.start[0]] = (own, c)
        self.used_comments = set()
        self.funcs = {}
        self.consts = {}
        self.lazy = set()  # constants behind a LazyLock
        self.uid = 0
        self.mutset = set()
        self.imports, self.modules, self.asked = {}, {}, {}
        # `V = lambda *a: np.array(a, float)`: a point by another name
        self.points = {n.targets[0].id for n in ast.walk(self.tree) if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and isinstance(n.value, ast.Lambda)
                       and n.value.args.vararg and re.fullmatch(rf"np\.(as)?array\({n.value.args.vararg.arg}(, float|, dtype=float)?\)", ast.unparse(n.value.body))}
        self.imports = {}
        for n in walk(self.tree):
            if isinstance(n, ast.ImportFrom) and n.module == "detailed": self.modules |= {a.asname or a.name: a.name for a in n.names}
            if isinstance(n, ast.ImportFrom):
                for a in n.names:
                    self.imports[a.asname or a.name] = n.module
                    self.asked[a.asname or a.name] = a.name

    # ---------- names
    def rn(self, name):
        m = self.names
        if name in m:
            return m[name]
        base = name.strip("_") or "x"
        low = re.sub(r"[^a-z0-9_]", "", re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", base).lower()) if not base.isupper() else base.lower()
        if len(base) == 1 and base.isupper():
            low = {"J": "jt", "D": "diam", "Z": "at_z" if "zz" in self.allnames else "zz"}.get(base, base.lower() * 2)
        cand = low
        while cand in KW or cand in m.values() or (cand != name and cand in self.allnames):
            cand += "_" if cand in KW and cand != "v" else cand[-1]
        m[name] = cand
        return cand

    # ---------- types
    def ty(self, n):
        t = getattr(n, "_ty", None)
        if t is None:
            t = self._ty(n)
        return t

    def _ty(self, n):
        ty = self.ty
        if isinstance(n, ast.Constant):
            if isinstance(n.value, bool): return "b"
            if isinstance(n.value, int): return "i"
            if isinstance(n.value, float): return "f"
            if isinstance(n.value, str): return "str"
            return "none"
        if isinstance(n, ast.Name):
            return self.env.get(n.id, self.modconst(n.id))
        if isinstance(n, (ast.Tuple, ast.List)):
            ts = [ty(e) for e in n.elts]
            if isinstance(n.elts[0] if n.elts else None, ast.Starred) and not any(isinstance(e, ast.Starred) for e in n.elts[1:]):
                if len(n.elts) > 2: return ("T", "v", *["f"] * (len(n.elts) - 1))
                if len(n.elts) == 2 and isinstance(n.elts[0].value, ast.Subscript) and isinstance(n.elts[0].value.slice, ast.Slice): return "v"
                if len(n.elts) == 2: return ("T", "v", "f")
            if self.loftrow(n): return ("T", "v", *["f"] * (len(ts) - 1))
            if any(isinstance(e, ast.Starred) for e in n.elts): return ("L", "?")
            if isinstance(n, ast.Tuple):
                if len(ts) == 6 and "Loft" in self.src and all(t in ("i", "f", "?") for t in ts): return ("T", "v", "f", "f", "f")
                if len(ts) == 3 and isinstance(n.elts[0], ast.Constant) and n.elts[0].value in ("add", "sub"): return "op"
                if ts and all(t in ("i", "f") for t in ts): return "v" if len(ts) == 3 else ("L", "f")
                if len(ts) == 3 and all(t in ("i", "f", "?") for t in ts) and "f" in ts: return "v"
                if ts == ["v", "v"]: return ("T", "v", "v")
                if len(set(map(str, ts))) == 1: return ("L", ts[0]) if ts else ("L", "?")
                return ("T", *["f" if t == "i" else t for t in ts])
            if not ts: return ("L", "?")
            if ts[0] == "op": return "ops"
            if all(t in ("i", "f") for t in ts): return ("L", "f" if "f" in ts else "i")
            return ("L", ts[0])
        if isinstance(n, ast.UnaryOp):
            return "b" if isinstance(n.op, ast.Not) else ty(n.operand)
        if isinstance(n, (ast.Compare,)): return "b"
        if isinstance(n, ast.BoolOp): return ty(n.values[0])
        if isinstance(n, ast.IfExp):
            a, b = ty(n.body), ty(n.orelse)
            return b if a in ("none",) else ("f" if {a, b} == {"i", "f"} else a)
        if isinstance(n, ast.BinOp):
            a, b = ty(n.left), ty(n.right)
            if isinstance(n.op, (ast.BitAnd, ast.BitOr)): return "b"
            if isinstance(n.op, ast.MatMult):
                return {("m", "v"): "v", ("m", "m"): "m", ("v", "v"): "f"}.get((a, b), "v" if a == "m" else "f")
            if a == "manifold" or b == "manifold": return "manifold"
            if "v" in (a, b): return "v"
            if a in ("m",) or b in ("m",): return "m"
            if a == "ops" or b == "ops": return "ops"
            if isinstance(a, tuple): return a
            if isinstance(n.op, ast.Div): return "f"
            if "?" in (a, b): return "?"
            if "f" in (a, b): return "f"
            if a == b == "i": return "i"
            if "b" in (a, b): return "f"
            return "u" if "u" in (a, b) else "f" if "?" not in (a, b) else "?"
        if isinstance(n, ast.Lambda):
            if len(n.args.args) == 3 and not n.args.args[0].arg.startswith("X"):
                self.lam(n)
                return ("fn", self.lamret, "", "f", "f", "f")
            return "fn"
        if isinstance(n, ast.Attribute):
            s = ast.unparse(n)
            if s in ("math.pi", "np.pi"): return "f"
            if s == "config.FDM": return "b"
            if n.attr == "T": return "m"
            if n.attr == "ops": return "ops"
            if ty(n.value) == "local": return {"c": "v", "R": "m", "s": "f"}.get(n.attr, "?")
            return "?"
        if isinstance(n, ast.Subscript):
            b = ty(n.value)
            if b == "J" or b == "pose":
                k = n.slice
                if isinstance(k, ast.Constant): return JF.get(k.value, "?")
                return "v"
            if isinstance(n.slice, ast.Slice): return b
            if b == "m": return "f" if isinstance(n.slice, ast.Tuple) and not any(isinstance(e, ast.Slice) for e in n.slice.elts) else "v"
            if b == "v": return "f"
            if b == "mask": return "f"
            if isinstance(b, tuple):
                if b[0] == "L": return b[1]
                if b[0] == "T" and isinstance(n.slice, ast.Constant): return b[1 + n.slice.value]
            if isinstance(b, tuple) and b[0] == "D": return b[1]
            if ast.unparse(n).startswith("META['diam'"): return "f"
            return "?"
        if isinstance(n, ast.Dict):
            return ("D", ty(n.values[0])) if n.values else "?"
        if isinstance(n, (ast.ListComp, ast.GeneratorExp)):
            save = dict(self.env)
            for g in n.generators:
                self.bind(g.target, self.itemty(g.iter), None)
            t = ty(n.elt)
            self.env = save
            return "ops" if t == "op" else ("L", t)
        if isinstance(n, ast.Call):
            return self.callty(n)
        return "?"

    def is33(self, n):
        return isinstance(n, (ast.List, ast.Tuple)) and len(n.elts) == 3 and all(isinstance(e, (ast.List, ast.Tuple)) and len(e.elts) == 3 for e in n.elts)

    def loftrow(self, n):
        """(*point, a, b, c): a row of a loft, in Rust a tuple of the point and the numbers."""
        rest = n.elts[1:]
        return bool(rest) and isinstance(n.elts[0], ast.Starred) and self.ty(n.elts[0].value) == "v" and not any(isinstance(e, ast.Starred) for e in rest)

    def fnargs(self, name, k):
        """Types of the k arguments of a closure that is only passed on: numbers, or one point."""
        passed = any(isinstance(m, ast.Call) and any(isinstance(a, ast.Name) and a.id == name for a in m.args) for m in ast.walk(self.fn))
        return ({0: "v"} if k == 1 else dict.fromkeys(range(k), "f")) if passed else {}

    def loft(self, n):
        """`Loft(rows, up, n, cap, blade, strand)` of loft.py."""
        kw = dict(zip(("rows", "up", "n", "cap", "blade", "strand"), n.args)) | {k.arg: k.value for k in n.keywords}
        rows = self.x(kw["rows"], "slice")
        if not (isinstance(kw["rows"], ast.Name) and kw["rows"].id in self.params): rows = "&" + rows
        k = self.x(kw["n"], "i") if "n" in kw else "14"
        free = isinstance(kw["up"], ast.Constant) and kw["up"].value is None
        c = f"loft::Loft::free({rows}, {k})" if free else f"loft::Loft::new({rows}, {self.x(kw['up'], 'v')}, {k})"
        if "blade" in kw: c += f".blade({self.x(kw['strand'], 'f') if 'strand' in kw else '0.0'})"
        if "cap" in kw: c += f".cap({self.x(kw['cap'], 'f')})"
        return c

    def special(self, f):
        """The entry of a name that means something else in other modules."""
        if f.split(".")[0] in self.modules and f.count(".") == 1:
            f, mod = f.split(".")[1], "detailed." + self.modules[f.split(".")[0]]
            return MODULES.get(mod, {}).get(f) or (FN.get(f) if mod == "detailed.human" else None)
        mod = f"detailed.{self.key}" if self.key in ("ghoul", "ahuizotl") else self.imports.get(f)
        return MODULES.get(mod, {}).get(f) or MODULES.get(mod, {}).get(self.asked.get(f))

    def modconst(self, name):
        if name in self.consts:
            return self.consts[name][0]
        return "?"

    def callty(self, n):
        f = ast.unparse(n.func)
        a = n.args
        if f in self.points: return "v"
        if f == "np.array" and re.fullmatch(r"\[(?:float\()?np\.interp\(.*\[:, (\w)\]\)\)? for \1 in range\(3\)\]", ast.unparse(a[0])): return "v"
        if f in ("np.array", "np.asarray"):
            t = self.ty(a[0])
            if self.is33(a[0]): return "m"
            return "v" if t == "v" or (isinstance(a[0], ast.List) and len(a[0].elts) == 3 and all(self.ty(e) in ("f", "i", "?") for e in a[0].elts)) else t
        if f in ("np.cross", "_n"): return "v"
        if f == "Loft" and self.imports.get(f) == "detailed.loft": return "loft"
        if f in ("_over", "_largest", "_grounded"): return "manifold"
        if f in ("_ik", "ik", "_lerp", "lerp") and f not in self.funcs: return "v" if self.ty(a[0]) == "v" else "f"
        if f == "np.full" and len(a) > 1: return ("L", "f")
        if f in ("np.arcsin", "np.arccos", "math.asin", "math.acos"): return f"{self.recv(a[0])}.a{f[-3:]}()", 90
        if f == "np.round" and len(a) == 1: return f"{self.recv(a[0])}.round_ties_even()", 90
        if f in ("np.sign", "_mod"): return "f"
        if f in ("np.abs", "np.clip", "np.maximum", "np.minimum", "abs", "np.sqrt", "np.exp", "np.sin", "np.cos"): return self.ty(a[0]) if self.ty(a[0]) == "v" else "f"
        if f == "np.radians" and isinstance(self.ty(a[0]), tuple): return ("L", "f")
        if f.startswith("math.") or f in ("float", "np.linalg.norm", "np.dot", "np.interp", "np.hypot", "np.radians", "np.where", "np.arctan2"): return "f"
        if f in ("rf", "rh", "fp", "_fp") and not self.env.get(f): return "f"
        if f in ("int", "len"): return "i"
        if f == "_ops_box": return ("T", "v", "v")
        if f == "bevel_base": return "manifold"
        if f in ("any", "all"): return "b"
        if f == "round": return "i" if len(a) == 1 else "f"
        if f in ("max", "min"):
            if len(a) == 1: return "manifold" if "decompose" in ast.unparse(a[0]) else "f"
            ts = {self.ty(x) for x in a}
            return "i" if ts == {"i"} else "f"
        if f == "sum": return "ops" if len(a) == 2 else "f"
        if f == "sorted" or f == "list" or f == "reversed": return self.ty(a[0])
        if f in ("np.stack", "np.column_stack"): return "m"
        if f == "np.eye": return "m"
        if f == "tuple": return self.ty(a[0])
        if f == "np.zeros" and ast.unparse(a[0]) == "3": return "v"
        if f in ("np.linspace", "np.arange"): return ("L", "f")
        if f == "np.broadcast_to": return self.ty(a[0])
        if (self.env.get(f) or ("pick" if f in ("fp", "_fp") else None)) == "pick": f = "config.fdm_pick"
        if f in ("config.vox", "config.fdm_pick", "config.fdm_min", "config.r_feature", "config.r_haft", "config.min_feature", "_tip"):
            if f == "config.fdm_pick" and all(self.ty(x) == "i" for x in a): return "i"
            if f == "config.fdm_pick": return self.ty(a[0]) if self.ty(a[0]) != "i" else "f"
            return "f"
        if f == "solve_pose": return "J"
        if f == "np.random.default_rng": return "rng"
        if f == "_unlocal": return "v"
        if f == "OpList": return "ops"
        if f in ("Noise3",): return "noise3"
        if f in ("Noise2",): return "noise2"
        if f == "CubicSpline": return "cubic"
        if f == "PchipInterpolator": return "pchip"
        if isinstance(n.func, ast.Name) and self.env.get(f) in ("cubic", "pchip"): return "v" if self.env[f] == "cubic" else "f"
        if f in ("Field", "field_from_ops"): return "field"
        if f == "Local": return "local"
        if f == "membrane_ops": return "ops"
        if f == "zip": return ("L", ("T", *[self.itemty(x) for x in a]))
        if f == "enumerate": return ("L", ("T", "i", self.itemty(a[0])))
        if isinstance(n.func, ast.Attribute) and self.special(f): return self.special(f)[2]
        if isinstance(n.func, ast.Name):
            nm = n.func.id
            t = self.env.get(nm)
            if t in ("rf", "rh", "voxel", "tip"): return "f"
            if t == "pick": return self.ty(a[0]) if self.ty(a[0]) != "i" else "f"
            if t in ("noise3", "noise2", "crust"): return "f"
            if t == "P": return "v"
            if t == "curve": return "v"
            if isinstance(t, tuple) and t[0] == "fn": return t[1]
            if nm in self.funcs: return self.funcs[nm].get("ret") or "?"
            if self.special(nm): return self.special(nm)[2]
            if nm in FN: return FN[nm][2]
            if nm in CLS or nm in ("Tube", "FlatCone", "Dress", "Band", "Union", "Inter", "Diff", "_FlatEllipse", "Blade", "Garment"): return "prim"
            return "?"
        if isinstance(n.func, ast.Attribute):
            o, m = self.ty(n.func.value), n.func.attr
            if o == "rng":
                size = next((k.value for k in n.keywords if k.arg == "size"), a[2] if len(a) > 2 else (a[1] if m == "random" and len(a) > 1 else None))
                if m == "integers": return "i"
                if m == "choice":
                    t = self.ty(a[0]); return t[1] if isinstance(t, tuple) else ("f" if t == "v" else "?")
                if size is not None: return "v" if ast.unparse(size) == "3" else ("L", "f")
                return "f"
            if m == "surface_point": return "optv"
            if m == "to_manifold": return "manifold"
            if o == "local": return "v" if m == "p" else "prim"
            if m == "astype" or m == "copy": return o
            if m == "decompose": return ("L", "manifold")
        return "?"

    def seed(self, n):
        """a seed; the sides that are added to it are numbers with a fraction in Rust"""
        parts, q = [], n
        while isinstance(q, ast.BinOp) and isinstance(q.op, (ast.Add, ast.Sub)): parts.insert(0, q.right); q = q.left
        if any(self.ty(e) in ("f", "b") for e in parts):
            if self.ty(parts[-1]) == "b": return self.seed(n.left) + f" + u64::from({self.x(parts[-1])})"
            return f"({self.x(n, 'f')}) as u64"
        return self.x(n)

    def itemty(self, n):
        if isinstance(n, ast.Call) and ast.unparse(n.func) == "range": return "i"
        t = self.ty(n)
        if t == "v": return "f"
        if t == "ops": return "op"
        if isinstance(t, tuple):
            if t[0] == "L": return t[1]
            if t[0] == "D": return "f"
            if t[0] == "T": return t[1]
        return "?"

    # ---------- expressions
    def x(self, n, want=None, prec=0):
        code, p = self._x(n, want)
        return f"({code})" if p < prec else code

    def num(self, val):
        if isinstance(val, int): return f"{val}.0"
        r = repr(val)
        return r if "." in r and "e" not in r or "e" in r else r + ".0"

    def recv(self, n):
        """receiver of a float method"""
        if isinstance(n, ast.Constant) or (isinstance(n, ast.UnaryOp) and isinstance(n.operand, ast.Constant)):
            c = self.x(n, "f")
            return f"({c}_f64)" if c.startswith("-") else c + "_f64"
        return self.x(n, "f", 90)

    def cond(self, n):
        t = self.ty(n)
        if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.Not):
            return "!" + self.wrapc(self.cond(n.operand))
        if isinstance(n, ast.BoolOp):
            op = " && " if isinstance(n.op, ast.And) else " || "
            return op.join(self.wrapc(self.cond(v), op) for v in n.values)
        if t == "i":
            return self.x(n, "i", 50) + (" == 1" if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Mod) and ast.unparse(n.right) == "2" else " > 0")
        if t == "f": return self.x(n, "f", 50) + " != 0.0"
        return self.x(n, "b")

    def wrapc(self, c, op="!"):
        return f"({c})" if (" " in c and op == "!") or ("||" in c or "&&" in c) else c

    def _x(self, n, want=None):
        ty, x = self.ty, self.x
        if isinstance(n, ast.Constant):
            if n.value is None: return "None", 100
            if isinstance(n.value, bool): return str(n.value).lower(), 100
            if isinstance(n.value, (int, float)):
                if want == "i" and float(n.value).is_integer(): return str(int(n.value)), 100  # 1.6 stays: rustc then asks for the type
                if want in ("f", None) or isinstance(n.value, float):
                    return (self.num(n.value) if want == "f" or isinstance(n.value, float) else str(n.value)), 100
                return str(n.value), 100
            return repr(n.value).replace("'", '"'), 100
        if isinstance(n, ast.Name):
            t = ty(n)
            if n.id in self.consts and n.id not in self.env:
                return ("*" if n.id in self.lazy else "") + n.id.lstrip("_"), 100
            if t in ("gx", "gy", "gz"): return f"{self.pt}[{'xyz'.index(t[1])}]", 100
            nm = self.rn(n.id)
            if want == "f" and t in ("i", "u"): return f"{nm} as f64", 75
            return nm, 100
        if isinstance(n, ast.UnaryOp):
            if isinstance(n.op, ast.Not): return self.cond(n), 80
            if isinstance(n.op, ast.UAdd): return self._x(n.operand, want)
            return "-" + x(n.operand, want, 80), 80
        if isinstance(n, ast.BoolOp): return self.cond(n), 40 if isinstance(n.op, ast.And) else 30
        if isinstance(n, ast.Compare):
            return self.compare(n), 50
        if isinstance(n, ast.IfExp):
            t = n.test
            if isinstance(t, ast.Compare) and isinstance(t.comparators[0], ast.Constant) and t.comparators[0].value is None:
                v = x(t.left)
                body, orelse = (n.body, n.orelse) if isinstance(t.ops[0], ast.IsNot) else (n.orelse, n.body)
                save = dict(self.env)
                if isinstance(t.left, ast.Name): self.env[t.left.id] = "v"
                b = x(body, want or ("f" if ty(body) in ("f", "i") else None))
                self.env = save
                if isinstance(orelse, ast.Constant) and orelse.value is None:
                    return f'{v}.map(|{v}| {b}).ok_or("no surface at the head")?', 90
                return f"{v}.map_or({x(orelse, want or 'f')}, |{v}| {b})", 90
            if ast.unparse(t) == "config.FDM":
                return f"cfg.choose({x(n.orelse, want)}, {x(n.body, want)})", 90
            w = want or ("f" if ty(n) == "f" else None)
            return f"if {self.cond(t)} {{ {x(n.body, w)} }} else {{ {x(n.orelse, w)} }}", 5
        if isinstance(n, ast.BinOp): return self.binop(n, want)
        if isinstance(n, ast.Tuple) or isinstance(n, ast.List):
            t = ty(n)
            if t == "op": return self.op(n), 100
            if isinstance(n.elts[0] if n.elts else None, ast.Starred) and (t == "v" or isinstance(t, tuple) and t[0] == "T"):
                rest = ", ".join(x(e, "f") for e in n.elts[1:])
                if t == "v": return (lambda q: f"v({q}[0], {q}[1], {rest})")(x(n.elts[0].value.value, None, 90)), 100
                return f"({x(n.elts[0].value, 'v')}, {rest})", 100
            if t == ("T", "v", "f", "f", "f") and len(n.elts) == 6:
                q = [x(e, "f") for e in n.elts]
                return f"(v({', '.join(q[:3])}), {', '.join(q[3:])})", 100
            if self.loftrow(n): return f"({', '.join([x(n.elts[0].value, 'v'), *(x(e, 'f') for e in n.elts[1:])])})", 100
            if want == "v" or (t == "v" and isinstance(n, ast.Tuple)): return "v(" + ", ".join(x(e, "f") for e in n.elts) + ")", 100
            if want == "slice" : return "[" + ", ".join(x(e, "v" if ty(e) == "v" else "f" if t[1] == "f" else None) for e in n.elts) + "]", 100
            if isinstance(t, tuple) and t[0] == "T": return ("[%s]" if want == "arr" and len(set(t[1:])) == 1 else "(%s)") % ", ".join(x(e, "f" if ty(e) == "i" else None) for e in n.elts) , 100
            el = t[1] if isinstance(t, tuple) else None
            isv = "vec!" if isinstance(n, ast.List) and want != "arr" else ""
            if t == "ops": isv = "vec!" if want != "arr" else ""
            if not n.elts: return "Vec::new()", 100
            parts = []
            for e in n.elts:
                parts.append(x(e, "f" if el == "f" else "v" if el == "v" else "i" if el == "i" and want == "ilist" else "f" if el == "i" else "arr" if isinstance(e, ast.Tuple) else None))
            return isv + "[" + ", ".join(parts) + "]", 100
        if isinstance(n, ast.Attribute):
            s = ast.unparse(n)
            if s in ("math.pi", "np.pi"): return "PI", 100
            if s == "config.FDM": return "cfg.fdm", 100
            if n.attr == "ops": return x(n.value), 100
            if ty(n.value) == "local": return x(n.value) + "." + {"c": "c", "R": "r", "s": "s"}[n.attr], 100
            return x(n.value, None, 90) + "." + n.attr, 90
        if isinstance(n, ast.Subscript): return self.subscript(n, want)
        if isinstance(n, ast.Lambda): return self.lam(n), 5
        if isinstance(n, (ast.ListComp, ast.GeneratorExp)):
            save = dict(self.env)
            assert len(n.generators) == 1 or True
            g = n.generators[0]
            it = self.iter(g.iter, g.target, val=True)
            pat = self.bind(g.target, self.itemty(g.iter), n)
            flt = ""
            for c in g.ifs: flt += f".filter(|&{pat}| {self.cond(c)})"
            el = n.elt
            if len(n.generators) > 1:
                g2 = n.generators[1]
                it2 = self.iter(g2.iter, g2.target, val=True)
                pat2 = self.bind(g2.target, self.itemty(g2.iter), n)
                body = f".flat_map(|{pat}| {it2}.map(move |{pat2}| {x(el, 'f' if ty(el) == 'i' else None)}))"
            else:
                body = f".map(|{pat}| {x(el, 'f' if ty(el) == 'i' else None)})"
            it = self.typed(it, pat, flt + body)
            self.env = save
            return f"{it}{flt}{body}.collect::<Vec<_>>()", 90
        if isinstance(n, ast.Call): return self.call(n, want)
        if isinstance(n, ast.Dict):
            return "Pair([" + ", ".join(x(v_, "f" if ty(v_) == "i" else None) for _, v_ in sorted(zip(n.keys, n.values), key=lambda q: ast.literal_eval(q[0]))) + "])", 100  # -1 first
        if isinstance(n, ast.DictComp) and ast.unparse(n.generators[0].iter) in ("(-1, 1)", "(1, -1)", "(-1.0, 1.0)") and ast.unparse(n.key) == ast.unparse(n.generators[0].target):
            save = dict(self.env)
            nm = n.key.id
            self.env[nm] = "f"; self.declid[nm] = None
            c = f"Pair([-1.0, 1.0].map(|{self.rn(nm)}: f64| {x(n.value, 'f' if ty(n.value) == 'i' else None)}))"
            self.env = save
            return c, 100
        if isinstance(n, ast.Starred): return "/*TODO*/ *" + x(n.value), 5
        return "TODO!(" + ast.unparse(n) + ")", 100

    def lam(self, n, types=None, move=False):
        save = dict(self.env)
        args = [a.arg for a in n.args.args]
        mv = "move " if move else ""
        if len(args) == 3 and args[0].startswith("X") and args[2].startswith("Z"):
            for a, t in zip(args, ("gx", "gy", "gz")): self.env[a] = t
            b = self.x(n.body, "f")
            self.env = save
            return f"{mv}|p: V3| {b}"
        out = []
        own = {q.arg for q, d in zip(n.args.args[len(args) - len(n.args.defaults):], n.args.defaults) if isinstance(d, ast.Name) and d.id == q.arg}
        args = [a for a in args if a not in own]  # `lambda p, sx=sx:`
        for i, a in enumerate(args):
            t = (types or {}).get(i, "v" if f"{a}[:, " in ast.unparse(n.body) else "f")
            if any(isinstance(m, ast.Subscript) and isinstance(m.value, ast.Name) and m.value.id == a and isinstance(m.slice, ast.Constant) for m in ast.walk(n.body)) and t == "f": t = "v"
            t = "f" if t == "i" else t
            self.env[a] = t
            out.append(f"{self.rn(a)}: {self.rt(t)}")
        b = self.x(n.body, "f" if self.ty(n.body) == "i" else None)
        self.lamret = self.ty(n.body)
        self.env = save
        return f"{mv}|{', '.join(out)}| {b}"

    def rt(self, t, param=True):
        if isinstance(t, tuple):
            if t[0] == "L": return ("&[%s]" if param else "Vec<%s>") % self.rt(t[1], False)
            if t[0] == "D": return f"Pair<{self.rt(t[1], False)}>"
            if t[0] == "fn" and len(t) > 3: return f"impl Fn({', '.join(self.rt(q) for q in t[3:])}) -> {self.rt(t[1], False)} + Copy"
            if t[0] == "T": return "(" + ", ".join(self.rt(q, False) for q in t[1:]) + ")"
        return {"f": "f64", "i": "usize", "v": "V3", "m": "M3", "b": "bool", "u": "u64", "ops": "&mut Vec<Op>" if param else "Vec<Op>", "rng": "&mut Rng", "J": "&Joints",
                "field": "&mut Field", "loft": "&loft::Loft" if param else "loft::Loft", "noise3": "&Noise3", "op": "Op", "P": "impl Fn(V3) -> V3", "curve": "impl Fn(f64) -> V3", "prim": "impl Prim", "local": "&Local" if param else "Local", "cubic": "&Cubic" if param else "Cubic", "pchip": "&Pchip" if param else "Pchip"}.get(t, "TODO")

    def compare(self, n):
        x, ty = self.x, self.ty
        out = []
        l = n.left
        for op, r in zip(n.ops, n.comparators):
            if isinstance(op, (ast.In, ast.NotIn)):
                neg = "!" if isinstance(op, ast.NotIn) else ""
                out.append(f"{neg}[{', '.join(x(e, ty(l)) for e in r.elts)}].contains(&{x(l, None, 90)})")
            elif isinstance(op, (ast.Is, ast.IsNot)):
                out.append(x(l, None, 90) + (".is_none()" if isinstance(op, ast.Is) else ".is_some()"))
            else:
                w = "f" if "f" in (ty(l), ty(r)) else "i" if ty(l) == ty(r) == "i" else None
                o = {ast.Lt: "<", ast.Gt: ">", ast.LtE: "<=", ast.GtE: ">=", ast.Eq: "==", ast.NotEq: "!="}[type(op)]
                out.append(f"{x(l, w, 76 if o == '<' else 55)} {o} {x(r, w, 55)}")
            l = r
        return " && ".join(out)

    def rngin(self, n):
        return any(isinstance(m, ast.Name) and self.env.get(m.id) == "rng" for m in walk(n))

    def binop(self, n, want):
        ty, x = self.ty, self.x
        a, b, o = ty(n.left), ty(n.right), n.op
        flag = "/*TODO order*/ " if self.rngin(n.left) and self.rngin(n.right) and b == "v" and a != "v" else ""
        if isinstance(o, ast.MatMult):
            if a == "m" or a == "?":
                if isinstance(n.left, ast.Attribute) and n.left.attr == "T": return f"{x(n.left.value, None, 90)}.inv({x(n.right, 'v')})", 90
                return f"{x(n.left, None, 70)} * {x(n.right, 'v' if b == 'v' else None, 71)}", 70
            return f"{x(n.left, 'v', 90)}.dot({x(n.right, 'v')})", 90
        if a == "manifold": return f"{x(n.left, None, 90)}.{'union' if isinstance(o, ast.Add) else 'difference' if isinstance(o, ast.Sub) else 'intersection'}(&{x(n.right)})" , 90
        if a == "ops" or b == "ops":
            parts, q = [], n
            while isinstance(q, ast.BinOp): parts.insert(0, q.right); q = q.left
            return "[" + ", ".join(x(e) for e in [q, *parts]) + "].into_iter().flatten().collect::<Vec<_>>()", 90
        if isinstance(o, ast.Pow):
            if isinstance(n.right, ast.Constant) and float(n.right.value).is_integer(): return f"{self.recv(n.left)}.powi({int(n.right.value)})", 90
            return f"{self.recv(n.left)}.powf({x(n.right, 'f')})", 90
        if isinstance(o, ast.Mult):
            for p, q in ((n.left, n.right), (n.right, n.left)):
                if ty(p) == "b" : return f"if {self.cond(p)} {{ {x(q, 'f')} }} else {{ 0.0 }}", 5
            if a == "v" and b == "v": return f"{x(n.left, 'v', 90)}.zip({x(n.right, 'v')}, |a, b| a * b)", 90
            if b == "v": return f"{flag}{x(n.right, 'v', 70)} * {x(n.left, 'f', 71)}", 70
            if a == "v": return f"{x(n.left, 'v', 70)} * {x(n.right, 'f', 71)}", 70
        if isinstance(o, ast.Div) and a == "v" and b == "v": return f"{x(n.left, 'v', 90)}.zip({x(n.right, 'v')}, |a, b| a / b)", 90
        if isinstance(o, ast.Div) and a == "v": return f"{x(n.left, 'v', 70)} / {x(n.right, 'f', 71)}", 70
        lst = lambda t: isinstance(t, tuple) and t[0] == "L" and t[1] in ("f", "i")
        if lst(a) and b in ("f", "i") and isinstance(o, (ast.Mult, ast.Div, ast.Sub)) and not (isinstance(n.left, ast.List) and len(n.left.elts) == 1):
            return f"{self.iter(n.left, None, True)}.map(|q| q {'*' if isinstance(o, ast.Mult) else '/' if isinstance(o, ast.Div) else '-'} {x(n.right, 'f', 71)}).collect::<Vec<_>>()", 90
        if "v" in (a, b) and isinstance(o, (ast.Add, ast.Sub)):
            s = "+" if isinstance(o, ast.Add) else "-"
            wa, wb = ("v" if t in ("v", "?") else "f" for t in (a, b))
            three = lambda q: isinstance(q, (ast.List, ast.Tuple)) and len(q.elts) == 3
            wa, wb = "v" if three(n.left) else wa, "v" if three(n.right) else wb
            la, lb = x(n.left, wa, 60), x(n.right, wb, 61)
            if a in ("i", "f"): la = f"V3::splat({la})"
            if b in ("i", "f"): lb = f"V3::splat({lb})"
            return f"{la} {s} {lb}", 60
        if isinstance(o, ast.Mult) and isinstance(n.left, ast.List) and len(n.left.elts) == 1: return f"vec![{x(n.left.elts[0], 'f' if ty(n.left.elts[0]) in ('f', 'i') else None)}; {x(n.right, 'i')}]", 100
        if isinstance(o, ast.Add) and isinstance(a, tuple) and a[0] == "L": return "[" + ", ".join(("&" if isinstance(q, ast.Subscript) else "") + x(q) for q in (n.left, n.right)) + "].concat()", 90
        w = want if want in ("f", "i") else ("f" if ty(n) == "f" else "i" if ty(n) == "i" else None)
        if isinstance(o, ast.Div): w = "f"
        if isinstance(o, ast.FloorDiv): return f"{x(n.left, 'i', 70)} / {x(n.right, 'i', 71)}", 70
        if isinstance(o, ast.Mod):
            if ty(n) == "f": return f"modulo({x(n.left, 'f')}, {x(n.right, 'f')})", 90
            c = f"{x(n.left, 'i', 70)} % {x(n.right, 'i', 71)}"
            return (f"({c}) as f64", 75) if want == "f" else (c, 70)
        if isinstance(o, (ast.BitAnd, ast.BitOr)):
            q, w = ("&&", 41) if isinstance(o, ast.BitAnd) else ("||", 31)
            return f"{x(n.left, None, w)} {q} {x(n.right, None, w)}", w - 1
        s, p = {ast.Add: ("+", 60), ast.Sub: ("-", 60), ast.Mult: ("*", 70), ast.Div: ("/", 70)}[type(o)]
        return f"{x(n.left, w, p)} {s} {x(n.right, w, p + 1)}", p

    def subscript(self, n, want):
        k = n.slice
        if isinstance(n.value, ast.Call) and ast.unparse(n.value.func) == "np.linspace" and isinstance(k, ast.Slice) and k.lower is None and ast.unparse(k.upper or k) == "-1":
            c = self.x(n.value.args[2], "i")
            c = f"{self.x(n.value, 'iter')}.take({int(c) - 1 if c.isdigit() else c + ' - 1'})"
            return c + ("" if want == "iter" else ".collect::<Vec<_>>()"), 90
        ty, x = self.ty, self.x
        b, k = ty(n.value), n.slice
        if b in ("J", "pose"):
            if isinstance(k, ast.Constant): return f"{x(n.value)}.{k.value.lower()}", 90
            nm, side = k.elts
            if not isinstance(nm, ast.Constant): return f"TODO_J({ast.unparse(k)})", 90
            f_ = {"hip": "hip", "knee": "knee", "ankle": "ankle", "sh": "sh", "elbow": "elbow", "wrist": "wrist", "hand": "hand", "toe": "toe"}.get(nm.value, nm.value)
            return f"{x(n.value)}.{f_}[{x(side, 'f')}]", 90
        if b == "mask": return "d", 100
        if ast.unparse(n).startswith("META['diam"): return str(self.diam), 100
        if b == "m":
            if isinstance(k, ast.Tuple) and isinstance(k.elts[0], ast.Slice): return f"{x(n.value, None, 90)}.0[{x(k.elts[1], 'i')}]", 90
        nm = x(n.value, None, 90)
        def ix(e):
            if isinstance(e, ast.UnaryOp) and isinstance(e.op, ast.USub):
                side = "/* TODO a dict: [-1] is its key, the right side */ " if ast.unparse(n.value) in self.dicts and ast.unparse(e) == "-1" else ""
                return f"{side}{nm}.len() - {x(e.operand, 'i')}"
            return x(e, "i")
        if isinstance(k, ast.Slice):
            lo, hi = ix(k.lower) if k.lower else "", ix(k.upper) if k.upper else ""
            if k.step and ast.unparse(k.step) == "-1" and not (lo or hi): return f"{nm}.iter().rev().copied().collect::<Vec<_>>()", 90
            if k.step and not ast.unparse(k.step).startswith("-"): return f"{nm}{f'[{lo}..{hi}]' if lo or hi else ''}.iter().copied().step_by({x(k.step, 'i')}).collect::<Vec<_>>()", 90
            if k.step: return f"/*TODO step*/{nm}[{lo}..{hi}]", 90
            return f"{nm}[{lo}..{hi}]", 90
        if b == "v" and isinstance(k, ast.Tuple) and ast.unparse(k.elts[0]) == ":" and isinstance(k.elts[1], ast.Constant): return f"{nm}[{k.elts[1].value}]", 90
        if isinstance(b, tuple) and b[0] == "T": return f"{nm}.{x(k, 'i')}", 90
        if isinstance(b, tuple) and b[0] == "D": return f"{nm}[{x(k, 'f')}]", 90
        c = f"{nm}[{ix(k)}]"
        return c, 90

    def bindargs(self, sig, n, cfg=False, pos0=0):
        vals = {}
        for (s, a) in zip(sig, n.args): vals[s[0]] = a
        for k in n.keywords: vals[k.arg] = k.value
        out = ["cfg"] if cfg else []
        for s in sig:
            nm, t = s[0], s[1]
            if t == "skip": continue
            if nm not in vals:
                d = s[2] if len(s) > 2 else "/*TODO missing " + nm + "*/"
                if d.startswith("="): d = self.x(vals[d[1:]], "f")
                out.append(d)
                continue
            a = vals[nm]
            if t == "hair": out.append("false" if isinstance(a, ast.Constant) and a.value is None else "true")
            elif t == "unit":
                u = ast.unparse(a).replace(" ", "")
                if u in ("(0,0,1)", "(0,0,1.0)", "np.array([0,0,1.0])"): out.append("UP")
                elif u.startswith("_n("): out.append(self.x(a, "v"))
                else: out.append(self.x(a, "v", 90) + ".unit()")
            elif t == "opt": out.append("None" if isinstance(a, ast.Constant) and a.value is None else f"Some({self.x(a)})")
            elif t in ("&", "&mut"):
                c = self.x(a, "slice" if isinstance(a, (ast.List, ast.Tuple)) else None)
                isparam = isinstance(a, ast.Name) and a.id in self.params
                if t == "&mut" and isinstance(a, ast.Name): self.mutset.add(self.declid.get(a.id))
                if t == "&mut" and isinstance(a, ast.Attribute): self.mutset.add(self.declid.get(a.value.id))
                out.append(c if isparam and self.rt(self.env.get(a.id, "?")).startswith("&") else f"{t.replace('&mut', '&mut ')}{c}")
            elif t == "J": out.append("&" + self.x(a) if not (isinstance(a, ast.Name) and a.id in self.params) else self.x(a))
            elif t == "?": out.append(self.lam(a, None, True) if isinstance(a, ast.Lambda) else self.x(a))
            elif t == "&4":  # rows of four numbers
                rows = a.elts if isinstance(a, (ast.List, ast.Tuple)) else None
                out.append("&[" + ", ".join("[" + ", ".join(self.x(q, "f") for q in r_.elts) + "]" for r_ in rows) + "]" if rows else "&" + self.x(a))
            elif t == "&row":  # rows of numbers as tuples
                rows = a.elts if isinstance(a, (ast.List, ast.Tuple)) else None
                out.append("&[" + ", ".join("(" + ", ".join(self.x(q, "f") for q in r_.elts) + ")" for r_ in rows) + "]" if rows else "&" + self.x(a))
            elif t == "u": out.append(self.seed(a))
            elif t == "style": out.append(f"Style::{a.value.title().replace('_', '')}" if isinstance(a, ast.Constant) else self.x(a))
            elif t == "arr2": out.append("&[" + ", ".join(self.x(q, "f") for q in a.elts) + "]" if isinstance(a, (ast.List, ast.Tuple)) else "&" + self.x(a))
            elif t == "radii": out.append("&[" + self.x(a, "f") + "]" if self.ty(a) in ("f", "i") else "&" + self.x(a, "slice" if isinstance(a, ast.List) else None))  # one number or one per point
            elif t == "open": out.append("(" + self.x(a, "i"))  # two counts that are a pair in Rust
            elif t == "close": out.append(self.x(a, "i") + ")")
            elif t == "cut": out.append("true" if ast.unparse(a) == "'sub'" else "false")
            elif t == "optref": out.append("None" if isinstance(a, ast.Constant) and a.value is None else f"Some(&{self.x(a)})")
            elif t == "arr4": out.append("[" + ", ".join(self.x(q, "f") for q in a.elts) + "]" if isinstance(a, (ast.List, ast.Tuple)) else self.x(a))
            elif isinstance(a, ast.Lambda) and isinstance(t, tuple): out.append(self.lam(a))
            else: out.append(self.x(a, t))
        return out

    def op(self, n):
        k, p, kk = n.elts
        return f"{k.value}({self.x(p)}, {self.x(kk, 'f')})"

    def call(self, n, want):
        ty, x = self.ty, self.x
        f = ast.unparse(n.func)
        a = n.args
        if isinstance(n.func, ast.Call) and ast.unparse(n.func.func) in ("Noise3", "Noise2"):
            return f"{x(n.func)}.at({x(a[0].value if isinstance(a[0], ast.Starred) else a[0] if len(a) == 1 else ast.Tuple(a, ast.Load()) , 'v')})", 90
        if f in self.points: return x(a[0].value if len(a) == 1 and isinstance(a[0], ast.Starred) else ast.Tuple(a, ast.Load()), "v"), 100
        if f == "np.array" and a and (m := re.fullmatch(r"\[(?:float\()?np\.interp\((.+), (.+?), (?:np\.asarray\()?(\w+(?:\[[^\]]*\])?)\)?\[:, (\w)\]\)\)? for \4 in range\(3\)\]", ast.unparse(a[0]))):
            ip = a[0].elt.args[0] if ast.unparse(a[0].elt.func) == "float" else a[0].elt  # a point of a line of points
            return f"interp3({x(ip.args[0], 'f')}, &{x(ip.args[1])}, &{x(ip.args[2].value if not isinstance(ip.args[2].value, ast.Call) else ip.args[2].value.args[0])})", 90
        if f in ("np.array", "np.asarray"):
            if self.is33(a[0]): return "M3([" + ", ".join("v(" + ", ".join(x(e.elts[j], "f") for e in a[0].elts) + ")" for j in range(3)) + "])", 100
            return self._x(a[0], "v" if self.callty(n) == "v" else want)
        if f == "_n" or f == "np.float32": return x(a[0], "v", 90) + ".unit()", 90
        if f == "np.cross": return f"{x(a[0], 'v', 90)}.cross({x(a[1], 'v')})", 90
        if f == "np.dot": return f"{x(a[0], 'v', 90)}.dot({x(a[1], 'v')})", 90
        if f == "np.linalg.norm":
            if isinstance(a[0], ast.Subscript) and isinstance(a[0].slice, ast.Slice) and ast.unparse(a[0].slice) == ":2":
                q = x(a[0].value, None, 90); return f"{q}[0].hypot({q}[1])", 90
            return x(a[0], "v", 90) + ".len()", 90
        m1 = {"math.sin": "sin", "math.cos": "cos", "math.tan": "tan", "math.radians": "to_radians", "np.radians": "to_radians", "math.degrees": "to_degrees", "math.sqrt": "sqrt", "np.sqrt": "sqrt", "np.sin": "sin",
              "np.cos": "cos", "np.abs": "abs", "abs": "abs", "math.exp": "exp", "np.exp": "exp", "math.floor": "floor", "math.ceil": "ceil", "np.floor": "floor", "math.asin": "asin", "math.acos": "acos", "math.log": "ln", "math.atan": "atan", "np.arcsin": "asin", "np.arccos": "acos"}
        if f == "round" and len(a) == 1: return f"{self.recv(a[0])}.round_ties_even(){' as i64' if want == 'i' else ''}", 90
        if f == "_arclen": return f"arclen(&{x(a[0], 'slice')})", 90
        if f == "np.radians" and isinstance(ty(a[0]), tuple): return f"{self.iter(a[0], None, True)}.map(f64::to_radians).collect::<Vec<_>>()", 90
        if f in m1: return f"{self.recv(a[0])}.{m1[f]}()", 90
        m2 = {"math.hypot": "hypot", "np.hypot": "hypot", "math.atan2": "atan2", "np.arctan2": "atan2"}
        if f in m2 and len(a) == 1 and isinstance(a[0], ast.Starred) and "[:2]" in ast.unparse(a[0]):
            e = ast.parse(ast.unparse(a[0].value).replace("[:2]", ""), mode="eval").body
            return f"{{ let q = {x(e, "v")}; q[0].hypot(q[1]) }}", 100
        if f in m2: return f"{self.recv(a[0])}.{m2[f]}({x(a[1], 'f')})", 90
        if f in ("max", "min", "np.maximum", "np.minimum"):
            nm = f.replace("np.", "")[:3]
            if len(a) == 1 and "decompose" not in ast.unparse(a[0]):
                return f"{self.iter(a[0], None, True)}.fold({'f64::MIN, f64::max' if f == 'max' else 'f64::MAX, f64::min'})", 90
            if len(a) == 1: return f"largest({x(a[0])})", 90
            w = "i" if self.callty(n) == "i" and want != "f" else "f"
            args = list(a)
            if isinstance(args[0], ast.Constant) and not isinstance(args[1], ast.Constant): args = args[1:] + args[:1]
            c = self.recv(args[0]) if w == "f" else x(args[0], "i", 90)
            for q in args[1:]: c += f".{nm}({x(q, w)})"
            return c, 90
        if f == "np.clip": return f"{self.recv(a[0])}.clamp({x(a[1], 'f')}, {x(a[2], 'f')})", 90
        if f == "np.interp" and isinstance(a[0], ast.Call) and ast.unparse(a[0].func) == "np.linspace":
            return f"{x(a[0], 'iter')}.map(|t| interp(t, &{x(a[1], 'slice')}, &{x(a[2], 'slice')})).collect::<Vec<_>>()", 90
        if f == "np.interp": return f"interp({x(a[0], 'f')}, &{x(a[1], 'slice')}, &{x(a[2], 'slice')})", 90
        if f == "np.where":
            return f"if {x(a[0])} {{ {x(a[1], 'f')} }} else {{ {x(a[2], 'f')} }}", 5
        if f in ("np.stack", "np.column_stack") and isinstance(a[0], ast.Call) and "frame" in ast.unparse(a[0].func):
            return f"{{ let (a, b, c) = {x(a[0])}; M3([a, b, c]) }}", 100
        if f in ("np.stack", "np.column_stack") and isinstance(a[0], (ast.Tuple, ast.List)):
            return "M3([" + ", ".join(x(e, "v") for e in a[0].elts) + "])", 100
        if f == "np.eye": return "M3::ID", 100
        if f == "tuple": return self._x(a[0], want)
        if f == "np.zeros" and ast.unparse(a[0]) == "3": return "V3::default()", 100
        if f == "np.arange" and len(a) == 3: return f"arange({', '.join(x(q, 'f') for q in a)}).collect::<Vec<_>>()", 90
        if f == "np.linspace" and any(k.arg == "endpoint" for k in n.keywords):
            m = x(a[2], "i")
            return f"linspace({x(a[0], 'f')}, {x(a[1], 'f')}, {m} + 1).take({m})" + ("" if want == "iter" else ".collect::<Vec<_>>()"), 90
        if f == "np.linspace": return f"linspace({x(a[0], 'f')}, {x(a[1], 'f')}, {x(a[2] if len(a) > 2 else n.keywords[0].value, 'i')})" + ("" if want == "iter" else ".collect::<Vec<_>>()"), 90
        if f == "np.broadcast_to": return self._x(a[0], want)
        if f == "float": return self._x(a[0], "f")
        if f == "int": return f"{x(a[0], None, 75)} as usize", 75
        if f == "len":
            c = x(a[0], None, 90) + ".len()"
            return (c + " as f64", 75) if want == "f" else (c, 90)
        if f == "sum" and isinstance(a[0], (ast.GeneratorExp, ast.ListComp)):
            return x(a[0]).replace(".collect::<Vec<_>>()", ".sum::<f64>()"), 90
        if f == "sum" and len(a) == 2 and ast.unparse(a[1]) == "[]":  # the parts of a pair in one list
            return f"{{ let (a, b) = {x(a[0])}; a.into_iter().chain(b).collect::<Vec<_>>() }}", 100
        if f in ("list",): return self._x(a[0], want)
        t = self.env.get(f) or {"rf": "rf", "rh": "rh", "fp": "pick", "_fp": "pick"}.get(f)
        if f == "config.vox" or t == "voxel": return f"cfg.vox({x(a[0], 'f')})", 90
        if f == "config.min_feature": return "cfg.min_feature()", 90
        if f == "config.fdm_pick" or t == "pick":
            if self.ty(a[0]) in ("f", "i") and (want == "f" or self.callty(n) == "f"): return f"cfg.pick({x(a[0], 'f')}, {x(a[1], 'f')})", 90
            return f"cfg.choose({x(a[0], want)}, {x(a[1], want)})", 90
        if f == "config.fdm_min": return f"cfg.fdm_min({x(a[0], 'f')}, {x(a[1], 'f') if len(a) > 1 else '1.1'})", 90
        if f in ("config.r_feature", "config.r_haft"): return f"cfg.{f[7:]}({x(a[0], 'f')})", 90
        if t == "rh": return f"cfg.r_haft({x(a[0], 'f')})", 90
        if t == "rf": return f"cfg.r_feature({x(a[0], 'f')})", 90
        if f == "rf" and self.undead_rf: return f"rf(cfg, {x(a[0], 'f')})", 90  # 0.04 mm more than r_feature
        if f == "_grounded": return f"grounded({x(a[0])}, {x(a[1], 'f')}, {x(a[2], 'f')})", 90
        if f == "math.copysign": return f"{self.recv(a[0])}.copysign({x(a[1], 'f')})", 90
        if f == "_hull" and f not in self.funcs: return f"Facets({x(a[0], 'v')}, {x(a[1])}.into_iter().zip({x(a[2])}).map(|(n, d)| (n.unit(), d)).collect(), {x(a[3], 'f')})", 90
        if f == "_over": return f"over({x(a[0])}, {x(a[1], 'f')})", 90
        if f == "_largest": return f"largest({x(a[0])})", 90
        if f == "np.full" and len(a) > 1: return f"vec![{x(a[1], 'f')}; {x(a[0], 'i')}]", 100
        if f == "_ops_box":  # round all added parts, with a margin, and as wide as the base
            parts, q = [], a[0]
            while isinstance(q, ast.BinOp): parts.insert(0, q.right); q = q.left
            parts.insert(0, q)
            c = []
            for e in parts:
                if isinstance(e, ast.List) and all(isinstance(t, ast.Tuple) and len(t.elts) == 3 for t in e.elts):
                    c += [f"{x(t.elts[1])}.bbox()" for t in e.elts if ast.unparse(t.elts[0]) == "'add'"]
                else: c.append(f"ops_bounds(&{x(e)})")
            c = "bounds([" + ", ".join(c) + "])" if len(c) > 1 else c[0]
            e, wide = x(a[1], "f"), ast.unparse(a[3])
            box = f"(lo - V3::splat({e}), hi + V3::splat({x(a[2], 'f')}))"
            if wide != "0": box = f"{{ let (lo, hi) = {box}; (lo.min(v(-{x(a[3], 'f')}, -{x(a[3], 'f')}, f64::MAX)), hi.max(v({x(a[3], 'f')}, {x(a[3], 'f')}, f64::MIN))) }}"
            return f"{{ let (lo, hi) = {c}; {box} }}", 100
        if f == "bevel_base": return f"bevel_base({x(a[0], 'f')}, cfg)", 90
        if f == "round":
            c = f"{self.recv(a[0])}.round_ties_even()"
            return (c, 90) if len(a) > 1 or want == "f" else (c + " as usize", 75)
        if f in ("any", "all") and isinstance(a[0], (ast.GeneratorExp, ast.ListComp)) and len(a[0].generators) == 1 and not a[0].generators[0].ifs:
            c = x(a[0])
            if c.endswith(".collect::<Vec<_>>()") and ".map(|" in c:
                i = c.index(".map(|")
                return c[:i] + f".{f}(|" + c[i + 6:-len(".collect::<Vec<_>>()")], 90
        if f == "_mod": return f"modulo({x(a[0], 'f')}, {x(a[1], 'f')})", 90
        if f == "np.sign": return f"{self.recv(a[0])}.signum()", 90
        if f == "math.copysign" and ast.unparse(a[0]) == "1": return f"{self.recv(a[1])}.signum()", 90
        if f in ("_lerp", "lerp") and f not in self.funcs:
            w = "v" if ty(a[0]) == "v" else "f"
            return f"{x(a[0], w, 60)} + ({x(a[1], w, 60)} - {x(a[0], w, 61)}) * {x(a[2], 'f', 71)}", 60
        if f in ("_ik", "ik") and f not in self.funcs: return f"ik({', '.join(x(q, w) for q, w in zip(a, 'vvffv'))})", 90
        if f == "_Cyl" and f not in self.funcs: return f"Cyl::new({', '.join(x(q, w) for q, w in zip(a, 'vvfff'))})", 90
        if f == "_tip": return f"cfg.tip({x(a[0], 'f')})", 90
        if f == "_unlocal":
            pt = self.pt if [self.ty(q) for q in a[1:]] == ["gx", "gy", "gz"] else "v(" + ", ".join(x(q, "f") for q in a[1:]) + ")"
            return f"{x(a[0], None, 90)}.inv({pt})", 90
        if t == "prim" and len(a) == 3 and [self.ty(q) for q in a] == ["gx", "gy", "gz"]: return f"{self.rn(f)}.at({self.pt})", 90
        if t in ("noise3", "crust"):
            args = [ast.unparse(q) for q in a]
            if [self.ty(q) for q in a] == ["gx", "gy", "gz"]: inner = self.pt
            elif len(a) == 1 and isinstance(a[0], ast.Starred): inner = x(a[0].value)
            else: inner = "v(" + ", ".join(x(q, "f") for q in a) + ")"
            return (f"{self.rn(f)}.at({inner})" if t == "noise3" else f"{self.rn(f)}({inner})"), 90
        if t == "noise2": return f"{self.rn(f)}.at({', '.join(x(q, 'f') for q in a)})", 90
        if t in ("cubic", "pchip"): return f"{self.rn(f)}.{'at' if len(a) == 1 else 'slope'}({x(a[0], 'f')})", 90
        if f == "CubicSpline":
            at = f"(0..{ast.unparse(a[0].args[0])}).map(f64::from).collect::<Vec<_>>()" if ast.unparse(a[0]).startswith("range(") else x(a[0], "slice")
            return f"Cubic::new(&{at}, &{x(a[1], 'slice')})", 90
        if f == "PchipInterpolator": return f"Pchip::new({x(a[0])}, {x(a[1])})", 90
        if t == "P" or t == "curve":
            return f"{self.rn(f)}({x(a[0], 'v' if t == 'P' else 'f')})", 90
        if isinstance(t, tuple) and t[0] == "fn":
            nd = next((m for m in walk(self.tree) if isinstance(m, ast.FunctionDef) and m.name == f), None)
            args = list(a)
            if len(a) > 1 and isinstance(a[0], ast.Starred) and isinstance(a[0].value, ast.Name) and len(t) > 3:  # `P(*TREE, 0.5)`
                k = len(t) - 3 - len(a) + 1
                return f"{self.rn(f)}({', '.join([f'{x(a[0].value)}[{i}]' for i in range(k)] + [x(q, 'f') for q in a[1:]])})", 90
            if len(a) == 1 and isinstance(a[0], ast.Starred) and self.ty(a[0].value) == "v": return f"{{ let q = {x(a[0].value)}; {self.rn(f)}(q[0], q[1], q[2]) }}", 100
            nd = nd or next((m.value for m in walk(self.fn) if isinstance(m, ast.Assign) and isinstance(m.targets[0], ast.Name) and m.targets[0].id == f and isinstance(m.value, ast.Lambda)), None)
            if nd:
                ns = [q.arg for q in nd.args.args]
                d = dict(zip(ns[len(ns) - len(nd.args.defaults):], nd.args.defaults)) | {k.arg: k.value for k in n.keywords}
                args += [d[q] for q in ns[len(a):] if q in d]
            def arg(q):
                t = self.ty(q)
                mine = isinstance(q, ast.Name) and q.id in self.params
                if isinstance(t, tuple) and t[0] == "L": return ("" if mine else "&") + x(q, "slice" if isinstance(q, (ast.List, ast.Tuple)) else None)
                if t in ("ops", "field", "rng") and isinstance(q, ast.Name):
                    self.mutset.add(self.declid.get(q.id))
                    return ("" if mine else "&mut ") + x(q)
                return x(q, "v" if t == "v" else "f" if t in ("i", "f") else None)
            return f"{self.rn(f)}({', '.join(map(arg, args))})", 90
        if f == "solve_pose": return x(a[0], None, 90) + ".solve()", 90
        if f == "np.random.default_rng": return f"Rng::new({self.seed(a[0])})", 90
        if f == "OpList": return "Vec::new()", 100
        if f in ("Noise3", "Noise2"): return f"{f}::new({x(a[0], 'f')}, {self.seed(a[1])})", 90
        if f == "Field": return f"Field::new({x(a[0], 'v')}, {x(a[1], 'v')}, {x(a[2], 'f')})", 90
        if f == "field_from_ops":
            pad = next((k.value for k in n.keywords), a[2] if len(a) > 2 else None)
            return f"Field::from_ops(&{x(a[0])}, {x(a[1], 'f')}, {x(pad, 'f') if pad else '0.5'})", 90
        if f == "Local": return f"Local {{ c: {x(a[0], 'v')}, r: {x(a[1])}, s: {x(a[2], 'f') if len(a) > 2 else '1.0'} }}", 100
        if f == "membrane_ops":
            kw = {k.arg: k.value for k in n.keywords}
            for nm, q in zip(("A", "B", "t", "nu", "nv", "scallop", "sag", "hint", "closed", "k"), a): kw[nm] = q
            fl = [f"t: {x(kw['t'], 'f')}", f"nu: {x(kw['nu'], 'i') if 'nu' in kw else 8}"]
            fl += [f"{k_}: {x(kw[k_], w_)}" for k_, w_ in (("nv", "i"), ("scallop", "f"), ("sag", "f"), ("hint", "v"), ("closed", "b"), ("k", "f")) if k_ in kw]
            ref = lambda q: x(q)
            return f"membrane({ref(kw['A'])}, {ref(kw['B'])}, Panel {{ {', '.join(fl)}, ..Panel::default() }})", 90
        if f == "Garment":
            kw = {**dict(zip(("parts", "t", "k", "keep", "holes", "edge_k"), a)), **{k.arg: k.value for k in n.keywords}}
            boxes = lambda q: "vec![" + ", ".join(f"Box::new({x(e)})" for e in q.elts) + "]" if isinstance(q, (ast.List, ast.Tuple)) else x(q)
            c = f"Garment::new(cfg, {boxes(kw['parts'])}, {x(kw['t'], 'f')})"
            if "k" in kw: c += f".blend({x(kw['k'], 'f')})"
            if "keep" in kw and not (isinstance(kw["keep"], ast.Constant) and kw["keep"].value is None): c += f".keep({self.lam(kw['keep'], None, True) if isinstance(kw['keep'], ast.Lambda) else x(kw['keep'])})"
            if "holes" in kw: c += f".holes({boxes(kw['holes'])})"
            if "edge_k" in kw: c += f".edge({x(kw['edge_k'], 'f')})"
            return c, 90
        if f == "Blade":
            kw = {k.arg: k.value for k in n.keywords}
            c = f"&{x(a[0], 'slice')}, &{x(a[1], 'slice')}, {x(a[2], 'f')}, {x(a[3], 'v')}"
            return f"Blade::rounded({c}, {x(kw['rr'], 'f')})" if "rr" in kw else f"Blade::new({c})", 90
        if f == "Tube":
            ex = next((x(k.value) for k in n.keywords if k.arg == "exact"), x(a[2]) if len(a) > 2 else "false")
            rs = a[1]
            return f"Tube::new(&{x(a[0], 'slice')}, &{x(rs, 'slice')}, {ex})", 90
        if f == "FlatCone":
            rr = next((x(k.value, 'f') for k in n.keywords if k.arg == "rr"), x(a[6], 'f') if len(a) > 6 else None)
            fa = a[:6] + [k.value for k in n.keywords if k.arg == "side"]
            c = f"FlatCone::new({', '.join(x(q, w) for q, w in zip(fa, 'vvfffv'))})"
            return c + (f".rounded({rr})" if rr else ""), 90
        if f == "Band":
            kw = {k.arg: k.value for k in n.keywords}
            s = x(kw["side"], "v") if "side" in kw else (x(a[5], "v") if len(a) > 5 else None)
            c = f"Band::new({', '.join(x(q, w) for q, w in zip(a[:5], 'vvfff'))}, {f'Some({s})' if s else 'None'})"
            return c + (f".rounded({x(kw['rr'], 'f')})" if "rr" in kw else ""), 90
        if f == "Dress":
            names = "c rx ry z_top z_bot flare folds hem_amp bead ragged seed yaw hollow hollow_h back_bulge".split()
            kw = {**dict(zip(names, a)), **{k.arg: k.value for k in n.keywords}}
            g = lambda k, d: x(kw[k], "f") if k in kw else d
            fo = ", ".join(x(q, "f") for q in kw["folds"].elts) if "folds" in kw else "0.25, 10.0"
            c = (f"Dress {{ c: {x(kw['c'], 'v')}, rx: {g('rx', '')}, ry: {g('ry', '')}, z_top: {g('z_top', '')}, z_bot: {g('z_bot', '')}, flare: {g('flare', '0.3')}, "
                 f"folds: ({fo}), hem_amp: {g('hem_amp', '0.25')}, bead: {g('bead', '0.25')}, back_bulge: {g('back_bulge', '0.0')} }}")
            if not {"ragged", "yaw", "hollow"} & set(kw): return c, 90
            return f"Gown::new({c}, {g('ragged', '0.0')}, {x(kw['seed']) if 'seed' in kw else 0}, {g('yaw', '0.0')}, ({g('hollow', '0.0')}, {g('hollow_h', '0.0')}))", 90
        if f == "_FlatEllipse": return f"flat_ellipse({', '.join(x(q, w) for q, w in zip(a, 'vvvvfff'))})", 90
        if f in CLS:
            nm, sig, kind = CLS[f]
            args = self.bindargs(sig, n)
            if kind == "slab": return f"Slab([{', '.join(args[:3])}], {args[3]})", 90
            return f"{nm}({', '.join(args)})", 90
        if isinstance(n.func, ast.Name) and n.func.id in self.funcs:
            g = self.funcs[n.func.id]
            args = self.bindargs(g["sig"], n, g["cfg"])
            return f"{g['rn']}({', '.join(args)})", 90
        if f == "Loft" and self.imports.get(f) == "detailed.loft": return self.loft(n), 90
        if f == "rot_matrix" and isinstance(a[0], ast.Starred):
            return f"{{ let r = {x(a[0].value, 'v')}; rot(r[0], r[1], {x(a[1].value if isinstance(a[1], ast.Starred) else a[1]) if len(a) > 1 else 'r[2]'}) }}", 100
        if f == "_perp" and f not in self.funcs:
            axis = x(a[1], 'v', 90)  # `V3::perp` wants a unit axis
            return f"{x(a[0], 'v', 90)}.perp({axis if axis.endswith('.unit()') else axis + '.unit()'})", 90
        if f == "_flap" and f not in self.funcs:
            nms = ("top", "s", "n", "L", "w0", "w1", "t", "amp", "nf", "seed", "cup", "lean", "jag")
            kw = {k.arg: x(k.value, "f") for k in n.keywords} | {nm: x(q, "v" if nm in ("top", "s", "n") else None if nm == "seed" else "f") for nm, q in zip(nms, a)}
            hang = ", ".join(f"{nm}: {kw[nm]}" for nm in nms[10:] if nm in kw)
            rest = "" if all(nm in kw for nm in nms[10:]) else ("..Default::default()" if not hang else ", ..Default::default()")
            return f"ghoul::flap({kw['top']}, {kw['s']}, {kw['n']}, ({kw['L']}, {kw['w0']}, {kw['w1']}), {kw['t']}, ({kw['amp']}, {kw['nf']}), {kw['seed']}, ghoul::Hang {{ {hang}{rest} }})", 90
        if self.special(f) and self.special(f)[0] == "":
            g = f.split(".")[-1]
            return (self.robed_call(g, n) if g in ("leg", "robe", "cloth", "_folded") else self.gathered(g, n)), 90
        if f in FN or self.special(f):
            nm, sig, ret, c = self.special(f) or FN[f]
            if nm == "STRANDS":
                q = self.bindargs(sig, n, c)
                return f"LockFur::new({', '.join(q[:7])}).strands(cfg, {', '.join(q[6:])})", 90
            return f"{nm}({', '.join(self.bindargs(sig, n, c))})", 90
        if isinstance(n.func, ast.Attribute):
            o, m = ty(n.func.value), n.func.attr
            r = x(n.func.value, None, 90)
            if o == "rng":
                rn = r
                if isinstance(n.func.value, ast.Name): self.mutset.add(self.declid.get(n.func.value.id))
                kw = {k.arg: k.value for k in n.keywords}
                size = kw.get("size", a[2] if len(a) > 2 else None)
                if m == "uniform":
                    if not a and size is None: return f"{rn}.unit()", 90
                    lo, hi = (x(a[0], "f"), x(a[1], "f")) if a else ("0.0", "1.0")
                    if size is not None:
                        if ast.unparse(size) == "3": return f"V3(std::array::from_fn(|_| {rn}.uniform({lo}, {hi})))", 90
                        return f"{rn}.uniforms({lo}, {hi}, {x(size, 'i')})", 90
                    return f"{rn}.uniform({lo}, {hi})", 90
                if m == "lognormal": return f"{rn}.normal({x(a[0], 'f')}, {x(a[1], 'f')}).exp()", 90
                if m == "random": return f"{rn}.unit()", 90
                if m == "normal":
                    lo, hi = (x(a[0], "f") if a else "0.0"), (x(a[1], "f") if len(a) > 1 else "1.0")
                    return (f"{rn}.normal3({lo}, {hi})" if size is not None else f"{rn}.normal({lo}, {hi})"), 90
                if m == "integers":
                    lo, hi = (x(a[0], "i"), x(a[1], "i")) if len(a) > 1 else ("0", x(a[0], "i"))
                    hi = hi if hi.isdigit() else f"({hi}) as i64"
                    c = f"{rn}.integers({lo}, {hi})"
                    return (c + (" as f64" if want == "f" else " as usize")), 75
                if m == "choice" and "p" in kw:
                    w = kw["p"].left if isinstance(kw["p"], ast.BinOp) and "sum()" in ast.unparse(kw["p"]) else kw["p"]
                    i = f"{rn}.weighted(&{x(w, 'arr')})"
                    return (i if ast.unparse(a[0]).startswith("len(") else f"{x(a[0], 'arr')}[{i}]"), 90
                if m == "choice": return f"{rn}.choice(&{x(a[0], 'arr')})", 90
            if m == "surface_point":
                tm = next((k.value for k in n.keywords), a[2] if len(a) > 2 else None)
                return f"{r}.surface_point({x(a[0], 'v')}, {x(a[1], 'v')}, {x(tm, 'f') if tm else '40.0'})", 90
            if m == "to_manifold": return f"{r}.to_solid()?", 90
            if m == "sample": return f"{r}.sample({x(a[0])})", 90
            if o == "loft" and m == "surf":
                return f"{r}.surf({', '.join(self.bindargs(F(('t', 'f'), ('ang', 'f'), ('sx', 'f', '1.0'), ('out', 'f', '0.0')), n))})", 90
            if o == "loft" and m == "at": return f"{r}.station({x(a[0], 'f')})", 90
            if o == "local":
                return f"{r}.{'cuboid' if m == 'box' else m}({', '.join(self.bindargs(LOCALM[m], n))})", 90
            if m == "astype" or m == "copy": return self._x(n.func.value, want)
            if m == "bbox": return f"{r}.bbox()", 90
            if m == "fill_voids": return f"{r}.fill_voids()", 90
            if m == "volume": return f"{r}.volume()", 90
        return f"TODO_{f}({', '.join(x(q) for q in a)}{''.join(', /*' + k.arg + '*/ ' + x(k.value) for k in n.keywords)})", 90

    def gathered(self, f, n):
        """Constructors and helpers whose arguments are arranged differently in Rust."""
        x = self.x
        names = {"Loft": "rows up n cap blade strand", "tube": "f pts r k op", "grad": "f p", "Disc": "a b ra rb ease", "Plate": "c u v pts t te bevel edge_mask rr",
                 "cloth_noise": "f J seed amp cell keep_clear", "SideDrape": "sx y0 half_top half_bot y_top y_bot z_top z_bot t seed lam fold phase", "AxeBlade": "T d e n V t_eye t_body b_body te bevel seed",
                 "Union": "prims k", "Skirt": "c rx ry z_top z_bot t flare open0 open1 folds hem_amp vent yaw", "layer": "f sops cut", "shell_panel": "f t region lo hi k taper",
                 "mail_texture": "f where c axis ref pitch amp", "hair_clumps": "P s rng n whorl fringe length r0 lift cranium", "Drape": "x0 half_top half_bot y_top y_bot z_top z_bot t seed lam fold phase"}[f].split()
        kw = {**dict(zip(names, n.args)), **{k.arg: k.value for k in n.keywords}}
        g = lambda k, d: x(kw[k], "f") if k in kw else d
        param = lambda q: isinstance(q, ast.Name) and q.id in self.params
        def fld(q):
            if isinstance(q, ast.Name): self.mutset.add(self.declid.get(q.id))
            return x(q) if param(q) else "&mut " + x(q)
        none = lambda k: k not in kw or isinstance(kw[k], ast.Constant) and kw[k].value is None
        if f == "Union":
            q = kw["prims"]
            parts = ", ".join(f"Box::new({x(e)})" for e in q.elts) if isinstance(q, (ast.List, ast.Tuple)) else None
            return f"Union({'vec![' + parts + ']' if parts else x(q) + '.into_iter().map(|q| Box::new(q) as Box<dyn Prim>).collect()'}, {g('k', '0.0')})"
        if f == "Skirt":
            out = [f"flare: {g('flare', '')}"] if "flare" in kw else []
            if "open0" in kw or "open1" in kw: out.append(f"open: ({g('open0', '0.35')}, {g('open1', '0.9')})")
            if "folds" in kw: out.append(f"folds: ({x(kw['folds'].elts[0], 'f')}, {x(kw['folds'].elts[1], 'f')})")
            out += [f"{q}: {g(q, '')}" for q in ("hem_amp", "vent", "yaw") if q in kw]
            base = f"Skirt::new({x(kw['c'], 'v')}, {', '.join(g(q, '') for q in ('rx', 'ry', 'z_top', 'z_bot', 't'))})"
            return f"Skirt {{ {', '.join(out)}, ..{base} }}" if out else base
        if f == "layer":
            cut = x(kw["cut"]) if "cut" in kw else "|_, d| d"
            q = kw["sops"]
            return f"Layer::over({fld(kw['f'])}, &{'[' + ', '.join(x(e) for e in q.elts) + ']' if isinstance(q, ast.List) else x(q)}, {cut})"
        if f == "shell_panel":
            tail = f"{x(kw['region'])}, {x(kw['lo'], 'v')}, {x(kw['hi'], 'v')}, {g('k', '0.06')})"
            t = g("t", "")
            return f"outfit::feathered_panel({fld(kw['f'])}, |p: V3| {t} * {x(kw['taper'])}(p), {tail}" if "taper" in kw else f"outfit::shell_panel({fld(kw['f'])}, {t}, {tail}"
        if f == "mail_texture":
            return f"garb::mail({fld(kw['f'])}, {x(kw['where'])}, {x(kw['c'], 'v')}, {x(kw['axis'], 'v')}, {x(kw['ref'], 'v')}, {g('pitch', '')}, {g('amp', '')})" + ("/* TODO " + ", ".join(k for k in kw if k in ("width", "band")) + " */" if "width" in kw or "band" in kw else "")
        if f == "hair_clumps":
            pair = lambda q: f"({x(q.elts[0], 'v' if self.ty(q.elts[0]) == 'v' else 'f')}, {x(q.elts[1], 'v' if self.ty(q.elts[1]) == 'v' else 'f')})"
            out = [f"n: {x(kw['n'], 'i')}"] if "n" in kw else []
            if "whorl" in kw: out.append(f"whorl: {x(kw['whorl'], 'v')}")
            if "fringe" in kw: out.append(f"fringe: {x(kw['fringe'])}")
            if "length" in kw: out.append(f"length: {pair(kw['length'])}")
            if "r0" in kw: out.append(f"r: {g('r0', '')}")
            if "lift" in kw: out.append(f"lift: {g('lift', '')}")
            if "cranium" in kw: out.append(f"cranium: {pair(kw['cranium'])}")
            q = kw["rng"]
            return f"Tufts {{ {', '.join(out)}{', ' if out and len(out) < 7 else ''}{'..Tufts::default()' if len(out) < 7 else ''} }}.ops(cfg, {x(kw['P'])}, {g('s', '')}, {x(q) if param(q) else '&mut ' + x(q)})"
        if f == "AxeBlade":
            return (f"AxeBlade::new({', '.join(x(kw[q], 'v') for q in 'Tden')}, &{x(kw['V'])}, ({', '.join(g(q, '') for q in ('t_eye', 't_body', 'b_body'))}), ({g('te', '')}, {g('bevel', '')}), {self.seed(kw['seed'])})")
        if f == "SideDrape":
            return (f"SideDrape({g('sx', '')}, {g('y0', '')}, garb::Drape::new(0.0, ({g('half_top', '')}, {g('half_bot', '')}), ({g('y_top', '')}, {g('y_bot', '')}), ({g('z_top', '')}, {g('z_bot', '')}), {g('t', '')}, "
                    f"{self.seed(kw['seed'])}, ({g('lam', '1.7')}, {g('fold', '0.5')}, {g('phase', '0.0')})))")
        if f == "grad": return f"{x(kw['f'])}.normal({x(kw['p'], 'v')})"
        if f == "Loft":
            rows = "&" + x(kw["rows"], "slice")
            c = f"Loft::free({rows}, {x(kw['n'], 'i') if 'n' in kw else 14})" if none("up") else f"Loft::new({rows}, {x(kw['up'], 'v')}, {x(kw['n'], 'i') if 'n' in kw else 14})"
            if "cap" in kw: c += f".cap({x(kw['cap'], 'f')})"
            return c + (f".blade({g('strand', '0.0')})" if "blade" in kw else "")
        if f == "tube":
            one = self.ty(kw["r"]) in ("f", "i")
            cut = "true" if "op" in kw and ast.unparse(kw["op"]) == "'sub'" else "false"
            return f"biped::{'tube_even' if one else 'tube'}({fld(kw['f'])}, &{x(kw['pts'], 'slice')}, {x(kw['r'], 'f') if one else '&' + x(kw['r'], 'slice')}, {g('k', '0.08')}, {cut})"
        if f == "Disc":
            ra = x(kw["ra"], "f")
            return f"disc({x(kw['a'], 'v')}, {x(kw['b'], 'v')}, {ra}, {ra if none('rb') else x(kw['rb'], 'f')}, {g('ease', '0.1')})"
        if f == "Plate":
            pts = "[" + ", ".join("[" + ", ".join(x(e, "f") for e in q.elts) + "]" for q in kw["pts"].elts) + "]" if isinstance(kw["pts"], (ast.List, ast.Tuple)) and all(isinstance(q, (ast.List, ast.Tuple)) for q in kw["pts"].elts) else x(kw["pts"])
            mask = "None" if none("edge_mask") else f"Some(&{x(kw['edge_mask'], 'slice')})"
            return f"Plate::new({x(kw['c'], 'v')}, {x(kw['u'], 'v')}, {x(kw['v'], 'v')}, &{pts}, {g('t', '')}, {'None' if none('te') else 'Some(' + g('te', '') + ')'}, {g('bevel', '0.0')}, {mask}, {g('rr', '0.05')})"
        if f == "cloth_noise":
            return f"garb::cloth_noise({fld(kw['f'])}, {self.seed(kw['seed'])}, {g('amp', '0.05')}, {g('cell', '1.4')}, &{x(kw['keep_clear'], 'slice').replace('vec!', '') if 'keep_clear' in kw else '[]'})"
        return (f"garb::Drape::new({g('x0', '')}, ({g('half_top', '')}, {g('half_bot', '')}), ({g('y_top', '')}, {g('y_bot', '')}), ({g('z_top', '')}, {g('z_bot', '')}), {g('t', '')}, "
                f"{self.seed(kw['seed'])}, ({g('lam', '1.7')}, {g('fold', '0.5')}, {g('phase', '0.0')}))")

    def robed_call(self, f, n):
        """The functions of the robed figures that take their settings in a struct in Rust."""
        x = self.x
        names = {"leg": "f hip kn an fwd ground s thin", "robe": "st n amp rag seed twist", "cloth": "top bot wave n half rag seed belly out size",
                 "_folded": "pts rs amp n twist seed m soft"}[f].split()
        kw = {**dict(zip(names, n.args)), **{k.arg: k.value for k in n.keywords}}
        g = lambda k, d: x(kw[k], "f") if k in kw else d
        pts = lambda k: ("" if isinstance(kw[k], ast.Name) and kw[k].id in self.params else "&") + x(kw[k], "slice")
        rows = lambda q: "&[" + ", ".join("[" + ", ".join(x(e, "f") for e in r.elts) + "]" for r in q.elts) + "]" if isinstance(q, (ast.List, ast.Tuple)) else "&" + x(q)
        if f == "leg":
            fwd = kw["fwd"]
            fwd = f"v({x(fwd.elts[0], 'f')}, {x(fwd.elts[1], 'f')}, 0.0)" if isinstance(fwd, ast.Tuple) else x(fwd, "v")
            fld = x(kw["f"]) if isinstance(kw["f"], ast.Name) and kw["f"].id in self.params else "&mut " + x(kw["f"])
            return f"robed::leg(cfg, {fld}, [{x(kw['hip'], 'v')}, {x(kw['kn'], 'v')}, {x(kw['an'], 'v')}], {fwd}, {g('ground', '')}, {g('s', '1.0')}, {g('thin', '1.0')})"
        if f == "robe":
            amp = rows(kw["amp"]) if "amp" in kw else "&[[0.0, 0.3], [30.0, 0.1]]"
            return f"robed::robe({rows(kw['st'])}, {g('n', '11.0')}, {amp}, {g('rag', '0.0')}, {g('seed', '0.0')}, {g('twist', '0.0')})"
        if f == "_folded":
            m = x(kw["m"], "i") if "m" in kw else "8"
            return f"robed::folded({pts('pts')}, {pts('rs')}, {pts('amp')}, {m}, Folds {{ n: {g('n', '')}, twist: {g('twist', '0.0')}, seed: {g('seed', '0.0')}, soft: {g('soft', '0.0')} }})"
        some = [f"{k}: {x(kw[k], 'v' if k == 'out' else 'f')}" for k in ("wave", "n", "rag", "seed", "belly", "out", "size") if k in kw]
        if "half" in kw and not (isinstance(kw["half"], ast.Constant) and kw["half"].value is None): some.append(f"half: Some({g('half', '')})")
        rest = "" if len(some) == 8 else "..Drape::default()"
        return f"yokai::cloth(cfg, {pts('top')}, {pts('bot')}, &Drape {{ {', '.join([*some, rest] if rest else some)} }})"

    FM = "sin|cos|tan|abs|powi|powf|sqrt|exp|to_radians|to_degrees|clamp|max|min|hypot|atan2|floor|ln"

    def typed(self, it, pat, body):
        """a list written out needs one typed number when a method is called on its items"""
        if not it.startswith("["): return it
        ns = re.findall(r"[a-z_][a-z0-9_]*", pat)
        if not any(re.search(rf"(?<![\w.]){q}\.({self.FM})\(", body) for q in ns): return it
        dep, end = 0, None
        for i, c in enumerate(it[1:], 1):
            if c in "([": dep += 1
            if c in ")]": dep -= 1
            if (c == "," and dep == 0) or dep < 0: end = i; break
        return re.sub(r"(?<![\w.])(\d+\.\d+)(?![\w.])", r"\1_f64", it[:end]) + it[end:]

    # ---------- iteration
    def usedindex(self, name, body):
        for s in body if isinstance(body, list) else [body]:
            for m in walk(s):
                if isinstance(m, ast.Subscript) and self.env.get(getattr(m.value, "id", None)) != "J":
                    if isinstance(m.slice, (ast.Tuple,)) and isinstance(m.slice.elts[0], ast.Constant) and isinstance(m.slice.elts[0].value, str): continue
                    if any(isinstance(q, ast.Name) and q.id == name for q in walk(m.slice)): return True
                if isinstance(m, ast.BinOp) and isinstance(m.op, ast.Mod) and any(isinstance(q, ast.Name) and q.id == name for q in walk(m.left)): return True
                if isinstance(m, ast.Compare) and any(isinstance(o, (ast.In, ast.NotIn)) for o in m.ops) and any(isinstance(q, ast.Name) and q.id == name for q in walk(m.left)): return True
                if isinstance(m, ast.Call) and ast.unparse(m.func) == "range" and any(isinstance(q, ast.Name) and q.id == name for q in walk(m)): return True
                if isinstance(m, (ast.IfExp, ast.If)) and isinstance(m.test, ast.Name) and m.test.id == name: return True
                if isinstance(m, ast.BinOp) and isinstance(m.op, (ast.Add,)) and self.ty(m) == "u" : return True
        return False

    def iter(self, n, target, val=False):
        """code of an iterable; val: an iterator expression, otherwise what follows `in`"""
        x, ty = self.x, self.ty
        f = ast.unparse(n.func) if isinstance(n, ast.Call) else ""
        if f == "range":
            a = n.args
            c = f"0..{x(a[0], 'i', 60)}" if len(a) == 1 else f"{x(a[0], 'i', 60)}..{x(a[1], 'i', 60)}"
            if len(a) > 2: return f"({c}).step_by({x(a[2], 'i')})"
            return f"({c})" if val else c
        if f == "enumerate":
            return self.iter(n.args[0], None, True) + ".enumerate()"
        if f == "reversed": return self.iter(n.args[0], None, True) + ".rev()"
        if f == "zip":
            u = [ast.unparse(q) for q in n.args]
            if len(u) == 2 and ((u[0] + "[1:]" == u[1]) or (u[0].endswith("[:-1]") and u[0][:-5] + "[1:]" == u[1])):
                nm = x(n.args[1].value, None, 90)
                return f"{nm}.windows(2).map(|w| (w[0], w[1]))"
            c = self.iter(n.args[0], None, True)
            for q in n.args[1:]: c += f".zip({self.iter(q, None, True)})"
            return c
        if f == "np.linspace" or isinstance(n, ast.Subscript) and ast.unparse(n).startswith("np.linspace"): return x(n, "iter")
        if isinstance(n, (ast.Tuple, ast.List)):
            c = x(n, "arr")
            if ty(n) == "v": c = "[" + c[2:-1] + "]"
            return c + ".into_iter()" if val else c
        if isinstance(n, ast.Subscript) and isinstance(n.slice, ast.Slice) and isinstance(n.slice.step, ast.Constant):
            whole = ast.Subscript(n.value, ast.Slice(n.slice.lower, n.slice.upper, None), n.ctx) if n.slice.lower or n.slice.upper else n.value
            return self.iter(ast.copy_location(whole, n), None, True) + f".step_by({n.slice.step.value})"
        t = ty(n)
        if isinstance(n, ast.ListComp): return x(n, None, 90).replace(".collect::<Vec<_>>()", "") if val else x(n, None, 90)
        if isinstance(n, ast.Call): return x(n, None, 90) + (".into_iter()" if val else "")
        if t == "v": return x(n, None, 90) + ".0" + (".into_iter()" if val else "")
        if isinstance(n, ast.Name) and n.id in self.consts and n.id not in self.env: return x(n, None, 90) + ".iter().copied()"
        if isinstance(t, tuple) and t[0] == "L" and (t[1] == "ops" or isinstance(t[1], tuple) and t[1][0] == "L" and not (isinstance(t[1][1], str) and t[1][1] == "f" and not isinstance(n, ast.Name))) and not self.smallitems(n): return x(n, None, 90) + ".iter()"
        return x(n, None, 90) + ".iter().copied()"

    def smallitems(self, n):
        """a list written out as tuples: its items are arrays, which can be copied"""
        nm = next((m.id for m in walk(n) if isinstance(m, ast.Name)), None)
        for m in walk(self.fn):
            if isinstance(m, ast.Assign) and isinstance(m.targets[0], ast.Name) and m.targets[0].id == nm and isinstance(m.value, (ast.List, ast.Tuple)) and m.value.elts: return isinstance(m.value.elts[0], ast.Tuple)
            if isinstance(m, ast.Call) and ast.unparse(m.func) == f"{nm}.append": return isinstance(m.args[0], ast.Tuple)
        return False

    def bind(self, tgt, t, scope):
        """declare a pattern; returns its code"""
        if isinstance(tgt, ast.Name):
            if t == "i" and scope is not None and not self.usedindex(tgt.id, scope):
                pass
            self.env[tgt.id] = t
            self.declid[tgt.id] = None
            used = scope is None or any(isinstance(m, ast.Name) and m.id == tgt.id for s in (scope if isinstance(scope, list) else [scope]) for m in walk(s) if m is not tgt)
            return self.rn(tgt.id) if tgt.id != "_" and used else "_"
        n = len(tgt.elts)
        if isinstance(t, tuple) and t[0] == "T": ts = list(t[1:])
        elif t == "v": ts = ["f"] * 3
        elif isinstance(t, tuple) and t[0] == "L": ts = [t[1]] * n
        elif t == "op": ts = ["str", "prim", "f"]
        else: ts = ["?"] * n
        ts += ["?"] * (n - len(ts))
        ps = [self.bind(e, q, scope) for e, q in zip(tgt.elts, ts)]
        if isinstance(t, tuple) and t[0] == "L": return "[" + ", ".join(ps) + "]"
        if t == "v": return "V3([" + ", ".join(ps) + "])"
        return "(" + ", ".join(ps) + ")"

    # ---------- statements
    def decl(self, name, t):
        self.uid += 1
        self.env[name] = t
        self.declid[name] = self.uid
        self.declblock[name] = self.blocks[-1]
        return f"let \x01{self.uid}\x02{self.rn(name)}"

    def parameter(self, name):
        """A parameter, which the function may assign to."""
        self.uid += 1
        self.declid[name], self.declblock[name] = self.uid, "parameter"
        return f"\x01{self.uid}\x02{self.rn(name)}"

    def reads_after(self, name, stmt):
        """is this assignment inside a nested block, to an outer variable that is read later or in the next loop round?"""
        blk = self.declblock.get(name)
        if blk is None or blk == self.blocks[-1] or blk == "parameter" and len(self.blocks) == self.level or name not in self.env: return False
        for m in walk(self.fn):
            if isinstance(m, ast.AugAssign): m = m.target
            elif not (isinstance(m, ast.Name) and isinstance(m.ctx, ast.Load)): continue
            if isinstance(m, ast.Name) and m.id == name:
                if m.lineno > self.blockend[-1] and not self.set_anew(m, self.blockend[-1] + 1): return True
                if any(a <= m.lineno <= stmt.end_lineno and not self.set_anew(m, a) for a, _ in self.loops): return True
        return False

    def set_anew(self, m, since):
        """Whether the name read at `m` always gets a new value between line `since` and there."""
        up = getattr(self.fn, "_up", None)
        if up is None: up = self.fn._up = {c: q for q in walk(self.fn) for c in ast.iter_child_nodes(q)}
        at = m
        while at is not self.fn:
            inner, at = at, up[at]
            if isinstance(at, (ast.For, ast.comprehension)) and inner is not at.iter and at.target.lineno >= since and any(isinstance(q, ast.Name) and q.id == m.id for q in walk(at.target)): return True
            if isinstance(at, (ast.ListComp, ast.GeneratorExp, ast.SetComp, ast.DictComp)) and any(q.id == m.id for g in at.generators for q in walk(g.target) if isinstance(q, ast.Name)) and not any(m in walk(g.iter) for g in at.generators[:1]): return True
            if isinstance(at, (ast.Lambda, ast.FunctionDef)) and at is not self.fn and any(q.arg == m.id for q in at.args.args) and m not in [n for d in at.args.defaults for n in walk(d)]: return True
            for body in (getattr(at, k, None) for k in ("body", "orelse")):
                if not isinstance(body, list) or inner not in body: continue
                for q in body[:body.index(inner)]:  # in the same block, before it: a plain assignment
                    if isinstance(q, ast.Assign) and q.lineno >= since and any(isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store) and n.id == m.id for g in q.targets for n in walk(g)) and not any(isinstance(n, ast.Name) and n.id == m.id for n in walk(q.value)): return True
        return False

    def lead(self, s, ind):
        """comments above and beside a statement"""
        out, tail = [], ""
        for ln in range(self.lastline + 1, s.lineno):
            c = self.comments.get(ln)
            if c and ln not in self.used_comments:
                self.used_comments.add(ln)
                out.append(f"{ind}// {c[1]}")
        end = s.body[0].lineno - 1 if hasattr(s, "body") and isinstance(s.body, list) and s.body[0].lineno > s.lineno else s.end_lineno
        for ln in range(s.lineno, end + 1):
            c = self.comments.get(ln)
            if c and ln not in self.used_comments:
                self.used_comments.add(ln)
                tail += (" " if tail else "") + c[1]
        self.lastline = max(self.lastline, end)
        return out, tail

    def block(self, body, ind, loop=None):
        self.blocks.append(object())
        self.blockend.append(max(s.end_lineno for s in body))
        if loop: self.loops.append(loop)
        env, dc, db = dict(self.env), dict(self.declid), dict(self.declblock)
        out = []
        i = 0
        while i < len(body):
            s = body[i]
            pre, tail = self.lead(s, ind)
            r = self.optpat(body, i, ind)
            if r is not None:
                lines, used = r
                i += used
            else:
                try: lines = self.stmt(s, ind)
                except Exception as ex: lines = [f"{ind}TODO_ERR!({ast.unparse(s)}); // {ex!r}"]
                i += 1
            if tail and lines:
                if hasattr(s, "body") and lines[0].rstrip().endswith("{"):
                    lines.insert(1, f"{ind}    // {tail}")
                elif len(lines) == 1 and len(lines[0]) + len(tail) < 125: lines[-1] += f" // {tail}"
                else: pre.append(f"{ind}// {tail}")
            out += pre + lines
        self.env, self.declid, self.declblock = env, dc, db
        self.blocks.pop(); self.blockend.pop()
        if loop: self.loops.pop()
        return out

    def optpat(self, body, i, ind):
        s = body[i]
        if isinstance(s, ast.Assign) and ast.unparse(s.value).endswith(".decompose()") and i + 1 < len(body) and isinstance(body[i + 1], ast.If) and "max(" in ast.unparse(body[i + 1]):
            m = s.value.func.value
            return [f"{ind}{self.decl(m.id, 'manifold')} = largest({self.x(m)});"], 2
        if not (isinstance(s, ast.Assign) and len(s.targets) == 1 and isinstance(s.targets[0], ast.Name) and self.ty(s.value) == "optv" and i + 1 < len(body)): return None
        nm, nx = s.targets[0].id, body[i + 1]
        if not (isinstance(nx, ast.If)): return None
        t = ast.unparse(nx.test)
        e = self.x(s.value)
        if t == f"{nm} is None" and not nx.orelse:
            last = nx.body[-1]
            if len(nx.body) == 1 and (isinstance(last, ast.Continue) or isinstance(last, ast.Return) and last.value is None):
                return [f"{ind}{self.decl2(nm, 'v', 'Some')} = {e} else {{ {'continue' if isinstance(last, ast.Continue) else 'return'} }};"], 2
        if isinstance(nx.test, ast.BoolOp) and ast.unparse(nx.test.values[0]) == f"{nm} is None" and not nx.orelse and isinstance(nx.body[-1], ast.Continue):
            h = [f"{ind}{self.decl2(nm, 'v', 'Some')} = {e} else {{ continue }};"]
            c = " || ".join(self.cond(q) for q in nx.test.values[1:])
            return h + [f"{ind}if {c} {{", f"{ind}    continue;", ind + "}"], 2
        if isinstance(nx.test, ast.BoolOp) and ast.unparse(nx.test.values[0]) == f"{nm} is not None" and not nx.orelse and isinstance(nx.test.op, ast.And):
            env = dict(self.env)
            self.env[nm] = "v"; self.declid[nm] = None
            c = " && ".join(self.cond(q) for q in nx.test.values[1:])
            h = [f"{ind}if let Some({self.rn(nm)}) = {e} {{", f"{ind}    if {c} {{"] + self.block(nx.body, ind + "        ") + [ind + "    }", ind + "}"]
            self.env = env
            return h, 2
        if t == f"{nm} is not None" and not nx.orelse and not any(isinstance(m, ast.Name) and m.id == nm for q in body[i + 2:] for m in walk(q)):
            env = dict(self.env)
            self.env[nm] = "v"; self.declid[nm] = None
            h = [f"{ind}if let Some({self.rn(nm)}) = {e} {{"] + self.block(nx.body, ind + "    ") + [ind + "}"]
            self.env = env
            return h, 2
        return None

    def decl2(self, nm, t, wrap):
        d = self.decl(nm, t)
        return "let Some(" + d[4:] + ")"

    def gridexpr(self, n):
        return self.x(n, "f")

    def stmt(self, s, ind):
        x, ty = self.x, self.ty
        u = ast.unparse(s)
        if isinstance(s, (ast.Global, ast.Import, ast.ImportFrom, ast.Pass)): return []
        if isinstance(s, ast.Expr):
            if isinstance(s.value, ast.Constant): return []
            c = s.value
            if isinstance(c, ast.Call) and ast.unparse(c.func) == "print": return []
            if isinstance(c, ast.Call) and isinstance(c.func, ast.Attribute):
                o, m = c.func.value, c.func.attr
                ot = ty(o)
                if isinstance(o, ast.Name) and m in ("append", "extend", "add", "sub", "apply", "apply_ops", "insert"): self.mutset.add(self.declid.get(o.id))
                r = x(o, None, 90)
                kw = {k.arg: k.value for k in c.keywords}
                if m == "append":
                    if ot == ("L", "?"): self.env[o.id] = "ops" if ty(c.args[0]) == "op" else ("L", "f" if ty(c.args[0]) == "i" else ty(c.args[0]))
                    return [f"{ind}{r}.push({x(c.args[0], 'f' if ty(c.args[0]) == 'i' else None)});"]
                if m == "extend": return [f"{ind}{r}.extend({x(c.args[0])});"]
                if m in ("add", "sub"):
                    k = kw.get("k", c.args[1] if len(c.args) > 1 else None)
                    kk = x(k, "f") if k is not None else "0.0"
                    if ot == "ops": return [f"{ind}{r}.push({m}({x(c.args[0])}, {kk}));"]
                    return [f"{ind}{r}.{m}({x(c.args[0])}, {kk});"]
                if m == "apply_ops":
                    a = c.args[0]
                    pre = []
                    if isinstance(a, ast.BinOp):
                        parts = []
                        while isinstance(a, ast.BinOp): parts.insert(0, a.right); a = a.left
                        self.mutset.add(self.declid.get(getattr(a.value if isinstance(a, ast.Attribute) else a, "id", None)))
                        for q in parts: pre.append(f"{ind}{x(a)}.extend({x(q)});")
                    return pre + [f"{ind}{r}.apply_ops({'' if isinstance(a, ast.Name) and a.id in self.params else '&'}{x(a)});"]
            return [f"{ind}{x(c)};"]
        if isinstance(s, ast.AugAssign):
            if isinstance(s.target, ast.Name): self.mutset.add(self.declid.get(s.target.id))
            t = x(s.target)
            tt = ty(s.target)
            if tt == ("L", "?") and isinstance(s.target, ast.Name):
                vt = ty(s.value); tt = self.env[s.target.id] = vt if vt != ("L", "?") else tt
            if tt == "ops" or (isinstance(tt, tuple) and tt[0] == "L"):
                parts, a = [], s.value
                while isinstance(a, ast.BinOp) and ty(a) == "ops": parts.insert(0, a.right); a = a.left
                parts.insert(0, a)
                out = []
                for q in parts:
                    if isinstance(q, ast.List):
                        out += [f"{ind}{t}.push({x(e)});" for e in q.elts]
                    else: out.append(f"{ind}{t}.extend({x(q)});")
                return out
            o = {ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Div: "/"}.get(type(s.op), "?")
            if tt == "v" and o != "+": return [f"{ind}{t} = {x(ast.BinOp(s.target, s.op, s.value))};"]
            return [f"{ind}{t} {o}= {x(s.value, 'v' if tt == 'v' else tt)};"]
        if isinstance(s, ast.Assign) and len(s.targets) > 1 and all(isinstance(t, ast.Name) for t in s.targets):  # a = b = 0
            return [l for t in s.targets for l in self.stmt(ast.copy_location(ast.Assign([t], s.value), s), ind)]
        if isinstance(s, ast.Assign): return self.assign(s, ind)
        mm = isinstance(s, ast.If) and re.fullmatch(r"(\w+) is not None", ast.unparse(s.test))
        if mm and not s.orelse:
            env = dict(self.env)
            o = self.env.get(mm[1]); self.env[mm[1]] = "v" if o in ("none", "optv", None, "?") else o
            out = [f"{ind}if let Some({self.rn(mm[1])}) = {self.rn(mm[1])} {{"] + self.block(s.body, ind + "    ") + [ind + "}"]
            self.env = env
            return out
        if isinstance(s, ast.If) and not s.orelse:
            ts = s.test.values if isinstance(s.test, ast.BoolOp) else [s.test]
            isn = isinstance(s.body[-1], ast.Continue) and len(s.body) == 1
            ms = [re.fullmatch(r"(\w+) is " + ("None" if isn else "not None"), ast.unparse(q)) for q in ts]
            if all(ms) and (len(ms) == 1 or isinstance(s.test.op, ast.Or if isn else ast.And)):
                ns = [q[1] for q in ms]
                pat, val = ", ".join(f"Some({self.rn(q)})" for q in ns), ", ".join(self.rn(q) for q in ns)
                if len(ns) > 1: pat, val = f"({pat})", f"({val})"
                env = dict(self.env)
                for q in ns: self.env[q] = "v" if self.env.get(q) in ("none", "optv", None, "?") else self.env[q]
                if isn: return [f"{ind}let {pat} = {val} else {{ continue }};"]
                out = [f"{ind}if let {pat} = {val} {{"] + self.block(s.body, ind + "    ") + [ind + "}"]
                self.env = env
                return out
        if isinstance(s, ast.If):
            out = [f"{ind}if {self.cond(s.test)} {{"] + self.block(s.body, ind + "    ")
            while s.orelse:
                if len(s.orelse) == 1 and isinstance(s.orelse[0], ast.If):
                    s = s.orelse[0]
                    out.append(f"{ind}}} else if {self.cond(s.test)} {{")
                    out += self.block(s.body, ind + "    ")
                else:
                    out.append(f"{ind}}} else {{")
                    out += self.block(s.orelse, ind + "    ")
                    break
            return out + [ind + "}"]
        if isinstance(s, ast.For): return self.forloop(s, ind)
        if isinstance(s, ast.While): return [f"{ind}while {self.cond(s.test)} {{"] + self.block(s.body, ind + "    ", (s.lineno, s.end_lineno)) + [ind + "}"]
        if isinstance(s, ast.Raise): return [f'{ind}return Err("{re.sub("[^A-Za-z0-9 ,.:]", "", ast.unparse(s.exc.args[0]) if isinstance(s.exc, ast.Call) and s.exc.args else "cannot build this")}".into());']
        if isinstance(s, ast.Continue): return [ind + "continue;"]
        if isinstance(s, ast.Break): return [ind + "break;"]
        if isinstance(s, ast.Return): return self.ret(s, ind)
        if isinstance(s, ast.FunctionDef): return self.nested(s, ind)
        return [f"{ind}TODO!({u})"]

    def told(self, name):
        """numbers that measure_height reads"""
        if name.endswith("_told") or name == "HEAD_TOP": return True
        m = next((q for q in self.tree.body if isinstance(q, ast.FunctionDef) and q.name == "measure_height"), None)
        g = {q for n in ast.walk(self.tree) if isinstance(n, ast.Global) for q in n.names}
        return m is not None and name in g and any(isinstance(q, ast.Name) and q.id == name for q in ast.walk(m))

    def ret(self, s, ind):
        if self.main:
            c = self.x(s.value)
            info = ", ".join(f'("{re.sub("_told$", "", q).lower()}", {self.rn(q)})' for q in self.env if self.env.get(q) and self.told(q))
            return [f"{ind}figure({c}, &[{info}])"]
        if s.value is None: return [ind + "return;"]
        self.rett = self.ty(s.value)
        last = s is self.fn.body[-1]
        c = self.x(s.value, "f" if self.rett == "i" else None)
        return [f"{ind}{c}" if last else f"{ind}return {c};"]

    def forloop(self, s, ind):
        src = ast.unparse(s.iter)
        save = dict(self.env), dict(self.declid)
        lp = (s.lineno, s.end_lineno)
        # for op, p, k in A + B: f.apply(p, op, k)
        s.body = [q for q in s.body if not isinstance(q, ast.Pass)] or s.body
        if len(s.body) == 1 and isinstance(s.body[0], ast.Expr) and isinstance(s.body[0].value, ast.Call) and getattr(s.body[0].value.func, "attr", "") == "apply" and isinstance(s.target, ast.Tuple):
            fo = s.body[0].value.func.value
            if isinstance(fo, ast.Name): self.mutset.add(self.declid.get(fo.id))
            parts, a = [], s.iter
            while isinstance(a, ast.BinOp): parts.insert(0, a.right); a = a.left
            parts.insert(0, a)
            return [f"{ind}{self.x(fo)}.apply_each(&{self.x(q)});" for q in parts]
        it = self.iter(s.iter, s.target)
        t = self.itemty(s.iter)
        if isinstance(s.target, ast.Name) and t == "i" and src.startswith("range") and not self.usedindex(s.target.id, s.body):
            pass
        if t == "i" and not src.startswith("range"):
            t = "f"
            if self.usedindex(s.target.id, s.body) if isinstance(s.target, ast.Name) else False:
                t = "i"; it = self.x(s.iter, "ilist") if isinstance(s.iter, (ast.Tuple, ast.List)) else it
        pat = self.bind(s.target, t, s.body)
        # loop variables that are reassigned inside
        muts = []
        for m in walk(s):
            if isinstance(m, ast.AugAssign) and isinstance(m.target, ast.Name) and m.target.id in [q.id for q in walk(s.target) if isinstance(q, ast.Name)]:
                muts.append(m.target.id)
        for q in set(muts): pat = re.sub(rf"\b{self.rn(q)}\b", "mut " + self.rn(q), pat)
        bl = self.block(s.body, ind + "    ", lp)
        out = [f"{ind}for {pat} in {self.typed(it, pat, chr(10).join(bl))} {{"] + bl + [ind + "}"]
        self.env, self.declid = save
        return out

    def assign(self, s, ind):
        x, ty = self.x, self.ty
        u = ast.unparse(s)
        tg = s.targets[0]
        v_ = s.value
        # aliases
        if isinstance(tg, ast.Name) and isinstance(v_, ast.Attribute):
            a = ast.unparse(v_)
            if a == "config.r_feature": self.env[tg.id] = "rf"; return []
            if a == "config.r_haft": self.env[tg.id] = "rh"; return []
            if a == "config.fdm_pick": self.env[tg.id] = "pick"; return []
            if a == "config.vox": self.env[tg.id] = "voxel"; return []
        if isinstance(tg, ast.Tuple) and isinstance(v_, ast.Tuple) and all(ast.unparse(e) in ("config.r_feature", "config.r_haft", "config.fdm_pick", "config.vox", "config.FDM") for e in v_.elts):
            return [r for a_, b_ in zip(tg.elts, v_.elts) for r in self.assign(ast.copy_location(ast.Assign([a_], b_), s), ind)]
        if re.fullmatch(r"D = META\['diam'\]", u): self.env["D"] = "f"; return [f"{ind}let {self.rn('D')} = {self.diam};"]
        m = re.fullmatch(r"(\w+), (\w+), (\w+) = \((\w+(?:\.R)?)\[0, i\] \* (\w+)\[0\] \+ \4\[1, i\] \* \5\[1\] \+ \4\[2, i\] \* \5\[2\] for i in range\(3\)\)", u)
        m = m or re.fullmatch(r"(\w+), (\w+), (\w+) = \(\((\w+(?:\.R)?)\[0, i\] \* (\w+)\[0\] \+ \4\[1, i\] \* \5\[1\] \+ \4\[2, i\] \* \5\[2\]\) / (\w+(?:\.s)?) for i in range\(3\)\)", u)
        if m:  # local coordinates
            for i in (1, 2, 3): self.env[m[i]] = "f"
            return [f"{ind}let [{', '.join(self.rn(m[i]) for i in (1, 2, 3))}] = ({x(ast.parse(m[4]).body[0].value)}.inv({x(ast.parse(m[5]).body[0].value)}){' / ' + x(ast.parse(m[6]).body[0].value) if len(m.groups()) > 5 else ''}).0;"]
        if q := re.search(r"= base_dims\(.*\)\[([01])\]$", u): return [f"{ind}let {self.rn(tg.id)} = base_dims({self.diam}).{q[1]};"]
        if re.search(r"= base_dims\(.*\)\[2\]$", u):
            self.env[tg.id] = "f"
            return [f"{ind}let {self.rn(tg.id)} = base_dims({self.diam}).2;"]
        if "base_dims(" in u:
            for nm in [e.id for e in tg.elts]: self.env[nm] = "f"
            used = {m.id for m in walk(self.fn) if isinstance(m, ast.Name) and isinstance(m.ctx, ast.Load)}
            return [f"{ind}let ({', '.join(self.rn(e.id) if e.id in used else '_' for e in tg.elts)}) = base_dims({x(v_.args[0], 'f')});"]
        if "textured_base(" in u and isinstance(v_, ast.Call):
            st = v_.args[1] if len(v_.args) > 1 else v_.keywords[0].value
            seed = next((k.value for k in v_.keywords if k.arg == "seed"), v_.args[2] if len(v_.args) > 2 else None)
            nm = tg.elts[0].id if isinstance(tg, ast.Tuple) else tg.id
            return [f"{ind}{self.decl(nm, 'manifold')} = textured_base({x(v_.args[0], 'f')}, Style::{st.value.capitalize()}, {x(seed) if seed else 0}, cfg)?;"]
        # grid
        if ".grid()" in u and isinstance(v_, (ast.Call, ast.Subscript)):
            names = [tg] if isinstance(tg, ast.Name) else tg.elts
            idx = [v_.slice.value] if isinstance(v_, ast.Subscript) else [0, 1, 2]
            for e, i in zip(names, idx):
                if isinstance(e, ast.Name) and e.id != "_": self.env[e.id] = "g" + "xyz"[i]
            return []
        if isinstance(tg, ast.Name) and isinstance(v_, ast.Call) and ast.unparse(v_.func) == "np.broadcast_to" and ty(v_.args[0]) in ("gx", "gy", "gz"):
            self.env[tg.id] = ty(v_.args[0]); return []
        if isinstance(tg, ast.Tuple) and ".grid()" in u:
            for e, q in zip(tg.elts, "xyz"): self.env[e.id] = "g" + q
            return []
        if isinstance(tg, ast.Tuple) and isinstance(v_, ast.GeneratorExp) and "broadcast_to" in u:
            for e, a in zip(tg.elts, v_.generators[0].iter.elts): self.env[e.id] = ty(a)
            return []
        m = re.fullmatch(r"(\w+) = np\.abs\((\w+)\.d\) < ([\d.]+)", u)
        if m: self.env[m[1]] = ("band", m[3]); return []
        if isinstance(tg, ast.Name) and isinstance(v_, ast.BinOp) and isinstance(v_.op, ast.BitAnd):
            leaf, cs = v_, []
            while isinstance(leaf, ast.BinOp) and isinstance(leaf.op, ast.BitAnd): cs.insert(0, leaf.right); leaf = leaf.left
            m = re.fullmatch(r"np\.abs\((\w+)\.d\) < ([\d.]+)", ast.unparse(leaf))
            if m or isinstance(ty(leaf), tuple) and ty(leaf)[0] == "band":
                self.env[tg.id] = ("band", m[2] if m else ty(leaf)[1], " && ".join(self.wrapc(x(c)) for c in cs)); return []
        if isinstance(tg, ast.Subscript) and ast.unparse(tg.value).endswith(".d"):
            b = ty(tg.slice)
            fo = tg.value.value
            self.mutset.add(self.declid.get(getattr(fo, "id", None)))
            ex = v_
            while isinstance(ex, ast.Call) and isinstance(ex.func, ast.Attribute) and ex.func.attr == "astype": ex = ex.func.value
            t = ast.unparse(tg)
            # d + expression
            leaf, rest = ex, []
            while isinstance(leaf, ast.BinOp) and isinstance(leaf.op, (ast.Add, ast.Sub)) and ast.unparse(leaf) != t:
                rest.insert(0, (leaf.op, leaf.right)); leaf = leaf.left
            if ast.unparse(leaf) == t and isinstance(b, tuple):
                c = ""
                for o, e in rest:
                    sg = "+" if isinstance(o, ast.Add) else "-"
                    c += (f" {sg} " if c else ("-" if sg == "-" else "")) + x(e, "f", 61 if sg == "-" else 60)
                if len(b) > 2: return [f"{ind}{x(fo)}.map(|p, d| if d.abs() < {float(b[1])} && {b[2]} {{ d + {c} }} else {{ d }});"]
                return [f"{ind}{x(fo)}.ripple({float(b[1])}, |p| {c});"]
        if isinstance(tg, ast.Attribute) and tg.attr == "d":
            fo = tg.value
            self.mutset.add(self.declid.get(getattr(fo, "id", None)))
            ex = v_
            while isinstance(ex, ast.Call) and isinstance(ex.func, ast.Attribute) and ex.func.attr == "astype": ex = ex.func.value
            if isinstance(ex, ast.Call) and ast.unparse(ex.func) == "np.maximum" and ast.unparse(ex.args[0]) == ast.unparse(tg):
                e = x(ex.args[1], "f")
                mm = re.fullmatch(r"(.*) - p\[2\]", e)
                if mm:
                    z = mm[1]
                    if z.startswith("(") and z.endswith(")"): z = z[1:-1]
                    return [f"{ind}{x(fo)}.floor({z});"]
                mm = re.fullmatch(r"\(p\[0\]\.powi\(2\) \+ p\[1\]\.powi\(2\)\)\.sqrt\(\) - (.*)", e)
                if mm:
                    z = mm[1]
                    if z.startswith("(") and z.endswith(")"): z = z[1:-1]
                    return [f"{ind}{x(fo)}.within({z});"]
                return [f"{ind}{x(fo)}.map(|p, d| d.max({e}));"]
            fd = x(tg)
            c = x(ex, "f").replace("(p[0].powi(2) + p[1].powi(2)).sqrt()", "p[0].hypot(p[1])").replace(fd, "d")
            return [f"{ind}{x(fo)}.map(|{'p' if re.search(r'(?<![.])p[)\\[]', c) else '_'}, d| {c});"]
        if isinstance(tg, ast.Subscript):
            if isinstance(tg.value, ast.Name): self.mutset.add(self.declid.get(tg.value.id))
            return [f"{ind}{x(tg)} = {x(v_, 'f' if ty(v_) == 'i' else None)};"]
        # pose
        if isinstance(v_, ast.Call) and ast.unparse(v_.func) == "dict" and any(k.arg == "pelvis" for k in v_.keywords):
            base = {"DWARF": {"head_scale": 1.16, "torso_mul": 0.84, "leg_mul": 0.58, "arm_mul": 0.8, "span_mul": 1.22}}[v_.args[0].id] if v_.args else {}
            kw = {k: ast.Constant(q) for k, q in base.items()} | {k.arg: k.value for k in v_.keywords}
            v_ = ast.Dict([ast.Constant(k) for k in kw], list(kw.values()))
        if isinstance(tg, ast.Name) and isinstance(v_, ast.Dict) and any(isinstance(k, ast.Constant) and k.value == "pelvis" for k in v_.keys):
            out = [f"{ind}{self.decl(tg.id, 'pose')} = Pose {{"]
            for k, q in zip(v_.keys, v_.values):
                if isinstance(q, ast.Dict):
                    d = {ast.literal_eval(kk): vv for kk, vv in zip(q.keys, q.values)}
                    out.append(f"{ind}    {k.value}: Sides({x(d[-1], 'v')}, {x(d[1], 'v')}),")
                else: out.append(f"{ind}    {k.value}: {x(q, 'v' if ty(q) == 'v' else 'f')},")
            return out + [f"{ind}    ..Pose::default()", ind + "};"]
        # head_ops returns P
        ret = (self.special(ast.unparse(v_.func)) or [0, 0, 0])[2] if isinstance(v_, ast.Call) else 0
        if isinstance(tg, ast.Tuple) and isinstance(v_, ast.Call) and len(tg.elts) == 3 and (ret == ("T", "ops", "ops", "P") or ast.unparse(v_.func) == "head_ops" and self.imports.get("head_ops") == "detailed.human"):
            c = x(v_)
            a, b, pn = [e.id for e in tg.elts]
            out = [f"{ind}let ({self.decl(a, 'ops')[4:]}, {self.decl(b, 'ops')[4:]}) = {c};"]
            if any(isinstance(q, ast.Name) and q.id == pn and isinstance(q.ctx, ast.Load) for q in walk(self.fn)) and pn != "_":
                self.env[pn] = "P"
                out.append(f"{ind}let {self.rn(pn)} = |q: V3| {x(v_.args[0])}.on_head(q);")
            return out
        if isinstance(v_, ast.Attribute) and v_.attr == "p" and self.ty(v_.value) == "local" and isinstance(tg, ast.Name):  # `P = L.p`
            self.env[tg.id] = "P"
            return [f"{ind}let {self.rn(tg.id)} = |q: V3| {self.x(v_.value, None, 90)}.p(q);"]
        if isinstance(tg, ast.Name) and tg.id in self.points: return []
        if isinstance(v_, ast.Lambda) and isinstance(tg, ast.Name):
            types = self.calltypes(tg.id, len(v_.args.args))
            an = [q.arg for q in v_.args.args]
            types = types or self.fnargs(tg.id, len(an))
            if not types and len(an) == 1 and (at := [q.slice for q in walk(v_.body) if isinstance(q, ast.Subscript) and isinstance(q.value, ast.Name) and q.value.id == an[0]]) and all(isinstance(q, ast.Constant) and q.value in (0, 1, 2) for q in at):
                types = {0: "v"}  # called from another lambda only
            if not types and not (len(an) == 3 and an[0].startswith("X") and an[2].startswith("Z")):
                return [f"{ind}// TODO: {u}"] if any(isinstance(q, ast.Name) and q.id == tg.id and isinstance(q.ctx, ast.Load) for q in walk(self.fn)) else []
            if tg.id == "Z": types = {0: "f"}
            c = self.lam(v_, types)
            t = self.lamret if not c.startswith("|p: V3|") else "f"
            self.env[tg.id] = ("fn", "f" if t == "i" else t, "", *[types.get(i, "f") for i in range(len(an))])
            self.note(tg.id, self.env[tg.id])
            if types.get(0) == "v" and t == "v" and len(v_.args.args) == 1: self.env[tg.id] = "P"
            return [f"{ind}let {self.rn(tg.id)} = {c};"]
        if len(s.targets) > 1: return [f"{ind}/*TODO*/ {u};"]
        if isinstance(tg, ast.Tuple):
            t = ty(v_)
            if isinstance(v_, ast.Tuple):
                ts = [ty(e) for e in v_.elts]
                code = "(" + ", ".join(x(e, "f" if q == "i" and not self.usedindex(g.id if isinstance(g, ast.Name) else "", self.fn.body) else None) for e, q, g in zip(v_.elts, ts, tg.elts)) + ")"
                ts = ["f" if q == "i" and not self.usedindex(g.id if isinstance(g, ast.Name) else "", self.fn.body) else q for q, g in zip(ts, tg.elts)]
                arr = False
            else:
                code = x(v_)
                arr = isinstance(t, tuple) and t[0] == "L"
                ts = list(t[1:]) if isinstance(t, tuple) and t[0] == "T" else [t[1]] * len(tg.elts) if arr else ["f"] * 3 if t == "v" else ["?"] * len(tg.elts)
            if any(not isinstance(e, ast.Name) for e in tg.elts): return [f"{ind}/*TODO*/ {u};"]
            asg = [self.reads_after(e.id, s) for e in tg.elts]
            if all(asg):
                for e in tg.elts: self.mutset.add(self.declid.get(e.id))
                return [f"{ind}({', '.join(self.rn(e.id) for e in tg.elts)}) = {code};"]
            used = {m_.id for m_ in walk(self.fn) if isinstance(m_, ast.Name) and isinstance(m_.ctx, ast.Load)}
            ds = [self.decl(e.id, q)[4:] if e.id in used and e.id != "_" else "_" for e, q in zip(tg.elts, ts)]
            o, c = ("[", "]") if arr else ("V3([", "])") if t == "v" and not isinstance(v_, ast.Tuple) else ("(", ")")
            return [f"{ind}let {o}{', '.join(ds)}{c} = {code};"]
        nm = tg.id
        t = ty(v_)
        if not any(isinstance(q, ast.Name) and q.id == nm and isinstance(q.ctx, ast.Load) for q in walk(self.fn)) and "rng" not in u and not self.told(nm):
            # an unused result; the call itself may still add parts to the field or the list it is given
            if any(isinstance(q, ast.Call) and any(isinstance(a, ast.Name) and (a.id == "f" or a.id.endswith("ops")) for a in q.args) for q in walk(v_)):
                return self.stmt(ast.copy_location(ast.Expr(v_), s), ind)
            return []
        keep = t == "i" and self.usedindex(nm, self.fn.body)
        if t == "i" and not keep and not (isinstance(v_, ast.Call) and ast.unparse(v_.func) in ("len", "int")) and "seed" not in nm and not self.isint(nm):
            t = "f"
        if "seed" in nm: t = "u"
        if self.reads_after(nm, s):
            self.mutset.add(self.declid.get(nm))
            tt = self.env.get(nm)
            if tt == ("opt",) or self.optvar(nm): return [f"{ind}{self.rn(nm)} = Some({x(v_)});"] if t != "none" else [f"{ind}{self.rn(nm)} = None;"]
            return [f"{ind}{self.rn(nm)} = {x(v_, 'f' if t == 'f' else None)};"]
        if t == "manifold" and "max(" in u:
            pass
        code = x(v_, "f" if t == "f" else None)
        d = self.decl(nm, t)
        return [f"{ind}{d} = {code};"]

    def isint(self, nm):
        """used as a count or an index"""
        for m in walk(self.fn):
            if isinstance(m, ast.Call) and ast.unparse(m.func) in ("range", "np.linspace") and any(isinstance(q, ast.Name) and q.id == nm for a in (m.args[2:] if "lin" in ast.unparse(m.func) else m.args) for q in walk(a)): return True
            if isinstance(m, ast.keyword) and m.arg in ("n", "nu", "nv") and any(isinstance(q, ast.Name) and q.id == nm for q in walk(m.value)): return True
        return False

    def optvar(self, nm):
        return any(isinstance(m, ast.Assign) and isinstance(m.targets[0], ast.Name) and m.targets[0].id == nm and isinstance(m.value, ast.Constant) and m.value.value is None for m in walk(self.fn))

    def calltypes(self, name, n):
        out = {}
        for m in walk(self.fn):
            if isinstance(m, ast.Call) and isinstance(m.func, ast.Name) and m.func.id == name:
                for i, a in enumerate(m.args[:n]):
                    t = self.ty(a)
                    if t == "?":  # named further down
                        save = self.env
                        self.env = {**getattr(self, "envs", {}).get(getattr(getattr(self, "cur", None), "name", ""), {}), **{k: v for k, v in save.items() if v != "?"}}
                        t = self.ty(a)
                        self.env = save
                    if t not in ("?", "none") and out.get(i) in (None, "?", "i"): out[i] = t
        return out

    pt = "p"  # the point of the closure at hand

    def nested(self, s, ind):
        types = self.calltypes(s.name, len(s.args.args))
        save = dict(self.env), dict(self.declid), dict(self.declblock), self.fn, self.main, self.params
        args = []
        defaults = dict(zip([a.arg for a in s.args.args][len(s.args.args) - len(s.args.defaults):], s.args.defaults))
        names = [a.arg for a in s.args.args]
        point = len(names) - len(defaults) == 3 and names[0].lower().startswith("x") and names[2].lower().startswith("z")
        pre = []
        if point:  # `def keep(X, Y, Z, c=c)`: the defaults are what the closure takes along
            for q, dv in defaults.items():
                t = self.ty(dv)
                if not (isinstance(dv, ast.Name) and dv.id == q): pre.append(f"{ind}let {self.rn(q)} = {self.x(dv, 'f' if t in ('f', 'i') else None)};")
                elif t == "i": pre.append(f"{ind}let {self.rn(q)} = {self.rn(q)} as f64;")
                self.env[q], self.declid[q] = "f" if t == "i" else t, None
            grabbed, defaults = bool(defaults), {}
        if point:  # a function of X, Y, Z takes a point
            self.pt = "p" if "p" not in {m.id for m in walk(s) if isinstance(m, ast.Name)} else "at"
            for a, t in zip(names, ("gx", "gy", "gz")): self.env[a], self.declid[a] = t, None
            args.append(f"{self.pt}: V3")
        for i, a in enumerate(s.args.args if not point else []):
            t = types.get(i, self.ty(defaults[a.arg]) if a.arg in defaults else "f")
            t = "f" if t == "i" else t
            self.env[a.arg] = t
            args.append(f"{self.parameter(a.arg)}: {self.rt(t)}")
        outer, self.main, self.rett = self.rett, False, None
        self.fn = s
        self.params = set(self.params) | {a.arg for a in s.args.args}
        level, self.level = self.level, len(self.blocks) + 1
        body = self.block(s.body, ind + "    ")
        self.level = level
        rett, self.rett = self.rett, outer
        self.env, self.declid, self.declblock, self.fn, self.main, self.params = save
        self.pt = "p"
        self.env[s.name] = ("fn", rett or "()", "point" if point else "")
        dn = ""
        mv = "move " if point and (not self.main or grabbed) else ""  # it goes into a part that the function returns
        return pre + [f"{ind}let {self.rn(s.name)} = {mv}|{', '.join(args)}| {{{dn}"] + body + [ind + "};"]

    def reset(self, fn):
        self.names, self.env, self.declid, self.declblock = {}, {}, {}, {}
        self.blocks, self.blockend, self.loops, self.level = [], [], [], 1
        self.fn = fn
        self.allnames = {m.id for m in walk(fn) if isinstance(m, ast.Name)} | {a.arg for m in walk(fn) if isinstance(m, (ast.FunctionDef, ast.Lambda)) for a in m.args.args}

    def module(self):
        out = []
        doc = (ast.get_docstring(self.tree) or "").split("\n\n")[0].split("\n")
        fns = []
        self.diam = "25.0"
        pairs = lambda s: isinstance(s, ast.Assign) and isinstance(s.targets[0], ast.Tuple) and isinstance(s.value, ast.Tuple)
        for s in [q for s in self.tree.body for q in ([ast.copy_location(ast.Assign([a], b), s) for a, b in zip(s.targets[0].elts, s.value.elts)] if pairs(s) else [s])]:
            if isinstance(s, ast.Assign) and isinstance(s.targets[0], ast.Name):
                nm = s.targets[0].id
                if nm == "META":
                    self.diam = next(repr(float(v_.value)) for k, v_ in zip(s.value.keys, s.value.values) if k.value == "diam")
                elif nm not in ("TAGS", "HEAD_TOP", "HEIGHT") and not self.told(nm) and nm not in self.points and not (isinstance(s.value, ast.Constant) and s.value.value is None):
                    self.reset(self.tree); self.params = set()
                    t = self.ty(s.value)
                    t = "f" if t == "i" else t
                    self.consts[nm] = (t,)
                    val = self.x(s.value, "f" if t == "f" else "arr")
                    if t in ("local", "m") or t == "v" and not re.fullmatch(r"v\([^()]*\)", val):
                        self.lazy.add(nm)
                        out.append(f"static {nm.lstrip('_')}: LazyLock<{self.rt(t, False)}> = LazyLock::new(|| {val});")
                        continue
                    rows = getattr(s.value.args[0] if isinstance(s.value, ast.Call) and s.value.args else s.value, "elts", [])
                    wide = {len(getattr(q, "elts", [])) for q in rows}
                    if t == ("L", ("L", "f")) and len(wide) == 1:
                        out.append(f"const {nm.lstrip('_')}: [[f64; {wide.pop()}]; {len(rows)}] = {val};")
                        continue
                    out.append(f"const {nm.lstrip('_')}: {'[%s; %d]' % (self.rt(t[1], False), len(getattr(s.value.args[0] if isinstance(s.value, ast.Call) else s.value, "elts", []))) if isinstance(t, tuple) and t[0] == 'L' else self.rt(t)} = {val};")
            if isinstance(s, ast.FunctionDef) and s.name not in ("measure_height", "measure_width"): fns.append(s)
        # signatures of local functions: from call sites in build, then each other
        called = {m.id for m in walk(self.tree) if isinstance(m, ast.Name)}
        SH = {"troll": ["_frame", "_foot"], "bone_devil": ["_tube", "_wing", "_frame_z"], "flameskull": ["lick"],
              "ghoul": ["_chain", "_frame", "_Seg", "_bend_out", "_digit", "_hand", "_foot", "_head", "_flap", "_headstone_sdf"], "ghast_gravecaller": ["_Mirror", "_sturdy", "_left_hand", "_arm"]}
        order = [f for f in fns if f.name != "build" and f.name in called and f.name not in ("_cubic", "_n", "_fill_voids") and f.name not in SH.get(self.key, [])]
        build = next(f for f in fns if f.name == "build")
        for f in order:
            self.funcs[f.name] = {"rn": f.name.lstrip("_") + ("_part" if f.name.lstrip("_") in KW else ""), "sig": [(a.arg, "?") for a in f.args.args], "cfg": 1, "ret": None}
        texts = {}
        for rnd in range(3):
            for f in [*order, build]:
                self.used_comments = {k for k in self.used_comments if not f.lineno <= k <= f.end_lineno}
                texts[f.name] = self.function(f, f is build)
        uses = []
        for f in order: out += texts[f.name] + [""]
        out += texts["build"]
        code = "\n".join(out)
        if self.lazy: code = re.sub(rf"(?<![\w)\]] )\*({'|'.join(q.lstrip('_') for q in self.lazy)})\b(?=[.\[])", r"\1", code)
        code = re.sub(r"\x01\d+\x02(\w+: &mut )", r"\1", code)
        code = re.sub(r"\x01(\d+)\x02", lambda m: "mut " if int(m[1]) in self.mutset else "", code)
        code = "use crate::{figure, Built, Cfg, Result};\n\n" + polish(code, self.src)
        code = re.sub(r"\.iter\(\)(\.enumerate\(\))?\.map\(\|\[", r".iter()\1.map(|&[", lists(code))
        code = re.sub(r"TODO_(any|all)\((.+?)\.map\((\|[^|]*\| .*?)\)\.collect::<Vec<_>>\(\)\)", r"\2.\1(\3)", code)
        code = re.sub(r"TODO_(\w+)\.(add|sub)\((.*), /\*k\*/ ([\w.]+)\)", r"\1.\2(\3, \4)", code)
        code = re.sub(r"(yokai::finish\((?:[^()]|\([^()]*\))*\))(?!\?)", r"\1?", code)
        if re.search(r"\byokai::", code): uses.append("use crate::kits::monster::yokai;")
        kits = sorted({m for m in re.findall(r"(?<!::)\b([a-z_]+)::", code) if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)), "src", "kits", m + ".rs")) or m == "monster"})
        for path, names in CRATE_USES:
            got = [n for n in names if re.search(rf"(?<![\w.:]){n}\b(?!: )", re.sub(r"//.*", "", code))]
            if got: uses.append(f"use {path}::{{{', '.join(got)}}};" if len(got) > 1 else f"use {path}::{got[0]};")
        if kits: uses.append("use crate::kits::" + (f"{{{', '.join(kits)}}};" if len(kits) > 1 else kits[0] + ";"))
        return "\n".join("//! " + l if l else "//!" for l in doc) + "\n" + "\n".join(sorted(uses)) + "\n" + code + "\n"

    def function(self, f, main):
        self.reset(f)
        self.main = main
        self.lastline = f.lineno
        self.rett = None
        args = []
        self.params = set()
        d = dict(zip([a.arg for a in f.args.args][len(f.args.args) - len(f.args.defaults):], f.args.defaults))
        pre = []
        if main:
            for a in f.args.args:
                self.env[a.arg] = "u" if "seed" in a.arg else self.ty(d[a.arg])
                pre.append(f"    let {self.rn(a.arg)} = {self.x(d[a.arg])};")
        else:
            sig = self.funcs[f.name]["sig"]
            for i, a in enumerate(f.args.args):
                t = sig[i][1]
                if a.arg in ("rf",): t = "rf"
                if a.arg in ("fp",): t = "pick"
                if a.arg == "seed" and re.search(r"(default_rng|Noise[23]\([^()]*, |_fbm\([^()]*)\(?seed\b", ast.unparse(f)): t = "u"
                if t in ("?", "i") and a.arg in d and self.ty(d[a.arg]) not in ("none", "?"): t = self.ty(d[a.arg])
                self.env[a.arg] = t if t != "i" or self.isint(a.arg) else "f"
                self.params.add(a.arg)
                if t in ("rf", "pick"): self.declid[a.arg] = None; continue
                args.append(f"{self.parameter(a.arg)}: {self.rt(self.env[a.arg])}")
        body = self.block(f.body, "    ")
        if main:
            return ["pub fn build(cfg: &Cfg) -> Result<Built> {"] + pre + body + ["}"]
        g = self.funcs[f.name]
        g["ret"] = self.rett
        # refine types from the calls in every function: recorded by bindargs through sigtypes
        types = {}
        for h in walk(self.tree):
            if isinstance(h, ast.FunctionDef) and h.name in self.funcs or isinstance(h, ast.FunctionDef) and h.name == "build":
                for m in walk(h):
                    if isinstance(m, ast.Call) and isinstance(m.func, ast.Name) and m.func.id == f.name:
                        env = self.envs.get(h.name) if hasattr(self, "envs") else None
                        if env is None: continue
                        sv = self.env; self.env = env
                        for i, a in list(enumerate(m.args)) + [([q.arg for q in f.args.args].index(k.arg), k.value) for k in m.keywords if k.arg in [q.arg for q in f.args.args]]:
                            t = self.ty(a)
                            if t not in ("?", "none", ("L", "?")): types.setdefault(i, t)
                        self.env = sv
        sig = []
        for i, a in enumerate(f.args.args):
            t = types.get(i, g["sig"][i][1])
            if t in ("gx", "gy", "gz") and not {"gx", "gy", "gz"} <= set(types.values()): t = "f"  # one coordinate of a point
            if t in ("i", "f") and self.env.get(a.arg, "f") in ("i", "f"): t = "i" if self.isint(a.arg) else "f"
            if a.arg == "seed" and self.env.get("seed") == "u": t = "u"
            if a.arg == "rf" or a.arg == "fp": t = "skip"
            tt = "&mut" if t in ("ops", "rng", "field") else "&" if t == "noise3" or isinstance(t, tuple) and t[0] == "L" else t
            g["sig"][i] = (a.arg, t)
            if t == "?" and a.arg in d: t = "f" if self.ty(d[a.arg]) == "i" else self.ty(d[a.arg])
            dv = [self.x(d[a.arg], t if t in ("v", "f") else None)] if a.arg in d else []
            sig.append((a.arg, tt, *dv))
        g["bsig"] = sig
        doc = ast.get_docstring(f)
        r = self.rett
        g["cfg"] = any(re.search(r"\bcfg\b", l) for l in body)
        return ([f"/// {l.strip()}" for l in doc.split("\n") if l.strip()] if doc else []) + [f"fn {g['rn']}({'cfg: &Cfg, ' if g['cfg'] else ''}{', '.join(args)}){' -> ' + self.rt('f' if r == 'i' else r, False) if r else ''} {{"] + body + ["}"]


class Tr2(Tr):
    """keeps the full environment of every function, for the types of calls between them"""
    envs = {}
    undead_rf = False  # `rf` is that of `undead.py`

    def bind(self, tgt, t, scope):
        r = super().bind(tgt, t, scope)
        if isinstance(tgt, ast.Name): self.note(tgt.id, t)
        return r

    def note(self, nm, t):
        e = self.envs.setdefault(getattr(self.cur, "name", "?"), {})
        if e.get(nm) in (None, "?") or t not in ("?", None): e[nm] = t

    def decl(self, name, t):
        self.note(name, t)
        return super().decl(name, t)

    def function(self, f, main):
        self.cur = f
        return super().function(f, main)

    def reset(self, fn):
        self.cur = getattr(self, "cur", None)
        super().reset(fn)

    def bindargs(self, sig, n, cfg=False, pos0=0):
        if isinstance(n.func, ast.Name) and n.func.id in self.funcs and "bsig" in self.funcs[n.func.id]: sig = self.funcs[n.func.id]["bsig"]
        return super().bindargs(sig, n, cfg)

    def stmt(self, s, ind):
        new = self.first_in_branches(s) if isinstance(s, ast.If) else []
        r = super().stmt(s, ind)
        for k, t in self.env.items(): self.note(k, t)
        if new:  # declared before the branches that give them their value
            rn = {self.rn(q) for q in new}
            lets = r"\blet ((?:\x01\d+\x02)?(\w+)|\(((?:(?:\x01\d+\x02)?\w+(?:, )?)+)\)) ="
            bare = lambda t: re.sub(r"\x01\d+\x02", "", t)
            r = [re.sub(lets, lambda m: bare(m[1]) + " =" if set(re.findall(r"\w+", bare(m[1]))) <= rn else m[0], l) for l in r]
            for q in new:
                self.env[q], self.declid[q] = self.envs.get(getattr(self.cur, "name", "?"), {}).get(q, "?"), None
            r[:0] = [f"{ind}let {self.rn(q)};" for q in new]
        return r

    def first_in_branches(self, s):
        """Names that only the branches of this `if` set and that are read after it."""
        names = lambda t: [t.id] if isinstance(t, ast.Name) else [q.id for q in t.elts if isinstance(q, ast.Name)] if isinstance(t, ast.Tuple) else []
        sets = []
        while True:
            sets.append({q for b in s.body if isinstance(b, ast.Assign) for q in names(b.targets[0])})
            if len(s.orelse) == 1 and isinstance(s.orelse[0], ast.If): s = s.orelse[0]; continue
            if not s.orelse: return []
            sets.append({q for b in s.orelse if isinstance(b, ast.Assign) for q in names(b.targets[0])})
            break
        end = s.end_lineno
        read = {m.id for m in walk(self.fn) if isinstance(m, ast.Name) and isinstance(m.ctx, ast.Load) and end < m.lineno <= self.blockend[-1]}
        blk = lambda q: self.declblock.get(q) in [*self.blocks, "parameter"] and self.env.get(q) not in (None, "none")
        return sorted(q for q in set.intersection(*sets) & read if not blk(q))


def tidy(code):
    """What the compiler or the reader would trip over: indices below zero, a loop without a body, a part taken from a list."""
    code = re.sub(r"\((\w+) - 1\)\.max\(0\)", r"\1.saturating_sub(1)", code)
    code = re.sub(r"\.sample\((\w+)\[None\]\)\[0\]", r".sample(\1)", code)
    code = re.sub(r"\n *for \w+ in [^\n]* \{\s*\}(?=\n)", "", code)
    code = re.sub(r"TODO_np\.sort\((rng\.uniforms\([^()]*\))\)", r"{ let mut u = \1; u.sort_by(f64::total_cmp); u }", code)
    code = re.sub(r"\bconst INFO: .*\n", "", code)
    code = re.sub(r" as usize as usize", " as usize", code)
    code = re.sub(r"\.collect::<Vec<_>>\(\)\s*\.into_iter\(\)", "", code)
    code = re.sub(r"\bif (s\w) ([<>]=?) 0 \{", r"if \1 \2 0.0 {", code)
    code = re.sub(r"V3::splat\((\w+\[\d\] \+ \(\w+\[\d\] - \w+\[\d\]\) \* [\d.]+)\)", r"\1", code)
    while m := re.search(r"^( *)(biped::strap)\(cfg, (&mut f|f), &(biped::rays_points\()", code, re.M):  # the points first: strap changes the field
        i, d = m.end(), 1
        while d: d += {"(": 1, ")": -1}.get(code[i], 0); i += 1
        code = code[:m.start()] + f"{m[1]}let band = {m[4]}{code[m.end():i]};\n{m[1]}{m[2]}(cfg, {m[3]}, &band{code[i:]}"
    code = re.sub(r"(fn pose\(.*\) -> \()TODO,", r"\1Pose,", code)
    for m in re.findall(r"^ *let (?:mut )?(\w+_told) = (.*);\n", code, flags=re.M):
        code = re.sub(rf"^ *let (?:mut )?{m[0]} = .*\n", "", code, flags=re.M).replace(m[0], m[1])
    code = re.sub(r"(\w+)\.map\(\|_, d\| TODO_(?:ndimage_)?gaussian_filter\((.+), ([\d.]+)\)( [-+] [\d.]+)?\);",
                  lambda m: (f"{m[1]}.map(|_, d| {m[2]}); " if m[2] != "d" else "") + f"{m[1]}.blur({m[3]});" + (f" {m[1]}.map(|_, d| d{m[4]});" if m[4] else ""), code)
    return code


def polish(code, src):
    """What is easier to say about the text of the draft: noise that parts keep, lists of tuples, `items()` of a pair, cuts."""
    num = r"(?:[\d.]+|cfg\.pick\([^()]*\))"
    terms = rf"{num} \* \w+\.at\(p\)(?: \+ {num} \* \w+\.at\(p\))*"
    used = set()

    def grain(t):
        ps = re.findall(rf"({num}) \* (\w+)\.at\(p\)", t)
        used.update(n for _, n in ps)
        return "grain([" + ", ".join(f"({a}, &{n})" for a, n in ps) + "])"
    # a part that goes straight into the field may borrow
    code = re.sub(r"^ *f\.(?:add|sub)\(.*$", lambda m: m[0].replace("move |p: V3|", "|p: V3|"), code, flags=re.M)
    named = []

    def one(m):
        named.append(m[1])
        return f"let {m[1]} = {grain(m[2])};"
    code = re.sub(rf"let (\w+) = (?:move )?\|p: V3\| ({terms});", one, code)
    code = re.sub(rf"let (\w+) = (?:move )?\|p: V3\| \{{\s*({terms})\s*\}};", one, code)
    code = re.sub(rf"(?:move )?\|p: V3\| ({terms})(?=[,)])", lambda m: grain(m[1]), code)
    for n in named: code = re.sub(rf"(?<=, ){n}(?=[,)])", f"{n}.clone()", code)
    for n in used:
        code = re.sub(rf"(let (?:mut )?{n} = )(Noise3::new\([^;]*\));", r"\1Arc::new(\2);", code)

        def several(m):
            ns = m[1].split(", ")
            vs = re.findall(r"(?:Arc::new\()?Noise3::new\([^()]*\)\)?", m[2])
            if n not in ns or len(vs) != len(ns): return m[0]
            return f"let ({m[1]}) = (" + ", ".join(f"Arc::new({q})" if a == n and "Arc" not in q else q for a, q in zip(ns, vs)) + ");"
        code = re.sub(r"let \(([\w, ]+)\) = \(((?:Arc::new\()?Noise3::new.*)\);", several, code)
    code = re.sub(r"(\w+)\.iter\(\)\.copied\(\)\.map\(\|\(_, p, k\)\| sub\(p, k\)\)\.collect::<Vec<_>>\(\)", r"cuts(\1)", code)
    code = re.sub(r"(\w+)\[(\d+)\.\.\]\.iter\(\)\.copied\(\)\.map\(\|\(_, p, k\)\| sub\(p, k\)\)\.collect::<Vec<_>>\(\)", r"cuts(\1.into_iter().skip(\2).collect())", code)

    def items(m):
        q = re.search(rf"\b{m[4]} = \{{\s*(-?1)\s*:", src)
        order = "[1.0, -1.0]" if q and q[1] == "1" else "[-1.0, 1.0]"
        return f"{m[1]}for {m[2]} in {order} {{\n{m[1]}    let {m[3]} = {m[4]}[{m[2]}];"
    code = re.sub(r"( *)for \((\w+), (.+)\) in TODO_(\w+)\.items\(\) \{", items, code)
    code = re.sub(r"(\w+)\(/\*TODO\*/ \*(\w+)((?:, [^()]*)?)\)", r"\1(\2[0], \2[1], \2[2]\3)", code)
    code = re.sub(r"for V3\(\[([\w, ]+)\]\) in \[(.*?)\] \{", lambda m: f"for ({m[1]}) in [{re.sub(r'(?<![\w])v\(', '(', m[2])}] {{", code)
    def typed(m):
        body = code[m.end():m.end() + 900]
        calls = rf"\({m[1]}\b[^()]*\)\.(?:powi|powf|sqrt|abs|max|min|sin|cos)\(|- \({m[1]} / |\(\({m[1]}\b[^()]*\)[^()]*\)\.(?:powi|sqrt|abs|max|min)\("
        return m[0][:-1] + "_f64" + m[0][-1] if re.search(calls, body) else m[0]
    code = re.sub(r"for (\w+) in \[-?\d+\.\d+[,\]]", typed, code)

    def typed_rows(m):  # `for (a, b) in [(40.0, 1.0), ...]` with a method called on a
        body, row, n = code[m.end():m.end() + 2500], m[3], 0
        for i, name in enumerate(q.strip() for q in m[1].strip("([])").split(",")):
            cell = re.split(r", ", row[1:-1])
            if i < len(cell) and re.fullmatch(r"-?\d+\.\d+", cell[i]) and re.search(rf"(?<![\w.]){name}\.(?:to_radians|sin|cos|abs|sqrt|powi|powf|max|min|hypot|signum)\(|\({name} [-+*/] [^()]*\)\.(?:to_radians|abs|sqrt|powi|max|min)\(|\([\d.]+ [-+*/] {name}\)\.\w+\(", body):
                cell[i] += "_f64"; row = row[0] + ", ".join(cell) + row[-1]
        return m[0][:m.start(3) - m.start()] + row
    code = re.sub(r"for ([\[(][\w, ]+[\])]) in (\[\s*)([\[(][^\[\]()]*[\])])", typed_rows, code)
    # closures that add parts to a field are given it, so that they do not hold on to it
    for fv in dict.fromkeys(["f", *re.findall(r"^    let (?:mut )?(\w+) = (?:Field::new\(|\w+\.like\(\))", code, flags=re.M)]):
        lines, build, i = code.split("\n"), False, 0
        holds = {}
        for i, l in enumerate(lines):
            build = build or l.startswith("pub fn build")
            m = re.match(r"( *)let (?:mut )?(\w+) = \|([^|]*)\| (.*)$", l)
            if build and m and f"{fv}: &mut Field" not in m[3]:
                end = i if not m[4].startswith("{") or l.endswith("};") else next((j for j in range(i + 1, len(lines)) if lines[j].startswith(m[1] + "}")), i)
                if any(re.search(rf"\b{fv}\.(add|sub|apply)|\((?:&mut ){fv}\b", q) or any(re.search(rf"\b{h}\(", q) for h in holds) for q in [m[4], *lines[i + 1:end + 1]]): holds[m[2]] = (i, end)
        for i, l in enumerate(lines):
            within = any(a <= i <= b for a, b in holds.values())
            for h, (a, _) in holds.items():
                if i > a: lines[i] = re.sub(rf"(?<![\w.]){h}\((?!{fv}\b|&mut {fv}\b)", f"{h}({fv if within else '&mut ' + fv}, ", lines[i])
            if within: lines[i] = lines[i].replace(f"(&mut {fv}, ", f"({fv}, ")
            for h, (a, _) in holds.items():
                if i == a: lines[i] = re.sub(r"= \|", f"= |{fv}: &mut Field, ", lines[i], count=1).replace("Field, |", "Field|")
        code = "\n".join(lines)
    code = re.sub(r"\.map\(\|(\w+)\| \1 \* (rng\.\w+\([^()]*\))\)", r".map({ let k = \2; move |\1| \1 * k })", code)  # drawn once
    code = re.sub(r"\.map\(\|(q|tt)\| \1 ([+-]) (\w+\.(?:uniform|normal)\([^()]*\))\)", r".map({ let k = \3; move |\1| \1 \2 k })", code)
    code = re.sub(r"\[\[(\d)\.0, (\d)\.0\]\]", r".0[\2][\1]", code)  # an entry of a matrix, stored by columns
    code = re.sub(r"\.clamp\(([\d.-]+), None\)", r".max(\1)", code)
    # a part does not hold on to the settings
    code = re.sub(r"(\nfn \w+\(cfg: &Cfg.*-> impl Prim) \{\n", r"\1 + 'static {\n    let cfg = *cfg;\n", code)
    code = re.sub(r"(\w+)\.map\(\|_, d\| d\.min\((\w+)\.d\)\);", r"\1.merge(&\2);", code)
    code = re.sub(r"Field::new\((\w+)\.lo, \1\.lo \+ \1\.h \* \(\1\.d\.shape - 1(?:\.0)?\), (?:h|\1\.h)\)", r"\1.like()", code)
    code = re.sub(r"\n *\w+\.map\(\|_, d\| vec!\[[\d.]+; \w+\.d\.shape\]\);", "", code)
    code = re.sub(r"\(-(\d+)\.\.(\d+)\)\.map\(\|(\w+)\| TODO_np\.roll\((\w+), \3, 0\)\)\.sum::<f64>\(\) / \d+\.0", r"smooth_loop(&\4, \1)", code)
    code = re.sub(r"(let \w+ = \|q: )(?:f64|TODO)(\| [\w.]+ \+ \w+ \* \(q \* \w+\);)", r"\1V3\2", code)
    code = re.sub(r"^const UP: V3 = v\(0\.0, 0\.0, 1\.0\);\n", "", code, flags=re.M)
    code = re.sub(r"^    let \w+ = p\[2\];\n", "", code, flags=re.M)
    code = re.sub(r"(\w+)\.map\(\|_, d\| (?:\{\s*)?if d\.abs\(\) < ([\d.]+) \{ d \+ (.*?) \} else \{ d \}(?:\s*\})?\);", r"\1.ripple(\2, |p: V3| \3);", code)
    code = re.sub(r"(\w+)\.map\(\|p, d\| (?:\{\s*)?if d\.abs\(\) < ([\d.]+) \{ d \+ (.*?) \} else \{ d \}(?:\s*\})?\);", r"\1.ripple(\2, |p: V3| \3);", code)
    code = re.sub(r"(\w+)\.iter\(\)\.copied\(\)\.filter\(\|&(\w+)\| \2\.is_some\(\)\)\.map\(\|\2\| \2\)\.collect::<Vec<_>>\(\)", r"\1.into_iter().flatten().collect::<Vec<_>>()", code)
    # closures of a point that the original calls with its coordinates
    for n in set(re.findall(r"let (\w+) = (?:move )?\|p: V3\|", code)): code = re.sub(rf"(?<![\w.]){n}\(p\[0\], p\[1\], p\[2\]\)", f"{n}(p)", code)

    def hit(m):  # a point on the skin that the original takes for granted
        rest = code[m.end():m.end() + 4000]
        asked = rf"Some\({m[2]}\) = {m[2]}\b|\b{m[2]}\.(?:is_none|is_some|map_or|unwrap)|= {m[2]} else"
        return m[0] if re.search(asked, rest) else f"{m[1]}let {m[2]} = {m[3]}.ok_or(\"no skin where {m[2]} belongs\")?;"
    code = re.sub(r"^((?:    ){1,3})let (\w+) = (\w+\.surface_point\(.*\));$", hit, code, flags=re.M)
    code = re.sub(r"let mut (\w+) = (-?\d+\.\d+);(?=(?:.*\n){1,12}? *\1 = \1\.(?:max|min)\()", r"let mut \1: f64 = \2;", code)
    code = re.sub(r"(\w+)\.within\((.*\bp\[.*)\);", r"\1.map(|p, d| d.max(p[0].hypot(p[1]) - (\2)));", code)
    code = re.sub(r"([+-]) vec!\[([^\[\],]+, [^\[\],]+, [^\[\],]+)\]", r"\1 v(\2)", code)

    def all_hit(m):
        rest = "\n".join(code[m.end():].split("\n")[:4])
        return m[0] if re.search(rf"\b{m[2]}\.into_iter\(\)\.flatten|is_some|is_none|if let Some", rest) else m[0].replace(m[3], m[3].replace(".map(", ".filter_map("))
    code = re.sub(r"^( *)let (\w+) = .*?(\.map\(\|[^|]*\| (?:\w+\.)surface_point\()[^;]*\)\)?\.collect::<Vec<_>>\(\);$", all_hit, code, flags=re.M)
    code = code.replace("TODO_Z(", "zz(") if "let zz = |" in code else code
    # rows with a count in them are tuples
    def cells(t):
        out, depth, cur = [], 0, ""
        for ch in t:
            depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(ch, 0)
            if ch == "," and depth == 0: out.append(cur.strip()); cur = ""
            else: cur += ch
        return [*out, cur.strip()] if cur.strip() else out

    def counted(m):
        names = m[2].split(", ")
        body = code[m.end():m.end() + 1500]
        counts = [i for i, n in enumerate(names) if re.search(rf"\bin 0\.\.{n}\b", body)]
        rows = [cells(r[1:-1]) for r in cells(m[3][1:-1])]
        if not counts or any(len(r) != len(names) or not re.fullmatch(r"\d+\.0(?:_f64)?", r[i]) for r in rows for i in counts): return m[0]
        todo.extend((m.end(), names[i]) for i in counts)
        for r in rows:
            for i in counts: r[i] = r[i].split(".")[0]
        return m[0].replace(f"[{m[2]}]", f"({m[2]})", 1).replace(m[3], "[" + ", ".join("(" + ", ".join(r) + ")" for r in rows) + "]")
    todo = []
    code = re.sub(r"^( *)for (?:\(\w+, )?\[([\w, ]+)\]\)? in (\[\[.*\]\])(?:\.into_iter\(\)\.enumerate\(\))? \{", counted, code, flags=re.M)
    for _, n in todo: code = re.sub(rf"/ {n}\b(?! as)", f"/ {n} as f64", re.sub(rf"\({n} - 1\.0\)", f"({n} as f64 - 1.0)", code))
    # a list of known length stays an array when it is taken apart
    code = re.sub(r"let \[([\w, ]+)\] = \((0\.\.3)\)\.map\(\|j\| \(0\.\.3\)\.map\(\|i\| ([\w.]+)\[\[i as f64, j as f64\]\] \* (\w+)\[i\]\)\.sum::<f64>\(\)\)\.collect::<Vec<_>>\(\);",
                  r"let V3([\1]) = \3.inv(\4);", code)
    code = re.sub(r"(let d = )vec!\[(\w+(?:\[\d\])? - .*)\];(?=\s*let V3)", r"\1v(\2);", code)
    code = re.sub(r"(let \[[\w, ]+\] = \[[^\n]*?\])\.into_iter\(\)(\.map\([^\n]*\))\.collect::<Vec<_>>\(\);", r"\1\2;", code)
    # the rotation that a closure can do without
    for name in [m[1] for m in re.finditer(r"let (\w+) = (?:move )?\|([^|]*)\| [^\n]*?\b(\w+)\.map_or\(", code)]:
        m = re.search(rf"let ({name}) = (?:move )?\|([^|]*)\| [^\n]*?\b(\w+)\.map_or\(", code)
        ps = [q.split(":")[0].strip() for q in m[2].split(",")]
        if m[3] not in ps: continue
        at = ps.index(m[3])
        code = code[:m.start()] + re.sub(rf"\b{m[3]}: \w+", f"{m[3]}: Option<M3>", m[0], count=1) + code[m.end():]
        out, pos = [], 0
        for c in re.finditer(rf"(?<![\w.]){m[1]}\(", code):
            i, depth, args = c.end(), 1, [c.end()]
            while depth:
                depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(code[i], 0)
                if depth == 1 and code[i] == ",": args.append(i + 1)
                i += 1
            args.append(i)
            if len(args) <= at + 1: continue
            val = code[args[at]:args[at + 1] - 1]
            if val.strip() in ("None", "") or val.strip().startswith("Some"): continue
            out.append(code[pos:args[at]] + f" Some({val.strip()})"); pos = args[at + 1] - 1
        code = "".join(out) + code[pos:]
    code = tidy(code)
    code = re.sub(r"^const (\w+): TODO = (Pair\(\[(?=v\(|\w+\.p\().*\));$", r"static \1: LazyLock<Pair<V3>> = LazyLock::new(|| \2);", code, flags=re.M)
    code = params(code)
    code = handed(triples(re.sub(r"\bTODO_f\.(add|sub)\(", r"f.\1(", code)))
    code = re.sub(r"let q = v\(p\[0\] - (\w+)\.c\[0\], p\[1\] - \1\.c\[1\], p\[2\] - \1\.c\[2\]\);\s*let \[x, y, z\] = \(\1\.r\.inv\(q\)\)\.0;", r"let V3([x, y, z]) = \1.inv(p);", code)
    for m in list(re.finditer(r"^((?:pub )?fn \w+\(.*\) -> )Vec<f64> \{\n(?:(?!\}\n).*\n)*? +(\[.*\])\n\}", code, re.M))[::-1]:  # `return x, y`
        d = n = 0
        for c in m[2][1:-1]:
            d += {"(": 1, "[": 1, ")": -1, "]": -1}.get(c, 0); n += c == "," and not d
        if n < 6 and "vec!" not in m[2] and ".." not in m[2]: code = code[:m.start()] + m[0].replace("Vec<f64>", f"[f64; {n + 1}]", 1) + code[m.end():]
    return shapes(code.replace("= Pair([]);", "= Pair([V3::default(); 2]);"))


def shapes(code):
    """What was a tuple, a vector or a pair of indices in Python and is an array in Rust."""
    for nm in set(re.findall(r"let (?:mut )?(\w+) = Pair\(\[\s*\[", code)):
        code = re.sub(rf"let \(([^()]*)\) = {nm}\[", rf"let [\1] = {nm}[", code)
    code = re.sub(r"&(v\([^()]*\) \* [\w.]+)(?=[,)])", r"&(\1).0", code)
    code = re.sub(r"for _ in (\[-1\.0, 1\.0\] \{\s*let [^=]*= \w+\[)_\]", r"for sx in \1sx]", code)
    code = re.sub(r"(let \[\w+, \w+, \w+\] = )\(0\.\.3\)(\.map\(.*\))\.collect::<Vec<_>>\(\);", r"\1[0, 1, 2]\2;", code)
    return re.sub(r"(\w+)\[\[(\d)(?:\.0)?, (?:(\d)(?:\.0)?|(\w+)(?: as f64)?)\]\]", lambda m: f"{m[1]}.0[{m[3] or m[4]}][{m[2]}]", code)


def by_element(src):
    """Arithmetic on a whole list of parameters, as a list comprehension: `1 + np.sin(np.linspace(0, 3, 9))`."""
    fns = {"np." + n for n in ("sin", "cos", "abs", "sqrt", "exp", "clip", "minimum", "maximum", "tanh", "sign")}
    lines = src.split("\n")
    starts = [0]
    for l in lines: starts.append(starts[-1] + len(l.encode()) + 1)
    raw, edits, stores = src.encode(), [], []

    def scan(n, lists):
        if isinstance(n, (ast.BinOp, ast.UnaryOp)) or isinstance(n, ast.Call) and ast.unparse(n.func) in fns:
            ok, seen = True, set()

            def leaf(q):
                nonlocal ok
                if isinstance(q, ast.BinOp) and not isinstance(q.op, ast.MatMult): leaf(q.left); leaf(q.right)
                elif isinstance(q, ast.UnaryOp): leaf(q.operand)
                elif isinstance(q, ast.Call) and ast.unparse(q.func) in fns: [leaf(e) for e in q.args]
                elif isinstance(q, ast.Call) and ast.unparse(q.func) == "np.interp": leaf(q.args[0])
                elif isinstance(q, ast.Call) and ast.unparse(q.func) == "np.linspace" or isinstance(q, ast.Name) and q.id in lists: seen.add(ast.unparse(q))
                elif isinstance(q, ast.Name) and next((k for l, i, k in stores[::-1] if i == q.id and l < q.lineno), False): ok = False
                elif any(isinstance(e, (ast.Slice, ast.List, ast.Tuple)) or isinstance(e, ast.Call) and ast.unparse(e.func) in ("np.linspace", "np.array") for e in walk(q)): ok = False
            leaf(n)
            if ok and len(seen) == 1:
                a, b = starts[n.lineno - 1] + n.col_offset, starts[n.end_lineno - 1] + n.end_col_offset
                one = seen.pop()
                body = ast.unparse(n).replace(one, "t_") if "(" in one else re.sub(rf"\b{one}\b", "t_", ast.unparse(n))
                edits.append((a, b, f"[{body} for t_ in {one}]".encode()))
                return
        for c in ast.iter_child_nodes(n): scan(c, lists)
    for fn in [n for n in ast.parse(src).body if isinstance(n, ast.FunctionDef)]:
        stores.clear()
        put = [n for n in walk(fn) if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name)]
        lists = {n.targets[0].id for n in put if ast.unparse(n.value).startswith("np.linspace(") and ast.unparse(n.value).endswith(")") and isinstance(n.value, ast.Call)}
        lists = {n for n in lists if sum(q.id == n and isinstance(q.ctx, ast.Store) for q in walk(fn) if isinstance(q, ast.Name)) == 1}
        for n in put: stores.append((n.lineno, n.targets[0].id, ast.unparse(n.value).startswith(("np.array(", "_n(", "np.cross("))))
        stores += [(n.lineno, q.id, False) for n in walk(fn) if isinstance(n, ast.For) for q in walk(n.target) if isinstance(q, ast.Name)]
        stores.sort()
        scan(fn, lists)
    for a, b, t in sorted(edits)[::-1]: raw = raw[:a] + t + raw[b:]
    return raw.decode()


def points(src):
    """`A(x, y, z)` and `A(p)` of the yokai kits as `np.array`; the short name `pick` as `config.fdm_pick`."""
    src = re.sub(r"^ *([AV]) = np\.(?:as)?array\n(?s:(.*))", lambda m: re.sub(rf"\b{m[1]}\(", "np.array(", m[2]), src, count=1, flags=re.M)
    src = re.sub(r"^def [AV]\(x, y, z\):\n    return np\.array\(\[x, y, z\], (?:dtype=)?float\)\n(?s:(.*))", lambda m: re.sub(r"\bV\(([^()]*)\)", r"np.array([\1])", m[1]), src, count=1, flags=re.M)
    if re.search(r"^from detailed\.yokai_?kit import .*\bA\b|^A = lambda|^def A\((?!.*\bH\b)", src, re.M):
        src = re.sub(r"^A = lambda.*\n|^def A\(.*\n(?: .*\n)+", "", src, flags=re.M)
        raw = src.encode()
        starts = [0]
        for l in src.split("\n"): starts.append(starts[-1] + len(l.encode()) + 1)
        at = lambda l, c: starts[l - 1] + c
        edits = []
        for n in walk(ast.parse(src)):
            if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "A":
                i, j = at(n.lineno, n.col_offset), at(n.end_lineno, n.end_col_offset)
                if len(n.args) == 1 and isinstance(n.args[0], ast.Starred):  # `A(*p)`
                    edits.append((i, at(n.args[0].value.lineno, n.args[0].value.col_offset), b"np.asarray(")); continue
                three = len(n.args) == 3
                edits += [(i, i + 2, b"np.array([" if three else b"np.asarray("), (j - 1, j, b"])" if three else b")")]
                if len(n.args) == 2:  # the type
                    edits[-1] = (at(n.args[0].end_lineno, n.args[0].end_col_offset), j, b")")
        for a, b, t in sorted(edits)[::-1]: raw = raw[:a] + t + raw[b:]
        src = raw.decode()
    src = re.sub(r"^def _pick\(a, b\):\n    return config\.fdm_pick\(a, b\)\n", "_pick = config.fdm_pick\n", src, flags=re.M)
    src = re.sub(r"\b(_?fp|_pick)\b(?=\(|( = |, .* = |$).*config\.fdm_pick)", "pick", src) if re.search(r"\b(_?fp|_pick)\b.* = .*config\.fdm_pick", src) else src
    if re.search(r"\bpick\b.* = .*config\.fdm_pick$", src, re.M):
        src = re.sub(r"^ *pick = config\.fdm_pick\n", "", src, flags=re.M)
        src = re.sub(r"^( *)(.+), pick = (.+), config\.fdm_pick$", r"\1\2 = \3", src, flags=re.M)
        src = re.sub(r"^( *)pick, (.+) = config\.fdm_pick, (.+)$", r"\1\2 = \3", src, flags=re.M)
        src = re.sub(r"\bpick\(", "config.fdm_pick(", src)
    return src


def lists(code):
    """`for x in cfg.choose(A, B)`: the two lists of literals as slices, as they may differ in length."""
    def split(t):
        out, d, a = [], 0, 0
        for i, c in enumerate(t):
            d += {"(": 1, "[": 1, ")": -1, "]": -1}.get(c, 0)
            if c == "," and not d: out.append(t[a:i].strip()); a = i + 1
        return [q for q in out + [t[a:].strip()] if q]
    def either(m):
        a, b = split(m[2]), split(m[3])
        return m[0] if len(a) == len(b) else f"in (if {m[1]} {{ &[{m[2]}][..] }} else {{ &[{m[3]}] }}).iter().copied()"
    code = re.sub(r"in \(if ([^{}]*) \{ \[([^{}]*)\] \} else \{ \[([^{}]*)\] \}\)\s*\.(?:iter\(\)\.copied|into_iter)\(\)", either, code)
    at = 0
    while m := re.search(r"\bin cfg\.choose\(", code[at:]):
        i = e = at + m.end()
        d = 1
        while d: d += {"(": 1, "[": 1, ")": -1, "]": -1}.get(code[e], 0); e += 1
        at = i
        two = [re.sub(r"^v\((.*)\)$", r"[\1]", q, flags=re.S) if q != "()" else "[]" for q in split(code[i:e - 1])]
        if len(two) != 2 or any(q[0] != "[" for q in two): continue
        tail = re.match(r"\.into_iter\(\)", code[e:])
        a, b = (split(q[1:-1]) for q in two)
        new = f"[{', '.join(a)}], [{', '.join(b)}])" if len(a) == len(b) else f"&[{', '.join(a)}][..], &[{', '.join(b)}]).iter().copied()"
        code = code[:i] + new + code[e + (tail.end() if tail and len(a) != len(b) else 0):]
    return code


def pushes(src):
    """`ad = lambda p, k: ops.append(("add", p, k))`: its calls become the append itself."""
    for m in re.finditer(r"^( +)(\w+) = lambda p, k: ops\.append\(\(\"(add|sub)\", p, k\)\).*\n", src, re.M):
        i = src.index(m[0]) + len(m[0])
        j = re.search(r"^\S|\Z", src[i:], re.M).start() + i
        out, t = "", src[i:j]
        while q := re.search(rf"(?<![\w.]){m[2]}\(", t):
            e, d = q.end(), 1
            while d: d += {"(": 1, ")": -1}.get(t[e], 0); e += 1
            out += t[:q.start()] + f'ops.append(("{m[3]}", {t[q.end():e - 1]}))'; t = t[e:]
        src = src[:i] + out + t + src[j:]
    return re.sub(r"^ +\w+ = lambda p, k: ops\.append\(.*\n", "", src, flags=re.M)


def points_whole(src):
    """`P = lambda x, y, z: c + M @ np.array([x, y, z], float)` and `P = lambda *p: c + M @ V(*p)`: functions of a point."""
    whole = set(re.findall(r"^def (V)\((?:\*p|x, y, z)\):\n(?:    \"\"\".*\n)?    return np\.(?:as)?array\((?:p|\[x, y, z\])", src, re.M))
    src = re.sub(r"^def V\((?:\*p|x, y, z)\):\n(?:    .*\n)+", "", src, flags=re.M) if whole else src
    if whole: src = re.sub(r"\bV\(\*(\w+)\)", r"np.asarray(\1, float)", src)
    names = set()
    def one(m):
        body = re.sub(r"np\.(?:as)?array\(\[x, y, z\](?:, float)?\)|np\.asarray\(" + (m[3] or "p") + r"(?:, float)?\)", "q_", m[4])
        if re.search(r"\b(x|y|z)\b" if not m[3] else rf"\b{m[3]}\b", body) or "q_" not in body: return m[0]
        names.add(m[2])
        return f"{m[1]}{m[2]} = lambda q_: {body.replace('q_', 'np.asarray(q_, float)')}"
    src = re.sub(r"^( +)(\w+) = lambda (?:x, y, z|\*(\w+)): ([^#\n]*)", one, src, flags=re.M)
    raw = src.encode()
    starts = [0]
    for l in src.split("\n"): starts.append(starts[-1] + len(l.encode()) + 1)
    at = lambda n: (starts[n.lineno - 1] + n.col_offset, starts[n.end_lineno - 1] + n.end_col_offset)
    edits = []
    for n in ast.walk(ast.parse(src)):
        if not (isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id in names | whole): continue
        i, j = at(n.args[0])[0], at(n)[1] - 1
        three = len(n.args) == 3
        if n.func.id in whole:
            if three: edits += [(at(n)[0], i, b"np.array(["), (at(n.args[2])[1], j + 1, b"], float)")]
        elif three: edits += [(i, i, b"("), (j, j, b")")]
        elif isinstance(n.args[0], ast.Starred): edits += [(i, i + 1, b"")]
    for a, b, t in sorted(edits)[::-1]: raw = raw[:a] + t + raw[b:]
    return raw.decode()


def components(src):
    """`tuple(p[k] + R[k, 1] * x for k in range(3))` as the sum of vectors it is; `def flap(u, v, p=p)` without the `p=p`."""
    raw = src.encode()
    starts = [0]
    for l in src.split("\n"): starts.append(starts[-1] + len(l.encode()) + 1)
    at = lambda n: (starts[n.lineno - 1] + n.col_offset, starts[n.end_lineno - 1] + n.end_col_offset)
    edits = []

    class Whole(ast.NodeTransformer):
        def __init__(self, k): self.k = k

        def visit_Subscript(self, n):
            i = n.slice
            if isinstance(i, ast.Name) and i.id == self.k:
                return ast.parse(f"np.array([{ast.unparse(n.value)[1:-1]}])", mode="eval").body if isinstance(n.value, (ast.Tuple, ast.List)) else n.value
            if isinstance(i, ast.Tuple) and len(i.elts) == 2 and isinstance(i.elts[0], ast.Name) and i.elts[0].id == self.k:
                return ast.parse(f"{ast.unparse(n.value)}[:, {ast.unparse(i.elts[1])}]", mode="eval").body
            return self.generic_visit(n)

        def visit_IfExp(self, n):  # `-h if k == 2 else 0`: one component only
            t = n.test
            if isinstance(t, ast.Compare) and ast.unparse(t.left) == self.k and isinstance(t.ops[0], ast.Eq) and ast.unparse(n.orelse) in ("0", "0.0") and not uses(n.body, self.k):
                q = ["0.0"] * 3; q[t.comparators[0].value] = ast.unparse(n.body)
                return ast.parse(f"np.array([{', '.join(q)}])", mode="eval").body
            return self.generic_visit(n)

    def terms(n): return terms(n.left) + terms(n.right) if isinstance(n, ast.BinOp) and isinstance(n.op, (ast.Add, ast.Sub)) else [n]
    uses = lambda n, k: any(isinstance(q, ast.Name) and q.id == k for q in ast.walk(n))

    def scan(n, inside):
        for c in ast.iter_child_nodes(n): scan(c, inside or isinstance(n, ast.FunctionDef))
        gen = None
        if isinstance(n, ast.Call) and len(n.args) == 1 and ast.unparse(n.func) in ("tuple", "np.array", "np.asarray", "list"): gen = n.args[0]
        if isinstance(n, ast.Return) and isinstance(n.value, ast.ListComp) and inside: gen = n = n.value
        if isinstance(gen, (ast.GeneratorExp, ast.ListComp)) and len(gen.generators) == 1:
            g = gen.generators[0]
            if ast.unparse(g.iter) == "range(3)" and isinstance(g.target, ast.Name) and not g.ifs and all(uses(t, g.target.id) for t in terms(gen.elt)):
                e = Whole(g.target.id).visit(ast.parse(ast.unparse(gen.elt), mode="eval").body)
                if not uses(e, g.target.id): edits.append((*at(n), f"({ast.unparse(e)})".encode()))
        if isinstance(n, ast.FunctionDef) and inside and n.args.defaults and [a.arg for a in n.args.args[:3]] != ["X", "Y", "Z"]:
            a, d = n.args.args, n.args.defaults
            keep = len(a) - len(d)
            if all(isinstance(q, ast.Name) and q.id == b.arg for b, q in zip(a[keep:], d)):
                i, j = (at(a[keep - 1])[1] if keep else at(a[0])[0]), at(d[-1])[1]
                edits.append((i, j, b""))
    scan(ast.parse(src), False)
    done = len(raw) + 1
    for a, b, t in sorted(edits, reverse=True):
        if b <= done: raw = raw[:a] + t + raw[b:]; done = a
    return raw.decode()


def triples(code):
    """`for a, b, c in zip(x, y, z)`: Rust pairs the pairs."""
    for m in list(re.finditer(r"\.zip\(", code))[::-1]:
        def close(i):
            d = 1
            while d: d += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(code[i], 0); i += 1
            return i
        i = close(m.end())
        if not code.startswith(".zip(", i): continue
        i = close(i + 5)
        name = r"((?:\x01\d+\x02)?\w+)"
        q = re.compile(rf"\.map\((?:move )?\|\({name}, {name}, {name}\)\|").match(code, i)
        if not q and re.match(r" \{", code[i:]):
            q = ([None] + [q for q in re.finditer(rf"for \({name}, {name}, {name}\) in ", code[:m.start()]) if "\n" not in code[q.end():m.start()]])[-1]
        if q: code = code[:q.start()] + q[0].replace(f"({q[1]}, {q[2]}, ", f"(({q[1]}, {q[2]}), ") + code[q.end():]
    return code


def params(code):
    """What a closure's parameters are used for: a count is usize, a list written in the call is a slice."""
    def args(i):
        out, d, a = [], 0, i
        while d >= 0:
            c = code[i]
            d += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(c, 0)
            if d < 0 or c == "," and not d: out.append((a, i)); a = i + 1
            i += 1
        return [(a, b) for a, b in out if code[a:b].strip()]
    at = 0
    while m := re.compile(r"let (?:\x01\d+\x02)?(\w+) = \|([^|]*)\| ?").search(code, at):
        at = m.end()
        stop = code.find("\n}\n", at)
        i, d = at, 0
        while d or code[i] != ";": d += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(code[i], 0); i += 1
        body, end = code[at:i], i
        ps, count = [q.strip() for q in re.split(r",(?![^()]*\))", m[2])], set()
        for j, q in enumerate(ps):
            n, _, t = q.partition(": ")
            if t == "f64" and re.search(rf"\blimb\([^;]*, {n},?\s*\)|0\.\.{n}\b", body):
                count.add(j); ps[j] = f"{n}: usize"
                body = re.sub(rf"(/ |\(){n}(?= - 1\.0| [-+*/]|[;),])(?!,?\s*\)*[,;]?\s*0\.\d)", rf"\1{n} as f64", body) if re.search(rf"/ \(?{n}\b", body) else body
        slices = {j for j, q in enumerate(ps) if ": &[" in q}
        if not count and not slices: continue
        edits = []
        for c in re.compile(rf"(?<![\w.]){m[1]}\(").finditer(code, end, stop if stop > 0 else len(code)):
            for j, (a, b) in enumerate(args(c.end())):
                t = code[a:b]
                if j in slices: t = re.sub(r"^(\s*)vec!\[", r"\1&[", t)
                if j in count: t = re.sub(r"\bcfg\.pick\((\d+)\.0, (\d+)\.0\)", r"cfg.choose(\1, \2)", re.sub(r"^(\s*)(\d+)\.0(\s*)$", r"\1\2\3", t)).replace(" as f64", "")
                if t != code[a:b]: edits.append((a, b, t))
        for a, b, t in edits[::-1]: code = code[:a] + t + code[b:]
        code = code[:m.start()] + m[0].replace(m[2], ", ".join(ps)) + body + code[end:]
    return code


def handed(code):
    """Closures that change the field or draw numbers take the field and the generator as parameters."""
    def close(i, stop):
        d = 0
        while i < len(code):
            c = code[i]
            d += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(c, 0)
            if d < 0 or not d and c in stop: return i
            i += 1
        return i
    at = 0
    while m := re.compile(r"let (?:\x01\d+\x02)?(?:mut )?(\w+) = \|([^|]*)\| ?").search(code, at):
        at = m.end()
        end = close(m.end(), ";")
        body = code[m.end():end]
        take = [(n, t) for n, t, r in (("f", "&mut Field", r"(?<![\w.])f\.(?:add|sub|apply_ops)\(|\((?:cfg, )?f,"), ("rng", "&mut Rng", r"(?<![\w.])rng\.|\brng[,)]"))
                if re.search(r, body) and not re.search(rf"\b{n}:", m[2]) and not re.search(rf"let mut {n}\b", body)]
        if not take: continue
        fn = code.rfind("\nfn ", 0, m.start()); fn = max(fn, code.rfind("\npub fn ", 0, m.start()))
        stop = code.find("\n}\n", end)
        head = code[fn:m.start()]
        give = ", ".join(n if re.search(rf"\b{n}: &mut", head) else f"&mut {n}" for n, _ in take)
        tail = re.sub(rf"(?<![\w.]){m[1]}\((\)?)", lambda q: f"{m[1]}({give}" + (")" if q[1] else ", "), code[end:stop])
        code = code[:m.start()] + f"let {m[1]} = |{', '.join([f'{n}: {t}' for n, t in take] + ([m[2]] if m[2].strip() else []))}| " + body + tail + code[stop:]
    return code


def shorter(src):
    """Python idioms with a plain equivalent: other names of a method, margins of parts, notes kept in a dict, texture on the skin."""
    if re.search(r"^ +Z = lambda|^def Z\(", src, re.M): src = re.sub(r"\bZ(?=\(| = lambda)", "z_at", src)  # Z is the grid's
    src = re.sub(r"np\.angle\(np\.exp\(1j \* (\([^()]*(?:\([^()]*\)[^()]*)*\)|\w+)\)\)", r"np.arctan2(np.sin(\1), np.cos(\1))", src)
    src = re.sub(r"^ *(\w+), (\w+), (\w+) = np\.broadcast_arrays\(\1, \2, \3\)\n", "", src, flags=re.M)
    src = re.sub(r"= np\.broadcast_arrays\((.*)\)$", r"= \1", src, flags=re.M)
    src = re.sub(r"^( *)(\w+)\[([012])\], (\w+)\[([012])\] = \((.*), (.*)\)$", r"\1\2[\3] = \6\n\1\4[\5] = \7", src, flags=re.M)
    src = src.replace("np.mod(", "_mod(")
    src = re.sub(r"^( *)los, his = zip\(\*\[(\w+)\.bbox\(\) for op, \2, \w+ in (.*) if op == \"add\"\]\)\n *lo, hi = np\.min\(los, 0\) - ([\d.]+), np\.max\(his, 0\) \+ ([\d.]+)\n(?: *lo\[:2\] = np\.minimum\(lo\[:2\], -(\w+)\)\n *hi\[:2\] = np\.maximum\(hi\[:2\], \6\)\n)?",
                 lambda m: f"{m[1]}lo, hi = _ops_box({m[3]}, {m[4]}, {m[5]}, {m[6] or 0})\n", src, flags=re.M)
    lines = src.split("\n")
    for n in ast.walk(ast.parse(src)):  # a list that only the box needs
        if isinstance(n, ast.Assign) and isinstance(n.value, ast.BinOp) and isinstance(n.targets[0], ast.Name) and f"_ops_box({n.targets[0].id}," in src and len(re.findall(rf"\b{n.targets[0].id}\b", src)) == 2:
            lines[n.lineno - 1:n.end_lineno] = [""] * (n.end_lineno - n.lineno + 1)
            src = "\n".join(lines).replace(f"_ops_box({n.targets[0].id},", f"_ops_box({ast.unparse(n.value)},")
            lines = src.split("\n")
    src = points_whole(src)
    asked = set(re.findall(r'INFO(?:\[|\.get\()"(\w+)"', src[src.find("def measure_height"):])) if "def measure_height" in src else set()
    for a in asked:
        src = re.sub(rf'^( *)INFO\["{a}"\] = ', rf"\1{a}_told = ", src, flags=re.M)
    raw = src.encode()
    starts = [0]
    for l in src.split("\n"): starts.append(starts[-1] + len(l.encode()) + 1)
    at = lambda n: (starts[n.lineno - 1] + n.col_offset, starts[n.end_lineno - 1] + n.end_col_offset)
    seg = lambda n: raw[slice(*at(n))].decode()
    edits = []

    def drop(q):
        t = q.targets[0] if isinstance(q, ast.Assign) else None
        if isinstance(q, ast.Delete) or isinstance(t, ast.Attribute) and t.attr == "pad": return True
        k = t if isinstance(t, ast.Subscript) and ast.unparse(t.value) == "INFO" else None
        return k is not None and not (isinstance(k.slice, ast.Constant) and k.slice.value in asked) or isinstance(q, ast.Expr) and ast.unparse(q).startswith("INFO.")
    for n in ast.walk(ast.parse(src)):
        for f_ in ("body", "orelse"):
            b = getattr(n, f_, None)
            if not isinstance(b, list): continue
            gone = [q for q in b if drop(q)]
            for q in gone:  # a part built on the way to a number that nobody asks for stays
                built = next((c for c in ast.walk(q) if isinstance(c, ast.Call) and any(ast.unparse(a) == "f" for a in c.args)), None)
                edits.append((*at(q), seg(built) if built else "pass"))
        if isinstance(n, ast.Expr) and isinstance(n.value, ast.Call) and isinstance(n.value.func, ast.Attribute) and n.value.func.attr == "apply":
            c = n.value
            kw = {k.arg: k.value for k in c.keywords}
            op = kw.get("op", c.args[1] if len(c.args) > 1 else None)
            if isinstance(op, ast.Constant) and op.value in ("add", "sub") and not any(isinstance(q, ast.Call) and getattr(q.func, "attr", "") == "apply" for q in ast.walk(c) if q is not c):
                k = kw.get("k", c.args[2] if len(c.args) > 2 else None)
                edits.append((at(c.func.value)[1], at(c)[1], f".{op.value}({seg(c.args[0])}{', k=' + seg(k) if k is not None else ''})"))
        if isinstance(n, ast.FunctionDef):  # P = L.p
            stores = [q.id for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store)] + [a.arg for q in ast.walk(n) if isinstance(q, (ast.FunctionDef, ast.Lambda)) for a in q.args.args]
            put = [q for q in ast.walk(n) if isinstance(q, ast.Assign) and len(q.targets) == 1]
            other = {}
            for q in put:
                t, v_ = q.targets[0], q.value
                pairs = list(zip(t.elts, v_.elts)) if isinstance(t, ast.Tuple) and isinstance(v_, ast.Tuple) and len(t.elts) == len(v_.elts) else [(t, v_)]
                method = lambda a, b: isinstance(a, ast.Name) and isinstance(b, ast.Attribute) and isinstance(b.value, ast.Name) and b.attr in ("p", "P", "ell", "cone", "sphere", "box", "solid") and stores.count(a.id) == 1 and stores.count(b.value.id) <= 1
                mine = [(a, b) for a, b in pairs if method(a, b)]
                if not mine: continue
                for a, b in mine: other[a.id] = seg(b)
                rest = [(a, b) for a, b in pairs if (a, b) not in mine]
                edits.append((*at(q), f"{', '.join(seg(a) for a, _ in rest)} = {', '.join(seg(b) for _, b in rest)}" if rest else "pass"))
            for q in ast.walk(n):
                if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load) and q.id in other: edits.append((*at(q), other[q.id]))
    edits.sort(key=lambda e: (e[0], -e[1]))
    kept, end = [], -1
    for e in edits:
        if e[0] >= end: kept.append(e); end = e[1]
    for a, b, t in kept[::-1]: raw = raw[:a] + t.encode() + raw[b:]
    out = raw.decode()
    try: ast.parse(out)
    except SyntaxError: return src
    # texture on the skin only, worked out in several steps
    def skin(m):
        f_, idx, band, pts, mid, new = m[2], m[1], m[3], m[4], m[5], m[6]
        first, t = [], new
        for l in mid.splitlines()[::-1]:
            q = re.match(r"    (\w+) = ([^#]*)", l)
            if "Noise3(" in l and "[" not in l: first.insert(0, l)
            elif q and "=" not in q[2]: t = re.sub(rf"\b{q[1]}\b", lambda _: f"({q[2].strip()})", t)
            elif l.strip(): return m[0]
        t = re.sub(rf"\b{pts}\[:, ([012])\]", lambda q: "XYZ"[int(q[1])], t)
        if re.search(rf"\b({pts}|{idx})\b", t): return m[0]
        return "\n".join([*first, f"    X, Y, Z = {f_}.grid()", f"    {f_}.d = np.where(np.abs({f_}.d) < {band}, {f_}.d + {t}, {f_}.d)"]) + "\n"
    out = re.sub(r"    (\w+) = np\.nonzero\(np\.abs\((\w+)\.d\) < ([\w.]+)\) *(?:#.*)?\n    (\w+) = \2\.lo \+ \2\.h \* np\.stack\(\1, 1\)[^\n]*\n((?:    \w[^\n]*\n){0,4}?)    \2\.d\[\1\] = \(\2\.d\[\1\] \+ (.*)\)\.astype\(np\.float32\)\n", skin, out)
    out = re.sub(r"^( *)(\w+)\.d = np\.maximum\(\2\.d, ([\w. -]+) - np\.broadcast_to\(\2\.grid\(\)\[2\], \2\.d\.shape\)\)(?:\.astype\(np\.float32\))?$", r"\1\2.floor(\3)", out, flags=re.M)
    out = re.sub(r"^( *)(\w+) = base_dims\((.*)\)\[0\]$", r"\1\2, _, _ = base_dims(\3)", out, flags=re.M)
    return re.sub(r"\(X \*\* 2 \+ Y \*\* 2\) \*\* 0\.5", "np.sqrt(X ** 2 + Y ** 2)", out)


def norm(src):
    """The ends of build() in fewer words: one name for "without the crumbs" and "the largest piece", grid radii in place."""
    # the end that `yokai_kit.merge` and `finish` were taken from
    end = re.compile(r"(?:    # .*trim.*\n)?    X, Y, Z = f\.grid\(\)\n    \w+ = np\.(?:sqrt\(X \*\* 2 \+ Y \*\* 2\)|hypot\(X, Y\))\n    f\.d = np\.maximum\(f\.d, -0\.55 - .*\n"
                     r"    f\.d = smax\(f\.d, \w+ - \(R_top - 0\.12 \+ \(R - R_top\) \* np\.clip\(\(Z - 0\.4\) / 2\.0, 0, 1\)\), 0\.12\).*\n    f\.fill_voids\(\)\n"
                     r"    m = bevel_base\(META\[\"diam\"\]\) \+ f\.to_manifold\(\)\.translate\(\(0, 0, H\)\)\n((?:.*\n)*?)    parts = m\.decompose\(\)\n    if len\(parts\) > 1:\n(?: {8}.*\n)+((?:    HEAD_TOP.*\n)?)    return m\.simplify\(config\.vox\(0\.006\)\)")
    if end.search(src):
        src = end.sub(r'\1\2    return finish(f, META["diam"])', src)
        src = re.sub(r"    (\w+) = \(slice\(None\), slice\(None\), slice\(0, (\w+)\.d\.shape\[2\]\)\)\n    f\.d\[\1\] = -smax\(-f\.d\[\1\], -\2\.d, ([\d.]+)\).*\n", r"    merge(f, \2, \3)\n", src)
        src = src.replace("import numpy as np\n", "import numpy as np\nfrom detailed.yokai_kit import finish, merge\n", 1)
    for m in re.finditer(r"^def (_\w+)\(L, X, Y, Z\):\n    q = \(X - L\.c\[0\], Y - L\.c\[1\], Z - L\.c\[2\]\)\n    return .*\n+", src, re.M):
        src = re.sub(rf"\b{m[1]}\(", "_unlocal(", src.replace(m[0], ""))
    src = re.sub(r"^( +)(\w+) = np\.stack\(\[X - (\w+)\.c\[0\], Y - \3\.c\[1\], Z - \3\.c\[2\]\], -1\) @ \3\.R\n +(\w+), (\w+), (\w+) = \2\[\.\.\., 0\], \2\[\.\.\., 1\], \2\[\.\.\., 2\]\n",
                 r"\1\4, \5, \6 = _unlocal(\3, X, Y, Z)\n", src, flags=re.M)
    # the point in a frame, written out: `[M[0, i] * (X - L.c[0]) + ... for i in range(3)]`
    src = re.sub(r"[\[(](\w+(?:\.R)?)\[0, i\] \* \(X - (\w+)\.c\[0\]\) \+ \1\[1, i\] \* \(Y - \2\.c\[1\]\) \+ \1\[2, i\] \* \(Z - \2\.c\[2\]\) for i in (?:range\(3\)|\(0, 1, 2\))[\])]",
                 r"_unlocal(\2, X, Y, Z)", src)
    src = re.sub(r"^ +del \w+\n", "", src, flags=re.M)
    src = re.sub(r"\bTri\(\*t, ", "Tri(t[0], t[1], t[2], ", src)
    src = re.sub(r"\b([XY])\[:, :, :1\]", r"\1", pushes(points(src))).replace("[..., None]", "")
    src = re.sub(r"    (\w+) = f\.to_manifold\(\)\n    parts = \1\.decompose\(\)\n    if len\(parts\) > 1:\n(?:        print\(.*\n)?"
                 r"        (\w+) = \[p for p in parts if p\.volume\(\) > ([\d.]+)\]\n        \1 = \2\[0\]\n        for \w+ in \2\[1:\]:\n            .*\n",
                 r"    \1 = _over(f.to_manifold(), \3)\n", src)
    src = re.sub(r"Manifold\.batch_boolean\(\[(.*)\], OpType\.Add\)", lambda m: "(" + m[1].replace(", ", " + ") + ")", src)
    src = re.sub(r"    parts = \((.*)\)\.decompose\(\)\n(?:    if len\(parts\) > 1:\n        print\(.*\n(?: {14,}.*\n)*)?    return max\(parts, key=.*\n", r"    return _largest(\1)\n", src)
    src = re.sub(r"^( *)(\w+)\.d ([-+])= (.*?)( *#.*)?$", r"\1\2.d = \2.d \3 (\4)\5", src, flags=re.M)
    src = re.sub(r"^( *)(\w+)\.d\[\2\.d == 0\] = (\S+)$", r"\1\2.d = np.where(\2.d == 0.0, \3, \2.d)", src, flags=re.M)
    src = src.replace(".tolist()", "")
    for m in list(re.finditer(r"^ +(\w+), (\w+) = (\w+)\.derivative\(\), (\w+)\.derivative\(\)\n", src, re.M)):
        src = src.replace(m[0], "")
        for d, p in ((m[1], m[3]), (m[2], m[4])): src = re.sub(rf"\b{d}\(([^()]*)\)", rf"{p}(\1, 1)", src)
    src = re.sub(r"np\.(?:concatenate\(\[\[0(?:\.0)?\], |r_\[0(?:\.0)?, )np\.cumsum\(np\.linalg\.norm\(np\.diff\((?:np\.(?:as)?array\()?([\w.]+)\)?, axis=0\), axis=1\)\)(?:\]\)|\])", r"_arclen(\1)", src)
    src = re.sub(r"np\.concatenate\(\[\[0\], np\.cumsum\(\[np\.linalg\.norm\(b - a\) for a, b in zip\((\w+)\[:-1\], \1\[1:\]\)\]\)\]\)", r"_arclen(\1)", src)
    src = re.sub(r"\btuple\(float\((\w+)\) for \1 in ([^\n]+?\))\)(?= for |\n|,|\])", r"\2", src)
    src = re.sub(r"\b(?:np\.array|np\.asarray|A)\(\[float\((\w+)\) for \1 in ([^\n\]]+)\]\)", r"\2", src)
    src = re.sub(r"np\.stack\((frame\(.*?\)), 1\)", r"\1", src)
    for q in re.findall(r"^    ([A-Z]) = (\w+)\.ell$", src, re.M):  # a short name of a method
        src = re.sub(rf"^    {q[0]} = {q[1]}\.ell\n((?:    .*\n|\n)*)", lambda m: re.sub(rf"\b{q[0]}\(", f"{q[1]}.ell(", m[1]), src, flags=re.M)
    src = re.sub(r"base_dims\(D\)", 'base_dims(META["diam"])', src)
    src = re.sub(r"\bnp\.round\(([^(),]+)\)", r"round(\1)", src)
    src = re.sub(r"^ +X, Y(?:, Z)? = np\.broadcast_arrays\(X, Y(?:, Z)?\)\n", "", src, flags=re.M)
    src = re.sub(r"np\.stack\(list\(frame\((.+?)\)\[:2\]\) \+ \[\1\], 1\)", r"frame_matrix(\1)", src)
    src = re.sub(r"^ +X, Y, Z = np\.broadcast_arrays\(X, Y, Z\)\n", "", src, flags=re.M)
    src = re.sub(r"np\.broadcast_to\((\w+), \w+\.d\.shape\)", r"\1", src)
    src = re.sub(r"^( +)(\w+) = np\.sqrt\(X \*\* 2 \+ Y \*\* 2\)\n", r"\1\2 = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)\n", src, flags=re.M)
    src = re.sub(r"\b_fill_voids\((\w+)\)(?!:)", r"\1.fill_voids()", src)
    # only the pieces that stand on the base
    src = re.sub(r"    m = f\.to_manifold\(\)\n    parts = m\.decompose\(\)\n    if len\(parts\) > 1:\n(?:        print\(.*\n)?"
                 r"        (\w+) = \[(\w+) for \2 in parts if \2\.volume\(\) > ([\d.]+) and \2\.bounding_box\(\)\[2\] < H\].*\n(?:        print\(.*\n)?"
                 r"        m = \1\[0\]\n        for (\w+) in \1\[1:\]:\n            m = m \+ \4\n", r"    m = _grounded(f.to_manifold(), \3, H)\n", src)
    # texture on the skin only
    def skin(m):
        t = m[4]
        for i, c in enumerate("XYZ"): t = t.replace(f"{m[3]}[:, {i}]", c)
        return m[0] if m[3] + "[" in t else f"    X, Y, Z = {m[2]}.grid()\n    {m[2]}.d = np.where(np.abs({m[2]}.d) < {m[5]}, {m[2]}.d + {t}, {m[2]}.d)\n"
    src = re.sub(r"    (\w+) = np\.nonzero\(np\.abs\((\w+)\.d\) < ([\d.]+)\)\n    (\w+) = \2\.lo \+ \2\.h \* np\.stack\(\1, 1\)\n    \2\.d\[\1\] = \(\2\.d\[\1\] \+ (.*)\)\.astype\(np\.float32\)\n",
                 lambda m: skin([None, m[1], m[2], m[4], m[5], m[3]]), src)
    def band(m):
        t = m[8]
        for i, c in zip((m[4], m[5], m[6]), "XYZ"): t = re.sub(rf"\b{i}\b", c, t)
        return f"    {m[2]}.d = np.where(np.abs({m[2]}.d) < {m[3]}, {m[2]}.d + {t}, {m[2]}.d)\n"
    src = re.sub(r"    (\w+) = np\.abs\((\w+)\.d\) < ([\d.]+)\n    (\w+), (\w+), (\w+) = \((\w+)\[\1\] for \7 in \(X, Y, Z\)\)\n    \2\.d\[\1\] \+= (.*)\.astype\(np\.float32\)\n", band, src)
    src = by_element(src)
    # what is worked out once from the grid
    for m in list(re.finditer(r"^    (\w+), (\w+), (\w+) = \w+\.grid\(\)\n", src, flags=re.M))[::-1]:
        end = src.find("\ndef ", m.end())
        head, tail = src[:m.end()], src[m.end():end]
        for q in list(re.finditer(rf"^    (\w+) = (.*\b(?:{m[1]}|{m[2]}|{m[3]})\b.*?)(?: *#.*)?\n", tail, flags=re.M)):
            e = q[2].replace("np.broadcast_to", "")
            if len(re.findall(rf"^ +{q[1]} = ", tail, flags=re.M)) != 1 or re.search(rf"^ *for [^:]*\b{q[1]}\b.* in |lambda [^:]*\b{q[1]}\b[^:]*:", tail, flags=re.M) or q[1] in (m[1], m[2], m[3]) or "sqrt" in e: continue
            try: ast.parse(e)
            except SyntaxError: continue
            tail = re.sub(rf"\b{q[1]}\b", lambda _: f"({e})" if not re.fullmatch(r"\w+", e) else e, tail.replace(q[0], ""))
        src = head + tail + src[end:]
    # a pose written as a dict in the call
    for n in [n for n in walk(ast.parse(src)) if isinstance(n, ast.Assign) and ast.unparse(n.value).startswith("solve_pose({")]:
        d = n.value.args[0]
        if all(isinstance(k, ast.Constant) and isinstance(k.value, str) for k in d.keys):
            t = ast.get_source_segment(src, d)
            seg = "dict(" + ", ".join(f"{k.value}={ast.get_source_segment(src, q)}" for k, q in zip(d.keys, d.values)) + ")"
            line = ast.get_source_segment(src, n)
            src = src.replace(line, f"pose = {seg}\n{' ' * n.col_offset}" + line.replace(t, "pose"))
    rad = r"^ +(\w+) = np\.broadcast_to\(np\.sqrt\(X \*\* 2 \+ Y \*\* 2\), f\.d\.shape\)\n"
    for m in list(re.finditer(rad, src, flags=re.M))[::-1]:
        end = src.find("\ndef ", m.end())
        src = src[:m.end()] + re.sub(rf"\b{m[1]}\b(?! =)", "np.sqrt(X ** 2 + Y ** 2)", src[m.end():end]) + src[end:]
    return re.sub(rad, "", src, flags=re.M)


def translate(src, key):
    src = components(norm(shorter(src)))
    for n in ast.parse(src).body:  # `_timber(f, *STAKE, 1.0)`
        if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and isinstance(n.value, (ast.Tuple, ast.List)):
            src = re.sub(rf"\*{n.targets[0].id}\b", ", ".join(f"{n.targets[0].id}[{i}]" for i in range(len(n.value.elts))), src)
    Tr2.envs = {}
    Tr2.undead_rf = bool(re.search(r"from detailed\.undead import [^)\n]*(\n[^)\n]*)*\brf\b", src))
    Tr2(src, key).module()  # the first pass finds the types of names that are used before their statement
    return Tr2(src, key).module()
