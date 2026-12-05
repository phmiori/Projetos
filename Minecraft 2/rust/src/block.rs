//! Tabela de blocos. Vem do jogo Java (dados/blocos.txt, gerado por ferramentas/ExportarBlocos.java),
//! então os ids, formas, texturas e caixas são sempre os mesmos nas duas versões.

use std::sync::OnceLock;

// ids usados pelo gerador de mundo (os mesmos do Block.java)
/// Id de bloco. Era u8 (256 blocos, todos usados); desde o formato v3 dos mundos são 2 bytes.
pub type Block = u16;
/// Quantos ids de bloco a tabela comporta.
pub const MAX_BLOCKS: usize = 1024;

pub const AIR: Block = 0;
pub const GRASS: Block = 1;
pub const DIRT: Block = 2;
pub const STONE: Block = 3;
pub const SAND: Block = 5;
pub const LOG: Block = 6;
pub const LEAVES: Block = 7;
pub const SNOW: Block = 10;
pub const WATER: Block = 11;
pub const COAL_ORE: Block = 12;
pub const IRON_ORE: Block = 13;
pub const GOLD_ORE: Block = 14;
pub const CRYSTAL_ORE: Block = 15;
pub const GRAVEL: Block = 16;
pub const SANDSTONE: Block = 17;
pub const TORCH: Block = 19;
pub const TABLE: Block = 20;
pub const FURNACE: Block = 21;
pub const BIRCH_LOG: Block = 22;
pub const BIRCH_LEAVES: Block = 23;
pub const CACTUS: Block = 24;
pub const TALL_GRASS: Block = 25;
pub const FLOWER_YELLOW: Block = 26;
pub const FLOWER_RED: Block = 27;
pub const ICE: Block = 28;
pub const LAVA: Block = 29;
pub const WOOL: Block = 30;
pub const BEDROCK: Block = 34;
pub const WATER_FLOW: Block = 35; // 35..41
pub const BED: Block = 162;
pub const CHEST: Block = 165;
/// Baú de cobre (fase 2): baú comum de onde o Golem de Cobre tira os itens para arrumar.
pub const COPPER_CHEST: Block = 548;
/// Baú, baú de cobre, funil ou bancada automática: os recipientes guardados em `Game::chests`.
pub fn is_chest(b: Block) -> bool {
    b == CHEST || b == COPPER_CHEST || (560..=565).contains(&b)
}
pub const FURNACE_LIT: Block = 170;
pub const PACKED_ICE: Block = 216;
pub const BLUE_ICE: Block = 217;
pub const ICICLE: Block = 218;
pub const GLASS: Block = 18;
pub const FARMLAND: Block = 166;
// blocos da atualização das vilas (só na versão Rust)
pub const SUGAR_CANE: Block = 228;
pub const PUMPKIN: Block = 229;
pub const MELON: Block = 230;
pub const COPPER_ORE: Block = 231;
pub const EMERALD_ORE: Block = 232;
// cristais de gemas (rubi, safira e ametista), que nascem nas paredes, no chão e no teto das cavernas, e os
// blocos delas (os ids eram dos minérios de gemas; o nome no código ficou)
pub const RUBY_ORE: Block = 250;
pub const SAPPHIRE_ORE: Block = 251;
pub const AMETHYST_ORE: Block = 252;
pub const DEEPSLATE: Block = 233;
pub const GRANITE: Block = 234;
pub const DIORITE: Block = 235;
pub const ANDESITE: Block = 236;
pub const CHERRY_LOG: Block = 239;
pub const CHERRY_LEAVES: Block = 240;
pub const CHERRY_PLANKS: Block = 241;
pub const CHERRY_SAPLING: Block = 242;
pub const LADDER: Block = 243;
pub const PATH: Block = 247;
pub const BELL: Block = 248;
pub const HAY: Block = 249;
// Grande Atualização, fase 1 (biomas): só existem nos mundos novos (formato 3)
pub const PALE_LOG: Block = 256;
pub const PALE_LEAVES: Block = 257;
pub const PALE_PLANKS: Block = 258;
pub const PALE_MOSS: Block = 259;
pub const ACACIA_LOG: Block = 260;
pub const ACACIA_LEAVES: Block = 261;
pub const ACACIA_PLANKS: Block = 262;
pub const DRY_GRASS: Block = 263;
pub const BAMBOO: Block = 264;
pub const BAMBOO_PLANKS: Block = 265;
pub const FIREFLY_BUSH: Block = 266;
pub const WILDFLOWERS: Block = 267;
pub const VINE: Block = 268;
pub const MUD: Block = 269;
pub const PALE_SAPLING: Block = 270;
pub const ACACIA_SAPLING: Block = 271;
/// Cerne de vigia: fica no tronco de algumas árvores pálidas; o Vigia de Casca só morre quando ele é quebrado
pub const HEART: Block = 272;
pub const K_LADDER: u8 = 8;

pub const CUBE: u8 = 0;
pub const CUTOUT: u8 = 1;
pub const CROSS: u8 = 2;
pub const LIQUID: u8 = 3;
pub const MODEL: u8 = 4;

#[derive(Clone, Default)]
pub struct Info {
    pub shape: u8,
    pub texture: u16,
    pub light: u8,
    pub rotatable: bool,
    pub file: String,
    pub name: String,
    /// caixas dos modelos: x0,y0,z0,x1,y1,z1 (0..1) e o bloco da textura de cada caixa
    pub boxes: Vec<([f32; 6], u16)>,
    /// 0 comum, 1 escada, 2 laje, 3 laje vertical, 4 porta, 5 lajes empilhadas, 6 cerca/painel, 7 tocha na parede
    pub kind: u8,
    /// material da escada/laje (índice em SHAPE_MATS) ou madeira da porta
    pub mat: u8,
    /// direção (0 +Z, 1 -X, 2 -Z, 3 +X)
    pub face: u8,
    /// escada invertida, laje em cima, porta aberta
    pub flag: u8,
    /// metade da porta (0 de baixo, 1 de cima)
    pub half: u8,
    /// precisa de chão firme embaixo (plantas, tochas)
    pub needs_support: bool,
    /// é a forma de item (o que vai para a mão)
    pub item_form: bool,
    /// o que dá ao quebrar (pode ser um id de item)
    pub drop: i32,
    /// segundos para quebrar com a mão (-1 = inquebrável)
    pub hardness: f64,
    /// qual ferramenta quebra mais rápido (M_SOIL, M_WOOD, M_ROCK, M_PLANT)
    pub material: i32,
    /// nível mínimo de picareta para o bloco dar item (-1 = qualquer coisa)
    pub tier: i32,
}

pub const M_SOIL: i32 = 1;
pub const M_WOOD: i32 = 2;
pub const M_ROCK: i32 = 3;
pub const M_PLANT: i32 = 4;

pub struct Table {
    pub blocks: Vec<Info>,
    /// itens que colocam blocos de id 200+ (o gelo do campo de gelo): item -> bloco
    pub placers: Vec<(i32, Block)>,
    /// lugar de cada textura no atlas (índice = id do bloco dono da textura; u16::MAX = não usada)
    pub slots: Vec<u16>,
    /// quantas texturas diferentes os blocos usam (o atlas tem 6 camadas por textura)
    pub slot_count: usize,
}

static BLOCKS: OnceLock<Table> = OnceLock::new();

pub fn table() -> &'static Table {
    BLOCKS.get_or_init(|| {
        let text = include_str!("../dados/blocos.txt");
        let mut blocks = vec![Info::default(); MAX_BLOCKS];
        let mut placers = Vec::new();
        for line in text.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let p: Vec<&str> = line.split('|').collect();
            if p[0] == "@item" && p.len() >= 3 {
                if let (Ok(i), Ok(b)) = (p[1].parse(), p[2].parse()) {
                    placers.push((i, b));
                }
                continue;
            }
            if p.len() < 8 {
                continue;
            }
            let id: usize = p[0].parse().unwrap_or(0);
            let mut info = Info {
                shape: p[1].parse().unwrap_or(0),
                texture: p[2].parse().unwrap_or(id as u16),
                light: p[3].parse().unwrap_or(0),
                rotatable: p[4] == "1",
                file: p[5].to_string(),
                name: p[6].to_string(),
                boxes: Vec::new(),
                ..Default::default()
            };
            if p.len() >= 17 {
                let n = |i: usize| p[i].parse::<u8>().unwrap_or(0);
                info.kind = n(8);
                info.mat = n(9);
                info.face = n(10);
                info.flag = n(11);
                info.half = n(12);
                info.needs_support = p[13] == "1";
                info.item_form = p[14] == "1";
                info.drop = p[15].parse().unwrap_or(0);
                info.hardness = p[16].parse().unwrap_or(1.0);
            }
            if p.len() >= 19 {
                info.material = p[17].parse().unwrap_or(0);
                info.tier = p[18].parse().unwrap_or(-1);
            } else {
                info.tier = -1;
            }
            if !p[7].is_empty() {
                for b in p[7].split(';') {
                    let v: Vec<f32> = b.split(',').map(|s| s.parse().unwrap_or(0.0)).collect();
                    if v.len() >= 6 {
                        let tex = if v.len() > 6 { v[6] as u16 } else { info.texture };
                        info.boxes.push(([v[0], v[1], v[2], v[3], v[4], v[5]], tex));
                    }
                }
            }
            if id < MAX_BLOCKS {
                blocks[id] = info;
            }
        }
        // as texturas usadas (a do bloco e as das caixas), cada uma uma vez, na ordem dos ids
        let mut used = vec![false; MAX_BLOCKS];
        for b in blocks.iter().filter(|b| !b.name.is_empty()) {
            used[b.texture as usize] = true;
            for (_, t) in &b.boxes {
                used[*t as usize] = true;
            }
        }
        let mut slots = vec![u16::MAX; MAX_BLOCKS];
        let mut slot_count = 0;
        for (t, u) in used.iter().enumerate() {
            if *u {
                slots[t] = slot_count as u16;
                slot_count += 1;
            }
        }
        Table { blocks, placers, slots, slot_count }
    })
}

/// Quantos blocos o jogo conhece (as texturas vão de 0 a count*6).
pub fn count() -> usize {
    let t = table();
    t.blocks.iter().rposition(|b| !b.name.is_empty()).map(|i| i + 1).unwrap_or(0)
}

/// Primeira camada do atlas (face 0) da textura `t` (o id do bloco dono dela, como `texture()` devolve).
#[inline]
pub fn tex_base(t: u16) -> i32 {
    let s = table().slots[t as usize];
    if s == u16::MAX { 0 } else { s as i32 * 6 }
}

/// Camadas de faces de blocos no atlas (depois delas vêm as amostras dos modelos e os minérios na ardósia).
pub fn tex_layers() -> usize {
    table().slot_count * 6
}

#[inline]
pub fn shape(b: Block) -> u8 {
    table().blocks[b as usize].shape
}
#[inline]
pub fn texture(b: Block) -> u16 {
    table().blocks[b as usize].texture
}
#[inline]
pub fn light(b: Block) -> u8 {
    table().blocks[b as usize].light
}
#[inline]
pub fn is_water(b: Block) -> bool {
    b == WATER || (WATER_FLOW..WATER_FLOW + 7).contains(&b)
}
/// 0 = fonte, 1..7 = água corrente, -1 = não é água.
#[inline]
pub fn water_level(b: Block) -> i32 {
    if b == WATER {
        0
    } else if (WATER_FLOW..WATER_FLOW + 7).contains(&b) {
        (b - WATER_FLOW) as i32 + 1
    } else {
        -1
    }
}
#[inline]
pub fn opaque_cube(b: Block) -> bool {
    b != AIR && shape(b) == CUBE
}
#[inline]
pub fn is_leaves(b: Block) -> bool {
    b == LEAVES || b == BIRCH_LEAVES || b == CHERRY_LEAVES || b == PALE_LEAVES || b == ACACIA_LEAVES
}

/// Tronco de qualquer árvore (as folhas perto dele não caem).
#[inline]
pub fn is_log(b: Block) -> bool {
    b == LOG || b == BIRCH_LOG || b == CHERRY_LOG || b == PALE_LOG || b == ACACIA_LOG
}

#[inline]
pub fn info(b: Block) -> &'static Info {
    &table().blocks[b as usize]
}

/// Cristal de rubi, safira ou ametista (preso na pedra; a água e os blocos colocados não o tiram do lugar).
#[inline]
pub fn is_crystal(b: Block) -> bool {
    (RUBY_ORE..=AMETHYST_ORE).contains(&b)
}

/// Tem colisão (o jogador não atravessa): tudo menos ar, líquidos e plantas/tochas.
#[inline]
pub fn solid(b: Block) -> bool {
    b != AIR && shape(b) != LIQUID && shape(b) != CROSS
}

pub const K_STAIR: u8 = 1;
pub const K_SLAB: u8 = 2;
pub const K_VSLAB: u8 = 3;
pub const K_DOOR: u8 = 4;
pub const WALL_TORCH_BASE: Block = 132;
/// Bloco inteiro de cada material de escada/laje (Block.SHAPE_MATS do Java).
/// 10..13: cobre cortado nos 4 estágios de oxidação (crate::copper).
/// 6..9: madeira pálida, acácia, bambu e cerejeira (só no Rust; não se misturam com outras lajes).
pub const SHAPE_MATS: [Block; 14] = [8, 4, 31, 9, 17, 171, PALE_PLANKS, ACACIA_PLANKS, BAMBOO_PLANKS, CHERRY_PLANKS, 404, 405, 406, 407];
pub const DIR_X: [i32; 4] = [0, -1, 0, 1];
pub const DIR_Z: [i32; 4] = [1, 0, -1, 0];

/// A variante de um tipo de peça (escada, laje, porta...) com estes detalhes; procura na tabela do Java.
pub fn variant(kind: u8, mat: u8, face: u8, flag: u8, half: u8) -> Block {
    table()
        .blocks
        .iter()
        .position(|i| i.kind == kind && i.mat == mat && i.face == face && i.flag == flag && i.half == half && !i.name.is_empty())
        .map(|i| i as Block)
        .unwrap_or(AIR)
}

/// Duas lajes de materiais diferentes no mesmo bloco (Block.mixedSlab do Java).
pub fn mixed_slab(lower: u8, upper: u8) -> Block {
    let (lower, upper) = (lower as Block, upper as Block);
    if lower < 5 && upper < 5 {
        136 + lower * 5 + upper
    } else {
        187 + if lower == 5 { upper } else { 6 + lower }
    }
}

/// Direção para onde o jogador olha (0 +Z, 1 -X, 2 -Z, 3 +X), como Block.facingFromYaw.
pub fn facing_from_yaw(yaw: f64) -> u8 {
    let (fx, fz) = (yaw.sin(), yaw.cos());
    if fz.abs() >= fx.abs() {
        if fz > 0.0 { 0 } else { 2 }
    } else if fx < 0.0 {
        1
    } else {
        3
    }
}

/// O bloco que um item coloca (o próprio id para blocos; os itens 400+ colocam o gelo), ou 0.
pub fn block_of_item(item: i32) -> Block {
    if item > 0 && item < 200 && (item as usize) < count() {
        return item as Block;
    }
    table().placers.iter().find(|p| p.0 == item).map_or(AIR, |p| p.1)
}

/// O item que se pega com o botão do meio num bloco (variantes viram a forma de item).
pub fn item_for_block(b: Block) -> i32 {
    let i = info(b);
    if i.item_form {
        return b as i32;
    }
    if let Some(p) = table().placers.iter().find(|p| p.1 == b) {
        return p.0;
    }
    i.drop
}
