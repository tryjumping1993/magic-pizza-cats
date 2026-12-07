use magic_pizza_cats::art::{
    all_card_art_keys, all_foe_art_keys, compose, has_card_art, has_foe_art, load_app_icon,
    ui_texture,
};
use magic_pizza_cats::engine::acts::{ACTS, BOSS_TIERS};
use magic_pizza_cats::engine::cards::all_card_defs;

#[test]
fn every_card_and_curse_has_procedural_two_frame_art() {
    for card in all_card_defs() {
        assert!(
            has_card_art(card.id),
            "Missing procedural art for card '{}'",
            card.id
        );
        let key = format!("card:{}", card.id);
        let f0 = compose(&key, 0);
        let f1 = compose(&key, 1);
        assert_eq!((f0.width, f0.height), (40, 40));
        assert_eq!((f1.width, f1.height), (40, 40));
        assert_eq!(f0.base_rgba.len(), 40 * 40 * 4);
        assert_ne!(
            f0.base_rgba, f1.base_rgba,
            "Card '{}' 2-frame idle animation should differ",
            card.id
        );
    }
    assert!(all_card_art_keys().len() >= 92);
}

#[test]
fn every_foe_elite_and_boss_has_procedural_two_frame_art() {
    let mut sprites = std::collections::BTreeSet::new();
    for act in ACTS.iter() {
        sprites.insert(act.boss.sprite);
        for f in act.foes {
            sprites.insert(f.sprite);
        }
    }
    for tier in BOSS_TIERS.iter() {
        for f in *tier {
            sprites.insert(f.sprite);
        }
    }
    for sprite in sprites {
        assert!(
            has_foe_art(sprite),
            "Missing procedural art for foe sprite '{sprite}'"
        );
        let key = format!("foe:{sprite}");
        let f0 = compose(&key, 0);
        let f1 = compose(&key, 1);
        assert_eq!((f0.width, f0.height), (40, 40));
        assert_ne!(
            f0.base_rgba, f1.base_rgba,
            "Foe '{sprite}' 2-frame idle animation should differ"
        );
    }
    assert!(all_foe_art_keys().len() >= 47);
}

#[test]
fn hero_back_packs_ui_glyphs_and_app_icon_render_cleanly() {
    let hero0 = compose("hero:chef", 0);
    let hero1 = compose("hero:chef", 1);
    assert_eq!((hero0.width, hero0.height), (40, 40));
    assert_ne!(hero0.base_rgba, hero1.base_rgba);

    let back = compose("back", 0);
    assert_eq!((back.width, back.height), (40, 56));

    let pack0 = compose("pack:0", 0);
    let pack1 = compose("pack:1", 1);
    assert_eq!((pack0.width, pack0.height), (33, 45));
    assert_eq!((pack1.width, pack1.height), (33, 45));

    // Deterministic output check
    assert_eq!(compose("card:pep_prowler", 0).base_rgba, compose("card:pep_prowler", 0).base_rgba);

    for name in [
        "kw-haste", "kw-flying", "kw-defender", "kw-first-strike", "kw-deathtouch",
        "kw-lifelink", "kw-trample", "kw-reach", "kw-flash",
        "ico-swords", "ico-guard", "ico-quest", "ico-bag", "ico-fire",
        "ico-chest", "ico-crown", "ico-skull",
        "coin", "ember", "blade", "heart", "burst", "crystal-full", "crystal-empty",
    ] {
        assert!(ui_texture(name).is_some(), "Missing UI pixel texture '{name}'");
    }

    let icon = load_app_icon().expect("Embedded 512px PNG icon should decode");
    assert_eq!((icon.width, icon.height), (512, 512));
}
