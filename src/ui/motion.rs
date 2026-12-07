use std::collections::HashMap;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, Vec2};

use crate::art::ArtCache;
use crate::engine::cards::card_def;
use crate::engine::types::{FxEvent, FxKind, FxTarget, MotionEvent};
use crate::ui::theme::{AirKind, BoardTheme, GOLD, INK_PARCHMENT, PIXEL_INK, THREAT_RED, font_label, font_num};

#[derive(Debug, Clone)]
struct FloatingPop {
    anchor: String,
    text: String,
    kind: String,
    born: f64,
    delay: f64,
}

#[derive(Debug, Clone)]
struct LungeAnim {
    from_anchor: String,
    to_anchor: String,
    born: f64,
    delay: f64,
}

#[derive(Debug, Clone)]
struct SpellReveal {
    art_key: String,
    name: String,
    born: f64,
}

#[derive(Debug, Clone)]
struct SplashBanner {
    title: String,
    sub: String,
    art_key: Option<String>,
    born: f64,
    duration: f64,
}

#[derive(Debug, Clone)]
struct SparkBurst {
    anchor: String,
    color: Color32,
    is_cast: bool,
    born: f64,
    duration: f64,
}

pub struct MotionState {
    anchors: HashMap<String, Rect>,
    pops: Vec<FloatingPop>,
    lunges: Vec<LungeAnim>,
    reveals: Vec<SpellReveal>,
    banners: Vec<SplashBanner>,
    bursts: Vec<SparkBurst>,
}

impl Default for MotionState {
    fn default() -> Self {
        Self::new()
    }
}

impl MotionState {
    pub fn new() -> Self {
        Self {
            anchors: HashMap::new(),
            pops: Vec::new(),
            lunges: Vec::new(),
            reveals: Vec::new(),
            banners: Vec::new(),
            bursts: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.pops.clear();
        self.lunges.clear();
        self.reveals.clear();
        self.banners.clear();
        self.bursts.clear();
    }

    pub fn begin_frame(&mut self) {
        self.anchors.clear();
    }

    pub fn register_anchor(&mut self, id: impl Into<String>, rect: Rect) {
        self.anchors.insert(id.into(), rect);
    }

    pub fn anchor_rect(&self, id: &str) -> Option<Rect> {
        self.anchors.get(id).copied()
    }

    pub fn has_active_animations(&self, now: f64) -> bool {
        !self.pops.is_empty()
            || !self.lunges.is_empty()
            || !self.reveals.is_empty()
            || !self.banners.is_empty()
            || !self.bursts.is_empty()
            || now < 0.0
    }

    pub fn push_banner(&mut self, title: impl Into<String>, sub: impl Into<String>, art_key: Option<String>, now: f64) {
        let duration = if art_key.is_some() { 1.65 } else { 1.25 };
        self.banners.push(SplashBanner {
            title: title.into(),
            sub: sub.into(),
            art_key,
            born: now,
            duration,
        });
    }

    pub fn ingest(&mut self, fx: Vec<FxEvent>, motions: Vec<MotionEvent>, now: f64) -> Vec<String> {
        let mut audio_cues = Vec::new();
        let mut strike_count = 0usize;

        for m in motions {
            match m {
                MotionEvent::Strike { from, to } => {
                    if strike_count < 8 {
                        let delay = (strike_count as f64) * 0.13;
                        self.lunges.push(LungeAnim {
                            from_anchor: from,
                            to_anchor: to.clone(),
                            born: now,
                            delay,
                        });
                        self.bursts.push(SparkBurst {
                            anchor: to,
                            color: Color32::from_rgb(0xff, 0x6a, 0x2e),
                            is_cast: false,
                            born: now + delay + 0.28,
                            duration: 0.52,
                        });
                        strike_count += 1;
                    }
                }
                MotionEvent::Play { card_id, .. } => {
                    let name = card_def(&card_id)
                        .map(|d| d.name.to_string())
                        .unwrap_or_else(|| card_id.clone());
                    self.reveals.push(SpellReveal {
                        art_key: format!("card:{card_id}"),
                        name,
                        born: now,
                    });
                }
            }
        }

        let base_pop_delay = if strike_count > 0 { 0.26 } else { 0.0 };
        let mut pop_idx = 0usize;
        for ev in fx {
            match ev {
                FxEvent::Pop {
                    target,
                    uid,
                    text,
                    kind,
                } => {
                    let anchor = anchor_for(target, uid.as_deref());
                    let kind_str = kind_name(kind);
                    let col = fx_color(kind_str);
                    let delay = base_pop_delay + (pop_idx as f64) * 0.075;
                    self.pops.push(FloatingPop {
                        anchor: anchor.clone(),
                        text,
                        kind: kind_str.to_string(),
                        born: now,
                        delay,
                    });
                    self.bursts.push(SparkBurst {
                        anchor,
                        color: col,
                        is_cast: kind == FxKind::Cast,
                        born: now + delay,
                        duration: if kind == FxKind::Dmg { 0.52 } else { 0.72 },
                    });
                    pop_idx += 1;
                }
                FxEvent::Cast { target, uid, .. } => {
                    let anchor = anchor_for(target, uid.as_deref());
                    self.bursts.push(SparkBurst {
                        anchor,
                        color: Color32::from_rgb(0xff, 0xb4, 0x57),
                        is_cast: true,
                        born: now,
                        duration: 0.65,
                    });
                }
                FxEvent::Banner { title, subtitle } => {
                    self.push_banner(title, subtitle, None, now);
                }
                FxEvent::Audio { cue } => {
                    audio_cues.push(cue);
                }
            }
        }
        audio_cues
    }

    pub fn paint_ambient(&self, painter: &egui::Painter, rect: Rect, theme: BoardTheme, now: f64) {
        let count = 20usize;
        for i in 0..count {
            let seed = (i as f64) * 1.618_033_988_7;
            let phase = (seed * 7.31).fract();
            let speed = 0.06 + (seed * 3.17).fract() * 0.07;
            let t = (now * speed + phase).fract();
            let x_base = rect.left() + ((seed * 13.7).fract() as f32) * rect.width();
            let sway = ((now * 1.4 + seed * 4.0).sin() as f32) * 14.0;

            let (pos, radius, col) = match theme.air {
                AirKind::Ember => {
                    let y = rect.bottom() - (t as f32) * rect.height();
                    let alpha = ((1.0 - t) * 140.0) as u8;
                    (Pos2::new(x_base + sway, y), 2.2, Color32::from_rgba_unmultiplied(0xff, 0x90, 0x38, alpha))
                }
                AirKind::Snow => {
                    let y = rect.top() + (t as f32) * rect.height();
                    let alpha = ((1.0 - (t - 0.5).abs() * 1.8).max(0.1) * 130.0) as u8;
                    (Pos2::new(x_base + sway * 1.3, y), 2.4, Color32::from_rgba_unmultiplied(0xd8, 0xf2, 0xff, alpha))
                }
                AirKind::Bubble => {
                    let y = rect.bottom() - (t as f32) * rect.height();
                    let alpha = ((1.0 - t) * 110.0) as u8;
                    (Pos2::new(x_base + sway * 0.8, y), 3.0, Color32::from_rgba_unmultiplied(0x88, 0xec, 0xff, alpha))
                }
                AirKind::Star => {
                    let y = rect.top() + ((seed * 29.3).fract() as f32) * rect.height();
                    let tw = (((now * 2.5 + seed * 9.0).sin() * 0.5 + 0.5) * 160.0) as u8;
                    (Pos2::new(x_base, y), 2.0, Color32::from_rgba_unmultiplied(0xff, 0xf0, 0xb8, tw))
                }
                AirKind::Spore => {
                    let y = rect.bottom() - (t as f32) * rect.height();
                    let alpha = ((1.0 - t) * 120.0) as u8;
                    (Pos2::new(x_base + sway * 1.1, y), 2.4, Color32::from_rgba_unmultiplied(0xc0, 0x84, 0xfc, alpha))
                }
                AirKind::Firefly => {
                    let y = rect.top() + ((seed * 19.1).fract() as f32) * rect.height() + sway * 0.6;
                    let tw = (((now * 2.0 + seed * 6.0).sin() * 0.5 + 0.5) * 165.0) as u8;
                    (Pos2::new(x_base + sway, y), 2.6, Color32::from_rgba_unmultiplied(0xff, 0xe8, 0x78, tw))
                }
            };
            painter.circle_filled(pos, radius, col);
        }
    }

    pub fn paint_overlays(&mut self, ctx: &egui::Context, painter: &egui::Painter, board_rect: Rect, art: &mut ArtCache, now: f64) {
        // 1. Prune expired items
        self.pops.retain(|p| now < p.born + p.delay + 1.05);
        self.lunges.retain(|l| now < l.born + l.delay + 0.56);
        self.reveals.retain(|r| now < r.born + 1.15);
        self.banners.retain(|b| now < b.born + b.duration);
        self.bursts.retain(|b| now < b.born + b.duration);

        let chef_pos = self
            .anchors
            .get("chef")
            .map(Rect::center)
            .unwrap_or_else(|| Pos2::new(board_rect.left() + 60.0, board_rect.bottom() - 60.0));

        // 2. Spell trails & spark bursts
        for b in &self.bursts {
            if now < b.born {
                continue;
            }
            let t = ((now - b.born) / b.duration).clamp(0.0, 1.0) as f32;
            let Some(target_pos) = self.anchors.get(&b.anchor).map(Rect::center) else {
                continue;
            };

            if b.is_cast && t < 0.45 && b.anchor != "chef" {
                let bt = (t / 0.45).clamp(0.0, 1.0);
                let ctrl = Pos2::new(
                    (chef_pos.x + target_pos.x) * 0.5,
                    chef_pos.y.min(target_pos.y) - 65.0,
                );
                for s in 0..10 {
                    let st = (bt - s as f32 * 0.035).clamp(0.0, 1.0);
                    let p = quad_bezier(chef_pos, ctrl, target_pos, st);
                    let r = (7.0 - s as f32 * 0.55).max(1.5);
                    let a = ((1.0 - s as f32 / 10.0) * 200.0) as u8;
                    painter.circle_filled(
                        p,
                        r,
                        Color32::from_rgba_unmultiplied(b.color.r(), b.color.g(), b.color.b(), a),
                    );
                }
            }

            // Shockwave ring + golden-angle sparks
            let ring_r = 8.0 + t * 38.0;
            let alpha = ((1.0 - t) * 200.0) as u8;
            painter.circle_stroke(
                target_pos,
                ring_r,
                Stroke::new(
                    2.2,
                    Color32::from_rgba_unmultiplied(b.color.r(), b.color.g(), b.color.b(), alpha),
                ),
            );
            for i in 0..16 {
                let ang = (i as f32) * 2.399_963_2; // golden angle
                let dist = (0.35 + (i % 4) as f32 * 0.22) * t * 44.0;
                let sp = target_pos + Vec2::new(ang.cos() * dist, ang.sin() * dist);
                painter.circle_filled(
                    sp,
                    (3.2 * (1.0 - t)).max(1.0),
                    Color32::from_rgba_unmultiplied(b.color.r(), b.color.g(), b.color.b(), alpha),
                );
            }
        }

        // 3. Attack lunges & impact flashes
        for l in &self.lunges {
            if now < l.born + l.delay {
                continue;
            }
            let t = ((now - (l.born + l.delay)) / 0.56).clamp(0.0, 1.0) as f32;
            let (Some(from_r), Some(to_r)) = (self.anchors.get(&l.from_anchor), self.anchors.get(&l.to_anchor)) else {
                continue;
            };
            let from = from_r.center();
            let to = to_r.center();
            let progress = if t < 0.24 {
                -0.08 * (t / 0.24)
            } else if t < 0.50 {
                -0.08 + 0.88 * ((t - 0.24) / 0.26)
            } else if t < 0.62 {
                0.80 + 0.13 * ((t - 0.50) / 0.12)
            } else {
                0.93 * (1.0 - (t - 0.62) / 0.38)
            };
            let cur = from.lerp(to, progress);
            painter.line_segment(
                [from, cur],
                Stroke::new(4.0, Color32::from_rgba_unmultiplied(0xff, 0xd4, 0x5a, 140)),
            );
            painter.circle_filled(cur, 9.0, Color32::from_rgba_unmultiplied(0xff, 0xe8, 0x80, 180));

            if (0.46..0.85).contains(&t) {
                let it = (t - 0.46) / 0.39;
                let alpha = ((1.0 - it) * 230.0) as u8;
                let sz = 28.0 + it * 18.0;
                let tex = art.ui_icon(ctx, "burst");
                painter.image(
                    tex.id(),
                    Rect::from_center_size(to, Vec2::splat(sz)),
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_white_alpha(alpha),
                );
            }
        }

        // 4. Spell reveal on stage-left
        for r in &self.reveals {
            let t = ((now - r.born) / 1.15).clamp(0.0, 1.0) as f32;
            let alpha = if t < 0.18 {
                (t / 0.18 * 255.0) as u8
            } else if t > 0.78 {
                ((1.0 - (t - 0.78) / 0.22) * 255.0) as u8
            } else {
                255
            };
            let pos = Pos2::new(
                board_rect.left() + 82.0,
                board_rect.center().y - t * 18.0,
            );
            let card_r = Rect::from_center_size(pos, Vec2::new(96.0, 114.0));
            painter.rect_filled(card_r, 6.0, Color32::from_rgba_unmultiplied(0x28, 0x16, 0x0e, alpha));
            painter.rect_stroke(
                card_r,
                6.0,
                Stroke::new(2.0, Color32::from_rgba_unmultiplied(0xff, 0xd9, 0x7a, alpha)),
                egui::StrokeKind::Inside,
            );
            let art_r = Rect::from_center_size(pos - Vec2::new(0.0, 12.0), Vec2::splat(68.0));
            art.paint_art(ctx, painter, art_r, &r.art_key, 0, Color32::from_white_alpha(alpha));
            painter.text(
                Pos2::new(pos.x, card_r.bottom() - 14.0),
                Align2::CENTER_CENTER,
                &r.name,
                font_label(10.0),
                Color32::from_rgba_unmultiplied(0xf9, 0xec, 0xd2, alpha),
            );
        }

        // 5. Floating damage/heal/buff/coin popups
        for p in &self.pops {
            if now < p.born + p.delay {
                continue;
            }
            let t = ((now - (p.born + p.delay)) / 1.05).clamp(0.0, 1.0) as f32;
            let anchor_pos = self
                .anchors
                .get(&p.anchor)
                .map(Rect::center)
                .unwrap_or(board_rect.center());
            let pos = anchor_pos - Vec2::new(0.0, 12.0 + t * 38.0);
            let alpha = ((1.0 - (t * t)) * 255.0).clamp(0.0, 255.0) as u8;
            let col = fx_color(&p.kind);
            let pill = Rect::from_center_size(pos, Vec2::new((p.text.len() as f32 * 9.0 + 18.0).max(38.0), 22.0));
            painter.rect_filled(
                pill,
                5.0,
                Color32::from_rgba_unmultiplied(PIXEL_INK.r(), PIXEL_INK.g(), PIXEL_INK.b(), alpha),
            );
            painter.rect_stroke(
                pill,
                5.0,
                Stroke::new(1.5, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha)),
                egui::StrokeKind::Inside,
            );
            painter.text(
                pos,
                Align2::CENTER_CENTER,
                &p.text,
                font_num(10.0),
                Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha),
            );
        }

        // 6. Phase / turn / boss splash banners (show latest)
        if let Some(b) = self.banners.last() {
            let t = ((now - b.born) / b.duration).clamp(0.0, 1.0) as f32;
            let alpha = if t < 0.12 {
                (t / 0.12 * 255.0) as u8
            } else if t > 0.78 {
                ((1.0 - (t - 0.78) / 0.22) * 255.0) as u8
            } else {
                255
            };
            let center = board_rect.center();
            let band = Rect::from_center_size(center, Vec2::new((board_rect.width() * 0.75).clamp(240.0, 520.0), 68.0));
            painter.rect_filled(band, 8.0, Color32::from_rgba_unmultiplied(0x1f, 0x0f, 0x0a, (alpha as f32 * 0.92) as u8));
            painter.rect_stroke(
                band,
                8.0,
                Stroke::new(2.5, Color32::from_rgba_unmultiplied(GOLD.r(), GOLD.g(), GOLD.b(), alpha)),
                egui::StrokeKind::Inside,
            );
            let mut text_x = center.x;
            if let Some(key) = &b.art_key {
                let art_r = Rect::from_center_size(Pos2::new(band.left() + 38.0, center.y), Vec2::splat(48.0));
                art.paint_art(ctx, painter, art_r, key, 0, Color32::from_white_alpha(alpha));
                text_x += 22.0;
            }
            painter.text(
                Pos2::new(text_x, center.y - if b.sub.is_empty() { 0.0 } else { 10.0 }),
                Align2::CENTER_CENTER,
                &b.title,
                font_num(13.0),
                Color32::from_rgba_unmultiplied(GOLD.r(), GOLD.g(), GOLD.b(), alpha),
            );
            if !b.sub.is_empty() {
                painter.text(
                    Pos2::new(text_x, center.y + 14.0),
                    Align2::CENTER_CENTER,
                    &b.sub,
                    font_label(11.0),
                    Color32::from_rgba_unmultiplied(INK_PARCHMENT.r(), INK_PARCHMENT.g(), INK_PARCHMENT.b(), alpha),
                );
            }
        }
    }
}

fn anchor_for(target: FxTarget, uid: Option<&str>) -> String {
    if let Some(u) = uid {
        if !u.is_empty() {
            return u.to_string();
        }
    }
    match target {
        FxTarget::Boss | FxTarget::Enemy => "boss".to_string(),
        FxTarget::Player | FxTarget::Ally => "chef".to_string(),
    }
}

fn kind_name(kind: FxKind) -> &'static str {
    match kind {
        FxKind::Dmg => "dmg",
        FxKind::Heal => "heal",
        FxKind::Buff => "buff",
        FxKind::Coin => "coin",
        FxKind::Cast => "cast",
    }
}

pub fn fx_color(kind: &str) -> Color32 {
    match kind {
        "dmg" => THREAT_RED,
        "heal" => Color32::from_rgb(0x6a, 0xf2, 0xa4),
        "buff" => Color32::from_rgb(0x6a, 0xc4, 0xff),
        "coin" => Color32::from_rgb(0xff, 0xd2, 0x4a),
        _ => Color32::from_rgb(0xff, 0xb4, 0x57),
    }
}

pub fn quad_bezier(p0: Pos2, p1: Pos2, p2: Pos2, t: f32) -> Pos2 {
    let u = 1.0 - t;
    Pos2::new(
        u * u * p0.x + 2.0 * u * t * p1.x + t * t * p2.x,
        u * u * p0.y + 2.0 * u * t * p1.y + t * t * p2.y,
    )
}

pub fn paint_combat_arrow(painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32, now: f64) {
    let mid = from.lerp(to, 0.5);
    let dir = to - from;
    let len = dir.length().max(1.0);
    let perp = Vec2::new(-dir.y / len, dir.x / len);
    let bend = (len * 0.16).clamp(16.0, 48.0);
    let ctrl = mid + perp * bend;

    let steps = 18usize;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        pts.push(quad_bezier(from, ctrl, to, i as f32 / steps as f32));
    }

    // Dark outline + animated segmented body
    let phase = ((now * 4.0) as usize) % 3;
    for i in 0..steps {
        painter.line_segment([pts[i], pts[i + 1]], Stroke::new(5.5, Color32::from_rgba_unmultiplied(0x24, 0x09, 0x0a, 210)));
        let c = if (i + phase) % 3 == 0 {
            Color32::WHITE.lerp_to_gamma(color, 0.5)
        } else {
            color
        };
        painter.line_segment([pts[i], pts[i + 1]], Stroke::new(3.0, c));
    }

    // Arrowhead
    let tip_dir = (to - pts[steps - 1]).normalized();
    let tip_perp = Vec2::new(-tip_dir.y, tip_dir.x);
    let head = vec![
        to,
        to - tip_dir * 13.0 + tip_perp * 7.5,
        to - tip_dir * 13.0 - tip_perp * 7.5,
    ];
    painter.add(egui::Shape::convex_polygon(
        head,
        color,
        Stroke::new(1.5, PIXEL_INK),
    ));
}
