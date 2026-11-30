//! Texturas: lê os mesmos PNGs da pasta "textures" do jogo Java (cada bloco é um "cubo aberto" de 4 x 3 células:
//!            [topo]
//!   [esquerda][frente][direita][trás]
//!            [base]
//! ) e monta uma camada por face (camada = bloco * 6 + face), como o GLRenderer do Java.

use crate::block;
use std::collections::HashMap;
use std::path::Path;

/// Célula (coluna, linha) de cada face no PNG: 0 +X (direita), 1 -X, 2 topo, 3 base, 4 +Z (frente), 5 -Z (trás).
const CELL: [(u32, u32); 6] = [(2, 1), (0, 1), (1, 0), (1, 2), (1, 1), (3, 1)];

/// Minérios que têm a versão na ardósia-abismo (textura "<arquivo>_ardosia.png"): camadas extras, nesta ordem,
/// depois das amostras dos modelos.
pub const SLATE_ORES: [u8; 9] = [
    block::COAL_ORE,
    block::IRON_ORE,
    block::GOLD_ORE,
    block::CRYSTAL_ORE,
    block::COPPER_ORE,
    block::EMERALD_ORE,
    block::RUBY_ORE,
    block::SAPPHIRE_ORE,
    block::AMETHYST_ORE,
];

/// A primeira camada (face 0) do minério `b` na ardósia, se ele tiver essa versão.
pub fn slate_layer(b: u8) -> Option<i32> {
    let k = SLATE_ORES.iter().position(|&o| o == b)?;
    Some((block::count() * 6 + crate::block_model::SWATCH_COUNT + k * 6) as i32)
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
    let layers = (count * 6 + crate::block_model::SWATCH_COUNT + SLATE_ORES.len() * 6) as u32;
    let mut pixels = vec![0u8; (size * size * 4 * layers) as usize];
    let layer_bytes = (size * size * 4) as usize;
    // (camada da face 0, arquivo): os blocos e, no fim, os minérios na ardósia (sem o arquivo, a do minério comum)
    let mut jobs: Vec<(usize, &String)> = (1..count).map(|b| (b * 6, &table.blocks[b].file)).collect();
    for (k, &o) in SLATE_ORES.iter().enumerate() {
        let f = if images.contains_key(&slate_files[k]) { &slate_files[k] } else { &table.blocks[o as usize].file };
        jobs.push((count * 6 + crate::block_model::SWATCH_COUNT + k * 6, f));
    }
    for (first, file) in jobs {
        let dst = |f: usize| (first + f) * layer_bytes;
        match images.get(file) {
            Some(img) => {
                let cell = img.width() / 4;
                if cell == 0 || img.height() < cell * 3 {
                    continue;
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
        let o = (count * 6 + i) * layer_bytes;
        pixels[o..o + layer_bytes].copy_from_slice(&crate::block_model::paint_swatch(i, size));
    }
    Atlas { size, layers, pixels, missing }
}
