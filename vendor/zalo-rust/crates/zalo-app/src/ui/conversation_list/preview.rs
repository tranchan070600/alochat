//! Test-only CPU preview of actual egui triangles; never opens a native account window.
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Capture {
    textures: HashMap<egui::TextureId, egui::ColorImage>,
    primitives: Vec<egui::ClippedPrimitive>,
    pixels_per_point: f32,
    background: egui::Color32,
}

impl Capture {
    pub(super) fn update(
        &mut self,
        ctx: &egui::Context,
        output: &egui::FullOutput,
        background: egui::Color32,
    ) {
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                let egui::ImageData::Color(image) = &delta.image;
                if let Some([x, y]) = delta.pos {
                    let target = self.textures.get_mut(id).expect("existing texture");
                    for row in 0..image.size[1] {
                        let start = (y + row) * target.size[0] + x;
                        target.pixels[start..start + image.size[0]].copy_from_slice(
                            &image.pixels[row * image.size[0]..(row + 1) * image.size[0]],
                        );
                    }
                } else {
                    self.textures.insert(*id, image.as_ref().clone());
                }
            }
        }
        self.pixels_per_point = output.pixels_per_point;
        self.background = background;
        self.primitives = ctx.tessellate(output.shapes.clone(), output.pixels_per_point);
    }

    pub(super) fn save(&self, name: &str, size: egui::Vec2) {
        let Ok(directory) = std::env::var("ALOCHAT_UI_PREVIEW_DIR") else {
            return;
        };
        let ppp = self.pixels_per_point;
        let width = (size.x * ppp).ceil() as u32;
        let height = (size.y * ppp).ceil() as u32;
        let mut output =
            image::RgbaImage::from_pixel(width, height, image::Rgba(self.background.to_array()));
        for clipped in &self.primitives {
            let egui::epaint::Primitive::Mesh(mesh) = &clipped.primitive else {
                continue;
            };
            let texture = &self.textures[&mesh.texture_id];
            for indices in mesh.indices.chunks_exact(3) {
                let vertices = [
                    mesh.vertices[indices[0] as usize],
                    mesh.vertices[indices[1] as usize],
                    mesh.vertices[indices[2] as usize],
                ];
                let points = vertices.map(|v| v.pos * ppp);
                let area = cross(points[1] - points[0], points[2] - points[0]);
                if area.abs() < 0.00001 {
                    continue;
                }
                let min_x = points
                    .iter()
                    .map(|p| p.x)
                    .fold(f32::INFINITY, f32::min)
                    .max(clipped.clip_rect.left() * ppp)
                    .floor()
                    .max(0.0) as u32;
                let max_x = points
                    .iter()
                    .map(|p| p.x)
                    .fold(f32::NEG_INFINITY, f32::max)
                    .min(clipped.clip_rect.right() * ppp)
                    .ceil()
                    .min(width as f32) as u32;
                let min_y = points
                    .iter()
                    .map(|p| p.y)
                    .fold(f32::INFINITY, f32::min)
                    .max(clipped.clip_rect.top() * ppp)
                    .floor()
                    .max(0.0) as u32;
                let max_y = points
                    .iter()
                    .map(|p| p.y)
                    .fold(f32::NEG_INFINITY, f32::max)
                    .min(clipped.clip_rect.bottom() * ppp)
                    .ceil()
                    .min(height as f32) as u32;
                for y in min_y..max_y {
                    for x in min_x..max_x {
                        let pixel = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                        let weights = [
                            cross(points[1] - pixel, points[2] - pixel) / area,
                            cross(points[2] - pixel, points[0] - pixel) / area,
                            cross(points[0] - pixel, points[1] - pixel) / area,
                        ];
                        if weights.iter().any(|w| *w < -0.00001) {
                            continue;
                        }
                        // Half-open shared edges avoid painting a translucent triangle seam twice.
                        let mut excluded = false;
                        for (i, weight) in weights.iter().enumerate() {
                            if weight.abs() < 0.00001 {
                                let edge =
                                    (points[(i + 2) % 3] - points[(i + 1) % 3]) * area.signum();
                                if !(edge.y > 0.0 || (edge.y == 0.0 && edge.x < 0.0)) {
                                    excluded = true;
                                }
                            }
                        }
                        if excluded {
                            continue;
                        }
                        let uv = vertices
                            .iter()
                            .zip(weights)
                            .fold(egui::Vec2::ZERO, |uv, (v, w)| uv + v.uv.to_vec2() * w);
                        let texel = sample(texture, uv);
                        let mut color = [0.0; 4];
                        for (vertex, weight) in vertices.iter().zip(weights) {
                            for (channel, value) in vertex.color.to_array().iter().enumerate() {
                                color[channel] += *value as f32 * weight;
                            }
                        }
                        let alpha = color[3] * texel[3] / (255.0 * 255.0);
                        let destination = output.get_pixel_mut(x, y);
                        for channel in 0..3 {
                            destination[channel] = (color[channel] * texel[channel] / 255.0
                                + destination[channel] as f32 * (1.0 - alpha))
                                .clamp(0.0, 255.0)
                                as u8;
                        }
                    }
                }
            }
        }
        std::fs::create_dir_all(&directory).unwrap();
        output
            .save(std::path::Path::new(&directory).join(format!("{name}.png")))
            .unwrap();
    }
}

fn cross(a: egui::Vec2, b: egui::Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

fn sample(image: &egui::ColorImage, uv: egui::Vec2) -> [f32; 4] {
    let x = (uv.x * image.size[0] as f32 - 0.5).clamp(0.0, (image.size[0] - 1) as f32);
    let y = (uv.y * image.size[1] as f32 - 0.5).clamp(0.0, (image.size[1] - 1) as f32);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let mut result = [0.0; 4];
    for (xx, wx) in [
        (x0, 1.0 - x.fract()),
        ((x0 + 1).min(image.size[0] - 1), x.fract()),
    ] {
        for (yy, wy) in [
            (y0, 1.0 - y.fract()),
            ((y0 + 1).min(image.size[1] - 1), y.fract()),
        ] {
            for (channel, value) in image.pixels[yy * image.size[0] + xx]
                .to_array()
                .iter()
                .enumerate()
            {
                result[channel] += *value as f32 * wx * wy;
            }
        }
    }
    result
}
