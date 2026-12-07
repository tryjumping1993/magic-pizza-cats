use crate::engine::cards::card_def;
use crate::engine::types::{CardKind, Color};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const DECK_SIZE: usize = 16;
pub const MIN_PANTRY: usize = 6;
pub const MAX_PANTRY: usize = 10;
pub const MAX_DECKS: usize = 24;
pub const DECK_STORAGE_KEY: &str = "mpc_decks_v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedDeck {
    pub id: String,
    pub name: String,
    pub cards: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecoratedDeck {
    pub id: String,
    pub name: String,
    pub cards: Vec<String>,
    pub preview: Vec<String>,
    pub colors: Vec<Color>,
}

pub fn copy_limit(id: &str) -> usize {
    match card_def(id) {
        Some(def) if def.kind == CardKind::Mana => DECK_SIZE,
        Some(def) if def.legendary => 1,
        Some(_) => 3,
        None => 0,
    }
}

/// Validates a custom deck. Returns `Ok(())` if valid, or `Err(reason)` matching `deck-rules.js`.
pub fn validate_deck(name: &str, cards: &[String]) -> Result<(), String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 30 {
        return Err("Enter a deck name".to_string());
    }
    if cards.len() != DECK_SIZE {
        return Err("16 cards required".to_string());
    }
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut pantry = 0usize;
    for id in cards {
        let Some(def) = card_def(id) else {
            return Err("Unknown card".to_string());
        };
        if def.kind == CardKind::Curse {
            return Err("Unknown card".to_string());
        }
        let count = counts.entry(id.as_str()).or_insert(0);
        *count += 1;
        if *count > copy_limit(id) {
            return Err(format!("Too many copies of {}", def.name));
        }
        if def.kind == CardKind::Mana {
            pantry += 1;
        }
    }
    if pantry < MIN_PANTRY {
        return Err("6 Pantry cards required".to_string());
    }
    if pantry > MAX_PANTRY {
        return Err("10 Pantry cards maximum".to_string());
    }
    Ok(())
}

pub fn validate_saved_deck(deck: &SavedDeck) -> Result<(), String> {
    validate_deck(&deck.name, &deck.cards)
}

pub fn is_valid_deck_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("deck-") else {
        return false;
    };
    !rest.is_empty()
        && rest.len() <= 49
        && rest
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn decorate_deck(deck: &SavedDeck) -> DecoratedDeck {
    let cards = deck.cards.clone();
    let plays: Vec<&String> = cards
        .iter()
        .filter(|id| card_def(id).is_some_and(|d| d.kind != CardKind::Mana))
        .collect();

    let mut preview = Vec::new();
    for id in plays.iter().copied().chain(cards.iter()) {
        if !preview.contains(id) {
            preview.push(id.clone());
            if preview.len() >= 3 {
                break;
            }
        }
    }

    let color_src: Vec<&String> = if plays.is_empty() {
        cards.iter().collect()
    } else {
        plays
    };
    let mut colors = Vec::new();
    for id in color_src {
        if let Some(def) = card_def(id) {
            if !colors.contains(&def.color) {
                colors.push(def.color);
            }
        }
    }

    DecoratedDeck {
        id: deck.id.clone(),
        name: deck.name.trim().to_string(),
        cards,
        preview,
        colors,
    }
}

pub fn load_decks_json(json: &str) -> Vec<DecoratedDeck> {
    let Ok(saved) = serde_json::from_str::<Vec<SavedDeck>>(json) else {
        return Vec::new();
    };
    saved
        .into_iter()
        .filter(|d| validate_saved_deck(d).is_ok() && is_valid_deck_id(&d.id))
        .take(MAX_DECKS)
        .map(|d| decorate_deck(&d))
        .collect()
}

pub fn save_decks_json(decks: &[SavedDeck]) -> String {
    serde_json::to_string(decks).unwrap_or_else(|_| "[]".to_string())
}
