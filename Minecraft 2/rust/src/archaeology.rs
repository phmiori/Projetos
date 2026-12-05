//! Arqueologia (Grande Atualização, fase 4, parte 1): o pincel limpa a areia antiga e o cascalho antigo das ruínas
//! em 4 estágios (cada estágio é um bloco, para a textura mostrar o achado aparecendo) e no fim solta um achado:
//! cacos de cerâmica (4 iguais montam um vaso decorado), moldes de forja ou coisas comuns.
//!
//! Os moldes enfeitam a armadura: na bancada, peça + molde + material (lingote ou gema) devolvem a mesma peça com o
//! enfeite. O enfeite fica nos bits altos do desgaste da peça (`wear >> 16`: molde * 16 + material), então o
//! inventário salvo continua no mesmo formato; o desgaste de verdade é `wear & 0xFFFF`.
use crate::block::{self, Block};
use crate::inventory::Stack;
use crate::Game;

pub const SAND: Block = 566; // ..569
pub const GRAVEL: Block = 570; // ..573
pub const POT: Block = 574; // ..579, um por desenho
pub const BRUSH: i32 = 518;
pub const SHARD: i32 = 519; // ..524
pub const TEMPLATE: i32 = 525; // ..527: faixa, detalhes, pintura
/// Passadas do pincel (uma a cada 0,2 s segurando o botão) por estágio.
const STROKES: u8 = 3;

/// Materiais do enfeite: (item, cor, nome).
pub const TRIM_MATS: [(i32, u32, &str); 9] = [
    (202, 0xE8EAEE, "ferro"),
    (203, 0xF2C230, "ouro"),
    (316, 0xD97A45, "cobre"),
    (204, 0x4FD8D0, "diamante"),
    (296, 0x3CCB6A, "esmeralda"),
    (317, 0xD42A3C, "rubi"),
    (318, 0x3466E0, "safira"),
    (319, 0xA466E6, "ametista"),
    (510, 0xB060FF, "energia"),
];
const TEMPLATE_NAMES: [&str; 3] = ["faixa", "detalhes", "pintura"];

/// Areia ou cascalho antigo: (é cascalho, estágio 0..3).
pub fn ancient(b: Block) -> Option<(bool, u8)> {
    if (SAND..SAND + 4).contains(&b) {
        Some((false, (b - SAND) as u8))
    } else if (GRAVEL..GRAVEL + 4).contains(&b) {
        Some((true, (b - GRAVEL) as u8))
    } else {
        None
    }
}

/// O desgaste de verdade (sem o enfeite).
pub fn real_wear(wear: i32) -> i32 {
    wear & 0xFFFF
}

/// O enfeite da peça: (molde 1..3, cor), ou None.
pub fn trim(wear: i32) -> Option<(u8, u32)> {
    let t = wear >> 16;
    let (tpl, mat) = ((t >> 4) as usize, (t & 15) as usize);
    if (1..=3).contains(&tpl) && (1..=TRIM_MATS.len()).contains(&mat) {
        Some((tpl as u8, TRIM_MATS[mat - 1].1))
    } else {
        None
    }
}

/// "faixa de ouro", para o nome da peça.
pub fn trim_name(wear: i32) -> Option<String> {
    let t = wear >> 16;
    let (tpl, mat) = ((t >> 4) as usize, (t & 15) as usize);
    if (1..=3).contains(&tpl) && (1..=TRIM_MATS.len()).contains(&mat) {
        Some(format!("{} de {}", TEMPLATE_NAMES[tpl - 1], TRIM_MATS[mat - 1].2))
    } else {
        None
    }
}

fn is_armor(id: i32) -> bool {
    crate::items::info(id).map_or(false, |i| (0..4).contains(&i.armor_piece))
}

/// A bancada com uma peça de armadura, um molde e um material (em qualquer lugar da grade, nada mais): a mesma
/// peça com o enfeite (o desgaste continua).
pub fn trim_craft(grid: &[Stack]) -> Option<Stack> {
    let used: Vec<&Stack> = grid.iter().filter(|s| !s.empty()).collect();
    if used.len() != 3 {
        return None;
    }
    let armor = used.iter().find(|s| is_armor(s.id))?;
    let tpl = used.iter().find(|s| (TEMPLATE..TEMPLATE + 3).contains(&s.id))?.id - TEMPLATE + 1;
    let mat = used.iter().find_map(|s| TRIM_MATS.iter().position(|m| m.0 == s.id))? as i32 + 1;
    Some(Stack::new(armor.id, 1, real_wear(armor.wear) | ((tpl << 4 | mat) << 16)))
}

/// O que sai da areia (deserto e praia) ou do cascalho (savana): `roll` e `pick` de 0 a 1.
pub fn find(gravel: bool, roll: f64, pick: f64) -> i32 {
    // cada um tem 4 dos 6 desenhos (sol e estrela nos dois)
    let shards: [i32; 4] = if gravel { [0, 3, 4, 5] } else { [0, 1, 2, 5] }.map(|d| SHARD + d);
    let templates: [i32; 2] = if gravel { [TEMPLATE + 1, TEMPLATE + 2] } else { [TEMPLATE, TEMPLATE + 2] };
    let common: &[i32] = if gravel { &[201, 236, 316, 202, 296, 200] } else { &[201, 203, 296, 200, 205, 237] };
    let at = |l: &[i32]| l[((pick * l.len() as f64) as usize).min(l.len() - 1)];
    if roll < 0.45 {
        at(&shards)
    } else if roll < 0.57 {
        at(&templates)
    } else {
        at(common)
    }
}

impl Game {
    /// Botão direito com o pincel na areia ou no cascalho antigo (repete enquanto segura). `face` é a célula de onde
    /// se mirou (o achado sai por ali). Devolve true se o pincel foi usado.
    pub fn use_brush(&mut self, target: Block, x: i32, y: i32, z: i32, face: [i32; 3]) -> bool {
        if self.inv.s[self.slot].id != BRUSH {
            return false;
        }
        let Some((gravel, stage)) = ancient(target) else { return true };
        let c = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
        let n = if self.ex.brush.0 == [x, y, z] { self.ex.brush.1 + 1 } else { 1 };
        self.ex.brush = ([x, y, z], n);
        self.block_bits(target, x, y, z, 3);
        self.sfx("passo_areia", c, 0.5);
        if n < STROKES {
            return true;
        }
        self.ex.brush.1 = 0;
        if stage < 3 {
            self.set(x, y, z, target + 1, 0);
            return true;
        }
        // limpo: vira areia (ou cascalho) e o achado pula para o lado de onde se limpou
        self.set(x, y, z, if gravel { block::GRAVEL } else { block::SAND }, 0);
        self.sfx("quebrar_areia", c, 0.8);
        let id = find(gravel, self.rng.next(), self.rng.next());
        let (dx, dy, dz) = ((face[0] - x) as f64, (face[1] - y) as f64, (face[2] - z) as f64);
        let p = [c[0] + dx * 0.7, c[1] + dy * 0.7, c[2] + dz * 0.7];
        self.spawn_drop(Stack::new(id, 1, 0), p, [dx * 1.5, 2.5 + dy, dz * 1.5], 0.4);
        if !self.creative && self.inv.use_tool(self.slot) {
            self.notice("Seu pincel quebrou!".into());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arqueologia_na_tabela() {
        for s in 0..4 {
            assert_eq!(ancient(SAND + s), Some((false, s as u8)));
            assert_eq!(ancient(GRAVEL + s), Some((true, s as u8)));
            assert_eq!(block::info(SAND + s).name, "Areia antiga");
        }
        assert_eq!(ancient(block::SAND), None);
        for d in 0..6 {
            let pot = POT + d as Block;
            assert!(block::info(pot).name.starts_with("Vaso "));
            // 4 cacos iguais em cruz montam o vaso daquele desenho
            let s = SHARD + d;
            let pot_item = crate::items::item_of(pot);
            assert_eq!(crate::items::match_recipe(&[0, s, 0, s, 0, s, 0, s, 0], 3).map(|r| r.out), Some(pot_item));
            assert_eq!(block::info(pot).drop, pot_item);
        }
        for i in 0..1000 {
            for g in [false, true] {
                let id = find(g, (i % 100) as f64 / 100.0, (i / 10 % 100) as f64 / 100.0);
                assert!(crate::items::exists(id), "achado {id} não existe");
            }
        }
        assert!(crate::items::is_durable(BRUSH));
    }

    #[test]
    fn molde_enfeita_a_armadura_e_guarda_o_desgaste() {
        let chest = (300..520).find(|&id| crate::items::info(id).map_or(false, |i| i.armor_piece == 1)).expect("um peitoral");
        let mut grid = vec![Stack::default(); 9];
        grid[0] = Stack::new(chest, 1, 17);
        grid[4] = Stack::new(TEMPLATE, 1, 0);
        grid[8] = Stack::new(203, 5, 0);
        let out = trim_craft(&grid).expect("peça enfeitada");
        assert_eq!((out.id, real_wear(out.wear)), (chest, 17));
        assert_eq!(trim(out.wear), Some((1, 0xF2C230)));
        assert_eq!(trim_name(out.wear).as_deref(), Some("faixa de ouro"));
        // trocar o enfeite: a peça já enfeitada aceita outro
        grid[0] = out;
        grid[4] = Stack::new(TEMPLATE + 2, 1, 0);
        grid[8] = Stack::new(317, 1, 0);
        let again = trim_craft(&grid).unwrap();
        assert_eq!((trim(again.wear), real_wear(again.wear)), (Some((3, 0xD42A3C)), 17));
        // sem material, ou com algo a mais, não
        grid[8] = Stack::default();
        assert!(trim_craft(&grid).is_none());
        grid[8] = Stack::new(317, 1, 0);
        grid[1] = Stack::new(200, 1, 0);
        assert!(trim_craft(&grid).is_none());
        assert_eq!(trim(5), None);
        // o desgaste da peça enfeitada conta só a parte de baixo
        let mut inv = crate::inventory::Inventory::default();
        let d = crate::items::durability(chest);
        inv.s[0] = Stack::new(chest, 1, (d - 2) | (0x13 << 16));
        assert!(!inv.use_tool(0));
        assert!(inv.use_tool(0), "quebra quando o desgaste de verdade chega ao fim");
    }
}
