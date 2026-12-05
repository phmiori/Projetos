//! Funil e bancada automática (Grande Atualização, fase 3, parte 2).
//!
//! - **Funil**: 5 espaços (guardados no mesmo mapa dos baús, `Game::chests`). A cada 0,4 s empurra 1 item para o
//!   bloco para onde o bico aponta (para baixo, ou para o lado do bloco em que foi colocado) e puxa 1 item do
//!   baú, funil ou saída da fornalha de cima, ou recolhe os itens soltos em cima dele. Com sinal de energia, trava.
//!   Na fornalha: de cima entra na entrada, de lado no combustível (se queimar).
//! - **Bancada automática**: 9 espaços numa grade 3x3. A cada pulso de energia (subida do sinal) monta a receita
//!   da grade uma vez e solta o resultado pela frente (ou dentro do baú/funil da frente). O funil só abastece os
//!   espaços que já têm o mesmo item: o "molde" da receita é o que o jogador deixou lá, um de cada.
use crate::block::{self, Block, DIR_X, DIR_Z};
use crate::inventory::Stack;
use crate::Game;

/// Funil com o bico para baixo; os 4 seguintes têm o bico para +z, -x, -z, +x.
pub const HOPPER: Block = 560;
pub const CRAFTER: Block = 565;
pub const HOPPER_SLOTS: usize = 5;
pub const CRAFTER_SLOTS: usize = 9;
const EVERY: f64 = 0.4;
/// Bit do byte de estado da bancada: "estava com sinal" (os bits de baixo são a frente, como na fornalha)
const WAS_ON: u8 = 0x40;

pub fn is_hopper(b: Block) -> bool {
    (HOPPER..HOPPER + 5).contains(&b)
}

/// Quantos espaços tem o recipiente deste bloco (baú, funil ou bancada automática).
pub fn container_size(b: Block) -> usize {
    if is_hopper(b) {
        HOPPER_SLOTS
    } else if b == CRAFTER {
        CRAFTER_SLOTS
    } else {
        crate::containers::CHEST_SIZE
    }
}

/// Para onde o bico do funil aponta (dx, dy, dz).
pub fn hopper_out(b: Block) -> (i32, i32, i32) {
    match b - HOPPER {
        0 => (0, -1, 0),
        d => (DIR_X[(d - 1) as usize], 0, DIR_Z[(d - 1) as usize]),
    }
}

/// O funil certo para um clique: na face de cima (ou de baixo) o bico vai para baixo; na lateral de um bloco, o
/// bico aponta para ele.
pub fn hopper_for(dx: i32, dy: i32, dz: i32) -> Block {
    if dy != 0 {
        return HOPPER;
    }
    (0..4).find(|&f| DIR_X[f] == dx && DIR_Z[f] == dz).map_or(HOPPER, |f| HOPPER + 1 + f as Block)
}

/// Coloca no máximo um item no recipiente; na bancada automática, só onde já há o mesmo item (o mais vazio).
fn put_one(slots: &mut [Stack], st: Stack, crafter: bool) -> bool {
    let max = crate::items::max_stack(st.id);
    let one = Stack::new(st.id, 1, st.wear);
    if crafter {
        let best = slots.iter_mut().filter(|c| !c.empty() && c.id == st.id && c.wear == st.wear && c.count < max).min_by_key(|c| c.count);
        return match best {
            Some(c) => {
                c.count += 1;
                true
            }
            None => false,
        };
    }
    crate::copper::insert(slots, one).empty()
}

impl Game {
    fn key_block(&self, p: [i32; 3]) -> (String, Block) {
        (crate::containers::key(p[0], p[1], p[2]), self.get(p[0], p[1], p[2]))
    }

    /// Tenta pôr um item no bloco `t` vindo do funil (`from_above`: o funil está em cima dele).
    fn feed(&mut self, t: [i32; 3], st: Stack, from_above: bool) -> bool {
        let (k, b) = self.key_block(t);
        if block::is_chest(b) {
            self.chest_for(t[0], t[1], t[2]);
            let n = container_size(b);
            return self.chests.get_mut(&k).map_or(false, |c| {
                let n = n.min(c.len());
                put_one(&mut c[..n], st, b == CRAFTER)
            });
        }
        if b == block::FURNACE || b == block::FURNACE_LIT {
            let f = self.furnaces.entry(k).or_default();
            let slot = if from_above { 0 } else { 1 };
            if slot == 1 && crate::items::fuel(st.id) <= 0 {
                return false;
            }
            let c = &mut f.inv[slot];
            if c.empty() {
                *c = Stack::new(st.id, 1, st.wear);
                return true;
            }
            if c.id == st.id && c.wear == st.wear && c.count < crate::items::max_stack(st.id) {
                c.count += 1;
                return true;
            }
        }
        false
    }

    /// Tira um item de cima do funil: baú/funil (o primeiro espaço com algo) ou a saída da fornalha.
    fn draw_from(&mut self, s: [i32; 3]) -> Option<Stack> {
        let (k, b) = self.key_block(s);
        if block::is_chest(b) && b != CRAFTER {
            self.chest_for(s[0], s[1], s[2]);
            let n = container_size(b);
            let c = self.chests.get_mut(&k)?;
            let slot = c.iter_mut().take(n).find(|c| !c.empty())?;
            let one = Stack::new(slot.id, 1, slot.wear);
            slot.count -= 1;
            if slot.count <= 0 {
                *slot = Stack::default();
            }
            return Some(one);
        }
        if b == block::FURNACE || b == block::FURNACE_LIT {
            let out = &mut self.furnaces.get_mut(&k)?.inv[2];
            if out.empty() {
                return None;
            }
            let one = Stack::new(out.id, 1, out.wear);
            out.count -= 1;
            if out.count <= 0 {
                *out = Stack::default();
            }
            return Some(one);
        }
        None
    }

    /// Devolve um item a um recipiente (quando o destino não aceitou).
    fn give_back(&mut self, k: &str, st: Stack) {
        if let Some(c) = self.chests.get_mut(k) {
            let _ = crate::copper::insert(c, st);
        }
    }

    /// Um passo de um funil: empurra 1, depois puxa 1 (ou recolhe os itens soltos em cima).
    fn hopper_step(&mut self, h: [i32; 3]) {
        let b = self.get(h[0], h[1], h[2]);
        let k = self.chest_for(h[0], h[1], h[2]);
        // empurra
        let (dx, dy, dz) = hopper_out(b);
        let t = [h[0] + dx, h[1] + dy, h[2] + dz];
        let first = self.chests.get(&k).and_then(|c| c.iter().take(HOPPER_SLOTS).position(|s| !s.empty()));
        if let Some(i) = first {
            let st = self.chests[&k][i];
            if self.feed(t, st, dy < 0) {
                let c = self.chests.get_mut(&k).unwrap();
                c[i].count -= 1;
                if c[i].count <= 0 {
                    c[i] = Stack::default();
                }
            }
        }
        // puxa de cima
        let room = |c: &Vec<Stack>, st: &Stack| c.iter().take(HOPPER_SLOTS).any(|s| s.empty() || (s.id == st.id && s.wear == st.wear && s.count < crate::items::max_stack(st.id)));
        let above = [h[0], h[1] + 1, h[2]];
        if block::is_chest(self.get(above[0], above[1], above[2])) || matches!(self.get(above[0], above[1], above[2]), block::FURNACE | block::FURNACE_LIT) {
            if let Some(st) = self.draw_from(above) {
                let fits = self.chests.get(&k).map_or(false, |c| room(c, &st));
                if fits {
                    let c = self.chests.get_mut(&k).unwrap();
                    let _ = crate::copper::insert(&mut c[..HOPPER_SLOTS], st);
                } else {
                    let (ka, _) = self.key_block(above);
                    if self.furnaces.contains_key(&ka) {
                        let out = &mut self.furnaces.get_mut(&ka).unwrap().inv[2];
                        if out.empty() { *out = st } else { out.count += 1 }
                    } else {
                        self.give_back(&ka, st);
                    }
                }
            }
            return;
        }
        // recolhe os itens soltos logo em cima
        if block::solid(self.get(above[0], above[1], above[2])) {
            return;
        }
        let mut gone = Vec::new();
        for i in 0..self.drops.len() {
            let d = &self.drops[i];
            let (x, y, z) = (d.body.x, d.body.y, d.body.z);
            if x < h[0] as f64 || x >= h[0] as f64 + 1.0 || z < h[2] as f64 || z >= h[2] as f64 + 1.0 || y < h[1] as f64 + 0.5 || y > h[1] as f64 + 2.0 {
                continue;
            }
            let st = d.st;
            let left = self.chests.get_mut(&k).map_or(st, |c| crate::copper::insert(&mut c[..HOPPER_SLOTS], st));
            if left.empty() {
                gone.push(self.drops[i].id);
            } else {
                self.drops[i].st = left;
            }
        }
        if !gone.is_empty() {
            self.drops.retain(|d| !gone.contains(&d.id));
            if let Some(n) = &self.net {
                for id in gone {
                    n.send(crate::net::Out::new(crate::net::DROP_GONE).i(id), None);
                }
            }
        }
    }

    /// Todos os funis dos pedaços carregados (só no anfitrião), a cada 0,4 s; com sinal de energia, travam.
    pub fn tick_hoppers(&mut self, dt: f64) {
        self.ex.hopper_timer += dt;
        if self.ex.hopper_timer < EVERY {
            return;
        }
        self.ex.hopper_timer = 0.0;
        let list: Vec<[i32; 3]> = self
            .chests
            .keys()
            .filter_map(|k| {
                let v: Vec<i32> = k.split(',').filter_map(|s| s.parse().ok()).collect();
                (v.len() == 3).then(|| [v[0], v[1], v[2]])
            })
            .filter(|p| self.loaded_at(p[0] as f64, p[2] as f64) && is_hopper(self.get(p[0], p[1], p[2])))
            .collect();
        for h in list {
            if !self.powered(h) {
                self.hopper_step(h);
            }
        }
    }

    /// Bancada automática recebeu um pulso: monta a receita da grade uma vez e solta o resultado pela frente.
    pub fn crafter_pulse(&mut self, p: [i32; 3]) {
        let k = self.chest_for(p[0], p[1], p[2]);
        let Some(c) = self.chests.get(&k) else { return };
        let grid: Vec<i32> = c.iter().take(CRAFTER_SLOTS).map(|s| if s.empty() { 0 } else { s.id }).collect();
        let at = [p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5];
        let Some(r) = crate::items::match_recipe(&grid, 3) else {
            self.sfx("clique", at, 0.4); // nada para montar
            return;
        };
        let out = Stack::new(r.out, r.count, 0);
        let c = self.chests.get_mut(&k).unwrap();
        for s in c.iter_mut().take(CRAFTER_SLOTS) {
            if !s.empty() {
                s.count -= 1;
                if s.count <= 0 {
                    *s = Stack::default();
                }
            }
        }
        let f = (self.rotation_at(p[0], p[1], p[2]) & 3) as usize;
        let front = [p[0] + DIR_X[f], p[1], p[2] + DIR_Z[f]];
        let fb = self.get(front[0], front[1], front[2]);
        let mut left = out;
        if block::is_chest(fb) && fb != CRAFTER {
            let kf = self.chest_for(front[0], front[1], front[2]);
            let n = container_size(fb);
            if let Some(cf) = self.chests.get_mut(&kf) {
                let n = n.min(cf.len());
                left = crate::copper::insert(&mut cf[..n], out);
            }
        }
        if !left.empty() {
            let pos = [at[0] + DIR_X[f] as f64 * 0.7, at[1] - 0.2, at[2] + DIR_Z[f] as f64 * 0.7];
            self.spawn_drop(left, pos, [DIR_X[f] as f64 * 2.0, 1.5, DIR_Z[f] as f64 * 2.0], 0.3);
        }
        self.sfx("colocar", at, 0.6);
    }

    /// Reação da bancada automática à energia (chamada pelo `energy::react`): só na subida do sinal.
    pub fn crafter_react(&mut self, p: [i32; 3], on: bool) {
        let rot = self.rotation_at(p[0], p[1], p[2]);
        let was = rot & WAS_ON != 0;
        if on != was {
            self.ex.energy.busy = true;
            self.set(p[0], p[1], p[2], CRAFTER, if on { rot | WAS_ON } else { rot & !WAS_ON });
            self.ex.energy.busy = false;
            if on {
                self.crafter_pulse(p);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn funil_e_bancada_automatica() {
        assert_eq!(hopper_out(HOPPER), (0, -1, 0));
        for f in 0..4 {
            let b = hopper_for(DIR_X[f], 0, DIR_Z[f]);
            assert_eq!(hopper_out(b), (DIR_X[f], 0, DIR_Z[f]));
            assert!(is_hopper(b) && block::is_chest(b) && block::solid(b));
        }
        assert_eq!(hopper_for(0, 1, 0), HOPPER);
        assert!(block::is_chest(CRAFTER) && container_size(CRAFTER) == 9 && container_size(block::CHEST) == 27);
        // a bancada automática só recebe onde já há o mesmo item
        let mut grid = vec![Stack::default(); 9];
        assert!(!put_one(&mut grid, Stack::new(8, 1, 0), true));
        grid[0] = Stack::new(8, 3, 0);
        grid[1] = Stack::new(8, 1, 0);
        assert!(put_one(&mut grid, Stack::new(8, 1, 0), true));
        assert_eq!((grid[0].count, grid[1].count), (3, 2), "enche o mais vazio");
        // e monta: 4 tábuas em 2x2 viram bancada comum
        let ids = [8, 8, 0, 8, 8, 0, 0, 0, 0];
        assert_eq!(crate::items::match_recipe(&ids, 3).map(|r| r.out), Some(20));
    }
}
