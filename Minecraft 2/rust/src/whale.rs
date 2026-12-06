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
//! **Parte 2, LAN:** 4 lugares nas costas. Quem sobe primeiro guia; os outros 3 sentam atrás e só vão junto. Quando
//! o piloto desce, os de trás andam um lugar para a frente e o primeiro passa a guiar. Quem decide os lugares e move
//! a baleia é o anfitrião: o amigo que guia manda o rumo (RIDE 3) 20 vezes por segundo; os amigos recebem a posição
//! 10 vezes por segundo e a baleia desliza entre uma e outra (`glide`). Quem desce no ar abre o paraquedas (os
//! outros veem o paraquedas aberto).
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
/// Lugares nas costas, em losango (para a frente a partir do meio, para a direita): o piloto na frente, dois lado a
/// lado atrás dele e o último no fundo; assim quem senta atrás enxerga por cima do ombro de quem está na frente.
pub const SEATS: [(f64, f64); 4] = [(0.8, 0.0), (-0.1, 0.55), (-0.1, -0.55), (-1.0, 0.0)];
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
    /// No mundo de outro, o pedido vai para o anfitrião (o item já sai daqui, como ele vai decidir).
    pub fn use_on_whale(&mut self, i: usize) -> bool {
        let st = self.inv.s[self.slot];
        let held = if st.empty() { 0 } else { st.id };
        let sneak = self.player.sneaking;
        if self.is_client() {
            let m = &self.mobs[i];
            let id = m.id;
            if !self.creative {
                if m.is_baby() && held == crate::explore::WATER_BUCKET {
                    self.inv.s[self.slot] = Stack::new(crate::explore::BUCKET, 1, 0);
                } else if !m.is_baby() && !m.harness && held == HARNESS {
                    self.inv.take_one(self.slot);
                }
            }
            self.ex.left_at = -10.0;
            if let Some(n) = &self.net {
                n.send(crate::net::Out::new(crate::net::RIDE).i(1).i(id).i(held).bo(sneak), None);
            }
            return true;
        }
        let me = self.me();
        let r = self.whale_action(i, me, held, sneak);
        match r {
            Ride::Soak if !self.creative => self.inv.s[self.slot] = Stack::new(crate::explore::BUCKET, 1, 0),
            Ride::Harness if !self.creative => self.inv.take_one(self.slot),
            _ => {}
        }
        if let Some(msg) = r.message() {
            self.notice(msg.into());
        }
        true
    }

    /// Anfitrião: o que o botão direito de `who` (com `held` na mão, agachado ou não) faz na baleia `i`.
    pub fn whale_action(&mut self, i: usize, who: i32, held: i32, sneak: bool) -> Ride {
        let m = &mut self.mobs[i];
        let at = [m.body.x, m.body.y + 1.0, m.body.z];
        if m.is_baby() {
            if held != crate::explore::WATER_BUCKET {
                return Ride::Small;
            }
            m.baby = (m.baby - SOAK).max(0.01);
            self.hit_bits(at, 0xBFE4FF, 16);
            self.sfx("respingo", at, 0.8);
            return Ride::Soak;
        }
        if !m.harness {
            if held != HARNESS {
                return Ride::NeedHarness;
            }
            m.harness = true;
            self.sfx("colocar", at, 0.9);
            return Ride::Harness;
        }
        if sneak && held == 0 {
            // Shift + mão vazia: tira o arreio (com a baleia vazia)
            if m.seated.iter().any(|&s| s >= 0) {
                return Ride::Busy;
            }
            m.harness = false;
            self.spawn_drop(Stack::new(HARNESS, 1, 0), at, [0.0, 3.0, 0.0], 0.4);
            self.sfx("colocar", at, 0.7);
            return Ride::Unharness;
        }
        match sit(m, who) {
            Some(k) => {
                self.sfx("baleia", at, 0.7);
                self.send_seats(i);
                Ride::Sit(k)
            }
            None => Ride::Full,
        }
    }

    /// O número deste jogador na LAN (0 = anfitrião ou sozinho).
    pub fn me(&self) -> i32 {
        self.net.as_ref().map_or(0, |n| n.my_id)
    }

    /// Anfitrião: conta a todos quem está em cada lugar da baleia `i`.
    pub fn send_seats(&self, i: usize) {
        let Some(n) = &self.net else { return };
        if !n.is_host() {
            return;
        }
        let m = &self.mobs[i];
        let mut o = crate::net::Out::new(crate::net::RIDE).i(0).i(m.id);
        for s in m.seated {
            o = o.i(s);
        }
        n.send(o, None);
    }

    /// Anfitrião: um amigo saiu do mundo ou desceu: o lugar dele fica vago (os de trás andam para a frente).
    pub fn leave_whale(&mut self, who: i32, only: Option<i32>) {
        for i in 0..self.mobs.len() {
            let m = &mut self.mobs[i];
            if m.t != WHALE || only.map_or(false, |id| id != m.id) {
                continue;
            }
            if stand(m, who) {
                self.send_seats(i);
            }
        }
    }

    fn mounted(&self) -> Option<usize> {
        let id = self.ex.mount?;
        self.mobs.iter().position(|m| m.id == id && m.t == WHALE && m.health > 0.0)
    }

    /// Antes da física: quem guia transforma as teclas no rumo da baleia (no anfitrião direto; no amigo, mandando
    /// ao anfitrião 20 vezes por segundo). Devolve true se está montado (o jogador não anda sozinho neste quadro).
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
        if self.ex.seat != 0 {
            return true; // sentado atrás: só vai junto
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
        let st = [mx * FLY, vy, mz * FLY, self.player.yaw];
        if self.is_client() {
            let now = self.start.elapsed().as_secs_f64();
            if now - self.ex.steer_sent >= 0.05 {
                self.ex.steer_sent = now;
                if let Some(n) = &self.net {
                    n.send(crate::net::Out::new(crate::net::RIDE).i(3).i(self.mobs[i].id).f(st[0]).f(st[1]).f(st[2]).f(st[3]), None);
                }
            }
        } else {
            self.mobs[i].steer = Some(st);
        }
        true
    }

    /// Anfitrião, antes das criaturas: a baleia guiada por um amigo segue o último rumo que ele mandou (sem notícia
    /// há meio segundo, para no ar); de vez em quando repete a lista de lugares (para quem acabou de chegar).
    pub fn drive_whales(&mut self, dt: f64) {
        if self.is_client() {
            return;
        }
        let me = self.me();
        let now = self.start.elapsed().as_secs_f64();
        self.ex.seats_timer -= dt;
        let resend = self.ex.seats_timer <= 0.0;
        if resend {
            self.ex.seats_timer = 1.0;
        }
        for i in 0..self.mobs.len() {
            let m = &mut self.mobs[i];
            if m.t != WHALE || m.seated[0] < 0 {
                continue;
            }
            if m.seated[0] != me {
                let st = match self.ex.whale_steer.get(&m.id) {
                    Some((st, at)) if now - at < 0.5 => *st,
                    _ => [0.0, 0.0, 0.0, m.yaw],
                };
                m.steer = Some(st);
            }
            if resend {
                self.send_seats(i);
            }
        }
    }

    /// Desce da baleia (no ar, abre o paraquedas).
    pub fn dismount(&mut self) {
        let me = self.me();
        if let Some(i) = self.mounted() {
            let id = self.mobs[i].id;
            if self.is_client() {
                stand(&mut self.mobs[i], me);
                if let Some(n) = &self.net {
                    n.send(crate::net::Out::new(crate::net::RIDE).i(2).i(id), None);
                }
            } else {
                self.mobs[i].steer = None;
                self.leave_whale(me, Some(id));
            }
        }
        self.ex.mount = None;
        self.ex.seat = 0;
        self.ex.left_at = self.start.elapsed().as_secs_f64();
        self.player.vy = 0.0;
        self.player.fall_dist = 0.0;
        if !self.creative {
            self.ex.chute = true;
        }
    }

    /// A lista de lugares diz onde este jogador está: sobe, troca de lugar (o de trás vira piloto quando o da frente
    /// desce) ou, se não está mais em nenhuma, desce.
    fn check_seat(&mut self) {
        let me = self.me();
        let found = self.mobs.iter().find_map(|m| if m.t == WHALE && m.health > 0.0 { m.seated.iter().position(|&s| s == me).map(|k| (m.id, k)) } else { None });
        match found {
            Some((id, k)) if self.ex.mount == Some(id) => {
                if k == 0 && self.ex.seat != 0 {
                    self.notice("Agora você guia a baleia: W/A/S/D, Espaço sobe, Ctrl desce".into());
                }
                self.ex.seat = k;
            }
            Some((id, k)) => {
                // o amigo acabou de descer e a lista ainda não chegou atualizada: espera
                if self.is_client() && self.start.elapsed().as_secs_f64() - self.ex.left_at < 1.5 {
                    return;
                }
                self.ex.mount = Some(id);
                self.ex.seat = k;
                self.ex.chute = false;
                self.ex.riding = None;
                self.player.flying = false;
            }
            None if self.ex.mount.is_some() => self.dismount(),
            None => {}
        }
    }

    /// Onde fica o lugar `seat` da baleia, no mundo.
    pub fn seat_pos(m: &Mob, seat: usize) -> [f64; 3] {
        let k = if m.is_baby() { crate::breeding::BABY_SCALE } else { 1.0 };
        let (fwd, side) = SEATS[seat.min(3)];
        let (s, c) = (m.yaw.sin(), m.yaw.cos());
        [m.body.x + (s * fwd - c * side) * k, m.body.y + SEAT_Y * k, m.body.z + (c * fwd + s * side) * k]
    }

    /// Quem está sentado em alguma baleia (número do jogador) e onde fica o lugar dele.
    pub fn seated_players(&self) -> Vec<(i32, [f64; 3])> {
        let mut v = Vec::new();
        for m in self.mobs.iter().filter(|m| m.t == WHALE) {
            for (k, &s) in m.seated.iter().enumerate() {
                if s >= 0 {
                    v.push((s, Self::seat_pos(m, k)));
                }
            }
        }
        v
    }

    /// Depois das criaturas: quem está montado vai junto (no seu lugar); o paraquedas segura a queda.
    pub fn carry_riders(&mut self) {
        self.check_seat();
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
        let p = Self::seat_pos(&self.mobs[i], self.ex.seat);
        (self.player.x, self.player.y, self.player.z) = (p[0], p[1], p[2]);
        (self.player.vx, self.player.vy, self.player.vz, self.player.fall_dist) = (0.0, 0.0, 0.0, 0.0);
        self.player.on_ground = false;
        self.player.crawl_swim = false;
        self.player.h = crate::physics::H;
        self.player.head_in_water = false;
    }
}

/// O resultado do botão direito na baleia.
#[derive(Debug, PartialEq)]
pub enum Ride {
    Soak,
    Small,
    Harness,
    NeedHarness,
    Unharness,
    Busy,
    Sit(usize),
    Full,
}

impl Ride {
    pub fn message(&self) -> Option<&'static str> {
        Some(match self {
            Ride::Soak | Ride::Unharness => return None,
            Ride::Small => "O filhote de baleia ainda é pequeno: um balde de água ajuda a crescer",
            Ride::Harness => "A baleia vestiu o arreio: botão direito para subir",
            Ride::NeedHarness => "A baleia precisa de um arreio (3 couros e 2 lãs)",
            Ride::Busy => "Todo mundo precisa descer da baleia antes de tirar o arreio",
            Ride::Sit(0) => "Você guia: W/A/S/D voa para onde você olha, Espaço sobe, Ctrl desce, Shift desce da baleia",
            Ride::Sit(_) => "Você sentou atrás: quem está na frente guia; Shift desce da baleia",
            Ride::Full => "A baleia já está cheia (4 lugares)",
        })
    }
}

/// Senta `who` no primeiro lugar vago (ou devolve o lugar em que já está). None se a baleia está cheia.
pub fn sit(m: &mut Mob, who: i32) -> Option<usize> {
    if let Some(k) = m.seated.iter().position(|&s| s == who) {
        return Some(k);
    }
    let k = m.seated.iter().position(|&s| s < 0)?;
    m.seated[k] = who;
    Some(k)
}

/// Tira `who` da baleia; os de trás andam um lugar para a frente (o primeiro vira piloto). True se estava nela.
pub fn stand(m: &mut Mob, who: i32) -> bool {
    if !m.seated.contains(&who) {
        return false;
    }
    let mut v: Vec<i32> = m.seated.iter().copied().filter(|&s| s >= 0 && s != who).collect();
    v.resize(4, -1);
    m.seated = [v[0], v[1], v[2], v[3]];
    true
}

/// A baleia na rede: o arreio (quem está em cada lugar vai à parte, no RIDE 0).
pub fn anim(m: &Mob) -> f64 {
    m.harness as i32 as f64
}

pub fn apply_anim(m: &mut Mob, a: f64) {
    m.harness = a as i32 & 1 != 0;
}

/// Atraso da baleia na tela do amigo (segundos): ela anda entre posições já recebidas, sem adivinhar.
const BEHIND: f64 = 0.15;

/// No amigo da LAN, a cada quadro: a baleia fica onde estava no relógio do anfitrião `host_now` menos um atraso
/// pequeno, entre as duas posições recebidas em volta desse instante (sem saltos quando os pacotes chegam juntos).
pub fn glide(m: &mut Mob, host_now: f64) {
    let h = &m.net_hist;
    let Some(last) = h.last() else { return };
    let t = host_now - BEHIND;
    let p = match h.iter().position(|s| s.0 >= t) {
        Some(0) => h[0].1,
        Some(k) => lerp(&h[k - 1], &h[k], t),
        // atrasou: continua no mesmo rumo por até 0,2 s
        None if h.len() >= 2 => lerp(&h[h.len() - 2], last, t.min(last.0 + 0.2)),
        None => last.1,
    };
    (m.body.x, m.body.y, m.body.z, m.yaw) = (p[0], p[1], p[2], p[3]);
}

fn lerp(a: &(f64, [f64; 4]), b: &(f64, [f64; 4]), t: f64) -> [f64; 4] {
    let k = if b.0 > a.0 { (t - a.0) / (b.0 - a.0) } else { 1.0 };
    let dy = (b.1[3] - a.1[3]).sin().atan2((b.1[3] - a.1[3]).cos());
    [a.1[0] + (b.1[0] - a.1[0]) * k, a.1[1] + (b.1[1] - a.1[1]) * k, a.1[2] + (b.1[2] - a.1[2]) * k, a.1[3] + dy * k]
}

/// No amigo da LAN: chegou a posição da baleia pelo MOBS, com o relógio do anfitrião (longe demais: pula direto).
pub fn received(m: &mut Mob, p: [f64; 4], host_t: f64) {
    if let Some(l) = m.net_hist.last() {
        if host_t <= l.0 {
            return;
        }
        if (p[0] - l.1[0]).abs() + (p[1] - l.1[1]).abs() + (p[2] - l.1[2]).abs() > 12.0 {
            m.net_hist.clear();
        }
    }
    if m.net_hist.is_empty() {
        (m.body.x, m.body.y, m.body.z, m.yaw) = (p[0], p[1], p[2], p[3]);
    }
    m.net_hist.push((host_t, p));
    if m.net_hist.len() > 6 {
        m.net_hist.remove(0);
    }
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
        // os 4 lugares ficam a pelo menos 0,7 bloco um do outro
        for a in 0..4 {
            for b in a + 1..4 {
                let (p, q) = (Game::seat_pos(&m, a), Game::seat_pos(&m, b));
                assert!(((p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2)).sqrt() > 0.7, "lugares {a} e {b}");
            }
        }
    }

    #[test]
    fn quatro_lugares_e_o_de_tras_vira_piloto() {
        let mut r = Rng::new();
        let mut m = Mob::new(WHALE, 0.0, 70.0, 0.0, 1, &mut r);
        // quem sobe primeiro guia; subir de novo não ocupa outro lugar; o 5º não cabe
        assert_eq!(sit(&mut m, 0), Some(0));
        assert_eq!(sit(&mut m, 7), Some(1));
        assert_eq!(sit(&mut m, 7), Some(1));
        assert_eq!(sit(&mut m, 8), Some(2));
        assert_eq!(sit(&mut m, 9), Some(3));
        assert_eq!(sit(&mut m, 10), None);
        // o piloto desce: todos andam um lugar e o 7 passa a guiar
        assert!(stand(&mut m, 0));
        assert_eq!(m.seated, [7, 8, 9, -1]);
        assert!(!stand(&mut m, 0));
        assert!(stand(&mut m, 8));
        assert_eq!(m.seated, [7, 9, -1, -1]);
        // na tela do amigo, a baleia passa entre as posições recebidas (0,15 s atrás do anfitrião)
        received(&mut m, [0.0, 70.0, 0.0, 0.0], 10.0);
        received(&mut m, [0.7, 70.0, 0.0, 0.0], 10.1);
        received(&mut m, [1.4, 70.0, 0.0, 0.0], 10.2);
        glide(&mut m, 10.2);
        assert!((m.body.x - 0.35).abs() < 1e-9, "{}", m.body.x);
        // pacote atrasado: continua no rumo por até 0,2 s, depois espera
        glide(&mut m, 10.45);
        assert!((m.body.x - 2.1).abs() < 1e-9, "{}", m.body.x);
        glide(&mut m, 11.0);
        assert!((m.body.x - 2.8).abs() < 1e-9, "{}", m.body.x);
        // muito longe (teletransporte): pula direto
        received(&mut m, [50.0, 70.0, 0.0, 0.0], 10.3);
        assert_eq!(m.body.x, 50.0);
    }
}
