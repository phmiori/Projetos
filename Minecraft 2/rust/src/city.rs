//! Cidade Esquecida (Grande Atualização, fase 6, parte 2): ruína grande de ardósia e basalto no fundo do Abismo
//! Silencioso, com baús de recompensa.
//!
//! Uma região de 256 x 256 blocos pode ter uma cidade (só nos mundos da Grande Atualização), sempre onde o Abismo é
//! mais forte. É uma praça quase quadrada de 45 blocos, escavada de y 13 para cima (até 13 blocos de altura no
//! meio), com duas avenidas de ladrilhos em cruz, um grande portal de basalto no centro, colunas e até 12 casas em
//! ruína; quase todas têm um baú. Gritadores (que avisam o Abismo) vigiam as avenidas, com sensores ao lado.
//! Cada pedaço desenha a sua parte, então não depende dos vizinhos.
use crate::abyss::{coverable, NATURAL, SCULK, SENSOR, SHRIEKER};
use crate::block::{self, Block, AIR};
use crate::inventory::Stack;
use crate::noise::{hash, hash3, noise3};
use crate::survival::Rng;
use crate::world::{idx, Chunk, Generator, SY};

pub const BRICKS: Block = 595;
pub const TILES: Block = 596;
pub const BASALT: Block = 597;
const REGION: i32 = 256;
/// meia largura da praça
const HALF: i32 = 22;
/// o chão da cidade fica em y 12; anda-se em y 13
pub const FLOOR: i32 = 13;
/// casas: centro de cada uma (relativo ao meio da cidade)
const HOUSES: [(i32, i32); 12] = [
    (-14, -14), (14, -14), (-14, 14), (14, 14),
    (-6, -14), (6, -14), (-6, 14), (6, 14),
    (-14, -6), (-14, 6), (14, -6), (14, 6),
];

#[derive(Clone, Copy, Debug)]
pub struct City {
    pub x: i32,
    pub z: i32,
    seed: i32,
}

impl City {
    /// Distância "quadrada arredondada" do meio, em frações da meia largura (1 = borda da praça).
    fn edge(&self, x: i32, z: i32) -> f64 {
        let (dx, dz) = ((x - self.x) as f64, (z - self.z) as f64);
        (dx.powi(4) + dz.powi(4)).powf(0.25) / HALF as f64
    }
    /// Até onde vai o ar em (x, z): 13 blocos no meio, 7 na borda.
    fn top(&self, x: i32, z: i32) -> i32 {
        let e = self.edge(x, z).min(1.0);
        FLOOR + 6 + (7.0 * (1.0 - e * e)) as i32
    }
    fn house(&self, k: usize) -> bool {
        hash(self.x + k as i32, self.z, self.seed) < 0.85
    }
    /// Os baús das casas (as casas que existem e que têm baú).
    pub fn chests(&self) -> Vec<[i32; 3]> {
        let mut out = Vec::new();
        for (k, &(hx, hz)) in HOUSES.iter().enumerate() {
            if !self.house(k) || hash(self.x - k as i32, self.z + 3, self.seed) >= 0.8 {
                continue;
            }
            // num canto do fundo (a porta fica no lado virado para a avenida mais perto)
            let side = if hash(self.x + 7 * k as i32, self.z, self.seed.wrapping_add(1)) < 0.5 { -2 } else { 2 };
            let (cx, cz) = if hx.abs() > hz.abs() { (self.x + hx + hx.signum() * 2, self.z + hz + side) } else { (self.x + hx + side, self.z + hz + hz.signum() * 2) };
            out.push([cx, FLOOR, cz]);
        }
        out
    }
    /// Gritadores das avenidas (nasceram com o mundo: avisam o Abismo) e os sensores ao lado deles.
    pub fn shriekers(&self) -> Vec<[i32; 3]> {
        [(10, 0), (-10, 0), (0, 10), (0, -10)].iter().map(|&(dx, dz)| [self.x + dx, FLOOR, self.z + dz]).collect()
    }
    fn sensors(&self) -> Vec<[i32; 3]> {
        let mut v = Vec::new();
        for s in [(10, 3), (10, -3), (-10, 3), (-10, -3), (3, 10), (-3, 10), (3, -10), (-3, -10)] {
            v.push([self.x + s.0, FLOOR, self.z + s.1]);
        }
        v
    }
}

impl Generator {
    /// A cidade desta região, se houver: no ponto (de 6 sorteados) onde o Abismo é mais forte.
    pub fn city(&self, rx: i32, rz: i32) -> Option<City> {
        let sd = |k: i32| self.seed.wrapping_add(k);
        if !self.climate || hash(rx, rz, sd(430)) >= 0.55 {
            return None;
        }
        let mut best = (0.0, 0, 0);
        for k in 0..6 {
            let x = rx * REGION + 40 + (hash(rx * 6 + k, rz, sd(431)) * (REGION - 80) as f64) as i32;
            let z = rz * REGION + 40 + (hash(rx * 6 + k, rz, sd(432)) * (REGION - 80) as f64) as i32;
            let a = self.abyss(x, z);
            if a > best.0 {
                best = (a, x, z);
            }
        }
        if best.0 < 0.62 {
            return None;
        }
        Some(City { x: best.1, z: best.2, seed: sd(433).wrapping_add(rx * 7919 + rz * 104729) })
    }

    /// As cidades que tocam o quadrado de blocos dado.
    pub fn cities_near(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<City> {
        if !self.climate {
            return Vec::new();
        }
        let r = HALF + 2;
        let mut out = Vec::new();
        for rx in (x0 - r).div_euclid(REGION)..=(x1 + r).div_euclid(REGION) {
            for rz in (z0 - r).div_euclid(REGION)..=(z1 + r).div_euclid(REGION) {
                if let Some(c) = self.city(rx, rz) {
                    if c.x + r >= x0 && c.x - r <= x1 && c.z + r >= z0 && c.z - r <= z1 {
                        out.push(c);
                    }
                }
            }
        }
        out
    }

    /// Este bloco é um baú de uma cidade (ainda com o tesouro dentro, se ninguém abriu)?
    pub fn city_chest(&self, x: i32, y: i32, z: i32) -> bool {
        y == FLOOR && self.cities_near(x, z, x, z).iter().any(|c| c.chests().contains(&[x, y, z]))
    }

    /// Desenha no pedaço a parte das cidades que cai nele (depois do lodo-eco do Abismo).
    pub fn build_cities(&self, c: &mut Chunk) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        for city in self.cities_near(x0, z0, x0 + 15, z0 + 15) {
            self.build_city(c, &city);
        }
    }

    fn build_city(&self, c: &mut Chunk, city: &City) {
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
        let get = |c: &Chunk, x: i32, y: i32, z: i32| c.blocks[idx(x - x0, y, z - z0)];
        let s = city.seed;
        // 1) a praça: ar em cima, chão de ardósia com avenidas de ladrilho, lodo nas paredes em volta
        for x in x0..x0 + 16 {
            for z in z0..z0 + 16 {
                let e = city.edge(x, z);
                if e > 1.12 {
                    continue;
                }
                let (dx, dz) = (x - city.x, z - city.z);
                if e > 1.0 {
                    // a parede da caverna em volta: lodo-eco em manchas
                    for y in FLOOR - 1..=city.top(x, z) + 1 {
                        if coverable(get(c, x, y, z)) && noise3(x as f64 / 6.0, y as f64 / 6.0, z as f64 / 6.0, s) > 0.4 {
                            put(c, x, y, z, SCULK, 0);
                        }
                    }
                    continue;
                }
                let top = city.top(x, z);
                for y in FLOOR..=top {
                    if get(c, x, y, z) != block::BEDROCK {
                        put(c, x, y, z, AIR, 0);
                    }
                }
                // o teto: se o Abismo abriu um buraco, fecha com ardósia (a cidade não fica exposta)
                if get(c, x, top + 1, z) == AIR && top + 1 < 29 {
                    put(c, x, top + 1, z, block::DEEPSLATE, 0);
                }
                let avenue = dx.abs() <= 2 || dz.abs() <= 2;
                let floor = if avenue {
                    if (dx + dz).rem_euclid(5) == 0 && (dx.abs() <= 2) != (dz.abs() <= 2) { BRICKS } else { TILES }
                } else if noise3(x as f64 / 5.0, 3.0, z as f64 / 5.0, s.wrapping_add(1)) > 0.3 {
                    SCULK
                } else if hash(x, z, s.wrapping_add(2)) < 0.2 {
                    BRICKS
                } else {
                    block::DEEPSLATE
                };
                put(c, x, FLOOR - 1, z, floor, 0);
                for y in FLOOR - 3..FLOOR - 1 {
                    let b = get(c, x, y, z);
                    if b == AIR || b == block::LAVA || block::is_water(b) {
                        put(c, x, y, z, block::DEEPSLATE, 0);
                    }
                }
                // sensores soltos pelo chão de fora das avenidas (e raros gritadores)
                if !avenue && e < 0.95 {
                    let h = hash3(x, FLOOR, z, s.wrapping_add(3));
                    if h < 0.004 {
                        put(c, x, FLOOR, z, SHRIEKER, NATURAL);
                    } else if h < 0.02 {
                        put(c, x, FLOOR, z, SENSOR, 0);
                    }
                }
            }
        }
        // 2) colunas de basalto nas avenidas, até o teto
        for (dx, dz) in [(18, 3), (18, -3), (-18, 3), (-18, -3), (3, 18), (-3, 18), (3, -18), (-3, -18)] {
            let (x, z) = (city.x + dx, city.z + dz);
            if inside(x, z) {
                for y in FLOOR..=city.top(x, z) {
                    put(c, x, y, z, BASALT, 0);
                }
            }
        }
        // 3) o portal do meio: plataforma, dois pilares de basalto e a viga de tijolos (com falhas)
        for dx in -7..=7 {
            for dz in -3..=3 {
                put(c, city.x + dx, FLOOR, city.z + dz, if dx.abs() == 7 || dz.abs() == 3 { TILES } else { BRICKS }, 0);
            }
        }
        for dx in [-6, -5, 5, 6] {
            for dz in -1..=1 {
                for y in FLOOR + 1..=FLOOR + 8 {
                    put(c, city.x + dx, y, city.z + dz, BASALT, 0);
                }
            }
        }
        for dx in -6..=6 {
            for dz in -1..=1 {
                for y in FLOOR + 9..=FLOOR + 10 {
                    let (x, z) = (city.x + dx, city.z + dz);
                    if dx.abs() < 5 && hash3(x, y, z, s.wrapping_add(4)) < 0.15 {
                        continue;
                    }
                    put(c, x, y, z, if y == FLOOR + 10 && dx.abs() >= 5 { BASALT } else { BRICKS }, 0);
                }
            }
        }
        // chifres nas pontas da viga
        for dx in [-6, 6] {
            put(c, city.x + dx, FLOOR + 11, city.z, BASALT, 0);
            put(c, city.x + dx + dx.signum(), FLOOR + 11, city.z, BRICKS, 0);
        }
        // 4) as casas em ruína: paredes de tijolos que se desfazem para cima, colunas nos cantos, porta para o meio
        for (k, &(hx, hz)) in HOUSES.iter().enumerate() {
            if !city.house(k) {
                continue;
            }
            let (cx, cz) = (city.x + hx, city.z + hz);
            // a porta: no lado virado para a avenida mais perto
            let door = if hx.abs() > hz.abs() { (-hx.signum() * 3, 0) } else { (0, -hz.signum() * 3) };
            for dx in -3..=3i32 {
                for dz in -3..=3i32 {
                    let (x, z) = (cx + dx, cz + dz);
                    put(c, x, FLOOR - 1, z, TILES, 0);
                    let ring = dx.abs() == 3 || dz.abs() == 3;
                    if !ring {
                        continue;
                    }
                    let corner = dx.abs() == 3 && dz.abs() == 3;
                    for y in FLOOR..=FLOOR + if corner { 5 } else { 3 } {
                        if corner {
                            put(c, x, y, z, BASALT, 0);
                            continue;
                        }
                        let is_door = (door.0 != 0 && dx == door.0 && dz.abs() <= 0) || (door.1 != 0 && dz == door.1 && dx.abs() <= 0);
                        if is_door && y <= FLOOR + 1 {
                            continue;
                        }
                        if hash3(x, y, z, s.wrapping_add(5)) < 0.1 + 0.14 * (y - FLOOR) as f64 {
                            continue; // ruína
                        }
                        put(c, x, y, z, if hash3(x, y, z, s.wrapping_add(6)) < 0.25 { TILES } else { BRICKS }, 0);
                    }
                }
            }
        }
        for p in city.chests() {
            put(c, p[0], p[1], p[2], block::CHEST, 0);
        }
        // 5) gritadores das avenidas e os sensores ao lado
        for p in city.shriekers() {
            put(c, p[0], p[1], p[2], SHRIEKER, NATURAL);
        }
        for p in city.sensors() {
            put(c, p[0], p[1], p[2], SENSOR, 0);
        }
    }
}

/// O que se acha num baú da Cidade Esquecida (sempre o mesmo para cada baú): de 4 a 7 coisas.
pub fn fill_city_loot(c: &mut [Stack], x: i32, y: i32, z: i32) {
    let mut r = Rng::seeded((x as i64).wrapping_mul(73856093).wrapping_add((y as i64).wrapping_mul(19349663)).wrapping_add((z as i64).wrapping_mul(83492791)) as u64 ^ 0xC17E);
    let table: [(i32, i32, i32, f64); 14] = [
        (204, 1, 3, 1.6),  // diamante
        (296, 2, 6, 2.4),  // esmeralda
        (202, 3, 7, 3.0),  // lingote de ferro
        (203, 2, 5, 2.2),  // lingote de ouro
        (317, 1, 3, 1.0),  // rubi
        (318, 1, 3, 1.0),  // safira
        (319, 1, 3, 1.0),  // ametista
        (307, 2, 4, 1.2),  // cenoura dourada
        (538, 1, 3, 1.0),  // livro
        (251, 8, 16, 1.4), // flechas
        (553, 4, 10, 1.4), // lodo-eco
        (554, 1, 3, 1.2),  // sensor de eco
        (crate::archaeology::TEMPLATE, 1, 1, 0.8),
        (crate::wind::CHARGE, 2, 5, 0.8),
    ];
    let total: f64 = table.iter().map(|t| t.3).sum();
    let n = 4 + (r.next() * 4.0) as usize;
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
    let mut slots: Vec<usize> = (0..c.len()).collect();
    for i in (1..slots.len()).rev() {
        let j = (r.next() * (i + 1) as f64) as usize % (i + 1);
        slots.swap(i, j);
    }
    for (k, st) in out.into_iter().enumerate() {
        c[slots[k]] = st;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_city(g: &Generator) -> City {
        for rx in -6..6 {
            for rz in -6..6 {
                if let Some(c) = g.city(rx, rz) {
                    return c;
                }
            }
        }
        panic!("nenhuma cidade");
    }

    #[test]
    fn cidade_so_nos_mundos_novos_com_baus() {
        let old = Generator { seed: 2024, biome_scale: 2.0, lift: crate::world::DEEP, modern: true, climate: false };
        assert!((-6..6).all(|rx| (-6..6).all(|rz| old.city(rx, rz).is_none())));
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: crate::world::DEEP, modern: true, climate: true };
        let city = find_city(&g);
        let chests = city.chests();
        eprintln!("cidade em {} {}, baús {chests:?}", city.x, city.z);
        let n = (-8..8).flat_map(|rx| (-8..8).map(move |rz| (rx, rz))).filter(|&(rx, rz)| g.city(rx, rz).is_some()).count();
        eprintln!("cidades em 16 x 16 regiões: {n}");
        assert!(chests.len() >= 4, "poucos baús: {}", chests.len());
        // os baús aparecem no mundo gerado, e o centro da praça é ar com chão firme
        for p in &chests {
            let c = g.generate(p[0] >> 4, p[2] >> 4);
            assert_eq!(c.blocks[idx(p[0] & 15, p[1], p[2] & 15)], block::CHEST, "baú em {p:?}");
            assert!(g.city_chest(p[0], p[1], p[2]));
        }
        let c = g.generate((city.x + 9) >> 4, city.z >> 4);
        let (lx, lz) = ((city.x + 9) & 15, city.z & 15);
        assert_eq!(c.blocks[idx(lx, FLOOR + 1, lz)], AIR);
        assert_eq!(c.blocks[idx(lx, FLOOR - 1, lz)], TILES);
        // o baú sempre tem o mesmo tesouro
        let (mut a, mut b) = (vec![Stack::default(); 27], vec![Stack::default(); 27]);
        fill_city_loot(&mut a, 5, 13, 9);
        fill_city_loot(&mut b, 5, 13, 9);
        let n = a.iter().filter(|s| !s.empty()).count();
        assert!(n >= 2, "baú quase vazio: {n}");
        assert!(a.iter().zip(&b).all(|(x, y)| x.id == y.id && x.count == y.count));
    }
}
