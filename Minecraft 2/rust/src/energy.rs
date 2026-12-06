//! Energia (Grande Atualização, fase 3): o pó de energia leva um sinal de 0 a 15 (guardado no byte de estado do
//! bloco, como a luz), as fontes (alavanca, botão, placa de pressão e tocha de energia) ligam o sinal e os
//! consumidores (lâmpada de cobre, portas, dinamite e a própria tocha, que inverte) reagem.
//!
//! Regras (mais simples que as do jogo de origem, mas com as mesmas ideias):
//! - fonte ligada: alimenta os 6 vizinhos; alavanca, botão e placa também "carregam forte" o bloco onde estão
//!   apoiados, e a tocha carrega forte o bloco de cima;
//! - bloco carregado forte alimenta o pó e os consumidores encostados; o pó aceso só carrega fraco o bloco de baixo,
//!   que alimenta os consumidores encostados mas não outro pó (assim o pó não se mantém aceso sozinho);
//! - o pó perde 1 de sinal por bloco, segue reto e sobe ou desce degraus;
//! - a tocha apaga quando o bloco onde está apoiada está carregado (forte ou fraco), com um atraso de 0,1 s;
//! - lâmpada de cobre troca de estado a cada pulso (subida do sinal); portas abrem com sinal e fecham sem ele;
//!   dinamite acende.
//!
//! Só o anfitrião calcula; os blocos mudados vão pela LAN como qualquer bloco. Uma mudança põe a posição numa
//! fila, e cada quadro atende no máximo `PER_FRAME` posições (circuitos grandes ou relógios não travam o jogo).
use std::collections::{HashMap, HashSet, VecDeque};

use crate::block::{self, Block, DIR_X, DIR_Z, K_DOOR};
use crate::Game;

pub const ORE: Block = 549;
pub const DUST: Block = 550;
pub const DUST_ON: Block = 551;
pub const LEVER: Block = 552;
pub const LEVER_ON: Block = 553;
pub const BUTTON: Block = 554;
pub const BUTTON_ON: Block = 555;
pub const PLATE: Block = 556;
pub const PLATE_ON: Block = 557;
pub const TORCH_ON: Block = 558;
pub const TORCH_OFF: Block = 559;
/// Item do pó de energia
pub const DUST_ITEM: i32 = 510;
const PER_FRAME: usize = 48;
/// Bit do byte de estado: "estava com sinal" (lâmpada de cobre e porta, para reagir só na mudança)
const WAS_ON: u8 = 0x40;
const SIDES: [(i32, i32, i32); 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];

/// O que a energia guarda entre os quadros.
#[derive(Default)]
pub struct Energy {
    pub queue: VecDeque<[i32; 3]>,
    queued: HashSet<[i32; 3]>,
    /// escrevendo blocos de energia: o `set` não põe na fila de novo
    pub busy: bool,
    /// botões apertados: segundos até soltar
    buttons: HashMap<[i32; 3], f64>,
    /// placas pisadas: segundos até soltar
    plates: HashMap<[i32; 3], f64>,
    /// tochas para trocar: segundos até trocar
    torches: HashMap<[i32; 3], f64>,
}

pub fn is_dust(b: Block) -> bool {
    b == DUST || b == DUST_ON
}

/// Fonte ligada?
pub fn source_on(b: Block) -> bool {
    matches!(b, LEVER_ON | BUTTON_ON | PLATE_ON | TORCH_ON | crate::abyss::SENSOR_ON)
}

/// Bloco que mexe com a energia (mudar ele, ou perto dele, pede recálculo).
pub fn relevant(b: Block) -> bool {
    (DUST..=TORCH_OFF).contains(&b) || b == crate::abyss::SENSOR || b == crate::abyss::SENSOR_ON
}

/// Braços do pó (+z, -x, -z, +x): pó vizinho no mesmo nível, um degrau abaixo (se não houver bloco no caminho)
/// ou um degrau acima (se não houver bloco em cima deste pó).
pub fn dust_links(at: impl Fn(i32, i32, i32) -> Block) -> [bool; 4] {
    let mut out = [false; 4];
    let roof = block::opaque_cube(at(0, 1, 0));
    for f in 0..4 {
        let (dx, dz) = (DIR_X[f], DIR_Z[f]);
        let side = at(dx, 0, dz);
        out[f] = relevant(side) || (!block::opaque_cube(side) && is_dust(at(dx, -1, dz))) || (!roof && is_dust(at(dx, 1, dz)));
    }
    out
}

/// Modelo de caixas das peças (o pó tem o seu, com os braços, em block_model::dust).
pub fn model(b: Block, v: &mut Vec<crate::block_model::MBox>) {
    use crate::block_model::energy_box as e;
    // tipos de cor: 0 apagado, 1 aceso, 2 meio aceso, 3 pedra, 4 pedra escura, 5 madeira
    match b {
        LEVER | LEVER_ON => {
            let on = b == LEVER_ON;
            v.push(e([5, 0, 4], [11, 2, 12], 3, false, [0, 0]));
            let lean = if on { [0, 4] } else { [0, -4] };
            v.push(e([7, 2, 7], [9, 10, 9], 5, false, lean));
            let z = if on { 11 } else { 3 };
            v.push(e([7, 10, z], [9, 12, z + 2], if on { 1 } else { 0 }, on, [0, 0]));
        }
        BUTTON | BUTTON_ON => v.push(e([5, 0, 5], [11, if b == BUTTON_ON { 1 } else { 2 }, 11], 4, false, [0, 0])),
        PLATE | PLATE_ON => {
            v.push(e([1, 0, 1], [15, 1, 15], if b == PLATE_ON { 4 } else { 3 }, false, [0, 0]));
            if b == PLATE_ON {
                v.push(e([6, 1, 6], [10, 2, 10], 1, true, [0, 0]));
            }
        }
        TORCH_ON | TORCH_OFF => {
            let on = b == TORCH_ON;
            v.push(e([7, 0, 7], [9, 9, 9], 5, false, [0, 0]));
            v.push(e([7, 9, 7], [9, 11, 9], if on { 1 } else { 0 }, on, [0, 0]));
            if on {
                v.push(e([7, 11, 7], [9, 12, 9], 2, true, [0, 0]));
            }
        }
        _ => {}
    }
}

fn add(p: [i32; 3], d: (i32, i32, i32)) -> [i32; 3] {
    [p[0] + d.0, p[1] + d.1, p[2] + d.2]
}

impl Game {
    fn at(&self, p: [i32; 3]) -> Block {
        self.get(p[0], p[1], p[2])
    }

    /// Põe a posição na fila de recálculo (chamado pelo `set` quando algo de energia muda ou está perto).
    pub fn energy_touch(&mut self, x: i32, y: i32, z: i32, old: Block, new: Block) {
        if self.ex.energy.busy || self.is_client() {
            return;
        }
        let near = relevant(old) || relevant(new) || SIDES.iter().any(|d| relevant(self.get(x + d.0, y + d.1, z + d.2)));
        if near {
            self.energy_queue([x, y, z]);
        }
    }

    fn energy_queue(&mut self, p: [i32; 3]) {
        if self.ex.energy.queued.insert(p) {
            self.ex.energy.queue.push_back(p);
        }
    }

    /// Escreve um bloco sem pôr na fila de novo.
    fn energy_set(&mut self, p: [i32; 3], b: Block, rot: u8) {
        self.ex.energy.busy = true;
        self.set(p[0], p[1], p[2], b, rot);
        self.ex.energy.busy = false;
    }

    /// Sinal do pó (0 se não for pó aceso).
    fn level(&self, p: [i32; 3]) -> u8 {
        if self.at(p) == DUST_ON { self.rotation_at(p[0], p[1], p[2]).max(1) } else { 0 }
    }

    /// Bloco sólido carregado forte: fonte apoiada em cima, ou tocha acesa embaixo.
    fn strong(&self, p: [i32; 3]) -> bool {
        block::opaque_cube(self.at(p)) && (matches!(self.at(add(p, (0, 1, 0))), LEVER_ON | BUTTON_ON | PLATE_ON) || self.at(add(p, (0, -1, 0))) == TORCH_ON)
    }

    /// Bloco sólido carregado fraco: pó aceso em cima.
    fn weak(&self, p: [i32; 3]) -> bool {
        block::opaque_cube(self.at(p)) && self.level(add(p, (0, 1, 0))) > 0
    }

    /// Um consumidor em `p` recebe sinal?
    pub fn powered(&self, p: [i32; 3]) -> bool {
        SIDES.iter().any(|&d| {
            let n = add(p, d);
            let b = self.at(n);
            // a tocha não alimenta o bloco em que está apoiada
            (source_on(b) && !(b == TORCH_ON && d == (0, 1, 0))) || self.level(n) > 0 || self.strong(n) || self.weak(n)
        })
    }

    /// Pó ligado a este (os mesmos braços do desenho).
    fn dust_next(&self, p: [i32; 3]) -> Vec<[i32; 3]> {
        let mut v = Vec::new();
        let roof = block::opaque_cube(self.at(add(p, (0, 1, 0))));
        for f in 0..4 {
            let side = add(p, (DIR_X[f], 0, DIR_Z[f]));
            if is_dust(self.at(side)) {
                v.push(side);
            } else {
                let down = add(side, (0, -1, 0));
                if !block::opaque_cube(self.at(side)) && is_dust(self.at(down)) {
                    v.push(down);
                }
                let up = add(side, (0, 1, 0));
                if !roof && is_dust(self.at(up)) {
                    v.push(up);
                }
            }
        }
        v
    }

    /// Recalcula um pedaço de pó ligado (até 1024 blocos) e diz quais consumidores olhar.
    fn recompute_dust(&mut self, start: [i32; 3], seen: &mut HashSet<[i32; 3]>, look: &mut Vec<[i32; 3]>) {
        let mut comp = vec![start];
        seen.insert(start);
        let mut i = 0;
        while i < comp.len() && comp.len() < 1024 {
            for n in self.dust_next(comp[i]) {
                if seen.insert(n) {
                    comp.push(n);
                }
            }
            i += 1;
        }
        // sementes: pó encostado numa fonte ligada ou num bloco carregado forte
        let mut lvl: HashMap<[i32; 3], u8> = HashMap::new();
        let mut q = VecDeque::new();
        for &d in &comp {
            let fed = SIDES.iter().any(|&s| {
                let n = add(d, s);
                let b = self.at(n);
                source_on(b) || self.strong(n)
            });
            if fed {
                lvl.insert(d, 15);
                q.push_back(d);
            }
        }
        while let Some(d) = q.pop_front() {
            let l = lvl[&d];
            if l <= 1 {
                continue;
            }
            for n in self.dust_next(d) {
                if lvl.get(&n).map_or(true, |&o| o < l - 1) && comp.contains(&n) {
                    lvl.insert(n, l - 1);
                    q.push_back(n);
                }
            }
        }
        for &d in &comp {
            let l = lvl.get(&d).copied().unwrap_or(0);
            let want = if l > 0 { DUST_ON } else { DUST };
            if self.at(d) != want || self.rotation_at(d[0], d[1], d[2]) != l {
                self.energy_set(d, want, l);
            }
            for s in SIDES {
                look.push(add(d, s));
                look.push(add(add(d, (0, -1, 0)), s));
            }
        }
    }

    /// Um consumidor olha se tem sinal e reage.
    fn react(&mut self, p: [i32; 3]) {
        let b = self.at(p);
        if let Some(other) = crate::copper::lamp_toggled(b) {
            let rot = self.rotation_at(p[0], p[1], p[2]);
            let on = self.powered(p);
            let was = rot & WAS_ON != 0;
            if on && !was {
                // a lâmpada de cobre troca de estado a cada pulso
                self.energy_set(p, other, rot | WAS_ON);
            } else if !on && was {
                self.energy_set(p, b, rot & !WAS_ON);
            }
            return;
        }
        let i = block::info(b);
        if i.kind == K_DOOR {
            let low = if i.half == 1 { add(p, (0, -1, 0)) } else { p };
            let lb = self.at(low);
            if block::info(lb).kind != K_DOOR {
                return;
            }
            let up = add(low, (0, 1, 0));
            let on = self.powered(low) || self.powered(up);
            let rot = self.rotation_at(low[0], low[1], low[2]);
            let was = rot & WAS_ON != 0;
            if on != was {
                let li = block::info(lb);
                let open = on as u8;
                let rot = if on { rot | WAS_ON } else { rot & !WAS_ON };
                self.energy_set(low, block::variant(K_DOOR, li.mat, li.face, open, 0), rot);
                if block::info(self.at(up)).kind == K_DOOR {
                    let ur = self.rotation_at(up[0], up[1], up[2]);
                    self.energy_set(up, block::variant(K_DOOR, li.mat, li.face, open, 1), ur);
                }
                if li.flag != open {
                    self.sfx("quebrar_madeira", [low[0] as f64 + 0.5, low[1] as f64 + 1.0, low[2] as f64 + 0.5], 0.5);
                }
            }
            return;
        }
        if b == crate::wind::ARROW_TRAP || b == crate::wind::WIND_TRAP {
            let on = self.powered(p);
            if let Some(rot) = self.trap_react(b, p, on) {
                self.energy_set(p, b, rot);
            }
            return;
        }
        if b == crate::automation::CRAFTER {
            let on = self.powered(p);
            self.crafter_react(p, on);
            return;
        }
        if b == crate::tools::TNT && self.powered(p) {
            if !self.primed.iter().any(|q| (q.0, q.1, q.2) == (p[0], p[1], p[2])) {
                self.prime(p[0], p[1], p[2], 3.0, true);
            }
            return;
        }
        if b == TORCH_ON || b == TORCH_OFF {
            let below = add(p, (0, -1, 0));
            let want = if self.strong(below) || self.weak(below) || self.powered_block(below) { TORCH_OFF } else { TORCH_ON };
            if want != b {
                self.ex.energy.torches.entry(p).or_insert(0.1);
            } else {
                self.ex.energy.torches.remove(&p);
            }
        }
    }

    /// Bloco sólido alimentado por pó encostado ao lado (para a tocha em cima dele apagar).
    fn powered_block(&self, p: [i32; 3]) -> bool {
        block::opaque_cube(self.at(p)) && [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)].iter().any(|&d| self.level(add(p, d)) > 0)
    }

    /// Atende uma posição da fila: recalcula o pó perto e os consumidores em volta.
    fn energy_update(&mut self, p: [i32; 3]) {
        let mut seen = HashSet::new();
        let mut look = Vec::new();
        for dx in -2..=2 {
            for dy in -2..=2 {
                for dz in -2..=2 {
                    let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                    if (dx as i32).abs() + (dy as i32).abs() + (dz as i32).abs() <= 3 {
                        look.push(q);
                    }
                    if is_dust(self.at(q)) && !seen.contains(&q) {
                        self.recompute_dust(q, &mut seen, &mut look);
                    }
                }
            }
        }
        let mut done = HashSet::new();
        for q in look {
            if done.insert(q) {
                self.react(q);
            }
        }
    }

    /// Botão direito: alavanca liga e desliga, botão aperta por 1 segundo. Retorna true se usou o clique.
    pub fn use_energy(&mut self, b: Block, x: i32, y: i32, z: i32) -> bool {
        let at = [x as f64 + 0.5, y as f64 + 0.3, z as f64 + 0.5];
        match b {
            LEVER | LEVER_ON => {
                self.set(x, y, z, if b == LEVER { LEVER_ON } else { LEVER }, 0);
                self.sfx("clique", at, 0.7);
                true
            }
            BUTTON | BUTTON_ON => {
                if b == BUTTON {
                    self.set(x, y, z, BUTTON_ON, 0);
                    self.sfx("clique", at, 0.7);
                }
                if !self.is_client() {
                    self.ex.energy.buttons.insert([x, y, z], 1.0);
                }
                true
            }
            _ => false,
        }
    }

    /// A cada quadro (só no anfitrião): botões e placas que soltam, tochas que trocam e a fila.
    pub fn tick_energy(&mut self, dt: f64) {
        // placas: quem está em cima (jogador e criaturas) segura a placa por meio segundo
        let mut feet = vec![[self.player.x, self.player.y, self.player.z]];
        feet.extend(self.mobs.iter().map(|m| [m.body.x, m.body.y, m.body.z]));
        for f in feet {
            let p = [f[0].floor() as i32, (f[1] + 0.05).floor() as i32, f[2].floor() as i32];
            let b = self.at(p);
            if b == PLATE || b == PLATE_ON {
                if b == PLATE {
                    self.set(p[0], p[1], p[2], PLATE_ON, 0);
                    self.sfx("clique", [f[0], f[1], f[2]], 0.5);
                }
                self.ex.energy.plates.insert(p, 0.5);
            }
        }
        for (map, off, on) in [(0, PLATE, PLATE_ON), (1, BUTTON, BUTTON_ON)] {
            let m = if map == 0 { &mut self.ex.energy.plates } else { &mut self.ex.energy.buttons };
            let mut free = Vec::new();
            m.retain(|p, t| {
                *t -= dt;
                if *t <= 0.0 {
                    free.push(*p);
                }
                *t > 0.0
            });
            for p in free {
                if self.at(p) == on {
                    self.set(p[0], p[1], p[2], off, 0);
                    self.sfx("clique", [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5], 0.4);
                }
            }
        }
        let mut flip = Vec::new();
        self.ex.energy.torches.retain(|p, t| {
            *t -= dt;
            if *t <= 0.0 {
                flip.push(*p);
            }
            *t > 0.0
        });
        for p in flip {
            match self.at(p) {
                TORCH_ON => self.set(p[0], p[1], p[2], TORCH_OFF, 0),
                TORCH_OFF => self.set(p[0], p[1], p[2], TORCH_ON, 0),
                _ => {}
            }
        }
        for _ in 0..PER_FRAME {
            let Some(p) = self.ex.energy.queue.pop_front() else { break };
            self.ex.energy.queued.remove(&p);
            self.energy_update(p);
        }
    }

    /// Botão aceso esquecido (o mundo foi salvo com ele apertado): o sorteio de blocos solta.
    pub fn energy_random_tick(&mut self, b: Block, x: i32, y: i32, z: i32) {
        let p = [x, y, z];
        if (b == BUTTON_ON && !self.ex.energy.buttons.contains_key(&p)) || (b == PLATE_ON && !self.ex.energy.plates.contains_key(&p)) {
            self.set(x, y, z, if b == BUTTON_ON { BUTTON } else { PLATE }, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pecas_de_energia_na_tabela() {
        for b in ORE..=TORCH_OFF {
            assert!(!block::info(b).name.is_empty(), "bloco {b}");
        }
        assert!(relevant(DUST) && relevant(TORCH_OFF) && !relevant(ORE) && !relevant(block::STONE));
        assert_eq!(block::block_of_item(DUST_ITEM), DUST);
        let mut v = Vec::new();
        model(LEVER_ON, &mut v);
        assert_eq!(v.len(), 3);
        let only_z = dust_links(|dx, _dy, dz| if (dx, dz) == (0, 1) { DUST } else { block::AIR });
        assert_eq!(only_z, [true, false, false, false]);
    }
}
