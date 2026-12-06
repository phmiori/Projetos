//! Desenho 2D (barra, inventário, menus, textos) e dos itens soltos no mundo, num só lote por quadro.
//! Uma textura "atlas" junta as letras (Arial negrito, como o Java no Windows) e os desenhos dos itens
//! (itens.png, exportados do Java); os blocos usam as próprias texturas do mundo, como cubinhos isométricos.

use crate::block::{self, AIR, CROSS};
use crate::items;
use glow::HasContext;
use std::collections::HashMap;

const ATLAS: u32 = 2048;
/// Tamanho de cada desenho de item no atlas (os arquivos de textures/itens são de 32 x 32; 32 por linha).
pub const ICON: u32 = 32;
const ITEMS_Y: u32 = ATLAS - 8 * ICON; // onde ficam os desenhos dos itens no atlas (8 linhas de 32)
const SIZES: [u32; 5] = [11, 13, 16, 20, 30];
/// fotos do chat: cada uma numa camada de PHOTO x PHOTO (o maior lado tem no máximo 640, como no Java)
pub const PHOTO: u32 = 640;
pub const PHOTO_SLOTS: usize = 8;
/// miniaturas dos mundos no menu: 320 x 144; as 3 primeiras camadas são as de exemplo da arte
pub const THUMB_W: u32 = 320;
pub const THUMB_H: u32 = 144;
pub const THUMB_SLOTS: usize = 16;
/// tamanho da arte de fundo do menu (dados/menu_fundo.jpg)
pub const ART_W: f32 = 1644.0;
pub const ART_H: f32 = 920.0;
const ART_LAYER: f32 = -1000.0;

#[derive(Clone, Copy)]
struct Glyph {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    xmin: f32,
    ymin: f32,
    adv: f32,
}

pub type Color = [f32; 4];

pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0]
}

pub struct Ui {
    prog: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    atlas: glow::Texture,
    photos: glow::Texture,
    art: glow::Texture,
    thumbs: glow::Texture,
    glyphs: HashMap<(u32, char), Glyph>,
    has_font: bool,
    /// x, y, z, u, v, camada (-1 = atlas, -2 em diante = fotos do chat), r, g, b, a
    verts: Vec<f32>,
    /// neblina do mundo para o próximo flush (criaturas, itens e flechas); vale só para um flush
    pub fog: Option<Fog>,
}

/// A mesma neblina dos blocos (horizonte e embaixo d'água), para o que é desenhado no mundo por este lote.
#[derive(Clone, Copy)]
pub struct Fog {
    pub cam: [f32; 3],
    pub view_dist: f32,
    pub underwater: bool,
    pub daylight: f32,
    pub sun: [f32; 3],
    /// neblina do bioma: cor e força
    pub mist: [f32; 4],
}

const VS: &str = r#"#version 330 core
layout(location=0) in vec3 aPos;
layout(location=1) in vec2 aUV;
layout(location=2) in float aLayer;
layout(location=3) in vec4 aColor;
uniform mat4 uMat;
out vec2 vUV; out float vLayer; out vec4 vColor; out vec3 vWorld;
void main(){ vUV = aUV; vLayer = aLayer; vColor = aColor; vWorld = aPos; gl_Position = uMat * vec4(aPos, 1.0); }
"#;
const FS: &str = r#"
in vec2 vUV; in float vLayer; in vec4 vColor; in vec3 vWorld;
uniform int uFogOn;
uniform sampler2D uAtlas; uniform sampler2DArray uBlocks; uniform sampler2DArray uPhotos; uniform sampler2D uArt; uniform sampler2DArray uThumbs;
out vec4 frag;
void main(){
  vec4 t = vLayer < -999.5 ? (vLayer > -1000.5 ? texture(uArt, vUV) : texture(uThumbs, vec3(vUV, -1001.0 - vLayer))) : vLayer < -1.5 ? texture(uPhotos, vec3(vUV, -2.0 - vLayer)) : vLayer < 0.0 ? texture(uAtlas, vUV) : texture(uBlocks, vec3(vUV, vLayer));
  frag = t * vColor;
  if (frag.a < 0.01) discard;
  if (uFogOn == 1) { vec3 d = vWorld - uCam; float dist = max(length(d), 0.001); frag.rgb = fog(frag.rgb, dist, d/dist); }
}
"#;

impl Ui {
    pub unsafe fn new(gl: &glow::Context) -> Ui {
        let fs = format!("#version 330 core\n{}\n{}", crate::shaders::SKY_FUNCS, FS);
        let prog = crate::compile(gl, VS, &fs);
        let vao = gl.create_vertex_array().unwrap();
        let vbo = gl.create_buffer().unwrap();
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        let stride = 10 * 4;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, stride, 12);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_pointer_f32(2, 1, glow::FLOAT, false, stride, 20);
        gl.enable_vertex_attrib_array(3);
        gl.vertex_attrib_pointer_f32(3, 4, glow::FLOAT, false, stride, 24);
        gl.bind_vertex_array(None);

        // atlas: um quadradinho branco (para os retângulos), as letras e os itens
        let mut px = vec![0u8; (ATLAS * ATLAS * 4) as usize];
        for y in 0..4 {
            for x in 0..4 {
                let i = ((y * ATLAS + x) * 4) as usize;
                px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
        let mut glyphs = HashMap::new();
        let font = ["C:/Windows/Fonts/arialbd.ttf", "C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arial.ttf"]
            .iter()
            .find_map(|p| std::fs::read(p).ok())
            .and_then(|d| fontdue::Font::from_bytes(d, fontdue::FontSettings::default()).ok());
        let has_font = font.is_some();
        if let Some(font) = &font {
            let chars: Vec<char> = (32u32..127).chain(160..256).filter_map(char::from_u32).chain(['—', '…', '•', '→', '←']).collect();
            let (mut cx, mut cy, mut row) = (8u32, 0u32, 0u32);
            for &size in &SIZES {
                for &ch in &chars {
                    let (m, bmp) = font.rasterize(ch, size as f32);
                    let (w, h) = (m.width as u32, m.height as u32);
                    if cx + w + 1 >= ATLAS {
                        cx = 0;
                        cy += row + 1;
                        row = 0;
                    }
                    if cy + h >= ITEMS_Y {
                        break; // não cabe mais nada (não deve acontecer com estes tamanhos)
                    }
                    for yy in 0..h {
                        for xx in 0..w {
                            let a = bmp[(yy * w + xx) as usize];
                            let i = (((cy + yy) * ATLAS + cx + xx) * 4) as usize;
                            px[i..i + 4].copy_from_slice(&[255, 255, 255, a]);
                        }
                    }
                    glyphs.insert((size, ch), Glyph { x: cx, y: cy, w, h, xmin: m.xmin as f32, ymin: m.ymin as f32, adv: m.advance_width });
                    cx += w + 1;
                    row = row.max(h);
                }
            }
        }
        if let Ok(img) = image::load_from_memory(include_bytes!("../dados/itens.png")) {
            // a folha do Java tem desenhos de 16 px: dobra para 32 e põe por cima os de textures/itens/<nome>.png
            let small = img.to_rgba8();
            let k = ICON / 16;
            let big = image::imageops::resize(&small, small.width() * k, small.height() * k, image::imageops::FilterType::Nearest);
            // espaço para 8 linhas de desenhos (as 4 de baixo são os itens novos, só da versão Rust)
            let mut img = image::RgbaImage::new(big.width(), 8 * ICON);
            image::imageops::replace(&mut img, &big, 0, 0);
            items::load_item_art(std::path::Path::new("textures/itens"), &mut img, ICON);
            let _ = items::ICON_SHEET.set(img.clone());
            for y in 0..img.height().min(ATLAS - ITEMS_Y) {
                for x in 0..img.width().min(ATLAS) {
                    let i = (((ITEMS_Y + y) * ATLAS + x) * 4) as usize;
                    px[i..i + 4].copy_from_slice(&img.get_pixel(x, y).0);
                }
            }
        }
        // texturas das ferramentas em 3D, ao lado dos desenhos dos itens
        crate::tool_model::paint_textures(&mut px, ATLAS, ITEMS_Y);
        let atlas = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(atlas));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, ATLAS as i32, ATLAS as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, Some(&px));
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
        let photos = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(photos));
        gl.tex_image_3d(glow::TEXTURE_2D_ARRAY, 0, glow::RGBA8 as i32, PHOTO as i32, PHOTO as i32, PHOTO_SLOTS as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, None);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        // arte do menu e as miniaturas de exemplo
        let art = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(art));
        let img = image::load_from_memory(include_bytes!("../dados/menu_fundo.jpg")).map(|i| i.to_rgba8()).unwrap_or_else(|_| image::RgbaImage::new(1, 1));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, img.width() as i32, img.height() as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, Some(img.as_raw()));
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        let thumbs = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(thumbs));
        gl.tex_image_3d(glow::TEXTURE_2D_ARRAY, 0, glow::RGBA8 as i32, THUMB_W as i32, THUMB_H as i32, THUMB_SLOTS as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, None);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        let mut ui = Ui { prog, vao, vbo, atlas, photos, art, thumbs, glyphs, has_font, verts: Vec::with_capacity(1 << 16), fog: None };
        for (slot, bytes) in [&include_bytes!("../dados/miniatura_1.png")[..], &include_bytes!("../dados/miniatura_2.png")[..], &include_bytes!("../dados/miniatura_3.png")[..]].into_iter().enumerate() {
            if let Ok(i) = image::load_from_memory(bytes) {
                let i = image::imageops::resize(&i.to_rgba8(), THUMB_W, THUMB_H, image::imageops::FilterType::Triangle);
                ui.upload_thumb(gl, slot, i.as_raw());
            }
        }
        ui
    }

    /// Põe uma foto (RGBA, no máximo PHOTO x PHOTO) na camada `slot`.
    pub unsafe fn upload_photo(&mut self, gl: &glow::Context, slot: usize, w: u32, h: u32, rgba: &[u8]) {
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.photos));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_sub_image_3d(glow::TEXTURE_2D_ARRAY, 0, 0, 0, slot as i32, w.min(PHOTO) as i32, h.min(PHOTO) as i32, 1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(rgba));
    }

    /// Põe a miniatura de um mundo (RGBA THUMB_W x THUMB_H) na camada `slot`.
    pub unsafe fn upload_thumb(&mut self, gl: &glow::Context, slot: usize, rgba: &[u8]) {
        if slot >= THUMB_SLOTS || rgba.len() < (THUMB_W * THUMB_H * 4) as usize {
            return;
        }
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.thumbs));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_sub_image_3d(glow::TEXTURE_2D_ARRAY, 0, 0, 0, slot as i32, THUMB_W as i32, THUMB_H as i32, 1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(rgba));
    }

    /// A arte de fundo do menu (uv: parte da imagem, de 0 a 1).
    pub fn art(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], alpha: f32) {
        self.quad2(x, y, x + w, y + h, uv, ART_LAYER, [1.0, 1.0, 1.0, alpha]);
    }

    /// Uma miniatura de mundo, com os cantos arredondados.
    pub fn thumb(&mut self, slot: usize, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let layer = ART_LAYER - 1.0 - slot as f32;
        let pts = round_points(x, y, w, h, r);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let uv = |p: [f32; 3]| [(p[0] - x) / w, (p[1] - y) / h];
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let c = [cx, cy, 0.0];
            self.quad([c, a, b, b], [uv(c), uv(a), uv(b), uv(b)], layer, [1.0; 4]);
        }
    }

    /// Retângulo de cantos arredondados; com `bottom` diferente de `top`, degradê de cima para baixo.
    pub fn round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, top: Color, bottom: Color) {
        let pts = round_points(x, y, w, h, r);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let col = |py: f32| -> Color {
            let t = ((py - y) / h.max(1.0)).clamp(0.0, 1.0);
            [top[0] + (bottom[0] - top[0]) * t, top[1] + (bottom[1] - top[1]) * t, top[2] + (bottom[2] - top[2]) * t, top[3] + (bottom[3] - top[3]) * t]
        };
        let t = 2.0 / ATLAS as f32;
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            for (p, c) in [([cx, cy, 0.0], col(cy)), (a, col(a[1])), (b, col(b[1]))] {
                self.vert(p[0], p[1], p[2], t, t, -1.0, c);
            }
        }
    }

    /// Borda de um retângulo de cantos arredondados (espessura `t`, para dentro).
    pub fn round_frame(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, c: Color) {
        let outer = round_points(x, y, w, h, r);
        let inner = round_points(x + t, y + t, w - 2.0 * t, h - 2.0 * t, (r - t).max(0.0));
        let u = 2.0 / ATLAS as f32;
        for i in 0..outer.len() {
            let j = (i + 1) % outer.len();
            self.quad([outer[i], outer[j], inner[j], inner[i]], [[u, u]; 4], -1.0, c);
        }
    }

    /// Triângulo de uma cor (ícones).
    pub fn tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], col: Color) {
        let t = 2.0 / ATLAS as f32;
        for p in [a, b, c] {
            self.vert(p[0], p[1], 0.0, t, t, -1.0, col);
        }
    }

    /// Círculo cheio (ícones).
    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, c: Color) {
        self.round_rect(cx - r, cy - r, 2.0 * r, 2.0 * r, r, c, c);
    }

    /// Desenha a foto da camada `slot` (de tamanho w x h) no retângulo dado.
    pub fn photo(&mut self, slot: usize, w: u32, h: u32, x: f32, y: f32, dw: f32, dh: f32, alpha: f32) {
        let (u, v) = (w as f32 / PHOTO as f32, h as f32 / PHOTO as f32);
        self.quad2(x, y, x + dw, y + dh, [0.0, 0.0, u, v], -2.0 - slot as f32, [1.0, 1.0, 1.0, alpha.max(0.02)]);
    }

    // ------------------------------------------------------------------ primitivas
    #[allow(clippy::too_many_arguments)]
    fn vert(&mut self, x: f32, y: f32, z: f32, u: f32, v: f32, layer: f32, c: Color) {
        self.verts.extend_from_slice(&[x, y, z, u, v, layer, c[0], c[1], c[2], c[3]]);
    }

    /// Quadrilátero qualquer (4 cantos em ordem), com coordenadas de textura.
    pub fn quad(&mut self, p: [[f32; 3]; 4], uv: [[f32; 2]; 4], layer: f32, c: Color) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vert(p[i][0], p[i][1], p[i][2], uv[i][0], uv[i][1], layer, c);
        }
    }

    /// Quadrilátero com uma cor em cada canto (luz que muda ao longo da face).
    pub fn quad_colors(&mut self, p: [[f32; 3]; 4], uv: [[f32; 2]; 4], layer: f32, c: [Color; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vert(p[i][0], p[i][1], p[i][2], uv[i][0], uv[i][1], layer, c[i]);
        }
    }

    fn quad2(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, uv: [f32; 4], layer: f32, c: Color) {
        self.quad(
            [[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]],
            [[uv[0], uv[1]], [uv[2], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]]],
            layer,
            c,
        );
    }

    /// Quadrilátero de uma cor só (em 3D: as criaturas e as flechas).
    pub fn solid_quad(&mut self, p: [[f32; 3]; 4], c: Color) {
        let t = 2.0 / ATLAS as f32;
        self.quad(p, [[t, t]; 4], -1.0, c);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let t = 2.0 / ATLAS as f32;
        self.quad2(x, y, x + w, y + h, [t, t, t, t], -1.0, c);
    }

    /// Moldura (só as bordas).
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
        self.rect(x, y, w, t, c);
        self.rect(x, y + h - t, w, t, c);
        self.rect(x, y + t, t, h - 2.0 * t, c);
        self.rect(x + w - t, y + t, t, h - 2.0 * t, c);
    }

    fn size_for(px: f32) -> u32 {
        *SIZES.iter().min_by_key(|&&s| ((s as f32 - px).abs() * 10.0) as i32).unwrap()
    }

    pub fn text_width(&self, px: f32, s: &str) -> f32 {
        let size = Self::size_for(px);
        let k = px / size as f32;
        s.chars().map(|c| self.glyphs.get(&(size, c)).or_else(|| self.glyphs.get(&(size, '?'))).map_or(0.0, |g| g.adv)).sum::<f32>() * k
    }

    /// Texto com a linha de base em y.
    pub fn text(&mut self, px: f32, x: f32, y: f32, s: &str, c: Color) {
        if !self.has_font {
            return;
        }
        let size = Self::size_for(px);
        let k = px / size as f32;
        let mut pen = x;
        let a = ATLAS as f32;
        for ch in s.chars() {
            let Some(g) = self.glyphs.get(&(size, ch)).or_else(|| self.glyphs.get(&(size, '?'))).copied() else { continue };
            if g.w > 0 {
                let gx = (pen + g.xmin * k).round();
                let gy = (y - (g.ymin + g.h as f32) * k).round();
                self.quad2(gx, gy, gx + g.w as f32 * k, gy + g.h as f32 * k, [g.x as f32 / a, g.y as f32 / a, (g.x + g.w) as f32 / a, (g.y + g.h) as f32 / a], -1.0, c);
            }
            pen += g.adv * k;
        }
    }

    /// Texto com sombra (como o Ui.shadow do Java).
    pub fn shadow(&mut self, px: f32, x: f32, y: f32, s: &str, c: Color) {
        let o = (px / 13.0).max(1.0).round();
        self.text(px, x + o, y + o, s, [0.0, 0.0, 0.0, 0.7 * c[3]]);
        self.text(px, x, y, s, c);
    }

    pub fn centered(&mut self, px: f32, cx: f32, y: f32, s: &str, c: Color) {
        let w = self.text_width(px, s);
        self.shadow(px, cx - w / 2.0, y, s, c);
    }

    /// Caixa escura de informações (Ui.hudBox do Java).
    pub fn hud_box(&mut self, x: f32, y: f32, w: f32, h: f32, k: f32) {
        self.rect(x, y, w, h, rgba(12, 12, 16, 165));
        self.frame(x, y, w, h, k.max(1.0), rgba(255, 255, 255, 28));
    }

    // ------------------------------------------------------------------ ícones
    /// Ícone de um item: blocos viram cubinhos isométricos com as texturas do mundo; plantas e tochas, a
    /// figura plana; os outros itens usam o desenho exportado do Java.
    pub fn icon(&mut self, id: i32, x: f32, y: f32, s: f32) {
        let b = block::block_of_item(id);
        if b != AIR {
            let info = block::info(b);
            let tex = block::tex_base(block::texture(b)) as f32;
            if block::shape(b) == CROSS {
                self.quad2(x, y, x + s, y + s, [0.0, 0.0, 1.0, 1.0], tex + 4.0, [1.0; 4]);
                return;
            }
            if info.kind == block::K_DOOR {
                // porta: as duas metades da textura, uma em cima da outra
                let half = |h| block::tex_base(block::texture(block::variant(block::K_DOOR, info.mat, 0, 0, h))) as f32;
                let (lo, up) = (half(0), half(1));
                let (x0, x1) = (x + s * 0.25, x + s * 0.75);
                self.quad2(x0, y, x1, y + s / 2.0, [0.0, 0.0, 1.0, 1.0], up + 4.0, [1.0; 4]);
                self.quad2(x0, y + s / 2.0, x1, y + s, [0.0, 0.0, 1.0, 1.0], lo + 4.0, [1.0; 4]);
                return;
            }
            // cubinho isométrico feito das caixas do modelo (escadas, lajes, lajes verticais, cama...)
            let mut boxes: Vec<([f32; 6], f32)> = info.boxes.iter().map(|(c, t)| (*c, block::tex_base(*t) as f32)).collect();
            if boxes.is_empty() {
                boxes.push(([0.0, 0.0, 0.0, 1.0, 1.0, 1.0], tex));
            }
            // de trás para a frente: primeiro as de baixo, depois as mais próximas de quem olha
            boxes.sort_by(|a, b| (a.0[1], a.0[0] + a.0[2]).partial_cmp(&(b.0[1], b.0[0] + b.0[2])).unwrap());
            let (cx, w) = (x + s / 2.0, s * 0.92);
            let top = y + s * 0.04;
            // ponto do bloco (x,y,z em 0..1) na tela
            let pt = |px: f32, py: f32, pz: f32| [cx + (px - pz) * w / 2.0, top + (px + pz) * w / 4.0 + (1.0 - py) * w / 2.0, 0.0];
            for (b, t) in boxes {
                let [x0, y0, z0, x1, y1, z1] = b;
                // topo (+Y)
                self.quad([pt(x0, y1, z0), pt(x1, y1, z0), pt(x1, y1, z1), pt(x0, y1, z1)], [[x0, z0], [x1, z0], [x1, z1], [x0, z1]], t + 2.0, [1.0, 1.0, 1.0, 1.0]);
                // lado esquerdo (+Z)
                self.quad([pt(x0, y1, z1), pt(x1, y1, z1), pt(x1, y0, z1), pt(x0, y0, z1)], [[x0, 1.0 - y1], [x1, 1.0 - y1], [x1, 1.0 - y0], [x0, 1.0 - y0]], t + 4.0, [0.8, 0.8, 0.8, 1.0]);
                // lado direito (+X)
                self.quad([pt(x1, y1, z1), pt(x1, y1, z0), pt(x1, y0, z0), pt(x1, y0, z1)], [[1.0 - z1, 1.0 - y1], [1.0 - z0, 1.0 - y1], [1.0 - z0, 1.0 - y0], [1.0 - z1, 1.0 - y0]], t, [0.62, 0.62, 0.62, 1.0]);
            }
            return;
        }
        if let Some(i) = items::info(id) {
            let (u0, v0) = item_uv(i.icon);
            let d = icon_span();
            self.quad2(x, y, x + s, y + s, [u0, v0, u0 + d, v0 + d], -1.0, [1.0; 4]);
        }
    }

    /// Ícone com quantidade e barra de desgaste (como o drawItem do Java).
    pub fn item(&mut self, st: crate::inventory::Stack, x: f32, y: f32, s: f32, k: f32) {
        if st.empty() {
            return;
        }
        self.icon(st.id, x, y, s);
        if st.count > 1 {
            let t = st.count.to_string();
            let w = self.text_width(13.0 * k, &t);
            self.shadow(13.0 * k, x + s - w + 2.0 * k, y + s + 1.0 * k, &t, [1.0; 4]);
        }
        let max = items::durability(st.id);
        let used = crate::archaeology::real_wear(st.wear);
        if let Some((_, c)) = crate::archaeology::trim(st.wear) {
            // armadura enfeitada: um losango da cor do enfeite no canto
            let (cx, cy, r) = (x + 4.0 * k, y + 4.0 * k, 3.0 * k);
            let col = rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255);
            self.rect(cx - r - k, cy - k * 0.5, 2.0 * r + 2.0 * k, k * 2.0, rgba(0, 0, 0, 200));
            self.rect(cx - r, cy - r + k, 2.0 * r, 2.0 * r - k, col);
        }
        if max > 0 && used > 0 {
            let f = (1.0 - used as f32 / max as f32).clamp(0.0, 1.0);
            self.rect(x + 2.0 * k, y + s - 3.0 * k, s - 4.0 * k, 3.0 * k, rgba(0, 0, 0, 200));
            let c = [1.0 - f, 0.3 + 0.6 * f, 0.15, 1.0];
            self.rect(x + 2.0 * k, y + s - 3.0 * k, (s - 4.0 * k) * f, 2.0 * k, c);
        }
    }

    // ------------------------------------------------------------------ desenhar
    /// Desenha o lote com a matriz dada (tela: projeção ortográfica; mundo: a da câmera) e esvazia.
    pub unsafe fn flush(&mut self, gl: &glow::Context, mat: &[f32; 16], blocks: glow::Texture) {
        // a neblina vale só para este lote: mesmo vazio, ela sai (senão sobrava para o próximo, o do menu, e a
        // tela inteira ficava da cor do céu quando havia bichos carregados mas nenhum à vista)
        let fog = self.fog.take();
        if self.verts.is_empty() {
            return;
        }
        gl.use_program(Some(self.prog));
        gl.uniform_matrix_4_f32_slice(gl.get_uniform_location(self.prog, "uMat").as_ref(), false, mat);
        let u = |n: &str| gl.get_uniform_location(self.prog, n);
        match fog {
            Some(f) => {
                gl.uniform_1_i32(u("uFogOn").as_ref(), 1);
                gl.uniform_3_f32(u("uCam").as_ref(), f.cam[0], f.cam[1], f.cam[2]);
                gl.uniform_1_f32(u("uViewDist").as_ref(), f.view_dist);
                gl.uniform_1_i32(u("uUnderwater").as_ref(), f.underwater as i32);
                gl.uniform_1_f32(u("uDaylight").as_ref(), f.daylight);
                gl.uniform_3_f32(u("uSun").as_ref(), f.sun[0], f.sun[1], f.sun[2]);
                gl.uniform_1_f32(u("uMist").as_ref(), f.mist[3]);
                gl.uniform_3_f32(u("uMistCol").as_ref(), f.mist[0], f.mist[1], f.mist[2]);
            }
            None => gl.uniform_1_i32(u("uFogOn").as_ref(), 0),
        }
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(blocks));
        gl.uniform_1_i32(gl.get_uniform_location(self.prog, "uBlocks").as_ref(), 0);
        gl.uniform_1_i32(gl.get_uniform_location(self.prog, "uAtlas").as_ref(), 1);
        gl.active_texture(glow::TEXTURE2);
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.photos));
        gl.uniform_1_i32(gl.get_uniform_location(self.prog, "uPhotos").as_ref(), 2);
        gl.active_texture(glow::TEXTURE3);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.art));
        gl.uniform_1_i32(gl.get_uniform_location(self.prog, "uArt").as_ref(), 3);
        gl.active_texture(glow::TEXTURE4);
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.thumbs));
        gl.uniform_1_i32(gl.get_uniform_location(self.prog, "uThumbs").as_ref(), 4);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_vertex_array(Some(self.vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, crate::as_bytes(&self.verts), glow::STREAM_DRAW);
        gl.draw_arrays(glow::TRIANGLES, 0, (self.verts.len() / 10) as i32);
        self.verts.clear();
    }
}

/// Contorno de um retângulo de cantos arredondados (no sentido horário, 6 pontos por canto).
fn round_points(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<[f32; 3]> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let mut v = Vec::with_capacity(28);
    for (cx, cy, a0) in [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)] {
        for s in 0..=6 {
            let a = (a0 + s as f32 * 15.0).to_radians();
            v.push([cx + a.cos() * r, cy + a.sin() * r, 0.0]);
        }
    }
    v
}

/// Canto de cima à esquerda (u, v) do desenho do item no atlas.
pub fn item_uv(icon: i32) -> (f32, f32) {
    let (a, c) = (ATLAS as f32, ICON as f32);
    ((icon % 32) as f32 * c / a, (ITEMS_Y as f32 + (icon / 32) as f32 * c) / a)
}

/// Linha do atlas onde começam os desenhos dos itens (em pixels).
pub fn items_y() -> u32 {
    ITEMS_Y
}

/// Largura de um desenho de item no atlas (coordenada de textura).
pub fn icon_span() -> f32 {
    ICON as f32 / ATLAS as f32
}

/// Um pixel do atlas (coordenada de textura).
pub fn atlas_px() -> f32 {
    1.0 / ATLAS as f32
}

/// Projeção da tela: (0,0) no canto de cima à esquerda, em pixels.
pub fn ortho(w: f32, h: f32) -> [f32; 16] {
    [2.0 / w, 0.0, 0.0, 0.0, 0.0, -2.0 / h, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, -1.0, 1.0, 0.0, 1.0]
}
