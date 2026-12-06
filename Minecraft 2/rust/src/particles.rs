//! Partículas (Particles.java): pedacinhos coloridos que saltam do bloco batido ou quebrado (com as cores da
//! textura dele), respingos, sangue, a fumaça e as fagulhas das explosões e a fumacinha do pavio. São
//! quadradinhos virados para a câmera.

use crate::block;
use crate::textures::Atlas;
use crate::Game;
use std::sync::OnceLock;

const MAX: usize = 1500;

pub struct Particle {
    p: [f32; 3],
    v: [f32; 3],
    life: f32,
    size: f32,
    gravity: f32,
    color: [f32; 3],
    /// fagulha: brilha sozinha
    spark: bool,
    /// 0 comum, 1 folha caindo (balança), 2 vaga-lume (voa à toa e pisca)
    kind: u8,
}

/// Algumas cores opacas da face da frente de cada textura (para os pedacinhos dos blocos).
static PALETTE: OnceLock<Vec<Vec<[f32; 3]>>> = OnceLock::new();

pub fn set_palette(a: &Atlas) {
    let layer = (a.size * a.size * 4) as usize;
    let textures = a.layers as usize / 6;
    let mut out = Vec::with_capacity(textures);
    for t in 0..textures {
        let o = (t * 6 + 4) * layer;
        let px = &a.pixels[o..o + layer];
        let opaque: Vec<[f32; 3]> = px.chunks(4).filter(|c| c[3] >= 128).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).collect();
        let step = (opaque.len() / 24).max(1);
        out.push(opaque.into_iter().step_by(step).take(24).collect());
    }
    let _ = PALETTE.set(out);
}

fn rgb(c: u32) -> [f32; 3] {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

impl Game {
    fn particle(&mut self, p: [f64; 3], v: [f64; 3], life: f64, size: f64, gravity: f64, color: [f32; 3], spark: bool) {
        self.particle_of(p, v, life, size, gravity, color, spark, 0);
    }

    #[allow(clippy::too_many_arguments)]
    fn particle_of(&mut self, p: [f64; 3], v: [f64; 3], life: f64, size: f64, gravity: f64, color: [f32; 3], spark: bool, kind: u8) {
        let q = Particle {
            p: [p[0] as f32, p[1] as f32, p[2] as f32],
            v: [v[0] as f32, v[1] as f32, v[2] as f32],
            life: life as f32,
            size: size as f32,
            gravity: gravity as f32,
            color,
            spark,
            kind,
        };
        if self.particles.len() < MAX {
            self.particles.push(q);
        } else {
            let i = (self.rng.next() * MAX as f64) as usize % MAX; // cheio: troca uma qualquer
            self.particles[i] = q;
        }
    }

    fn r(&mut self) -> f64 {
        self.rng.next()
    }

    /// Pedaços do bloco (cores tiradas da textura dele) saltando da célula.
    pub fn block_bits(&mut self, b: crate::block::Block, x: i32, y: i32, z: i32, n: usize) {
        let Some(pal) = PALETTE.get().and_then(|p| p.get(block::tex_base(block::texture(b)) as usize / 6)) else { return };
        if pal.is_empty() {
            return;
        }
        let pal = pal.clone();
        for _ in 0..n {
            let c = pal[(self.r() * pal.len() as f64) as usize % pal.len()];
            let p = [x as f64 + self.r(), y as f64 + self.r(), z as f64 + self.r()];
            let v = [(p[0] - x as f64 - 0.5) * 3.0 + (self.r() - 0.5), 1.5 + self.r() * 2.5, (p[2] - z as f64 - 0.5) * 3.0 + (self.r() - 0.5)];
            let (life, size) = (0.4 + self.r() * 0.5, 0.05 + self.r() * 0.05);
            self.particle(p, v, life, size, 18.0, c, false);
        }
    }

    /// Respingos de uma cor só (flecha acertando uma criatura, adubo no trigo).
    pub fn hit_bits(&mut self, p: [f64; 3], color: u32, n: usize) {
        for _ in 0..n {
            let q = [p[0] + (self.r() - 0.5) * 0.3, p[1] + (self.r() - 0.5) * 0.3, p[2] + (self.r() - 0.5) * 0.3];
            let v = [(self.r() - 0.5) * 3.5, 1.0 + self.r() * 2.5, (self.r() - 0.5) * 3.5];
            let (life, size) = (0.3 + self.r() * 0.4, 0.04 + self.r() * 0.04);
            self.particle(q, v, life, size, 18.0, rgb(color), false);
        }
    }

    /// Sangue da mordida do tubarão: gotas vermelhas que se espalham e afundam devagar.
    pub fn blood(&mut self, p: [f64; 3]) {
        let tones = [0x8A0E0E, 0xB01818, 0x6A0808, 0xC42A20];
        for _ in 0..22 {
            let q = [p[0] + (self.r() - 0.5) * 0.5, p[1] + (self.r() - 0.5) * 0.5, p[2] + (self.r() - 0.5) * 0.5];
            let v = [(self.r() - 0.5) * 2.4, (self.r() - 0.3) * 1.6, (self.r() - 0.5) * 2.4];
            let (life, size) = (0.8 + self.r() * 0.9, 0.06 + self.r() * 0.07);
            let c = tones[(self.r() * 4.0) as usize % 4];
            self.particle(q, v, life, size, 2.5, rgb(c), false);
        }
    }

    /// Fumaça e fagulhas de uma explosão.
    pub fn explosion_bits(&mut self, p: [f64; 3], power: f64) {
        for _ in 0..(power * 45.0) as usize {
            let a = self.r() * std::f64::consts::TAU;
            let b = (self.r() - 0.5) * std::f64::consts::PI;
            let sp = 1.0 + self.r() * power * 2.5;
            let d = [a.cos() * b.cos(), b.sin(), a.sin() * b.cos()];
            let spark = self.r() < 0.25;
            let grey = (60.0 + self.r() * 140.0) as u32;
            let c = if spark { 0xFF0000 | ((120.0 + self.r() * 120.0) as u32) << 8 | 0x20 } else { grey << 16 | grey << 8 | grey };
            let life = 0.5 + self.r() * 1.1;
            let size = if spark { 0.08 } else { 0.16 + self.r() * 0.2 };
            self.particle([p[0] + d[0] * 0.5, p[1] + d[1] * 0.5, p[2] + d[2] * 0.5], [d[0] * sp, d[1] * sp + 1.0, d[2] * sp], life, size, if spark { 9.0 } else { -1.2 }, rgb(c), spark);
        }
    }

    /// Fumacinha subindo (pavio aceso).
    /// Ondas do Abismo: o sensor solta faíscas azul-turquesa; o grito, anéis que sobem.
    pub fn echo_bits(&mut self, p: [f64; 3], shriek: bool) {
        if shriek {
            for ring in 0..3 {
                for k in 0..14 {
                    let a = k as f64 / 14.0 * std::f64::consts::TAU;
                    let r = 0.35 + ring as f64 * 0.12;
                    let q = [p[0] + a.cos() * r, p[1] + ring as f64 * 0.35, p[2] + a.sin() * r];
                    self.particle(q, [a.cos() * 0.6, 2.2 + ring as f64 * 0.5, a.sin() * 0.6], 1.4, 0.07, -0.5, rgb(0x2FD6E0), true);
                }
            }
        } else {
            for _ in 0..8 {
                let q = [p[0] + (self.r() - 0.5) * 0.7, p[1], p[2] + (self.r() - 0.5) * 0.7];
                let up = 1.2 + self.r();
                self.particle(q, [0.0, up, 0.0], 0.6, 0.05, -0.5, rgb(0x46E6F0), true);
            }
        }
    }

    /// Estrondo do Guardião: anéis turquesa de `from` até `to` (atravessam paredes).
    pub fn boom_bits(&mut self, from: [f64; 3], to: [f64; 3]) {
        let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.01);
        let u = [d[0] / len, d[1] / len, d[2] / len];
        // dois vetores de lado, para desenhar o anel em volta da linha
        let a = if u[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let s1 = [u[1] * a[2] - u[2] * a[1], u[2] * a[0] - u[0] * a[2], u[0] * a[1] - u[1] * a[0]];
        let l1 = (s1[0] * s1[0] + s1[1] * s1[1] + s1[2] * s1[2]).sqrt().max(0.01);
        let s1 = [s1[0] / l1, s1[1] / l1, s1[2] / l1];
        let s2 = [u[1] * s1[2] - u[2] * s1[1], u[2] * s1[0] - u[0] * s1[2], u[0] * s1[1] - u[1] * s1[0]];
        let rings = (len / 1.2).ceil() as i32;
        for k in 0..=rings {
            let t = k as f64 / rings.max(1) as f64 * len;
            let c = [from[0] + u[0] * t, from[1] + u[1] * t, from[2] + u[2] * t];
            let r = 0.35 + 0.25 * (k as f64 / rings.max(1) as f64);
            for j in 0..10 {
                let ang = j as f64 / 10.0 * std::f64::consts::TAU;
                let (ca, sa) = (ang.cos() * r, ang.sin() * r);
                let q = [c[0] + s1[0] * ca + s2[0] * sa, c[1] + s1[1] * ca + s2[1] * sa, c[2] + s1[2] * ca + s2[2] * sa];
                self.particle(q, [u[0] * 1.5, u[1] * 1.5, u[2] * 1.5], 0.7, 0.07, 0.0, rgb(if k % 2 == 0 { 0x2FD6E0 } else { 0xB8FAFF }), true);
            }
        }
    }

    pub fn smoke(&mut self, p: [f64; 3]) {
        let grey = (150.0 + self.r() * 90.0) as u32;
        let q = [p[0] + (self.r() - 0.5) * 0.3, p[1], p[2] + (self.r() - 0.5) * 0.3];
        self.particle(q, [0.0, 0.6, 0.0], 0.7, 0.08, -1.0, rgb(grey << 16 | grey << 8 | grey), false);
    }

    /// Uma partícula do ambiente (1 folha ou 2 vaga-lume).
    fn ambient_particle(&mut self, p: [f64; 3], life: f64, size: f64, color: [f32; 3], kind: u8) {
        self.particle_of(p, [0.0; 3], life, size, 0.0, color, kind == 2, kind);
    }

    /// Folhas caindo das copas perto do jogador, vaga-lumes de noite em volta dos arbustos de vaga-lumes e a neblina
    /// do bioma (Bosque Cinzento e pântano), que vai e volta devagar.
    pub fn ambient(&mut self, dt: f64) {
        let e = self.eye();
        let (ex, ey, ez) = (e[0] as f64, e[1] as f64, e[2] as f64);
        // neblina
        let (x, z) = (ex.floor() as i32, ez.floor() as i32);
        let target: [f32; 4] = if self.gen.climate && self.loaded_at(ex, ez) {
            match self.gen.biome_at(x, z, self.gen.height_at(x, z) - 1) {
                crate::world::PALE_GARDEN => [0.74, 0.76, 0.78, 0.9],
                crate::world::SWAMP => [0.5, 0.58, 0.46, 0.45],
                _ => [self.mist[0], self.mist[1], self.mist[2], 0.0],
            }
        } else {
            [self.mist[0], self.mist[1], self.mist[2], 0.0]
        };
        let k = (dt as f32 * 0.6).min(1.0);
        if self.mist[3] < 0.01 {
            self.mist[..3].copy_from_slice(&target[..3]); // sem neblina: a cor já vai para a do bioma
        }
        for i in 0..4 {
            self.mist[i] += (target[i] - self.mist[i]) * k;
        }
        // folhas e vaga-lumes
        let night = self.daylight() < 0.35;
        let tries = ((dt * 60.0 * 24.0) as usize).clamp(1, 60);
        for _ in 0..tries {
            let (dx, dy, dz) = ((self.r() - 0.5) * 26.0, (self.r() - 0.4) * 16.0, (self.r() - 0.5) * 26.0);
            let (bx, by, bz) = ((ex + dx).floor() as i32, (ey + dy).floor() as i32, (ez + dz).floor() as i32);
            let b = self.get(bx, by, bz);
            if block::is_leaves(b) {
                let chance = match b {
                    block::PALE_LEAVES | block::CHERRY_LEAVES => 0.03,
                    _ => 0.008,
                };
                if self.r() < chance && self.get(bx, by - 1, bz) == block::AIR {
                    let Some(pal) = PALETTE.get().and_then(|p| p.get(block::tex_base(block::texture(b)) as usize / 6)) else { continue };
                    if pal.is_empty() {
                        continue;
                    }
                    let c = pal[(self.r() * pal.len() as f64) as usize % pal.len()];
                    let c = [c[0] * 1.1, c[1] * 1.1, c[2] * 1.1];
                    let p = [bx as f64 + self.r(), by as f64 - 0.05, bz as f64 + self.r()];
                    let life = 7.0 + self.r() * 4.0;
                    self.ambient_particle(p, life, 0.06, c, 1);
                }
            } else if b == block::FIREFLY_BUSH && night && self.r() < 0.25 {
                let p = [bx as f64 + 0.5 + (self.r() - 0.5) * 3.0, by as f64 + 0.5 + self.r() * 2.0, bz as f64 + 0.5 + (self.r() - 0.5) * 3.0];
                let life = 3.0 + self.r() * 3.0;
                self.ambient_particle(p, life, 0.035, [0.85, 1.0, 0.35], 2);
            }
        }
    }

    pub fn update_particles(&mut self, dt: f64) {
        let d = dt as f32;
        let t = self.clock_s as f32;
        let mut ps = std::mem::take(&mut self.particles);
        let mut seed = (t * 1000.0) as u32;
        ps.retain_mut(|q| {
            q.life -= d;
            if q.life <= 0.0 {
                return false;
            }
            match q.kind {
                1 => {
                    // folha: desce devagar balançando para os lados
                    let ph = q.p[0] * 3.1 + q.p[2] * 1.7;
                    q.v = [(t * 2.1 + ph).sin() * 0.55, -0.55, (t * 1.6 + ph).cos() * 0.35];
                }
                2 => {
                    // vaga-lume: muda de rumo de vez em quando
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    if seed >> 24 < 8 {
                        let a = (seed & 0xFFFF) as f32 / 65535.0 * std::f32::consts::TAU;
                        q.v = [a.cos() * 0.5, ((seed >> 16) & 255) as f32 / 255.0 * 0.6 - 0.3, a.sin() * 0.5];
                    }
                }
                _ => {}
            }
            q.v[1] -= q.gravity * d;
            let n = [q.p[0] + q.v[0] * d, q.p[1] + q.v[1] * d, q.p[2] + q.v[2] * d];
            if block::opaque_cube(self.get(n[0].floor() as i32, n[1].floor() as i32, n[2].floor() as i32)) {
                q.v[0] *= 0.3; // bateu: para onde está
                q.v[2] *= 0.3;
                q.v[1] = 0.0;
            } else {
                q.p = n;
            }
            true
        });
        self.particles = ps;
    }

    /// Quadradinhos de frente para a câmera, com a luz de onde estão.
    pub fn draw_particles(&self, ui: &mut crate::ui::Ui, daylight: f32) {
        let (cy, sy, cp, sp) = (self.player.yaw.cos() as f32, self.player.yaw.sin() as f32, self.player.pitch.cos() as f32, self.player.pitch.sin() as f32);
        let (r, u) = ([-cy, 0.0, sy], [-sp * sy, cp, -sp * cy]);
        for q in &self.particles {
            let (bx, by, bz) = (q.p[0].floor() as i32, q.p[1].floor() as i32, q.p[2].floor() as i32);
            let l = if q.spark {
                1.0
            } else {
                let sky = self.sky_light(bx, by, bz) as f32 / 15.0 * (0.13 + 0.87 * daylight);
                let blk = (self.lit_block(bx, by, bz) as f32 / 15.0).powf(1.5);
                (sky.max(blk) * 0.95 + 0.05).min(1.0)
            };
            let s = q.size * (q.life * 4.0).min(1.0); // encolhe no fim
            // vaga-lume pisca
            let l = if q.kind == 2 { 0.35 + 0.65 * ((q.life * 2.3 + q.p[0]).sin() * 0.5 + 0.5) } else { l };
            let c = [q.color[0] * l, q.color[1] * l, q.color[2] * l, 1.0];
            let p = q.p;
            let v = |a: f32, b: f32| [p[0] + r[0] * a + u[0] * b, p[1] + u[1] * b, p[2] + r[2] * a + u[2] * b];
            ui.solid_quad([v(-s, -s), v(s, -s), v(s, s), v(-s, s)], c);
        }
    }
}
