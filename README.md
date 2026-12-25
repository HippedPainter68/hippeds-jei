# Hippeds Just Enough Items for Horizon

The item and recipe viewer from Java Edition, ported to Horizon as a native Rust mod. This is the source the
registry package `jei_hzn-0.10.11.hmod` was built from.

- **Item list** beside every container, in creative order or sorted by name or mod, with a configurable background
  and tooltips.
- **Recipes and uses** for crafting, smelting, smoking, blasting, campfires, stonecutting, smithing, brewing, the
  anvil, the grindstone, composting and fuels, plus the special recipes whose result the JSON does not hold (tipped
  arrows, banner patterns and duplication, dyeing, map cloning and extension, book copying, fireworks, decorated
  pots, repair, transmute, imbue).
- **Transfer** with the `+` button: a quick move, checked against the target slot, for vanilla stations; the
  recipe-id path for a plugin's machine, which is what asks a mod menu's `menu_transfer` on the server.
  The inventory shows recipes that fit in a 2×2 grid. Larger recipes show a crafting table icon
  in place of `+`. Open a table to transfer those recipes into its 3×3 grid.
- **JEI's search syntax**: `@` mod name, `$` tag, `#` tooltip, `&` id, `%` creative tab, each in three modes, with
  quoted phrases, `\` escapes, `-` exclusion and `|` groups.
- **Bookmarks**, a lookup history, **hidden ingredients** (Ctrl + click, Ctrl + right click for every variant), an
  **edit mode** where a plain click hides, **20 configuration rows** with a search field of their own, and **24 keys**
  with JEI's defaults on Options > Controls, including Ctrl + left/right mouse.
- **Cheat mode** (off by default): a click gives an item in creative; in survival the mod asks the server with its
  own `/jei_hzn give <item> <count>` (permission level 2), so the server hands out what it owns.
- **Plugin API** for other native mods: `plugins::register_machine` adds a machine category with its recipe type,
  title and station items.

## Build

```
cargo test            # search, recipes, inventory layout, transfers, configuration and keys
cargo +stable fmt -- --check
cargo horizon-mod build
```

`horizon-mod.toml` pins Horizon `2b77287de099c9316278ba7ac4d83590fdb7ef30` (Nightly 2026-11-22) and Horizon Mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for game 26.3, on both sides.

## Licence

MIT. A port of [mezz's JEI](https://github.com/mezz/JustEnoughItems): his copyright notice is kept in
[`LICENSE`](LICENSE), and JEI's language files and GUI sprites ship in `assets/` under that same licence. No
Minecraft code, textures or data tables are included — items, recipes, tags and model data are read at runtime from
the player's own game files.

The id is `jei_hzn` because `jei` is archived in the registry under its original author.

[![](https://img.shields.io/badge/powered_by-dsh-4D6BFE?style=flat-square&logo=deepseek&logoColor=white)](https://github.com/deepseek-ai/deepseek-harness)
