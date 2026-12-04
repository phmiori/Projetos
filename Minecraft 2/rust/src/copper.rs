//! Cobre que oxida (Grande Atualização, fase 2): os 4 estágios (novo, exposto, desgastado, oxidado) avançam
//! sozinhos pelo sorteio de blocos do `tick_growth`; o machado raspa um estágio (ou tira a cera); a cera congela o
//! estágio. "Encerado" é o bit 0x80 do byte de estado do bloco (o mesmo da rotação, que o cobre não usa), então
//! não precisa de blocos a mais; ao quebrar, a cera se perde.
use crate::block::{self, Block, K_DOOR, K_SLAB, K_STAIR, K_VSLAB};
use crate::Game;

pub const WAXED: u8 = 0x80;
/// Item da cera (feita do fardo de feno).
pub const WAX: i32 = 508;
pub const BLOCK: [Block; 4] = [237, 401, 402, 403];
pub const CUT: [Block; 4] = [404, 405, 406, 407];
pub const GRATE: [Block; 4] = [408, 409, 410, 411];
pub const LAMP: [Block; 4] = [412, 413, 414, 415];
pub const LAMP_ON: [Block; 4] = [416, 417, 418, 419];
/// Material de escada/laje do cobre cortado novo (os outros estágios são os seguintes) e da porta de cobre.
pub const CUT_MAT: u8 = 10;
pub const DOOR_MAT: u8 = 6;

/// Estágio de oxidação (0 a 3) se o bloco for de cobre.
pub fn stage(b: Block) -> Option<u8> {
    for set in [&BLOCK, &CUT, &GRATE, &LAMP, &LAMP_ON] {
        if let Some(s) = set.iter().position(|&c| c == b) {
            return Some(s as u8);
        }
    }
    let i = block::info(b);
    match i.kind {
        K_STAIR | K_SLAB | K_VSLAB if (CUT_MAT..CUT_MAT + 4).contains(&i.mat) => Some(i.mat - CUT_MAT),
        K_DOOR if (DOOR_MAT..DOOR_MAT + 4).contains(&i.mat) => Some(i.mat - DOOR_MAT),
        _ => None,
    }
}

/// O mesmo bloco (mesma forma, direção e estado) em outro estágio.
pub fn with_stage(b: Block, s: u8) -> Block {
    let s = s.min(3);
    for set in [&BLOCK, &CUT, &GRATE, &LAMP, &LAMP_ON] {
        if set.contains(&b) {
            return set[s as usize];
        }
    }
    let i = block::info(b);
    match i.kind {
        K_STAIR | K_SLAB | K_VSLAB => block::variant(i.kind, CUT_MAT + s, i.face, i.flag, i.half),
        K_DOOR => block::variant(K_DOOR, DOOR_MAT + s, i.face, i.flag, i.half),
        _ => b,
    }
}

/// Lâmpada acesa ou apagada (o outro estado), ou None se não for lâmpada.
pub fn lamp_toggled(b: Block) -> Option<Block> {
    if let Some(s) = LAMP.iter().position(|&c| c == b) {
        return Some(LAMP_ON[s]);
    }
    LAMP_ON.iter().position(|&c| c == b).map(|s| LAMP[s])
}

impl Game {
    /// Troca um bloco de cobre mantendo o estado (cera); na porta, a outra metade vai junto.
    fn copper_set(&mut self, x: i32, y: i32, z: i32, f: impl Fn(Block) -> Block, rot: impl Fn(u8) -> u8) {
        let b = self.get(x, y, z);
        let i = block::info(b);
        let mut cells = vec![(x, y, z, b)];
        if i.kind == K_DOOR {
            let oy = if i.half == 0 { y + 1 } else { y - 1 };
            let o = self.get(x, oy, z);
            if block::info(o).kind == K_DOOR {
                cells.push((x, oy, z, o));
            }
        }
        for (x, y, z, b) in cells {
            let r = rot(self.rotation_at(x, y, z));
            self.set(x, y, z, f(b), r);
        }
    }

    /// Sorteado no tick_growth: o cobre sem cera passa para o próximo estágio de vez em quando
    /// (cerca de 20 minutos por estágio perto do jogador).
    pub fn tick_copper(&mut self, b: Block, x: i32, y: i32, z: i32) {
        let Some(s) = stage(b) else { return };
        // nos mundos de antes não oxida sozinho: o bloco 401+ converteria o mundo para o formato 3 sem o jogador
        // pedir, e a versão Java deixaria de abrir o mundo
        if !self.gen.climate || s >= 3 || self.rotation_at(x, y, z) & WAXED != 0 || block::info(b).half == 1 || self.int(4) != 0 {
            return;
        }
        self.copper_set(x, y, z, |b| with_stage(b, s + 1), |r| r);
    }

    /// Botão direito num bloco de cobre: machado raspa, cera encera, e a lâmpada liga e desliga com a mão livre
    /// (ou com qualquer coisa que não seja bloco). Retorna true se usou o clique.
    pub fn use_copper(&mut self, b: Block, x: i32, y: i32, z: i32) -> bool {
        let Some(s) = stage(b) else { return false };
        let held = self.inv.s[self.slot].id;
        let waxed = self.rotation_at(x, y, z) & WAXED != 0;
        let at = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
        let axe = crate::items::info(held).map_or(false, |i| i.tool_kind == crate::items::AXE);
        if axe && (waxed || s > 0) {
            if waxed {
                self.copper_set(x, y, z, |b| b, |r| r & !WAXED);
                self.notice("Cera raspada: o cobre volta a oxidar".into());
            } else {
                self.copper_set(x, y, z, |b| with_stage(b, s - 1), |r| r);
            }
            self.block_bits(b, x, y, z, 8);
            self.sfx("quebrar_pedra", at, 0.5);
            if !self.creative && self.inv.use_tool(self.slot) {
                self.notice("Sua ferramenta quebrou!".into());
            }
            return true;
        }
        if held == WAX {
            if waxed {
                self.notice("Este cobre já está encerado".into());
            } else {
                self.copper_set(x, y, z, |b| b, |r| r | WAXED);
                self.block_bits(block::HAY, x, y, z, 8);
                self.sfx("colocar", at, 0.6);
                self.notice("Cobre encerado: não oxida mais".into());
                if !self.creative {
                    self.inv.take_one(self.slot);
                }
            }
            return true;
        }
        if let Some(t) = lamp_toggled(b) {
            if block::block_of_item(held) == block::AIR {
                self.copper_set(x, y, z, |_| t, |r| r);
                self.sfx("clique", at, 0.6);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cobre_tem_os_quatro_estagios_em_todas_as_formas() {
        for s in 0..4u8 {
            for set in [&BLOCK, &CUT, &GRATE, &LAMP, &LAMP_ON] {
                assert_eq!(stage(set[s as usize]), Some(s));
                assert_eq!(with_stage(set[0], s), set[s as usize]);
            }
            for (kind, face, flag, half) in [(K_STAIR, 3, 1, 0), (K_SLAB, 0, 1, 0), (K_VSLAB, 2, 0, 0)] {
                let b = block::variant(kind, CUT_MAT, face, flag, half);
                let o = with_stage(b, s);
                assert!(o != block::AIR && stage(o) == Some(s));
                let i = block::info(o);
                assert_eq!((i.kind, i.face, i.flag), (kind, face, flag));
                assert_eq!(block::texture(o), CUT[s as usize]);
            }
            for half in 0..2 {
                let d = with_stage(block::variant(K_DOOR, DOOR_MAT, 1, 1, half), s);
                assert!(stage(d) == Some(s) && block::info(d).half == half && block::info(d).flag == 1);
            }
            assert!(block::light(LAMP_ON[s as usize]) > block::light(LAMP_ON[3.min(s as usize + 1)]) || s == 3);
            assert_eq!(lamp_toggled(LAMP[s as usize]), Some(LAMP_ON[s as usize]));
        }
        assert_eq!(stage(block::STONE), None);
        assert_eq!(block::SHAPE_MATS[CUT_MAT as usize], CUT[0]);
    }
}
