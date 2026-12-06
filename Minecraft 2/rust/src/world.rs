//! O mundo: pedaços de 16 x 64 x 16 e o gerador de terreno, traduzido linha por linha do World.java
//! (mesma semente e mesmo tamanho de bioma = mesmo mundo do jogo Java).

use crate::block::{self, *};
use crate::noise::{fbm, hash, hash3, noise, noise3, JavaRandom};
use std::collections::HashMap;

/// Altura dos pedaços na memória.
pub const SY: i32 = 128;
/// Altura e nível do mar do mundo clássico (o mesmo do jogo Java).
pub const CLASSIC_SY: i32 = 64;
pub const SEA: i32 = 24;
/// Quantos blocos os mundos novos ganham embaixo da terra: o terreno inteiro sobe isso.
pub const DEEP: i32 = 64;
pub const VOLUME: usize = 16 * 16 * SY as usize;
pub const CLASSIC_VOLUME: usize = 16 * 16 * CLASSIC_SY as usize;

pub const PLAINS: i32 = 0;
pub const FOREST: i32 = 1;
pub const BIRCH_FOREST: i32 = 2;
pub const DESERT: i32 = 3;
pub const TUNDRA: i32 = 4;
pub const MOUNTAINS: i32 = 5;
pub const ICE_FIELD: i32 = 6;
pub const CHERRY: i32 = 7;
// Grande Atualização, fase 1: só nos mundos criados depois dela (Generator::climate)
pub const PALE_GARDEN: i32 = 8;
pub const SAVANNA: i32 = 9;
pub const SWAMP: i32 = 10;
pub const BIOME_NAMES: [&str; 11] = [
    "Planície", "Floresta", "Bosque de bétulas", "Deserto", "Tundra", "Montanhas", "Campo de gelo", "Bosque de cerejeiras",
    "Bosque Cinzento", "Savana", "Pântano",
];

/// Índice de um bloco no pedaço (igual ao Chunk.idx do Java).
#[inline]
pub fn idx(lx: i32, y: i32, lz: i32) -> usize {
    ((lx << 11) | (lz << 7) | y) as usize
}

/// O contrário do idx: (lx, y, lz).
#[inline]
pub fn coords(i: usize) -> (i32, i32, i32) {
    ((i >> 11) as i32, (i & 127) as i32, ((i >> 7) & 15) as i32)
}

/// Índice no formato clássico (64 de altura) dos arquivos do Java, e a volta.
fn classic_index(lx: i32, y: i32, lz: i32) -> usize {
    ((lx << 10) | (lz << 6) | y) as usize
}
fn from_classic(i: usize) -> usize {
    idx((i >> 10) as i32, (i & 63) as i32, ((i >> 6) & 15) as i32)
}

#[derive(Clone)]
pub struct Chunk {
    pub cx: i32,
    pub cz: i32,
    pub blocks: Vec<Block>,
    /// y do bloco mais alto que tapa a luz em cada coluna (lx*16+lz), -1 se nenhum
    pub sky_top: [i8; 256],
    /// direção dos blocos que têm frente (fornalha, baú...): índice -> 0..3
    pub rot: HashMap<u16, u8>,
    /// luz de tochas e lava (0-15) de cada célula
    pub light: Vec<u8>,
    /// veio de um arquivo (e não do gerador): a água corrente salva precisa ser reavaliada
    pub from_store: bool,
}

impl Chunk {
    pub fn new(cx: i32, cz: i32) -> Self {
        Chunk { cx, cz, blocks: vec![AIR; VOLUME], sky_top: [-1; 256], rot: HashMap::new(), light: vec![0; VOLUME], from_store: false }
    }

    pub fn compute_sky(&mut self) {
        for lx in 0..16 {
            for lz in 0..16 {
                let mut y = SY - 1;
                while y >= 0 && !block::opaque_cube(self.blocks[idx(lx, y, lz)]) {
                    y -= 1;
                }
                self.sky_top[(lx * 16 + lz) as usize] = y as i8;
            }
        }
    }

    /// Luz das fontes (lava, tochas) espalhada só dentro deste pedaço (Chunk.lightInside do Java);
    /// a que passa para os vizinhos é tratada pelo mundo quando o pedaço entra.
    pub fn light_inside(&mut self) {
        self.light.iter_mut().for_each(|l| *l = 0);
        let mut queue: Vec<usize> = Vec::new();
        for i in 0..VOLUME {
            let l = block::light(self.blocks[i]);
            if l > 0 {
                self.light[i] = l;
                queue.push(i);
            }
        }
        let mut head = 0;
        while head < queue.len() {
            let i = queue[head];
            head += 1;
            let l = self.light[i] as i32 - 1;
            if l <= 0 {
                continue;
            }
            let (lx, y, lz) = coords(i);
            for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                let (nx, ny, nz) = (lx + dx, y + dy, lz + dz);
                if !(0..16).contains(&nx) || !(0..16).contains(&nz) || !(0..SY).contains(&ny) {
                    continue;
                }
                let j = idx(nx, ny, nz);
                if block::opaque_cube(self.blocks[j]) || self.light[j] as i32 >= l {
                    continue;
                }
                self.light[j] = l as u8;
                queue.push(j);
            }
        }
    }

    /// Pedaço pronto para entrar no mundo: teto de luz do céu e luz de tochas.
    pub fn prepare(&mut self) {
        self.compute_sky();
        self.light_inside();
    }

    pub fn recompute_sky_column(&mut self, lx: i32, lz: i32) {
        let mut y = SY - 1;
        while y >= 0 && !block::opaque_cube(self.blocks[idx(lx, y, lz)]) {
            y -= 1;
        }
        self.sky_top[(lx * 16 + lz) as usize] = y as i8;
    }

    /// Tem algum bloco de id 256 ou mais (só cabe no formato v3, que o Java não lê)?
    pub fn needs_v3(&self) -> bool {
        self.blocks.iter().any(|&b| b > 255)
    }

    /// Grava o pedaço (gzip: versão, direções, blocos). Se nada passa de 64 de altura, sai no formato do
    /// Chunk.toBytes do Java (versão 1); os mundos fundos usam a versão 2, com os 128 de altura. Com blocos
    /// novos (id 256+), a versão 3: igual à 2, mas cada bloco em 2 bytes (big-endian).
    pub fn to_bytes(&self) -> Vec<u8> {
        use std::io::Write;
        let wide = self.needs_v3();
        let classic = !wide && self.blocks.chunks(SY as usize).all(|col| col[CLASSIC_SY as usize..].iter().all(|&b| b == AIR));
        let mut raw = Vec::with_capacity(VOLUME * if wide { 2 } else { 1 } + 16);
        raw.push(if wide { 3u8 } else if classic { 1u8 } else { 2u8 });
        let rots: Vec<(usize, u8)> = self.rot.iter().filter(|(i, r)| **r != 0 && (!classic || coords(**i as usize).1 < CLASSIC_SY)).map(|(i, r)| (*i as usize, *r)).collect();
        raw.extend_from_slice(&(rots.len() as i32).to_be_bytes());
        for (i, r) in rots {
            let i = if classic {
                let (lx, y, lz) = coords(i);
                classic_index(lx, y, lz)
            } else {
                i
            };
            raw.extend_from_slice(&(i as u16).to_be_bytes());
            raw.push(r);
        }
        if wide {
            for &b in &self.blocks {
                raw.extend_from_slice(&b.to_be_bytes());
            }
        } else if classic {
            for col in self.blocks.chunks(SY as usize) {
                raw.extend(col[..CLASSIC_SY as usize].iter().map(|&b| b as u8));
            }
        } else {
            raw.extend(self.blocks.iter().map(|&b| b as u8));
        }
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(&raw).unwrap();
        enc.finish().unwrap()
    }

    /// Lê um pedaço salvo (worlds/<mundo>/chunks/cx_cz.dat), do Java (versão 1), de um mundo fundo (versão 2) ou
    /// com blocos novos (versão 3, blocos em 2 bytes).
    pub fn from_bytes(cx: i32, cz: i32, data: &[u8]) -> Option<Chunk> {
        use std::io::Read;
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(data).read_to_end(&mut raw).ok()?;
        let (classic, wide) = match raw.first() {
            Some(1) => (true, false),
            Some(2) => (false, false),
            Some(3) => (false, true),
            _ => return None,
        };
        let volume = if classic { CLASSIC_VOLUME } else { VOLUME };
        let n = i32::from_be_bytes(raw.get(1..5)?.try_into().ok()?);
        if n < 0 || n as usize > volume {
            return None;
        }
        let mut p = 5;
        let mut c = Chunk::new(cx, cz);
        for _ in 0..n {
            let i = u16::from_be_bytes(raw.get(p..p + 2)?.try_into().ok()?) as usize;
            let r = *raw.get(p + 2)?;
            p += 3;
            if i < volume && r != 0 {
                c.rot.insert(if classic { from_classic(i) } else { i } as u16, r);
            }
        }
        if wide {
            let blocks = raw.get(p..p + volume * 2)?;
            for (b, two) in c.blocks.iter_mut().zip(blocks.chunks_exact(2)) {
                *b = u16::from_be_bytes([two[0], two[1]]);
            }
            if c.blocks.iter().any(|&b| b as usize >= MAX_BLOCKS) {
                return None;
            }
        } else {
            let blocks = raw.get(p..p + volume)?;
            if classic {
                for (col, old) in c.blocks.chunks_mut(SY as usize).zip(blocks.chunks(CLASSIC_SY as usize)) {
                    for (b, &o) in col[..CLASSIC_SY as usize].iter_mut().zip(old) {
                        *b = o as Block;
                    }
                }
            } else {
                for (b, &o) in c.blocks.iter_mut().zip(blocks) {
                    *b = o as Block;
                }
            }
        }
        c.from_store = true;
        Some(c)
    }
}

/// Gerador: só depende da semente e do tamanho dos biomas, então pode rodar em qualquer thread.
#[derive(Clone)]
pub struct Generator {
    pub seed: i32,
    pub biome_scale: f64,
    /// blocos a mais embaixo da terra: 0 nos mundos clássicos (iguais aos do Java), DEEP nos novos
    pub lift: i32,
    /// mundos criados a partir da atualização das vilas: vilas, cerejeiras, pedras e minérios novos
    pub modern: bool,
    /// mundos criados a partir da Grande Atualização ("geracao=3"): Bosque Cinzento, savana, pântano, bambu, flores
    pub climate: bool,
}

impl Generator {
    /// Nível do mar deste mundo.
    pub fn sea(&self) -> i32 {
        SEA + self.lift
    }

    /// Até onde se pode construir (y abaixo disto).
    pub fn build_top(&self) -> i32 {
        CLASSIC_SY + self.lift
    }

    pub fn height_at(&self, x: i32, z: i32) -> i32 {
        let base = fbm(x as f64 / 96.0, z as f64 / 96.0, 5, self.seed);
        let mountains = fbm(x as f64 / 220.0, z as f64 / 220.0, 3, self.seed.wrapping_add(101));
        let mut h = (SEA + 3) as f64 + (base - 0.5) * 34.0 + (mountains - 0.52).max(0.0) * 70.0;
        if self.climate {
            // pântano: o terreno baixo fica rente ao mar, com poças rasas
            let w = self.swampiness(x, z);
            if w > 0.0 && h < (SEA + 12) as f64 {
                // poças: um ruído miúdo decide onde fica abaixo do mar (uns 40% do pântano)
                let pool = noise(x as f64 / 11.0, z as f64 / 11.0, self.seed.wrapping_add(343));
                h += ((SEA as f64 + 1.0 - 1.8 * pool) - h) * (w * 1.8).min(1.0);
            }
        }
        let hi = h as i32;
        self.lift + if hi < 2 { 2 } else { hi.min(CLASSIC_SY - 10) }
    }

    pub fn temperature(&self, x: i32, z: i32) -> f64 {
        let s = 260.0 * self.biome_scale;
        fbm(x as f64 / s, z as f64 / s, 3, self.seed.wrapping_add(11))
    }

    /// Umidade (o mesmo ruído que separa florestas de planícies).
    fn moisture(&self, x: i32, z: i32) -> f64 {
        let s = 210.0 * self.biome_scale;
        fbm(x as f64 / s, z as f64 / s, 3, self.seed.wrapping_add(12))
    }

    /// Quanto o lugar é pântano (0 a 1): úmido e de temperatura média. Só nos mundos com `climate`.
    pub fn swampiness(&self, x: i32, z: i32) -> f64 {
        if !self.climate {
            return 0.0;
        }
        let m = self.moisture(x, z);
        if m < 0.6 {
            return 0.0;
        }
        let t = self.temperature(x, z);
        let st = |a: f64, b: f64, v: f64| ((v - a) / (b - a)).clamp(0.0, 1.0);
        let wet = st(0.6, 0.65, m);
        let warm = st(0.47, 0.5, t) * (1.0 - st(0.55, 0.58, t));
        let k = wet * warm;
        k * k * (3.0 - 2.0 * k)
    }

    pub fn biome_at(&self, x: i32, z: i32, top: i32) -> i32 {
        if top >= 46 + self.lift {
            return MOUNTAINS;
        }
        let t = self.temperature(x, z);
        let m = self.moisture(x, z);
        if t > 0.58 && m < 0.5 {
            return DESERT;
        }
        if t < 0.43 {
            return if top < self.sea() - 3 { ICE_FIELD } else { TUNDRA };
        }
        if self.climate {
            if self.swampiness(x, z) > 0.5 {
                return SWAMP;
            }
            if t < 0.56 && m > 0.46 && noise(x as f64 / 190.0, z as f64 / 190.0, self.seed.wrapping_add(340)) > 0.7 {
                return PALE_GARDEN;
            }
        }
        if self.modern && t < 0.6 && crate::noise::noise(x as f64 / 170.0, z as f64 / 170.0, self.seed.wrapping_add(320)) > 0.7 {
            return CHERRY;
        }
        if m > 0.56 {
            return if t > 0.5 { BIRCH_FOREST } else { FOREST };
        }
        if self.climate && t > 0.535 && m < 0.53 {
            return SAVANNA;
        }
        PLAINS
    }

    fn sd(&self, k: i32) -> i32 {
        self.seed.wrapping_add(k)
    }

    /// Gera o terreno, as cavernas, a decoração e o iglu de um pedaço.
    /// Ponto de nascimento (World.findSpawn do Java): terra firme mais perto da origem, {x, y, z} dos pés.
    pub fn find_spawn(&self) -> [f64; 3] {
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        for r in 0..600i32 {
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx.abs() != r && dz.abs() != r {
                        continue;
                    }
                    if self.height_at(dx, dz) < self.sea() + 2 {
                        continue; // água ou praia baixa: nem vale gerar
                    }
                    let c = cache.entry((dx >> 4, dz >> 4)).or_insert_with(|| self.generate(dx >> 4, dz >> 4));
                    let (lx, lz) = (dx & 15, dz & 15);
                    let mut top = -1;
                    for y in (0..SY).rev() {
                        let b = c.blocks[idx(lx, y, lz)];
                        if b == AIR || block::shape(b) == CROSS {
                            continue;
                        }
                        if (b == GRASS || b == SNOW || b == SAND) && y >= self.sea() {
                            top = y;
                        }
                        break;
                    }
                    if top >= 0 {
                        let above = if top + 1 < SY { c.blocks[idx(lx, top + 1, lz)] } else { AIR };
                        if above == AIR || block::shape(above) == CROSS {
                            return [dx as f64 + 0.5, top as f64 + 1.01, dz as f64 + 0.5];
                        }
                    }
                }
            }
        }
        [0.5, (self.build_top() - 1) as f64, 0.5]
    }

    pub fn generate(&self, cx: i32, cz: i32) -> Chunk {
        let mut c = Chunk::new(cx, cz);
        let (x0, z0) = (cx * 16, cz * 16);
        let mut heights = [0i32; 256];
        let mut biomes = [0i32; 256];
        for lx in 0..16 {
            for lz in 0..16 {
                let base = idx(lx, 0, lz);
                let (h, b) = self.column(x0 + lx, z0 + lz, &mut c.blocks[base..base + SY as usize]);
                heights[(lx * 16 + lz) as usize] = h;
                biomes[(lx * 16 + lz) as usize] = b;
            }
        }
        self.decorate(&mut c, &heights, &biomes);
        if self.climate {
            self.dry_calves(&mut c, &heights, &biomes);
        }
        if self.climate {
            self.grow_abyss(&mut c);
            self.build_cities(&mut c);
        }
        if self.modern {
            self.grow_crystals(&mut c);
        }
        if let Some(s) = self.igloo_site(cx, cz) {
            self.build_igloo(&mut c, s);
        }
        if let Some((s, kind)) = self.ruin_site(cx, cz) {
            self.build_ruin(&mut c, s, kind);
        }
        self.build_villages(&mut c);
        self.build_halls(&mut c);
        c.prepare();
        c
    }

    /// Coluna (x, z): pedra, minérios, solo, água, gelo e cavernas. Devolve (altura, bioma).
    fn column(&self, x: i32, z: i32, out: &mut [Block]) -> (i32, i32) {
        let h = self.height_at(x, z);
        let top = h - 1;
        let biome = self.biome_at(x, z, top);
        let sea = self.sea();
        let mut beach = top <= sea + 1;
        if beach && top >= sea - 1 && (biome == TUNDRA || biome == ICE_FIELD) {
            beach = false;
        }
        if biome == SWAMP {
            beach = false;
        }
        // chão do pântano (lama no fundo das poças e em manchas) e do Bosque Cinzento (musgo em manchas)
        let swamp_mud = biome == SWAMP && (top < sea || noise(x as f64 / 7.0, z as f64 / 7.0, self.sd(341)) > 0.6);
        let moss = biome == PALE_GARDEN && noise(x as f64 / 6.0, z as f64 / 6.0, self.sd(342)) > 0.52;
        let gravel_floor = top < sea - 1 && noise(x as f64 / 9.0, z as f64 / 9.0, self.sd(70)) > 0.62;
        for v in out.iter_mut() {
            *v = AIR;
        }
        for y in 0..=top {
            let depth = top - y;
            let b = if y == 0 || (y == 1 && hash(x, z, self.sd(3)) < 0.5) {
                BEDROCK
            } else if depth == 0 {
                if gravel_floor {
                    GRAVEL
                } else if beach || biome == DESERT || (biome == ICE_FIELD && top < sea - 1) {
                    SAND
                } else if biome == TUNDRA {
                    SNOW
                } else if biome == MOUNTAINS {
                    if top >= 49 + self.lift + (hash(x, z, self.sd(5)) * 3.0) as i32 { SNOW } else { STONE }
                } else if swamp_mud {
                    MUD
                } else if moss {
                    PALE_MOSS
                } else {
                    GRASS
                }
            } else if depth < 4 {
                if gravel_floor && depth < 2 {
                    GRAVEL
                } else if beach || (biome == ICE_FIELD && top < sea - 1 && depth < 2) {
                    SAND
                } else if biome == DESERT {
                    if depth < 3 { SAND } else { SANDSTONE }
                } else if biome == MOUNTAINS {
                    STONE
                } else if swamp_mud && depth < 2 {
                    MUD
                } else {
                    DIRT
                }
            } else {
                let o = self.ore(x, y, z);
                if self.modern && o == STONE { self.stone_kind(x, y, z, biome) } else { o }
            };
            out[y as usize] = b;
        }
        for y in h..sea {
            out[y as usize] = if (biome == TUNDRA || biome == ICE_FIELD) && y == sea - 1 { ICE } else { WATER };
        }
        if biome == ICE_FIELD && self.channel(x, z) < 0.035 {
            if noise(x as f64 / 5.0, z as f64 / 5.0, self.sd(155)) * 0.75 + hash(x, z, self.sd(156)) * 0.25 <= 0.66 {
                out[(sea - 1) as usize] = WATER;
            }
        }
        if (biome == ICE_FIELD || biome == TUNDRA) && top < sea - 1 {
            self.ice_field(x, z, top, out);
        }
        // cavernas
        let can_open = top >= sea + 3;
        let deep = self.lift > 0;
        let lava_level = if deep { 10 } else { 5 };
        for y in 2..=top {
            let depth = top - y;
            if depth < 5 && !can_open {
                continue;
            }
            let b = out[y as usize];
            if b == BEDROCK || block::is_water(b) {
                continue;
            }
            let (fx, fy, fz) = (x as f64, y as f64, z as f64);
            let a = noise3(fx / 22.0, fy / 12.0, fz / 22.0, self.sd(20)) - 0.5;
            let cc = noise3(fx / 22.0, fy / 12.0, fz / 22.0, self.sd(21)) - 0.5;
            let mut open = a * a + cc * cc < 0.0028;
            open = open || (y < 28 + self.lift && noise3(fx / 34.0, fy / 16.0, fz / 34.0, self.sd(22)) > 0.8);
            if !open && deep && y < sea - 20 {
                // lá embaixo: salões grandes e uma segunda rede de túneis, que descem até a lava
                open = noise3(fx / 52.0, fy / 24.0, fz / 52.0, self.sd(23)) > 0.785;
                if !open {
                    let d = noise3(fx / 30.0, fy / 18.0, fz / 30.0, self.sd(24)) - 0.5;
                    let e = noise3(fx / 30.0, fy / 18.0, fz / 30.0, self.sd(25)) - 0.5;
                    open = d * d + e * e < 0.0022;
                }
            }
            if open {
                out[y as usize] = if y <= lava_level { LAVA } else { AIR };
            }
        }
        // Abismo Silencioso (fase 6): salões baixos e largos na ardósia
        if self.climate {
            self.abyss_carve(x, z, out);
        }
        (h, biome)
    }

    fn ore(&self, x: i32, y: i32, z: i32) -> Block {
        let cluster = hash3(x >> 1, y >> 1, z >> 1, self.sd(30));
        if hash3(x, y, z, self.sd(31)) < 0.6 {
            // como no Java: a chance só soma quando a altura passa no teste (o && para antes)
            let mut p = 0.0;
            // até que altura cada minério aparece: nos mundos fundos, espalhados pela profundidade nova
            let heights = if self.lift > 0 { [24, 48, 96, 124] } else { [14, 24, 42, 56] };
            // nos mundos novos o diamante é o minério mais raro de todos (bem mais raro que no Java)
            let diamond = if self.modern { 0.0002 } else { 0.0018 };
            for (max_y, chance, ore) in [(heights[0], diamond, CRYSTAL_ORE), (heights[1], 0.0035, GOLD_ORE), (heights[2], 0.010, IRON_ORE), (heights[3], 0.016, COAL_ORE)] {
                if y <= max_y {
                    p += chance;
                    if cluster < p {
                        return ore;
                    }
                }
            }
            if cluster > 0.994 {
                return GRAVEL;
            }
        }
        STONE
    }

    /// Cristais de rubi, safira e ametista nas cavernas (mundos novos): em alguns cantos (zonas de 8 x 8 x 8)
    /// nascem grupos deles no ar encostado na pedra, no chão, no teto e nas paredes. Rubi e safira no meio do
    /// subsolo (y 8 a 56), ametista lá no fundo (abaixo de 36, junto da ardósia).
    fn grow_crystals(&self, c: &mut Chunk) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        let rock = |b: Block| matches!(b, STONE | DEEPSLATE | GRANITE | DIORITE | ANDESITE);
        for lx in 0..16 {
            for lz in 0..16 {
                let (x, z) = (x0 + lx, z0 + lz);
                for y in 6..=56 {
                    if c.blocks[idx(lx, y, lz)] != AIR {
                        continue;
                    }
                    let zone = hash3(x >> 3, y >> 3, z >> 3, self.sd(330));
                    if zone > 0.03 || hash3(x, y, z, self.sd(331)) > 0.3 {
                        continue;
                    }
                    let near = [(0, -1, 0), (0, 1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)].iter().any(|&(dx, dy, dz)| {
                        let (ax, ay, az) = (lx + dx, y + dy, lz + dz);
                        (0..16).contains(&ax) && (0..16).contains(&az) && rock(c.blocks[idx(ax, ay, az)])
                    });
                    if !near {
                        continue;
                    }
                    let kind = hash3(x >> 3, y >> 3, z >> 3, self.sd(332));
                    let gem = if y < 36 && (kind < 0.5 || y < 20) {
                        AMETHYST_ORE
                    } else if kind < 0.75 {
                        RUBY_ORE
                    } else {
                        SAPPHIRE_ORE
                    };
                    if gem != AMETHYST_ORE && y < 8 {
                        continue;
                    }
                    // raridade das gemas: ametista (a mais comum), rubi, safira (a mais rara depois do diamante)
                    if gem == RUBY_ORE && hash3(x, y, z, self.sd(333)) > 0.7 {
                        continue;
                    }
                    c.blocks[idx(lx, y, lz)] = gem;
                    // quantos cristais no bloco (1 a 3, guardado na rotação: 0, 1 ou 2)
                    let more = hash3(x, y, z, self.sd(334));
                    let n = if more < 0.45 { 0 } else if more < 0.8 { 1 } else { 2 };
                    if n > 0 {
                        c.rot.insert(idx(lx, y, lz) as u16, n);
                    }
                }
            }
        }
    }

    /// Nos mundos novos, onde não há minério clássico: cobre, esmeralda (nas montanhas), ardósia-abismo no fundo
    /// e bolsões de granito, diorito e andesito.
    fn stone_kind(&self, x: i32, y: i32, z: i32, biome: i32) -> Block {
        let vein = hash3(x >> 1, y >> 1, z >> 1, self.sd(321));
        if (32..=104).contains(&y) && vein < 0.009 && hash3(x, y, z, self.sd(322)) < 0.65 {
            return COPPER_ORE;
        }
        if biome == MOUNTAINS && hash3(x, y, z, self.sd(323)) < 0.0015 {
            return EMERALD_ORE;
        }
        if y < 30 || (y < 36 && hash3(x, y, z, self.sd(324)) < (36 - y) as f64 / 6.0) {
            // energia (Grande Atualização, fase 3): veios pequenos na ardósia, só nos mundos novos
            if self.climate && y < 26 && hash3(x >> 1, y >> 1, z >> 1, self.sd(340)) < 0.006 && hash3(x, y, z, self.sd(341)) < 0.6 {
                return crate::energy::ORE;
            }
            return DEEPSLATE;
        }
        let (fx, fy, fz) = (x as f64 / 13.0, y as f64 / 11.0, z as f64 / 13.0);
        // tufo (Grande Atualização, fase 5): bolsões logo acima da ardósia
        if self.climate && y < 56 && noise3(fx * 0.8, fy, fz * 0.8, self.sd(342)) > 0.74 {
            return crate::trial::TUFF;
        }
        for (k, rock) in [(325, GRANITE), (326, DIORITE), (327, ANDESITE)] {
            if noise3(fx, fy, fz, self.sd(k)) > 0.78 {
                return rock;
            }
        }
        STONE
    }

    // ------------------------------------------------------------------ campo de gelo

    fn channel(&self, x: i32, z: i32) -> f64 {
        let (fx, fz) = (x as f64, z as f64);
        let a = (fbm(fx / 46.0, fz / 46.0, 2, self.sd(160)) - 0.5).abs();
        let b = (fbm(fx / 23.0 + 50.0, fz / 23.0, 2, self.sd(161)) - 0.5).abs() * 1.6;
        a.min(b) - 0.012 * noise(fx / 5.0, fz / 5.0, self.sd(162))
    }

    fn ice_field(&self, x: i32, z: i32, top: i32, out: &mut [Block]) {
        let (fx, fz) = (x as f64, z as f64);
        let sea = self.sea();
        let t = self.temperature(x, z);
        let cold = ((0.43 - t) / 0.02).clamp(0.0, 1.0);
        let mut deep = ((sea - 1 - top) as f64 / 8.0).clamp(0.0, 1.0);
        deep = deep * deep * (3.0 - 2.0 * deep);
        let rise = (2.5 + fbm(fx / 30.0, fz / 30.0, 3, self.sd(163)) * 4.5) * cold * deep;
        let r = rise + (noise(fx / 4.0, fz / 4.0, self.sd(164)) - 0.5) * 0.6 * cold * deep;
        let top_y = sea - 1 + (r + 0.5).floor() as i32; // Math.round do Java
        if top_y <= sea - 1 {
            return;
        }
        let c = self.channel(x, z);
        const W: f64 = 0.035;
        let carve = rise >= 2.5;
        if carve && c < W {
            return;
        }
        let undercut = carve && top_y >= sea + 2 && c < W + 0.012;
        let streak = noise(fx / 2.5, fz / 2.5, self.sd(165)) > 0.68;
        for y in (top + 1).max(sea - 3)..=top_y {
            if undercut && y == sea {
                continue;
            }
            let b = if y == top_y {
                SNOW
            } else if y == top_y - 1 && hash(x, z, self.sd(166)) < 0.6 {
                SNOW
            } else if y <= sea || streak {
                BLUE_ICE
            } else {
                PACKED_ICE
            };
            out[y as usize] = b;
        }
        if undercut && out[(sea + 1) as usize] != AIR && hash3(x, sea, z, self.sd(167)) < 0.55 {
            out[sea as usize] = ICICLE;
        }
    }

    // ------------------------------------------------------------------ iglu

    pub fn igloo_site(&self, cx: i32, cz: i32) -> Option<[i32; 3]> {
        if hash(cx, cz, self.sd(90)) >= 0.02 {
            return None;
        }
        let x = cx * 16 + 5 + (hash(cx, cz, self.sd(91)) * 6.0) as i32;
        let z = cz * 16 + 5 + (hash(cx, cz, self.sd(92)) * 4.0) as i32;
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for dx in -4..=4 {
            for dz in -4..=6 {
                let h = self.height_at(x + dx, z + dz);
                if h - 1 <= self.sea() + 1 || h + 6 >= self.build_top() {
                    return None;
                }
                if self.biome_at(x + dx, z + dz, h - 1) != TUNDRA {
                    return None;
                }
                lo = lo.min(h);
                hi = hi.max(h);
            }
        }
        if hi - lo > 2 {
            return None;
        }
        Some([x, hi, z])
    }

    /// O baú do iglu fica nesta posição? (é enchido na primeira vez que alguém o abre)
    pub fn igloo_chest(&self, x: i32, y: i32, z: i32) -> bool {
        self.igloo_site(x >> 4, z >> 4).map_or(false, |s| x == s[0] && y == s[1] && z == s[2] - 3)
    }

    fn near_igloo(&self, x: i32, z: i32) -> bool {
        for cx in (x - 7) >> 4..=(x + 7) >> 4 {
            for cz in (z - 10) >> 4..=(z + 7) >> 4 {
                if let Some(s) = self.igloo_site(cx, cz) {
                    if (x - s[0]).abs() <= 7 && z >= s[2] - 7 && z <= s[2] + 10 {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn dome_dist(dx: i32, dy: i32, dz: i32) -> f64 {
        let (dx, dy, dz) = (dx as f64, dy as f64, dz as f64);
        (dx * dx + dy * 1.2 * dy * 1.2 + dz * dz).sqrt()
    }

    fn build_igloo(&self, c: &mut Chunk, s: [i32; 3]) {
        let (ox, fy, oz) = (s[0] - c.cx * 16, s[1], s[2] - c.cz * 16);
        for dx in -4i32..=4 {
            for dz in -4..=6 {
                let tunnel = dz >= 3 && dx.abs() <= 1;
                if !tunnel && Self::dome_dist(dx, 0, dz) >= 4.6 {
                    continue;
                }
                let (lx, lz) = (ox + dx, oz + dz);
                for y in fy..(fy + 9).min(SY) {
                    c.blocks[idx(lx, y, lz)] = AIR;
                }
                let mut y = fy - 1;
                while y >= 1.max(fy - 5) {
                    let i = idx(lx, y, lz);
                    let b = c.blocks[i];
                    if b == AIR || block::is_water(b) || block::is_leaves(b) || block::shape(b) == CROSS {
                        c.blocks[i] = SNOW;
                    } else {
                        break;
                    }
                    y -= 1;
                }
            }
        }
        for dx in -4..=4 {
            for dz in -4..=4 {
                for dy in 0..=4 {
                    let d = Self::dome_dist(dx, dy, dz);
                    let i = idx(ox + dx, fy + dy, oz + dz);
                    if d < 3.3 {
                        c.blocks[i] = AIR;
                    } else if d < 4.4 {
                        c.blocks[i] = SNOW;
                    }
                    if dy == 0 && d < 3.3 {
                        c.blocks[idx(ox + dx, fy - 1, oz + dz)] = WOOL;
                    }
                }
            }
        }
        for dz in 3..=6 {
            for dy in 0..=1 {
                c.blocks[idx(ox, fy + dy, oz + dz)] = AIR;
                if dz >= 5 {
                    c.blocks[idx(ox - 1, fy + dy, oz + dz)] = SNOW;
                    c.blocks[idx(ox + 1, fy + dy, oz + dz)] = SNOW;
                }
            }
            if dz >= 5 {
                for dx in -1..=1 {
                    c.blocks[idx(ox + dx, fy + 2, oz + dz)] = SNOW;
                }
            }
        }
        c.blocks[idx(ox - 4, fy + 1, oz)] = ICE;
        c.blocks[idx(ox + 4, fy + 1, oz)] = ICE;
        let mut put = |lx: i32, y: i32, lz: i32, b: Block, rot: u8| {
            let i = idx(lx, y, lz);
            c.blocks[i] = b;
            if rot != 0 {
                c.rot.insert(i as u16, rot);
            } else {
                c.rot.remove(&(i as u16));
            }
        };
        put(ox, fy, oz - 3, CHEST, 0);
        put(ox + 2, fy, oz - 2, FURNACE, 1);
        put(ox - 2, fy, oz - 2, TABLE, 3);
        put(ox - 2, fy, oz, BED, 0);
        put(ox + 2, fy, oz + 1, TORCH, 0);
    }

    // ------------------------------------------------------------------ ruínas (fase 4: arqueologia)

    /// Ruína soterrada neste pedaço (só nos mundos novos)? Devolve o centro (y = chão) e o tipo: 0 deserto,
    /// 1 praia, 2 savana. Cabe inteira no pedaço (7x7 em volta do centro).
    pub fn ruin_site(&self, cx: i32, cz: i32) -> Option<([i32; 3], u8)> {
        if !self.climate || hash(cx, cz, self.sd(400)) >= 0.06 {
            return None;
        }
        let x = cx * 16 + 6 + (hash(cx, cz, self.sd(401)) * 4.0) as i32;
        let z = cz * 16 + 6 + (hash(cx, cz, self.sd(402)) * 4.0) as i32;
        let (top, sea) = (self.height_at(x, z) - 1, self.sea());
        let biome = self.biome_at(x, z, top);
        let kind = if biome == DESERT {
            0
        } else if top <= sea + 1 && !matches!(biome, TUNDRA | ICE_FIELD | SWAMP | MOUNTAINS) {
            1
        } else if biome == SAVANNA {
            2
        } else {
            return None;
        };
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for dx in -3..=3 {
            for dz in -3..=3 {
                let t = self.height_at(x + dx, z + dz) - 1;
                if t < sea || t + 8 >= self.build_top() {
                    return None; // dentro da água ou alto demais
                }
                lo = lo.min(t);
                hi = hi.max(t);
            }
        }
        if hi - lo > 2 {
            return None;
        }
        Some(([x, lo, z], kind))
    }

    /// Paredes quebradas saindo do chão, o meio cheio de areia (ou cascalho) e, escondidos nela, os blocos antigos.
    fn build_ruin(&self, c: &mut Chunk, s: [i32; 3], kind: u8) {
        let (ox, g, oz) = (s[0] - c.cx * 16, s[1], s[2] - c.cz * 16);
        let wall = match kind {
            0 => SANDSTONE,
            1 => 31, // tijolos de pedra
            _ => 9,  // tijolos
        };
        let (fill, ancient) = if kind == 2 { (GRAVEL, crate::archaeology::GRAVEL) } else { (SAND, crate::archaeology::SAND) };
        let seed = self.sd(403);
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                let (lx, lz) = (ox + dx, oz + dz);
                let edge = dx.abs() == 3 || dz.abs() == 3;
                for y in g + 1..(g + 9).min(SY) {
                    c.blocks[idx(lx, y, lz)] = AIR; // o que havia em cima (plantas, cactos, árvores pequenas)
                }
                c.blocks[idx(lx, g - 3, lz)] = wall;
                for y in g - 2..=g {
                    c.blocks[idx(lx, y, lz)] = if edge { wall } else { fill };
                }
                if edge {
                    // a parede sai do chão em pedaços: 0 a 2 blocos (as quinas mais altas)
                    let corner = dx.abs() == 3 && dz.abs() == 3;
                    let up = (hash(s[0] + dx, s[2] + dz, seed) * 3.0) as i32 + corner as i32;
                    for y in g + 1..=g + up.min(2) {
                        c.blocks[idx(lx, y, lz)] = wall;
                    }
                }
            }
        }
        // de 4 a 7 blocos antigos no meio: quase todos enterrados, alguns rentes ao chão
        let n = 4 + (hash(s[0], s[2], seed + 1) * 4.0) as i32;
        for i in 0..n {
            let dx = (hash(i, s[0], seed + 2) * 5.0) as i32 - 2;
            let dz = (hash(i, s[2], seed + 3) * 5.0) as i32 - 2;
            let y = g - (hash(i, s[0] + s[2], seed + 4) * 3.0) as i32;
            c.blocks[idx(ox + dx, y, oz + dz)] = ancient;
        }
    }

    // ------------------------------------------------------------------ árvores e plantas

    fn column_random(&self, x: i32, z: i32) -> JavaRandom {
        let h = (x as i64).wrapping_mul(0x9E3779B97F4A7C15u64 as i64)
            ^ (z as i64).wrapping_mul(0xC2B2AE3D27D4EB4Fu64 as i64)
            ^ ((self.seed as i64) << 21)
            ^ 0x5DEECE66D;
        JavaRandom::new(h)
    }

    fn tree_chance(biome: i32) -> f64 {
        match biome {
            FOREST => 0.05,
            CHERRY => 0.022,
            PALE_GARDEN => 0.022,
            SAVANNA => 0.006,
            SWAMP => 0.02,
            BIRCH_FOREST => 0.045,
            TUNDRA => 0.006,
            MOUNTAINS => 0.003,
            _ => 0.004,
        }
    }

    fn decorate(&self, c: &mut Chunk, heights: &[i32; 256], biomes: &[i32; 256]) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        let villages = self.villages_near(x0 - 4, z0 - 4, x0 + 20, z0 + 20);
        let terrain = c.blocks.clone();
        let mut tmp = vec![AIR; SY as usize];
        // árvores dos vizinhos que entram neste pedaço (a acácia e a árvore pálida vão mais longe)
        let m = if self.climate { 5 } else { 2 };
        for x in x0 - m..x0 + 16 + m {
            for z in z0 - m..z0 + 16 + m {
                let inside = x >= x0 && x < x0 + 16 && z >= z0 && z < z0 + 16;
                let mut r = self.column_random(x, z);
                let roll = r.next_double();
                let (h, biome);
                let col: &[Block];
                if inside {
                    let i = ((x - x0) * 16 + (z - z0)) as usize;
                    h = heights[i];
                    biome = biomes[i];
                    let base = idx(x - x0, 0, z - z0);
                    col = &terrain[base..base + SY as usize];
                } else {
                    h = self.height_at(x, z);
                    biome = self.biome_at(x, z, h - 1);
                    if roll >= Self::tree_chance(biome) {
                        continue;
                    }
                    self.column(x, z, &mut tmp);
                    col = &tmp;
                }
                let top = h - 1;
                if top + 6 >= self.build_top() || col[(top + 1) as usize] != AIR {
                    continue;
                }
                let b = col[top as usize];
                if inside && self.modern && !self.near_village(&villages, x, z) && self.wild_plant(c, x, top, z, b, biome) {
                    continue;
                }
                if inside && self.climate && b == GRASS && self.bamboo_grove(x, z, biome) {
                    let hgt = 4 + r.next_int(6);
                    for i in 1..=hgt {
                        c.blocks[idx(x - x0, top + i, z - z0)] = BAMBOO;
                    }
                    continue;
                }
                let climate_ground = self.climate && (b == PALE_MOSS || b == MUD);
                if b == GRASS || (b == SNOW && biome == TUNDRA) || climate_ground {
                    if roll < Self::tree_chance(biome) {
                        if self.near_igloo(x, z) || self.near_village(&villages, x, z) {
                            continue;
                        }
                        let kind = match biome {
                            PALE_GARDEN if self.climate => 3,
                            SAVANNA if self.climate => 4,
                            SWAMP if self.climate => 5,
                            _ => {
                                let birch = biome == BIRCH_FOREST || (biome == FOREST && r.next_double() < 0.2);
                                if biome == CHERRY { 2 } else if birch { 1 } else { 0 }
                            }
                        };
                        Self::place_tree(c, x, top + 1, z, &mut r, kind);
                    } else if inside && self.climate && (b == GRASS || b == PALE_MOSS) {
                        let pi = idx(x - x0, top + 1, z - z0);
                        if let Some(p) = Self::climate_plant(biome, &mut r) {
                            c.blocks[pi] = p;
                        }
                    } else if inside && b == GRASS {
                        let grass_p = if biome == PLAINS { 0.16 } else { 0.08 };
                        let flower_p = if biome == PLAINS { 0.025 } else { 0.01 };
                        let k = r.next_double();
                        let pi = idx(x - x0, top + 1, z - z0);
                        if k < flower_p {
                            c.blocks[pi] = if r.next_bool() { FLOWER_YELLOW } else { FLOWER_RED };
                        } else if k < flower_p + grass_p {
                            c.blocks[pi] = TALL_GRASS;
                        }
                    }
                } else if inside && b == SAND && biome == DESERT && roll < 0.006 {
                    let hgt = 1 + r.next_int(3);
                    for i in 1..=hgt {
                        c.blocks[idx(x - x0, top + i, z - z0)] = CACTUS;
                    }
                }
            }
        }
    }

    /// Moitas de bambu nas florestas e na savana mais quentes (mundos com `climate`).
    fn bamboo_grove(&self, x: i32, z: i32, biome: i32) -> bool {
        matches!(biome, FOREST | BIRCH_FOREST | SAVANNA)
            && noise(x as f64 / 22.0, z as f64 / 22.0, self.sd(350)) > 0.76
            && hash(x, z, self.sd(351)) < 0.35
    }

    /// A planta do chão de cada bioma nos mundos com `climate` (grama, flores, grama seca, vaga-lumes).
    fn climate_plant(biome: i32, r: &mut JavaRandom) -> Option<Block> {
        let k = r.next_double();
        let pick = r.next_double();
        match biome {
            SAVANNA => {
                if k < 0.004 {
                    Some(WILDFLOWERS)
                } else if k < 0.24 {
                    Some(if pick < 0.7 { DRY_GRASS } else { TALL_GRASS })
                } else {
                    None
                }
            }
            SWAMP => {
                if k < 0.014 {
                    Some(FIREFLY_BUSH)
                } else if k < 0.12 {
                    Some(TALL_GRASS)
                } else {
                    None
                }
            }
            PALE_GARDEN => (k < 0.07).then_some(TALL_GRASS),
            _ => {
                let grass_p = if biome == PLAINS { 0.16 } else { 0.08 };
                let flower_p = if biome == PLAINS { 0.025 } else { 0.01 };
                let wild_p = if biome == PLAINS || biome == CHERRY { 0.02 } else { 0.006 };
                if k < flower_p {
                    Some(if pick < 0.5 { FLOWER_YELLOW } else { FLOWER_RED })
                } else if k < flower_p + wild_p {
                    Some(WILDFLOWERS)
                } else if k < flower_p + wild_p + grass_p {
                    Some(TALL_GRASS)
                } else {
                    None
                }
            }
        }
    }

    /// Cana na beira d'água, abóboras na planície e melancias na floresta. Retorna true se plantou algo.
    fn wild_plant(&self, c: &mut Chunk, x: i32, top: i32, z: i32, ground: Block, biome: i32) -> bool {
        let (lx, lz) = (x - c.cx * 16, z - c.cz * 16);
        let shore = top == self.sea() - 1 && matches!(ground, GRASS | DIRT | SAND) && biome != TUNDRA && biome != ICE_FIELD;
        if shore && hash(x, z, self.sd(330)) < 0.22 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dz)| self.height_at(x + dx, z + dz) < self.sea()) {
            let tall = 1 + (hash(x, z, self.sd(331)) * 3.0) as i32;
            for i in 1..=tall.min(3) {
                c.blocks[idx(lx, top + i, lz)] = SUGAR_CANE;
            }
            return true;
        }
        if ground == GRASS {
            let roll = hash(x, z, self.sd(332));
            let fruit = if (biome == PLAINS || biome == TUNDRA) && roll < 0.0012 {
                PUMPKIN
            } else if (biome == FOREST || biome == BIRCH_FOREST) && roll < 0.0012 {
                MELON
            } else {
                AIR
            };
            if fruit != AIR {
                c.blocks[idx(lx, top + 1, lz)] = fruit;
                return true;
            }
        }
        false
    }

    /// kind: veja `tree_blocks`. Põe a árvore no pedaço (o que cai fora dele é cortado; o vizinho põe o resto).
    fn place_tree(c: &mut Chunk, x: i32, y: i32, z: i32, r: &mut JavaRandom, kind: u8) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        for (dx, dy, dz, b, only_air) in tree_blocks(kind, |n| r.next_int(n)) {
            let (px, py, pz) = (x + dx - x0, y + dy, z + dz - z0);
            if px < 0 || px > 15 || pz < 0 || pz > 15 || py < 0 || py >= SY {
                continue;
            }
            let i = idx(px, py, pz);
            if !only_air || c.blocks[i] == AIR {
                c.blocks[i] = b;
            }
        }
        let (tx, tz) = (x - x0, z - z0);
        if (0..=15).contains(&tx) && (0..=15).contains(&tz) && y - 1 >= 0 && c.blocks[idx(tx, y - 1, tz)] == GRASS {
            c.blocks[idx(tx, y - 1, tz)] = DIRT;
        }
    }
}

/// Os blocos de uma árvore a partir do pé do tronco: (dx, dy, dz, bloco, só se o lugar estiver vazio).
/// kind: 0 carvalho, 1 bétula, 2 cerejeira (copa mais larga), 3 árvore pálida (tronco 2x2, copa alta),
/// 4 acácia (tronco torto e copa achatada), 5 carvalho do pântano (copa larga com cipós pendurados).
/// `int(n)` sorteia de 0 a n-1; os tipos 0 a 2 sorteiam na mesma ordem de sempre (os mundos não mudam).
pub fn tree_blocks(kind: u8, mut int: impl FnMut(i32) -> i32) -> Vec<(i32, i32, i32, Block, bool)> {
    let mut out = Vec::new();
    match kind {
        0..=2 => {
            let (log, leaf) = match kind {
                1 => (BIRCH_LOG, BIRCH_LEAVES),
                2 => (CHERRY_LOG, CHERRY_LEAVES),
                _ => (LOG, LEAVES),
            };
            let h = if kind == 1 { 5 } else { 4 } + int(3);
            for dy in -2..=1 {
                let rad: i32 = if dy < 0 { 2 } else { 1 } + (kind == 2) as i32;
                for dx in -rad..=rad {
                    for dz in -rad..=rad {
                        let corner = dx.abs() == rad && dz.abs() == rad;
                        if corner && (dy == 1 || int(2) == 0) {
                            continue;
                        }
                        out.push((dx, h + dy, dz, leaf, true));
                    }
                }
            }
            for i in 0..h {
                out.push((0, i, 0, log, false));
            }
        }
        3 => {
            // tronco 2x2 (de 0 a 1 em x e z), copa redonda em volta do meio dele
            let h = 6 + int(3);
            for dy in -3..=1 {
                let rad = match dy {
                    -3 => 2.6,
                    -2 => 3.1,
                    -1 => 2.8,
                    0 => 2.1,
                    _ => 1.3,
                };
                for dx in -4..=5 {
                    for dz in -4..=5 {
                        let (fx, fz) = (dx as f64 - 0.5, dz as f64 - 0.5);
                        let d = (fx * fx + fz * fz).sqrt();
                        if d > rad || (d > rad - 1.0 && int(4) == 0) {
                            continue;
                        }
                        out.push((dx, h + dy, dz, PALE_LEAVES, true));
                    }
                }
            }
            for i in 0..h {
                for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    out.push((dx, i, dz, PALE_LOG, false));
                }
            }
            // uma em quatro esconde um Cerne no tronco (de onde sai o Vigia de Casca de noite)
            if int(4) == 0 {
                let (dx, dz) = [(0, 0), (1, 0), (0, 1), (1, 1)][int(4) as usize];
                out.push((dx, 1 + int(2), dz, HEART, false));
            }
        }
        4 => {
            // acácia: sobe reto, entorta para um lado e abre uma copa chata; às vezes um galho do outro lado
            let h = 3 + int(2);
            for i in 0..h {
                out.push((0, i, 0, ACACIA_LOG, false));
            }
            let dir = int(4) as usize;
            let (ddx, ddz) = (DIR_X[dir], DIR_Z[dir]);
            let crown = |out: &mut Vec<_>, bx: i32, by: i32, bz: i32, len: i32, rad: i32, int: &mut dyn FnMut(i32) -> i32| {
                let (mut x, mut y, mut z) = (0, by, 0);
                for _ in 0..len {
                    x += bx;
                    z += bz;
                    y += 1;
                    out.push((x, y, z, ACACIA_LOG, false));
                }
                for dx in -rad..=rad {
                    for dz in -rad..=rad {
                        let d2 = dx * dx + dz * dz;
                        if d2 > rad * rad + 1 || (d2 >= rad * rad && int(3) == 0) {
                            continue;
                        }
                        out.push((x + dx, y + 1, z + dz, ACACIA_LEAVES, true));
                        if d2 <= 2 {
                            out.push((x + dx, y + 2, z + dz, ACACIA_LEAVES, true));
                        }
                    }
                }
            };
            let len = 2 + int(2);
            crown(&mut out, ddx, h - 1, ddz, len, 3, &mut int);
            if int(2) == 0 {
                let len2 = 1 + int(2);
                crown(&mut out, -ddx, h - 2, -ddz, len2, 2, &mut int);
            }
        }
        _ => {
            // carvalho do pântano: tronco curto, copa larga e baixa, cipós pendurados nas beiradas
            let h = 4 + int(2);
            for dy in -1..=1 {
                let rad: i32 = if dy < 1 { 3 } else { 2 };
                for dx in -rad..=rad {
                    for dz in -rad..=rad {
                        if dx.abs() == rad && dz.abs() == rad {
                            continue;
                        }
                        out.push((dx, h + dy, dz, LEAVES, true));
                        let edge = dx.abs() == rad || dz.abs() == rad;
                        if dy == -1 && edge && int(3) == 0 {
                            for k in 1..=1 + int(3) {
                                out.push((dx, h - 1 - k, dz, VINE, true));
                            }
                        }
                    }
                }
            }
            for i in 0..h {
                out.push((0, i, 0, LOG, false));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mundo_fundo_tem_cavernas_ate_la_embaixo() {
        let flat = Generator { seed: 12345, biome_scale: 2.0, lift: 0, modern: false, climate: false };
        let deep = Generator { seed: 12345, biome_scale: 2.0, lift: DEEP, modern: false, climate: false };
        assert_eq!(deep.height_at(37, -80), flat.height_at(37, -80) + DEEP);
        let mut air = [0usize; 8]; // por faixa de 10 blocos de altura
        let (mut lava_top, mut crystal_top, mut iron_top, mut cells) = (0, 0, 0, 0usize);
        for cx in -8..8 {
            for cz in -8..8 {
                let c = deep.generate(cx, cz);
                for (i, &b) in c.blocks.iter().enumerate() {
                    let y = coords(i).1;
                    if (2..82).contains(&y) {
                        if b == AIR {
                            air[(y as usize - 2) / 10] += 1;
                        }
                        cells += 1;
                    }
                    match b {
                        LAVA => lava_top = lava_top.max(y),
                        CRYSTAL_ORE => crystal_top = crystal_top.max(y),
                        IRON_ORE => iron_top = iron_top.max(y),
                        _ => {}
                    }
                }
            }
        }
        let share: Vec<f64> = air.iter().map(|&a| a as f64 / (cells as f64 / 8.0) * 100.0).collect();
        println!("% de ar por faixa de 10 blocos, de baixo para cima: {share:.1?}");
        assert!(share[1..6].iter().all(|&s| s > 3.0 && s < 35.0), "{share:?}");
        assert!(lava_top <= 10 && crystal_top <= 24 && iron_top > 80 && iron_top <= 96, "{lava_top} {crystal_top} {iron_top}");
    }

    #[test]
    fn mundo_novo_tem_rubi_safira_e_ametista() {
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: false };
        let mut n = [0usize; 3];
        for cx in -6..6 {
            for cz in -6..6 {
                for &b in g.generate(cx, cz).blocks.iter() {
                    match b {
                        RUBY_ORE => n[0] += 1,
                        SAPPHIRE_ORE => n[1] += 1,
                        AMETHYST_ORE => n[2] += 1,
                        _ => {}
                    }
                }
            }
        }
        println!("cristais: rubi {}, safira {}, ametista {} em 144 pedaços", n[0], n[1], n[2]);
        assert!(n.iter().all(|&k| k > 10), "{n:?}");
    }

    #[test]
    fn pedaco_grava_no_formato_do_java_quando_cabe() {
        for (lift, version) in [(0, 1u8), (DEEP, 2u8)] {
            let g = Generator { seed: 7, biome_scale: 2.0, lift, modern: lift > 0, climate: false };
            let mut c = g.generate(3, -2);
            c.rot.insert(idx(15, 40, 9) as u16, 2);
            let bytes = c.to_bytes();
            let mut raw = Vec::new();
            std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&bytes[..]), &mut raw).unwrap();
            assert_eq!(raw[0], version);
            if version == 1 {
                assert_eq!(raw.len(), 5 + 3 + CLASSIC_VOLUME);
                // posição no arquivo igual à do Chunk.idx do Java
                assert_eq!(u16::from_be_bytes([raw[5], raw[6]]), (15 << 10 | 9 << 6 | 40) as u16);
            }
            let back = Chunk::from_bytes(3, -2, &bytes).unwrap();
            assert!(back.blocks == c.blocks && back.rot == c.rot);
        }
    }

    #[test]
    fn bloco_novo_grava_no_formato_v3_e_volta_igual() {
        let g = Generator { seed: 7, biome_scale: 2.0, lift: DEEP, modern: true, climate: false };
        let mut c = g.generate(1, 1);
        assert!(!c.needs_v3());
        // um bloco de id acima de 255 (os que a fase 1 em diante vão usar)
        c.blocks[idx(4, 70, 4)] = 300;
        c.blocks[idx(15, 127, 15)] = (MAX_BLOCKS - 1) as Block;
        c.rot.insert(idx(4, 70, 4) as u16, 200);
        assert!(c.needs_v3());
        let bytes = c.to_bytes();
        let mut raw = Vec::new();
        std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&bytes[..]), &mut raw).unwrap();
        assert_eq!(raw[0], 3);
        let back = Chunk::from_bytes(1, 1, &bytes).unwrap();
        assert!(back.blocks == c.blocks && back.rot == c.rot);
        // id fora da tabela: o pedaço é recusado (e gerado de novo), em vez de quebrar o jogo
        c.blocks[0] = MAX_BLOCKS as Block;
        assert!(Chunk::from_bytes(1, 1, &c.to_bytes()).is_none());
    }

    #[test]
    fn atlas_cabe_no_limite_de_camadas() {
        // 11 bits de camada no vértice: até 2048 camadas para faces, amostras e minérios na ardósia
        let total = block::tex_layers() + crate::block_model::SWATCH_COUNT + crate::textures::SLATE_ORES.len() * 6;
        assert!(total < 2048, "{total} camadas");
        // todo bloco com nome tem a sua textura no atlas
        for (b, i) in block::table().blocks.iter().enumerate() {
            if !i.name.is_empty() {
                assert!(block::table().slots[i.texture as usize] != u16::MAX, "bloco {b} sem textura no atlas");
            }
        }
    }

    #[test]
    fn minerio_de_energia_so_nos_mundos_novos() {
        let count = |climate: bool| {
            let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate };
            (0..4).flat_map(|cx| (0..4).map(move |cz| (cx, cz))).map(|(cx, cz)| g.generate(cx, cz).blocks.iter().filter(|&&b| b == crate::energy::ORE).count()).sum::<usize>()
        };
        let (new, old) = (count(true), count(false));
        println!("minério de energia em 16 pedaços: {new}");
        assert!(new > 10 && old == 0);
    }

    #[test]
    fn ruinas_com_areia_antiga_so_nos_mundos_novos() {
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: true };
        let mut kinds = [0; 3];
        for cx in -60..60 {
            for cz in -60..60 {
                if let Some((s, kind)) = g.ruin_site(cx, cz) {
                    kinds[kind as usize] += 1;
                    if kinds[kind as usize] == 1 {
                        let c = g.generate(cx, cz);
                        let n = c.blocks.iter().filter(|&&b| crate::archaeology::ancient(b).is_some()).count();
                        println!("ruína tipo {kind} em {s:?}: {n} blocos antigos");
                        assert!(n >= 3);
                    }
                }
            }
        }
        println!("ruínas (deserto, praia, savana): {kinds:?}");
        assert!(kinds.iter().all(|&k| k > 0));
        let old = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: false };
        assert!((0..40).all(|cx| (0..40).all(|cz| old.ruin_site(cx, cz).is_none())));
    }

    #[test]
    fn mundo_da_grande_atualizacao_tem_os_biomas_novos() {
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: true };
        for biome in [PALE_GARDEN, SAVANNA, SWAMP] {
            let mut found = None;
            'busca: for r in (0..4000).step_by(16) {
                for k in 0..(r / 16 * 8).max(1) {
                    let a = k as f64 / (r / 16 * 8).max(1) as f64 * std::f64::consts::TAU;
                    let (x, z) = ((a.cos() * r as f64) as i32, (a.sin() * r as f64) as i32);
                    if g.biome_at(x, z, g.height_at(x, z) - 1) == biome {
                        found = Some((x, z));
                        break 'busca;
                    }
                }
            }
            let (x, z) = found.unwrap_or_else(|| panic!("bioma {} não apareceu", BIOME_NAMES[biome as usize]));
            println!("{} em {x} {z} (altura {})", BIOME_NAMES[biome as usize], g.height_at(x, z));
            // e o bioma tem as árvores e plantas dele em volta
            let want: &[Block] = match biome {
                PALE_GARDEN => &[PALE_LOG, PALE_LEAVES],
                SAVANNA => &[DRY_GRASS],
                _ => &[MUD],
            };
            let mut seen = vec![false; want.len()];
            for cx in -2..=2 {
                for cz in -2..=2 {
                    let c = g.generate((x >> 4) + cx, (z >> 4) + cz);
                    for (i, w) in want.iter().enumerate() {
                        seen[i] |= c.blocks.contains(w);
                    }
                }
            }
            assert!(seen.iter().all(|&s| s), "{} sem {:?}", BIOME_NAMES[biome as usize], want);
        }
        // os mundos antigos continuam sem os biomas novos
        let old = Generator { climate: false, ..g };
        for x in (-2000..2000).step_by(37) {
            for z in (-2000..2000).step_by(41) {
                assert!(old.biome_at(x, z, old.height_at(x, z) - 1) < PALE_GARDEN);
            }
        }
    }

    #[test]
    fn arvores_novas_tem_tronco_e_folhas() {
        for kind in 0..=5u8 {
            let mut n = 7;
            let parts = tree_blocks(kind, |k| {
                n = (n * 31 + 11) % 1009;
                n % k
            });
            assert!(parts.iter().any(|p| !p.4 && block::is_log(p.3)), "árvore {kind} sem tronco");
            assert!(parts.iter().any(|p| block::is_leaves(p.3)), "árvore {kind} sem folhas");
        }
    }


    /// Mapa dos biomas em letras (cargo test --release mapa_biomas -- --ignored --nocapture).
    #[test]
    #[ignore]
    fn mapa_biomas() {
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: true };
        let letters = b"PFBDTMGCcSw";
        for z in (-600..600).step_by(20) {
            let mut line = String::new();
            for x in (-900..900).step_by(15) {
                line.push(letters[g.biome_at(x, z, g.height_at(x, z) - 1) as usize] as char);
            }
            println!("{z:5} {line}");
        }
    }

}

