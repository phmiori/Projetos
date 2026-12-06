//! Abismo Silencioso (Grande Atualização, fase 6, parte 1): bolsões escuros na ardósia (y 11 a 29, só nos mundos
//! da Grande Atualização), forrados de lodo-eco, com sensores de eco e gritadores.
//!
//! Sons que se ouvem (`vibrate`): passos (menos agachado), aterrissar de um pulo ou queda, quebrar e pôr blocos,
//! flechas batendo, rajadas de vento e explosões. Quem decide é o anfitrião: o amigo da LAN manda os sons que ele
//! mesmo faz (VIBE), e o resto (flechas, rajadas, explosões) o anfitrião já simula.
//!
//! Sensor de eco: ouve até 8 blocos, acende por 1,5 s (luz 6) e, aceso, é uma fonte de energia como a alavanca;
//! depois descansa 0,5 s. Gritador: quando um sensor a até 8 blocos dele ouve um jogador, grita. Só os gritadores
//! que nasceram com o mundo avisam o Abismo (bit `NATURAL` do byte de estado; os colocados só gritam): cada aviso
//! escurece a tela de quem fez o barulho por 8 s e conta 1 (até 3); depois de um aviso há 10 s de calma para a
//! mesma pessoa, e o contador cai 1 a cada 10 minutos sem avisos.
//!
//! Lodo-eco: quando uma criatura morre com lodo-eco a até 5 blocos, o lodo bebe a experiência dela e se espalha
//! pela pedra exposta em volta (às vezes nasce um sensor no meio); se não houver pedra para cobrir, não bebe.
use std::collections::{HashMap, HashSet, VecDeque};

use crate::block::{self, Block, AIR};
use crate::noise::{hash3, noise, noise3};
use crate::world::{idx, Chunk, Generator};
use crate::Game;

pub const SCULK: Block = 591;
pub const SENSOR: Block = 592;
pub const SENSOR_ON: Block = 593;
pub const SHRIEKER: Block = 594;
/// Bit do byte de estado do gritador: nasceu com o mundo (só esses avisam)
pub const NATURAL: u8 = 1;
/// Até onde o sensor ouve e até onde o gritador escuta o sensor.
pub const RANGE: f64 = 8.0;
const ACTIVE: f64 = 1.5;
const REST: f64 = 0.5;
const SHRIEK_REST: f64 = 5.0;
const WARN_REST: f64 = 10.0;
const WARN_DECAY: f64 = 600.0;
pub const MAX_WARN: u8 = 3;
/// O aviso depois do 3º chama o Guardião Cego (src/guardian.rs).
pub const SUMMON: u8 = MAX_WARN + 1;
const DARK_TIME: f64 = 8.0;
/// Faixa de altura do Abismo.
pub const LOW: i32 = 11;
pub const HIGH: i32 = 29;

/// Um som que os sensores podem ouvir. `who`: -1 ninguém (flecha, rajada, explosão), -2 o jogador do anfitrião,
/// >= 0 a conexão do amigo que fez o som.
#[derive(Clone, Copy, Debug)]
pub struct Vibe {
    pub p: [f64; 3],
    pub who: i64,
}

#[derive(Default)]
pub struct Abyss {
    pub vibes: Vec<Vibe>,
    /// sensores acesos: segundos até apagar (e, negativos, até poder ouvir de novo)
    sensors: HashMap<[i32; 3], f64>,
    /// gritadores que gritaram há pouco
    shriekers: HashMap<[i32; 3], f64>,
    /// avisos de cada jogador (pelo nome): quantos, segundos desde o último
    pub warnings: HashMap<String, (u8, f64)>,
    /// escuridão na tela deste jogador (segundos que faltam)
    pub darkness: f64,
    /// segundos no ar (para o som de aterrissar)
    air: f64,
}

/// Pedra que o lodo-eco pode cobrir.
pub fn coverable(b: Block) -> bool {
    use crate::block::*;
    // 4 = pedregulho
    matches!(b, STONE | DEEPSLATE | GRANITE | DIORITE | ANDESITE | GRAVEL | DIRT | 4) || b == crate::trial::TUFF
}

// ------------------------------------------------------------------ o mundo
impl Generator {
    /// Quanto a coluna (x, z) é Abismo (> 0,67 é Abismo). Só nos mundos com `climate`.
    pub fn abyss(&self, x: i32, z: i32) -> f64 {
        if !self.climate {
            return 0.0;
        }
        noise(x as f64 / 120.0, z as f64 / 120.0, self.seed.wrapping_add(350))
    }

    /// Escava os salões baixos e largos do Abismo na coluna (chamado depois das cavernas).
    pub fn abyss_carve(&self, x: i32, z: i32, out: &mut [Block]) {
        let s = self.abyss(x, z);
        if s < 0.67 {
            return;
        }
        let edge = ((s - 0.67) / 0.05).clamp(0.0, 1.0);
        for y in LOW + 1..=HIGH - 3 {
            let b = out[y as usize];
            if b == block::BEDROCK || block::is_water(b) || b == block::LAVA {
                continue;
            }
            let v = 1.0 - ((y - 19) as f64 / 8.5).powi(2);
            let n = noise3(x as f64 / 28.0, y as f64 / 7.0, z as f64 / 28.0, self.seed.wrapping_add(351));
            if n > 0.72 - 0.2 * edge * v.max(0.0) {
                out[y as usize] = AIR;
            }
        }
    }

    /// Forra o Abismo de lodo-eco (chão, teto e paredes) e espalha sensores e gritadores pelo chão.
    pub fn grow_abyss(&self, c: &mut Chunk) {
        let (x0, z0) = (c.cx * 16, c.cz * 16);
        let sd = |k: i32| self.seed.wrapping_add(k);
        let mut floor = Vec::new();
        for lx in 0..16 {
            for lz in 0..16 {
                let (x, z) = (x0 + lx, z0 + lz);
                let s = self.abyss(x, z);
                if s < 0.65 {
                    continue;
                }
                for y in LOW..=HIGH {
                    let b = c.blocks[idx(lx, y, lz)];
                    if !coverable(b) {
                        continue;
                    }
                    let air = |ax: i32, ay: i32, az: i32| (0..16).contains(&ax) && (0..16).contains(&az) && c.blocks[idx(ax, ay, az)] == AIR;
                    let up = air(lx, y + 1, lz);
                    let down = air(lx, y - 1, lz);
                    let side = air(lx + 1, y, lz) || air(lx - 1, y, lz) || air(lx, y, lz + 1) || air(lx, y, lz - 1);
                    if !(up || down || side) {
                        continue;
                    }
                    // manchas: o lodo cobre quase todo o chão e parte do teto e das paredes, mais no meio do Abismo
                    let p = noise3(x as f64 / 7.0, y as f64 / 7.0, z as f64 / 7.0, sd(352)) + (s - 0.67) * 2.0;
                    let want = if up { 0.32 } else if down { 0.55 } else { 0.48 };
                    if p > want {
                        c.blocks[idx(lx, y, lz)] = SCULK;
                        if up && y + 1 <= HIGH {
                            floor.push((lx, y + 1, lz));
                        }
                    }
                }
            }
        }
        for (lx, y, lz) in floor {
            let h = hash3(x0 + lx, y, z0 + lz, sd(353));
            let i = idx(lx, y, lz);
            if c.blocks[i] != AIR {
                continue;
            }
            if h < 0.006 {
                c.blocks[i] = SHRIEKER;
                c.rot.insert(i as u16, NATURAL);
            } else if h < 0.026 {
                c.blocks[i] = SENSOR;
            }
        }
    }
}

// ------------------------------------------------------------------ os sons e os blocos
impl Game {
    /// Um som que os sensores podem ouvir. `player`: foi este jogador que fez (passo, bloco quebrado...).
    pub fn vibrate(&mut self, p: [f64; 3], player: bool) {
        if self.is_client() {
            // o amigo só conta os sons que ele mesmo faz; o resto o anfitrião já ouve
            if player {
                if let Some(n) = &self.net {
                    n.send(crate::net::Out::new(crate::net::VIBE).f(p[0]).f(p[1]).f(p[2]).bo(!self.creative), None);
                }
            }
            return;
        }
        let who = if player && !self.creative { -2 } else { -1 };
        self.ex.abyss.vibes.push(Vibe { p, who });
    }

    /// Passos e aterrissagens deste jogador (chamado a cada quadro, depois da física).
    pub fn abyss_steps(&mut self, dt: f64, stepped: bool) {
        let p = &self.player;
        let feet = [p.x, p.y, p.z];
        if p.flying || p.in_water {
            self.ex.abyss.air = 0.0;
            return;
        }
        if !p.on_ground {
            self.ex.abyss.air += dt;
            return;
        }
        let landed = self.ex.abyss.air > 0.35;
        self.ex.abyss.air = 0.0;
        // agachado, os passos não fazem barulho (mas cair faz)
        if landed || (stepped && !self.player.sneaking) {
            self.vibrate(feet, true);
        }
    }

    /// A cada quadro: escuridão (todos) e, no anfitrião, os sons, sensores, gritadores e avisos.
    pub fn tick_abyss(&mut self, dt: f64) {
        self.ex.abyss.darkness = (self.ex.abyss.darkness - dt).max(0.0);
        if self.is_client() {
            self.ex.abyss.vibes.clear();
            return;
        }
        for w in self.ex.abyss.warnings.values_mut() {
            w.1 += dt;
            if w.1 >= WARN_DECAY && w.0 > 0 {
                w.0 -= 1;
                w.1 = WARN_REST;
            }
        }
        self.ex.abyss.warnings.retain(|_, w| w.0 > 0 || w.1 < WARN_REST);
        self.ex.abyss.shriekers.retain(|_, t| {
            *t -= dt;
            *t > 0.0
        });
        // sensores: acesos apagam, depois descansam
        let mut off = Vec::new();
        self.ex.abyss.sensors.retain(|p, t| {
            let was = *t > 0.0;
            *t -= dt;
            if was && *t <= 0.0 {
                off.push(*p);
            }
            *t > -REST
        });
        for p in off {
            if self.get(p[0], p[1], p[2]) == SENSOR_ON {
                self.set(p[0], p[1], p[2], SENSOR, 0);
            }
        }
        let vibes = std::mem::take(&mut self.ex.abyss.vibes);
        for v in vibes {
            self.hear(v);
        }
    }

    /// Os sensores perto do som acendem; se foi um jogador, os gritadores perto deles gritam.
    fn hear(&mut self, v: Vibe) {
        self.guardians_hear(v.p);
        let r = RANGE as i32;
        let (cx, cy, cz) = (v.p[0].floor() as i32, v.p[1].floor() as i32, v.p[2].floor() as i32);
        let mut lit = Vec::new();
        for x in cx - r..=cx + r {
            for z in cz - r..=cz + r {
                if !self.chunks.contains_key(&(x >> 4, z >> 4)) {
                    continue;
                }
                for y in (cy - r).max(0)..=cy + r {
                    if self.get(x, y, z) != SENSOR {
                        continue;
                    }
                    let d = [x as f64 + 0.5 - v.p[0], y as f64 + 0.5 - v.p[1], z as f64 + 0.5 - v.p[2]];
                    if (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() > RANGE || self.ex.abyss.sensors.contains_key(&[x, y, z]) {
                        continue;
                    }
                    lit.push([x, y, z]);
                }
            }
        }
        for p in &lit {
            self.ex.abyss.sensors.insert(*p, ACTIVE);
            let rot = self.rotation_at(p[0], p[1], p[2]);
            self.set(p[0], p[1], p[2], SENSOR_ON, rot);
            let at = [p[0] as f64 + 0.5, p[1] as f64 + 0.6, p[2] as f64 + 0.5];
            self.sfx("eco_sensor", at, 0.8);
            self.echo_bits(at, false);
        }
        if v.who == -1 || lit.is_empty() {
            return;
        }
        // gritadores a até 8 blocos de um sensor que acendeu
        let mut found: HashSet<[i32; 3]> = HashSet::new();
        for s in &lit {
            for x in s[0] - r..=s[0] + r {
                for z in s[2] - r..=s[2] + r {
                    for y in (s[1] - r).max(0)..=s[1] + r {
                        if self.get(x, y, z) == SHRIEKER {
                            let d = [(x - s[0]) as f64, (y - s[1]) as f64, (z - s[2]) as f64];
                            if (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= RANGE {
                                found.insert([x, y, z]);
                            }
                        }
                    }
                }
            }
        }
        let mut list: Vec<[i32; 3]> = found.into_iter().collect();
        list.sort();
        for p in list {
            if self.shriek(p, v.who, v.p) {
                break; // um grito por som basta
            }
        }
    }

    /// O gritador grita (se não gritou há pouco). Se nasceu com o mundo, avisa o Abismo sobre quem fez o som.
    /// Devolve true se gritou.
    fn shriek(&mut self, p: [i32; 3], who: i64, noise: [f64; 3]) -> bool {
        if self.ex.abyss.shriekers.contains_key(&p) {
            return false;
        }
        let natural = self.rotation_at(p[0], p[1], p[2]) & NATURAL != 0;
        let name = if who == -2 {
            Some(self.player_name.clone())
        } else {
            self.net.as_ref().and_then(|n| n.remotes.values().find(|r| r.conn == Some(who as usize)).map(|r| r.name.clone()))
        };
        let Some(name) = name else { return false };
        let rest = self.ex.abyss.warnings.get(&name).map_or(false, |w| w.1 < WARN_REST);
        if natural && rest {
            return false; // calma depois de um aviso
        }
        self.ex.abyss.shriekers.insert(p, SHRIEK_REST);
        let at = [p[0] as f64 + 0.5, p[1] as f64 + 0.6, p[2] as f64 + 0.5];
        self.shriek_fx(at);
        if let Some(n) = &self.net {
            n.send(crate::net::Out::new(crate::net::ABYSS).i(0).f(at[0]).f(at[1]).f(at[2]), None);
        }
        if !natural {
            return true;
        }
        let w = self.ex.abyss.warnings.entry(name).or_insert((0, 0.0));
        let was = w.0;
        w.0 = (w.0 + 1).min(MAX_WARN);
        w.1 = 0.0;
        // depois de 3 avisos, o próximo chama o Guardião (se já não houver um por perto, é só mais um aviso)
        let now = w.0;
        let level = if was >= MAX_WARN && self.summon_guardian(p, noise) { SUMMON } else { now };
        if who == -2 {
            self.abyss_warned(level);
        } else if let Some(n) = &self.net {
            n.send_to(who as usize, crate::net::Out::new(crate::net::ABYSS).i(1).i(level as i32));
        }
        true
    }

    /// Som e partículas do grito (em todos os computadores).
    pub fn shriek_fx(&mut self, at: [f64; 3]) {
        self.sfx("grito", at, 1.0);
        self.echo_bits(at, true);
    }

    /// Este jogador foi notado: a tela escurece e aparece o aviso.
    pub fn abyss_warned(&mut self, level: u8) {
        self.ex.abyss.darkness = DARK_TIME;
        let msg = match level {
            1 => "Um gritador avisou o Abismo... (aviso 1 de 3)".to_string(),
            2 => "O Abismo ouviu você de novo (aviso 2 de 3)".to_string(),
            3 => "O Abismo está atento: o próximo aviso chama o Guardião Cego (aviso 3 de 3)".to_string(),
            _ => "O Guardião Cego está saindo do chão! Ele não enxerga: fique quieto ou fuja".to_string(),
        };
        self.notice(msg);
    }

    /// Quanto a tela está escura agora (0 a 1): sobe rápido, pulsa e some devagar no fim.
    pub fn darkness(&self) -> f32 {
        let t = self.ex.abyss.darkness;
        if t <= 0.0 {
            return 0.0;
        }
        let gone = DARK_TIME - t;
        let fade = (gone / 0.6).min(1.0).min(t / 2.0);
        let pulse = 0.88 + 0.12 * (self.clock_s * 2.2).sin();
        (fade * pulse) as f32
    }

    /// Bloco mudado vindo do anfitrião: o amigo também ouve o sensor acender.
    pub fn abyss_block_fx(&mut self, x: i32, y: i32, z: i32, b: Block) {
        if b == SENSOR_ON {
            let at = [x as f64 + 0.5, y as f64 + 0.6, z as f64 + 0.5];
            self.sfx("eco_sensor", at, 0.8);
            self.echo_bits(at, false);
        }
    }

    /// Sensor aceso esquecido (o mundo foi salvo com ele aceso): o sorteio de blocos apaga.
    pub fn abyss_random_tick(&mut self, b: Block, x: i32, y: i32, z: i32) {
        if b == SENSOR_ON && !self.ex.abyss.sensors.contains_key(&[x, y, z]) {
            self.set(x, y, z, SENSOR, 0);
        }
    }

    /// Uma criatura morreu em `pos`: se houver lodo-eco perto, ele bebe a experiência e se espalha. Devolve true
    /// se bebeu (a experiência não vai para o jogador); sem pedra exposta para cobrir, não bebe.
    pub fn sculk_feed(&mut self, pos: [f64; 3], xp: i32) -> bool {
        if self.is_client() {
            return false;
        }
        let c = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
        let mut start = None;
        'find: for r in 0..=5 {
            for x in c[0] - r..=c[0] + r {
                for y in c[1] - r..=c[1] + r {
                    for z in c[2] - r..=c[2] + r {
                        if (x - c[0]).abs().max((y - c[1]).abs()).max((z - c[2]).abs()) == r && self.get(x, y, z) == SCULK {
                            start = Some([x, y, z]);
                            break 'find;
                        }
                    }
                }
            }
        }
        let Some(start) = start else { return false };
        let full = 3 + xp.max(0) * 2;
        let mut charge = full;
        let mut q = VecDeque::from([start]);
        let mut seen = HashSet::from([start]);
        let sides = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];
        while let Some(p) = q.pop_front() {
            if charge <= 0 {
                break;
            }
            for d in sides {
                let n = [p[0] + d.0, p[1] + d.1, p[2] + d.2];
                if (n[0] - c[0]).abs() > 8 || (n[1] - c[1]).abs() > 8 || (n[2] - c[2]).abs() > 8 || !seen.insert(n) {
                    continue;
                }
                let b = self.get(n[0], n[1], n[2]);
                if b == SCULK {
                    q.push_back(n);
                    continue;
                }
                if !coverable(b) || charge <= 0 {
                    continue;
                }
                let open = sides.iter().any(|e| self.get(n[0] + e.0, n[1] + e.1, n[2] + e.2) == AIR);
                if !open {
                    continue;
                }
                self.set(n[0], n[1], n[2], SCULK, 0);
                self.block_bits(SCULK, n[0], n[1], n[2], 4);
                charge -= 1;
                q.push_back(n);
                // às vezes nasce um sensor em cima do lodo novo
                if self.get(n[0], n[1] + 1, n[2]) == AIR && self.rng.next() < 0.05 {
                    self.set(n[0], n[1] + 1, n[2], SENSOR, 0);
                }
            }
        }
        // sem pedra nova para cobrir (tudo em volta já é lodo), a experiência fica com o jogador
        charge < full
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::DEEP;

    #[test]
    fn abismo_so_nos_mundos_novos() {
        for b in SCULK..=SHRIEKER {
            assert!(!block::info(b).name.is_empty(), "bloco {b}");
        }
        assert_eq!(block::block_of_item(554), SENSOR);
        assert!(block::light(SENSOR_ON) > block::light(SENSOR));
        let old = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: false };
        let g = Generator { seed: 2024, biome_scale: 2.0, lift: DEEP, modern: true, climate: true };
        // acha um pedaço bem no meio de um Abismo
        let mut spot = None;
        'look: for cx in -40..40 {
            for cz in -40..40 {
                if g.abyss(cx * 16 + 8, cz * 16 + 8) > 0.7 {
                    spot = Some((cx, cz));
                    break 'look;
                }
            }
        }
        let (cx, cz) = spot.expect("nenhum Abismo perto da origem");
        let count = |c: &Chunk, b: Block| c.blocks.iter().filter(|&&x| x == b).count();
        let (mut sculk, mut sensors, mut shriekers, mut natural) = (0, 0, 0, 0);
        for dx in -1..=1 {
            for dz in -1..=1 {
                let c = g.generate(cx + dx, cz + dz);
                sculk += count(&c, SCULK);
                sensors += count(&c, SENSOR);
                shriekers += count(&c, SHRIEKER);
                natural += c.rot.iter().filter(|(i, r)| c.blocks[**i as usize] == SHRIEKER && **r & NATURAL != 0).count();
                // nada de Abismo fora da faixa da ardósia
                for (i, &b) in c.blocks.iter().enumerate() {
                    if b == SCULK || b == SENSOR || b == SHRIEKER {
                        let y = i as i32 & 127;
                        assert!((LOW..=HIGH + 1).contains(&y), "lodo em y {y}");
                    }
                }
                let o = old.generate(cx + dx, cz + dz);
                assert_eq!(count(&o, SCULK) + count(&o, SENSOR) + count(&o, SHRIEKER), 0);
            }
        }
        assert!(sculk > 300, "pouco lodo-eco: {sculk}");
        assert!(sensors >= 3, "poucos sensores: {sensors}");
        assert_eq!(shriekers, natural, "todo gritador gerado avisa");
    }

    #[test]
    fn lodo_cobre_so_pedra() {
        assert!(coverable(block::DEEPSLATE) && coverable(crate::trial::TUFF));
        assert!(!coverable(SCULK) && !coverable(block::AIR) && !coverable(8));
    }
}
