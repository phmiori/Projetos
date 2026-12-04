//! Texturas: lê os mesmos PNGs da pasta "textures" do jogo Java (cada bloco é um "cubo aberto" de 4 x 3 células:
//!            [topo]
//!   [esquerda][frente][direita][trás]
//!            [base]
//! ) e monta uma camada por face (camada = bloco * 6 + face), como o GLRenderer do Java.

use crate::block;
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

/// Relevo dos minérios: para cada camada (face) de minério, as células de 1/16 da face que são minério (linha
/// `v` = bit `u`, com v contado de baixo para cima, como o uv do mesher). Vem dos pixels com alfa 254 do PNG.
static RELIEF: OnceLock<HashMap<i32, [u16; 16]>> = OnceLock::new();

/// As células de minério da camada `layer`, se ela tiver relevo.
pub fn relief(layer: i32) -> Option<&'static [u16; 16]> {
    RELIEF.get().and_then(|m| m.get(&layer))
}

/// Lê a marca do relevo (alfa 254) de uma face do PNG: célula é minério se metade dos pixels dela é.
fn relief_of(img: &image::RgbaImage, cx: u32, cy: u32, cell: u32) -> [u16; 16] {
    let mut rows = [0u16; 16];
    let k = (cell / 16).max(1);
    for v in 0..16u32 {
        for u in 0..16u32 {
            let mut n = 0;
            for py in 0..k {
                for px in 0..k {
                    // v de baixo para cima: a linha 0 do uv é a de baixo da imagem
                    let (x, y) = (cx * cell + u * k + px, cy * cell + (15 - v) * k + py);
                    if x < img.width() && y < img.height() && img.get_pixel(x, y).0[3] == 254 {
                        n += 1;
                    }
                }
            }
            if n * 2 >= k * k {
                rows[v as usize] |= 1 << u;
            }
        }
    }
    rows
}

/// Célula (coluna, linha) de cada face no PNG: 0 +X (direita), 1 -X, 2 topo, 3 base, 4 +Z (frente), 5 -Z (trás).
const CELL: [(u32, u32); 6] = [(2, 1), (0, 1), (1, 0), (1, 2), (1, 1), (3, 1)];

/// Minérios que têm a versão na ardósia-abismo (textura "<arquivo>_ardosia.png"): camadas extras, nesta ordem,
/// depois das amostras dos modelos.
pub const SLATE_ORES: [crate::block::Block; 6] = [
    block::COAL_ORE,
    block::IRON_ORE,
    block::GOLD_ORE,
    block::CRYSTAL_ORE,
    block::COPPER_ORE,
    block::EMERALD_ORE,
];

/// A primeira camada (face 0) do minério `b` na ardósia, se ele tiver essa versão.
pub fn slate_layer(b: crate::block::Block) -> Option<i32> {
    let k = SLATE_ORES.iter().position(|&o| o == b)?;
    Some((block::tex_layers() + crate::block_model::SWATCH_COUNT + k * 6) as i32)
}

pub struct Atlas {
    pub size: u32,
    pub layers: u32,
    /// RGBA, camada após camada, linha 0 = topo da imagem
    pub pixels: Vec<u8>,
    pub missing: Vec<String>,
}

pub fn load(dir: &Path) -> Atlas {
    let count = block::count();
    let table = block::table();
    // primeiro lê os arquivos (cada um uma vez) para descobrir o maior tamanho de célula
    let mut images: HashMap<String, image::RgbaImage> = HashMap::new();
    let mut missing = Vec::new();
    let slate_files: Vec<String> = SLATE_ORES.iter().map(|&o| format!("{}_ardosia", table.blocks[o as usize].file)).collect();
    for f in (1..count).map(|b| &table.blocks[b].file).chain(slate_files.iter()) {
        if f.is_empty() || images.contains_key(f) {
            continue;
        }
        match image::open(dir.join(format!("{f}.png"))) {
            Ok(img) => {
                images.insert(f.clone(), img.to_rgba8());
            }
            Err(_) => {
                if !missing.contains(f) {
                    missing.push(f.clone());
                }
            }
        }
    }
    let mut size = 16;
    for img in images.values() {
        size = size.max((img.width() / 4).min(128));
    }
    // depois das faces dos blocos, as amostras de cor dos modelos de caixas (tocha, plantações...)
    let faces = block::tex_layers();
    let layers = (faces + crate::block_model::SWATCH_COUNT + SLATE_ORES.len() * 6) as u32;
    let mut pixels = vec![0u8; (size * size * 4 * layers) as usize];
    let layer_bytes = (size * size * 4) as usize;
    // (camada da face 0, arquivo): os blocos e, no fim, os minérios na ardósia (sem o arquivo, a do minério comum)
    let mut jobs: Vec<(usize, &String)> = (0..count).filter(|&t| table.slots[t] != u16::MAX && !table.blocks[t].file.is_empty()).map(|t| (table.slots[t] as usize * 6, &table.blocks[t].file)).collect();
    for (k, &o) in SLATE_ORES.iter().enumerate() {
        let f = if images.contains_key(&slate_files[k]) { &slate_files[k] } else { &table.blocks[o as usize].file };
        jobs.push((faces + crate::block_model::SWATCH_COUNT + k * 6, f));
    }
    let ores: Vec<&String> = SLATE_ORES.iter().map(|&o| &table.blocks[o as usize].file).collect();
    let mut relief = HashMap::new();
    for (first, file) in jobs {
        let dst = |f: usize| (first + f) * layer_bytes;
        match images.get(file) {
            Some(img) => {
                let cell = img.width() / 4;
                if cell == 0 || img.height() < cell * 3 {
                    continue;
                }
                if ores.iter().any(|o| file == *o || file.strip_suffix("_ardosia") == Some(o.as_str())) {
                    for f in 0..6 {
                        let (cx, cy) = CELL[f];
                        let m = relief_of(img, cx, cy, cell);
                        if m.iter().any(|&r| r != 0) {
                            relief.insert((first + f) as i32, m);
                        }
                    }
                }
                for f in 0..6 {
                    let (cx, cy) = CELL[f];
                    let o = dst(f);
                    for y in 0..size {
                        for x in 0..size {
                            // vizinho mais próximo: texturas de 16 px ficam nítidas mesmo numa camada de 64
                            let sx = cx * cell + x * cell / size;
                            let sy = cy * cell + y * cell / size;
                            let p = img.get_pixel(sx, sy).0;
                            let i = o + ((y * size + x) * 4) as usize;
                            pixels[i..i + 4].copy_from_slice(&p);
                        }
                    }
                }
            }
            None => {
                // sem arquivo: xadrez magenta, para dar para ver que falta
                for f in 0..6 {
                    let o = dst(f);
                    for y in 0..size {
                        for x in 0..size {
                            let on = ((x * 4 / size) + (y * 4 / size)) % 2 == 0;
                            let i = o + ((y * size + x) * 4) as usize;
                            pixels[i..i + 4].copy_from_slice(&if on { [230, 0, 230, 255] } else { [30, 30, 30, 255] });
                        }
                    }
                }
            }
        }
    }
    for i in 0..crate::block_model::SWATCH_COUNT {
        let o = (faces + i) * layer_bytes;
        pixels[o..o + layer_bytes].copy_from_slice(&crate::block_model::paint_swatch(i, size));
    }
    let _ = RELIEF.set(relief);
    Atlas { size, layers, pixels, missing }
}
