//! 16-bit procedural pixel-art engine, illustration catalog, UI chrome rasterizer,
//! and `egui` GPU texture atlas for Magic Pizza Cats.

pub mod art_cats;
pub mod art_core;
pub mod art_foes;
pub mod art_menu;
pub mod art_perm;
pub mod atlas;
pub mod pix;
pub mod ui_pix;

pub use atlas::{ArtCache, ArtHandles, load_app_icon};
pub use pix::{Color, Layer, N, PixelCtx, Ramp, Seeded, Shape};
pub use ui_pix::{
    ALL_CARD_ART_KEYS, CARD_COLOR_IDS, ComposedArt, GLYPHS, PAIR_COLORS, all_card_art_keys,
    all_foe_art_keys, compose, dither_rgba, has_card_art, has_foe_art, ui_texture,
};
