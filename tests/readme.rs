//! The example in README.md, kept compiling and passing.

use eff_edit::container::{self, Container};
use eff_edit::edits::{EffMod, EmitterRoster, EmitterSlot, NewEffect, NewPart};

#[test]
fn readme_example() -> anyhow::Result<()> {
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
    assert!(notes.is_empty());
    assert!(eff_edit::validate::problems(&bytes).is_empty());

    let effect = eff_edit::model::load_effect_bytes(&bytes)?;
    assert_eq!(effect.entries[0].name, "my_glow");
    Ok(())
}
