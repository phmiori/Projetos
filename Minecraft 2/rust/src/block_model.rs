//! Modelos 3D de caixas para os blocos que eram figuras planas em X (tocha, plantações, mudas, flores, grama alta,
//! cana, pingente de gelo) e para a escada de mão. Cada caixa é medida em 1/16 de bloco e pintada com uma
//! "amostra" de cor (camadas extras no fim do atlas de blocos, depois das camadas bloco * 6 + face), com um
//! leve xadrez de tons por pixel do modelo, no estilo das texturas desenhadas.

use crate::block::*;

/// Uma caixa do modelo: de `lo` a `hi` (1/16 de bloco), cor `sw`, `glow` = brilha sozinha (chama), `lean` =
/// quanto a face de cima é deslocada em x e z (caixa inclinada: tocha na parede, folhas de grama).
pub struct MBox {
    pub lo: [i32; 3],
    pub hi: [i32; 3],
    pub sw: u8,
    pub glow: bool,
    pub lean: [i32; 2],
}

// amostras de cor
const STICK: u8 = 0;
const EMBER: u8 = 1;
const FLAME: u8 = 2;
const EMBER_DARK: u8 = 3;
const LADDER_WOOD: u8 = 4;
const STEM: u8 = 5;
const LEAF: u8 = 6;
const LEAF_DARK: u8 = 7;
const WHEAT: u8 = 8;
const WHEAT_DARK: u8 = 9;
const CARROT: u8 = 10;
const POTATO: u8 = 11;
const BEET: u8 = 12;
const BEET_STEM: u8 = 13;
const OAK_LEAF: u8 = 14;
const BIRCH_LEAF: u8 = 15;
const CHERRY: u8 = 16;
const BARK: u8 = 17;
const BIRCH_BARK: u8 = 18;
const YELLOW: u8 = 19;
const ORANGE: u8 = 20;
const RED: u8 = 21;
const RED_DARK: u8 = 22;
const GRASS_A: u8 = 23;
const GRASS_B: u8 = 24;
const CANE: u8 = 25;
const CANE_NODE: u8 = 26;
const ICE_C: u8 = 27;
const ICE_W: u8 = 28;
const WHEAT_GREEN: u8 = 29;
const WHITE: u8 = 30;
const CHERRY_BARK: u8 = 31;
const CHERRY_DARK: u8 = 32;
const RUBY: u8 = 33;
const RUBY_LIGHT: u8 = 34;
const SAPPHIRE: u8 = 35;
const SAPPHIRE_LIGHT: u8 = 36;
const AMETHYST: u8 = 37;
const AMETHYST_LIGHT: u8 = 38;
const ENERGY_DARK: u8 = 39;
const ENERGY_ON: u8 = 40;
const ENERGY_MID: u8 = 41;
const STONE_G: u8 = 42;
const STONE_DARK: u8 = 43;
/// Lombadas dos livros da estante com nichos (vermelho, verde, azul, marrom).
pub const BOOK_COLORS: [u8; 4] = [44, 45, 46, 47];
// plantas da Grande Atualização (fase 1)
const DRY_A: u8 = 48;
const DRY_B: u8 = 49;
const BAMBOO_C: u8 = 50;
const BAMBOO_NODE: u8 = 51;
const BUSH: u8 = 52;
const BUSH_DARK: u8 = 53;
const FIREFLY: u8 = 54;
const PINK: u8 = 55;
const VIOLET: u8 = 56;
const VINE_C: u8 = 57;
const VINE_DARK: u8 = 58;
const PALE_BARK: u8 = 59;
const PALE_LEAF: u8 = 60;
const ACACIA_BARK: u8 = 61;
const ACACIA_LEAF: u8 = 62;

/// Cor base de cada amostra e se tem veios de madeira.
const SWATCHES: [([u8; 3], bool); 63] = [
    ([122, 86, 50], true),    // cabo da tocha
    ([255, 196, 72], false),  // brasa
    ([255, 244, 176], false), // ponta da chama
    ([232, 112, 36], false),  // brasa escura
    ([168, 124, 74], true),   // madeira da escada
    ([92, 152, 56], false),   // talo
    ([72, 142, 48], false),   // folha
    ([46, 106, 36], false),   // folha escura
    ([226, 190, 94], false),  // trigo maduro
    ([182, 140, 58], false),  // espiga
    ([238, 130, 40], false),  // cenoura
    ([200, 154, 92], false),  // batata
    ([156, 30, 62], false),   // beterraba
    ([180, 48, 88], false),   // talo da beterraba
    ([66, 140, 52], false),   // folha de carvalho
    ([128, 178, 72], false),  // folha de bétula
    ([246, 172, 204], false), // flor de cerejeira
    ([104, 76, 46], true),    // casca
    ([228, 224, 212], false), // casca de bétula
    ([252, 214, 58], false),  // amarelo
    ([224, 132, 40], false),  // miolo laranja
    ([216, 42, 48], false),   // vermelho
    ([150, 22, 34], false),   // vermelho escuro
    ([98, 166, 62], false),   // grama
    ([132, 192, 82], false),  // grama clara
    ([142, 198, 98], false),  // cana
    ([196, 218, 146], false), // nó da cana
    ([168, 212, 246], false), // gelo
    ([232, 246, 255], false), // gelo claro
    ([156, 180, 74], false),  // trigo verdoso
    ([244, 240, 250], false), // branco (flor da batata)
    ([86, 54, 54], true),     // casca da cerejeira
    ([226, 128, 170], false), // cerejeira escura
    ([196, 24, 52], false),   // rubi
    ([255, 120, 140], false), // rubi claro (ponta)
    ([34, 74, 200], false),   // safira
    ([126, 170, 255], false), // safira clara
    ([132, 64, 196], false),  // ametista
    ([214, 160, 255], false), // ametista clara
    ([72, 26, 92], false),    // pó de energia apagado
    ([206, 120, 255], false), // energia forte
    ([150, 70, 214], false),  // energia fraca
    ([138, 138, 134], false), // pedra
    ([98, 98, 96], false),    // pedra escura
    ([150, 40, 36], false),   // livro vermelho
    ([52, 110, 58], false),   // livro verde
    ([48, 72, 140], false),   // livro azul
    ([118, 78, 44], false),   // livro marrom
    ([202, 176, 104], false), // grama seca
    ([168, 138, 76], false),  // grama seca escura
    ([122, 172, 64], false),  // bambu
    ([84, 128, 46], false),   // nó do bambu
    ([58, 112, 44], false),   // arbusto
    ([38, 82, 34], false),    // arbusto escuro
    ([255, 236, 120], false), // vaga-lume
    ([242, 150, 196], false), // rosa
    ([176, 124, 222], false), // lilás
    ([64, 124, 44], false),   // cipó
    ([42, 92, 32], false),    // cipó escuro
    ([150, 146, 136], true),  // casca da madeira pálida
    ([178, 188, 168], false), // folha pálida
    ([112, 98, 88], true),    // casca da acácia
    ([112, 156, 42], false),  // folha da acácia
];

pub const SWATCH_COUNT: usize = SWATCHES.len();

fn hash(x: i32, y: i32, z: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f) ^ s.wrapping_mul(0x1656_67b1);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

/// Pinta a amostra `i` numa camada `size` x `size` (RGBA): um tom por pixel do modelo (1/16 do bloco), com
/// poucos degraus, e veios na vertical nas madeiras.
pub fn paint_swatch(i: usize, size: u32) -> Vec<u8> {
    let (base, wood) = SWATCHES[i];
    let cell = (size / 16).max(1);
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let (cx, cy) = ((x / cell) as i32, (y / cell) as i32);
            let step = [-1.0f32, 0.0, 0.0, 1.0][(hash(cx, cy, 7, i as u32) & 3) as usize];
            let mut k = 1.0 + 0.06 * step;
            if (RUBY as usize..=AMETHYST_LIGHT as usize).contains(&i) {
                // cristal: facetas (colunas de tons diferentes), uma faixa de brilho, pontinhos de reflexo e o pé
                // mais escuro (a imagem tem o alto em cima)
                k = [1.18, 1.0, 0.78, 0.92][(cx & 3) as usize] + 0.04 * step;
                k += (8 - cy) as f32 * 0.025;
                if (cx & 3) == 0 && hash(cx, cy, 11, i as u32) % 3 == 0 {
                    k += 0.25;
                }
                if hash(cx, cy, 13, i as u32) % 23 == 0 {
                    k = 1.7;
                }
            }
            if wood {
                // veios: colunas mais escuras que correm por alguns pixels
                if hash(cx, cy / 5, 3, i as u32) % 4 == 0 {
                    k -= 0.1;
                }
            }
            let o = ((y * size + x) * 4) as usize;
            for c in 0..3 {
                out[o + c] = (base[c] as f32 * k).clamp(0.0, 255.0) as u8;
            }
            out[o + 3] = 255;
        }
    }
    out
}

fn bx(lo: [i32; 3], hi: [i32; 3], sw: u8) -> MBox {
    MBox { lo, hi, sw, glow: false, lean: [0, 0] }
}

/// Gira a caixa em volta do centro do bloco: o modelo é feito com a parede em +z (`f` = 0) e vai para a parede
/// na direção `f` (0 +z, 1 -x, 2 -z, 3 +x, como o DIR_X/DIR_Z do jogo).
pub fn turn(mut b: MBox, f: u8) -> MBox {
    let r = |x: i32, z: i32| -> (i32, i32) {
        match f & 3 {
            0 => (x, z),
            1 => (16 - z, x),
            2 => (16 - x, 16 - z),
            _ => (z, 16 - x),
        }
    };
    let (ax, az) = r(b.lo[0], b.lo[2]);
    let (cx, cz) = r(b.hi[0], b.hi[2]);
    b.lo[0] = ax.min(cx);
    b.hi[0] = ax.max(cx);
    b.lo[2] = az.min(cz);
    b.hi[2] = az.max(cz);
    let (lx, lz) = match f & 3 {
        0 => (b.lean[0], b.lean[1]),
        1 => (-b.lean[1], b.lean[0]),
        2 => (-b.lean[0], -b.lean[1]),
        _ => (b.lean[1], -b.lean[0]),
    };
    b.lean = [lx, lz];
    b
}

/// Os quatro pés de uma plantação (em fileiras 2 x 2), um pouco tortos em cada bloco.
fn spots(x: i32, y: i32, z: i32) -> [(i32, i32); 4] {
    let mut s = [(3, 3), (10, 3), (3, 10), (10, 10)];
    for (i, p) in s.iter_mut().enumerate() {
        let h = hash(x, y, z, 40 + i as u32);
        p.0 += (h % 3) as i32 - 1;
        p.1 += ((h >> 4) % 3) as i32 - 1;
    }
    s
}

/// O modelo do bloco `b` na posição (x, y, z) do mundo, ou None se ele é desenhado do jeito normal.
pub fn parts(b: Block, x: i32, y: i32, z: i32) -> Option<Vec<MBox>> {
    let mut v = Vec::with_capacity(32);
    let rnd = |k: u32| hash(x, y, z, k);
    match b {
        _ if (crate::energy::LEVER..=crate::energy::TORCH_OFF).contains(&b) => crate::energy::model(b, &mut v),
        TORCH => {
            v.push(bx([7, 0, 7], [9, 9, 9], STICK));
            v.push(MBox { glow: true, ..bx([7, 9, 7], [9, 11, 9], EMBER) });
            v.push(MBox { glow: true, ..bx([7, 11, 7], [9, 12, 9], FLAME) });
            v.push(MBox { glow: true, ..bx([7, 8, 7], [9, 9, 9], EMBER_DARK) });
        }
        _ if (WALL_TORCH_BASE..WALL_TORCH_BASE + 4).contains(&b) => {
            // presa na parede (em +z no modelo) e inclinada para fora
            let f = (b - WALL_TORCH_BASE) as u8;
            v.push(turn(MBox { lean: [0, -3], ..bx([7, 3, 12], [9, 11, 14], STICK) }, f));
            v.push(turn(MBox { glow: true, ..bx([7, 11, 9], [9, 13, 11], EMBER) }, f));
            v.push(turn(MBox { glow: true, ..bx([7, 13, 9], [9, 14, 11], FLAME) }, f));
            // suporte de ferro na parede
            v.push(turn(bx([6, 4, 14], [10, 6, 16], STICK), f));
        }
        _ if (LADDER..LADDER + 4).contains(&b) => {
            let f = (b - LADDER) as u8;
            for x0 in [1, 13] {
                v.push(turn(bx([x0, 0, 14], [x0 + 2, 16, 16], LADDER_WOOD), f));
            }
            for y0 in [2, 6, 10, 14] {
                v.push(turn(bx([3, y0, 14], [13, y0 + 1, 15], LADDER_WOOD), f));
            }
        }
        167..=169 => {
            // trigo: três talos por pé; maduro fica dourado com a espiga em cima
            let age = (b - 167) as i32;
            for (i, (sx, sz)) in spots(x, y, z).iter().enumerate() {
                for (j, (dx, dz)) in [(0, 0), (2, 1), (1, 2)].iter().enumerate() {
                    let r = rnd(i as u32 * 7 + j as u32);
                    let (px, pz) = (sx + dx, sz + dz);
                    let h = [3, 8, 11][age as usize] + (r % 3) as i32;
                    let stalk = [STEM, WHEAT_GREEN, WHEAT][age as usize];
                    v.push(bx([px, 0, pz], [px + 1, h, pz + 1], stalk));
                    if age == 2 {
                        v.push(bx([px, h, pz], [px + 1, h + 3, pz + 1], WHEAT_DARK));
                    }
                    if age >= 1 && j == 0 {
                        // uma folha saindo de lado
                        let side = if r & 16 == 0 { [px + 1, 4, pz] } else { [px - 2, 5, pz] };
                        v.push(bx(side, [side[0] + 2, side[1] + 1, pz + 1], stalk));
                    }
                }
            }
        }
        219..=221 | 222..=224 | 225..=227 => {
            let kind = (b - 219) / 3; // 0 cenoura, 1 batata, 2 beterraba
            let age = ((b - 219) % 3) as i32;
            for (i, (sx, sz)) in spots(x, y, z).iter().enumerate() {
                let r = rnd(20 + i as u32);
                let (sx, sz) = (*sx + 1, *sz + 1);
                let h = [2, 4, 6][age as usize] + (r % 2) as i32;
                match kind {
                    0 => {
                        // cenoura: rama fina e repicada, e a ponta laranja aparecendo no chão quando madura
                        for (dx, dz) in [(-1, 0), (1, 0), (0, 1)] {
                            let (px, pz) = (sx + dx, sz + dz);
                            v.push(bx([px, 0, pz], [px + 1, h, pz + 1], STEM));
                            v.push(bx([px - (dx < 0) as i32, h, pz], [px + 1 + (dx > 0) as i32, h + 1, pz + 1], LEAF));
                        }
                        if age == 2 {
                            v.push(bx([sx - 1, 0, sz - 1], [sx + 1, 2, sz + 1], CARROT));
                        }
                    }
                    1 => {
                        // batata: moita de folhas redondinhas e, madura, a batata e uma florzinha
                        v.push(bx([sx, 0, sz], [sx + 1, h - 1, sz + 1], STEM));
                        let w = 1 + age;
                        v.push(bx([sx - w + 1, h - 2, sz - w + 1], [sx + w, h, sz + w], LEAF));
                        if age == 2 {
                            v.push(bx([sx - 1, 0, sz - 2], [sx + 2, 2, sz], POTATO));
                            v.push(bx([sx, h, sz], [sx + 1, h + 1, sz + 1], WHITE));
                        }
                    }
                    _ => {
                        // beterraba: talos vermelhos com folhas largas e a raiz roxa no chão
                        for (dx, dz) in [(-1, 0), (1, 1)] {
                            let (px, pz) = (sx + dx, sz + dz);
                            v.push(bx([px, 0, pz], [px + 1, h, pz + 1], BEET_STEM));
                            v.push(bx([px - 1, h, pz - 1], [px + 2, h + 1, pz + 1], LEAF_DARK));
                        }
                        if age == 2 {
                            v.push(bx([sx - 1, 0, sz - 1], [sx + 2, 3, sz + 2], BEET));
                        }
                    }
                }
            }
        }
        163 | 164 | 242 => {
            // muda: tronquinho e copa de cubos
            let (bark, leaf, dark) = match b {
                163 => (BARK, OAK_LEAF, LEAF_DARK),
                164 => (BIRCH_BARK, BIRCH_LEAF, OAK_LEAF),
                _ => (CHERRY_BARK, CHERRY, CHERRY_DARK),
            };
            v.push(bx([7, 0, 7], [9, 8, 9], bark));
            v.push(bx([5, 7, 5], [11, 11, 11], leaf));
            v.push(bx([6, 11, 6], [10, 13, 10], leaf));
            v.push(bx([4, 8, 7], [5, 10, 10], dark));
            v.push(bx([11, 7, 6], [12, 9, 9], dark));
            v.push(bx([6, 9, 11], [9, 11, 12], dark));
            v.push(bx([9, 4, 8], [11, 5, 9], leaf)); // galhinho com folha
        }
        270 | 271 => {
            // mudas da madeira pálida e da acácia (a da acácia com a copa achatada e o tronco torto)
            if b == 270 {
                v.push(bx([7, 0, 7], [9, 8, 9], PALE_BARK));
                v.push(bx([5, 7, 5], [11, 11, 11], PALE_LEAF));
                v.push(bx([6, 11, 6], [10, 13, 10], PALE_LEAF));
                v.push(bx([4, 8, 7], [5, 10, 10], STONE_G));
                v.push(bx([11, 7, 6], [12, 9, 9], STONE_G));
                v.push(bx([9, 3, 8], [11, 4, 9], PALE_LEAF));
            } else {
                v.push(bx([7, 0, 7], [9, 5, 9], ACACIA_BARK));
                v.push(MBox { lean: [1, 0], ..bx([7, 5, 7], [9, 9, 9], ACACIA_BARK) });
                v.push(bx([4, 9, 5], [13, 11, 11], ACACIA_LEAF));
                v.push(bx([6, 11, 6], [11, 12, 10], ACACIA_LEAF));
                v.push(bx([3, 9, 7], [4, 10, 10], LEAF_DARK));
                v.push(bx([13, 9, 6], [14, 10, 9], LEAF_DARK));
            }
        }
        263 => {
            // grama seca: folhas cor de palha, mais altas e mais tortas que a grama alta
            for i in 0..10 {
                let r = rnd(160 + i);
                let (px, pz) = (2 + (r % 12) as i32, 2 + ((r >> 5) % 12) as i32);
                let h = 6 + ((r >> 10) % 9) as i32;
                let lean = [((r >> 14) % 5) as i32 - 2, ((r >> 17) % 5) as i32 - 2];
                let sw = if r & (1 << 20) == 0 { DRY_A } else { DRY_B };
                v.push(MBox { lean, ..bx([px, 0, pz], [px + 1, h, pz + 1], sw) });
            }
        }
        BAMBOO => {
            // bambu: um talo grosso com nós escuros e umas folhas (a altura muda de bloco para bloco)
            let (sx, sz) = (6 + (rnd(170) % 3) as i32, 6 + (rnd(171) % 3) as i32);
            let off = (rnd(172) % 5) as i32;
            let mut y0 = 0;
            while y0 < 16 {
                let node = (y0 + off) % 6 == 5;
                let y1 = if node { y0 + 1 } else { (y0 + 5 - (y0 + off) % 6).min(16).max(y0 + 1) };
                v.push(bx([sx, y0, sz], [sx + 3, y1, sz + 3], if node { BAMBOO_NODE } else { BAMBOO_C }));
                y0 = y1;
            }
            if rnd(173) % 2 == 0 {
                let ly = 6 + (rnd(174) % 8) as i32;
                v.push(MBox { lean: [2, 0], ..bx([sx + 3, ly, sz + 1], [sx + 6, ly + 1, sz + 2], LEAF) });
                v.push(MBox { lean: [-2, 0], ..bx([sx - 3, ly + 2, sz + 1], [sx, ly + 3, sz + 2], LEAF_DARK) });
            }
        }
        266 => {
            // arbusto com vaga-lumes: moita de folhas escuras e pontinhos que brilham sozinhos
            v.push(bx([3, 0, 3], [13, 6, 13], BUSH));
            v.push(bx([4, 6, 4], [12, 9, 12], BUSH));
            v.push(bx([2, 2, 5], [3, 6, 11], BUSH_DARK));
            v.push(bx([13, 1, 4], [14, 5, 10], BUSH_DARK));
            v.push(bx([5, 9, 6], [10, 10, 10], BUSH_DARK));
            for i in 0..5 {
                let r = rnd(180 + i);
                let (px, py, pz) = (2 + (r % 12) as i32, 7 + ((r >> 4) % 8) as i32, 2 + ((r >> 8) % 12) as i32);
                v.push(MBox { glow: true, ..bx([px, py, pz], [px + 1, py + 1, pz + 1], FIREFLY) });
            }
        }
        267 => {
            // flores silvestres: tufos baixos de folhas com florzinhas rosa, lilás, brancas e amarelas
            let petals = [PINK, VIOLET, WHITE, YELLOW];
            for i in 0..7 {
                let r = rnd(190 + i);
                let (px, pz) = (1 + (r % 13) as i32, 1 + ((r >> 5) % 13) as i32);
                let h = 2 + ((r >> 10) % 4) as i32;
                v.push(bx([px, 0, pz], [px + 1, h, pz + 1], STEM));
                let c = petals[((r >> 14) % 4) as usize];
                v.push(bx([px - 1, h, pz], [px + 2, h + 1, pz + 1], c));
                v.push(bx([px, h, pz - 1], [px + 1, h + 1, pz + 2], c));
                v.push(bx([px, h + 1, pz], [px + 1, h + 2, pz + 1], ORANGE));
            }
            v.push(bx([2, 0, 3], [6, 1, 6], LEAF));
            v.push(bx([9, 0, 8], [13, 1, 12], LEAF));
        }
        VINE => {
            // cipó: fios pendurados de cima, com folhinhas de lado
            for i in 0..5 {
                let r = rnd(200 + i);
                let (px, pz) = (2 + (r % 12) as i32, 2 + ((r >> 5) % 12) as i32);
                let len = 8 + ((r >> 10) % 9) as i32;
                v.push(bx([px, 16 - len, pz], [px + 1, 16, pz + 1], if i % 2 == 0 { VINE_C } else { VINE_DARK }));
                let mut y = 16 - 3 - ((r >> 15) % 3) as i32;
                while y > 16 - len {
                    let side = if (y + i as i32) % 2 == 0 { 1 } else { -1 };
                    let lx = if side > 0 { px + 1 } else { px - 2 };
                    v.push(bx([lx, y, pz], [lx + 2, y + 1, pz + 1], VINE_C));
                    y -= 4;
                }
            }
        }
        26 | 27 => {
            // flor: talo com duas folhas e a flor em cima
            v.push(bx([7, 0, 7], [8, 8, 8], STEM));
            v.push(bx([5, 3, 7], [7, 4, 8], LEAF));
            v.push(bx([8, 5, 7], [10, 6, 8], LEAF));
            if b == 26 {
                v.push(bx([6, 8, 6], [9, 10, 9], YELLOW));
                v.push(bx([5, 9, 7], [10, 10, 8], YELLOW));
                v.push(bx([7, 9, 5], [8, 10, 10], YELLOW));
                v.push(bx([7, 10, 7], [8, 11, 8], ORANGE));
            } else {
                v.push(bx([6, 8, 6], [9, 11, 9], RED));
                v.push(bx([5, 9, 6], [6, 11, 9], RED_DARK));
                v.push(bx([9, 9, 6], [10, 11, 9], RED_DARK));
                v.push(bx([7, 11, 7], [8, 12, 8], RED_DARK));
            }
        }
        TALL_GRASS => {
            // folhas de grama de alturas diferentes, um pouco tortas
            for i in 0..9 {
                let r = rnd(60 + i);
                let (px, pz) = (2 + (r % 12) as i32, 2 + ((r >> 5) % 12) as i32);
                let h = 5 + ((r >> 10) % 8) as i32;
                let lean = [((r >> 14) % 3) as i32 - 1, ((r >> 17) % 3) as i32 - 1];
                let sw = if r & (1 << 20) == 0 { GRASS_A } else { GRASS_B };
                v.push(MBox { lean, ..bx([px, 0, pz], [px + 1, h, pz + 1], sw) });
            }
        }
        SUGAR_CANE => {
            // três canas com nós claros e umas folhas
            for (i, (sx, sz)) in [(3, 3), (10, 5), (5, 11)].iter().enumerate() {
                let off = (rnd(80 + i as u32) % 4) as i32;
                let mut y0 = 0;
                while y0 < 16 {
                    let node = (y0 + off) % 5 == 4;
                    let y1 = if node { y0 + 1 } else { (y0 + 4 - (y0 + off) % 5).min(16).max(y0 + 1) };
                    v.push(bx([*sx, y0, *sz], [sx + 2, y1, sz + 2], if node { CANE_NODE } else { CANE }));
                    y0 = y1;
                }
                let ly = 4 + (rnd(90 + i as u32) % 8) as i32;
                v.push(bx([sx + 2, ly, *sz], [sx + 4, ly + 1, sz + 1], LEAF));
            }
        }
        ICICLE => {
            // pingente: cone para baixo, pendurado no teto
            v.push(bx([5, 12, 5], [11, 16, 11], ICE_C));
            v.push(bx([6, 7, 6], [10, 12, 10], ICE_C));
            v.push(bx([7, 3, 7], [9, 7, 9], ICE_W));
            v.push(bx([7, 0, 7], [8, 3, 8], ICE_W));
        }
        _ => return None,
    }
    Some(v)
}

/// De que lado o cristal está preso: 0 chão, 1 teto, 2 parede em +x, 3 em -x, 4 em +z, 5 em -z.
pub fn crystal_attach(opaque: impl Fn(i32, i32, i32) -> bool) -> u8 {
    for (i, (dx, dy, dz)) in [(0, -1, 0), (0, 1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)].into_iter().enumerate() {
        if opaque(dx, dy, dz) {
            return i as u8;
        }
    }
    0
}

/// Cristais de gema, como os pepinos-do-mar: o bloco guarda 1 a 3 cristais (`count`). 1 = um cristalzinho,
/// 2 = um grupinho de três, 3 = um grupo de cinco, maiores. Cada prisma tem corpo, ombro mais fino e ponta clara
/// que brilha. São feitos em pé (no chão) e depois virados para o teto ou para a parede (lado `attach`).
pub fn crystal(b: Block, x: i32, y: i32, z: i32, attach: u8, count: u8) -> Vec<MBox> {
    let (body, tip) = match b {
        RUBY_ORE => (RUBY, RUBY_LIGHT),
        SAPPHIRE_ORE => (SAPPHIRE, SAPPHIRE_LIGHT),
        _ => (AMETHYST, AMETHYST_LIGHT),
    };
    let rnd = |k: u32, n: i32| (hash(x, y, z, 500 + k) as i32).rem_euclid(n);
    // (centro x, centro z, largura, altura do corpo) de cada prisma; o primeiro é o maior, no meio
    let set: &[(i32, i32, i32, i32)] = match count {
        0 | 1 => &[(8, 8, 3, 4 + rnd(1, 2))],
        2 => &[(8, 8, 3, 7 + rnd(1, 2)), (5, 6, 2, 3 + rnd(2, 2)), (11, 10, 2, 4 + rnd(3, 2))],
        _ => &[(8, 8, 4, 9 + rnd(1, 2)), (4, 5, 3, 5 + rnd(2, 3)), (12, 6, 3, 6 + rnd(3, 2)), (5, 12, 2, 4 + rnd(4, 2)), (11, 12, 3, 5 + rnd(5, 2))],
    };
    let mut v = Vec::with_capacity(16);
    for (i, &(cx, cz, w, h)) in set.iter().enumerate() {
        let (cx, cz) = if i == 0 { (cx, cz) } else { (cx + rnd(10 + i as u32, 3) - 1, cz + rnd(20 + i as u32, 3) - 1) };
        // os de volta tortos para fora do centro (só no chão: no teto e na parede ficam retos)
        let lean = if i == 0 || attach != 0 { [0, 0] } else { [(cx - 8).signum(), (cz - 8).signum()] };
        let (x0, z0) = (cx - w / 2, cz - w / 2);
        v.push(MBox { lo: [x0, 0, z0], hi: [x0 + w, h, z0 + w], sw: body, glow: false, lean });
        let (mut top, mut ow, mut ox, mut oz) = (h, w, x0 + lean[0], z0 + lean[1]);
        // ombro: um degrau mais fino, ainda da cor do corpo (só nos largos)
        if w >= 3 {
            let t = w - 1 - (w & 1 == 0) as i32;
            let (sx, sz) = (ox + (w - t) / 2, oz + (w - t) / 2);
            let sh = if w >= 4 { 2 } else { 1 };
            v.push(MBox { lo: [sx, top, sz], hi: [sx + t, top + sh, sz + t], sw: body, glow: false, lean: [0, 0] });
            top += sh;
            (ow, ox, oz) = (t, sx, sz);
        }
        // ponta clara que brilha
        let t = (ow - 1).max(1).min(2);
        let (tx, tz) = (ox + (ow - t) / 2, oz + (ow - t) / 2);
        v.push(MBox { lo: [tx, top, tz], hi: [tx + t, top + 2, tz + t], sw: tip, glow: true, lean: [0, 0] });
    }
    if attach == 0 {
        return v;
    }
    // vira: o eixo de crescimento (y) vai para o lado oposto ao da pedra
    v.into_iter()
        .map(|mut m| {
            let map = |p: [i32; 3]| -> [i32; 3] {
                let [a, h, c] = p;
                match attach {
                    1 => [a, 16 - h, c],
                    2 => [16 - h, a, c],
                    3 => [h, a, c],
                    4 => [a, c, 16 - h],
                    _ => [a, c, h],
                }
            };
            let (p, q) = (map(m.lo), map(m.hi));
            m.lo = [p[0].min(q[0]), p[1].min(q[1]), p[2].min(q[2])];
            m.hi = [p[0].max(q[0]), p[1].max(q[1]), p[2].max(q[2])];
            m.lean = [0, 0];
            m
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modelos_cabem_no_bloco() {
        for b in [TORCH, 132, 133, 134, 135, 243, 244, 245, 246, 167, 168, 169, 219, 221, 222, 224, 225, 227, 163, 164, 242, 26, 27, 25, 228, 218] {
            for (x, z) in [(0, 0), (5, -3), (-100, 77)] {
                let m = parts(b, x, 40, z).expect("tem modelo");
                assert!(!m.is_empty());
                for p in &m {
                    for i in 0..3 {
                        assert!(p.lo[i] < p.hi[i], "caixa vazia no bloco {b}");
                        assert!(p.lo[i] >= -2 && p.hi[i] <= 18, "bloco {b} sai do lugar");
                    }
                    assert!((p.sw as usize) < SWATCH_COUNT);
                }
            }
        }
        assert!(parts(STONE, 0, 0, 0).is_none());
        for b in [RUBY_ORE, SAPPHIRE_ORE, AMETHYST_ORE] {
            for attach in 0..6 {
                for (x, z) in [(0, 0), (5, -3), (-100, 77)] {
                    for n in 1..=3 {
                    for p in crystal(b, x, 20, z, attach, n) {
                        for i in 0..3 {
                            assert!(p.lo[i] < p.hi[i] && p.lo[i] >= 0 && p.hi[i] <= 16, "cristal {b} lado {attach}: {:?} {:?}", p.lo, p.hi);
                        }
                    }
                    }
                }
            }
        }
    }
}

/// Peças de energia (crate::energy): caixas com as amostras deste arquivo.
pub fn energy_box(lo: [i32; 3], hi: [i32; 3], kind: u8, glow: bool, lean: [i32; 2]) -> MBox {
    let sw = [ENERGY_DARK, ENERGY_ON, ENERGY_MID, STONE_G, STONE_DARK, STICK][kind as usize];
    MBox { lo, hi, sw, glow, lean }
}

/// Pó de energia: miolo e braços para os vizinhos ligados (+z, -x, -z, +x); sem vizinho, só um ponto.
pub fn dust(level: u8, conn: [bool; 4]) -> Vec<MBox> {
    let (kind, glow) = if level == 0 { (0, false) } else if level >= 8 { (1, true) } else { (2, true) };
    let mut v = vec![energy_box([6, 0, 6], [10, 1, 10], kind, glow, [0, 0])];
    let n = conn.iter().filter(|c| **c).count();
    for f in 0..4u8 {
        // um vizinho só: a linha segue reta para o outro lado também
        let on = conn[f as usize] || (n == 1 && conn[((f + 2) % 4) as usize]);
        if on {
            v.push(turn(energy_box([7, 0, 10], [9, 1, 16], kind, glow, [0, 0]), f));
        }
    }
    v
}
