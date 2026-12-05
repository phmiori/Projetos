//! Sacola e estante com nichos (Grande Atualização, fase 4, parte 2).
//!
//! Sacola: um item que guarda até 64 itens de tipos diferentes (um item que empilha até 16 vale 4, uma ferramenta
//! vale 64), em 9 espaços. O conteúdo fica no mesmo mapa dos baús, numa posição que não existe no mundo
//! (`x = número da sacola, y = BUNDLE_Y, z = 0`), então é gravado no meta.properties como um baú ("bau.N,-1000,0")
//! e, na LAN, o amigo abre e devolve pelas mesmas mensagens do baú. O número da sacola fica no desgaste do item;
//! a sacola nova (desgaste 0) ganha um número sorteado quando é aberta pela primeira vez.
//!
//! Estante com nichos: 6 nichos na frente (2 fileiras de 3), cada um com um livro ou vazio. Quais estão cheios fica
//! no byte de estado do bloco (bits 2..7; os bits 0..1 são a direção da frente). Os livros são caixas desenhadas
//! por cima do bloco (`books`).
use crate::block::{self, Block, DIR_X, DIR_Z};
use crate::block_model::MBox;
use crate::containers::{key, Open};
use crate::inventory::Stack;
use crate::Game;

pub const BUNDLE: i32 = 536;
pub const BOOK: i32 = 538;
pub const SHELF: Block = 580;
pub const BUNDLE_Y: i32 = -1000;
pub const BUNDLE_SLOTS: usize = 9;
pub const CAPACITY: i32 = 64;

/// Quanto um item pesa na sacola (64 dividido pela pilha máxima).
pub fn weight(id: i32) -> i32 {
    (CAPACITY / crate::items::max_stack(id).max(1)).max(1)
}

/// Quanto a sacola já tem (de 0 a 64).
pub fn load(slots: &[Stack]) -> i32 {
    slots.iter().take(BUNDLE_SLOTS).filter(|s| !s.empty()).map(|s| s.count * weight(s.id)).sum()
}

/// Quantos itens deste tipo ainda cabem.
pub fn room(slots: &[Stack], id: i32) -> i32 {
    if id == BUNDLE {
        return 0; // sacola dentro de sacola, não
    }
    ((CAPACITY - load(slots)) / weight(id)).max(0)
}

pub fn bundle_key(n: i32) -> String {
    key(n, BUNDLE_Y, 0)
}

/// O número da sacola, se a chave do mapa dos baús for de uma sacola.
pub fn bundle_of_key(k: &str) -> Option<i32> {
    let v: Vec<i32> = k.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    (v.len() == 3 && v[1] == BUNDLE_Y).then(|| v[0])
}

/// Põe até `n` itens da pilha na sacola (primeiro nas pilhas iguais, depois nos espaços vazios). Devolve o que
/// não coube.
pub fn put(slots: &mut [Stack], st: Stack) -> i32 {
    let n = st.count.min(room(slots, st.id));
    let left = crate::inventory::add_to(&mut slots[..BUNDLE_SLOTS], st.id, n, st.wear);
    st.count - n + left
}

/// Nicho da estante (0..5: em cima da esquerda para a direita, depois embaixo) no ponto (`mx` de 0 a 16 na largura
/// da frente, `y` de 0 a 1 na altura).
pub fn niche(mx: f64, y: f64) -> usize {
    let col = ((mx / 16.0 * 3.0) as usize).min(2);
    let row = if y >= 0.5 { 0 } else { 1 };
    row * 3 + col
}

/// O nicho no ponto `p` (de 0 a 1 dentro do bloco) da frente de uma estante com este byte de estado: volta o ponto
/// para o modelo (frente em +z), ao contrário do `turn`.
pub fn niche_at(rot: u8, p: [f64; 3]) -> usize {
    let (wx, wz) = (p[0] * 16.0, p[2] * 16.0);
    let mx = match rot & 3 {
        0 => wx,
        1 => wz,
        2 => 16.0 - wx,
        _ => 16.0 - wz,
    };
    niche(mx, p[1])
}

pub fn has_book(rot: u8, i: usize) -> bool {
    rot & (4 << i) != 0
}

pub fn books_in(rot: u8) -> i32 {
    (rot >> 2).count_ones() as i32
}

/// Os livros da estante: em cada nicho cheio, três lombadas de cores e alturas diferentes saindo um pouco da frente.
pub fn books(rot: u8) -> Vec<MBox> {
    let mut v = Vec::new();
    for i in 0..6 {
        if !has_book(rot, i) {
            continue;
        }
        let (x0, y0) = ((i % 3) as i32 * 5 + 1, if i < 3 { 9 } else { 1 });
        let spines = [(0, 1, 5), (1, 3, 6), (3, 4, 4)];
        for (k, (a, b, h)) in spines.iter().enumerate() {
            let sw = crate::block_model::BOOK_COLORS[(i * 3 + k) % 4];
            let b = MBox { lo: [x0 + a, y0, 14], hi: [x0 + b, y0 + h, 17], sw, glow: false, lean: [0, 0] };
            v.push(crate::block_model::turn(b, rot & 3));
        }
    }
    v
}

impl Game {
    /// A sacola está aberta na tela?
    pub fn bundle_open(&self) -> bool {
        matches!(&self.open, Some(Open::Chest(k)) if bundle_of_key(k).is_some())
    }

    /// Botão direito com a sacola na mão: abre a tela dela.
    pub fn use_bundle(&mut self) -> bool {
        let st = self.inv.s[self.slot];
        if st.id != BUNDLE {
            return false;
        }
        let mut n = st.wear;
        if n <= 0 {
            n = 1 + (self.rng.next() * 1.0e9) as i32;
            self.inv.s[self.slot].wear = n;
        }
        self.open_container(n, BUNDLE_Y, 0, block::CHEST);
        true
    }

    /// Clique num espaço da sacola aberta, com o cursor: pegar (direito pega a metade) ou guardar (direito guarda 1),
    /// sem passar de 64.
    pub fn bundle_click(&mut self, i: usize, right: bool) {
        let Some(Open::Chest(k)) = self.open.clone() else { return };
        let Some(slots) = self.chests.get_mut(&k) else { return };
        let (st, cur) = (slots[i], self.cursor);
        if cur.empty() {
            if !st.empty() {
                let n = if right { (st.count + 1) / 2 } else { st.count };
                self.cursor = Stack::new(st.id, n, st.wear);
                slots[i] = Stack::new(st.id, st.count - n, st.wear);
            }
            return;
        }
        if !st.empty() && (st.id != cur.id || st.wear != cur.wear) {
            return;
        }
        let here = crate::items::max_stack(cur.id) - st.count.max(0);
        let n = (if right { 1 } else { cur.count }).min(room(slots, cur.id)).min(here);
        if n <= 0 {
            self.notice(if cur.id == BUNDLE { "Uma sacola não cabe dentro de outra".into() } else { "A sacola está cheia".into() });
            return;
        }
        slots[i] = Stack::new(cur.id, st.count.max(0) + n, cur.wear);
        self.cursor = Stack::new(cur.id, cur.count - n, cur.wear);
    }

    /// Botão direito na frente da estante: tira o livro do nicho, ou guarda o livro da mão no nicho vazio.
    /// `prev` é a célula de onde se mirou; o resto (outros lados, nada na mão) segue o clique normal.
    pub fn use_shelf(&mut self, x: i32, y: i32, z: i32, prev: [i32; 3], t: f64) -> bool {
        let rot = self.rotation_at(x, y, z);
        let f = (rot & 3) as usize;
        if prev[1] != y || prev[0] - x != DIR_X[f] || prev[2] - z != DIR_Z[f] {
            return false;
        }
        let (e, d) = (self.eye(), self.forward());
        let p = [e[0] as f64 + d[0] as f64 * t - x as f64, e[1] as f64 + d[1] as f64 * t - y as f64, e[2] as f64 + d[2] as f64 * t - z as f64];
        let i = niche_at(rot, p);
        let c = [x as f64 + 0.5 + DIR_X[f] as f64 * 0.6, y as f64 + 0.5, z as f64 + 0.5 + DIR_Z[f] as f64 * 0.6];
        if has_book(rot, i) {
            self.set(x, y, z, SHELF, rot & !(4 << i));
            if !self.creative {
                let left = self.inv.add(BOOK, 1, 0);
                if left > 0 {
                    self.spawn_drop(Stack::new(BOOK, 1, 0), c, [0.0, 2.0, 0.0], 0.5);
                }
            }
            self.sfx("quebrar_madeira", c, 0.4);
            return true;
        }
        if self.inv.s[self.slot].id == BOOK {
            self.set(x, y, z, SHELF, rot | (4 << i));
            if !self.creative {
                self.inv.take_one(self.slot);
            }
            self.sfx("colocar", c, 0.6);
            return true;
        }
        false
    }

    /// A estante saiu do lugar (`rot` = o byte de estado que ela tinha): os livros caem no chão.
    pub fn spill_shelf(&mut self, x: i32, y: i32, z: i32, rot: u8) {
        if self.is_client() {
            return; // quem espalha é o anfitrião
        }
        for _ in 0..books_in(rot) {
            self.drop_at_block(BOOK, x, y, z);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sacola_guarda_ate_64_de_tipos_diferentes() {
        let mut s = vec![Stack::default(); crate::containers::CHEST_SIZE];
        assert_eq!(put(&mut s, Stack::new(4, 40, 0)), 0);
        assert_eq!(put(&mut s, Stack::new(8, 30, 0)), 6, "só cabem mais 24");
        assert_eq!(load(&s), 64);
        assert_eq!(room(&s, 4), 0);
        let mut s = vec![Stack::default(); crate::containers::CHEST_SIZE];
        assert_eq!(weight(crate::archaeology::BRUSH), 64, "ferramenta ocupa a sacola toda");
        assert_eq!(put(&mut s, Stack::new(crate::archaeology::BRUSH, 1, 3)), 0);
        assert_eq!(put(&mut s, Stack::new(4, 1, 0)), 1);
        let mut s = vec![Stack::default(); crate::containers::CHEST_SIZE];
        assert_eq!(put(&mut s, Stack::new(BUNDLE, 1, 7)), 1, "sacola não entra em sacola");
        assert_eq!(bundle_of_key(&bundle_key(12345)), Some(12345));
        assert_eq!(bundle_of_key("1,2,3"), None);
        assert_eq!(crate::items::max_stack(BUNDLE), 1);
    }

    #[test]
    fn estante_tem_seis_nichos() {
        assert_eq!(niche(1.0, 0.9), 0);
        assert_eq!(niche(8.0, 0.9), 1);
        assert_eq!(niche(15.9, 0.1), 5);
        let rot = 2 | (4 << 0) | (4 << 5);
        assert!(has_book(rot, 0) && has_book(rot, 5) && !has_book(rot, 3));
        assert_eq!(books_in(rot), 2);
        assert_eq!(books(rot).len(), 6);
        assert!(block::info(SHELF).rotatable);
        // clicar onde o livro é desenhado acha o mesmo nicho, nas 4 direções
        for f in 0..4u8 {
            for i in 0..6 {
                let b = &books(f | (4 << i))[1];
                let c = [(b.lo[0] + b.hi[0]) as f64 / 32.0, (b.lo[1] + b.hi[1]) as f64 / 32.0, (b.lo[2] + b.hi[2]) as f64 / 32.0];
                assert_eq!(niche_at(f, c), i, "direção {f}, nicho {i}");
            }
        }
        assert_eq!(crate::items::match_recipe(&[537, 537, 537, 240, 0, 0, 0, 0, 0], 3).map(|r| r.out), Some(BOOK));
    }
}
