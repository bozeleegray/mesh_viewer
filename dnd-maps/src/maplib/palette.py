"""Watercolour-style, print-friendly palette shared by every map (hex RGB)."""
from reportlab.lib.colors import HexColor

_HEX = {
    # ground
    "grass": "#9cc25a",
    "grass_dark": "#6f9a3e",
    "forest_floor": "#86ad4e",
    "field": "#d8c77a",
    "lamp": "#f2d36b",
    "dirt": "#d9bc7c",
    "dirt_dark": "#a8834e",
    "stone": "#b9b3a8",
    "stone_dark": "#857d72",
    "sand": "#e6cf96",
    "snow": "#eef1f2",
    "ice": "#cde1ea",
    "mud": "#8a7050",
    "wood": "#94693f",
    "wood_dark": "#6f4c2b",
    "lava": "#d0643a",
    "ash": "#beb4ad",
    "ash_dark": "#8d827c",
    "basalt": "#8f868c",
    "basalt_dark": "#4d454e",
    "reed": "#a7a35c",
    "reed_dark": "#6d6a35",
    "gravel": "#d3c7a6",
    "gravel_dark": "#9d917a",
    "moss": "#7f9a4a",
    "fungus_glow": "#9fd3b4",
    "alpine": "#b0ac84",
    "islet": "#b0b06e",
    "moss_floor": "#93a55c",
    # water
    "water_murk": "#8ba08a",
    "water_murk_deep": "#4d736f",
    "water_shallow": "#86bccc",
    "water_deep": "#4b86a6",
    "water_line": "#2f5f78",
    # vegetation
    "canopy": "#5e9440",
    "canopy_dark": "#3f6e2e",
    "canopy_light": "#9cc463",
    "undergrowth": "#6f9f45",
    "trunk": "#5d4630",
    "rock_light": "#d6d0c4",
    "sun": "#fff1b8",
    # relief
    "ridge_top": "#a9c66a",
    "bank": "#9a8c76",
    "bank_line": "#4a3a2a",
    # paper and ink
    "paper": "#ffffff",
    "parchment": "#f4ecd8",
    "parchment_edge": "#b39f78",
    "ink": "#3b2a1d",
    "ink_soft": "#6a5f50",
    "halo": "#ffffff",
    "lowink_line": "#7d7d7d",
    "lowink_hatch": "#b4b4b4",
    "dm_red": "#b0302a",
    "dm_blue": "#2d5d9a",
    "party": "#2f7d3a",
}

C = {k: HexColor(v) for k, v in _HEX.items()}
GRID_GRAY = 0.25      # 25 % black (was 40 %; lighter to suit the watercolour style, #469)
GRID_LINE_MM = 0.35
