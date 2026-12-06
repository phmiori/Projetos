//! Guardião Cego (Grande Atualização, fase 6, parte 2): o chefe do Abismo Silencioso.
//!
//! Aparece quando um gritador que nasceu com o mundo avisa o Abismo pela 4ª vez sobre o mesmo jogador (os 3 avisos
//! antes dele escurecem a tela e dizem quantos faltam). Sai do chão devagar (5 s, parado e sem bater), perto do
//! gritador. Não enxerga: anda até o último som que ouviu a até 16 blocos (os mesmos sons dos sensores: passos,
//! blocos, flechas, rajadas, explosões), fareja quem está a até 6 blocos de vez em quando e sente quem encosta nele.
//! Agachado, os passos não fazem barulho; jogar uma flecha longe distrai o Guardião.
//!
//! Golpe de perto: 14 de dano (a armadura ajuda). Se o barulho veio de alguém a mais de 5 blocos, ou que ele não
//! consegue alcançar, ele para, o peito clareia por 1,7 s e solta um estrondo que atravessa paredes: 10 de dano
//! (sem armadura) em quem estiver a até 15 blocos. Depois de 60 s sem ouvir nada, cava de volta para o fundo.
//! Quem decide tudo é o anfitrião; os amigos da LAN só veem e ouvem (ABYSS 2 e 3).
use crate::mob::{Mob, BOOM_RANGE, DIG_TIME, EMERGE_TIME, GUARDIAN};
use crate::Game;

/// Até onde o Guardião ouve.
pub const HEAR: f64 = 16.0;
const BOOM_DAMAGE: f64 = 10.0;
/// Só um Guardião por vez nesta distância.
const ONE_PER: f64 = 48.0;
pub const XP: i32 = 50;

impl Game {
    /// Um som: os Guardiões que ouvem vão até ele.
    pub fn guardians_hear(&mut self, p: [f64; 3]) {
        for m in self.mobs.iter_mut().filter(|m| m.t == GUARDIAN && m.emerge <= 0.0 && m.dig <= 0.0) {
            let d = [m.body.x - p[0], m.body.y + 1.5 - p[1], m.body.z - p[2]];
            if (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= HEAR {
                m.listen = Some(p);
                m.quiet = 0.0;
            }
        }
    }

    /// O 4º aviso: o Guardião sai do chão perto do gritador e vai atrás de `noise`. Devolve false se já havia um
    /// por perto ou não achou lugar.
    pub fn summon_guardian(&mut self, shrieker: [i32; 3], noise: [f64; 3]) -> bool {
        let (sx, sz) = (shrieker[0] as f64, shrieker[2] as f64);
        if self.mobs.iter().any(|m| m.t == GUARDIAN && (m.body.x - sx).abs() < ONE_PER && (m.body.z - sz).abs() < ONE_PER) {
            return false;
        }
        for k in 0..40 {
            let a = self.rng.next() * std::f64::consts::TAU;
            let r = if k < 30 { 3.0 + self.rng.next() * 5.0 } else { 1.5 + self.rng.next() * 2.0 };
            let (x, z) = ((sx + 0.5 + a.cos() * r).floor() as i32, (sz + 0.5 + a.sin() * r).floor() as i32);
            for y in (shrieker[1] - 5..=shrieker[1] + 3).rev() {
                let floor = crate::block::solid(self.get(x, y - 1, z));
                let room = (0..3).all(|k| !crate::block::solid(self.get(x, y + k, z)) && !crate::block::is_water(self.get(x, y + k, z)));
                if !(floor && room) {
                    continue;
                }
                let at = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
                if let Some(i) = self.add_mob(GUARDIAN, at[0], at[1], at[2]) {
                    let m = &mut self.mobs[i];
                    m.emerge = EMERGE_TIME;
                    m.listen = Some(noise);
                    m.yaw = (noise[0] - at[0]).atan2(noise[2] - at[2]);
                    self.guardian_rise_fx(at);
                    if let Some(n) = &self.net {
                        n.send(crate::net::Out::new(crate::net::ABYSS).i(2).f(at[0]).f(at[1]).f(at[2]), None);
                    }
                    return true;
                }
                break;
            }
        }
        false
    }

    /// Som e pedrinhas do Guardião saindo do chão (em todos os computadores).
    pub fn guardian_rise_fx(&mut self, at: [f64; 3]) {
        self.sfx("guardiao_sai", at, 1.0);
        let (x, y, z) = (at[0].floor() as i32, at[1].floor() as i32 - 1, at[2].floor() as i32);
        let b = self.get(x, y, z);
        if b != crate::block::AIR {
            self.block_bits(b, x, y, z, 20);
        }
    }

    /// Começou a carregar o estrondo (só o som).
    pub fn guardian_charge(&mut self, m: &Mob) {
        self.sfx("estrondo_carga", [m.body.x, m.body.y + 1.6, m.body.z], 1.0);
    }

    /// O estrondo: acerta o jogador mais perto do Guardião (a até 15 blocos), através das paredes.
    pub fn sonic_boom(&mut self, from: [f64; 3]) {
        let mut best: Option<(Option<usize>, [f64; 3], f64)> = None;
        let mut consider = |who: Option<usize>, p: [f64; 3]| {
            let d = ((p[0] - from[0]).powi(2) + (p[1] + 1.0 - from[1]).powi(2) + (p[2] - from[2]).powi(2)).sqrt();
            if d <= BOOM_RANGE + 2.0 && best.map_or(true, |b| d < b.2) {
                best = Some((who, p, d));
            }
        };
        if !self.creative && self.health > 0.0 {
            consider(None, [self.player.x, self.player.y, self.player.z]);
        }
        if let Some(n) = &self.net {
            for r in n.remotes.values().filter(|r| r.has_state) {
                if let Some(c) = r.conn {
                    consider(Some(c), r.pos);
                }
            }
        }
        let to = best.map_or([from[0], from[1] - 1.0, from[2] + 6.0], |b| [b.1[0], b.1[1] + 1.0, b.1[2]]);
        self.boom_fx(from, to);
        if let Some(n) = &self.net {
            n.send(crate::net::Out::new(crate::net::ABYSS).i(3).f(from[0]).f(from[1]).f(from[2]).f(to[0]).f(to[1]).f(to[2]), None);
        }
        let Some((who, p, _)) = best else { return };
        match who {
            Some(c) => {
                if let Some(n) = &self.net {
                    n.send_to(c, crate::net::Out::new(crate::net::DAMAGE).f(BOOM_DAMAGE).f(from[0]).f(from[2]));
                }
            }
            None => {
                // o estrondo não liga para armadura nem escudo
                self.damage(BOOM_DAMAGE);
                let (kx, kz) = (p[0] - from[0], p[2] - from[2]);
                let kl = (kx * kx + kz * kz).sqrt().max(0.01);
                self.player.vx += kx / kl * 6.0;
                self.player.vz += kz / kl * 6.0;
                self.player.vy = 5.0;
            }
        }
    }

    /// Som e anéis do estrondo (em todos os computadores).
    pub fn boom_fx(&mut self, from: [f64; 3], to: [f64; 3]) {
        self.sfx("estrondo", from, 1.0);
        self.boom_bits(from, to);
    }

    /// A cada quadro, em todos: pedrinhas em volta do Guardião que sai do chão ou cava para ir embora.
    pub fn guardian_fx(&mut self, dt: f64) {
        let busy: Vec<[f64; 3]> = self.mobs.iter().filter(|m| m.t == GUARDIAN && m.sunk() > 0.02 && m.sunk() < 0.98).map(|m| [m.body.x, m.body.y, m.body.z]).collect();
        for p in busy {
            if self.rng.next() < dt * 10.0 {
                let (x, y, z) = ((p[0] + (self.rng.next() - 0.5) * 1.6).floor() as i32, p[1].floor() as i32 - 1, (p[2] + (self.rng.next() - 0.5) * 1.6).floor() as i32);
                let b = self.get(x, y, z);
                if b != crate::block::AIR {
                    self.block_bits(b, x, y, z, 3);
                }
            }
        }
    }

    /// Anfitrião, depois de mover as criaturas: o Guardião que terminou de cavar vai embora (sem soltar nada).
    pub fn guardians_leave(&mut self) {
        let gone: Vec<[f64; 3]> = self.mobs.iter().filter(|m| m.t == GUARDIAN && m.dig >= DIG_TIME).map(|m| [m.body.x, m.body.y, m.body.z]).collect();
        if gone.is_empty() {
            return;
        }
        self.mobs.retain(|m| !(m.t == GUARDIAN && m.dig >= DIG_TIME));
        for p in gone {
            self.sfx("guardiao_sai", p, 0.8);
        }
    }
}
