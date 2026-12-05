//! Salões de Cobre (Grande Atualização, fase 5, parte 1): ruína subterrânea de tufo e cobre, com geradores de
//! desafio e cofres.
//!
//! A estrutura sai da semente (só nos mundos da Grande Atualização): uma região de 160 x 160 blocos pode ter um
//! salão central (15 x 15, 7 de altura) e de 2 a 4 salas laterais ligadas a ele por corredores, 30 blocos abaixo
//! do nível do mar. Uma escadaria de cobre sobe de uma das salas até a superfície. Cada pedaço desenha a sua parte
//! (como as vilas), então não depende dos vizinhos.
//!
//! Gerador de desafio: quando um jogador (este ou um amigo da LAN, na sobrevivência) chega perto, ele acorda e solta
//! uma onda de monstros, poucos de cada vez; a onda cresce com o número de jogadores por perto. Vencida a onda, ele
//! solta uma chave do desafio para cada jogador que lutou e descansa 20 minutos. Quem decide tudo é o anfitrião.
//!
//! Cofre: abre com a chave e solta itens raros, uma vez para cada jogador (a lista de quem já abriu fica no
//! meta.properties, "cofre.x,y,z").
use crate::block::{self, Block, AIR, DIR_X, DIR_Z, K_STAIR};
use crate::copper;
use crate::inventory::Stack;
use crate::mob;
use crate::noise::{hash, hash3};
use crate::survival::Rng;
use crate::world::{idx, Chunk, Generator, SY};
use crate::Game;
use std::collections::HashMap;

pub const TUFF: Block = 581;
pub const POLISHED: Block = 582;
pub const BRICKS: Block = 583;
pub const CHISELED: Block = 584;
pub const SPAWNER: Block = 585;
pub const SPAWNER_ON: Block = 586;
pub const SPAWNER_DONE: Block = 587;
pub const VAULT: Block = 588;
pub const KEY: i32 = 540;

/// Lado da região (em blocos) que pode ter um salão.
const REGION: i32 = 160;
/// Até onde um salão (com a escadaria) chega a partir do centro.
const REACH: i32 = 124;
/// Distância do centro do salão ao centro das salas laterais.
const SIDE: i32 = 22;
/// Primeira coluna da escadaria (a parede do fundo da sala lateral).
const STAIR_T: i32 = SIDE + 6;
const MAX_STEPS: i32 = 90;
/// Quanto o gerador descansa depois de uma onda vencida (segundos).
pub const COOLDOWN: f64 = 1200.0;
/// Distância em que o gerador acorda e em que conta os jogadores da onda.
const WAKE: f64 = 9.0;
const NEAR: f64 = 20.0;

#[derive(Clone, Debug)]
pub struct Hall {
    /// centro do chão do salão central (y = altura dos pés)
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// quais salas laterais existem (0 +z, 1 -x, 2 -z, 3 +x) e quais têm cofre
    pub sides: [bool; 4],
    pub vaults: [bool; 4],
    /// a escadaria: de qual sala sai e quantos degraus tem
    pub stair: (usize, i32),
    seed: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Center,
    Side,
    Corridor,
    /// um degrau da escadaria
    Stair,
}

/// Uma caixa de ar (os limites são o ar; as paredes ficam em volta).
#[derive(Clone, Copy)]
struct Room {
    lo: [i32; 3],
    hi: [i32; 3],
    kind: Kind,
}

impl Hall {
    /// Ponto a `t` blocos do centro na direção `d` e `l` blocos para o lado.
    fn at(&self, d: usize, t: i32, l: i32) -> (i32, i32) {
        (self.x + DIR_X[d] * t + DIR_Z[d] * l, self.z + DIR_Z[d] * t - DIR_X[d] * l)
    }

    fn seg(&self, d: usize, t0: i32, t1: i32, l: i32, y0: i32, y1: i32, kind: Kind) -> Room {
        let (a, b) = (self.at(d, t0, -l), self.at(d, t1, l));
        Room { lo: [a.0.min(b.0), y0, a.1.min(b.1)], hi: [a.0.max(b.0), y1, a.1.max(b.1)], kind }
    }

    fn rooms(&self) -> Vec<Room> {
        let y = self.y;
        let mut v = vec![Room { lo: [self.x - 7, y, self.z - 7], hi: [self.x + 7, y + 6, self.z + 7], kind: Kind::Center }];
        for d in (0..4).filter(|&d| self.sides[d]) {
            v.push(self.seg(d, SIDE - 5, SIDE + 5, 5, y, y + 4, Kind::Side));
            v.push(self.seg(d, 8, SIDE - 6, 1, y, y + 3, Kind::Corridor));
        }
        let (d, n) = self.stair;
        for i in 0..=n {
            v.push(self.seg(d, STAIR_T + i, STAIR_T + i, 1, y + i + 1, y + i + 4, Kind::Stair));
        }
        v
    }

    /// Onde ficam os geradores (o do meio e um por sala).
    pub fn spawners(&self) -> Vec<[i32; 3]> {
        let mut v = vec![[self.x, self.y, self.z]];
        for d in (0..4).filter(|&d| self.sides[d]) {
            let (x, z) = self.at(d, SIDE, 0);
            v.push([x, self.y, z]);
        }
        v
    }

    /// Os cofres: posição e para que lado a frente olha.
    pub fn vault_spots(&self) -> Vec<([i32; 3], u8)> {
        let mut v = vec![([self.x - 3, self.y, self.z - 7], 0), ([self.x + 3, self.y, self.z - 7], 0)];
        for d in (0..4).filter(|&d| self.sides[d] && self.vaults[d]) {
            let (x, z) = self.at(d, SIDE + 5, 3);
            v.push(([x, self.y, z], ((d + 2) % 4) as u8));
        }
        v
    }

    /// As armadilhas dos corredores: o lançador (na parede, de frente para o corredor), a placa de pressão ao lado
    /// dele no chão, qual lançador (flechas ou vento) e o byte de estado (a frente).
    pub fn traps(&self) -> Vec<([i32; 3], [i32; 3], Block, u8)> {
        let mut v = Vec::new();
        for d in (0..4).filter(|&d| self.sides[d]) {
            let r = |k: i32| hash(self.x + d as i32, self.z + k, self.seed.wrapping_add(500));
            if r(0) >= 0.75 {
                continue;
            }
            let t = 9 + (r(1) * 6.0) as i32;
            let l = if r(2) < 0.5 { 1 } else { -1 };
            let (px, pz) = self.at(d, t, l);
            let (wx, wz) = self.at(d, t, 2 * l);
            // o lado +l é a direção (d + 3) % 4; o lançador olha para dentro
            let rot = if l > 0 { (d + 1) % 4 } else { (d + 3) % 4 } as u8;
            let trap = if r(3) < 0.6 { crate::wind::ARROW_TRAP } else { crate::wind::WIND_TRAP };
            v.push(([wx, self.y, wz], [px, self.y, pz], trap, rot));
        }
        v
    }

    fn bounds(&self) -> (i32, i32, i32, i32) {
        let r = SIDE + 7 + if self.sides.iter().any(|&s| s) { self.stair.1 + 2 } else { 0 };
        (self.x - r, self.z - r, self.x + r, self.z + r)
    }
}

/// Estágio de cobre para a ruína: quase tudo envelhecido.
fn aged(v: f64) -> usize {
    [1, 1, 2, 2, 3, 0][((v * 6.0) as usize).min(5)]
}

impl Generator {
    /// O salão desta região, se houver (só nos mundos da Grande Atualização).
    pub fn hall(&self, rx: i32, rz: i32) -> Option<Hall> {
        let sd = |k: i32| self.seed.wrapping_add(k);
        if !self.climate || hash(rx, rz, sd(410)) >= 0.4 {
            return None;
        }
        let x = rx * REGION + 32 + (hash(rx, rz, sd(411)) * 96.0) as i32;
        let z = rz * REGION + 32 + (hash(rx, rz, sd(412)) * 96.0) as i32;
        let y = self.sea() - 30;
        if y < 12 || self.height_at(x, z) - 1 < y + 16 {
            return None;
        }
        let mut sides = [false; 4];
        let mut vaults = [false; 4];
        for d in 0..4 {
            sides[d] = hash(rx * 4 + d as i32, rz, sd(413)) < 0.8;
            vaults[d] = hash(rx * 4 + d as i32, rz, sd(414)) < 0.5;
        }
        if sides.iter().filter(|&&s| s).count() < 2 {
            let d = (hash(rx, rz, sd(416)) * 2.0) as usize;
            (sides[d], sides[d + 2]) = (true, true);
        }
        // a escadaria sai da primeira sala (a partir de uma sorteada) que chega a um chão seco
        let start = (hash(rx, rz, sd(415)) * 4.0) as usize;
        let mut stair = None;
        for k in 0..4 {
            let d = (start + k) % 4;
            if !sides[d] {
                continue;
            }
            for i in 0..MAX_STEPS {
                let h = Hall { x, y, z, sides, vaults, stair: (d, 0), seed: 0 };
                let (cx, cz) = h.at(d, STAIR_T + i, 0);
                let ground = self.height_at(cx, cz) - 1;
                if y + i >= ground {
                    if ground > self.sea() {
                        stair = Some((d, i));
                    }
                    break;
                }
            }
            if stair.is_some() {
                break;
            }
        }
        Some(Hall { x, y, z, sides, vaults, stair: stair?, seed: sd(417).wrapping_add(rx * 7919 + rz * 104729) })
    }

    /// Os salões que podem alcançar o quadrado de blocos dado.
    pub fn halls_near(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Hall> {
        if !self.climate {
            return Vec::new();
        }
        let mut out = Vec::new();
        for rx in (x0 - REACH).div_euclid(REGION)..=(x1 + REACH).div_euclid(REGION) {
            for rz in (z0 - REACH).div_euclid(REGION)..=(z1 + REACH).div_euclid(REGION) {
                if let Some(h) = self.hall(rx, rz) {
                    let b = h.bounds();
                    if b.2 >= x0 && b.0 <= x1 && b.3 >= z0 && b.1 <= z1 {
                        out.push(h);
                    }
                }
            }
        }
        out
    }

    /// Desenha no pedaço a parte dos salões que cai nele.
    pub fn build_halls(&self, c: &mut Chunk) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        for h in self.halls_near(x0, z0, x0 + 15, z0 + 15) {
            self.build_hall(c, &h);
        }
    }

    fn build_hall(&self, c: &mut Chunk, h: &Hall) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        let inside = |x: i32, z: i32| x >= x0 && x < x0 + 16 && z >= z0 && z < z0 + 16;
        let put = |c: &mut Chunk, x: i32, y: i32, z: i32, b: Block, rot: u8| {
            if inside(x, z) && (1..SY).contains(&y) {
                let i = idx(x - x0, y, z - z0);
                c.blocks[i] = b;
                if rot != 0 {
                    c.rot.insert(i as u16, rot);
                } else {
                    c.rot.remove(&(i as u16));
                }
            }
        };
        let rooms = h.rooms();
        let s = h.seed;
        // 1) as paredes, o chão e o teto de tudo (a escadaria só embaixo da terra)
        for r in &rooms {
            for x in r.lo[0] - 1..=r.hi[0] + 1 {
                for z in r.lo[2] - 1..=r.hi[2] + 1 {
                    if !inside(x, z) {
                        continue;
                    }
                    let surface = if r.kind == Kind::Stair { self.height_at(x, z) } else { i32::MAX };
                    for y in r.lo[1] - 1..=r.hi[1] + 1 {
                        if y >= surface {
                            continue;
                        }
                        let (b, rot) = shell(r, x, y, z, h, s);
                        put(c, x, y, z, b, rot);
                    }
                }
            }
        }
        // 2) o ar de dentro
        for r in &rooms {
            for x in r.lo[0]..=r.hi[0] {
                for z in r.lo[2]..=r.hi[2] {
                    for y in r.lo[1]..=r.hi[1] {
                        put(c, x, y, z, AIR, 0);
                    }
                }
            }
        }
        // 3) o que fica dentro: geradores, cofres, lâmpadas, colunas, vasos e os degraus
        let lamp = |v: f64| copper::LAMP_ON[if v < 0.6 { 0 } else { 1 }];
        let y = h.y;
        for sp in h.spawners() {
            put(c, sp[0], y, sp[2], SPAWNER, 0);
            put(c, sp[0], y - 1, sp[2], CHISELED, 0);
            // lâmpadas no chão, nos cantos da placa de cobre em volta do gerador
            for (dx, dz) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                put(c, sp[0] + dx, y - 1, sp[2] + dz, copper::LAMP_ON[0], copper::WAXED);
            }
        }
        for (v, f) in h.vault_spots() {
            put(c, v[0], v[1], v[2], VAULT, f);
            put(c, v[0], v[1] - 1, v[2], CHISELED, 0);
        }
        for (dx, dz) in [(-4, -4), (-4, 4), (4, -4), (4, 4)] {
            put(c, h.x + dx, y + 7, h.z + dz, lamp(hash(dx, dz, s)), copper::WAXED);
        }
        for (dx, dz) in [(-6, -6), (-6, 6), (6, -6), (6, 6)] {
            for k in 0..7 {
                let b = if k == 0 || k == 6 { CHISELED } else { copper::CUT[aged(hash3(dx, k, dz, s))] };
                put(c, h.x + dx, y + k, h.z + dz, b, if b == CHISELED { 0 } else { copper::WAXED });
            }
        }
        for d in (0..4).filter(|&d| h.sides[d]) {
            for (a, b) in [(-3, -3), (-3, 3), (3, -3), (3, 3)] {
                let (x, z) = h.at(d, SIDE + a, b);
                put(c, x, y + 5, z, lamp(hash(x, z, s)), copper::WAXED);
            }
            let (x, z) = h.at(d, 12, 0);
            put(c, x, y + 4, z, lamp(hash(x, z, s)), copper::WAXED);
            // vasos nos cantos de perto do corredor
            for l in [-4, 4] {
                let (x, z) = h.at(d, SIDE - 4, l);
                if hash(x, z, s + 1) < 0.6 {
                    put(c, x, y, z, crate::archaeology::POT + (hash(x, z, s + 2) * 6.0) as Block, 0);
                }
            }
        }
        for (p, plate, trap, rot) in h.traps() {
            put(c, plate[0], plate[1], plate[2], crate::energy::PLATE, 0);
            put(c, p[0], p[1], p[2], trap, rot);
        }
        let (d, n) = h.stair;
        for i in 0..=n {
            let stage = aged(hash(i, d as i32, s + 3));
            let step = block::variant(K_STAIR, copper::CUT_MAT + stage as u8, d as u8, 0, 0);
            for l in -1..=1 {
                let (x, z) = h.at(d, STAIR_T + i, l);
                put(c, x, y + i, z, step, copper::WAXED);
            }
            if i % 6 == 3 {
                let (x, z) = h.at(d, STAIR_T + i, 2);
                if y + i + 3 < self.height_at(x, z) - 1 {
                    put(c, x, y + i + 3, z, lamp(hash(x, z, s)), copper::WAXED);
                }
            }
        }
    }
}

/// O bloco da casca (parede, chão ou teto) de uma caixa no ponto dado.
fn shell(r: &Room, x: i32, y: i32, z: i32, h: &Hall, s: i32) -> (Block, u8) {
    let floor = y < r.lo[1];
    let ceil = y > r.hi[1];
    let (ex, ez) = (x < r.lo[0] || x > r.hi[0], z < r.lo[2] || z > r.hi[2]);
    let v = hash3(x, y, z, s);
    let cut = |v: f64| (copper::CUT[aged(v)], copper::WAXED);
    match r.kind {
        Kind::Center | Kind::Side => {
            if floor {
                // borda de tijolos, xadrez de tufo polido e cobre perto do gerador
                let (cx, cz) = if r.kind == Kind::Center { (h.x, h.z) } else { ((r.lo[0] + r.hi[0]) / 2, (r.lo[2] + r.hi[2]) / 2) };
                if (x - cx).abs() <= 1 && (z - cz).abs() <= 1 {
                    cut(v)
                } else if ex || ez || x == r.lo[0] || x == r.hi[0] || z == r.lo[2] || z == r.hi[2] {
                    (BRICKS, 0)
                } else {
                    (POLISHED, 0)
                }
            } else if ceil {
                if !ex && !ez && (x - h.x).rem_euclid(4) == 2 && (z - h.z).rem_euclid(4) == 2 {
                    // grades no teto, todas do mesmo estágio na sala
                    (copper::GRATE[aged(hash(r.lo[0], r.lo[2], s))], copper::WAXED)
                } else {
                    (TUFF, 0)
                }
            } else if ex && ez {
                (CHISELED, 0)
            } else if y == r.lo[1] + 3 {
                // faixa de cobre nas paredes, com uma lâmpada a cada 4 blocos
                if (x + z).rem_euclid(4) == 0 {
                    (copper::LAMP_ON[1], copper::WAXED)
                } else {
                    cut(v)
                }
            } else if y == r.lo[1] {
                (POLISHED, 0)
            } else {
                (BRICKS, 0)
            }
        }
        Kind::Corridor => {
            if floor {
                (BRICKS, 0)
            } else if ceil {
                (POLISHED, 0)
            } else if v < 0.15 {
                (TUFF, 0)
            } else {
                (BRICKS, 0)
            }
        }
        Kind::Stair => {
            if v < 0.25 {
                (TUFF, 0)
            } else {
                (BRICKS, 0)
            }
        }
    }
}

// ---------------------------------------------------------------------- gerador de desafio e cofre

/// Um gerador acordado (ou descansando).
#[derive(Clone, Default)]
pub struct Trial {
    /// monstros que ainda vão sair
    pub left: i32,
    /// os que já saíram e estão vivos
    pub ids: Vec<i32>,
    /// quem lutou (ganha uma chave cada)
    pub who: Vec<String>,
    /// segundos até o próximo monstro
    next: f64,
    /// segundos sem ninguém por perto (com 30, a onda desiste)
    away: f64,
    /// descansando: segundos até acordar de novo (0 = acordado)
    pub cd: f64,
}

#[derive(Default)]
pub struct Trials {
    pub map: HashMap<[i32; 3], Trial>,
    /// cofres: quem já abriu cada um
    pub vaults: HashMap<[i32; 3], Vec<String>>,
    scan: f64,
}

/// O monstro de cada gerador (sempre o mesmo, pela posição).
pub fn spawner_mob(p: [i32; 3]) -> usize {
    const KINDS: [usize; 6] = [mob::ZOMBIE, mob::SKELETON, mob::SPIDER, mob::BREEZE, mob::BOGGED, mob::BREEZE];
    KINDS[((hash3(p[0], p[1], p[2], 4242) * 6.0) as usize).min(5)]
}

/// Quantos monstros a onda tem, com `n` jogadores por perto.
pub fn wave_size(n: usize) -> i32 {
    (4 + 2 * (n.max(1) as i32 - 1)).min(12)
}

/// O que sai do cofre: de 3 a 5 coisas, sorteadas.
pub fn vault_loot(r: &mut Rng) -> Vec<Stack> {
    let table: [(i32, i32, i32, f64); 13] = [
        (296, 2, 5, 3.0),  // esmeralda
        (202, 2, 5, 3.0),  // lingote de ferro
        (203, 2, 4, 2.0),  // lingote de ouro
        (251, 6, 12, 2.0), // flechas
        (204, 1, 2, 1.2),  // diamante
        (317, 1, 3, 1.0),  // rubi
        (318, 1, 3, 1.0),  // safira
        (319, 1, 3, 1.0),  // ametista
        (314, 1, 2, 0.8),  // pérola do End
        (307, 2, 4, 1.0),  // cenoura dourada
        (crate::archaeology::TEMPLATE, 1, 1, 0.8),
        (crate::wind::CORE, 1, 1, 0.6), // núcleo pesado (para o Martelo de Queda)
        (crate::wind::CHARGE, 3, 6, 1.0),
    ];
    let total: f64 = table.iter().map(|t| t.3).sum();
    let n = 3 + (r.next() * 3.0) as usize;
    let mut out: Vec<Stack> = Vec::new();
    for _ in 0..n {
        let mut roll = r.next() * total;
        let t = table.iter().find(|t| {
            roll -= t.3;
            roll < 0.0
        });
        let (mut id, lo, hi, _) = *t.unwrap_or(&table[0]);
        if id == crate::archaeology::TEMPLATE {
            id += (r.next() * 3.0) as i32 % 3;
        }
        let count = lo + (r.next() * (hi - lo + 1) as f64) as i32;
        match out.iter_mut().find(|s| s.id == id) {
            Some(s) => s.count = (s.count + count).min(crate::items::max_stack(id)),
            None => out.push(Stack::new(id, count, 0)),
        }
    }
    out
}

impl Game {
    /// Os jogadores que contam para os geradores: este (na sobrevivência) e os amigos da LAN.
    fn trial_players(&self) -> Vec<(String, [f64; 3])> {
        let mut v = Vec::new();
        if !self.creative && self.health > 0.0 {
            v.push((self.player_name.clone(), [self.player.x, self.player.y, self.player.z]));
        }
        if let Some(n) = &self.net {
            if n.is_host() {
                for r in n.remotes.values().filter(|r| r.has_state) {
                    v.push((r.name.clone(), r.pos));
                }
            }
        }
        v
    }

    /// Geradores de desafio (só no anfitrião): acordam com alguém perto, soltam a onda, dão as chaves.
    pub fn tick_trials(&mut self, dt: f64) {
        if self.is_client() {
            return;
        }
        let players = self.trial_players();
        let dist = |p: &[f64; 3], s: [i32; 3]| ((p[0] - s[0] as f64 - 0.5).powi(2) + (p[2] - s[2] as f64 - 0.5).powi(2)).sqrt();
        // procura geradores perto dos jogadores
        self.ex.trials.scan -= dt;
        if self.ex.trials.scan <= 0.0 {
            self.ex.trials.scan = 0.5;
            for (_, p) in &players {
                let (px, py, pz) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
                for x in px - 9..=px + 9 {
                    for z in pz - 9..=pz + 9 {
                        for y in py - 4..=py + 4 {
                            let b = self.get(x, y, z);
                            if !matches!(b, SPAWNER | SPAWNER_ON | SPAWNER_DONE) {
                                continue;
                            }
                            let k = [x, y, z];
                            if b != SPAWNER {
                                if !self.ex.trials.map.contains_key(&k) {
                                    self.set(x, y, z, SPAWNER, 0); // o estado se perdeu (mundo fechado no meio da onda)
                                }
                                continue;
                            }
                            if dist(p, k) > WAKE || (p[1] - y as f64).abs() > 4.0 {
                                continue;
                            }
                            let who: Vec<String> = players.iter().filter(|q| dist(&q.1, k) <= NEAR).map(|q| q.0.clone()).collect();
                            let t = Trial { left: wave_size(who.len()), who, next: 1.0, ..Default::default() };
                            self.ex.trials.map.insert(k, t);
                            self.set(x, y, z, SPAWNER_ON, 0);
                            let c = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                            self.sfx("pavio", c, 1.0);
                            self.hit_bits(c, 0xFF9A3C, 16);
                        }
                    }
                }
            }
        }
        let keys: Vec<[i32; 3]> = self.ex.trials.map.keys().cloned().collect();
        for k in keys {
            let mut t = self.ex.trials.map.remove(&k).unwrap();
            let c = [k[0] as f64 + 0.5, k[1] as f64 + 0.5, k[2] as f64 + 0.5];
            let loaded = self.loaded_at(c[0], c[2]);
            if t.cd > 0.0 {
                // descansando
                t.cd -= dt;
                if t.cd <= 0.0 && loaded {
                    if self.get(k[0], k[1], k[2]) == SPAWNER_DONE {
                        self.set(k[0], k[1], k[2], SPAWNER, 0);
                    }
                    continue;
                }
                self.ex.trials.map.insert(k, t);
                continue;
            }
            if loaded && self.get(k[0], k[1], k[2]) != SPAWNER_ON {
                continue; // quebraram o gerador
            }
            t.ids.retain(|id| self.mobs.iter().any(|m| m.id == *id && m.health > 0.0));
            let near: Vec<&String> = players.iter().filter(|q| dist(&q.1, k) <= NEAR && (q.1[1] - c[1]).abs() < 8.0).map(|q| &q.0).collect();
            for n in &near {
                if !t.who.contains(n) {
                    t.who.push((*n).clone());
                }
            }
            if near.is_empty() {
                t.away += dt;
                if t.away > 30.0 || !loaded {
                    // todos foram embora: a onda desiste e o gerador volta a esperar
                    let ids = t.ids.clone();
                    self.mobs.retain(|m| !ids.contains(&m.id));
                    if loaded {
                        self.set(k[0], k[1], k[2], SPAWNER, 0);
                    }
                    continue;
                }
            } else {
                t.away = 0.0;
            }
            if self.rng.next() < dt * 6.0 {
                let p = [c[0] + (self.rng.next() - 0.5) * 0.7, c[1] + (self.rng.next() - 0.5) * 0.7, c[2] + (self.rng.next() - 0.5) * 0.7];
                self.hit_bits(p, 0xFFB050, 1);
            }
            t.next -= dt;
            let cap = (2 + near.len() / 2).min(4);
            if t.left > 0 && t.ids.len() < cap && t.next <= 0.0 {
                if let Some(id) = self.trial_spawn(k) {
                    t.ids.push(id);
                    t.left -= 1;
                    t.next = 1.5 + self.rng.next() * 1.5;
                } else {
                    t.next = 0.5;
                }
            }
            if t.left == 0 && t.ids.is_empty() {
                // onda vencida: uma chave para cada jogador que lutou
                for _ in 0..t.who.len().max(1) {
                    let v = [(self.rng.next() - 0.5) * 2.0, 4.0, (self.rng.next() - 0.5) * 2.0];
                    self.spawn_drop(Stack::new(KEY, 1, 0), [c[0], c[1] + 0.7, c[2]], v, 0.3);
                }
                self.sfx("coletar", c, 1.0);
                self.hit_bits(c, 0xFFD070, 24);
                self.set(k[0], k[1], k[2], SPAWNER_DONE, 0);
                t = Trial { cd: COOLDOWN, ..Default::default() };
            }
            self.ex.trials.map.insert(k, t);
        }
    }

    /// Solta um monstro do gerador num lugar livre em volta dele. Devolve o id.
    fn trial_spawn(&mut self, k: [i32; 3]) -> Option<i32> {
        let t = spawner_mob(k);
        for _ in 0..10 {
            let (dx, dz) = (self.int(9) - 4, self.int(9) - 4);
            if dx.abs() + dz.abs() < 2 {
                continue;
            }
            let (x, z) = (k[0] + dx, k[2] + dz);
            for y in (k[1] - 2..=k[1] + 2).rev() {
                if block::solid(self.get(x, y - 1, z)) && self.get(x, y, z) == AIR && self.get(x, y + 1, z) == AIR {
                    if let Some(i) = self.add_mob(t, x as f64 + 0.5, y as f64 + 0.01, z as f64 + 0.5) {
                        let p = [x as f64 + 0.5, y as f64 + 0.8, z as f64 + 0.5];
                        self.smoke(p);
                        self.hit_bits(p, 0xFF9A3C, 10);
                        self.sfx("criatura_dano", p, 0.6);
                        return Some(self.mobs[i].id);
                    }
                }
            }
        }
        None
    }

    /// Botão direito no cofre: com a chave na mão, abre (uma vez para cada jogador).
    pub fn use_vault(&mut self, b: Block, x: i32, y: i32, z: i32) -> bool {
        if b != VAULT {
            return false;
        }
        if self.inv.s[self.slot].id != KEY {
            self.notice("O cofre só abre com uma chave do desafio".into());
            return true;
        }
        if self.is_client() {
            // quem sabe quem já abriu é o anfitrião; se ele recusar, a chave volta
            if let Some(n) = &self.net {
                n.send(crate::net::Out::new(crate::net::VAULT_USE).i(x).i(y).i(z), None);
            }
            self.inv.take_one(self.slot);
            return true;
        }
        let name = self.player_name.clone();
        if self.open_vault(x, y, z, &name) {
            if !self.creative {
                self.inv.take_one(self.slot);
            }
        } else {
            self.notice("Este cofre já se abriu para você".into());
        }
        true
    }

    /// O cofre se abre para `name` (se ainda não abriu): os itens pulam pela frente. Só no anfitrião.
    pub fn open_vault(&mut self, x: i32, y: i32, z: i32, name: &str) -> bool {
        if self.get(x, y, z) != VAULT {
            return false;
        }
        let list = self.ex.trials.vaults.entry([x, y, z]).or_default();
        if list.iter().any(|n| n == name) {
            return false;
        }
        list.push(name.to_string());
        let f = (self.rotation_at(x, y, z) & 3) as usize;
        let (fx, fz) = (DIR_X[f] as f64, DIR_Z[f] as f64);
        let c = [x as f64 + 0.5 + fx * 0.7, y as f64 + 0.6, z as f64 + 0.5 + fz * 0.7];
        let mut rng = std::mem::replace(&mut self.rng, Rng::new());
        let loot = vault_loot(&mut rng);
        for (k, st) in loot.into_iter().enumerate() {
            let side = (rng.next() - 0.5) * 1.6;
            let v = [fx * 2.2 + fz * side, 3.0, fz * 2.2 + fx * side];
            self.spawn_drop(st, c, v, 0.4 + k as f64 * 0.2);
        }
        self.rng = rng;
        self.sfx("clique", c, 1.0);
        self.sfx("coletar", c, 0.8);
        self.hit_bits(c, 0xFFC060, 18);
        true
    }

    /// Para o meta.properties: geradores descansando ("gerador.x,y,z" = segundos) e cofres ("cofre.x,y,z" = nomes).
    pub fn save_trials(&self) -> (Vec<(String, String)>, Vec<(String, String)>) {
        let k = |p: &[i32; 3]| format!("{},{},{}", p[0], p[1], p[2]);
        let spawners = self.ex.trials.map.iter().filter(|(_, t)| t.cd > 0.0).map(|(p, t)| (k(p), format!("{:.0}", t.cd))).collect();
        let vaults = self.ex.trials.vaults.iter().map(|(p, v)| (k(p), v.iter().map(|n| n.replace(';', ",")).collect::<Vec<_>>().join(";"))).collect();
        (spawners, vaults)
    }

    pub fn load_trials(&mut self, spawners: &[(String, String)], vaults: &[(String, String)]) {
        let pos = |k: &str| -> Option<[i32; 3]> {
            let v: Vec<i32> = k.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            (v.len() == 3).then(|| [v[0], v[1], v[2]])
        };
        for (k, v) in spawners {
            if let (Some(p), Ok(cd)) = (pos(k), v.trim().parse::<f64>()) {
                self.ex.trials.map.insert(p, Trial { cd: cd.max(1.0), ..Default::default() });
            }
        }
        for (k, v) in vaults {
            if let Some(p) = pos(k) {
                self.ex.trials.vaults.insert(p, v.split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::DEEP;

    fn find_hall(g: &Generator) -> Hall {
        (0..30).flat_map(|rx| (0..30).map(move |rz| (rx, rz))).find_map(|(rx, rz)| g.hall(rx, rz)).expect("um salão")
    }

    #[test]
    fn saloes_so_nos_mundos_novos_e_inteiros() {
        let old = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: false };
        assert!(old.halls_near(-2000, -2000, 2000, 2000).is_empty());
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: true };
        let n = (0..10).flat_map(|rx| (0..10).map(move |rz| (rx, rz))).filter(|&(rx, rz)| g.hall(rx, rz).is_some()).count();
        assert!(n >= 8, "salões demais faltando: {n} em 100 regiões");
        let h = find_hall(&g);
        let get = |x: i32, y: i32, z: i32| {
            let c = g.generate(x.div_euclid(16), z.div_euclid(16));
            c.blocks[idx(x.rem_euclid(16), y, z.rem_euclid(16))]
        };
        // os geradores e cofres no lugar, com ar em cima
        for s in h.spawners() {
            assert_eq!(get(s[0], s[1], s[2]), SPAWNER);
            assert_eq!(get(s[0], s[1] + 1, s[2]), AIR);
        }
        for (v, _) in h.vault_spots() {
            assert_eq!(get(v[0], v[1], v[2]), VAULT);
        }
        // a escadaria chega à superfície: o último degrau tem o céu em cima
        let (d, n) = h.stair;
        let (x, z) = h.at(d, STAIR_T + n, 0);
        let top = g.height_at(x, z) - 1;
        assert!(h.y + n >= top, "degrau {} e chão {top}", h.y + n);
        assert!(block::info(get(x, h.y + n, z)).kind == K_STAIR);
        assert_eq!(get(x, h.y + n + 1, z), AIR);
        // o corredor liga o salão à sala lateral
        let (cx, cz) = h.at(d, 12, 0);
        assert_eq!(get(cx, h.y, cz), AIR);
        // armadilhas: o lançador na parede olha para a placa, que fica no chão do corredor
        let traps: Vec<_> = (0..10).flat_map(|rx| (0..10).map(move |rz| (rx, rz))).filter_map(|(rx, rz)| g.hall(rx, rz)).flat_map(|h| h.traps()).collect();
        assert!(traps.len() >= 5, "poucas armadilhas: {}", traps.len());
        for (p, plate, trap, rot) in traps.iter().take(6) {
            let f = (rot & 3) as usize;
            assert_eq!([p[0] + DIR_X[f], p[1], p[2] + DIR_Z[f]], *plate);
            let c = g.generate(p[0].div_euclid(16), p[2].div_euclid(16));
            let i = idx(p[0].rem_euclid(16), p[1], p[2].rem_euclid(16));
            assert_eq!((c.blocks[i], c.rot.get(&(i as u16)).copied().unwrap_or(0)), (*trap, *rot));
            assert_eq!(get(plate[0], plate[1], plate[2]), crate::energy::PLATE);
        }
    }

    #[test]
    fn gerador_e_cofre() {
        assert_eq!(wave_size(1), 4);
        assert_eq!(wave_size(3), 8);
        assert_eq!(wave_size(20), 12);
        assert!([mob::ZOMBIE, mob::SKELETON, mob::SPIDER, mob::BREEZE, mob::BOGGED].contains(&spawner_mob([3, 50, -7])));
        let mut r = Rng::new();
        for _ in 0..200 {
            let l = vault_loot(&mut r);
            assert!((1..=5).contains(&l.len()));
            assert!(l.iter().all(|s| crate::items::exists(s.id) && s.count >= 1 && s.count <= crate::items::max_stack(s.id)));
        }
        for b in [TUFF, POLISHED, BRICKS, CHISELED, SPAWNER, SPAWNER_ON, SPAWNER_DONE, VAULT] {
            assert!(!block::info(b).name.is_empty(), "bloco {b}");
        }
        assert!(block::info(VAULT).rotatable);
        assert!(block::light(SPAWNER_ON) > 0);
        assert_eq!(crate::items::name(KEY), "Chave do desafio");
        assert_eq!(crate::items::match_recipe(&[541, 541, 0, 541, 541, 0, 0, 0, 0], 3).map(|r| r.out), Some(542));
    }
}
