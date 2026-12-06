//! Baleia-nuvem (Grande Atualização, fase 7, parte 1): a montaria voadora.
//!
//! O **filhote seco** fica no deserto (raro, em cima da areia, só nos mundos da Grande Atualização). Encostado na
//! água (qualquer lado), ele acorda aos poucos (o sorteio de blocos: 2 vezes) e vira um **filhote de baleia-nuvem**,
//! que cresce em 10 minutos (cada balde de água jogado nele adianta 2 minutos). A baleia adulta passeia devagar
//! flutuando uns blocos acima do chão; não cai, não queima e fica no mundo.
//!
//! **Arreio** (3 couros em cima, 2 lãs embaixo): botão direito na baleia adulta veste. Com arreio, botão direito
//! sobe nas costas dela: quem sobe guia. A baleia vira para onde você olha; W/S/A/D movem, Espaço sobe, Ctrl
//! desce, Shift desce da baleia. Quem desce no ar abre um **paraquedas** e cai devagar, sem dano. Shift + botão
//! direito com a mão vazia tira o arreio.
//!
//! Por enquanto só o anfitrião monta (os amigos da LAN veem a baleia e o arreio); os 4 lugares pela rede são a
//! parte 2.
use crate::block::{self, Block, AIR};
use crate::inventory::Stack;
use crate::mob::{Mob, WHALE};
use crate::noise::hash;
use crate::physics::Input;
use crate::world::{idx, Chunk, Generator, DESERT};
use crate::Game;

pub const CALF: Block = 598;
pub const HARNESS: i32 = 559;
/// Velocidade da baleia com piloto (blocos por segundo): para os lados e para cima/baixo.
pub const FLY: f64 = 7.0;
pub const CLIMB: f64 = 4.0;
/// Paraquedas: a queda mais rápida.
pub const CHUTE: f64 = 2.5;
/// Lugares nas costas (para trás, a partir do meio): o primeiro é o do piloto.
pub const SEATS: [f64; 4] = [0.9, 0.1, -0.7, -1.5];
/// Altura dos pés de quem está sentado, acima dos pés da baleia.
const SEAT_Y: f64 = 1.9;
/// Um balde de água no filhote adianta isto (segundos).
const SOAK: f64 = 120.0;

impl Generator {
    /// Filhotes secos nas areias do deserto (1 a cada ~2500 colunas de deserto).
    pub fn dry_calves(&self, c: &mut Chunk, heights: &[i32; 256], biomes: &[i32; 256]) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        for lx in 0..16 {
            for lz in 0..16 {
                let i = (lx * 16 + lz) as usize;
                if biomes[i] != DESERT || hash(x0 + lx, z0 + lz, self.seed.wrapping_add(460)) >= 0.0004 {
                    continue;
                }
                let top = heights[i] - 1;
                if top < 1 || top + 1 >= self.build_top() {
                    continue;
                }
                if c.blocks[idx(lx, top, lz)] == block::SAND && c.blocks[idx(lx, top + 1, lz)] == AIR {
                    c.blocks[idx(lx, top + 1, lz)] = CALF;
                }
            }
        }
    }
}

impl Game {
    /// Sorteio de blocos no filhote seco: com água encostada, acorda um pouco; na 2ª vez vira filhote de baleia.
    pub fn calf_tick(&mut self, x: i32, y: i32, z: i32) {
        let wet = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].iter().any(|d| block::is_water(self.get(x + d.0, y + d.1, z + d.2)));
        if !wet {
            return;
        }
        let at = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
        if self.rotation_at(x, y, z) == 0 {
            self.set(x, y, z, CALF, 1);
            self.hit_bits(at, 0xBFE4FF, 10);
            self.sfx("respingo", at, 0.6);
            return;
        }
        self.hatch(x, y, z);
    }

    /// O filhote seco vira um filhote de baleia-nuvem.
    pub fn hatch(&mut self, x: i32, y: i32, z: i32) -> Option<usize> {
        self.set(x, y, z, AIR, 0);
        let i = self.add_mob(WHALE, x as f64 + 0.5, y as f64, z as f64 + 0.5)?;
        let m = &mut self.mobs[i];
        m.set_baby(crate::breeding::GROW_TIME);
        m.bred = true;
        let at = [x as f64 + 0.5, y as f64 + 0.6, z as f64 + 0.5];
        self.hit_bits(at, 0xFFFFFF, 24);
        self.sfx("baleia", at, 0.9);
        Some(i)
    }

    /// Botão direito na baleia: arreio, balde de água no filhote, subir ou tirar o arreio. True se usou o clique.
    pub fn use_on_whale(&mut self, i: usize) -> bool {
        let st = self.inv.s[self.slot];
        let held = if st.empty() { 0 } else { st.id };
        let m = &self.mobs[i];
        let at = [m.body.x, m.body.y + 1.0, m.body.z];
        if m.is_baby() {
            if held == crate::explore::WATER_BUCKET {
                if self.is_client() {
                    return true;
                }
                let m = &mut self.mobs[i];
                m.baby = (m.baby - SOAK).max(0.01);
                if !self.creative {
                    self.inv.s[self.slot] = Stack::new(crate::explore::BUCKET, 1, 0);
                }
                self.hit_bits(at, 0xBFE4FF, 16);
                self.sfx("respingo", at, 0.8);
                return true;
            }
            self.notice("O filhote de baleia ainda é pequeno: um balde de água ajuda a crescer".into());
            return true;
        }
        if self.is_client() {
            self.notice("Na LAN, por enquanto, só quem abriu o mundo sobe na baleia".into());
            return true;
        }
        if !m.harness {
            if held == HARNESS {
                self.mobs[i].harness = true;
                if !self.creative {
                    self.inv.take_one(self.slot);
                }
                self.sfx("colocar", at, 0.9);
                self.notice("A baleia vestiu o arreio: botão direito para subir".into());
            } else {
                self.notice("A baleia precisa de um arreio (3 couros e 2 lãs)".into());
            }
            return true;
        }
        if self.player.sneaking && held == 0 {
            // Shift + mão vazia: tira o arreio
            if m.riders > 0 {
                return true;
            }
            self.mobs[i].harness = false;
            self.spawn_drop(Stack::new(HARNESS, 1, 0), at, [0.0, 3.0, 0.0], 0.4);
            self.sfx("colocar", at, 0.7);
            return true;
        }
        if self.ex.mount.is_none() {
            let id = m.id;
            self.ex.mount = Some(id);
            self.ex.chute = false;
            self.ex.riding = None;
            self.player.flying = false;
            self.mobs[i].riders = 1;
            self.sfx("baleia", at, 0.7);
            self.notice("W/A/S/D voa para onde você olha, Espaço sobe, Ctrl desce, Shift desce da baleia".into());
        }
        true
    }

    fn mounted(&self) -> Option<usize> {
        let id = self.ex.mount?;
        self.mobs.iter().position(|m| m.id == id && m.t == WHALE && m.health > 0.0)
    }

    /// Antes da física: com piloto, as teclas viram o rumo da baleia. Devolve true se está montado (o jogador não
    /// anda sozinho neste quadro).
    pub fn steer_whale(&mut self, input: Input) -> bool {
        if self.ex.mount.is_none() {
            return false;
        }
        let Some(i) = self.mounted() else {
            self.dismount();
            return false;
        };
        if input.sneak || self.health <= 0.0 {
            self.dismount();
            return false;
        }
        let (sy, cy) = (self.player.yaw.sin(), self.player.yaw.cos());
        let (mut mx, mut mz) = (0.0, 0.0);
        if input.fwd {
            (mx, mz) = (mx + sy, mz + cy);
        }
        if input.back {
            (mx, mz) = (mx - sy, mz - cy);
        }
        if input.right {
            (mx, mz) = (mx - cy, mz + sy);
        }
        if input.left {
            (mx, mz) = (mx + cy, mz - sy);
        }
        let len: f64 = (mx * mx + mz * mz).sqrt();
        if len > 0.0 {
            (mx, mz) = (mx / len, mz / len);
        }
        let vy = if input.jump { CLIMB } else if input.sprint { -CLIMB } else { 0.0 };
        let top = (self.gen.build_top() - 4) as f64;
        let vy = if self.mobs[i].body.y > top { vy.min(0.0) } else { vy };
        self.mobs[i].steer = Some([mx * FLY, vy, mz * FLY, self.player.yaw]);
        true
    }

    /// Desce da baleia (no ar, abre o paraquedas).
    pub fn dismount(&mut self) {
        if let Some(i) = self.mounted() {
            self.mobs[i].riders = 0;
            self.mobs[i].steer = None;
        }
        self.ex.mount = None;
        self.player.vy = 0.0;
        self.player.fall_dist = 0.0;
        if !self.creative {
            self.ex.chute = true;
        }
    }

    /// Onde fica o lugar `seat` da baleia, no mundo.
    pub fn seat_pos(m: &Mob, seat: usize) -> [f64; 3] {
        let k = if m.is_baby() { crate::breeding::BABY_SCALE } else { 1.0 };
        let off = SEATS[seat.min(3)] * k;
        [m.body.x + m.yaw.sin() * off, m.body.y + SEAT_Y * k, m.body.z + m.yaw.cos() * off]
    }

    /// Depois das criaturas: quem está montado vai junto (no lugar do piloto); o paraquedas segura a queda.
    pub fn carry_riders(&mut self) {
        if self.ex.chute {
            if self.player.on_ground || self.player.in_water || self.player.flying || self.health <= 0.0 {
                self.ex.chute = false;
            } else {
                self.player.vy = self.player.vy.max(-CHUTE);
                self.player.fall_dist = 0.0;
            }
        }
        if self.ex.mount.is_none() {
            return;
        }
        let Some(i) = self.mounted() else {
            self.dismount();
            return;
        };
        let p = Self::seat_pos(&self.mobs[i], 0);
        (self.player.x, self.player.y, self.player.z) = (p[0], p[1], p[2]);
        (self.player.vx, self.player.vy, self.player.vz, self.player.fall_dist) = (0.0, 0.0, 0.0, 0.0);
        self.player.on_ground = false;
        self.player.crawl_swim = false;
        self.player.h = crate::physics::H;
        self.player.head_in_water = false;
    }
}

/// A baleia na rede: arreio (bit 1) e quantos em cima (bits 2 e 3).
pub fn anim(m: &Mob) -> f64 {
    (m.harness as i32 + 2 * m.riders.min(3) as i32) as f64
}

pub fn apply_anim(m: &mut Mob, a: f64) {
    let a = a as i32;
    m.harness = a & 1 != 0;
    m.riders = ((a >> 1) & 3) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survival::Rng;
    use crate::world::DEEP;

    #[test]
    fn filhote_seco_no_deserto_e_arreio_salvo() {
        assert_eq!(block::block_of_item(560), CALF);
        let old = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: false };
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: true };
        let count = |c: &Chunk| c.blocks.iter().filter(|&&b| b == CALF).count();
        let (mut new, mut desert) = (0, 0);
        for cx in (-150..150).step_by(3) {
            for cz in (-150..150).step_by(3) {
                if g.biome_at(cx * 16 + 8, cz * 16 + 8, g.height_at(cx * 16 + 8, cz * 16 + 8) - 1) != DESERT {
                    continue;
                }
                desert += 1;
                if desert > 400 {
                    break;
                }
                let c = g.generate(cx, cz);
                new += count(&c);
                // em cima de areia
                for (i, &b) in c.blocks.iter().enumerate() {
                    if b == CALF {
                        assert_eq!(c.blocks[i - 1], block::SAND);
                    }
                }
                if desert % 40 == 0 {
                    assert_eq!(count(&old.generate(cx, cz)), 0);
                }
            }
        }
        assert!(desert > 20, "pouco deserto: {desert}");
        assert!(new >= 1, "nenhum filhote seco em {desert} pedaços de deserto");
        // a baleia com arreio e o filhote voltam iguais do arquivo
        let mut r = Rng::new();
        let mut m = Mob::new(WHALE, 1.0, 70.0, 2.0, 9, &mut r);
        m.harness = true;
        let back = Mob::load(&m.save(), &mut r).unwrap();
        assert!(back.harness && !back.is_baby() && back.persistent());
        let mut b = Mob::new(WHALE, 1.0, 70.0, 2.0, 10, &mut r);
        b.set_baby(300.0);
        let back = Mob::load(&b.save(), &mut r).unwrap();
        assert!(!back.harness && back.is_baby());
        // o lugar do piloto fica em cima das costas, à frente do meio
        m.yaw = 0.0;
        let s = Game::seat_pos(&m, 0);
        assert!((s[1] - 71.9).abs() < 1e-9 && s[2] > 2.0);
    }
}
