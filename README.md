# eff_edit

Opens, edits and writes `nn::vfx` effect files: Smash Ultimate's `.eff` files and the `.ptcl`
particle files of other Switch games. You record edits as data against a source file, and export
writes a new file from the source and the edits. Every byte the edits don't touch stays as it was.

```toml
[dependencies]
eff_edit = { git = "https://github.com/Common-Leap/eff_edit", tag = "v0.1.0" }
```

This adds a new effect with one glowing part to an empty `.eff` file:

```rust
use eff_edit::container::{self, Container};
use eff_edit::edits::{EffMod, EmitterRoster, EmitterSlot, NewEffect, NewPart};

let source = container::blank(Container::Eff);
let edits = EffMod {
    source_rel: "effect/my_effects.eff".into(),
    created: vec![NewEffect {
        entry_name: "my_glow".into(),
        set_name: "P_MyGlow".into(),
    }],
    rosters: vec![EmitterRoster {
        entry_name: "my_glow".into(),
        set_name: "P_MyGlow".into(),
        set_idx: usize::MAX,
        slots: vec![EmitterSlot {
            name: "glow".into(),
            new_part: Some(NewPart::Glow),
            ..Default::default()
        }],
    }],
    ..Default::default()
};
let (bytes, notes) = eff_edit::export::rebuild_eff_bytes_reporting(&source, &edits, &|_| None)?;
assert!(eff_edit::validate::problems(&bytes).is_empty());
```

## Modules

| Module | Contents |
| --- | --- |
| `model` | A file loaded for display: entries, effects, parts and their settings, textures and models |
| `edits` | `EffMod`, the edits to one file. It is serde data, so a project can save it. |
| `export` | The source file with the edits applied, its shaders rebuilt where needed, and validated |
| `validate` | The structural checks the game's loader relies on |
| `create` | New parts from five presets (basic, glow, sparks, smoke, ring), new effects and new files |
| `container` | `.eff` and bare `.ptcl` files: detect, wrap, unwrap and make empty ones |
| `model_import` | A file's models replaced with `.glb` or `.obj` models |
| `rebuild`, `keys` | Shaders rebuilt for edited parts, through [`eff_shadergen`](https://github.com/Common-Leap/eff_shadergen) |

An `EffMod` can change any setting by its [`eff_attrs`](https://github.com/Common-Leap/eff_attrs)
id. It can also add, remove and reorder parts, add effects, copy effects in from another file,
replace, add and remove textures through
[`eff_textures`](https://github.com/Common-Leap/eff_textures), and replace models.

## What export guarantees

- A file exported with no edits is byte for byte the source.
- When an edit changes a setting the shader was compiled for, the part's shader is built again.
  A part whose shader can't be rebuilt keeps its own, and `rebuild_eff_bytes_reporting` returns a
  note naming it.
- Export refuses a result that fails `validate` and returns an error listing the problems.

## Format versions

Every vfx version that [`effect_library`](https://crates.io/crates/effect_library) 1.1.5 reads
loads, edits, takes new effects and parts, and saves. That covers Breath of the Wild (20), Smash
Ultimate, Odyssey, 3D World and Link's Awakening (22), Tears of the Kingdom (51) and Wonder (52).
Shaders are built only for Smash Ultimate's version. A new part in a file of another version is
written without a shader of its own, and export says so.

## Tests

```sh
EFF_CORPUS_ROOT=/path/to/export cargo test
```

`EFF_CORPUS_ROOT` is a folder holding Smash Ultimate's extracted `effect/` folder. The tests that
read the game's files skip without it.

`EFF_SWITCH_EFFECTS` points `tests/other_games.rs` at a folder with one subfolder of `.ptcl` files
per game. For every file, every part must write back to the game's own bytes and the file must pass
`validate`. For a sample of files, every setting must change on its own, and new effects and edits
must leave every other part, texture, model and shader as it was.

## License

MIT
