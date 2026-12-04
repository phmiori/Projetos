//! Cobre que oxida (Grande Atualização, fase 2): os 4 estágios (novo, exposto, desgastado, oxidado) avançam
//! sozinhos pelo sorteio de blocos do `tick_growth`; o machado raspa um estágio (ou tira a cera); a cera congela o
//! estágio. "Encerado" é o bit 0x80 do byte de estado do bloco (o mesmo da rotação, que o cobre não usa), então
//! não precisa de blocos a mais; ao quebrar, a cera se perde.
use crate::block::{self, Block, K_DOOR, K_SLAB, K_STAIR, K_VSLAB};
use crate::inventory::Stack;
use crate::mob::{self, Mob};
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
pub const INGOT: i32 = 316;
pub const PUMPKIN: Block = 229;
/// Até onde o Golem de Cobre procura baús (de lado e de altura)
const REACH: i32 = 10;
const REACH_Y: i32 = 3;

/// Cor de uma caixa do Golem de Cobre no estágio de oxidação (o mesmo verdete dos blocos).
pub fn patina(col: u32, stage: u8) -> u32 {
    let a = [0.0, 0.3, 0.65, 1.0][stage.min(3) as usize];
    let (r, g, b) = (((col >> 16) & 255) as f32, ((col >> 8) & 255) as f32, (col & 255) as f32);
    let lum = (0.3 * r + 0.55 * g + 0.15 * b) / 150.0;
    let (pr, pg, pb) = (84.0 * lum, 184.0 * lum, 153.0 * lum);
    let mix = |x: f32, y: f32| ((x * (1.0 - a) + y * a).clamp(0.0, 255.0)) as u32;
    (mix(r, pr) << 16) | (mix(g, pg) << 8) | mix(b, pb)
}

/// Coloca a pilha no baú: primeiro nas pilhas iguais, depois nos espaços vazios. Devolve o que sobrou.
pub fn insert(chest: &mut [Stack], mut st: Stack) -> Stack {
    let max = crate::items::max_stack(st.id);
    for c in chest.iter_mut().filter(|c| !c.empty() && c.id == st.id && c.wear == st.wear) {
        let n = (max - c.count).min(st.count).max(0);
        c.count += n;
        st.count -= n;
    }
    if st.count > 0 {
        if let Some(c) = chest.iter_mut().find(|c| c.empty()) {
            *c = st;
            st.count = 0;
        }
    }
    if st.count > 0 { st } else { Stack::default() }
}

/// O baú comum aceita este item? (só se já tiver um igual e houver espaço, como o golem arruma)
pub fn accepts(chest: &[Stack], st: &Stack) -> bool {
    let max = crate::items::max_stack(st.id);
    chest.iter().any(|c| !c.empty() && c.id == st.id)
        && chest.iter().any(|c| c.empty() || (c.id == st.id && c.wear == st.wear && c.count < max))
}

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

impl Game {
    /// Abóbora em cima de um bloco de cobre: os dois viram um Golem de Cobre (no estágio do bloco).
    pub fn try_copper_golem(&mut self, x: i32, y: i32, z: i32) {
        if self.get(x, y, z) != PUMPKIN || y < 1 || self.is_client() {
            return;
        }
        let below = self.get(x, y - 1, z);
        let Some(s) = BLOCK.iter().position(|&b| b == below) else { return };
        let waxed = self.rotation_at(x, y - 1, z) & WAXED != 0;
        self.set(x, y, z, block::AIR, 0);
        self.set(x, y - 1, z, block::AIR, 0);
        self.block_bits(below, x, y - 1, z, 12);
        if let Some(i) = self.add_mob(mob::COPPER_GOLEM, x as f64 + 0.5, (y - 1) as f64 + 0.01, z as f64 + 0.5) {
            let m = &mut self.mobs[i];
            (m.copper, m.waxed, m.bred) = (s as u8, waxed, true);
            self.sfx("colocar", [x as f64 + 0.5, y as f64, z as f64 + 0.5], 1.0);
            self.notice("Um Golem de Cobre! Ele leva os itens do baú de cobre para os baús que já têm o mesmo item".into());
        }
    }

    /// Machado ou cera no Golem de Cobre. Retorna true se usou o clique.
    pub fn use_on_copper_golem(&mut self, i: usize) -> bool {
        let held = self.inv.s[self.slot].id;
        let m = &self.mobs[i];
        let at = [m.body.x, m.body.y + 0.6, m.body.z];
        let axe = crate::items::info(held).map_or(false, |i| i.tool_kind == crate::items::AXE);
        if axe && (m.waxed || m.copper > 0) {
            let m = &mut self.mobs[i];
            if m.waxed {
                m.waxed = false;
            } else {
                m.copper -= 1;
            }
            self.sfx("quebrar_pedra", at, 0.5);
            if !self.creative && self.inv.use_tool(self.slot) {
                self.notice("Sua ferramenta quebrou!".into());
            }
            return true;
        }
        if held == WAX && !m.waxed {
            self.mobs[i].waxed = true;
            self.sfx("colocar", at, 0.6);
            self.notice("Golem encerado: não oxida mais".into());
            if !self.creative {
                self.inv.take_one(self.slot);
            }
            return true;
        }
        false
    }

    /// O primeiro destes baús comuns que aceita a pilha.
    fn destination(&mut self, commons: &[[i32; 3]], st: &Stack) -> Option<[i32; 3]> {
        commons.iter().copied().find(|p| {
            let k = self.chest_for(p[0], p[1], p[2]);
            self.chests.get(&k).map_or(false, |c| accepts(c, st))
        })
    }

    /// Baús (do tipo pedido) perto do golem, do mais perto ao mais longe.
    fn chests_near(&self, m: &Mob, kind: Block) -> Vec<[i32; 3]> {
        let (cx, cy, cz) = (m.body.x.floor() as i32, m.body.y.floor() as i32, m.body.z.floor() as i32);
        let mut v = Vec::new();
        for dx in -REACH..=REACH {
            for dz in -REACH..=REACH {
                for dy in -REACH_Y..=REACH_Y {
                    if self.get(cx + dx, cy + dy, cz + dz) == kind {
                        v.push([cx + dx, cy + dy, cz + dz]);
                    }
                }
            }
        }
        v.sort_by_key(|p| (p[0] - cx).pow(2) + (p[2] - cz).pow(2) + (p[1] - cy).pow(2));
        v
    }

    /// O trabalho do Golem de Cobre, a cada passo (só no anfitrião): pega uma pilha do baú de cobre que tenha
    /// para onde ir, leva até o baú comum mais perto que já tem aquele item e guarda. Oxidado de vez, para.
    pub fn golem_job(&mut self, m: &mut Mob, dt: f64) {
        m.goal = None;
        if m.copper >= 3 || m.hurt > 0.0 {
            m.job = None;
            return;
        }
        m.job_cd -= dt;
        if let Some(j) = m.job {
            m.job_time += dt;
            let target = [j[0] as f64 + 0.5, j[1] as f64, j[2] as f64 + 0.5];
            let (dx, dz) = (target[0] - m.body.x, target[2] - m.body.z);
            let near = (dx * dx + dz * dz).sqrt() < 1.9 && (target[1] - m.body.y).abs() < 2.5;
            let b = self.get(j[0], j[1], j[2]);
            if !block::is_chest(b) || m.job_time > 25.0 {
                // o baú sumiu ou não dá para chegar: desiste e pensa de novo daqui a pouco
                (m.job, m.job_cd) = (None, 3.0);
            } else if !near {
                m.goal = Some((target, 1.4));
            } else {
                let k = self.chest_for(j[0], j[1], j[2]);
                let pos = [target[0], target[1] + 0.6, target[2]];
                if m.carry.empty() {
                    // pega (até 16) da primeira pilha que tem um baú comum para onde ir
                    let stacks = self.chests.get(&k).cloned().unwrap_or_default();
                    let commons = self.chests_near(m, block::CHEST);
                    let slot = stacks.iter().position(|st| !st.empty() && self.destination(&commons, st).is_some());
                    if let (Some(slot), Some(c)) = (slot, self.chests.get_mut(&k)) {
                        let n = c[slot].count.min(16);
                        m.carry = Stack::new(c[slot].id, n, c[slot].wear);
                        c[slot].count -= n;
                        if c[slot].count <= 0 {
                            c[slot] = Stack::default();
                        }
                        self.sfx("coletar", pos, 0.5);
                    }
                } else if let Some(c) = self.chests.get_mut(&k) {
                    m.carry = insert(c, m.carry);
                    self.sfx("colocar", pos, 0.5);
                }
                (m.job, m.job_cd) = (None, 1.0);
            }
            return;
        }
        if m.job_cd > 0.0 {
            m.goal = m.idle_at.map(|p| (p, 2.5));
            return;
        }
        m.job_cd = 1.0;
        m.job_time = 0.0;
        let commons = self.chests_near(m, block::CHEST);
        let sources = self.chests_near(m, block::COPPER_CHEST);
        m.idle_at = sources.first().map(|p| [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5]);
        m.goal = m.idle_at.map(|p| (p, 2.5));
        if m.carry.empty() {
            // um baú de cobre com alguma pilha que tenha destino
            for src in sources {
                let k = self.chest_for(src[0], src[1], src[2]);
                let stacks: Vec<Stack> = self.chests.get(&k).cloned().unwrap_or_default();
                if stacks.iter().any(|s| !s.empty() && self.destination(&commons, s).is_some()) {
                    m.job = Some(src);
                    return;
                }
            }
        } else if let Some(d) = self.destination(&commons, &m.carry) {
            m.job = Some(d);
        } else if let Some(src) = m.idle_at.map(|p| [p[0].floor() as i32, p[1] as i32, p[2].floor() as i32]) {
            // sem destino (tiraram o item do baú?): devolve ao baú de cobre
            m.job = Some(src);
            m.job_cd = 20.0;
        }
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

    #[test]
    fn golem_guarda_so_onde_ja_tem_o_item_e_fica_salvo() {
        let mut chest = vec![Stack::default(); 27];
        let pao = Stack::new(crate::items::SEEDS, 10, 0);
        assert!(!accepts(&chest, &pao), "baú vazio não recebe");
        chest[3] = Stack::new(crate::items::SEEDS, 60, 0);
        assert!(accepts(&chest, &pao));
        let left = insert(&mut chest, pao);
        assert!(left.empty());
        assert_eq!((chest[3].count, chest[0].count), (64, 6));

        let mut r = crate::survival::Rng::new();
        let mut g = Mob::new(mob::COPPER_GOLEM, 1.5, 70.0, -2.5, 9, &mut r);
        (g.copper, g.waxed, g.bred, g.carry) = (2, true, true, Stack::new(316, 7, 0));
        let back = Mob::load(&g.save(), &mut r).unwrap();
        assert_eq!((back.copper, back.waxed, back.carry.id, back.carry.count), (2, true, 316, 7));
        assert!(back.persistent());
        assert_eq!(patina(0xC8714A, 0), 0xC8714A);
        assert!(patina(0xC8714A, 3) & 0xFF00 > 0x8000, "oxidado fica verde");
    }
}
