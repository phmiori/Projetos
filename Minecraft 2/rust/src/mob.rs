//! Uma criatura, traduzida do Mob.java: animais, pássaros, peixes e monstros. Os desenhos (caixas coloridas que
//! as pernas, asas e caudas movem), tamanhos, vidas e velocidades vêm de dados/bichos.txt, exportado do Java.

use crate::block;
use crate::physics::{Blocks, Player};
use crate::survival::Rng;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const PIG: usize = 0;
pub const SHEEP: usize = 1;
pub const CHICKEN: usize = 2;
pub const ZOMBIE: usize = 3;
pub const SPIDER: usize = 4;
pub const FISH: usize = 5;
pub const COW: usize = 6;
pub const CREEPER: usize = 7;
pub const SKELETON: usize = 8;
pub const WOLF: usize = 9;
pub const FOX: usize = 10;
pub const DEER: usize = 11;
pub const RABBIT: usize = 12;
pub const BEAR: usize = 13;
pub const BIRD: usize = 14;
pub const TROPICAL: usize = 15;
pub const SALMON: usize = 16;
pub const SHARK: usize = 17;
pub const TIGER: usize = 18;
pub const WHITE_TIGER: usize = 19;
pub const CAT: usize = 20;
pub const SCORPION: usize = 21;
pub const EMPEROR: usize = 22;
pub const POLAR_BEAR: usize = 23;
pub const PENGUIN: usize = 24;
pub const MUSKOX: usize = 25;
pub const NARWHAL: usize = 26;
pub const SEAL: usize = 27;
pub const VILLAGER: usize = 28;
pub const IRON_GOLEM: usize = 29;
pub const ENDERMAN: usize = 30;
// Grande Atualização, fase 1
pub const VIGIA: usize = 31;
pub const ARMADILLO: usize = 32;
// fase 2
pub const COPPER_GOLEM: usize = 33;
/// Grande Atualização, fase 5: Redemoinho (Salões de Cobre) e esqueleto do brejo (pântano, flechas venenosas)
pub const BREEZE: usize = 34;
pub const BOGGED: usize = 35;
/// fase 6, parte 2: Guardião Cego (chamado pelo 4º aviso do Abismo; caça pelo som)
pub const GUARDIAN: usize = 36;
/// fase 7: baleia-nuvem (montaria voadora; nasce do filhote seco do deserto)
pub const WHALE: usize = 37;
pub const TYPES: usize = 38;
/// Guardião: segundos saindo do chão, cavando para ir embora, carregando o estrondo; sem ouvir nada por LEAVE s, vai embora
pub const EMERGE_TIME: f64 = 5.0;
pub const DIG_TIME: f64 = 3.5;
pub const BOOM_TIME: f64 = 1.7;
pub const LEAVE: f64 = 60.0;
/// alcance do estrondo (atravessa paredes)
pub const BOOM_RANGE: f64 = 15.0;
/// Escama de tatu e armadura de lobo (6 escamas)
pub const SCUTE: i32 = 457;
pub const WOLF_ARMOR: i32 = 458;
/// Golpes que a armadura de lobo aguenta
pub const WOLF_ARMOR_HP: i32 = 64;

pub const TAMED_HP: f64 = 20.0;
pub const FUSE_TIME: f64 = 1.5;
pub const CREEPER_POWER: f64 = 3.2;
const AIM_TIME: f64 = 1.1;

// itens que as criaturas soltam (ids do Java)
const RAW_MEAT: i32 = 206;
const RAW_FISH: i32 = 208;
const GUNPOWDER: i32 = 210;
const LEATHER: i32 = 240;
const RAW_PORK: i32 = 241;
const RAW_MUTTON: i32 = 243;
const RAW_CHICKEN: i32 = 245;
const STRING: i32 = 247;
const FEATHER: i32 = 248;
pub const BONE: i32 = 249;
const ARROW: i32 = 251;
const COAL: i32 = 201;
const IRON_INGOT: i32 = 202;

#[derive(Clone, Copy)]
pub struct MBox {
    c: [f32; 3],
    s: [f32; 3],
    color: u32,
    leg: i32,
    glow: bool,
    piv: f32,
}

pub struct MobInfo {
    #[allow(dead_code)]
    pub name: String,
    pub hw: f64,
    pub h: f64,
    pub hp: f64,
    pub speed: f64,
}

pub struct Data {
    pub info: Vec<MobInfo>,
    models: HashMap<String, Vec<MBox>>,
    palettes: HashMap<String, Vec<Vec<u32>>>,
}

static DATA: OnceLock<Data> = OnceLock::new();

pub fn data() -> &'static Data {
    DATA.get_or_init(|| {
        let mut info = Vec::new();
        let mut models: HashMap<String, Vec<MBox>> = HashMap::new();
        let mut palettes = HashMap::new();
        let mut cur: Option<String> = None;
        for line in include_str!("../dados/bichos.txt").lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let p: Vec<&str> = line.split('|').collect();
            match p[0] {
                "@bicho" => info.push(MobInfo {
                    name: p[2].to_string(),
                    hw: p[3].parse().unwrap_or(0.3),
                    h: p[4].parse().unwrap_or(1.0),
                    hp: p[5].parse().unwrap_or(10.0),
                    speed: p[6].parse().unwrap_or(1.5),
                }),
                "@modelo" => {
                    cur = Some(p[1].to_string());
                    models.insert(p[1].to_string(), Vec::new());
                }
                "@paleta" => {
                    let rows: Vec<Vec<u32>> = p[2].split(';').map(|r| r.split(',').filter_map(|c| c.parse().ok()).collect()).collect();
                    palettes.insert(p[1].to_string(), rows);
                }
                _ => {
                    if let (Some(name), true) = (&cur, p.len() >= 10) {
                        let f = |i: usize| p[i].parse::<f32>().unwrap_or(f32::NAN);
                        models.get_mut(name).unwrap().push(MBox {
                            c: [f(0), f(1), f(2)],
                            s: [f(3), f(4), f(5)],
                            color: p[6].parse().unwrap_or(0xFF00FF),
                            leg: p[7].parse().unwrap_or(0),
                            glow: p[8] == "1",
                            piv: if p[9] == "nan" { f32::NAN } else { f(9) },
                        });
                    }
                }
            }
        }
        Data { info, models, palettes }
    })
}

/// A voz de cada criatura (Mob.SOUNDS), na ordem dos tipos.
const SOUNDS: [Option<&str>; TYPES] = [
    Some("porco"), Some("ovelha"), Some("galinha"), Some("morto_vivo"), Some("aranha"), None, Some("vaca"), None,
    Some("esqueleto"), Some("lobo"), Some("raposa"), None, None, Some("urso"), Some("passaro"), None, None, None,
    Some("rugido"), Some("rugido"), Some("miau"), Some("aranha"), Some("aranha"), Some("urso"), Some("pinguim"),
    Some("boi"), None, None,
    None, None, None,
    None, None,
    None,
    None, Some("esqueleto"),
    Some("guardiao"),
    Some("baleia"),
];

pub fn voice(t: usize) -> Option<&'static str> {
    SOUNDS.get(t).copied().flatten()
}

pub fn info(t: usize) -> &'static MobInfo {
    &data().info[t]
}

#[derive(Clone)]
pub struct Mob {
    pub body: Player,
    pub t: usize,
    pub id: i32,
    pub health: f64,
    pub yaw: f64,
    pub hurt: f64,
    pub walk: f64,
    ai_timer: f64,
    dir_x: f64,
    dir_y: f64,
    dir_z: f64,
    pub attack_cd: f64,
    pub flee: f64,
    pub burn: f64,
    /// segundos até o próximo som da criatura
    pub idle_sound: f64,
    pub tamed: bool,
    pub sitting: bool,
    pub owner_name: String,
    /// lobo domesticado, tubarão e narval: o id da criatura que está atacando
    pub target: Option<i32>,
    pub wants_bite: bool,
    pub angry: f64,
    pub flying: bool,
    landing: bool,
    cruise: f64,
    pub wants_attack: bool,
    pub fuse: f64,
    pub exploding: bool,
    pub aim: f64,
    pub wants_shoot: bool,
    shot_cd: f64,
    out_of_water: f64,
    /// urso-polar: segundos sem caçar depois de comer
    pub fed: f64,
    /// presa fugindo de um urso-polar: de onde (x, z) ela foge
    pub scare: Option<[f64; 2]>,
    /// filhote: segundos até virar adulto (0 = adulto)
    pub baby: f64,
    /// alimentado: segundos procurando um par
    pub love: f64,
    /// segundos descansando depois de ter um filhote
    pub rest: f64,
    /// já foi alimentado ou nasceu de um par: fica salvo no mundo
    pub bred: bool,
    /// tempo encostado no par
    pub mating: f64,
    /// lobo que estava sentado e levantou para namorar: senta de novo depois
    pub sit_after: bool,
    /// aonde ir (par, comida na mão do jogador ou um adulto) e até que distância chegar
    pub goal: Option<([f64; 3], f64)>,
    /// filhote, apaixonado ou atrás de comida: não ataca nem foge do jogador
    pub calm: bool,
    /// aldeões e golem: o centro da vila, para onde voltam quando se afastam
    pub home: Option<[f64; 2]>,
    /// Enderman: espera até o próximo teleporte
    tp_cd: f64,
    /// Vigia de Casca: o Cerne de que ele depende (enquanto existir, o vigia não morre)
    pub heart: Option<[i32; 3]>,
    /// tatu: segundos enrolado (com medo)
    pub rolled: f64,
    /// tatu: segundos até soltar uma escama
    scute_cd: f64,
    /// item que a criatura soltou agora (escama do tatu), para o jogo pôr no chão
    pub drop_now: Option<i32>,
    /// lobo: golpes que a armadura ainda aguenta (0 = sem armadura)
    pub armor: i32,
    /// variante de clima de porco, vaca, galinha e lobo: 0 temperado, 1 frio, 2 quente
    pub climate: u8,
    /// Golem de Cobre: estágio de oxidação (3 = estátua parada), encerado, o que carrega e o trabalho
    pub copper: u8,
    pub waxed: bool,
    oxid_cd: f64,
    pub carry: crate::inventory::Stack,
    /// baú para onde está indo e há quanto tempo
    pub job: Option<[i32; 3]>,
    pub job_cd: f64,
    pub job_time: f64,
    /// sem trabalho: fica perto deste baú de cobre em vez de passear
    pub idle_at: Option<[f64; 3]>,
    /// Redemoinho: ângulo das hastes e dos anéis que giram (só o desenho)
    pub spin: f64,
    /// Guardião Cego: o último som que ouviu (para onde vai), segundos sem ouvir nada, saindo do chão (contando
    /// para baixo), cavando para ir embora (contando para cima), carregando o estrondo e a espera entre dois
    pub listen: Option<[f64; 3]>,
    pub quiet: f64,
    pub emerge: f64,
    pub dig: f64,
    pub boom: f64,
    pub boom_cd: f64,
    sniff: f64,
    stuck: f64,
    /// baleia-nuvem: com arreio, quem está em cada lugar (número do jogador na LAN, 0 = anfitrião ou sozinho,
    /// -1 = vazio; o lugar 0 guia) e, com piloto, para onde ir neste quadro (velocidade x, y, z e a direção para
    /// virar; o jogo põe a cada quadro)
    pub harness: bool,
    pub seated: [i32; 4],
    pub steer: Option<[f64; 4]>,
    /// no amigo da LAN: as últimas posições recebidas (relógio do anfitrião; x, y, z, direção), para a baleia
    /// andar lisa entre um pacote e outro
    pub net_hist: Vec<(f64, [f64; 4])>,
}

/// O que a criatura enxerga do mundo e dos outros a cada passo.
pub struct Sight<'a, W: Blocks> {
    pub w: &'a W,
    /// pés do jogador
    pub p: [f64; 3],
    pub can_target: bool,
    /// dono (lobo domesticado), se estiver no mundo
    pub owner: Option<[f64; 3]>,
    /// posição e meia largura do alvo (lobo, tubarão, narval)
    pub target: Option<([f64; 3], f64, bool)>,
    pub line_of_sight: bool,
    /// algum jogador está olhando para a criatura (o Vigia de Casca congela)
    pub watched: bool,
}

fn atan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}

impl Mob {
    pub fn new(t: usize, x: f64, y: f64, z: f64, id: i32, rng: &mut Rng) -> Mob {
        let i = info(t);
        let mut body = Player::body(i.hw, i.h);
        (body.x, body.y, body.z) = (x, y, z);
        Mob {
            body,
            t,
            id,
            health: i.hp,
            yaw: rng.next() * std::f64::consts::TAU,
            hurt: 0.0,
            walk: 0.0,
            ai_timer: 0.0,
            dir_x: 0.0,
            dir_y: 0.0,
            dir_z: 0.0,
            attack_cd: 0.0,
            flee: 0.0,
            burn: 0.0,
            idle_sound: 2.0 + rng.next() * 8.0,
            tamed: false,
            sitting: false,
            owner_name: String::new(),
            target: None,
            wants_bite: false,
            angry: 0.0,
            flying: false,
            landing: false,
            cruise: 0.0,
            wants_attack: false,
            fuse: 0.0,
            exploding: false,
            aim: 0.0,
            wants_shoot: false,
            shot_cd: 0.0,
            out_of_water: 0.0,
            fed: 0.0,
            scare: None,
            baby: 0.0,
            love: 0.0,
            rest: 0.0,
            bred: false,
            mating: 0.0,
            sit_after: false,
            goal: None,
            calm: false,
            home: None,
            tp_cd: 0.0,
            heart: None,
            rolled: 0.0,
            scute_cd: 300.0 + rng.next() * 600.0,
            drop_now: None,
            armor: 0,
            climate: 0,
            copper: 0,
            waxed: false,
            oxid_cd: 900.0 + rng.next() * 600.0,
            carry: Default::default(),
            job: None,
            job_cd: 0.0,
            job_time: 0.0,
            idle_at: None,
            spin: rng.next() * 6.0,
            listen: None,
            quiet: 0.0,
            emerge: 0.0,
            dig: 0.0,
            boom: 0.0,
            boom_cd: 4.0,
            sniff: 3.0,
            stuck: 0.0,
            harness: false,
            seated: [-1; 4],
            steer: None,
            net_hist: Vec::new(),
        }
    }

    pub fn swimmer(&self) -> bool {
        matches!(self.t, FISH | TROPICAL | SALMON | SHARK | NARWHAL)
    }
    pub fn bear(&self) -> bool {
        self.t == BEAR || self.t == POLAR_BEAR
    }
    pub fn small_fish(&self) -> bool {
        matches!(self.t, FISH | TROPICAL | SALMON)
    }
    pub fn tiger(&self) -> bool {
        self.t == TIGER || self.t == WHITE_TIGER
    }
    /// Presa do urso-polar: qualquer bicho de terra (menos outro urso-polar). Peixes e pássaros no ar ele não alcança.
    pub fn polar_prey(&self) -> bool {
        self.t != POLAR_BEAR && self.t != IRON_GOLEM && !self.swimmer() && !(self.t == BIRD && self.flying)
    }
    /// O ponto (dx, dz), relativo a esta criatura, está no campo de visão dela (70 graus para cada lado)?
    pub fn sees(&self, dx: f64, dz: f64) -> bool {
        let d = (dx * dx + dz * dz).sqrt().max(0.01);
        (dx * self.yaw.sin() + dz * self.yaw.cos()) / d > 0.34
    }
    pub fn scorpion(&self) -> bool {
        self.t == SCORPION || self.t == EMPEROR
    }
    pub fn fighter(&self) -> bool {
        self.t == WOLF || self.bear() || self.tiger() || self.t == MUSKOX || self.t == IRON_GOLEM
    }
    pub fn hostile(&self) -> bool {
        matches!(self.t, ZOMBIE | SPIDER | CREEPER | SKELETON | ENDERMAN | VIGIA | BREEZE | BOGGED | GUARDIAN)
    }
    pub fn attacks_player(&self) -> bool {
        (self.hostile() && (self.t != ENDERMAN || self.angry > 0.0)) || (!self.calm && (self.t == SHARK || self.scorpion() || (self.fighter() && self.angry > 0.0 && !self.tamed)))
    }
    pub fn attack_damage(&self) -> f64 {
        if self.t == GUARDIAN {
            14.0
        } else if self.t == IRON_GOLEM {
            8.0
        } else if self.t == ENDERMAN {
            4.0
        } else if self.t == ZOMBIE || self.t == WOLF || self.t == VIGIA {
            3.0
        } else if self.bear() {
            5.0
        } else if matches!(self.t, SHARK | MUSKOX | NARWHAL) {
            4.0
        } else if self.tiger() || self.t == EMPEROR {
            6.0
        } else {
            2.0
        }
    }
    /// Variação de cor de pássaros, peixes tropicais e gatos (vem do id).
    pub fn variant(&self) -> usize {
        self.id.rem_euclid(3) as usize
    }

    fn turn_to(&mut self, target: f64, dt: f64, rate: f64) {
        let diff = atan2((target - self.yaw).sin(), (target - self.yaw).cos());
        self.yaw += diff * (dt * rate).min(1.0);
    }

    // ------------------------------------------------------------------ comportamento
    pub fn update<W: Blocks>(&mut self, dt: f64, s: &Sight<W>, r: &mut Rng) {
        if self.swimmer() {
            return self.swim(dt, s, r);
        }
        if self.t == BIRD {
            return self.fly(dt, s, r);
        }
        if self.t == GUARDIAN {
            return self.guardian(dt, s, r);
        }
        if self.t == WHALE {
            return self.whale(dt, s, r);
        }
        let w = s.w;
        self.body.update_fluids(w);
        if self.t == BREEZE {
            self.spin += dt * 7.0;
        }
        if self.t == COPPER_GOLEM && !self.waxed && self.copper < 3 {
            // o Golem de Cobre oxida sozinho; oxidado de vez vira estátua até alguém raspar
            self.oxid_cd -= dt;
            if self.oxid_cd <= 0.0 {
                self.copper += 1;
                self.oxid_cd = 900.0 + r.next() * 600.0;
            }
        }
        if (self.t == VIGIA && s.watched) || (self.t == COPPER_GOLEM && self.copper >= 3) {
            // alguém está olhando: vira estátua (nem anda, nem vira, nem bate)
            self.hurt -= dt;
            self.body.vx = 0.0;
            self.body.vz = 0.0;
            self.body.vy = (self.body.vy - 28.0 * dt).max(-50.0);
            self.body.do_move(dt, w, false);
            return;
        }
        self.hurt -= dt;
        self.attack_cd -= dt;
        self.ai_timer -= dt;
        self.flee -= dt;
        if self.flee <= 0.0 {
            self.scare = None;
        }
        self.angry -= dt;
        self.fed -= dt;
        self.wants_attack = false;
        self.wants_bite = false;
        let (px, pz, py) = (s.p[0] - self.body.x, s.p[2] - self.body.z, s.p[1] - self.body.y);
        let dist = (px * px + pz * pz).sqrt();
        let (mut tx, mut tz, mut speed) = (0.0, 0.0, info(self.t).speed);
        if self.t == COPPER_GOLEM {
            speed *= [1.0, 0.8, 0.6, 0.0][self.copper.min(3) as usize];
        }
        if self.t == ARMADILLO {
            // tatu: enrola quando alguém chega perto (ou bate nele) e só desenrola com tudo calmo
            if !self.calm && dist < 4.0 && py.abs() < 3.0 && s.can_target {
                self.rolled = self.rolled.max(2.5);
            }
            self.rolled = (self.rolled - dt).max(0.0);
            self.flee = 0.0;
            self.scute_cd -= dt;
            if self.scute_cd <= 0.0 {
                self.scute_cd = 300.0 + r.next() * 600.0;
                if !self.is_baby() {
                    self.drop_now = Some(SCUTE);
                }
            }
        }
        if self.t == POLAR_BEAR && !self.calm && s.can_target && dist < 18.0 && py.abs() < 8.0 && self.sees(px, pz) {
            self.angry = self.angry.max(3.0); // o urso-polar caça o jogador que vê pela frente
        }

        if self.t == CREEPER {
            // chega perto, para e acende o pavio; se o jogador fugir a tempo, o pavio apaga
            let close = s.can_target && dist < 3.0 && py.abs() < 3.0;
            if close || (self.fuse > 0.0 && dist <= 5.0) {
                self.fuse += dt;
                if self.fuse >= FUSE_TIME {
                    self.exploding = true;
                }
            } else if self.fuse > 0.0 {
                self.fuse = (self.fuse - dt * 2.0).max(0.0);
            }
        }
        let mut face = false;
        self.wants_shoot = false;
        let hunting = matches!(self.t, SKELETON | BOGGED) && s.can_target && dist < 22.0 && py.abs() < 10.0;
        if !hunting && self.t != BREEZE {
            self.aim = 0.0;
        }
        if !self.calm && matches!(self.t, DEER | RABBIT | FOX | CAT) && dist < if self.t == DEER { 10.0 } else { 6.0 } && py.abs() < 4.0 {
            self.flee = self.flee.max(1.5);
        }
        if self.tiger() && !self.calm && s.can_target && dist < 5.0 && py.abs() < 3.0 {
            self.angry = self.angry.max(12.0);
        }
        if self.t == WOLF && self.tamed && self.goal.is_none() {
            // lobo domesticado: sentado espera; senão ataca monstros perto do dono ou segue o dono
            if self.sitting {
            } else if let Some((tp, thw, _)) = s.target {
                let (ddx, ddz) = (tp[0] - self.body.x, tp[2] - self.body.z);
                let dd = (ddx * ddx + ddz * ddz).sqrt().max(0.01);
                tx = ddx / dd;
                tz = ddz / dd;
                speed *= 1.35;
                if dd < 1.4 + thw && (tp[1] - self.body.y).abs() < 1.6 && self.attack_cd <= 0.0 {
                    self.wants_bite = true;
                    self.attack_cd = 0.8;
                }
            } else if let Some(o) = s.owner {
                let (ddx, ddz) = (o[0] - self.body.x, o[2] - self.body.z);
                let dd = (ddx * ddx + ddz * ddz).sqrt().max(0.01);
                if dd > 24.0 || (o[1] - self.body.y).abs() > 12.0 {
                    // ficou muito para trás: aparece do lado do dono
                    let a = r.next() * std::f64::consts::TAU;
                    (self.body.x, self.body.y, self.body.z) = (o[0] + a.sin() * 1.5, o[1] + 0.2, o[2] + a.cos() * 1.5);
                    (self.body.vx, self.body.vy, self.body.vz) = (0.0, 0.0, 0.0);
                    if self.body.collides(w) {
                        (self.body.x, self.body.z) = (o[0], o[2]);
                    }
                } else if dd > 3.0 {
                    tx = ddx / dd;
                    tz = ddz / dd;
                    if dd > 7.0 {
                        speed *= 1.7;
                    }
                }
            }
        } else if self.t == BREEZE && s.can_target && dist < 20.0 && py.abs() < 10.0 {
            // Redemoinho: fica de 4 a 9 blocos, anda de lado, dá pulos altos e atira rajadas de vento
            let (ux, uz) = (px / dist.max(0.01), pz / dist.max(0.01));
            face = true;
            if self.ai_timer <= 0.0 {
                self.ai_timer = 1.2 + r.next() * 1.8;
                self.dir_x = if r.next() < 0.5 { -1.0 } else { 1.0 };
                if self.body.on_ground && r.next() < 0.6 {
                    self.body.vy = 10.0;
                }
            }
            if dist > 9.0 || !s.line_of_sight {
                (tx, tz) = (ux, uz);
            } else if dist < 4.0 {
                (tx, tz) = (-ux, -uz);
            } else {
                (tx, tz) = (-uz * self.dir_x * 0.7, ux * self.dir_x * 0.7);
            }
            self.shot_cd -= dt;
            if s.line_of_sight && self.shot_cd <= 0.0 {
                self.aim += dt;
                if self.aim >= 0.7 {
                    self.wants_shoot = true;
                    self.aim = 0.0;
                    self.shot_cd = 1.6 + r.next() * 1.2;
                }
            }
        } else if hunting {
            // esqueleto: mantém distância (5 a 11 blocos), anda de lado e só atira com o alvo à vista
            let (ux, uz) = (px / dist.max(0.01), pz / dist.max(0.01));
            let sees = dist < 16.0 && s.line_of_sight;
            if self.ai_timer <= 0.0 {
                self.ai_timer = 1.0 + r.next() * 2.0;
                self.dir_x = (r.next() * 3.0).floor() - 1.0;
                self.dir_z = 0.0;
            }
            if !sees || dist > 11.0 {
                tx = ux;
                tz = uz;
            } else if dist < 5.0 {
                tx = -ux;
                tz = -uz;
            } else if self.aim < 0.5 {
                tx = -uz * self.dir_x * 0.5;
                tz = ux * self.dir_x * 0.5;
            }
            self.shot_cd -= dt;
            if sees {
                face = true;
                if self.shot_cd <= 0.0 {
                    self.aim += dt;
                }
                if self.aim >= AIM_TIME {
                    self.wants_shoot = true;
                    self.aim = 0.0;
                    // o esqueleto do brejo atira mais devagar (as flechas dele envenenam)
                    self.shot_cd = 0.8 + r.next() + if self.t == BOGGED { 1.4 } else { 0.0 };
                }
            } else {
                self.aim = (self.aim - dt * 2.0).max(0.0);
            }
        } else if matches!(self.t, POLAR_BEAR | ZOMBIE | IRON_GOLEM) && s.target.is_some() && !(self.attacks_player() && s.can_target && dist < 18.0 && py.abs() < 8.0) {
            // urso-polar caçando pinguim ou foca: persegue e morde
            if let Some((tp, thw, _)) = s.target {
                let (ddx, ddz) = (tp[0] - self.body.x, tp[2] - self.body.z);
                let dd = (ddx * ddx + ddz * ddz).sqrt().max(0.01);
                tx = ddx / dd;
                tz = ddz / dd;
                speed *= 1.5;
                if dd < if self.t == IRON_GOLEM { 1.9 } else { 1.5 } + thw && (tp[1] - self.body.y).abs() < 1.6 {
                    tx = 0.0;
                    tz = 0.0;
                    if self.attack_cd <= 0.0 {
                        self.wants_bite = true;
                        self.attack_cd = 1.2;
                    }
                }
            }
        } else if self.t == CREEPER && self.fuse > 0.0 {
            self.yaw = atan2(px, pz); // parado enquanto incha
        } else if self.attacks_player() && s.can_target && dist < 18.0 && py.abs() < 8.0 {
            tx = px / dist.max(0.01);
            tz = pz / dist.max(0.01);
            if !self.hostile() {
                speed *= 1.4;
            }
            let reach = if self.t == SPIDER {
                1.5
            } else if self.bear() || self.tiger() {
                1.9
            } else if self.t == MUSKOX {
                1.9
            } else if self.t == EMPEROR {
                3.4
            } else {
                1.3
            };
            if self.t != CREEPER && dist < reach && py.abs() < 1.7 {
                tx = 0.0;
                tz = 0.0;
                if self.attack_cd <= 0.0 {
                    self.wants_attack = true;
                    self.attack_cd = 1.0;
                }
            }
        } else if self.flee > 0.0 {
            // foge do jogador, ou do urso-polar que está caçando
            let (fx, fz, fd) = match self.scare {
                Some(sc) => {
                    let (a, b) = (self.body.x - sc[0], self.body.z - sc[1]);
                    (a, b, (a * a + b * b).sqrt())
                }
                None => (-px, -pz, dist),
            };
            tx = fx / fd.max(0.01);
            tz = fz / fd.max(0.01);
            speed *= 1.9;
        } else if let Some((g, stop)) = self.goal {
            // vai até o par, a comida ou (filhote) um adulto
            let (dx, dz) = (g[0] - self.body.x, g[2] - self.body.z);
            let dd = (dx * dx + dz * dz).sqrt().max(0.01);
            if dd > stop {
                tx = dx / dd;
                tz = dz / dd;
                speed *= if self.is_baby() { 1.3 } else { 1.0 };
            } else {
                self.yaw = atan2(dx, dz);
            }
        } else {
            if self.ai_timer <= 0.0 {
                self.ai_timer = 2.0 + r.next() * 4.0;
                if r.next() < 0.4 {
                    self.dir_x = 0.0;
                    self.dir_z = 0.0;
                } else {
                    let a = r.next() * std::f64::consts::TAU;
                    self.dir_x = a.sin();
                    self.dir_z = a.cos();
                }
            }
            tx = self.dir_x;
            tz = self.dir_z;
            speed *= 0.6;
            if let Some(h) = self.home {
                // moradores não se afastam da vila
                let (dx, dz) = (h[0] - self.body.x, h[1] - self.body.z);
                let d = (dx * dx + dz * dz).sqrt();
                if d > 22.0 {
                    (tx, tz) = (dx / d, dz / d);
                }
            }
        }
        if self.t == ENDERMAN {
            self.tp_cd -= dt;
            let hit = self.hurt > 0.33 && r.next() < 0.7;
            let chase = self.angry > 0.0 && dist > 9.0;
            if hit || self.body.in_water || (chase && self.tp_cd <= 0.0) {
                let near = if chase && !hit && !self.body.in_water { Some(s.p) } else { None };
                if self.teleport(w, near, r) {
                    self.tp_cd = 3.0;
                }
            }
        }

        if self.t == ARMADILLO && self.rolled > 0.0 {
            (tx, tz, face) = (0.0, 0.0, false);
        }
        if face || tx != 0.0 || tz != 0.0 {
            let target = if face { atan2(px, pz) } else { atan2(tx, tz) };
            self.turn_to(target, dt, 8.0);
        }
        let k = (dt * if self.body.on_ground || self.body.in_water { 8.0 } else { 2.0 }).min(1.0);
        self.body.vx += (tx * speed - self.body.vx) * k;
        self.body.vz += (tz * speed - self.body.vz) * k;
        if self.body.in_water || self.body.in_lava {
            self.body.vy += (2.2 - self.body.vy) * (dt * 3.0).min(1.0); // boia
        } else {
            // o Redemoinho cai devagar, como uma folha
            self.body.vy = (self.body.vy - if self.t == BREEZE { 14.0 } else { 28.0 } * dt).max(-50.0);
        }
        if self.body.hit_wall && (tx != 0.0 || tz != 0.0) {
            if self.t == SPIDER {
                self.body.vy = 3.5; // escala paredes
            } else if self.body.on_ground || self.body.in_water {
                self.body.vy = 7.6; // pula um degrau (ou sai da água)
            }
        }
        if self.t == RABBIT && self.body.on_ground && (tx != 0.0 || tz != 0.0) {
            self.body.vy = 5.2; // coelho anda aos pulos
        }
        self.body.do_move(dt, w, false);
        self.walk += (self.body.vx * self.body.vx + self.body.vz * self.body.vz).sqrt() * dt;
        if self.body.landed_fall > 4.0 && self.t != BREEZE {
            self.damage((self.body.landed_fall - 3.0).floor());
        }
        self.body.landed_fall = 0.0;
        if self.body.in_lava {
            self.damage(4.0 * dt);
        }
    }

    /// Guardião Cego: não enxerga. Vai até o último som que ouviu (o jogo põe em `listen`), fareja quem está a até
    /// 6 blocos de vez em quando e sente quem encosta nele. Golpe forte de perto; se o barulho veio de alguém longe
    /// ou que ele não alcança, para, carrega e solta um estrondo que atravessa paredes (`wants_shoot`).
    fn guardian<W: Blocks>(&mut self, dt: f64, s: &Sight<W>, r: &mut Rng) {
        let w = s.w;
        self.hurt -= dt;
        self.attack_cd -= dt;
        self.boom_cd -= dt;
        self.ai_timer -= dt;
        self.wants_attack = false;
        self.wants_shoot = false;
        self.body.vx = 0.0;
        self.body.vz = 0.0;
        if self.emerge > 0.0 || self.dig > 0.0 {
            // saindo do chão ou cavando para ir embora: parado, sem cair
            if self.emerge > 0.0 {
                self.emerge = (self.emerge - dt).max(0.0);
            } else {
                self.dig += dt;
            }
            return;
        }
        self.quiet += dt;
        if self.quiet >= LEAVE {
            self.dig = 0.001; // nada a ouvir: volta para o fundo
            self.listen = None;
            return;
        }
        let (px, pz, py) = (s.p[0] - self.body.x, s.p[2] - self.body.z, s.p[1] - self.body.y);
        let dist = (px * px + pz * pz).sqrt();
        // encostou nele: sente; e fareja quem está perto (devagar e agachado ajuda, mas não esconde de perto)
        if s.can_target && dist < 2.4 && py.abs() < 3.0 {
            self.listen = Some(s.p);
            self.quiet = 0.0;
        }
        self.sniff -= dt;
        if self.sniff <= 0.0 {
            self.sniff = 5.0 + r.next() * 3.0;
            if s.can_target && dist < 6.0 && py.abs() < 4.0 {
                self.listen = Some(s.p);
                self.quiet = 0.0;
            }
        }
        let (mut tx, mut tz, mut speed) = (0.0, 0.0, info(self.t).speed);
        let mut face = None;
        if self.boom > 0.0 {
            self.boom += dt;
            face = Some(atan2(px, pz));
            if self.boom >= BOOM_TIME {
                self.wants_shoot = true;
                self.boom = 0.0;
                self.boom_cd = 6.0 + r.next() * 2.0;
            }
        } else if let Some(l) = self.listen {
            let (dx, dz) = (l[0] - self.body.x, l[2] - self.body.z);
            let dd = (dx * dx + dz * dz).sqrt();
            // o som veio de um jogador que está longe ou que ele não consegue alcançar: estrondo
            let from_player = s.can_target && ((s.p[0] - l[0]).powi(2) + (s.p[2] - l[2]).powi(2)).sqrt() < 4.0;
            if self.body.hit_wall || (dd > 1.5 && (self.body.vx.abs() + self.body.vz.abs()) < 0.3) {
                self.stuck += dt;
            } else {
                self.stuck = (self.stuck - dt).max(0.0);
            }
            // longe, ou perto mas fora do alcance da mão (no alto de um pilar, atrás de uma parede)
            let unreachable = self.stuck > 1.5 || (dist < 3.0 && py.abs() > 2.2);
            let far = dist < BOOM_RANGE && py.abs() < 10.0 && (dist > 5.0 || unreachable);
            if from_player && far && self.boom_cd <= 0.0 && (unreachable || r.next() < dt * 0.3) {
                self.boom = 0.001;
                self.stuck = 0.0;
            } else if dd > 1.2 {
                tx = dx / dd;
                tz = dz / dd;
                speed *= 1.5;
            } else {
                self.listen = None; // chegou e não achou ninguém: fica escutando
                self.ai_timer = 2.0 + r.next() * 2.0;
            }
        } else if self.ai_timer <= 0.0 {
            self.ai_timer = 3.0 + r.next() * 4.0;
            let a = r.next() * std::f64::consts::TAU;
            (self.dir_x, self.dir_z) = if r.next() < 0.5 { (0.0, 0.0) } else { (a.sin(), a.cos()) };
        } else {
            (tx, tz) = (self.dir_x, self.dir_z);
            speed *= 0.4;
        }
        // golpe em quem está encostado (e que ele já percebeu)
        if s.can_target && self.listen.is_some() && self.boom <= 0.0 && dist < 2.1 && py.abs() < 2.2 {
            (tx, tz) = (0.0, 0.0);
            face = Some(atan2(px, pz));
            if self.attack_cd <= 0.0 {
                self.wants_attack = true;
                self.attack_cd = 1.6;
            }
        }
        if let Some(f) = face {
            self.turn_to(f, dt, 6.0);
        } else if tx != 0.0 || tz != 0.0 {
            self.turn_to(atan2(tx, tz), dt, 4.0);
        }
        self.body.vx = tx * speed;
        self.body.vz = tz * speed;
        if self.body.in_water || self.body.in_lava {
            self.body.vy += (2.2 - self.body.vy) * (dt * 3.0).min(1.0);
        } else {
            self.body.vy = (self.body.vy - 28.0 * dt).max(-50.0);
        }
        if self.body.hit_wall && (tx != 0.0 || tz != 0.0) && (self.body.on_ground || self.body.in_water) {
            self.body.vy = 7.6;
        }
        self.body.do_move(dt, w, false);
        self.walk += (self.body.vx * self.body.vx + self.body.vz * self.body.vz).sqrt() * dt;
        self.body.landed_fall = 0.0;
    }

    /// Baleia-nuvem: com piloto, vai para onde ele manda (`steer`); sozinha, passeia devagar flutuando a uns
    /// blocos do chão (o filhote mais baixo). Não cai nem toma dano de queda.
    fn whale<W: Blocks>(&mut self, dt: f64, s: &Sight<W>, r: &mut Rng) {
        let w = s.w;
        self.hurt -= dt;
        self.ai_timer -= dt;
        self.spin += dt;
        self.body.update_fluids(w);
        let k = (dt * 2.5).min(1.0);
        if let Some(st) = self.steer.take() {
            self.turn_to(st[3], dt, 2.5);
            self.body.vx += (st[0] - self.body.vx) * k;
            self.body.vy += (st[1] - self.body.vy) * k;
            self.body.vz += (st[2] - self.body.vz) * k;
        } else {
            let (x, z) = (self.body.x.floor() as i32, self.body.z.floor() as i32);
            let mut ground = self.body.y - 24.0;
            for d in 0..24 {
                let y = (self.body.y - d as f64).floor() as i32;
                let b = w.get(x, y, z);
                if crate::block::solid(b) || crate::block::is_water(b) {
                    ground = (y + 1) as f64;
                    break;
                }
            }
            let hover = if self.is_baby() { 2.5 } else { 5.0 };
            let want = ((ground + hover - self.body.y) * 0.8).clamp(-1.2, 1.2);
            if self.ai_timer <= 0.0 {
                self.ai_timer = 4.0 + r.next() * 5.0;
                let a = r.next() * std::f64::consts::TAU;
                (self.dir_x, self.dir_z) = if r.next() < 0.3 { (0.0, 0.0) } else { (a.sin(), a.cos()) };
            }
            if self.body.hit_wall {
                (self.dir_x, self.dir_z) = (-self.dir_x, -self.dir_z);
            }
            let sp = info(self.t).speed;
            self.body.vx += (self.dir_x * sp - self.body.vx) * k * 0.6;
            self.body.vz += (self.dir_z * sp - self.body.vz) * k * 0.6;
            self.body.vy += (want - self.body.vy) * k;
            if self.dir_x != 0.0 || self.dir_z != 0.0 {
                self.turn_to(atan2(self.dir_x, self.dir_z), dt, 1.2);
            }
        }
        if self.body.in_water {
            self.body.vy = self.body.vy.max(1.5); // sai da água
        }
        self.body.do_move(dt, w, false);
        self.walk += (self.body.vx * self.body.vx + self.body.vz * self.body.vz).sqrt() * dt;
        self.body.landed_fall = 0.0;
    }

    /// Guardião: quanto do corpo está enterrado (0 a 1) saindo do chão ou indo embora.
    pub fn sunk(&self) -> f64 {
        if self.t != GUARDIAN {
            0.0
        } else if self.emerge > 0.0 {
            self.emerge / EMERGE_TIME
        } else {
            (self.dig / DIG_TIME).min(1.0)
        }
    }

    /// Enderman: some e aparece em outro lugar firme (perto do alvo, se estiver perseguindo).
    pub fn teleport<W: Blocks>(&mut self, w: &W, near: Option<[f64; 3]>, r: &mut Rng) -> bool {
        for _ in 0..12 {
            let (cx, cy, cz, reach) = match near {
                Some(p) => (p[0], p[1], p[2], 4.0),
                None => (self.body.x, self.body.y, self.body.z, 12.0),
            };
            let (x, z) = ((cx + (r.next() - 0.5) * 2.0 * reach).floor() + 0.5, (cz + (r.next() - 0.5) * 2.0 * reach).floor() + 0.5);
            for dy in (-5..=4).rev() {
                let y = cy.floor() as i32 + dy;
                let ground = w.get(x as i32 - (x < 0.0) as i32, y - 1, z as i32 - (z < 0.0) as i32);
                if !block::solid(ground) {
                    continue;
                }
                let mut test = self.body.clone();
                (test.x, test.y, test.z) = (x, y as f64 + 0.01, z);
                let dry = !block::is_water(w.get(x.floor() as i32, y, z.floor() as i32));
                if dry && !test.collides(w) {
                    (test.vx, test.vy, test.vz, test.fall_dist) = (0.0, 0.0, 0.0, 0.0);
                    self.body = test;
                    return true;
                }
                break;
            }
        }
        false
    }

    /// Peixes, tubarão e narval: nadam em 3D só dentro da água; fora dela caem, se debatem e perdem vida.
    fn swim<W: Blocks>(&mut self, dt: f64, s: &Sight<W>, r: &mut Rng) {
        let w = s.w;
        self.hurt -= dt;
        self.ai_timer -= dt;
        self.flee -= dt;
        self.attack_cd -= dt;
        self.wants_attack = false;
        self.wants_bite = false;
        let fl = |v: f64| v.floor() as i32;
        let water = block::is_water(w.get(fl(self.body.x), fl(self.body.y + 0.15), fl(self.body.z)));
        self.body.in_water = water;
        let look = if self.t == SHARK { 2.4 } else if self.t == NARWHAL { 1.8 } else { 0.6 };
        if water {
            self.out_of_water = 0.0;
            let (dx, dy, dz) = (s.p[0] - self.body.x, s.p[1] + 0.6 - self.body.y, s.p[2] - self.body.z);
            let d3 = (dx * dx + dy * dy + dz * dz).sqrt();
            let prey_in_water = block::is_water(w.get(fl(s.p[0]), fl(s.p[1] + 0.5), fl(s.p[2])));
            if self.t == SHARK && !self.calm && s.can_target && prey_in_water && d3 < 16.0 {
                self.dir_x = dx / d3;
                self.dir_y = dy / d3;
                self.dir_z = dz / d3;
                if d3 < 2.7 && self.attack_cd <= 0.0 {
                    self.wants_attack = true;
                    self.attack_cd = 4.5;
                }
            } else if let (true, Some((tp, _, small))) = (self.t == SHARK || self.t == NARWHAL, s.target) {
                let (ex, ey, ez) = (tp[0] - self.body.x, tp[1] + 0.2 - self.body.y, tp[2] - self.body.z);
                let d = (ex * ex + ey * ey + ez * ez).sqrt().max(0.01);
                self.dir_x = ex / d;
                self.dir_y = ey / d;
                self.dir_z = ez / d;
                let reach = if self.t == NARWHAL { 2.6 } else if small { 1.9 } else { 2.8 };
                if d < reach && self.attack_cd <= 0.0 {
                    self.wants_bite = true;
                    self.attack_cd = if self.t == NARWHAL { 1.3 } else if small { 3.0 } else { 3.5 };
                }
            } else if self.flee > 0.0 && self.t != SHARK {
                let (ex, ez) = (self.body.x - s.p[0], self.body.z - s.p[2]);
                let l = (ex * ex + ez * ez).sqrt().max(0.01);
                self.dir_x = ex / l;
                self.dir_z = ez / l;
                self.dir_y = 0.0;
            } else if let Some((g, stop)) = self.goal {
                let (ex, ey, ez) = (g[0] - self.body.x, g[1] - self.body.y, g[2] - self.body.z);
                let d = (ex * ex + ey * ey + ez * ez).sqrt().max(0.01);
                let go = if d > stop { 1.0 / d } else { 0.0 };
                (self.dir_x, self.dir_y, self.dir_z) = (ex * go, ey * go, ez * go);
            } else if self.ai_timer <= 0.0 {
                self.ai_timer = 1.5 + r.next() * 3.0;
                let a = r.next() * std::f64::consts::TAU;
                self.dir_x = a.sin();
                self.dir_z = a.cos();
                self.dir_y = (r.next() - 0.5) * 0.6;
                if r.next() < if self.t == SHARK { 0.05 } else { 0.25 } {
                    self.dir_x = 0.0;
                    self.dir_z = 0.0;
                    self.dir_y = 0.0;
                }
            }
            // não sai da água: se o ponto à frente não for água, vira para o outro lado
            let (ax, ay, az) = (fl(self.body.x + self.dir_x * look), fl(self.body.y + 0.15 + self.dir_y * look), fl(self.body.z + self.dir_z * look));
            if (self.dir_x != 0.0 || self.dir_z != 0.0 || self.dir_y != 0.0) && !block::is_water(w.get(ax, ay, az)) {
                if self.t == SHARK && self.dir_y > 0.0 {
                    self.dir_y = 0.0;
                } else {
                    self.dir_x = -self.dir_x;
                    self.dir_z = -self.dir_z;
                    self.dir_y = -self.dir_y * 0.5;
                    self.ai_timer = 0.8;
                }
            }
            let speed = info(self.t).speed
                * if self.flee > 0.0 { 2.2 } else if s.target.is_some() { 1.5 } else { 1.0 }
                * if self.t == SHARK && self.wants_attack { 0.6 } else { 1.0 };
            let k = (dt * if self.t == SHARK { 2.0 } else { 4.0 }).min(1.0);
            self.body.vx += (self.dir_x * speed - self.body.vx) * k;
            self.body.vy += (self.dir_y * speed - self.body.vy) * k;
            self.body.vz += (self.dir_z * speed - self.body.vz) * k;
            if self.dir_x != 0.0 || self.dir_z != 0.0 {
                let t = atan2(self.dir_x, self.dir_z);
                self.turn_to(t, dt, if self.t == SHARK { 3.0 } else { 6.0 });
            }
            self.body.do_move(dt, w, true);
        } else {
            self.body.vy -= 28.0 * dt;
            if self.body.on_ground && r.next() < dt * 3.0 {
                // se debate
                self.body.vy = if self.t == SHARK { 2.0 } else { 4.0 };
                self.body.vx = (r.next() - 0.5) * 3.0;
                self.body.vz = (r.next() - 0.5) * 3.0;
                self.yaw += (r.next() - 0.5) * 2.0;
            }
            self.body.vx *= (1.0 - dt * 2.0).max(0.0);
            self.body.vz *= (1.0 - dt * 2.0).max(0.0);
            self.body.do_move(dt, w, false);
            self.out_of_water += dt;
            if self.out_of_water > 1.0 {
                self.out_of_water = 0.0;
                self.damage(1.0);
            }
        }
        self.body.landed_fall = 0.0;
        self.walk += ((self.body.vx * self.body.vx + self.body.vz * self.body.vz).sqrt() + 0.6) * dt * 3.0;
    }

    /// Pássaro: pousado, anda aos pulinhos e voa quando alguém chega perto; no ar plana acima do chão.
    fn fly<W: Blocks>(&mut self, dt: f64, s: &Sight<W>, r: &mut Rng) {
        let w = s.w;
        self.hurt -= dt;
        self.ai_timer -= dt;
        self.flee -= dt;
        self.wants_attack = false;
        self.body.update_fluids(w);
        let (px, pz) = (s.p[0] - self.body.x, s.p[2] - self.body.z);
        let dist = (px * px + pz * pz).sqrt();
        if !self.flying {
            if (!self.calm && (dist < 5.0 || r.next() < dt * 0.07)) || self.flee > 0.0 || self.body.in_water {
                self.flying = true;
                self.landing = false;
                self.body.vy = 5.0;
                self.ai_timer = 0.0;
            } else {
                if self.ai_timer <= 0.0 {
                    self.ai_timer = 0.6 + r.next() * 1.5;
                    let a = r.next() * std::f64::consts::TAU;
                    let hop = r.next() < 0.5;
                    self.dir_x = if hop { a.sin() } else { 0.0 };
                    self.dir_z = if hop { a.cos() } else { 0.0 };
                    if hop && self.body.on_ground {
                        self.body.vy = 3.0;
                    }
                    if hop {
                        self.yaw = a;
                    }
                }
                if let Some((g, stop)) = self.goal {
                    // pousado: vai pulando até o par ou a comida
                    let (dx, dz) = (g[0] - self.body.x, g[2] - self.body.z);
                    let d = (dx * dx + dz * dz).sqrt().max(0.01);
                    let go = if d > stop { 1.0 / d } else { 0.0 };
                    (self.dir_x, self.dir_z) = (dx * go, dz * go);
                    self.yaw = atan2(dx, dz);
                    if go > 0.0 && self.body.on_ground {
                        self.body.vy = 3.0;
                    }
                }
                let k = (dt * 6.0).min(1.0);
                self.body.vx += (self.dir_x * 0.8 - self.body.vx) * k;
                self.body.vz += (self.dir_z * 0.8 - self.body.vz) * k;
                if self.body.on_ground {
                    self.dir_x *= 0.9;
                    self.dir_z *= 0.9;
                }
                self.body.vy -= 28.0 * dt;
                self.body.do_move(dt, w, false);
                self.walk += (self.body.vx * self.body.vx + self.body.vz * self.body.vz).sqrt() * dt;
                self.body.landed_fall = 0.0;
                return;
            }
        }
        if self.ai_timer <= 0.0 {
            self.ai_timer = 2.0 + r.next() * 3.0;
            let mut a = r.next() * std::f64::consts::TAU;
            if self.flee > 0.0 || dist < 7.0 {
                a = atan2(-px, -pz) + (r.next() - 0.5) * 1.2;
            }
            self.dir_x = a.sin();
            self.dir_z = a.cos();
            self.cruise = 5.0 + r.next() * 9.0;
            self.landing = self.flee <= 0.0 && dist > 10.0 && r.next() < 0.3;
        }
        if self.calm && self.flee <= 0.0 {
            self.landing = true; // com par ou comida à vista, desce
        }
        let (bx, bz, by) = (self.body.x.floor() as i32, self.body.z.floor() as i32, self.body.y.floor() as i32);
        let mut ground = by - 30;
        let mut yy = by;
        while yy > by - 30 {
            let b = w.get(bx, yy, bz);
            if block::solid(b) || block::is_leaves(b) || block::is_water(b) {
                ground = yy;
                break;
            }
            yy -= 1;
        }
        let want = (if self.landing { ground as f64 + 1.0 } else { ground as f64 + 1.0 + self.cruise }).min((crate::world::SY + 6) as f64);
        self.body.vy += (((want - self.body.y) * 1.2).clamp(-4.0, 4.0) - self.body.vy) * (dt * 2.5).min(1.0);
        let speed = info(BIRD).speed * if self.landing { 0.5 } else { 1.0 } * if self.flee > 0.0 { 1.4 } else { 1.0 };
        let k = (dt * 2.0).min(1.0);
        self.body.vx += (self.dir_x * speed - self.body.vx) * k;
        self.body.vz += (self.dir_z * speed - self.body.vz) * k;
        let t = atan2(self.body.vx, self.body.vz);
        self.turn_to(t, dt, 5.0);
        self.body.do_move(dt, w, false);
        if self.body.hit_wall {
            self.dir_x = -self.dir_x;
            self.dir_z = -self.dir_z;
            self.body.vy = 3.0;
        }
        self.walk += dt * if self.landing { 2.5 } else { 4.0 };
        self.body.landed_fall = 0.0;
        if self.landing && self.body.on_ground {
            self.flying = false;
            self.landing = false;
            self.body.vx = 0.0;
            self.body.vz = 0.0;
            self.ai_timer = 1.0;
        }
        if self.body.in_water {
            self.body.vy = 4.0;
            self.landing = false;
        }
    }

    pub fn damage(&mut self, d: f64) {
        let d = if self.t == VIGIA && self.heart.is_some() {
            0.0 // o Vigia só morre quando o Cerne dele é quebrado
        } else if self.t == ARMADILLO && self.rolled > 0.0 {
            d * 0.25 // enrolado, a casca segura quase tudo
        } else if self.t == WOLF && self.armor > 0 {
            self.armor = (self.armor - d.ceil() as i32).max(0); // a armadura aguenta o golpe
            0.0
        } else {
            d
        };
        self.health -= d;
        self.hurt = 0.35;
        // apanhar acaba com o namoro e com a calma
        self.love = 0.0;
        self.sit_after = false;
        self.calm = false;
        self.goal = None;
        if self.fighter() {
            if self.tamed {
                self.sitting = false; // o lobo domesticado levanta para se defender
            } else {
                self.angry = 25.0; // lobo selvagem, urso, tigre e boi revidam
            }
        } else if self.t == NARWHAL && self.target.is_some() {
        } else if self.t == ARMADILLO {
            self.rolled = 4.0;
        } else if !self.hostile() && self.t != SHARK && !self.scorpion() {
            self.flee = 4.0;
        }
    }

    /// Itens que a criatura deixa ao morrer: (item, quantidade), como no Mob.drops do Java.
    pub fn drops(&self, r: &mut Rng) -> Vec<(i32, i32)> {
        let n = |r: &mut Rng, k: i32| (r.next() * k as f64) as i32; // nextInt(k)
        if self.is_baby() {
            return Vec::new(); // filhote não solta nada
        }
        let v: Vec<(i32, i32)> = match self.t {
            VILLAGER => vec![],
            IRON_GOLEM => vec![(IRON_INGOT, 3 + n(r, 3))],
            ENDERMAN => vec![(crate::combat::ENDER_PEARL, n(r, 2))],
            VIGIA => vec![],
            ARMADILLO => vec![(SCUTE, n(r, 2))],
            BREEZE => vec![(crate::wind::ROD, 1 + n(r, 2))],
            // Guardião Cego: diamantes e sensores de eco
            GUARDIAN => vec![(204, 2 + n(r, 3)), (554, 1 + n(r, 2))],
            WHALE => if self.harness { vec![(crate::whale::HARNESS, 1)] } else { vec![] },
            BOGGED => {
                let b = n(r, 3);
                let a = if n(r, 2) == 0 { 1 + n(r, 2) } else { 0 };
                vec![(BONE, b), (ARROW, 1 + a)]
            }
            COPPER_GOLEM => {
                let mut v = vec![(crate::copper::INGOT, 1 + n(r, 3))];
                if !self.carry.empty() {
                    v.push((self.carry.id, self.carry.count));
                }
                v
            }
            PIG => vec![(RAW_PORK, 1 + n(r, 2))],
            SHEEP => vec![(block::WOOL as i32, 1), (RAW_MUTTON, 1 + n(r, 2))],
            CHICKEN => vec![(RAW_CHICKEN, 1), (FEATHER, n(r, 3))],
            SPIDER => {
                let s = n(r, 3);
                vec![(STRING, s), (COAL, if n(r, 4) == 0 { 1 } else { 0 })]
            }
            SKELETON => {
                let b = n(r, 3);
                let a = if n(r, 2) == 0 { 1 + n(r, 2) } else { 0 };
                vec![(BONE, b), (ARROW, a)]
            }
            FISH | TROPICAL => vec![(RAW_FISH, 1)],
            COW => {
                let leather = n(r, 3);
                vec![(RAW_MEAT, 1 + n(r, 3)), (LEATHER, leather)]
            }
            CREEPER => vec![(GUNPOWDER, n(r, 3))],
            WOLF => {
                if self.tamed {
                    vec![]
                } else {
                    vec![(BONE, n(r, 2))]
                }
            }
            FOX => vec![(LEATHER, n(r, 2))],
            DEER => vec![(RAW_MEAT, 1 + n(r, 3)), (LEATHER, n(r, 3))],
            RABBIT => vec![(RAW_MEAT, 1)],
            BEAR => vec![(RAW_MEAT, 2 + n(r, 3)), (LEATHER, 1 + n(r, 2))],
            POLAR_BEAR => vec![(RAW_MEAT, 1 + n(r, 2)), (RAW_FISH, 1 + n(r, 2)), (LEATHER, 1 + n(r, 2))],
            PENGUIN => vec![(FEATHER, 1 + n(r, 2)), (RAW_FISH, n(r, 2))],
            MUSKOX => vec![(RAW_MEAT, 2 + n(r, 2)), (LEATHER, 1 + n(r, 2)), (block::WOOL as i32, n(r, 2))],
            NARWHAL => vec![(RAW_FISH, 2 + n(r, 3)), (BONE, 1)],
            SEAL => vec![(RAW_FISH, 1 + n(r, 2)), (LEATHER, 1 + n(r, 2))],
            BIRD => vec![(FEATHER, 1 + n(r, 2))],
            SALMON => vec![(RAW_FISH, 1 + n(r, 2))],
            SHARK => vec![(RAW_FISH, 3 + n(r, 3)), (BONE, n(r, 2))],
            TIGER | WHITE_TIGER => vec![(RAW_MEAT, 1 + n(r, 3)), (LEATHER, 1 + n(r, 2))],
            CAT | SCORPION => vec![(STRING, n(r, 2))],
            EMPEROR => vec![(STRING, 1 + n(r, 2)), (BONE, n(r, 2)), (GUNPOWDER, n(r, 2))],
            _ => {
                // morto-vivo
                if r.next() < 0.03 {
                    vec![(if r.next() < 0.5 { 297 } else { 298 }, 1)]
                } else if r.next() < 0.06 {
                    vec![(IRON_INGOT, 1)]
                } else if r.next() < 0.4 {
                    vec![(COAL, 1 + n(r, 2))]
                } else {
                    vec![]
                }
            }
        };
        v.into_iter().filter(|p| p.1 > 0).collect()
    }

    /// Distância ao longo do raio até a caixa da criatura, ou None se não acerta (para bater nela).
    pub fn ray_hit(&self, o: [f64; 3], d: [f64; 3]) -> Option<f64> {
        let b = &self.body;
        let lo = [b.x - b.hw, b.y, b.z - b.hw];
        let hi = [b.x + b.hw, b.y + b.h, b.z + b.hw];
        let (mut tmin, mut tmax) = (0.0f64, 1e9f64);
        for i in 0..3 {
            if d[i].abs() < 1e-9 {
                if o[i] < lo[i] || o[i] > hi[i] {
                    return None;
                }
            } else {
                let (t1, t2) = ((lo[i] - o[i]) / d[i], (hi[i] - o[i]) / d[i]);
                tmin = tmin.max(t1.min(t2));
                tmax = tmax.min(t1.max(t2));
                if tmin > tmax {
                    return None;
                }
            }
        }
        Some(tmin)
    }

    // ------------------------------------------------------------------ desenho
    fn palette(&self) -> Option<&'static [u32]> {
        let p = &data().palettes;
        let pick = |name: &str, row: usize| p.get(name).and_then(|r| r.get(row.min(r.len().saturating_sub(1)))).map(|v| v.as_slice());
        match self.t {
            BIRD => pick("BIRD_COLORS", self.variant()),
            TROPICAL => pick("TROPICAL_COLORS", self.variant()),
            CAT => pick("CAT_COLORS", self.variant()),
            VILLAGER => pick("VILLAGER_COLORS", self.id.rem_euclid(5) as usize),
            TIGER => pick("TIGER_COLORS", 0),
            WHITE_TIGER => pick("WHITE_TIGER_COLORS", 0),
            SCORPION => pick("SCORPION_COLORS", 0),
            EMPEROR => pick("EMPEROR_COLORS", 0),
            _ => None,
        }
    }

    fn current_model(&self) -> &'static [MBox] {
        let m = &data().models;
        let name = if self.t == SKELETON && self.aim > 0.05 {
            "SKELETON_AIM".to_string()
        } else if self.t == BOGGED && self.aim > 0.05 {
            "BOGGED_AIM".to_string()
        } else if self.t == WOLF {
            (match (self.sitting, self.tamed) {
                (true, true) => "WOLF_SIT_TAMED",
                (true, false) => "WOLF_SIT",
                (false, true) => "WOLF_TAMED",
                _ => "9",
            })
            .to_string()
        } else if self.t == ARMADILLO && self.rolled > 0.0 {
            "ARMADILLO_ROLL".to_string()
        } else if self.t == WHALE && self.harness {
            "WHALE_HARNESS".to_string()
        } else if self.t == DEER && !self.is_baby() && self.id.rem_euclid(2) == 0 {
            "DEER_STAG".to_string()
        } else {
            self.t.to_string()
        };
        m.get(&name).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Desenha a criatura (Mob.writeModel do Java): cada caixa com as pernas, asas e caudas animadas.
    pub fn draw(&self, ui: &mut crate::ui::Ui, light: f32) {
        let (cy, sy) = (self.yaw.cos() as f32, self.yaw.sin() as f32);
        let spd = ((self.body.vx * self.body.vx + self.body.vz * self.body.vz).sqrt() / 1.5).min(1.0);
        let swing = ((self.walk * 5.5).sin() * spd) as f32;
        let red = self.hurt > 0.0;
        let flash = self.fuse > 0.0 && ((self.fuse * 9.0) as i32) % 2 == 0;
        let swell = if self.fuse > 0.0 { 1.0 + 0.18 * (self.fuse / FUSE_TIME).min(1.0) as f32 } else { 1.0 };
        let palette = self.palette();
        let wing_a = if self.t == WHALE {
            ((self.spin * 1.6).sin() * 0.35) as f32 // as nadadeiras da baleia remam no ar devagar
        } else if self.t == BIRD { if self.flying { ((self.walk * 7.0).sin() * 0.9 + 0.15) as f32 } else { -1.35 } } else { 0.0 };
        let tail_a = ((self.walk * 5.0).sin() * if self.t == SHARK || self.t == NARWHAL { 0.3 } else { 0.45 }) as f32;
        let (x, y, z) = (self.body.x as f32, (self.body.y - self.sunk() * self.body.h) as f32, self.body.z as f32);
        const SHADE: [f32; 6] = [0.8, 0.8, 1.0, 0.55, 0.7, 0.7];
        // cantos de cada face (na ordem dos índices 0..7: bit 0 = x, bit 1 = y, bit 2 = z)
        const FACES: [[usize; 4]; 6] = [[1, 3, 7, 5], [0, 4, 6, 2], [2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [0, 2, 3, 1]];
        let spider = self.t == SPIDER || self.scorpion();
        let scale = if self.t == MUSKOX { 1.3f32 } else { 1.0 } * if self.is_baby() { crate::breeding::BABY_SCALE as f32 } else { 1.0 };
        let model = self.current_model();
        // lobo com armadura: uma capa de escamas por cima do corpo (a maior caixa sem perna)
        let armor_box = (self.t == WOLF && self.armor > 0)
            .then(|| model.iter().filter(|b| b.leg == 0).max_by(|a, b| (a.s[0] * a.s[1] * a.s[2]).total_cmp(&(b.s[0] * b.s[1] * b.s[2]))))
            .flatten()
            .map(|b| MBox { s: [b.s[0] + 0.07, b.s[1] + 0.07, b.s[2] * 0.85], color: 0xA8705C, ..*b });
        for bx in model.iter().chain(armor_box.iter()) {
            let mut oz = 0.0;
            let mut mode = 0;
            let mut angle = 0.0f32;
            if bx.leg == 1 || bx.leg == 2 {
                angle = if bx.leg == 1 { 1.0 } else { -1.0 } * swing * 0.7;
                mode = 1;
            } else if bx.leg == 5 || bx.leg == 6 {
                angle = if bx.leg == 5 { wing_a } else { -wing_a };
                mode = 2;
            } else if bx.leg == 7 {
                angle = tail_a;
                mode = 3;
            } else if (8..=10).contains(&bx.leg) {
                // Redemoinho: hastes e anéis girando em volta do corpo
                angle = (self.spin * [1.0, -1.6, 2.3][bx.leg as usize - 8]) as f32;
                mode = 4;
            } else if bx.leg != 0 {
                mode = 1;
            }
            if spider && (1..=4).contains(&bx.leg) {
                oz = ((self.walk * 7.0 + bx.leg as f64 * 2.0).sin() * 0.12 * ((swing as f64) * 3.0 + 0.05).min(1.0)) as f32;
                angle = 0.0;
            }
            let (hx, hy, hz) = (bx.s[0] / 2.0 * swell, bx.s[1] / 2.0, bx.s[2] / 2.0 * swell);
            let mut c = [[0f32; 3]; 8];
            for (i, ci) in c.iter_mut().enumerate() {
                let (mut lx, mut ly, mut lz) = (if i & 1 == 0 { -hx } else { hx }, if i & 2 == 0 { -hy } else { hy }, if i & 4 == 0 { -hz } else { hz });
                if mode == 2 && angle != 0.0 {
                    let rx = bx.c[0] + lx - bx.piv;
                    let (ca, sa) = (angle.cos(), angle.sin());
                    let (nx, ny) = (rx * ca - ly * sa, rx * sa + ly * ca);
                    lx = nx + bx.piv - bx.c[0];
                    ly = ny;
                } else if mode == 3 && angle != 0.0 {
                    let (rz, rx) = (bx.c[2] + lz - bx.piv, bx.c[0] + lx);
                    let (ca, sa) = (angle.cos(), angle.sin());
                    let (nx, nz) = (rx * ca + rz * sa, -rx * sa + rz * ca);
                    lx = nx - bx.c[0];
                    lz = nz + bx.piv - bx.c[2];
                } else if mode == 4 {
                    let (rx, rz) = (bx.c[0] + lx, bx.c[2] + lz);
                    let (ca, sa) = (angle.cos(), angle.sin());
                    lx = rx * ca - rz * sa - bx.c[0];
                    lz = rx * sa + rz * ca - bx.c[2];
                } else if mode == 1 && angle != 0.0 {
                    let pv = if bx.piv.is_nan() { hy } else { bx.piv - bx.c[1] };
                    let py = ly - pv;
                    let (ny, nz) = (py * angle.cos() - lz * angle.sin(), py * angle.sin() + lz * angle.cos());
                    ly = ny + pv;
                    lz = nz;
                }
                let (mx, my, mz) = ((bx.c[0] + lx) * scale, (bx.c[1] + ly) * scale, (bx.c[2] + lz + oz) * scale);
                *ci = [x + mx * cy + mz * sy, y + my, z - mx * sy + mz * cy];
            }
            let mut col = bx.color;
            if let Some(p) = palette {
                if col >= 1 && col as usize <= p.len() {
                    col = p[col as usize - 1];
                }
            }
            if self.climate != 0 && !bx.glow {
                col = climate_color(self.t, self.climate, col);
            }
            if self.t == GUARDIAN && bx.glow && self.boom > 0.0 {
                // carregando o estrondo: o peito e as antenas clareiam até quase branco
                let k = (self.boom / BOOM_TIME).min(1.0) as f32;
                let m = |v: u32| ((v & 255) as f32 + (255.0 - (v & 255) as f32) * k * 0.85) as u32;
                col = m(col >> 16) << 16 | m(col >> 8) << 8 | m(col);
            }
            if self.t == COPPER_GOLEM && self.copper > 0 && !bx.glow {
                col = crate::copper::patina(col, self.copper);
            }
            for (f, face) in FACES.iter().enumerate() {
                let l = if bx.glow { 1.0 } else { SHADE[f] * light };
                let (mut r, mut g, mut b) = (((col >> 16) & 255) as f32 / 255.0 * l, ((col >> 8) & 255) as f32 / 255.0 * l, (col & 255) as f32 / 255.0 * l);
                if red {
                    r = r * 0.5 + 0.5 * l;
                    g *= 0.45;
                    b *= 0.45;
                }
                if flash {
                    r = r * 0.35 + 0.65;
                    g = g * 0.35 + 0.65;
                    b = b * 0.35 + 0.65;
                }
                ui.solid_quad([c[face[0]], c[face[1]], c[face[2]], c[face[3]]], [r, g, b, 1.0]);
            }
        }
        if self.love > 0.0 {
            // corações subindo e descendo em cima do animal apaixonado (cruzados, para aparecer de qualquer lado)
            const HEART: [[f32; 4]; 5] = [[-0.045, 0.035, 0.07, 0.07], [0.045, 0.035, 0.07, 0.07], [0.0, -0.01, 0.17, 0.05], [0.0, -0.055, 0.10, 0.04], [0.0, -0.09, 0.04, 0.035]];
            let top = y + self.body.h as f32 + 0.3;
            for k in 0..3 {
                let phase = self.love as f32 * 4.0 + k as f32 * 2.1;
                let (ox, oy, oz) = ((k as f32 - 1.0) * 0.28, phase.sin() * 0.07 + if k == 1 { 0.18 } else { 0.0 }, phase.cos() * 0.08);
                let (hx, hz) = (x + ox * cy + oz * sy, z - ox * sy + oz * cy);
                for [px, py, w, h] in HEART {
                    for (ax, az, wx, wz) in [(px, 0.0, w, 0.03), (0.0, px, 0.03, w)] {
                        let mut c = [[0f32; 3]; 8];
                        for (i, ci) in c.iter_mut().enumerate() {
                            *ci = [
                                hx + ax + if i & 1 == 0 { -wx } else { wx } / 2.0,
                                top + oy + py + if i & 2 == 0 { -h } else { h } / 2.0,
                                hz + az + if i & 4 == 0 { -wz } else { wz } / 2.0,
                            ];
                        }
                        for face in FACES.iter() {
                            ui.solid_quad([c[face[0]], c[face[1]], c[face[2]], c[face[3]]], [0.93, 0.16, 0.28, 1.0]);
                        }
                    }
                }
            }
        }
    }
}

/// Cor de uma parte do bicho na variante de clima (1 frio, 2 quente): o porco do frio é mais escuro e peludo, o
/// do calor alaranjado; a vaca do frio é marrom-escura, a do calor avermelhada; o lobo do frio quase branco e o do
/// calor cor de areia. Os olhos e o que é bem escuro ficam como estão.
pub fn climate_color(t: usize, climate: u8, col: u32) -> u32 {
    let c = [((col >> 16) & 255) as f32 / 255.0, ((col >> 8) & 255) as f32 / 255.0, (col & 255) as f32 / 255.0];
    if c[0] + c[1] + c[2] < 0.45 {
        return col;
    }
    let out = match (t, climate) {
        (WOLF, 1) => [c[0] * 0.5 + 0.5, c[1] * 0.5 + 0.5, c[2] * 0.5 + 0.52],
        (WOLF, _) => [c[0] * 1.1, c[1] * 0.92, c[2] * 0.68],
        (_, 1) => [c[0] * 0.62, c[1] * 0.52, c[2] * 0.46],
        (CHICKEN, _) => [c[0] * 1.05, c[1] * 0.8, c[2] * 0.52],
        _ => [c[0] * 1.08, c[1] * 0.74, c[2] * 0.56],
    };
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32;
    b(out[0]) << 16 | b(out[1]) << 8 | b(out[2])
}

impl Mob {
    /// Texto no formato do Java (Mobs.save): tipo;x;y;z;direção;vida;id. Quem foi alimentado ou nasceu de um par
    /// ganha mais três campos (filhote;descanso;criado), que o Java ignora.
    pub fn save(&self) -> String {
        let mut s = format!("{};{:.2};{:.2};{:.2};{:.2};{:.1};{}", self.t, self.body.x, self.body.y, self.body.z, self.yaw, self.health, self.id);
        if self.bred || self.is_baby() || self.rest > 0.0 {
            s += &format!(";{};{};{}", self.baby.ceil(), self.rest.ceil(), self.bred as i32);
        } else if self.home.is_some() {
            s += ";0;0;0";
        }
        if let Some(h) = self.home {
            s += &format!(";{:.0};{:.0}", h[0], h[1]);
        } else if self.t == COPPER_GOLEM {
            // ";0;0;1" já foi escrito (bred); o golem acrescenta "g estágio,encerado,item,quantidade,desgaste"
            s += &format!(";g{},{},{},{},{}", self.copper, self.waxed as i32, self.carry.id, self.carry.count, self.carry.wear);
        } else if self.t == WHALE {
            // a baleia sempre grava os 3 campos do filhote e depois "w arreio"
            if !(self.bred || self.is_baby() || self.rest > 0.0) {
                s += ";0;0;1";
            }
            s += &format!(";w{}", self.harness as i32);
        }
        s
    }

    pub fn load(s: &str, rng: &mut Rng) -> Option<Mob> {
        let p: Vec<&str> = s.split(';').collect();
        if p.len() < 7 {
            return None;
        }
        let t: usize = p[0].trim().parse().ok()?;
        if t >= TYPES {
            return None;
        }
        let f = |i: usize| p[i].trim().parse::<f64>().ok();
        let mut m = Mob::new(t, f(1)?, f(2)?, f(3)?, p[6].trim().parse().ok()?, rng);
        m.yaw = f(4)?;
        m.health = f(5)?.clamp(1.0, info(t).hp);
        if p.len() >= 10 {
            m.set_baby(f(7)?.max(0.0));
            m.rest = f(8)?.max(0.0);
            m.bred = p[9].trim() == "1";
        }
        if p.len() >= 12 {
            m.home = Some([f(10)?, f(11)?]);
        }
        if let Some(w) = p.get(10).and_then(|g| g.trim().strip_prefix('w')) {
            m.harness = w.trim() == "1";
        }
        if let Some(g) = p.get(10).and_then(|g| g.trim().strip_prefix('g')) {
            let v: Vec<i32> = g.split(',').map(|x| x.parse().unwrap_or(0)).collect();
            if v.len() >= 5 {
                m.copper = v[0].clamp(0, 3) as u8;
                m.waxed = v[1] != 0;
                m.carry = crate::inventory::Stack::new(v[2], v[3], v[4]);
            }
        }
        Some(m)
    }

    /// Bichos de terra ficam no mundo (dormem com o pedaço); monstros, pássaros e peixes somem de longe.
    pub fn persistent(&self) -> bool {
        !self.hostile() && !self.tamed && (self.bred || (self.t != BIRD && !self.swimmer()))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modelos_do_java_carregam() {
        let d = data();
        assert_eq!(d.info.len(), TYPES);
        for t in 0..TYPES {
            assert!(!d.models[&t.to_string()].is_empty(), "modelo {t} vazio");
        }
        for v in ["SKELETON_AIM", "WOLF_SIT", "WOLF_TAMED", "WOLF_SIT_TAMED", "DEER_STAG", "ARMADILLO_ROLL"] {
            assert!(!d.models[v].is_empty(), "{v} vazio");
        }
        assert_eq!(info(PENGUIN).name, "Pinguim");
        assert_eq!(info(SHARK).hp, 25.0);
    }

    #[test]
    fn grava_e_le_igual_ao_java() {
        let mut r = Rng::new();
        // linha de um mundo salvo pelo Java
        let m = Mob::load("25;-39.84;24.00;-52.13;2.31;20.0;1", &mut r).unwrap();
        assert_eq!((m.t, m.id, m.health), (MUSKOX, 1, 20.0));
        assert_eq!(m.save(), "25;-39.84;24.00;-52.13;2.31;20.0;1");
    }

    #[test]
    fn vigia_so_morre_sem_o_cerne_e_tatu_enrolado_aguenta() {
        let mut r = Rng::new();
        let mut v = Mob::new(VIGIA, 0.0, 0.0, 0.0, 1, &mut r);
        assert!(v.hostile());
        v.heart = Some([3, 70, 4]);
        v.damage(100.0);
        assert_eq!(v.health, info(VIGIA).hp);
        v.heart = None;
        v.damage(5.0);
        assert!(v.health < info(VIGIA).hp);
        let mut t = Mob::new(ARMADILLO, 0.0, 0.0, 0.0, 2, &mut r);
        t.damage(4.0); // apanhou: enrola
        assert!(t.rolled > 0.0 && t.flee <= 0.0);
        let h = t.health;
        t.damage(4.0);
        assert_eq!(h - t.health, 1.0);
        let mut w = Mob::new(WOLF, 0.0, 0.0, 0.0, 3, &mut r);
        w.armor = WOLF_ARMOR_HP;
        w.damage(6.0);
        assert_eq!((w.health, w.armor), (info(WOLF).hp, WOLF_ARMOR_HP - 6));
        // cor de clima: o lobo do frio fica mais claro, o olho preto não muda
        assert!(climate_color(WOLF, 1, 0x808080) > 0x808080 && climate_color(WOLF, 1, 0x101010) == 0x101010);
    }

}
