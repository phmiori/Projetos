//! Vento e veneno (Grande Atualização, fase 5, parte 2): as rajadas de vento (do Redemoinho, do jogador e das
//! armadilhas), o veneno (o primeiro efeito com tempo do jogo), o Martelo de Queda e os lançadores dos Salões.
//!
//! Rajada de vento: voa reto e estoura ao bater num bloco, numa criatura ou num jogador; o estouro empurra quem
//! estiver a até 2,6 blocos (mais forte perto) e zera a queda de quem foi jogado para cima, então a rajada atirada
//! no chão serve para saltar alto. Todos os computadores da LAN simulam todas as rajadas (são previsíveis); cada um
//! empurra só o próprio jogador, e o anfitrião empurra as criaturas.
//!
//! Veneno: tira 1 de vida a cada 1,25 s enquanto durar, mas nunca o último coração. Os corações ficam verdes.
//!
//! Martelo de Queda (núcleo pesado em cima de uma haste de vento): dano 6 e, batendo enquanto cai, mais 4 por bloco
//! de queda nos 3 primeiros, 2 nos 5 seguintes e 1 nos outros; o golpe anula o dano da queda e empurra quem está
//! em volta.
use crate::block::{self, Block, DIR_X, DIR_Z};
use crate::mob;
use crate::Game;

pub const CHARGE: i32 = 547;
pub const ROD: i32 = 548;
pub const CORE: i32 = 549;
pub const HAMMER: i32 = 550;
pub const ARROW_TRAP: Block = 589;
pub const WIND_TRAP: Block = 590;
/// Segundos de veneno da flecha do esqueleto do brejo.
pub const POISON_ARROW: f64 = 4.0;
const GUST_SPEED: f64 = 15.0;
const RADIUS: f64 = 2.6;
/// Bit do byte de estado do lançador: "estava com sinal" (dispara só na subida)
const WAS_ON: u8 = 0x40;

/// Uma rajada de vento voando.
#[derive(Clone)]
pub struct Gust {
    pub p: [f64; 3],
    pub v: [f64; 3],
    /// quem atirou: id da criatura (>= 0), -1 este jogador, -2 um amigo, -3 armadilha
    pub owner: i32,
    pub life: f64,
}

#[derive(Default)]
pub struct Effects {
    /// segundos de veneno que faltam
    pub poison: f64,
    tick: f64,
}

/// Bônus do Martelo de Queda para uma queda de `d` blocos.
pub fn smash_bonus(d: f64) -> f64 {
    if d <= 1.5 {
        return 0.0;
    }
    let d = d.floor();
    4.0 * d.min(3.0) + 2.0 * (d - 3.0).clamp(0.0, 5.0) + (d - 8.0).max(0.0)
}

impl Game {
    // ------------------------------------------------------------------ veneno
    /// Envenena o jogador por `secs` segundos (o maior tempo vale).
    pub fn poison(&mut self, secs: f64) {
        if self.creative || self.health <= 0.0 {
            return;
        }
        if self.ex.effects.poison <= 0.0 {
            self.notice("Você foi envenenado!".into());
            self.ex.effects.tick = 0.0;
        }
        self.ex.effects.poison = self.ex.effects.poison.max(secs);
    }

    /// Um passo dos efeitos (chamado pela sobrevivência).
    pub fn tick_effects(&mut self, dt: f64) {
        let e = &mut self.ex.effects;
        if e.poison <= 0.0 {
            return;
        }
        e.poison -= dt;
        e.tick += dt;
        if e.tick >= 1.25 {
            e.tick -= 1.25;
            if self.health > 1.0 {
                self.damage(1.0_f64.min(self.health - 1.0));
            }
        }
        if self.rng.next() < dt * 4.0 {
            let p = [self.player.x + (self.rng.next() - 0.5) * 0.8, self.player.y + 0.4 + self.rng.next() * 1.2, self.player.z + (self.rng.next() - 0.5) * 0.8];
            self.hit_bits(p, 0x5E9A2A, 1);
        }
    }

    pub fn poisoned(&self) -> bool {
        self.ex.effects.poison > 0.0
    }

    // ------------------------------------------------------------------ rajadas de vento
    /// Uma rajada nova; `share` avisa os outros da LAN.
    pub fn launch_gust(&mut self, p: [f64; 3], v: [f64; 3], owner: i32, share: bool) {
        self.ex.gusts.push(Gust { p, v, owner, life: 4.0 });
        if share {
            if let Some(n) = &self.net {
                // para os outros, a rajada deste jogador é "de um amigo"
                let o = if owner == -1 { -2 } else { owner };
                n.send(crate::net::Out::new(crate::net::GUST).f(p[0]).f(p[1]).f(p[2]).f(v[0]).f(v[1]).f(v[2]).i(o), None);
            }
        }
        self.sfx("arco_disparo", p, 0.5);
    }

    /// Botão direito com a rajada de vento na mão: atira para onde olha (no chão, para saltar alto).
    pub fn use_wind_charge(&mut self) -> bool {
        if self.inv.s[self.slot].id != CHARGE {
            return false;
        }
        if self.ex.wind_cd > 0.0 {
            return true;
        }
        self.ex.wind_cd = 0.5;
        let f = self.forward();
        let d = [f[0] as f64, f[1] as f64, f[2] as f64];
        let e = self.eye();
        let p = [e[0] as f64 + d[0] * 0.4, e[1] as f64 + d[1] * 0.4, e[2] as f64 + d[2] * 0.4];
        self.launch_gust(p, [d[0] * GUST_SPEED, d[1] * GUST_SPEED, d[2] * GUST_SPEED], -1, true);
        if !self.creative {
            self.inv.take_one(self.slot);
        }
        true
    }

    /// O Redemoinho atira uma rajada de `from` em direção a `at`.
    pub fn shoot_gust(&mut self, from: [f64; 3], at: [f64; 3], owner: i32) {
        let d = [at[0] - from[0], at[1] - from[1], at[2] - from[2]];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.01);
        let v = [d[0] / l * GUST_SPEED * 0.8, d[1] / l * GUST_SPEED * 0.8, d[2] / l * GUST_SPEED * 0.8];
        let p = [from[0] + d[0] / l * 0.6, from[1], from[2] + d[2] / l * 0.6];
        self.launch_gust(p, v, owner, true);
    }

    /// As rajadas voam e estouram.
    pub fn update_gusts(&mut self, dt: f64) {
        self.ex.wind_cd -= dt;
        // pulo com a própria rajada: enquanto estiver acima do estouro, a queda não conta
        if let Some((wy, t)) = self.ex.wind_jump {
            let t = t + dt;
            if (self.player.on_ground && t > 0.25) || self.player.flying || self.player.in_water {
                self.ex.wind_jump = None;
            } else {
                self.ex.wind_jump = Some((wy, t));
                if self.player.y >= wy - 0.5 {
                    self.player.fall_dist = 0.0;
                }
            }
        }
        if self.ex.gusts.is_empty() {
            return;
        }
        let mut gusts = std::mem::take(&mut self.ex.gusts);
        let mut bursts: Vec<([f64; 3], i32, bool, Option<i32>)> = Vec::new();
        gusts.retain_mut(|g| {
            g.life -= dt;
            if g.life <= 0.0 {
                return false;
            }
            let steps = 4;
            for _ in 0..steps {
                let prev = g.p;
                for k in 0..3 {
                    g.p[k] += g.v[k] * dt / steps as f64;
                }
                if block::solid(self.get(g.p[0].floor() as i32, g.p[1].floor() as i32, g.p[2].floor() as i32)) {
                    bursts.push((prev, g.owner, false, None));
                    return false;
                }
                if let Some(m) = self.mobs.iter().find(|m| {
                    m.id != g.owner && m.health > 0.0 && (g.p[0] - m.body.x).abs() < m.body.hw + 0.2 && (g.p[2] - m.body.z).abs() < m.body.hw + 0.2 && g.p[1] > m.body.y && g.p[1] < m.body.y + m.body.h
                }) {
                    bursts.push((g.p, g.owner, false, Some(m.id)));
                    return false;
                }
                let pl = &self.player;
                if g.owner != -1 && (g.p[0] - pl.x).abs() < pl.hw + 0.2 && (g.p[2] - pl.z).abs() < pl.hw + 0.2 && g.p[1] > pl.y && g.p[1] < pl.y + pl.h {
                    bursts.push((g.p, g.owner, true, None));
                    return false;
                }
            }
            true
        });
        gusts.append(&mut self.ex.gusts);
        self.ex.gusts = gusts;
        for (p, owner, me, mob_hit) in bursts {
            self.gust_burst(p, owner, me, mob_hit);
        }
    }

    /// Estouro de uma rajada em `c`: empurra este jogador e (no anfitrião) as criaturas.
    fn gust_burst(&mut self, c: [f64; 3], owner: i32, hit_me: bool, mob_hit: Option<i32>) {
        for _ in 0..3 {
            self.smoke(c);
        }
        self.hit_bits(c, 0xE6F0FF, 18);
        self.sfx("explosao", c, 0.22);
        self.vibrate(c, false);
        // a rajada da própria pessoa conta do ponto do corpo mais perto (no chão, embaixo dos pés, é o pulo alto)
        let own = owner == -1;
        let cy = if own { c[1].clamp(self.player.y, self.player.y + self.player.h) } else { self.player.y + 0.9 };
        let d = [self.player.x - c[0], cy - c[1], self.player.z - c[2]];
        let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if dist < RADIUS && self.health > 0.0 && self.ex.riding.is_none() {
            let k = 1.0 - dist / RADIUS;
            let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
            let (hx, hz) = if flat > 0.05 { (d[0] / flat, d[2] / flat) } else { (0.0, 0.0) };
            let side = if own { 8.0 } else { 11.0 };
            self.player.vx += hx * side * k;
            self.player.vz += hz * side * k;
            self.player.vy = self.player.vy.max(if own { 6.0 + 15.0 * k } else { 6.0 + 13.0 * k });
            self.player.fall_dist = 0.0;
            if own {
                self.ex.wind_jump = Some((c[1], 0.0));
            }
            if hit_me && owner >= 0 && !self.creative {
                self.hit(1.0);
            }
        }
        if self.is_client() {
            return;
        }
        let breeze = owner >= 0 && self.mobs.iter().any(|m| m.id == owner && m.t == mob::BREEZE);
        for m in self.mobs.iter_mut() {
            if m.id == owner || (breeze && m.t == mob::BREEZE) || m.health <= 0.0 {
                continue;
            }
            let d = [m.body.x - c[0], m.body.y + m.body.h * 0.5 - c[1], m.body.z - c[2]];
            let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if dist >= RADIUS {
                continue;
            }
            let k = 1.0 - dist / RADIUS;
            let (hx, hz) = if dist > 0.05 { (d[0] / dist, d[2] / dist) } else { (0.0, 0.0) };
            m.body.vx += hx * 9.0 * k;
            m.body.vz += hz * 9.0 * k;
            m.body.vy = m.body.vy.max(5.0 + 9.0 * k);
            m.body.fall_dist = 0.0;
            if mob_hit == Some(m.id) && owner < 0 {
                m.damage(1.0);
            }
        }
    }

    pub fn draw_gusts(&self, ui: &mut crate::ui::Ui) {
        for (i, g) in self.ex.gusts.iter().enumerate() {
            // uma bolinha de vento girando, com um anel em volta
            let a = (4.0 - g.life) * 9.0 + i as f64;
            for (r, h, col) in [(0.16, 0.16, [0.92, 0.96, 1.0, 1.0]), (0.28, 0.05, [0.72, 0.84, 0.98, 1.0])] {
                let (ca, sa) = ((a.cos() * r) as f32, (a.sin() * r) as f32);
                let p = [g.p[0] as f32, g.p[1] as f32, g.p[2] as f32];
                let h = h as f32;
                let corner = |i: usize| -> [f32; 3] {
                    let (u, v) = (if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 });
                    [p[0] + u * ca - v * sa, p[1] + if i & 2 == 0 { -h } else { h }, p[2] + u * sa + v * ca]
                };
                const FACES: [[usize; 4]; 6] = [[1, 3, 7, 5], [0, 4, 6, 2], [2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [0, 2, 3, 1]];
                for f in FACES {
                    ui.solid_quad([corner(f[0]), corner(f[1]), corner(f[2]), corner(f[3])], col);
                }
            }
        }
    }

    // ------------------------------------------------------------------ Martelo de Queda
    /// O golpe com o martelo caindo: o bônus da queda, a queda anulada e o empurrão em volta. Devolve o bônus.
    pub fn hammer_smash(&mut self, target: usize) -> f64 {
        if self.inv.s[self.slot].id != HAMMER || self.player.flying || self.player.on_ground {
            return 0.0;
        }
        let bonus = smash_bonus(self.player.fall_dist);
        if bonus <= 0.0 {
            return 0.0;
        }
        self.player.fall_dist = 0.0;
        self.player.vy = self.player.vy.max(3.0);
        let t = &self.mobs[target];
        let c = [t.body.x, t.body.y, t.body.z];
        let id = t.id;
        self.hit_bits([c[0], c[1] + 0.2, c[2]], 0xBFA88A, 30);
        self.sfx("explosao", c, 0.45);
        if !self.is_client() {
            for m in self.mobs.iter_mut().filter(|m| m.id != id && m.health > 0.0 && !m.tamed) {
                let (dx, dz) = (m.body.x - c[0], m.body.z - c[2]);
                let d = (dx * dx + dz * dz).sqrt();
                if d < 3.5 && (m.body.y - c[1]).abs() < 2.0 {
                    let k = 1.0 - d / 3.5;
                    m.body.vx += dx / d.max(0.1) * 8.0 * k;
                    m.body.vz += dz / d.max(0.1) * 8.0 * k;
                    m.body.vy = m.body.vy.max(4.0 + 4.0 * k);
                }
            }
        }
        bonus
    }

    // ------------------------------------------------------------------ armadilhas
    /// Lançador recebeu ou perdeu o sinal de energia: dispara na subida (flecha ou rajada, pela frente).
    pub fn trap_react(&mut self, b: Block, p: [i32; 3], on: bool) -> Option<u8> {
        let rot = self.rotation_at(p[0], p[1], p[2]);
        let was = rot & WAS_ON != 0;
        if on == was {
            return None;
        }
        if on {
            let f = (rot & 3) as usize;
            let (fx, fz) = (DIR_X[f] as f64, DIR_Z[f] as f64);
            let s = [p[0] as f64 + 0.5 + fx * 0.7, p[1] as f64 + 0.5, p[2] as f64 + 0.5 + fz * 0.7];
            let side = (self.rng.next() - 0.5) * 0.06;
            if b == ARROW_TRAP {
                let v = [fx * 22.0 + fz * side * 22.0, 1.2, fz * 22.0 + fx * side * 22.0];
                self.spawn_arrow(crate::mobs::Arrow::new(s, v, 3.0, -2, false), -1);
            } else {
                self.launch_gust(s, [fx * GUST_SPEED, 0.0, fz * GUST_SPEED], -3, true);
            }
            self.hit_bits(s, 0xD8D0C0, 6);
        }
        Some(if on { rot | WAS_ON } else { rot & !WAS_ON })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn martelo_e_vento() {
        assert_eq!(smash_bonus(1.0), 0.0);
        assert_eq!(smash_bonus(2.0), 8.0);
        assert_eq!(smash_bonus(3.0), 12.0);
        assert_eq!(smash_bonus(8.0), 22.0);
        assert_eq!(smash_bonus(10.0), 24.0);
        assert_eq!(crate::items::damage(HAMMER), 6.0);
        assert!(crate::items::is_durable(HAMMER));
        assert_eq!(crate::items::match_recipe(&[CORE, 0, 0, ROD, 0, 0, 0, 0, 0], 3).map(|r| r.out), Some(HAMMER));
        assert_eq!(crate::items::match_recipe(&[ROD, 0, 0, 0, 0, 0, 0, 0, 0], 3).map(|r| (r.out, r.count)), Some((CHARGE, 4)));
        for b in [ARROW_TRAP, WIND_TRAP] {
            assert!(block::info(b).rotatable && !block::info(b).name.is_empty());
        }
        assert_eq!(mob::info(mob::BREEZE).name, "Redemoinho");
        assert_eq!(mob::info(mob::BOGGED).name, "Esqueleto do brejo");
        let mut r = crate::survival::Rng::new();
        let b = mob::Mob::new(mob::BREEZE, 0.0, 0.0, 0.0, 1, &mut r);
        assert!(b.hostile() && b.drops(&mut r).iter().all(|d| d.0 == ROD));
    }
}
