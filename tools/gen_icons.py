#!/usr/bin/env python3
"""Draw the UI icons in assets/icons as white-on-transparent PNGs.

Every icon is a simple stroked line drawing on a 24x24 grid, written here as SVG path data. The game
tints them (ImageNode color), so one white PNG serves every colour. Rerun after adding or changing
an icon:

    pip install cairosvg
    python3 tools/gen_icons.py
"""

import pathlib

import cairosvg

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "icons"
SIZE = 64

# name: (path data, filled?)
ICONS = {
    # Branding and branches
    "trident": ("M12 3v18M7 3v5a5 5 0 0 0 10 0V3M5 21h14", False),
    "vents": ("M12 21c-4 0-6-2.5-6-5.5C6 12 9 10 9 6c2 1.5 3 3 3 5 1-1 1.5-2.5 1.5-4 2.5 2 4.5 5 4.5 8.5 0 3-2 5.5-6 5.5z", False),
    "ocean": ("M3 9c2-2 4-2 6 0s4 2 6 0 4-2 6 0M3 15c2-2 4-2 6 0s4 2 6 0 4-2 6 0", False),
    "kelp": ("M12 21V9M12 13c-3 0-5-2-5-5 3 0 5 2 5 5zM12 10c3 0 5-2 5-5-3 0-5 2-5 5z", False),
    "seeps": ("M12 20v-4M9 20v-2M15 20v-3M10 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0M14.5 6.5a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0M6.5 7.5a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0", False),
    "reef": ("M12 21v-7M12 14l-4-4V6M12 14l4-4V5M8 10L5 8M16 10l3-1", False),
    "polar": ("M2 14h20M6 14l3.5-8 2.5 3 2-2.5L18 14M7.5 17.5L9 20h6l1.5-2.5M12 9v5", False),
    "whalefall": ("M3 13h17l1-2M7 13V9M10 13V8M13 13V8M16 13V9M7 13v3M10 13v4M13 13v4M16 13v3M3 13l-1-2", False),
    # Endgames
    "laurel": ("M9 21C3 18 2 10 7 4M15 21c6-3 7-11 2-17M9 21h6M5 17.5l-3.5-1M3.8 13.5L.8 11.8M4.2 9.5L2 7M6 6L5 2.8M19 17.5l3.5-1M20.2 13.5l3-1.7M19.8 9.5L22 7M18 6l1-3.2", False),
    # Gods (visits and pranks)
    "bolt": ("M13 2L5 13h6l-2 9 8-12h-6z", True),
    "helm": ("M5 20v-8a7 7 0 0 1 14 0v8M5 20h4v-6h6v6h4M12 5V2M9 14h6", False),
    "crescent": ("M15 3a9 9 0 1 0 6 13A7 7 0 0 1 15 3z", False),
    "wheat": ("M12 22V8M12 12c-2-1-3-3-3-5 2 1 3 3 3 5zM12 12c2-1 3-3 3-5-2 1-3 3-3 5zM12 17c-2-1-3-3-3-5 2 1 3 3 3 5zM12 17c2-1 3-3 3-5-2 1-3 3-3 5zM12 7c-1-1-1-3 0-5 1 2 1 4 0 5z", False),
    "hammer": ("M14 4l6 6-3 3-6-6zM11 7l-8 8 3 3 8-8M17 7l3-3", False),
    "seal": ("M3 18.5c4 1.5 10 1 13.5-1.5 1.5-1.2 2.5-3 2.5-5V9a2.5 2.5 0 0 0-5 0v2c0 1.8-1.7 3-3.5 3-3.2 0-6 1.6-7.5 4.5zM16.5 9v.01M19 11.5h2.5M19 13l2 1M13 18l-.5 2.5h3M3 18.5l-1.5-2.5M3 18.5l-1.5 2", False),  # Proteus herds Poseidon's seals
    "owl": ("M7 3.5l2.5 2.5h5L17 3.5c1.3 2 2 4.2 2 6.5v4c0 4-3 7-7 7s-7-3-7-7v-4c0-2.3.7-4.5 2-6.5zM7.5 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0M12.5 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0M11 13l1 1.5 1-1.5M9 17.5l1.5 1 1.5-1 1.5 1 1.5-1", False),  # Athena's little owl
    "winged-helm": ("M6 15.5a6 5.5 0 0 1 12 0M3 16c3 1.5 15 1.5 18 0M6.2 13C4 12 2.5 10 2 7.5c1.5 0 2.7.7 3.5 1.8C5.2 7.5 5.5 5.8 6.5 4.5 7.5 6 8 8 7.6 10.5M17.8 13c2.2-1 3.7-3 4.2-5.5-1.5 0-2.7.7-3.5 1.8.3-1.8 0-3.5-1-4.8-1 1.5-1.5 3.5-1.1 6", False),  # Hermes' winged petasos
    "shell": ("M12 21L4.5 15.2A2.0 2.0 0 0 1 4.3 10.2A2.0 2.0 0 0 1 7.2 6.1A2.0 2.0 0 0 1 12.0 4.5A2.0 2.0 0 0 1 16.8 6.1A2.0 2.0 0 0 1 19.7 10.2A2.0 2.0 0 0 1 19.5 15.2zM12 21L6.0 10.7M12 21L12.0 6.3M12 21L18.0 10.7M9.5 21h5", False),  # Aphrodite's scallop
    "lyre": ("M5 21h14M8.5 21C4 17.5 3.5 11.5 6 8c.8-1.2.5-2.8-1.5-3.5M15.5 21c4.5-3.5 5-9.5 2.5-13-.8-1.2-.5-2.8 1.5-3.5M5.5 8.5h13M9 8.5V21M12 8.5V21M15 8.5V21", False),  # Apollo's lyre
    # Status
    "glory": ("M12 3l2.6 5.6 6 .7-4.5 4.1 1.2 6L12 16.5 6.7 19.4l1.2-6L3.4 9.3l6-.7z", True),
    "spring": ("M12 21V11M12 11c-4 0-6-3-6-7 4 0 6 3 6 7zM12 14c3 0 5-2 5-5-3 0-5 2-5 5z", False),
    "summer": ("M8 12a4 4 0 1 0 8 0 4 4 0 1 0-8 0M12 2v2M12 20v2M4 12H2M22 12h-2M5 5l1.5 1.5M17.5 17.5L19 19M5 19l1.5-1.5M17.5 6.5L19 5", False),
    "autumn": ("M5 19c0-8 6-14 14-14 0 8-6 14-14 14zM5 19l7-7M9 15v-4M13 11V8", False),
    "winter": ("M12 2v20M3.3 7l17.4 10M3.3 17L20.7 7M9 4l3 2 3-2M9 20l3-2 3 2", False),
    "sea-bunny": ("M4 18c0-3 3-5 8-5s8 2 8 5c0 1.5-2 2-8 2s-8-.5-8-2zM8 13.5c-1.2-3-1.2-6 0-8.5 1.6 1.6 2.2 5 1.6 8.2M11.5 13c0-3 1-6.2 2.6-7.8 1.1 2.2.5 5.2-1 7.6M19 15l2.2-2M19.6 16.6l2.4-.4M10 17v.01M14 16.5v.01M16.5 17.5v.01", False),
    "fish": ("M3 12c3-4 8-5 12-2l4-3v10l-4-3c-4 3-9 2-12-2zM8 11v.01", False),
    # Controls
    "pause": ("M8 5v14M16 5v14", False),
    "play": ("M7 4l12 8-12 8z", True),
    "layers": ("M12 3l9 5-9 5-9-5zM3 13l9 5 9-5", False),
    "eye-off": ("M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12zM9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0M4 4l16 16", False),
    "cutaway": ("M4 6h16M4 12h10M4 18h6", False),
    "codex": ("M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2zM19 19v2H6", False),
    "gear": ("M9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1", False),
    "globe": ("M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0M3 12h18M12 3c2.5 2.7 3.5 5.7 3.5 9s-1 6.3-3.5 9c-2.5-2.7-3.5-5.7-3.5-9s1-6.3 3.5-9z", False),
    "close": ("M6 6l12 12M18 6L6 18", False),
    "chevron-right": ("M9 6l6 6-6 6", False),
    "chevron-left": ("M15 6l-6 6 6 6", False),
    "chevron-down": ("M6 9l6 6 6-6", False),
    "arrow": ("M5 12h14M13 6l6 6-6 6", False),
    "pin": ("M12 21s-7-6-7-11a7 7 0 0 1 14 0c0 5-7 11-7 11zM10 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0", False),
    "conch": ("M4 16c0-6 5-11 12-11 2 0 4 1 4 3 0 5-6 10-12 10l-4 2zM9 12c2 0 4-1 5-3", False),
    "warn": ("M12 4l9 16H3zM12 10v4M12 17v.01", False),
    "check": ("M5 12l5 5 9-10", False),
    # Worlds and saves
    "menu": ("M4 7h16M4 12h16M4 17h16", False),
    "save": ("M5 3h11l3 3v15H5zM8 3v5h7V3M8 21v-7h8v7", False),
    "trash": ("M4 7h16M10 11v6M14 11v6M6 7l1 14h10l1-14M9 7V4h6v3", False),
    "plus": ("M12 5v14M5 12h14", False),
    "edit": ("M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4", False),
    "folder": ("M3 6a1 1 0 0 1 1-1h5l2 2h9a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z", False),
    "camera": ("M3 8a1 1 0 0 1 1-1h3l2-3h6l2 3h3a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1zM8.5 13a3.5 3.5 0 1 0 7 0 3.5 3.5 0 1 0-7 0", False),
    "exit": ("M14 4h5v16h-5M10 8l-4 4 4 4M6 12h10", False),
    "chart": ("M4 4v16h16M7 15l4-5 3 3 5-7", False),
    # A folded newspaper (the Olympus Gazette).
    "news": ("M4 5h13v14a2 2 0 0 0 2 2H6a2 2 0 0 1-2-2zM17 9h3v10a2 2 0 0 1-4 0M7 9h7M7 12h7M7 15h7M7 18h4", False),
    # Powers
    "earth-shake": ("M2 14l4-4 3 5 4-8 3 6 2-3 4 4", False),
    "stir": ("M12 12a2 2 0 1 1 2-2 4 4 0 1 1-4-4 6 6 0 1 1-6 6", False),
    "seed": ("M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2 2M16 16l2 2M6 18l2-2M16 8l2-2", False),
    "raise": ("M3 20l6-9 4 5 3-4 5 8zM12 3v5M9.5 5.5L12 3l2.5 2.5", False),
    # Calm days: a low sun over flat water.
    "halcyon": ("M12 3v2M5.6 5.6L7 7M18.4 5.6L17 7M7 13a5 5 0 0 1 10 0M3 17h18M7 21h10", False),
    # Three gusts of wind.
    "aeolus": ("M5 13c-1.5 1.5-2 3.5-1.5 5.5.5 1.8 2.5 2.5 5 2.5s4.5-.7 5-2.5c.5-2-.5-4-2-5.5zM5 13l-.3-1.8h7.6L12 13M8.5 11.2V9.5C8.5 7.5 10 6 12 6h6.5a2 2 0 1 0-2-2M13 9.5h6.5a2 2 0 1 1-2 2", False),  # bag of winds (askos)
    # Hourglass: a power recharging.
    "wait": ("M7 3h10M7 21h10M8 3c0 6 8 6 8 9s-8 3-8 9M16 3c0 6-8 6-8 9s8 3 8 9", False),
    # Mud sliding off a shelf edge.
    "shelf": ("M3 5h7l11 13v2H3zM11 11l1.5 1.5M14 14.5l1.5 1M10.5 15.5l1 1", False),
    # Kinds of organism
    "producer": ("M5 19c0-8 6-14 14-14 0 8-6 14-14 14zM5 19l7-7", False),
    "chemo": ("M12 21c-4 0-6-2.5-6-5.5C6 12 9 10 9 6c2 1.5 3 3 3 5 1-1 1.5-2.5 1.5-4 2.5 2 4.5 5 4.5 8.5 0 3-2 5.5-6 5.5z", False),
    "grazer": ("M4 12a8 8 0 1 0 16 0 8 8 0 1 0-16 0M9 10v.01M15 10v.01M9 15h6", False),
    "predator": ("M4 18l4-10 4 6 4-6 4 10", False),
    "symbiont": ("M3 12a4 4 0 1 0 8 0 4 4 0 1 0-8 0M10 12a4 4 0 1 0 8 0 4 4 0 1 0-8 0", False),
    "scavenger": ("M4 15h16M6 15l2-6h8l2 6M9 9V6M15 9V6", False),
    "thermo": ("M14 14V5a2 2 0 0 0-4 0v9a4 4 0 1 0 4 0z", False),
}


def svg(path, filled):
    paint = 'fill="white" stroke="none"' if filled else \
        'fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" '
            f'viewBox="0 0 24 24"><path d="{path}" {paint}/></svg>')


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, (path, filled) in ICONS.items():
        cairosvg.svg2png(bytestring=svg(path, filled).encode(), write_to=str(OUT / f"{name}.png"),
                         output_width=SIZE, output_height=SIZE)
    print(f"{len(ICONS)} icons in {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
