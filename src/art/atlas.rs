//! `egui` GPU texture cache (`ArtCache`) and embedded app icon loader.

use std::collections::HashMap;

use eframe::egui;

use super::ui_pix;

/// Cached GPU handles for a single `(key, frame)` illustration.
pub struct ArtHandles {
    pub base: egui::TextureHandle,
    pub light: Option<egui::TextureHandle>,
    pub size: [usize; 2],
}

/// Lazily rasterizes and uploads HD-2D card/foe/hero illustrations and UI pixel icons.
#[derive(Default)]
pub struct ArtCache {
    art: HashMap<(String, u8), ArtHandles>,
    ui: HashMap<String, egui::TextureHandle>,
}

impl ArtCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ensure `(key, frame & 1)` is rasterized and uploaded, returning its GPU handles.
    pub fn get_art(&mut self, ctx: &egui::Context, key: &str, frame: u8) -> &ArtHandles {
        let f = frame & 1;
        let cache_key = (key.to_string(), f);
        self.art.entry(cache_key).or_insert_with(|| {
            let composed = ui_pix::compose(key, f);
            let base_img = egui::ColorImage::from_rgba_unmultiplied(
                [composed.width, composed.height],
                &composed.base_rgba,
            );
            let base = ctx.load_texture(
                format!("mpc_art:{key}:{f}:base"),
                base_img,
                egui::TextureOptions::NEAREST,
            );

            let has_light = composed.light_rgba.chunks_exact(4).any(|px| px[3] != 0);
            let light = if has_light {
                let light_img = egui::ColorImage::from_rgba_unmultiplied(
                    [composed.light_w, composed.light_h],
                    &composed.light_rgba,
                );
                Some(ctx.load_texture(
                    format!("mpc_art:{key}:{f}:light"),
                    light_img,
                    egui::TextureOptions::LINEAR,
                ))
            } else {
                None
            };

            ArtHandles {
                base,
                light,
                size: [composed.width, composed.height],
            }
        })
    }

    /// Draw crisp nearest-neighbor pixel art plus the soft HD-2D additive bloom pass (alpha 0.3).
    pub fn paint_art(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        rect: egui::Rect,
        key: &str,
        frame: u8,
        tint: egui::Color32,
    ) {
        let handles = self.get_art(ctx, key, frame);
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(handles.base.id(), rect, uv, tint);
        if let Some(light) = &handles.light {
            let r = (tint.r() as f32 * 0.3).round().clamp(0.0, 255.0) as u8;
            let g = (tint.g() as f32 * 0.3).round().clamp(0.0, 255.0) as u8;
            let b = (tint.b() as f32 * 0.3).round().clamp(0.0, 255.0) as u8;
            let bloom_tint = egui::Color32::from_rgba_premultiplied(r, g, b, 0);
            painter.image(light.id(), rect, uv, bloom_tint);
        }
    }

    /// Lazily rasterize and cache a UI pixel texture/glyph/badge with `NEAREST` filtering.
    pub fn ui_icon(&mut self, ctx: &egui::Context, name: &str) -> egui::TextureHandle {
        if let Some(handle) = self.ui.get(name) {
            return handle.clone();
        }
        let img = if let Some(layer) = ui_pix::ui_texture(name) {
            let rgba = layer.to_rgba();
            egui::ColorImage::from_rgba_unmultiplied([layer.w, layer.h], &rgba)
        } else {
            egui::ColorImage::from_rgba_unmultiplied([1, 1], &[0, 0, 0, 0])
        };
        let handle = ctx.load_texture(
            format!("mpc_ui:{name}"),
            img,
            egui::TextureOptions::NEAREST,
        );
        self.ui.insert(name.to_string(), handle.clone());
        handle
    }
}

/// Decode the embedded 512x512 app icon PNG into `egui::IconData`.
pub fn load_app_icon() -> Option<egui::IconData> {
    let bytes: &[u8] = include_bytes!("../../assets/icon/magic-pizza-cats-512.png");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let raw = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in raw.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in raw.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for &g in raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        _ => return None,
    };
    Some(egui::IconData {
        rgba,
        width: info.width,
        height: info.height,
    })
}
