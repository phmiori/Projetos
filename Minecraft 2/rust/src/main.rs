//! Mundo de Blocos em Rust — em transição a partir do jogo Java.
//!
//! O que já faz: abre o mesmo mundo salvo pelo jogo Java (ou um novo, pela semente), gera o terreno igualzinho
//! (mesmo código de geração, traduzido), desenha com os mesmos shaders e texturas, tem a física do jogador
//! (andar, pular, nadar, voar no criativo) e o ciclo de dia e noite, e usa as configurações do settings.properties.
//! Quebra e coloca blocos no criativo (escadas, lajes, portas, tochas na parede) e grava no mesmo formato do Java.
//! Ainda não tem: bichos, inventário, LAN, sobrevivência.
//!
//! Teclas: WASD anda, Espaço pula (dois toques: voa, no criativo), Shift desce voando, Ctrl corre,
//! botão esquerdo quebra, direito coloca (ou abre porta), do meio pega o bloco, 1-9 e a rodinha escolhem o bloco,
//! Esc solta o mouse (clique para prender de novo), F2 foto (pasta fotos/), F3 sombra dos cantos,
//! F4 (segurando) passa as horas depressa, F6 (criativo) troca o clima.
//!
//! Uso: mundo-de-blocos [--mundo pasta] [--semente N] [--posicao x y z yaw pitch] [--hora 0..1] [--comparar arquivo]

mod amigo_teste;
mod archaeology;
mod automation;
mod avatar;
mod block;
mod block_model;
mod bundle;
mod book;
mod breeding;
mod chat;
mod city;
mod combat;
mod commands;
mod explore;
mod farm;
mod village;
mod weather;
mod containers;
mod copper;
mod edit;
mod energy;
mod fluid;
mod inventory;
mod item_model;
mod items;
mod join;
mod light;
mod mesher;
mod guardian;
mod hand;
mod menu;
mod mob;
mod mobs;
mod net;
mod players;
mod noise;
mod options;
mod particles;
mod perf;
mod physics;
mod save;
mod screens;
mod shaders;
mod shadow;
mod sound;
mod survival;
mod textures;
mod tool_model;
mod tools;
mod trial;
mod abyss;
mod whale;
mod wind;
mod ui;
mod world;

use glow::HasContext;
use glutin::config::ConfigTemplateBuilder;
use glutin::context::{ContextApi, ContextAttributesBuilder, GlProfile, Version};
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::SwapInterval;
use glutin_winit::{DisplayBuilder, GlWindow};
use physics::{Input, Player};
use raw_window_handle::HasRawWindowHandle;
use save::DAY_LENGTH;

/// Teste da vitrine de energia: onde ela foi montada (o jogador pode subir um pouco depois).
static VITRINE_AT: std::sync::OnceLock<[i32; 3]> = std::sync::OnceLock::new();
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, WindowBuilder};
use world::{Chunk, Generator};
use inventory::{Inventory, Stack};

/// Qual tela está aberta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    /// menu inicial (lista de mundos) e a tela de criar mundo
    Menu,
    Create,
    /// trocas com um aldeão
    Trade,
    /// entrar no mundo de alguém pela LAN
    Join,
    /// configurações (abertas da pausa ou do menu)
    Settings,
    Play,
    Inventory,
    Pause,
    Dead,
}

enum Job {
    Load(i32, i32),
    Mesh(mesher::Region),
}
enum Done {
    Loaded(Chunk),
    Meshed(mesher::Mesh),
}

/// Os 6 planos do cone de visão (a, b, c, d: dentro quando a·x + b·y + c·z + d >= 0), tirados da matriz.
fn frustum_planes(m: &[f32; 16]) -> [[f32; 4]; 6] {
    let row = |i: usize| [m[i], m[4 + i], m[8 + i], m[12 + i]];
    let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
    let add = |a: [f32; 4], b: [f32; 4], s: f32| [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2], a[3] + s * b[3]];
    [add(r3, r0, 1.0), add(r3, r0, -1.0), add(r3, r1, 1.0), add(r3, r1, -1.0), add(r3, r2, 1.0), add(r3, r2, -1.0)]
}

/// A caixa encosta no cone? (o canto mais "para dentro" de cada plano precisa estar do lado de dentro)
fn box_in_frustum(p: &[[f32; 4]; 6], lo: [f32; 3], hi: [f32; 3]) -> bool {
    p.iter().all(|q| {
        let x = if q[0] >= 0.0 { hi[0] } else { lo[0] };
        let y = if q[1] >= 0.0 { hi[1] } else { lo[1] };
        let z = if q[2] >= 0.0 { hi[2] } else { lo[2] };
        q[0] * x + q[1] * y + q[2] * z + q[3] >= 0.0
    })
}

struct GpuMesh {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    quads: i32,
    wvao: Option<glow::VertexArray>,
    wvbo: Option<glow::Buffer>,
    wquads: i32,
    /// malha de longe (sem as paredes das cavernas escuras): perto do jogador é refeita completa
    far: bool,
}

/// Pedaços até esta distância (em pedaços, contando o maior lado) têm a malha completa; depois de `FAR_FROM`,
/// a malha de longe. Entre os dois fica como está, para não refazer à toa quem anda na beirada.
const NEAR_UPTO: i32 = 4;
const FAR_FROM: i32 = 6;

fn as_bytes<T>(v: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

// ------------------------------------------------------------------ matrizes (colunas, como o OpenGL espera)
fn perspective(tan_x: f32, tan_y: f32, n: f32, f: f32) -> [f32; 16] {
    let mut m = [0f32; 16];
    m[0] = 1.0 / tan_x;
    m[5] = 1.0 / tan_y;
    m[10] = -(f + n) / (f - n);
    m[11] = -1.0;
    m[14] = -2.0 * f * n / (f - n);
    m
}
fn mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut r = [0f32; 16];
    for c in 0..4 {
        for row in 0..4 {
            r[c * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[c * 4 + k]).sum();
        }
    }
    r
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Sol, lua e luz do momento, com as mesmas contas do GLRenderer/World do Java.
struct Sky {
    sun: [f32; 3],
    light: [f32; 3],
    light_str: f32,
    daylight: f32,
}

fn sky_at(time: f64) -> Sky {
    let a = time / DAY_LENGTH * std::f64::consts::PI * 2.0;
    let (sx, sy, sz) = (a.cos() * 0.92, a.sin(), 0.38);
    let l = (sx * sx + sy * sy + sz * sz).sqrt();
    let sun = [(sx / l) as f32, (sy / l) as f32, (sz / l) as f32];
    let daylight = ((a.sin() + 0.12) / 0.4).clamp(0.0, 1.0) as f32;
    let (light, light_str) = if sun[1] > 0.02 {
        (sun, ((sun[1] - 0.02) / 0.25).min(1.0)) // de dia a luz vem do sol
    } else {
        ([-sun[0], -sun[1], -sun[2]], 0.16 * ((-sun[1] - 0.02) / 0.2).clamp(0.0, 1.0)) // de noite, fraca, da lua
    };
    Sky { sun, light, light_str, daylight }
}

struct Gl {
    gl: glow::Context,
    block: glow::Program,
    water: glow::Program,
    sky: glow::Program,
    cross: glow::Program,
    empty_vao: glow::VertexArray,
    cross_vao: glow::VertexArray,
    cross_vbo: glow::Buffer,
    line: glow::Program,
    line_vao: glow::VertexArray,
    line_vbo: glow::Buffer,
    ebo: glow::Buffer,
    ebo_quads: usize,
    tex: glow::Texture,
    ui: ui::Ui,
    shadow: shadow::Shadow,
}

unsafe fn compile(gl: &glow::Context, vs: &str, fs: &str) -> glow::Program {
    let p = gl.create_program().expect("programa");
    let mut list = Vec::new();
    for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
        let s = gl.create_shader(kind).expect("shader");
        gl.shader_source(s, src);
        gl.compile_shader(s);
        if !gl.get_shader_compile_status(s) {
            panic!("shader não compilou: {}", gl.get_shader_info_log(s));
        }
        gl.attach_shader(p, s);
        list.push(s);
    }
    gl.link_program(p);
    if !gl.get_program_link_status(p) {
        panic!("programa não ligou: {}", gl.get_program_info_log(p));
    }
    for s in list {
        gl.detach_shader(p, s);
        gl.delete_shader(s);
    }
    p
}

impl Gl {
    unsafe fn u(&self, p: glow::Program, name: &str) -> Option<glow::UniformLocation> {
        self.gl.get_uniform_location(p, name)
    }

    /// Um só buffer de índices (0,1,2, 0,2,3 por face) para todas as malhas; cresce quando precisa.
    unsafe fn ensure_indices(&mut self, quads: usize) {
        if quads <= self.ebo_quads {
            return;
        }
        let n = quads.next_power_of_two().max(1 << 16);
        let mut idx: Vec<u32> = Vec::with_capacity(n * 6);
        for q in 0..n as u32 {
            let b = q * 4;
            idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        self.gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.ebo));
        self.gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, as_bytes(&idx), glow::STATIC_DRAW);
        self.ebo_quads = n;
    }

    unsafe fn upload(&mut self, data: &[u32]) -> (glow::VertexArray, glow::Buffer, i32) {
        let gl = &self.gl;
        let vao = gl.create_vertex_array().unwrap();
        let vbo = gl.create_buffer().unwrap();
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(data), glow::STATIC_DRAW);
        for i in 0..3 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_i32(i, 1, glow::UNSIGNED_INT, 12, (i * 4) as i32);
        }
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.ebo));
        gl.bind_vertex_array(None);
        (vao, vbo, (data.len() / 12) as i32)
    }
}

/// Os pedaços carregados, vistos como um mundo só (para a física).
struct Loaded<'a>(&'a HashMap<(i32, i32), Arc<Chunk>>);
impl physics::Blocks for Loaded<'_> {
    fn get(&self, x: i32, y: i32, z: i32) -> block::Block {
        if !(0..world::SY).contains(&y) {
            return block::AIR;
        }
        match self.0.get(&(x >> 4, z >> 4)) {
            Some(c) => c.blocks[world::idx(x & 15, y, z & 15)],
            None => block::AIR,
        }
    }
}

struct Game {
    gen: Generator,
    save_dir: Option<PathBuf>,
    /// pedaços mudados que ainda não foram gravados
    modified: HashSet<(i32, i32)>,
    fall_queue: Vec<(i32, i32, i32)>,
    fall_timer: f64,
    fluid_queue: Vec<(i32, i32, i32)>,
    fluid_set: HashSet<(i32, i32, i32)>,
    fluid_timer: f64,
    aim: Option<edit::Hit>,
    inv: Inventory,
    slot: usize,
    screen: Screen,
    /// item preso no mouse (no inventário)
    cursor: Stack,
    /// grade de criação (3 x 3; o inventário usa só o canto 2 x 2)
    craft: [Stack; 9],
    at_table: bool,
    palette: Vec<i32>,
    palette_scroll: usize,
    /// aba aberta no inventário criativo (`items::creative_tabs`)
    palette_tab: usize,
    /// livro de receitas
    book: book::Book,
    mouse: (f32, f32),
    /// pausa: mostrando a aba de controles
    controls_open: bool,
    drops: Vec<survival::Drop>,
    rng: survival::Rng,
    health: f64,
    food: f64,
    air: f64,
    drown_timer: f64,
    hazard_cd: f64,
    starve_timer: f64,
    last_hurt: f64,
    hurt_flash: f64,
    /// sons: passos andados desde o último, e o martelar do bloco sendo quebrado
    step_acc: f64,
    was_in_water: bool,
    hit_sound_cd: f64,
    clock_s: f64,
    eat_cd: f64,
    break_progress: f64,
    break_pos: Option<[i32; 3]>,
    spawn: [f64; 3],
    slot_name_timer: f64,
    grab_mouse: bool,
    release_mouse: bool,
    chests: HashMap<String, Vec<Stack>>,
    furnaces: HashMap<String, containers::Furnace>,
    /// baú ou fornalha aberto na tela
    open: Option<containers::Open>,
    mobs: Vec<mob::Mob>,
    /// criaturas de pedaços descarregados: voltam quando o pedaço carregar (texto do Java)
    sleeping: HashMap<(i32, i32), Vec<String>>,
    mob_spawn_timer: f64,
    /// "Limpar inventário" (criativo) foi clicado uma vez: até 3 s depois o segundo clique apaga
    clear_confirm: Option<Instant>,
    /// em volta de quem as criaturas aparecem desta vez
    spawn_near: [f64; 2],
    mob_id: i32,
    arrows: Vec<mobs::Arrow>,
    pending_damage: f64,
    pending_poison: f64,
    blast_flash: f64,
    player_name: String,
    menu: menu::Menu,
    /// arco: há quanto tempo a corda está puxada; dinamites acesas (x, y, z, segundos, bloco ainda no mundo)
    bow_charge: f64,
    /// de onde as configurações foram abertas
    settings_return: Screen,
    particles: Vec<particles::Particle>,
    /// neblina do bioma onde o jogador está (cor e força), que muda devagar
    mist: [f32; 4],
    /// já avisou que o Vigia de Casca só morre quebrando o Cerne
    vigia_hint: bool,
    /// mão: golpe (0,3 s) e quanto andou (balanço)
    swing: f64,
    walk_dist: f64,
    /// pele, cabelo, camisa e calça do personagem
    persona: [usize; 4],
    /// jogo em LAN (anfitrião ou amigo)
    net: Option<net::Net>,
    /// estado salvo dos amigos da LAN (vem do meta.properties)
    lan_saved: HashMap<String, String>,
    arrow_id: i32,
    drop_id: i32,
    join: join::Join,
    chat: chat::Chat,
    primed: Vec<(i32, i32, i32, f64, bool)>,
    grow_timer: f64,
    /// experiência, vilas, barcos, pesca e clima
    ex: combat::Extras,
    l_held: bool,
    r_held: bool,
    l_pending: bool,
    r_pending: bool,
    m_pending: bool,
    cool_l: f64,
    cool_r: f64,
    last_save: Instant,
    notice: Option<(String, Instant)>,
    world_name: String,
    settings: save::Settings,
    radius: i32,
    creative: bool,
    chunks: HashMap<(i32, i32), Arc<Chunk>>,
    loading: HashSet<(i32, i32)>,
    meshing: HashSet<(i32, i32)>,
    meshes: HashMap<(i32, i32), GpuMesh>,
    dirty: HashSet<(i32, i32)>,
    jobs: mpsc::Sender<Job>,
    done: mpsc::Receiver<Done>,
    player: Player,
    time: f64,
    day: i32,
    keys: HashSet<KeyCode>,
    last_space: Option<Instant>,
    grabbed: bool,
    ao: bool,
    start: Instant,
    last: Instant,
    frames: u32,
    fps_time: Instant,
    fps: u32,
    screenshot: bool,
    /// pasta do mundo que precisa de uma miniatura nova (tirada no próximo quadro com o mundo pronto)
    thumb_dir: Option<PathBuf>,
}

impl Game {
    #[allow(clippy::too_many_arguments)]
    fn new(gen: Generator, save_dir: Option<PathBuf>, world_name: String, settings: save::Settings, player: Player, creative: bool, time: f64, day: i32, inv: Inventory, vitals: [f64; 2], spawn: [f64; 3], mem: Arc<HashMap<(i32, i32), Vec<u8>>>) -> Game {
        let (jtx, jrx) = mpsc::channel::<Job>();
        let (dtx, drx) = mpsc::channel::<Done>();
        let jrx = Arc::new(Mutex::new(jrx));
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).saturating_sub(2).clamp(2, 8);
        for i in 0..threads {
            let (jrx, dtx, gen, dir, mem) = (jrx.clone(), dtx.clone(), gen.clone(), save_dir.clone(), mem.clone());
            // (os pedaços gravados por esta versão são lidos de volta do disco do mesmo jeito)
            std::thread::Builder::new()
                .name(format!("pedacos-{i}"))
                .spawn(move || loop {
                    let job = { jrx.lock().unwrap().recv() };
                    let out = match job {
                        Ok(Job::Load(cx, cz)) => {
                            // do disco, ou (no jogo de outro) os pedaços que o anfitrião mandou
                            let bytes = dir.as_ref().and_then(|d| save::read_chunk(d, cx, cz)).or_else(|| mem.get(&(cx, cz)).cloned());
                            let saved = bytes.and_then(|b| Chunk::from_bytes(cx, cz, &b));
                            let c = match saved {
                                Some(mut c) => {
                                    c.prepare();
                                    c
                                }
                                None => gen.generate(cx, cz),
                            };
                            Done::Loaded(c)
                        }
                        Ok(Job::Mesh(region)) => Done::Meshed(mesher::build(&region)),
                        Err(_) => return,
                    };
                    if dtx.send(out).is_err() {
                        return;
                    }
                })
                .unwrap();
        }
        let now = Instant::now();
        let radius = (settings.view_dist + 15) / 16;
        let ao = settings.ao;
        Game {
            gen,
            save_dir,
            modified: HashSet::new(),
            fall_queue: Vec::new(),
            fall_timer: 0.0,
            fluid_queue: Vec::new(),
            fluid_set: HashSet::new(),
            fluid_timer: 0.0,
            aim: None,
            inv,
            screen: Screen::Play,
            cursor: Stack::default(),
            craft: [Stack::default(); 9],
            at_table: false,
            ex: combat::Extras::default(),
            palette: items::creative_tabs()[0].items.clone(),
            palette_scroll: 0,
            palette_tab: 0,
            book: book::Book::default(),
            mouse: (0.0, 0.0),
            controls_open: false,
            drops: Vec::new(),
            rng: survival::Rng::new(),
            health: vitals[0],
            food: vitals[1],
            air: survival::MAX_AIR,
            drown_timer: 0.0,
            hazard_cd: 0.0,
            starve_timer: 0.0,
            last_hurt: -10.0,
            hurt_flash: 0.0,
            clock_s: 0.0,
            eat_cd: 0.0,
            step_acc: 0.0,
            was_in_water: false,
            hit_sound_cd: 0.0,
            break_progress: 0.0,
            break_pos: None,
            spawn,
            slot_name_timer: 0.0,
            grab_mouse: false,
            release_mouse: false,
            chests: HashMap::new(),
            furnaces: HashMap::new(),
            open: None,
            mobs: Vec::new(),
            sleeping: HashMap::new(),
            mob_spawn_timer: 0.0,
            clear_confirm: None,
            spawn_near: [0.0; 2],
            mob_id: 1,
            arrows: Vec::new(),
            pending_damage: 0.0,
            pending_poison: 0.0,
            blast_flash: 0.0,
            player_name: String::new(),
            menu: menu::Menu::default(),
            bow_charge: 0.0,
            settings_return: Screen::Pause,
            particles: Vec::new(),
            mist: [0.0; 4],
            vigia_hint: false,
            swing: 0.0,
            walk_dist: 0.0,
            persona: [0; 4],
            net: None,
            lan_saved: HashMap::new(),
            arrow_id: 0,
            drop_id: 0,
            join: join::Join::default(),
            chat: chat::Chat::default(),
            primed: Vec::new(),
            grow_timer: 0.0,
            slot: 0,
            l_held: false,
            r_held: false,
            l_pending: false,
            r_pending: false,
            m_pending: false,
            cool_l: 0.0,
            cool_r: 0.0,
            last_save: now,
            notice: None,
            world_name,
            settings,
            radius,
            creative,
            chunks: HashMap::new(),
            loading: HashSet::new(),
            meshing: HashSet::new(),
            meshes: HashMap::new(),
            dirty: HashSet::new(),
            jobs: jtx,
            done: drx,
            player,
            time,
            day,
            keys: HashSet::new(),
            last_space: None,
            grabbed: false,
            ao,
            start: now,
            last: now,
            frames: 0,
            fps_time: now,
            fps: 0,
            screenshot: false,
            thumb_dir: None,
        }
    }

    fn eye(&self) -> [f32; 3] {
        [self.player.x as f32, (self.player.y + self.player.eye()) as f32, self.player.z as f32]
    }

    /// Toca um som vindo de um ponto do mundo (mais baixo de longe, do lado certo).
    fn sfx(&self, name: &str, at: [f64; 3], volume: f64) {
        let e = self.eye();
        sound::play_at(name, at, [e[0] as f64, e[1] as f64, e[2] as f64], self.player.yaw, volume);
    }

    /// Passos (a cada ~1,9 bloco andado no chão) e respingo ao cair na água (BlockGame.footsteps).
    fn footsteps(&mut self, dt: f64) -> bool {
        let p = &self.player;
        if p.in_water && !self.was_in_water && p.vy < -2.5 {
            sound::play("respingo", 0.7);
        }
        self.was_in_water = p.in_water;
        if !p.on_ground || p.flying || p.in_water {
            return false;
        }
        self.step_acc += (p.vx * p.vx + p.vz * p.vz).sqrt() * dt;
        self.walk_dist += (p.vx * p.vx + p.vz * p.vz).sqrt() * dt;
        if self.step_acc < 1.9 {
            return false;
        }
        self.step_acc = 0.0;
        let below = self.get(p.x.floor() as i32, (p.y - 0.1).floor() as i32, p.z.floor() as i32);
        if below != block::AIR {
            sound::play(sound::step_sound(below), 0.4);
        }
        true
    }

    fn forward(&self) -> [f32; 3] {
        let (y, p) = (self.player.yaw, self.player.pitch);
        [(y.sin() * p.cos()) as f32, p.sin() as f32, (y.cos() * p.cos()) as f32]
    }

    /// Pede os pedaços que faltam (do mais perto para o mais longe), monta as malhas e solta os que ficaram longe.
    fn stream(&mut self, g: &mut Gl) {
        let r = self.radius;
        let pcx = (self.player.x.floor() as i32) >> 4;
        let pcz = (self.player.z.floor() as i32) >> 4;
        let mut budget = 24;
        while let Ok(d) = self.done.try_recv() {
            match d {
                Done::Loaded(c) => {
                    let k = (c.cx, c.cz);
                    self.loading.remove(&k);
                    // água corrente salva é reavaliada: a que não tem mais de onde vir seca aos poucos
                    let flowing: Vec<(i32, i32, i32)> = if c.from_store {
                        (0..world::VOLUME)
                            .filter(|&i| block::water_level(c.blocks[i]) > 0)
                            .map(|i| {
                                let (lx, y, lz) = world::coords(i);
                                (k.0 * 16 + lx, y, k.1 * 16 + lz)
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };
                    self.chunks.insert(k, Arc::new(c));
                    self.net_chunk_loaded(k.0, k.1);
                    for (x, y, z) in flowing {
                        self.schedule_fluid(x, y, z);
                    }
                    self.spill_light(k.0, k.1);
                    for dx in -1..=1 {
                        for dz in -1..=1 {
                            self.dirty.insert((k.0 + dx, k.1 + dz));
                        }
                    }
                }
                Done::Meshed(m) => {
                    let k = (m.cx, m.cz);
                    self.meshing.remove(&k);
                    if (k.0 - pcx).abs() > r + 1 || (k.1 - pcz).abs() > r + 1 {
                        continue;
                    }
                    unsafe {
                        g.ensure_indices(m.opaque.len().max(m.water.len()) / 12 + 1);
                        // só trocou entre a malha de perto e a de longe (as cavernas escuras): o sol não vê diferença,
                        // então o mapa de sombra não precisa ser refeito
                        let lod_only = self.meshes.get(&k).map_or(false, |o| o.far != m.far);
                        if let Some(old) = self.meshes.remove(&k) {
                            free(g, old);
                        }
                        let (vao, vbo, quads) = g.upload(&m.opaque);
                        let (wvao, wvbo, wquads) = if m.water.is_empty() {
                            (None, None, 0)
                        } else {
                            let (a, b, q) = g.upload(&m.water);
                            (Some(a), Some(b), q)
                        };
                        self.meshes.insert(k, GpuMesh { vao, vbo, quads, wvao, wvbo, wquads, far: m.far });
                        if !lod_only {
                            g.shadow.chunk_changed(k.0, k.1);
                        }
                    }
                    budget -= 1;
                    if budget == 0 {
                        break;
                    }
                }
            }
        }
        let mut wanted: Vec<(i32, i32, i32)> = Vec::new();
        for dx in -(r + 1)..=(r + 1) {
            for dz in -(r + 1)..=(r + 1) {
                wanted.push((dx * dx + dz * dz, pcx + dx, pcz + dz));
            }
        }
        wanted.sort_unstable();
        // anfitrião: o chão em volta de cada amigo também fica carregado (para as criaturas de lá, como no Java)
        let friends: Vec<(i32, i32)> = match &self.net {
            Some(n) if n.is_host() => n.remotes.values().filter(|r| r.has_state).map(|r| ((r.pos[0].floor() as i32) >> 4, (r.pos[2].floor() as i32) >> 4)).collect(),
            _ => Vec::new(),
        };
        for &(fx, fz) in &friends {
            for dx in -3..=3 {
                for dz in -3..=3 {
                    wanted.push((dx * dx + dz * dz, fx + dx, fz + dz));
                }
            }
        }
        for &(_, cx, cz) in &wanted {
            if self.loading.len() >= 48 {
                break;
            }
            let k = (cx, cz);
            if !self.chunks.contains_key(&k) && !self.loading.contains(&k) {
                self.loading.insert(k);
                let _ = self.jobs.send(Job::Load(cx, cz));
            }
        }
        for &(_, cx, cz) in &wanted {
            if self.meshing.len() >= 24 {
                break;
            }
            let k = (cx, cz);
            if (cx - pcx).abs() > r || (cz - pcz).abs() > r || self.meshing.contains(&k) {
                continue;
            }
            let ring = (cx - pcx).abs().max((cz - pcz).abs());
            // muda de longe para perto (ou o contrário): refaz a malha
            let lod_stale = self.meshes.get(&k).map_or(false, |m| (m.far && ring <= NEAR_UPTO) || (!m.far && ring >= FAR_FROM));
            if self.meshes.contains_key(&k) && !self.dirty.contains(&k) && !lod_stale {
                continue;
            }
            let mut nb: Vec<Arc<Chunk>> = Vec::with_capacity(9);
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if let Some(c) = self.chunks.get(&(cx + dx, cz + dz)) {
                        nb.push(c.clone());
                    }
                }
            }
            let c: [Arc<Chunk>; 9] = match nb.try_into() {
                Ok(a) => a,
                Err(_) => continue, // falta algum vizinho
            };
            self.dirty.remove(&k);
            self.meshing.insert(k);
            let far = match self.meshes.get(&k) {
                Some(m) if ring > NEAR_UPTO && ring < FAR_FROM => m.far,
                _ => ring > NEAR_UPTO,
            };
            let _ = self.jobs.send(Job::Mesh(mesher::Region { c, cx, cz, far }));
        }
        let far = |k: &(i32, i32), d: i32| (k.0 - pcx).abs() > d || (k.1 - pcz).abs() > d;
        let gone: Vec<(i32, i32)> = self.meshes.keys().filter(|k| far(k, r + 2)).cloned().collect();
        for k in gone {
            if let Some(m) = self.meshes.remove(&k) {
                unsafe { free(g, m) };
            }
        }
        if self.modified.iter().any(|k| far(k, r + 4)) {
            self.save_chunks(Some((pcx, pcz, r + 4)));
        }
        let modified = &self.modified;
        let near_friend = |k: &(i32, i32)| friends.iter().any(|f| (k.0 - f.0).abs() <= 5 && (k.1 - f.1).abs() <= 5);
        self.chunks.retain(|k, _| !far(k, r + 4) || modified.contains(k) || near_friend(k));
        self.dirty.retain(|k| !far(k, r + 2));
    }

    fn key(&self, k: KeyCode) -> bool {
        self.keys.contains(&k)
    }

    fn update(&mut self, dt: f64) {
        if (self.screen == Screen::Pause || self.screen == Screen::Settings) && self.net.is_none() {
            return; // pausado: o mundo para, como no Java (na LAN continua)
        }
        if matches!(self.screen, Screen::Menu | Screen::Create | Screen::Join) {
            self.player.yaw += dt * 0.04; // menu: o mundo gira devagar ao fundo
            return;
        }
        self.clock_s = self.start.elapsed().as_secs_f64();
        // relógio do mundo (F4 segurado passa as horas 60x mais depressa)
        self.time += dt * if self.key(KeyCode::F4) { 60.0 } else { 1.0 };
        while self.time >= DAY_LENGTH {
            self.time -= DAY_LENGTH;
            self.day += 1;
        }
        // física só com o chão em volta carregado (senão cairia no vazio)
        let (px, pz) = (self.player.x.floor() as i32 >> 4, self.player.z.floor() as i32 >> 4);
        let ready = (-1..=1).all(|dx| (-1..=1).all(|dz| self.chunks.contains_key(&(px + dx, pz + dz))));
        if !ready {
            return;
        }
        let playing = self.screen == Screen::Play;
        let input = if !playing { Input::default() } else { Input {
            fwd: self.key(KeyCode::KeyW),
            back: self.key(KeyCode::KeyS),
            left: self.key(KeyCode::KeyA),
            right: self.key(KeyCode::KeyD),
            jump: self.key(KeyCode::Space),
            sneak: self.key(KeyCode::ShiftLeft) || self.key(KeyCode::ShiftRight),
            sprint: self.key(KeyCode::ControlLeft) && !self.blocking(),
        } };
        // no barco, as teclas remam e o Shift desembarca
        let rowing = self.ex.riding.is_some() || self.steer_whale(input);
        let (row, turn) = (input.fwd as i32 - input.back as i32, input.left as i32 - input.right as i32);
        self.tick_boats(dt, row as f64, turn as f64, rowing && input.sneak);
        // passos de no máximo 1/30 s, como um quadro lento no Java
        let mut left = dt;
        while left > 0.0 {
            let step = left.min(1.0 / 30.0);
            if !rowing {
                self.player.update(step, input, &Loaded(&self.chunks));
            }
            left -= step;
        }
        // no mundo de outro, quem cuida da água, das quedas e do crescimento é o anfitrião
        if !self.is_client() {
            self.tick_falling(dt);
            self.tick_fluids(dt);
        } else {
            self.fluid_queue.clear();
        }
        let stepped = self.footsteps(dt);
        self.abyss_steps(dt, stepped);

        // mira (7 blocos no criativo, 5 na sobrevivência, como no Java)
        let eye = self.eye();
        let f = self.forward();
        self.aim = self.raycast([eye[0] as f64, eye[1] as f64, eye[2] as f64], [f[0] as f64, f[1] as f64, f[2] as f64], if self.creative { 7.0 } else { 5.0 });
        self.cool_l -= dt;
        self.cool_r -= dt;
        self.eat_cd -= dt;
        self.slot_name_timer -= dt;
        self.update_drops(dt);
        self.update_particles(dt);
        self.ambient(dt);
        self.swing = (self.swing - dt).max(0.0);
        self.drive_whales(dt);
        self.update_mobs(dt);
        self.carry_riders();
        self.update_gusts(dt);
        self.tick_abyss(dt);
        self.guardian_fx(dt);
        self.tick_villages(dt);
        self.tick_explore(dt);
        self.tick_weather(dt);
        self.blast_flash = (self.blast_flash - dt).max(0.0);
        self.tick_furnaces(dt);
        self.tick_primed(dt);
        if !self.is_client() {
            self.tick_growth(dt);
            self.tick_energy(dt);
            self.tick_hoppers(dt);
            self.tick_trials(dt);
        }
        self.survival(dt);
        let (lp, rp, mp) = (self.l_pending, self.r_pending, self.m_pending);
        self.l_pending = false;
        self.r_pending = false;
        self.m_pending = false;
        // a mão dá o golpe ao clicar (e fica batendo enquanto segura o botão num bloco)
        if playing && self.swing <= 0.0 && (lp || rp || (self.l_held && self.aim.is_some() && self.inv.s[self.slot].id != tools::BOW)) {
            self.swing = 0.3;
        }
        // criatura na mira (só se estiver mais perto que o bloco mirado)
        let block_dist = self.aim.map_or(99.0, |h| h.t);
        let target = if playing { self.aimed_mob(block_dist.min(3.6)) } else { None };
        let boat = if playing && target.is_none() { self.aimed_boat() } else { None };
        // arco na mão: segurar o botão esquerdo puxa a corda; soltar dispara
        let bow = playing && self.inv.s[self.slot].id == tools::BOW;
        if !bow {
            self.bow_charge = 0.0;
        }
        if bow {
            self.tick_bow(dt, lp);
            self.break_progress = 0.0;
            if rp {
                self.use_aimed();
            }
        } else if let Some(b) = boat.filter(|_| lp || rp) {
            self.click_boat(b, lp, rp);
        } else if let Some(i) = target {
            if lp || (self.l_held && self.cool_l <= 0.0) {
                self.hit_mob(i);
                self.cool_l = 0.45;
            }
            self.break_progress = 0.0;
            if rp {
                self.use_on_mob(i);
            }
        } else if playing {
            if self.creative {
                // segurando o botão, repete a cada 0,2 s
                if (lp || (self.l_held && self.cool_l <= 0.0)) && self.aim.is_some() {
                    self.break_aimed();
                    self.cool_l = 0.2;
                }
            } else {
                // sobrevivência: segurando, o bloco vai rachando (mais rápido com a ferramenta certa)
                self.mine(dt, self.l_held);
            }
            // balde, vara, barco e pérola: um uso por clique (segurar não repete)
            let once = matches!(self.inv.s[self.slot].id, 308..=314);
            if rp || (self.r_held && self.cool_r <= 0.0 && !once) {
                self.use_aimed();
                self.cool_r = 0.2;
            }
            if mp && self.creative {
                self.pick_aimed();
            }
        } else {
            self.break_progress = 0.0;
        }
        // grava de tempos em tempos (como o Java)
        if self.last_save.elapsed().as_secs() >= 30 {
            self.save_all();
        }
    }

    fn notice(&mut self, text: String) {
        self.notice = Some((text, Instant::now()));
    }

    /// Grava os pedaços mudados e a posição, a hora e a barra no meta.properties (o resto do arquivo fica igual).
    fn save_all(&mut self) {
        self.last_save = Instant::now();
        if self.is_client() {
            let st = net::state_string(self);
            if let Some(n) = &self.net {
                n.send(net::Out::new(net::SAVE_STATE).s(&st), None);
            }
            return;
        }
        if let Some(n) = &self.net {
            for (k, v) in &n.lan_players {
                self.lan_saved.insert(k.clone(), v.clone());
            }
        }
        if self.health <= 0.0 && !self.creative {
            self.respawn(); // fechou morto: grava como se já tivesse renascido (os itens ficaram no chão)
        }
        self.save_chunks(None);
        let Some(dir) = self.save_dir.clone() else { return };
        self.thumb_dir = Some(dir.clone());
        let p = &self.player;
        let mut v: Vec<(&str, String)> = vec![
            ("jogador.x", p.x.to_string()),
            ("jogador.y", p.y.to_string()),
            ("jogador.z", p.z.to_string()),
            ("jogador.yaw", p.yaw.to_string()),
            ("jogador.pitch", p.pitch.to_string()),
            ("jogador.voando", p.flying.to_string()),
            // o Java conta com o ponto de nascimento sempre gravado (senão renasceria em 0, 0, 0)
            ("spawn.x", self.spawn[0].to_string()),
            ("spawn.y", self.spawn[1].to_string()),
            ("spawn.z", self.spawn[2].to_string()),
            ("hora", self.time.to_string()),
            ("diaDuracao", DAY_LENGTH.to_string()),
            ("dia", self.day.to_string()),
            ("modo", if self.creative { "criativo" } else { "sobrevivencia" }.to_string()),
            ("ultimoJogo", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0).to_string()),
        ];
        v.push(("inventario", self.inv.serialize()));
        v.push(("jogador.xp", self.ex.xp.to_string()));
        v.push(("clima", self.ex.weather.save()));
        v.push(("inventarioFormato", "2".to_string()));
        if !self.creative {
            v.push(("jogador.vida", self.health.max(0.0).to_string()));
            v.push(("jogador.fome", self.food.to_string()));
        }
        let (mob_lines, wolf_lines) = self.save_mobs();
        let mob_lines: Vec<(String, String)> = mob_lines.into_iter().enumerate().map(|(i, s)| (i.to_string(), s)).collect();
        let wolf_lines: Vec<(String, String)> = wolf_lines.into_iter().enumerate().map(|(i, s)| (i.to_string(), s)).collect();
        let lan_lines: Vec<(String, String)> = self.lan_saved
            .iter()
            .map(|(k, v)| (k.replace(' ', "\\ ").replace(':', "\\:").replace('=', "\\="), v.replace(':', "\\:")))
            .collect();
        let chests: Vec<(String, String)> = self.chests.iter().map(|(k, c)| (k.clone(), containers::serialize_slots(c))).collect();
        let furnaces: Vec<(String, String)> = self.furnaces.iter().map(|(k, f)| (k.clone(), f.serialize())).collect();
        let mut done: Vec<&(i32, i32)> = self.ex.villages_done.iter().collect();
        done.sort();
        let villages: Vec<(String, String)> = done.iter().enumerate().map(|(i, r)| (i.to_string(), format!("{};{}", r.0, r.1))).collect();
        let boats: Vec<(String, String)> = self.ex.boats.iter().enumerate().map(|(i, b)| (i.to_string(), b.save())).collect();
        let (spawners, vaults) = self.save_trials();
        if let Err(e) = save::update_meta(&dir, &v, &[("vila.", villages), ("barco.", boats), ("bau.", chests), ("fornalha.", furnaces), ("criatura.", mob_lines), ("lobo.", wolf_lines), ("lan.", lan_lines), ("gerador.", spawners), ("cofre.", vaults)]) {
            println!("não consegui gravar o meta.properties: {e}");
        }
    }

    /// Solta as malhas da placa de vídeo (antes de trocar de mundo).
    unsafe fn free_gpu(&mut self, g: &Gl) {
        for (_, m) in self.meshes.drain() {
            free(g, m);
        }
    }

    unsafe fn render(&mut self, g: &mut Gl, w: u32, h: u32) {
        let view_dist = self.settings.view_dist as f32;
        let mut sky = sky_at(self.time);
        let gloom = self.ex.weather.gloom() as f32;
        sky.daylight *= 1.0 - gloom * 0.75;
        sky.light_str *= 1.0 - gloom * 1.5;
        // sombras do sol (só de dia, com o sol alto o bastante)
        let cast_shadows = self.settings.shadows && sky.light[1] > 0.1 && sky.light_str > 0.05;
        perf::mark(Some(&g.gl), "antes");
        if cast_shadows {
            g.shadow.pass(&g.gl, &self.meshes, g.tex, sky.light, self.eye(), view_dist);
        }
        perf::mark(Some(&g.gl), "sombra");
        let gl = &g.gl;
        gl.viewport(0, 0, w as i32, h as i32);
        let tan_y = (self.settings.fov.to_radians() / 2.0).tan();
        let tan_x = tan_y * w as f32 / h.max(1) as f32;
        let f = self.forward();
        let right = norm(cross(f, [0.0, 1.0, 0.0]));
        let up = cross(right, f);
        let eye = self.eye();
        let view = [
            right[0], up[0], -f[0], 0.0,
            right[1], up[1], -f[1], 0.0,
            right[2], up[2], -f[2], 0.0,
            -dot(right, eye), -dot(up, eye), dot(f, eye), 1.0,
        ];
        let vp = mul(&perspective(tan_x, tan_y, 0.05, view_dist + 40.0), &view);
        let time = self.start.elapsed().as_secs_f32();
        let underwater = self.player.head_in_water;
        // tochas na mão (a sua e a dos amigos): luz que anda junto, nos shaders dos blocos e da água
        let hand = self.held_lights();
        let hand_n = hand.len() as i32;
        // escuridão do Abismo (o gritador avisou): neblina preta e curta por cima da do bioma (força 1 a 2)
        let dark = self.darkness();
        let mist = if dark > 0.0 {
            let k = 1.0 - dark;
            [self.mist[0] * k, self.mist[1] * k, self.mist[2] * k, self.mist[3].max(dark) + dark]
        } else {
            self.mist
        };
        let mut hand_flat = [0f32; 32];
        for (i, h) in hand.iter().enumerate() {
            hand_flat[i * 4..i * 4 + 4].copy_from_slice(h);
        }
        let common = |p: glow::Program| {
            gl.use_program(Some(p));
            gl.uniform_3_f32(g.u(p, "uSun").as_ref(), sky.sun[0], sky.sun[1], sky.sun[2]);
            gl.uniform_3_f32(g.u(p, "uLightDir").as_ref(), sky.light[0], sky.light[1], sky.light[2]);
            gl.uniform_1_f32(g.u(p, "uLightStr").as_ref(), sky.light_str);
            gl.uniform_1_f32(g.u(p, "uDaylight").as_ref(), sky.daylight);
            gl.uniform_3_f32(g.u(p, "uCam").as_ref(), eye[0], eye[1], eye[2]);
            gl.uniform_1_f32(g.u(p, "uTime").as_ref(), time);
            gl.uniform_1_f32(g.u(p, "uViewDist").as_ref(), view_dist);
            gl.uniform_1_i32(g.u(p, "uUnderwater").as_ref(), underwater as i32);
            gl.uniform_4_f32_slice(g.u(p, "uHand[0]").as_ref(), &hand_flat);
            gl.uniform_1_i32(g.u(p, "uHandN").as_ref(), hand_n);
            gl.uniform_1_f32(g.u(p, "uMist").as_ref(), mist[3]);
            gl.uniform_3_f32(g.u(p, "uMistCol").as_ref(), mist[0], mist[1], mist[2]);
        };

        // céu
        gl.disable(glow::DEPTH_TEST);
        gl.depth_mask(false);
        common(g.sky);
        gl.uniform_3_f32(g.u(g.sky, "uFwd").as_ref(), f[0], f[1], f[2]);
        gl.uniform_3_f32(g.u(g.sky, "uRight").as_ref(), right[0], right[1], right[2]);
        gl.uniform_3_f32(g.u(g.sky, "uUp").as_ref(), up[0], up[1], up[2]);
        gl.uniform_1_f32(g.u(g.sky, "uTanX").as_ref(), tan_x);
        gl.uniform_1_f32(g.u(g.sky, "uTanY").as_ref(), tan_y);
        gl.bind_vertex_array(Some(g.empty_vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 3);

        // blocos
        gl.enable(glow::DEPTH_TEST);
        gl.depth_mask(true);
        gl.clear(glow::DEPTH_BUFFER_BIT);
        gl.enable(glow::CULL_FACE);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(g.tex));
        common(g.block);
        gl.uniform_matrix_4_f32_slice(g.u(g.block, "uViewProj").as_ref(), false, &vp);
        gl.uniform_1_i32(g.u(g.block, "uTex").as_ref(), 0);
        gl.uniform_1_f32(g.u(g.block, "uAOStr").as_ref(), if self.ao { 1.0 } else { 0.0 });
        gl.uniform_1_f32(g.u(g.block, "uWaterDrop").as_ref(), 0.0);
        gl.uniform_matrix_4_f32_slice(g.u(g.block, "uShadowMat").as_ref(), false, &g.shadow.mat);
        gl.uniform_1_i32(g.u(g.block, "uShadowMap").as_ref(), 1);
        gl.uniform_1_i32(g.u(g.block, "uShadows").as_ref(), cast_shadows as i32);
        gl.uniform_1_f32(g.u(g.block, "uShadowTexel").as_ref(), 1.0 / shadow::SIZE as f32);
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, Some(g.shadow.tex));
        gl.active_texture(glow::TEXTURE0);
        let uchunk = g.u(g.block, "uChunk");
        // descarta pedaços fora da visão: só os que encostam no cone da câmera (e não longe demais)
        let planes = frustum_planes(&vp);
        let visible = |k: &(i32, i32)| {
            let (x, z) = (k.0 as f32 * 16.0, k.1 as f32 * 16.0);
            let (dx, dz) = (x + 8.0 - eye[0], z + 8.0 - eye[2]);
            dx * dx + dz * dz < (view_dist + 24.0) * (view_dist + 24.0) && box_in_frustum(&planes, [x, 0.0, z], [x + 16.0, world::SY as f32, z + 16.0])
        };
        // de perto para longe: o que está atrás de um morro já perto é descartado antes de pintar (bem menos
        // trabalho para a placa do que na ordem bagunçada do HashMap)
        let mut near_first: Vec<(f32, &(i32, i32), &GpuMesh)> = self
            .meshes
            .iter()
            .filter(|(k, m)| m.quads > 0 && visible(k))
            .map(|(k, m)| {
                let (dx, dz) = (k.0 as f32 * 16.0 + 8.0 - eye[0], k.1 as f32 * 16.0 + 8.0 - eye[2]);
                (dx * dx + dz * dz, k, m)
            })
            .collect();
        near_first.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k, m) in near_first {
            gl.uniform_3_f32(uchunk.as_ref(), (k.0 * 16) as f32, 0.0, (k.1 * 16) as f32);
            gl.bind_vertex_array(Some(m.vao));
            gl.draw_elements(glow::TRIANGLES, m.quads * 6, glow::UNSIGNED_INT, 0);
        }

        perf::mark(Some(gl), "blocos");
        // criaturas, itens soltos, flechas e jogadores: antes da água, para a água transparente ficar por cima
        // dos que estão mergulhados (com o tom azul dela), como os blocos do fundo
        if !self.drops.is_empty() || !self.mobs.is_empty() || !self.arrows.is_empty() || !self.primed.is_empty() || !self.particles.is_empty() || self.net.is_some() || !self.ex.boats.is_empty() || self.ex.fishing.is_some() || self.ex.weather.strength > 0.0 || self.ex.chute {
            self.draw_drops(&mut g.ui, sky.daylight);
            self.draw_players(&mut g.ui, sky.daylight);
            self.draw_particles(&mut g.ui, sky.daylight);
            self.draw_primed(&mut g.ui);
            self.draw_mobs(&mut g.ui, sky.daylight);
            self.draw_explore(&mut g.ui, sky.daylight);
            self.draw_weather(&mut g.ui, sky.daylight);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            // a mesma neblina dos blocos: de longe e embaixo d'água as criaturas somem junto com o mundo
            g.ui.fog = Some(ui::Fog { cam: eye, view_dist, underwater, daylight: sky.daylight, sun: sky.sun, mist });
            g.ui.flush(gl, &vp, g.tex);
            gl.disable(glow::BLEND);
        }

        perf::mark(Some(gl), "bichos");
        // água: transparente, de trás para a frente
        gl.disable(glow::CULL_FACE);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(false);
        // (de novo: o desenho das criaturas acima precisou de `g` livre)
        let common = |p: glow::Program| {
            gl.use_program(Some(p));
            gl.uniform_3_f32(g.u(p, "uSun").as_ref(), sky.sun[0], sky.sun[1], sky.sun[2]);
            gl.uniform_3_f32(g.u(p, "uLightDir").as_ref(), sky.light[0], sky.light[1], sky.light[2]);
            gl.uniform_1_f32(g.u(p, "uLightStr").as_ref(), sky.light_str);
            gl.uniform_1_f32(g.u(p, "uDaylight").as_ref(), sky.daylight);
            gl.uniform_3_f32(g.u(p, "uCam").as_ref(), eye[0], eye[1], eye[2]);
            gl.uniform_1_f32(g.u(p, "uTime").as_ref(), time);
            gl.uniform_1_f32(g.u(p, "uViewDist").as_ref(), view_dist);
            gl.uniform_1_i32(g.u(p, "uUnderwater").as_ref(), underwater as i32);
            gl.uniform_4_f32_slice(g.u(p, "uHand[0]").as_ref(), &hand_flat);
            gl.uniform_1_i32(g.u(p, "uHandN").as_ref(), hand_n);
            gl.uniform_1_f32(g.u(p, "uMist").as_ref(), mist[3]);
            gl.uniform_3_f32(g.u(p, "uMistCol").as_ref(), mist[0], mist[1], mist[2]);
        };
        common(g.water);
        gl.uniform_matrix_4_f32_slice(g.u(g.water, "uViewProj").as_ref(), false, &vp);
        gl.uniform_1_i32(g.u(g.water, "uTex").as_ref(), 0);
        gl.uniform_1_i32(g.u(g.water, "uReflect").as_ref(), self.settings.reflections as i32);
        gl.uniform_1_f32(g.u(g.water, "uWaterDrop").as_ref(), 0.12);
        let wchunk = g.u(g.water, "uChunk");
        let mut order: Vec<(&(i32, i32), &GpuMesh)> = self.meshes.iter().filter(|(k, m)| m.wquads > 0 && visible(k)).collect();
        let d2 = |k: &(i32, i32)| {
            let (dx, dz) = (k.0 as f32 * 16.0 + 8.0 - eye[0], k.1 as f32 * 16.0 + 8.0 - eye[2]);
            dx * dx + dz * dz
        };
        order.sort_by(|a, b| d2(b.0).partial_cmp(&d2(a.0)).unwrap());
        for (k, m) in order {
            gl.uniform_3_f32(wchunk.as_ref(), (k.0 * 16) as f32, 0.0, (k.1 * 16) as f32);
            gl.bind_vertex_array(m.wvao);
            gl.draw_elements(glow::TRIANGLES, m.wquads * 6, glow::UNSIGNED_INT, 0);
        }
        gl.depth_mask(true);
        perf::mark(Some(gl), "água");

        // contorno do bloco mirado
        if let Some(h) = self.aim {
            let b = self.get(h.b[0], h.b[1], h.b[2]);
            let info = block::info(b);
            let (mut lo, mut hi) = ([0.0f32; 3], [1.0f32; 3]);
            if !info.boxes.is_empty() {
                lo = [1.0; 3];
                hi = [0.0; 3];
                for (c, _) in &info.boxes {
                    for a in 0..3 {
                        lo[a] = lo[a].min(c[a]);
                        hi[a] = hi[a].max(c[a + 3]);
                    }
                }
            }
            let e = 0.002;
            let o = [h.b[0] as f32, h.b[1] as f32, h.b[2] as f32];
            let p0 = [o[0] + lo[0] - e, o[1] + lo[1] - e, o[2] + lo[2] - e];
            let p1 = [o[0] + hi[0] + e, o[1] + hi[1] + e, o[2] + hi[2] + e];
            let c = |i: usize| [if i & 1 != 0 { p1[0] } else { p0[0] }, if i & 2 != 0 { p1[1] } else { p0[1] }, if i & 4 != 0 { p1[2] } else { p0[2] }];
            let mut lines: Vec<f32> = Vec::with_capacity(72);
            for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
                lines.extend_from_slice(&c(a));
                lines.extend_from_slice(&c(b));
            }
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(g.line));
            gl.uniform_matrix_4_f32_slice(g.u(g.line, "uViewProj").as_ref(), false, &vp);
            gl.bind_vertex_array(Some(g.line_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(g.line_vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(&lines), glow::STREAM_DRAW);
            gl.draw_arrays(glow::LINES, 0, 24);
        }

        // miniatura do mundo para o menu: o que está na tela agora, sem a mão e a interface
        if self.thumb_dir.is_some() && self.meshes.len() >= 25 && !matches!(self.screen, Screen::Create | Screen::Join) {
            let dir = self.thumb_dir.take().unwrap();
            let mut px = vec![0u8; (w * h * 4) as usize];
            gl.read_pixels(0, 0, w as i32, h as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(&mut px));
            // corta na proporção da miniatura (do meio da tela) e diminui
            let ch = ((w as f32) * ui::THUMB_H as f32 / ui::THUMB_W as f32).min(h as f32) as u32;
            let y0 = (h - ch) / 2;
            let img = image::RgbaImage::from_fn(w, ch, |x, y| {
                let i = (((h - 1 - (y0 + y)) * w + x) * 4) as usize;
                image::Rgba([px[i], px[i + 1], px[i + 2], 255])
            });
            let small = image::imageops::resize(&img, ui::THUMB_W, ui::THUMB_H, image::imageops::FilterType::Triangle);
            if small.save(dir.join("miniatura.png")).is_ok() && self.screen == Screen::Menu {
                self.load_thumbs();
            }
        }
        for (slot, px) in std::mem::take(&mut self.menu.pending_thumbs) {
            g.ui.upload_thumb(&g.gl, slot, &px);
        }
        let gl = &g.gl;

        // a mão e o item, por cima da cena (com um campo de visão fixo, para não esticar)
        let in_world = !matches!(self.screen, Screen::Menu | Screen::Create | Screen::Join | Screen::Dead) && !(self.screen == Screen::Settings && self.settings_return == Screen::Menu);
        if in_world {
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            self.draw_hand(&mut g.ui, sky.daylight);
            let hy = (35f32).to_radians().tan();
            g.ui.flush(gl, &perspective(hy * w as f32 / h.max(1) as f32, hy, 0.01, 10.0), g.tex);
            gl.disable(glow::BLEND);
        }
        // mira (inverte a cor do que está atrás)
        gl.disable(glow::DEPTH_TEST);
        if self.screen == Screen::Play {
        gl.blend_func(glow::ONE_MINUS_DST_COLOR, glow::ZERO);
        gl.use_program(Some(g.cross));
        let (sx, sy) = (2.0 / w as f32, 2.0 / h as f32);
        let rect = |x0: f32, y0: f32, x1: f32, y1: f32| [x0 * sx, y0 * sy, x1 * sx, y0 * sy, x1 * sx, y1 * sy, x0 * sx, y0 * sy, x1 * sx, y1 * sy, x0 * sx, y1 * sy];
        let mut quads = Vec::with_capacity(36);
        quads.extend_from_slice(&rect(-9.0, -1.0, 9.0, 1.0));
        quads.extend_from_slice(&rect(-1.0, -9.0, 1.0, -1.0));
        quads.extend_from_slice(&rect(-1.0, 1.0, 1.0, 9.0));
        gl.bind_vertex_array(Some(g.cross_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(g.cross_vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(&quads), glow::STREAM_DRAW);
        gl.draw_arrays(glow::TRIANGLES, 0, 18);
        }

        // interface: barra, informações e as telas abertas
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        let (fw, fh) = (w as f32, h as f32);
        for (slot, pw, ph, px) in self.chat.pending.drain(..) {
            g.ui.upload_photo(gl, slot, pw, ph, &px);
        }
        if in_world {
            self.draw_name_tags(&mut g.ui, &vp, fw, fh);
            self.draw_hud(&mut g.ui, fw, fh);
            self.draw_combat_hud(&mut g.ui, fw, fh);
            self.draw_chat(&mut g.ui, fw, fh);
            self.draw_bow_charge(&mut g.ui, fw, fh);
        }
        match self.screen {
            Screen::Menu | Screen::Create => self.draw_main_menu(&mut g.ui, fw, fh),
            Screen::Join => self.draw_join(&mut g.ui, fw, fh),
            Screen::Settings => self.draw_settings(&mut g.ui, fw, fh),
            Screen::Inventory => self.draw_inventory(&mut g.ui, fw, fh),
            Screen::Trade => self.draw_trade(&mut g.ui, fw, fh),
            Screen::Pause | Screen::Dead => self.draw_menu(&mut g.ui, fw, fh),
            Screen::Play => {}
        }
        g.ui.flush(gl, &ui::ortho(fw, fh), g.tex);
        gl.disable(glow::BLEND);
        gl.enable(glow::DEPTH_TEST);

        if self.screenshot {
            self.screenshot = false;
            let mut px = vec![0u8; (w * h * 4) as usize];
            gl.read_pixels(0, 0, w as i32, h as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(&mut px));
            let mut img = image::RgbaImage::new(w, h);
            for y in 0..h {
                for x in 0..w {
                    let i = (((h - 1 - y) * w + x) * 4) as usize;
                    img.put_pixel(x, y, image::Rgba([px[i], px[i + 1], px[i + 2], 255]));
                }
            }
            let _ = std::fs::create_dir_all("fotos");
            let name = format!("fotos/rust-{}.png", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
            if img.save(&name).is_ok() {
                println!("foto salva em {name}");
            }
        }
    }

    /// Mesmo relógio do Java: a hora 0 do mundo é 6h da manhã (o sol nascendo).
    fn clock(&self) -> String {
        let h = (self.time / DAY_LENGTH * 24.0 + 6.0) % 24.0;
        format!("{:02}:{:02}", h as i32, ((h - h.floor()) * 60.0) as i32)
    }

    fn title(&self) -> String {
        let (x, z) = (self.player.x.floor() as i32, self.player.z.floor() as i32);
        let h = self.gen.height_at(x, z);
        let biome = world::BIOME_NAMES[self.gen.biome_at(x, z, h - 1) as usize];
        format!(
            "Mundo de Blocos — {} · Dia {}, {} · {} · X {:.0} Y {:.0} Z {:.0}{} · {} FPS",
            self.world_name,
            self.day,
            self.clock(),
            biome,
            self.player.x,
            self.player.y,
            self.player.z,
            if self.player.flying { " · voando" } else { "" },
            self.fps
        )
    }

}

unsafe fn free(g: &Gl, m: GpuMesh) {
    g.gl.delete_vertex_array(m.vao);
    g.gl.delete_buffer(m.vbo);
    if let Some(v) = m.wvao {
        g.gl.delete_vertex_array(v);
    }
    if let Some(b) = m.wvbo {
        g.gl.delete_buffer(b);
    }
}

/// Compara pedaços gerados pelo Java (ferramentas/CompararGeracao.java) com os gerados aqui.
fn compare(path: &str) -> ! {
    let data = std::fs::read(path).expect("não consegui ler o arquivo do Java");
    let seed = i32::from_be_bytes(data[0..4].try_into().unwrap());
    let scale = f64::from_be_bytes(data[4..12].try_into().unwrap());
    let n = i32::from_be_bytes(data[12..16].try_into().unwrap());
    let gen = Generator { seed, biome_scale: scale, lift: 0, modern: false, climate: false }; // o Java só tem o mundo clássico
    let mut p = 16;
    let (mut diff_chunks, mut diff_blocks) = (0, 0);
    for _ in 0..n {
        let cx = i32::from_be_bytes(data[p..p + 4].try_into().unwrap());
        let cz = i32::from_be_bytes(data[p + 4..p + 8].try_into().unwrap());
        p += 8;
        let java = &data[p..p + world::CLASSIC_VOLUME];
        p += world::CLASSIC_VOLUME;
        let c = gen.generate(cx, cz);
        let blocks: Vec<u8> = c.blocks.chunks(world::SY as usize).flat_map(|col| col[..world::CLASSIC_SY as usize].iter().map(|&b| b as u8)).collect();
        let d = blocks.iter().zip(java).filter(|(a, b)| a != b).count();
        if d > 0 {
            diff_chunks += 1;
            diff_blocks += d;
            if diff_chunks <= 5 {
                let i = blocks.iter().zip(java).position(|(a, b)| a != b).unwrap();
                println!("pedaço {cx},{cz}: {d} blocos diferentes (primeiro: índice {i}, rust {} java {})", blocks[i], java[i]);
            }
        }
    }
    println!("semente {seed}, biomas x{scale}: {n} pedaços comparados, {diff_chunks} diferentes, {diff_blocks} blocos diferentes");
    std::process::exit(if diff_chunks == 0 { 0 } else { 1 });
}

/// Abre um mundo salvo (ou um mundo só de passeio, com a semente dada) e monta o jogo.
fn load_game(info: Option<save::WorldInfo>, seed_arg: Option<i32>, settings: save::Settings, read_only: bool) -> Game {
    let mut player = Player::new();
    // a barra inicial do criativo do Java
    let mut inv = Inventory::default();
    for (i, id) in [1, 3, 8, 6, 18, 19, 31, 9, 30].iter().enumerate() {
        inv.s[i] = Stack::new(*id, 64, 0);
    }
    let mut vitals = [survival::MAX_HEALTH, survival::MAX_FOOD];
    let spawn: [f64; 3];
    let (gen, save_dir, name, creative, time, day) = match (&info, seed_arg) {
        (Some(w), None) => {
            let gen = Generator { seed: w.seed, biome_scale: w.biome_scale, lift: w.lift, modern: w.modern, climate: w.climate };
            match w.player {
                Some(p) => {
                    (player.x, player.y, player.z, player.yaw, player.pitch) = (p[0], p[1], p[2], p[3], p[4]);
                    player.flying = w.creative && w.flying;
                }
                None => {
                    // mundo novo (criado pelo menu ou pelo Java e nunca jogado): nasce na terra firme mais perto
                    let s = gen.find_spawn();
                    (player.x, player.y, player.z) = (s[0], s[1], s[2]);
                }
            }
            if !w.inventory.is_empty() {
                inv = Inventory::parse(&w.inventory);
            } else if !w.creative {
                inv = Inventory::default(); // sobrevivência nova começa de mãos vazias
            }
            vitals = [w.health, w.food];
            spawn = w.spawn.unwrap_or([player.x, player.y, player.z]);
            (gen, Some(w.dir.clone()), w.name.clone(), w.creative, w.time, w.day)
        }
        _ => {
            let gen = Generator { seed: seed_arg.unwrap_or(2024), biome_scale: 2.0, lift: world::DEEP, modern: true, climate: true };
            (player.x, player.y, player.z) = (0.5, gen.height_at(0, 0).max(gen.sea()) as f64 + 1.0, 0.5);
            let name = format!("semente {}", gen.seed);
            spawn = [player.x, player.y, player.z];
            (gen, None, name, true, DAY_LENGTH * 0.3, 1)
        }
    };
    println!("Mundo de Blocos (Rust): {name} — semente {}, biomas x{}, {}", gen.seed, gen.biome_scale, if creative { "criativo" } else { "sobrevivência" });
    let mut game = Game::new(gen, if read_only { None } else { save_dir }, name, settings, player, creative, time, day, inv, vitals, spawn, Arc::new(HashMap::new()));
    if let Some(w) = &info {
        for (k, v) in &w.chests {
            game.chests.insert(k.clone(), containers::parse_slots(v, containers::CHEST_SIZE));
        }
        for (k, v) in &w.furnaces {
            game.furnaces.insert(k.clone(), containers::Furnace::parse(v));
        }
        game.player_name = w.player_name.clone();
        game.persona = w.persona;
        game.lan_saved = w.lan_players.clone();
        game.load_mobs(&w.mobs, &w.wolves);
        game.thumb_dir = game.save_dir.clone(); // a miniatura do menu sai logo que o mundo aparece
        game.ex.xp = w.xp;
        game.ex.weather = weather::Weather::load(&w.weather);
        game.ex.villages_done = w.villages.iter().filter_map(|s| s.split_once(';').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).collect();
        game.ex.boats = w.boats.iter().filter_map(|s| explore::Boat::load(s)).collect();
        // quem salvou voando na baleia volta no ar: o paraquedas abre (some ao tocar o chão)
        game.ex.chute = true;
        game.load_trials(&w.spawners, &w.vaults);
    }
    game
}

/// Entra no mundo de um anfitrião da LAN: o terreno sai da semente, mais os pedaços que ele mandou.
fn load_lan_game(n: net::Net, w: net::Welcome, settings: save::Settings, name: String, persona: [usize; 4]) -> Game {
    let gen = Generator { seed: w.seed, biome_scale: w.biome_scale, lift: w.lift, modern: w.modern, climate: w.climate };
    let mut player = Player::new();
    (player.x, player.y, player.z) = (w.spawn[0], w.spawn[1], w.spawn[2]);
    let mut inv = Inventory::default();
    if w.creative {
        for (i, id) in [1, 3, 8, 6, 18, 19, 31, 9, 30].iter().enumerate() {
            inv.s[i] = Stack::new(*id, 64, 0);
        }
    }
    let mut vitals = [survival::MAX_HEALTH, survival::MAX_FOOD];
    // o anfitrião guarda onde paramos da última vez: x;y;z;yaw;pitch;vida;fome;inventário
    let p: Vec<&str> = w.state.splitn(8, ';').collect();
    if p.len() >= 7 {
        let f: Vec<f64> = p[..7].iter().map(|s| s.trim().parse().unwrap_or(0.0)).collect();
        (player.x, player.y, player.z, player.yaw, player.pitch) = (f[0], f[1], f[2], f[3], f[4]);
        vitals = [if f[5] > 0.0 { f[5] } else { survival::MAX_HEALTH }, f[6]];
        if p.len() == 8 && !p[7].is_empty() {
            inv = Inventory::parse(p[7]);
        }
    }
    println!("Mundo de Blocos (Rust): {} — semente {}, biomas x{}", w.name, w.seed, w.biome_scale);
    let mut game = Game::new(gen, None, w.name, settings, player, w.creative, w.time, w.day, inv, vitals, w.spawn, Arc::new(w.chunks));
    game.net = Some(n);
    game.player_name = name;
    game.persona = persona;
    game
}

thread_local! { static TV_HP: std::cell::Cell<f64> = const { std::cell::Cell::new(20.0) }; }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let arg2 = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 2)).cloned();
    if let Some(p) = arg("--comparar") {
        compare(&p);
    }
    // roda na pasta do jogo (onde ficam textures/ e worlds/), venha de onde vier
    let game_dir = arg("--pasta").map(PathBuf::from).unwrap_or_else(|| {
        let exe = std::env::current_exe().unwrap_or_default();
        exe.ancestors().find(|d| d.join("textures").is_dir()).map(|d| d.to_path_buf()).unwrap_or_else(|| PathBuf::from("."))
    });
    let _ = std::env::set_current_dir(&game_dir);
    let settings = save::read_settings();
    sound::init(settings.volume);

    let seed_arg = arg("--semente").and_then(|s| s.parse::<i32>().ok());
    // com --mundo ou --semente abre direto; senão, o menu (com o último mundo girando ao fundo)
    let direct = arg("--mundo").is_some() || seed_arg.is_some();
    let read_only = args.iter().any(|a| a == "--so-ler");
    // --criar nome semente: cria um mundo de sobrevivência pelo mesmo caminho do botão do menu e abre (testes)
    let created = arg("--criar").and_then(|n| menu::create_world(&n, &arg2("--criar").unwrap_or_default(), false, "Teste").ok());
    let direct = direct || created.is_some();
    let info = match created.as_ref().map(|d| d.to_string_lossy().to_string()).or_else(|| arg("--mundo")) {
        Some(m) => save::read_world(&PathBuf::from(m)),
        None => save::latest_world(&PathBuf::from("worlds")),
    };

    let event_loop = EventLoop::new().expect("loop de eventos");
    let wb = WindowBuilder::new().with_title("Mundo de Blocos").with_inner_size(LogicalSize::new(1280.0, 720.0));
    let template = ConfigTemplateBuilder::new().with_depth_size(24);
    let (window, gl_config) = DisplayBuilder::new()
        .with_window_builder(Some(wb))
        .build(&event_loop, template, |configs| configs.reduce(|a, c| if c.num_samples() > a.num_samples() && c.num_samples() <= 4 { c } else { a }).unwrap())
        .expect("não consegui abrir a janela OpenGL");
    let window = window.expect("janela");
    let display = gl_config.display();
    let ctx_attrs = ContextAttributesBuilder::new()
        .with_profile(GlProfile::Core)
        .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
        .build(Some(window.raw_window_handle()));
    let surf_attrs = window.build_surface_attributes(Default::default());
    let (gl_surface, gl_ctx) = unsafe {
        let surface = display.create_window_surface(&gl_config, &surf_attrs).expect("superfície OpenGL");
        let ctx = display.create_context(&gl_config, &ctx_attrs).expect("OpenGL 3.3").make_current(&surface).expect("contexto");
        (surface, ctx)
    };
    let vsync = settings.vsync && !args.iter().any(|a| a == "--sem-vsync");
    let _ = gl_surface.set_swap_interval(&gl_ctx, if vsync { SwapInterval::Wait(NonZeroU32::new(1).unwrap()) } else { SwapInterval::DontWait });

    let gl = unsafe {
        glow::Context::from_loader_function(|s| {
            let s = std::ffi::CString::new(s).unwrap();
            display.get_proc_address(&s) as *const _
        })
    };
    let atlas = textures::load(&PathBuf::from("textures"));
    if !atlas.missing.is_empty() {
        println!("texturas que faltam na pasta textures (rode o jogo Java uma vez para criá-las): {}", atlas.missing.join(", "));
    }
    let mut g = unsafe {
        let block_p = compile(&gl, shaders::BLOCK_VS, &shaders::block_fs());
        let water_p = compile(&gl, shaders::BLOCK_VS, &shaders::water_fs());
        let sky_p = compile(&gl, shaders::FULL_VS, &shaders::sky_fs());
        let cross_p = compile(&gl, shaders::CROSSHAIR_VS, shaders::CROSSHAIR_FS);
        let line_p = compile(&gl, shaders::LINE_VS, shaders::LINE_FS);
        let line_vao = gl.create_vertex_array().unwrap();
        let line_vbo = gl.create_buffer().unwrap();
        gl.bind_vertex_array(Some(line_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(line_vbo));
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 12, 0);
        let empty_vao = gl.create_vertex_array().unwrap();
        let cross_vao = gl.create_vertex_array().unwrap();
        let cross_vbo = gl.create_buffer().unwrap();
        gl.bind_vertex_array(Some(cross_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(cross_vbo));
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
        gl.bind_vertex_array(None);
        let tex = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(tex));
        gl.tex_image_3d(
            glow::TEXTURE_2D_ARRAY,
            0,
            glow::RGBA8 as i32,
            atlas.size as i32,
            atlas.size as i32,
            atlas.layers as i32,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            Some(&atlas.pixels),
        );
        gl.generate_mipmap(glow::TEXTURE_2D_ARRAY);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MIN_FILTER, glow::NEAREST_MIPMAP_LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_MAX_LEVEL, 4);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, glow::TEXTURE_WRAP_T, glow::REPEAT as i32);
        let ebo = gl.create_buffer().unwrap();
        let ui = ui::Ui::new(&gl);
        let shadow = shadow::Shadow::new(&gl);
        let mut g = Gl { shadow, gl, block: block_p, water: water_p, sky: sky_p, cross: cross_p, empty_vao, cross_vao, cross_vbo, line: line_p, line_vao, line_vbo, ebo, ebo_quads: 0, tex, ui };
        g.ensure_indices(1 << 16);
        g
    };
    particles::set_palette(&atlas);
    hand::keep_cross_masks(&atlas);
    drop(atlas);

    let mut game = load_game(info, seed_arg, settings, read_only || !direct);
    if direct {
        // --posicao x y z yaw pitch: começa num lugar escolhido (bom para comparar fotos com o Java)
        if let Some(i) = args.iter().position(|a| a == "--posicao") {
            let v: Vec<f64> = args[i + 1..].iter().take(5).filter_map(|s| s.parse().ok()).collect();
            if v.len() == 5 {
                (game.player.x, game.player.y, game.player.z, game.player.yaw, game.player.pitch) = (v[0], v[1], v[2], v[3], v[4]);
                game.player.flying = false; // num lugar escolhido começa a pé (use --voando para começar voando)
            }
        }
        // --hora 0..1: fração do dia (0 = nascer do sol, 0,25 = meio-dia, 0,5 = pôr do sol, 0,75 = meia-noite)
        if let Some(h) = arg("--hora").and_then(|s| s.parse::<f64>().ok()) {
            game.time = h.rem_euclid(1.0) * DAY_LENGTH;
        }
        if args.iter().any(|a| a == "--voando") {
            game.player.flying = true;
        }
    } else {
        game.player.pitch = -0.25;
        game.player.flying = true;
        game.open_menu();
    }
    // modo de teste: --foto-e-sair N tira uma foto no quadro N e fecha; --andar segura W o tempo todo
    let auto_shot = arg("--foto-e-sair").and_then(|s| s.parse::<u32>().ok());
    if args.iter().any(|a| a == "--andar") {
        game.keys.insert(KeyCode::KeyW);
    }
    // --clicar quadro botão (e=esquerdo, d=direito), várias vezes: aperta o botão no quadro dado (testes)
    let mut clicks: Vec<(u32, char)> = Vec::new();
    for (i, a) in args.iter().enumerate() {
        if a == "--clicar" {
            if let (Some(f), Some(b)) = (args.get(i + 1).and_then(|s| s.parse().ok()), args.get(i + 2).and_then(|s| s.chars().next())) {
                clicks.push((f, b));
            }
        }
    }
    match arg("--tela").as_deref() {
        Some("inventario") => game.screen = Screen::Inventory,
        Some("livro") => {
            game.at_table = true;
            game.book.open = true;
            game.screen = Screen::Inventory;
        }
        Some("bancada") => {
            game.at_table = true;
            game.screen = Screen::Inventory;
            game.craft[0] = inventory::Stack::new(8, 1, 0);
            game.craft[3] = inventory::Stack::new(8, 1, 0);
        }
        Some("fornalha") => {
            // teste: uma fornalha assando ferro, com metade do carvão queimado
            let mut f = containers::Furnace::parse("");
            f.inv[0] = inventory::Stack::new(13, 5, 0);
            f.inv[1] = inventory::Stack::new(201, 3, 0);
            (f.heat, f.heat_max, f.progress) = (6.0, 10.0, 0.45);
            game.furnaces.insert("teste".into(), f);
            game.open = Some(containers::Open::Furnace("teste".into()));
            game.screen = Screen::Inventory;
        }
        Some("pausa") => game.screen = Screen::Pause,
        Some("controles") => {
            game.screen = Screen::Pause;
            game.controls_open = true;
        }
        Some("morte") => game.screen = Screen::Dead,
        Some(t) if t.starts_with("aba") => {
            game.screen = Screen::Inventory;
            game.set_palette_tab(t.trim_start_matches("aba").parse().unwrap_or(0));
        }
        Some(t) if t.starts_with("paleta") => {
            game.screen = Screen::Inventory;
            game.palette_scroll = t.trim_start_matches("paleta").parse().unwrap_or(0);
        }
        Some(t) if t.starts_with("clima") => {
            let kind = if t.ends_with("trovao") { weather::Sky::Thunder } else { weather::Sky::Rain };
            game.ex.weather.start(kind, 0.9);
            game.ex.weather.strength = 1.0;
        }
        Some("criar") => game.start_create(),
        Some("config") => game.open_settings(),
        Some("lan") => game.start_join(),
        _ => {}
    }
    if let Some(m) = arg("--mouse") {
        let v: Vec<f32> = m.split(',').filter_map(|s| s.parse().ok()).collect();
        if v.len() == 2 {
            game.mouse = (v[0], v[1]);
        }
    }
    if let Some(s) = arg("--espaco").and_then(|s| s.parse::<usize>().ok()) {
        game.slot = s.clamp(1, 9) - 1;
    }
    // testes da LAN: --abrir-lan abre o mundo; --entrar IP [nome] entra no mundo de alguém
    if args.iter().any(|a| a == "--abrir-lan") {
        game.open_to_lan();
    }
    if let Some(ip) = arg("--entrar") {
        game.start_join();
        game.join.ip = ip;
        if let Some(n) = arg2("--entrar").filter(|n| !n.starts_with("--")) {
            game.join.name = n;
        }
        game.join_key(KeyCode::Enter, None);
    }
    // --dizer quadro texto: manda uma mensagem no chat nesse quadro; --foto-chat quadro arquivo: manda uma foto
    let say = arg("--dizer").and_then(|f| f.parse::<u32>().ok()).zip(arg2("--dizer"));
    // --excluir-teste quadro: clica em "Excluir mundo" nesse quadro e de novo 60 quadros depois (testes)
    // --amigo-teste: depois de entrar (--entrar), faz o papel do amigo do teste automático do Java
    let mut friend_test = args.iter().any(|a| a == "--amigo-teste").then(amigo_teste::FriendTest::default);
    // TESTE_BALEIA_LAN: quando o amigo virou piloto, a posição anterior da baleia e os passos dela (tremor)
    let (mut pilot_since, mut last_whale, mut steps): (u32, Option<[f64; 3]>, Vec<f64>) = (0, None, Vec::new());
    let mut chute_frames = 0;
    // --limpar-teste quadro: clica em "Limpar inventário" (criativo) nesse quadro e de novo 30 quadros depois
    let clear_test = arg("--limpar-teste").and_then(|f| f.parse::<u32>().ok());
    // --vestir-teste quadro: Shift+clique nos 9 espaços da barra, com o inventário aberto; 100 quadros depois fecha (testes)
    let wear_test = arg("--vestir-teste").and_then(|f| f.parse::<u32>().ok());
    let delete_test = arg("--excluir-teste").and_then(|f| f.parse::<u32>().ok());
    let say_photo = arg("--foto-chat").and_then(|f| f.parse::<u32>().ok()).zip(arg2("--foto-chat"));
    let zoo = args.iter().any(|a| a == "--zoologico");
    let showcase = args.iter().any(|a| a == "--vitrine");
    let hold_left = arg("--segurar-esq").and_then(|s| s.parse::<u32>().ok());
    let release_left = arg("--soltar-esq").and_then(|s| s.parse::<u32>().ok());
    // --dar id,qtd (várias vezes): põe itens na barra, a partir do espaço 1; --trocar quadro espaço: troca o espaço
    let mut give_slot = 0;
    let mut swaps: Vec<(u32, usize)> = Vec::new();
    for (i, a) in args.iter().enumerate() {
        if a == "--dar" {
            let v: Vec<i32> = args.get(i + 1).map(|s| s.split(',').filter_map(|n| n.parse().ok()).collect()).unwrap_or_default();
            if v.len() == 2 && give_slot < 9 {
                game.inv.s[give_slot] = Stack::new(v[0], v[1], 0);
                give_slot += 1;
            }
        }
        if a == "--trocar" {
            if let (Some(f), Some(n)) = (args.get(i + 1).and_then(|s| s.parse().ok()), args.get(i + 2).and_then(|s| s.parse::<usize>().ok())) {
                swaps.push((f, n.clamp(1, 9) - 1));
            }
        }
    }
    let mut frame_no = 0u32;
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop
        .run(move |event, elwt| {
            let mut menu_action: Option<menu::Action> = None;
            match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    game.save_all();
                    game.close_net("O anfitrião fechou o jogo");
                    elwt.exit();
                }
                WindowEvent::CursorMoved { position, .. } => {
                    game.mouse = (position.x as f32, position.y as f32);
                }
                WindowEvent::Resized(s) => {
                    if s.width > 0 && s.height > 0 {
                        gl_surface.resize(&gl_ctx, NonZeroU32::new(s.width).unwrap(), NonZeroU32::new(s.height).unwrap());
                    }
                }
                WindowEvent::DroppedFile(path) => {
                    // arrastar uma foto para a janela manda a foto no chat (como no Java)
                    if !matches!(game.screen, Screen::Menu | Screen::Create | Screen::Join) {
                        game.send_photo(path);
                    }
                }
                WindowEvent::ModifiersChanged(m) => game.chat.ctrl = m.state().control_key(),
                WindowEvent::Focused(false) if game.chat.picking.is_some() => {} // a janela de escolher foto está na frente
                WindowEvent::Focused(false) => {
                    if auto_shot.is_none() {
                        game.keys.clear();
                        game.l_held = false;
                        game.r_held = false;
                        if game.screen == Screen::Play {
                            game.screen = Screen::Pause; // como no Java: perdeu o foco, pausa
                            game.release_mouse = true;
                        }
                    }
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if let PhysicalKey::Code(code) = event.physical_key {
                        if event.state == ElementState::Pressed && game.screen == Screen::Play && game.chat.open {
                            game.chat_key(code, event.text.as_deref()); // digitando no chat: o resto do jogo não vê a tecla
                        } else if event.state == ElementState::Pressed {
                            if !event.repeat {
                                let size = window.inner_size();
                                let (fw, fh) = (size.width as f32, size.height as f32);
                                let digit = match code {
                                    KeyCode::Digit1 => Some(0), KeyCode::Digit2 => Some(1), KeyCode::Digit3 => Some(2),
                                    KeyCode::Digit4 => Some(3), KeyCode::Digit5 => Some(4), KeyCode::Digit6 => Some(5),
                                    KeyCode::Digit7 => Some(6), KeyCode::Digit8 => Some(7), KeyCode::Digit9 => Some(8),
                                    _ => None,
                                };
                                if game.screen == Screen::Join {
                                    game.join_key(code, event.text.as_deref());
                                } else if game.screen == Screen::Settings {
                                    if code == KeyCode::Escape {
                                        game.close_settings();
                                    }
                                } else if matches!(game.screen, Screen::Menu | Screen::Create) {
                                    let action = game.menu_key(code, event.text.as_deref());
                                    menu_action = Some(action);
                                } else if game.screen == Screen::Trade {
                                    if code == KeyCode::KeyE || code == KeyCode::Escape {
                                        game.screen = Screen::Play;
                                        game.grab_mouse = true;
                                    }
                                } else if game.screen == Screen::Inventory {
                                    if code == KeyCode::KeyE || code == KeyCode::Escape {
                                        game.close_inventory();
                                    } else if let Some(n) = digit {
                                        game.inv_number(fw, fh, game.mouse.0, game.mouse.1, n);
                                    }
                                } else if game.screen == Screen::Pause {
                                    if code == KeyCode::Escape {
                                        if game.controls_open {
                                            game.controls_open = false;
                                        } else {
                                            game.screen = Screen::Play;
                                            game.grab_mouse = true;
                                        }
                                    }
                                } else if game.screen == Screen::Play {
                                // a tecla "/" (onde quer que ela esteja no teclado) abre o chat já num comando
                                if event.text.as_deref() == Some("/") {
                                    game.open_chat();
                                    game.chat.input.push('/');
                                } else {
                                match code {
                                    KeyCode::Escape => {
                                        game.screen = Screen::Pause;
                                        game.release_mouse = true;
                                    }
                                    KeyCode::KeyE => {
                                        game.screen = Screen::Inventory;
                                        game.release_mouse = true;
                                    }
                                    KeyCode::KeyT | KeyCode::Enter | KeyCode::NumpadEnter => game.open_chat(),
                                    KeyCode::KeyQ => {
                                        let all = game.key(KeyCode::ControlLeft) || game.key(KeyCode::ControlRight);
                                        game.throw_held(all);
                                    }
                                    KeyCode::F2 => game.screenshot = true,
                                    KeyCode::F6 if game.creative => game.next_weather(),
                                    KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4 | KeyCode::Digit5 | KeyCode::Digit6
                                    | KeyCode::Digit7 | KeyCode::Digit8 | KeyCode::Digit9 => {
                                        game.slot = digit.unwrap_or(0);
                                        game.slot_name_timer = 2.0;
                                    }
                                    KeyCode::F3 => game.ao = !game.ao,
                                    KeyCode::Space => {
                                        // dois toques rápidos no espaço: voa (só no criativo, como no Java)
                                        let now = Instant::now();
                                        if game.creative && game.last_space.map_or(false, |t| now - t < std::time::Duration::from_millis(300)) {
                                            game.player.flying = !game.player.flying;
                                            game.player.vy = 0.0;
                                            game.last_space = None;
                                        } else {
                                            game.last_space = Some(now);
                                        }
                                    }
                                    _ => {}
                                }
                                }
                                }
                            }
                            game.keys.insert(code);
                        } else {
                            game.keys.remove(&code);
                        }
                    }
                }
                WindowEvent::MouseInput { state, button, .. } => {
                    let down = state == ElementState::Pressed;
                    let size = window.inner_size();
                    let (fw, fh) = (size.width as f32, size.height as f32);
                    if game.screen == Screen::Join {
                        if down && button == MouseButton::Left {
                            game.join_mouse(fw, fh);
                        }
                    } else if game.screen == Screen::Settings {
                        if down && button == MouseButton::Left && game.settings_click(fw, fh) {
                            let v = if game.settings.vsync { SwapInterval::Wait(NonZeroU32::new(1).unwrap()) } else { SwapInterval::DontWait };
                            let _ = gl_surface.set_swap_interval(&gl_ctx, v);
                        }
                    } else if matches!(game.screen, Screen::Menu | Screen::Create) {
                        if down && button == MouseButton::Left {
                            menu_action = Some(game.menu_mouse(fw, fh));
                        }
                    } else if game.screen == Screen::Trade {
                        if down && button == MouseButton::Left {
                            let shift = game.key(KeyCode::ShiftLeft) || game.key(KeyCode::ShiftRight);
                            game.trade_click(fw, fh, shift);
                        }
                    } else if game.screen == Screen::Inventory {
                        if down && (button == MouseButton::Left || button == MouseButton::Right) {
                            let shift = game.key(KeyCode::ShiftLeft) || game.key(KeyCode::ShiftRight);
                            game.inv_click(fw, fh, game.mouse.0, game.mouse.1, button == MouseButton::Right, shift);
                        }
                    } else if game.screen == Screen::Pause || game.screen == Screen::Dead {
                        if down && button == MouseButton::Left {
                            let clicked = game.menu_click(fw, fh);
                            if clicked.is_some() {
                                sound::play("clique", 0.4);
                            }
                            match clicked {
                                Some("Voltar ao jogo") => {
                                    game.screen = Screen::Play;
                                    game.grab_mouse = true;
                                }
                                Some("Controles") => game.controls_open = true,
                                Some("Configurações") => game.open_settings(),
                                Some("Voltar") => game.controls_open = false,
                                Some("Abrir para LAN") => game.open_to_lan(),
                                Some("Salvar e sair") | Some("Desconectar") => {
                                    // grava e volta ao menu (o mundo fica girando ao fundo, sem gravar mais nada)
                                    game.save_all();
                                    game.close_net("O anfitrião saiu do mundo");
                                    game.save_dir = None;
                                    game.player.flying = true;
                                    game.open_menu();
                                }
                                Some("Renascer") => game.respawn(),
                                _ => {}
                            }
                        }
                    } else if !game.grabbed {
                        if down && button == MouseButton::Left {
                            game.grabbed = true;
                            let _ = window.set_cursor_grab(CursorGrabMode::Confined).or_else(|_| window.set_cursor_grab(CursorGrabMode::Locked));
                            window.set_cursor_visible(false);
                        }
                    } else if !game.chat.open {
                        match button {
                            MouseButton::Left => {
                                game.l_held = down;
                                if down {
                                    game.l_pending = true;
                                }
                            }
                            MouseButton::Right => {
                                game.r_held = down;
                                if down {
                                    game.r_pending = true;
                                }
                            }
                            MouseButton::Middle => {
                                if down {
                                    game.m_pending = true;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let d = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32,
                    };
                    if d != 0.0 {
                        if game.screen == Screen::Menu {
                            game.menu_scroll(d > 0.0);
                        } else if game.screen == Screen::Inventory {
                            let size = window.inner_size();
                            if !game.book_wheel(size.width as f32, size.height as f32, d > 0.0) {
                                game.inv_scroll(d > 0.0);
                            }
                        } else if game.screen == Screen::Play {
                            let n = if d > 0.0 { 8 } else { 1 }; // rodinha para cima volta um espaço
                            game.slot = (game.slot + n) % 9;
                            game.slot_name_timer = 2.0;
                        }
                    }
                }
                WindowEvent::RedrawRequested => {
                    let now = Instant::now();
                    let dt = (now - game.last).as_secs_f64().min(0.25);
                    game.last = now;
                    game.net_update(dt);
                    if let Some(ft) = friend_test.as_mut() {
                        ft.update(&mut game, dt);
                    }
                    game.poll_photo();
                    // chegou a resposta do anfitrião da LAN: entra no mundo dele
                    if let Some((n, w, name, persona)) = game.poll_join() {
                        let settings = game.settings.clone();
                        unsafe { game.free_gpu(&g) };
                        g.shadow.dirty = true;
                        game = load_lan_game(n, w, settings, name, persona);
                        game.grab_mouse = true;
                        game.notice("Conectado! Mundo do anfitrião carregado.".into());
                    }
                    perf::mark(None, "espera");
                    game.update(dt);
                    perf::mark(None, "mundo");
                    game.stream(&mut g);
                    perf::mark(Some(&g.gl), "pedaços");
                    let size = window.inner_size();
                    frame_no += 1;
                    // --trocas: um ferreiro com a tela de trocas aberta (testes)
                    if frame_no == 200 && args.iter().any(|a| a == "--trocas") {
                        let mut m = mob::Mob::new(mob::VILLAGER, game.player.x, game.player.y, game.player.z + 2.0, 100_002, &mut game.rng);
                        m.id = 100_002; // resto 2 por 5: ferreiro
                        game.mobs.push(m);
                        game.inv.s[0] = inventory::Stack::new(296, 12, 0);
                        game.open_trade(100_002);
                    }
                    if std::env::var("TESTE_SALOES").is_ok() {
                        // Salões de Cobre: sobrevivência perto de um gerador; a partir do quadro 200 os monstros da
                        // onda caem; no 420 a chave abre o cofre mais perto (e a segunda vez é recusada)
                        if frame_no == 2 {
                            game.creative = false;
                        }
                        let ids: Vec<i32> = game.ex.trials.map.values().flat_map(|t| t.ids.clone()).collect();
                        if frame_no % 40 == 0 {
                            for (p, t) in &game.ex.trials.map {
                                eprintln!("quadro {frame_no}: gerador {p:?} bloco {} faltam {} vivos {} quem {:?} descanso {:.0}", game.get(p[0], p[1], p[2]), t.left, t.ids.len(), t.who, t.cd);
                            }
                            let keys = game.drops.iter().filter(|d| d.st.id == trial::KEY).count();
                            eprintln!("quadro {frame_no}: chaves no chão {keys}, monstros {}", game.mobs.iter().filter(|m| m.hostile()).count());
                        }
                        if frame_no >= 200 && frame_no % 15 == 0 {
                            for m in game.mobs.iter_mut().filter(|m| ids.contains(&m.id)) {
                                m.health = 0.0;
                            }
                        }
                        if frame_no == 420 {
                            eprintln!("jogador em {:.1} {:.1} {:.1}, vida {:.1}", game.player.x, game.player.y, game.player.z, game.health);
                            let (px, py, pz) = (game.player.x as i32, game.player.y as i32, game.player.z as i32);
                            let spot = (-12..=12).flat_map(|x| (-12..=12).flat_map(move |z| (-3..=3).map(move |y| (px + x, py + y, pz + z)))).find(|&(x, y, z)| game.get(x, y, z) == trial::VAULT);
                            if let Some((x, y, z)) = spot {
                                let name = game.player_name.clone();
                                let a = game.open_vault(x, y, z, &name);
                                let b = game.open_vault(x, y, z, &name);
                                let c = game.open_vault(x, y, z, "Amigo");
                                eprintln!("cofre {x},{y},{z}: primeira {a}, segunda {b}, amigo {c}; itens no chão {}", game.drops.len());
                            }
                        }
                    }
                    if std::env::var("TESTE_VENTO").is_ok() {
                        // vento e veneno, uma coisa de cada vez: no quadro 60 uma rajada no chão (pulo alto, sem dano
                        // na queda), no 130 uma flecha envenenada, no 160 um redemoinho e um esqueleto do brejo, no 300 o
                        // martelo de queda num golpe caindo de 6 blocos
                        let (px, py, pz) = (game.player.x, game.player.y, game.player.z);
                        if frame_no == 2 {
                            game.creative = false;
                        }
                        if frame_no == 30 {
                            let (bx, bz) = (px.floor() as i32, pz.floor() as i32);
                            let top = (1..200).rev().find(|&y| block::solid(game.get(bx, y, bz))).unwrap_or(80);
                            game.player.y = top as f64 + 1.0;
                            game.player.vy = 0.0;
                        }
                        if (game.health - TV_HP.with(|h| h.get())).abs() > 0.01 {
                            eprintln!("  quadro {frame_no}: vida {:.1} -> {:.1} y {py:.1} veneno {:.1}", TV_HP.with(|h| h.get()), game.health, game.ex.effects.poison);
                            TV_HP.with(|h| h.set(game.health));
                        }
                        if frame_no == 60 {
                            game.inv.s[game.slot] = inventory::Stack::new(wind::CHARGE, 8, 0);
                            game.player.pitch = -1.5;
                            game.ex.wind_cd = 0.0;
                            let used = game.use_wind_charge();
                            eprintln!("rajada no chão: {used}, y {py:.2} no chão {}", game.player.on_ground);
                        }
                        if (61..=110).contains(&frame_no) && frame_no % 4 == 0 {
                            eprintln!("  quadro {frame_no}: y {py:.2} vy {:.1} queda {:.1}", game.player.vy, game.player.fall_dist);
                        }
                        if frame_no == 130 {
                            let mut a = mobs::Arrow::new([px + 0.6, py + 1.0, pz], [-20.0, 0.0, 0.0], 2.0, -2, false);
                            a.poison = wind::POISON_ARROW;
                            game.spawn_arrow(a, -1);
                        }
                        if frame_no == 140 || frame_no == 200 {
                            eprintln!("quadro {frame_no}: vida {:.1} veneno {:.1}", game.health, game.ex.effects.poison);
                        }
                        if frame_no == 160 {
                            game.add_mob(mob::BREEZE, px + 6.0, py, pz + 2.0);
                            game.add_mob(mob::BOGGED, px - 7.0, py, pz);
                        }
                        if frame_no % 20 == 0 && frame_no > 160 {
                            let m: Vec<String> = game.mobs.iter().filter(|m| m.t == mob::BREEZE || m.t == mob::BOGGED).map(|m| format!("{} vida {:.0} y {:.1}", m.t, m.health, m.body.y)).collect();
                            eprintln!("quadro {frame_no}: vida {:.1} veneno {:.1} rajadas {} y {py:.1} {m:?}", game.health, game.ex.effects.poison, game.ex.gusts.len());
                        }
                        if frame_no == 300 {
                            if let Some(i) = game.mobs.iter().position(|m| m.t == mob::BOGGED || m.t == mob::BREEZE) {
                                game.inv.s[game.slot] = inventory::Stack::new(wind::HAMMER, 1, 0);
                                game.player.on_ground = false;
                                game.player.fall_dist = 6.0;
                                let before = game.mobs[i].health;
                                game.hit_mob(i);
                                eprintln!("martelo caindo 6: vida do bicho {before:.0} -> {:.0}, queda {:.1}", game.mobs[i].health, game.player.fall_dist);
                            }
                        }
                    }
                    if std::env::var("TESTE_BALEIA").is_ok() {
                        // baleia-nuvem: quadro 30 o filhote seco perto da água acorda e choca; 40 balde de água no
                        // filhote; 60 cresce, veste o arreio e o jogador sobe; 70-130 Espaço (sobe), 130-250 W (voa),
                        // 260 Shift (desce no ar: paraquedas até o chão)
                        let (px, py, pz) = (game.player.x, game.player.y, game.player.z);
                        let (bx, by, bz) = (px.floor() as i32, py.floor() as i32, pz.floor() as i32);
                        let whale = |game: &Game| game.mobs.iter().position(|m| m.t == mob::WHALE);
                        if frame_no == 2 {
                            game.creative = false;
                        }
                        if frame_no == 30 {
                            game.set(bx + 3, by, bz, whale::CALF, 0);
                            game.set(bx + 4, by, bz, block::WATER, 0);
                            game.calf_tick(bx + 3, by, bz);
                            eprintln!("filhote seco molhado: estado {}", game.rotation_at(bx + 3, by, bz));
                            game.calf_tick(bx + 3, by, bz);
                            eprintln!("chocou: bloco {} baleia {:?}", game.get(bx + 3, by, bz), whale(&game).map(|i| (game.mobs[i].baby, game.mobs[i].body.y)));
                        }
                        if frame_no == 40 {
                            if let Some(i) = whale(&game) {
                                game.inv.s[game.slot] = inventory::Stack::new(explore::WATER_BUCKET, 1, 0);
                                let before = game.mobs[i].baby;
                                game.use_on_whale(i);
                                eprintln!("balde no filhote: {before:.0} -> {:.0} s; na mão {}", game.mobs[i].baby, game.inv.s[game.slot].id);
                                game.mobs[i].baby = 0.01;
                            }
                        }
                        if frame_no == 60 {
                            if let Some(i) = whale(&game) {
                                game.inv.s[game.slot] = inventory::Stack::new(whale::HARNESS, 1, 0);
                                game.use_on_whale(i);
                                game.use_on_whale(i);
                                let m = &game.mobs[i];
                                eprintln!("adulta {} arreio {} montado {:?} baleia em {:.1} {:.1} {:.1}", !m.is_baby(), m.harness, game.ex.mount, m.body.x, m.body.y, m.body.z);
                            }
                        }
                        if frame_no == 70 {
                            game.keys.insert(KeyCode::Space);
                        }
                        if frame_no == 130 {
                            game.keys.remove(&KeyCode::Space);
                            game.keys.insert(KeyCode::KeyW);
                        }
                        if frame_no == 250 {
                            game.keys.remove(&KeyCode::KeyW);
                        }
                        if frame_no == 260 {
                            game.keys.insert(KeyCode::ShiftLeft);
                        }
                        if frame_no == 264 {
                            game.keys.remove(&KeyCode::ShiftLeft);
                        }
                        if frame_no % 30 == 0 && frame_no >= 60 {
                            let w = whale(&game).map(|i| { let m = &game.mobs[i]; format!("{:.1} {:.1} {:.1}", m.body.x, m.body.y, m.body.z) });
                            eprintln!("quadro {frame_no}: jogador {px:.1} {py:.1} {pz:.1} vy {:.1} chão {} paraquedas {} montado {:?} vida {:.1} baleia {w:?}", game.player.vy, game.player.on_ground, game.ex.chute, game.ex.mount, game.health);
                        }
                    }
                    if let Ok(role) = std::env::var("TESTE_BALEIA_LAN") {
                        // baleia na LAN: o anfitrião (role "anfitriao", com --abrir-lan) cria uma baleia com arreio no
                        // quadro 30, sobe no 60 e voa (W) do 300 ao 450; no 520 desce (Shift). O amigo (role "amigo",
                        // com --entrar) sobe atrás no quadro 150; quando vira piloto, voa (W e Espaço) por 150 quadros
                        // e desce (Shift) no ar: paraquedas até o chão. Os dois escrevem onde estão e o "tremor" da
                        // baleia (o maior salto de um quadro comparado com a média)
                        let whale = |game: &Game| game.mobs.iter().position(|m| m.t == mob::WHALE);
                        if frame_no == 2 {
                            game.creative = false;
                            game.player.flying = false;
                        }
                        if role == "anfitriao" {
                            if frame_no == 30 {
                                let (px, py, pz) = (game.player.x, game.player.y, game.player.z);
                                // (em cima das árvores, se precisar)
                                for dy in 0..20 {
                                    if let Some(i) = game.add_mob(mob::WHALE, px + 2.5, py + 0.5 + dy as f64, pz) {
                                        game.mobs[i].harness = true;
                                        game.mobs[i].yaw = 0.0;
                                        break;
                                    }
                                }
                            }
                            if frame_no == 60 {
                                if let Some(i) = whale(&game) {
                                    game.inv.s[game.slot] = Default::default();
                                    game.use_on_whale(i);
                                }
                            }
                            if frame_no == 300 {
                                game.keys.insert(KeyCode::KeyW);
                                game.keys.insert(KeyCode::Space);
                            }
                            if frame_no == 340 {
                                game.keys.remove(&KeyCode::Space);
                            }
                            if frame_no == 450 {
                                game.keys.remove(&KeyCode::KeyW);
                            }
                            if frame_no == 520 {
                                game.keys.insert(KeyCode::ShiftLeft);
                            }
                            if frame_no == 524 {
                                game.keys.remove(&KeyCode::ShiftLeft);
                            }
                        } else {
                            if frame_no == 150 {
                                if let Some(i) = whale(&game) {
                                    game.inv.s[game.slot] = Default::default();
                                    game.use_on_whale(i);
                                }
                            }
                            // virou piloto: conta os quadros desde então em `pilot_since`
                            if game.ex.mount.is_some() && game.ex.seat == 0 && pilot_since == 0 {
                                pilot_since = frame_no;
                                eprintln!("amigo: virou piloto no quadro {frame_no}");
                            }
                            if pilot_since > 0 {
                                let k = frame_no - pilot_since;
                                if k == 20 {
                                    game.keys.insert(KeyCode::KeyW);
                                    game.keys.insert(KeyCode::Space);
                                }
                                if k == 60 {
                                    game.keys.remove(&KeyCode::Space);
                                }
                                if k == 170 {
                                    game.keys.remove(&KeyCode::KeyW);
                                    game.keys.insert(KeyCode::ShiftLeft);
                                }
                                if k == 174 {
                                    game.keys.remove(&KeyCode::ShiftLeft);
                                }
                            }
                        }
                        // fotos: FOTO_LAN=frente (amigo sentado atrás olhando para a frente), tras (anfitrião olhando
                        // para trás no quadro 476) ou paraquedas (amigo olhando para cima depois de descer)
                        let foto = std::env::var("FOTO_LAN").unwrap_or_default();
                        if let Some(i) = whale(&game) {
                            let wy = game.mobs[i].yaw;
                            if foto == "frente" && game.ex.mount.is_some() && game.ex.seat > 0 {
                                (game.player.yaw, game.player.pitch) = (wy, -0.25);
                            }
                            if foto == "lado" && game.ex.mount.is_some() && game.ex.seat > 0 {
                                (game.player.yaw, game.player.pitch) = (wy + 1.2, -0.5);
                            }
                            if foto == "tras" && role == "anfitriao" && frame_no == 476 {
                                (game.player.yaw, game.player.pitch) = (wy + std::f64::consts::PI, -0.45);
                            }
                        }
                        if foto == "paraquedas" && game.ex.chute && pilot_since > 0 {
                            game.player.pitch = 1.1;
                            chute_frames += 1;
                            if chute_frames == 12 {
                                game.screenshot = true;
                            }
                        }
                        if let Some(i) = whale(&game) {
                            let m = &game.mobs[i];
                            let p = [m.body.x, m.body.y, m.body.z];
                            // velocidade de um quadro para o outro (blocos por segundo)
                            if let Some(o) = last_whale {
                                let step = ((p[0] - o[0]).powi(2) + (p[1] - o[1]).powi(2) + (p[2] - o[2]).powi(2)).sqrt();
                                steps.push(step / dt.max(1e-4));
                            }
                            last_whale = Some(p);
                        }
                        if frame_no % 30 == 0 {
                            let w = whale(&game).map(|i| { let m = &game.mobs[i]; format!("{:.1} {:.1} {:.1} lugares {:?}", m.body.x, m.body.y, m.body.z, m.seated) });
                            let (avg, max, min) = if steps.is_empty() { (0.0, 0.0, 0.0) } else { (steps.iter().sum::<f64>() / steps.len() as f64, steps.iter().cloned().fold(0.0, f64::max), steps.iter().cloned().fold(f64::MAX, f64::min)) };
                            eprintln!("{role} quadro {frame_no}: jogador {:.1} {:.1} {:.1} chão {} paraquedas {} montado {:?} lugar {} vida {:.1} baleia {w:?} velocidade média {avg:.1} maior {max:.1} menor {min:.1}", game.player.x, game.player.y, game.player.z, game.player.on_ground, game.ex.chute, game.ex.mount, game.ex.seat, game.health);
                            steps.clear();
                        }
                    }
                    if std::env::var("TESTE_GUARDIAO").is_ok() {
                        // Cidade Esquecida e Guardião Cego: no quadro 40 conta a cidade e abre um baú, no 60 um som com
                        // 3 avisos já dados (o 4º chama o Guardião), depois sons a cada 60 quadros, um golpe no 700 e,
                        // no 900, o Guardião "cansa" de não ouvir nada e cava de volta
                        let (px, py, pz) = (game.player.x, game.player.y, game.player.z);
                        let (bx, bz) = (px.floor() as i32, pz.floor() as i32);
                        if frame_no == 2 && std::env::var("FOTO_GUARDIAO").is_err() {
                            game.creative = false;
                        }
                        if frame_no == 40 {
                            let mut n = std::collections::HashMap::new();
                            for x in bx - 24..=bx + 24 {
                                for z in bz - 24..=bz + 24 {
                                    for y in 10..30 {
                                        *n.entry(game.get(x, y, z)).or_insert(0) += 1;
                                    }
                                }
                            }
                            let c = |b: block::Block| n.get(&b).copied().unwrap_or(0);
                            eprintln!("cidade: tijolos {} ladrilhos {} basalto {} baús {} gritadores {} sensores {} lodo {}", c(city::BRICKS), c(city::TILES), c(city::BASALT), c(block::CHEST), c(abyss::SHRIEKER), c(abyss::SENSOR), c(abyss::SCULK));
                            if let Ok(v) = std::env::var("BAU") {
                                let p: Vec<i32> = v.split(',').filter_map(|t| t.parse().ok()).collect();
                                let k = game.chest_for(p[0], p[1], p[2]);
                                let items: Vec<String> = game.chests[&k].iter().filter(|s| !s.empty()).map(|s| format!("{}x{}", s.count, items::name(s.id))).collect();
                                eprintln!("baú {v}: {items:?}");
                            }
                        }
                        if std::env::var("FOTO_GUARDIAO").is_ok() {
                            // foto: o Guardião parado 7 blocos à frente, na avenida
                            if frame_no == 30 {
                                let f = game.forward();
                                if let Some(i) = game.add_mob(mob::GUARDIAN, px + f[0] as f64 * 7.0, py, pz + f[2] as f64 * 7.0) {
                                    game.mobs[i].yaw = (-(f[0] as f64)).atan2(-(f[2] as f64));
                                    game.mobs[i].quiet = -1000.0;
                                }
                            }
                            let f = game.forward();
                            for m in game.mobs.iter_mut().filter(|m| m.t == mob::GUARDIAN) {
                                m.listen = None;
                                (m.body.vx, m.body.vz) = (0.0, 0.0);
                                m.yaw = (-(f[0] as f64)).atan2(-(f[2] as f64));
                            }
                            if frame_no == 30 {
                                // tochas no chão em volta, para a cidade aparecer na foto
                                for k in 0..14 {
                                    let a = k as f64 / 14.0 * std::f64::consts::TAU;
                                    for r in [5.0, 11.0] {
                                        let (x, z) = ((px + a.cos() * r).floor() as i32, (pz + a.sin() * r).floor() as i32);
                                        if game.get(x, city::FLOOR, z) == block::AIR && block::solid(game.get(x, city::FLOOR - 1, z)) {
                                            game.set(x, city::FLOOR, z, block::TORCH, 0);
                                        }
                                    }
                                }
                            }
                            game.creative = true;
                        } else if frame_no == 60 {
                            game.ex.abyss.warnings.insert(game.player_name.clone(), (3, 30.0));
                            game.vibrate([px, py, pz], true);
                        }
                        if frame_no == 175 {
                            // longe e no alto de um pilar (ele não alcança): tem que usar o estrondo
                            let (x, z) = (bx + 11, bz);
                            for y in 13..17 {
                                game.set(x, y, z, block::STONE, 0);
                            }
                            (game.player.x, game.player.y, game.player.z) = (x as f64 + 0.5, 17.0, z as f64 + 0.5);
                            game.player.vy = 0.0;
                        }
                        if frame_no > 175 && frame_no < 700 && frame_no % 45 == 0 {
                            game.vibrate([px, py, pz], true);
                        }
                        if frame_no > 330 && game.health < 20.0 {
                            game.health = 20.0; // daqui em diante o teste é do Guardião, não do jogador
                        }
                        if frame_no == 700 {
                            if let Some(i) = game.mobs.iter().position(|m| m.t == mob::GUARDIAN) {
                                game.mobs[i].hurt = 0.0;
                                let hp = game.mobs[i].health;
                                game.damage_mob(i, 20.0, [1.0, 0.0]);
                                eprintln!("golpe no Guardião: vida {hp:.0} -> {:.0}, ouviu em {:?}", game.mobs[i].health, game.mobs[i].listen);
                            }
                        }
                        if frame_no == 900 {
                            for m in game.mobs.iter_mut().filter(|m| m.t == mob::GUARDIAN) {
                                m.quiet = mob::LEAVE;
                            }
                        }
                        if frame_no % 30 == 0 && frame_no >= 60 {
                            let g: Vec<String> = game.mobs.iter().filter(|m| m.t == mob::GUARDIAN).map(|m| format!("em {:.1} {:.1} {:.1} saindo {:.1} cavando {:.1} estrondo {:.1} ouviu {:?}", m.body.x, m.body.y, m.body.z, m.emerge, m.dig, m.boom, m.listen.map(|l| [l[0].round(), l[2].round()]))).collect();
                            eprintln!("quadro {frame_no}: vida {:.1} avisos {:?} guardião {g:?}", game.health, game.ex.abyss.warnings.get(&game.player_name));
                        }
                    }
                    if std::env::var("TESTE_ABISMO").is_ok() {
                        // Abismo: no quadro 60 um passo perto dos sensores (acendem, o gritador grita, aviso 1 e
                        // escuridão), no 140 outro (calma de 10 s: sem aviso), no 200 um zumbi morre em cima do lodo
                        let (px, py, pz) = (game.player.x, game.player.y, game.player.z);
                        let (bx, by, bz) = (px.floor() as i32, py.floor() as i32, pz.floor() as i32);
                        let around = |game: &Game, b: block::Block| {
                            let mut v = Vec::new();
                            for x in bx - 10..=bx + 10 {
                                for z in bz - 10..=bz + 10 {
                                    for y in by - 6..=by + 6 {
                                        if game.get(x, y, z) == b {
                                            v.push([x, y, z]);
                                        }
                                    }
                                }
                            }
                            v
                        };
                        if frame_no == 2 {
                            game.creative = false;
                        }
                        if frame_no == 30 {
                            let top = (1..by + 1).rev().find(|&y| block::solid(game.get(bx, y, bz))).unwrap_or(by);
                            game.player.y = top as f64 + 1.0;
                            game.player.vy = 0.0;
                        }
                        if frame_no == 40 {
                            let sensors = around(&game, abyss::SENSOR);
                            eprintln!("abismo: lodo {} sensores {} gritadores {:?}", around(&game, abyss::SCULK).len(), sensors.len(), around(&game, abyss::SHRIEKER));
                            // pó de energia e uma lâmpada de cobre do lado do sensor mais perto
                            let ok = |s: &&[i32; 3]| (((s[0] - bx).pow(2) + (s[1] - by).pow(2) + (s[2] - bz).pow(2)) as f64).sqrt() < 7.0 && game.get(s[0] + 1, s[1], s[2]) == block::AIR && game.get(s[0] + 2, s[1], s[2]) == block::AIR && block::solid(game.get(s[0] + 1, s[1] - 1, s[2]));
                            if let Some(s) = sensors.iter().find(ok) {
                                game.set(s[0] + 1, s[1], s[2], energy::DUST, 0);
                                game.set(s[0] + 2, s[1], s[2], copper::LAMP[0], 0);
                                eprintln!("  pó em {:?}", [s[0] + 1, s[1], s[2]]);
                            }
                        }
                        if frame_no == 60 || frame_no == 140 {
                            game.vibrate([px, py, pz], true);
                        }
                        if frame_no == 62 || frame_no == 142 || frame_no == 100 {
                            let lit = around(&game, abyss::SENSOR_ON);
                            let dust = around(&game, energy::DUST_ON).len();
                            eprintln!("quadro {frame_no}: sensores acesos {} pó aceso {dust} avisos {:?} escuridão {:.1} lâmpadas acesas {}", lit.len(), game.ex.abyss.warnings, game.ex.abyss.darkness, around(&game, copper::LAMP_ON[0]).len());
                        }
                        if frame_no == 200 {
                            let before = around(&game, abyss::SCULK).len();
                            let xp = game.ex.xp;
                            match game.add_mob(mob::ZOMBIE, px, py, pz) {
                                Some(i) => {
                                    game.mobs[i].hurt = 0.0;
                                    game.damage_mob(i, 100.0, [0.0, 0.0]);
                                    let hp = game.mobs[i].health;
                                    let again = game.sculk_feed([px, py, pz], 5);
                                    eprintln!("  vida do zumbi {hp:.0}; o lodo bebe de novo? {again}");
                                }
                                None => eprintln!("  o zumbi não coube"),
                            }
                            eprintln!("zumbi morreu no lodo: lodo {before} -> {} xp {xp} -> {}", around(&game, abyss::SCULK).len(), game.ex.xp);
                        }
                    }
                    if showcase && std::env::var("VITRINE_ESCURO").is_ok() && frame_no == 60 {
                        game.abyss_warned(1); // a escuridão do aviso, para ver na foto
                    }
                    if showcase && std::env::var("VITRINE_ABISMO").is_ok() && frame_no == 90 {
                        let [px, py, pz] = *VITRINE_AT.get().unwrap_or(&[0, 0, 0]);
                        let count = |game: &Game| (px - 9..=px + 9).flat_map(|x| (pz - 2..=pz + 14).map(move |z| (x, z))).filter(|&(x, z)| game.get(x, py - 1, z) == abyss::SCULK).count();
                        let before = count(&game);
                        let drank = game.sculk_feed([px as f64 + 0.5, py as f64, pz as f64 + 4.5], 5);
                        eprintln!("vitrine do abismo: o lodo bebeu {drank}, lodo no chão {before} -> {}", count(&game));
                    }
                    if showcase && std::env::var("VITRINE_SACOLA").is_ok() && frame_no == 60 {
                        // abre a sacola da mão e guarda 50 pedregulhos, 30 tábuas (só cabem 14) e um pincel (não cabe)
                        game.inv.s[game.slot] = inventory::Stack::new(bundle::BUNDLE, 1, 0);
                        game.use_bundle();
                        let a = game.add_to_open(inventory::Stack::new(4, 50, 0));
                        let b = game.add_to_open(inventory::Stack::new(8, 30, 0));
                        let c = game.add_to_open(inventory::Stack::new(archaeology::BRUSH, 1, 0));
                        let k = bundle::bundle_key(game.inv.s[game.slot].wear);
                        eprintln!("sacola {k}: sobrou pedregulho {a}, tábuas {b}, pincel {c}; carga {}", bundle::load(&game.chests[&k]));
                    }
                    if showcase && std::env::var("VITRINE_ARQUEOLOGIA").is_ok() && frame_no >= 60 && frame_no % 5 == 0 && frame_no <= 140 {
                        // passa o pincel na areia antiga da frente (uma passada a cada 5 quadros)
                        let [px, py, pz] = *VITRINE_AT.get().unwrap_or(&[0, 0, 0]);
                        let b = game.get(px, py, pz + 2);
                        game.use_brush(b, px, py, pz + 2, [px, py, pz + 1]);
                        let finds: Vec<String> = game.drops.iter().map(|d| items::name(d.st.id)).collect();
                        eprintln!("pincel quadro {frame_no}: bloco {} achados {finds:?} desgaste {}", game.get(px, py, pz + 2), game.inv.s[game.slot].wear);
                    }
                    if showcase && std::env::var("VITRINE_AUTOMACAO").is_ok() && frame_no % 30 == 0 && frame_no >= 60 {
                        let [px, py, pz] = *VITRINE_AT.get().unwrap_or(&[0, 0, 0]);
                        if [150, 180, 240, 270, 330, 360].contains(&frame_no) {
                            let b = game.get(px - 2, py, pz + 4);
                            game.use_energy(b, px - 2, py, pz + 4);
                        }
                        let show = |g: &mut Game, x: i32, y: i32, n: usize| {
                            let k = g.chest_for(x, y, pz + 3);
                            g.chests[&k].iter().take(n).map(|s| if s.empty() { "-".to_string() } else { format!("{}x{}", s.id, s.count) }).collect::<Vec<_>>().join(" ")
                        };
                        let (a, h, c, d) = (show(&mut game, px - 3, py + 1, 3), show(&mut game, px - 3, py, 5), show(&mut game, px - 2, py, 9), show(&mut game, px - 1, py, 3));
                        eprintln!("automação quadro {frame_no}: baú [{a}] funil [{h}] bancada [{c}] saída [{d}]");
                    }
                    if showcase && std::env::var("VITRINE_ENERGIA").is_ok() && [60, 90, 150, 200, 260].contains(&frame_no) {
                        let [px, py, pz] = *VITRINE_AT.get().unwrap_or(&[0, 0, 0]);
                        let lever = [px - 6, py, pz + 3];
                        if frame_no == 90 || frame_no == 200 {
                            let b = game.get(lever[0], lever[1], lever[2]);
                            game.use_energy(b, lever[0], lever[1], lever[2]);
                        } else {
                            let lvl: Vec<u8> = (-5..=3).map(|x| if game.get(px + x, py, pz + 3) == energy::DUST_ON { game.rotation_at(px + x, py, pz + 3) } else { 0 }).collect();
                            let door = block::info(game.get(px - 2, py, pz + 6)).flag;
                            eprintln!("energia quadro {frame_no}: alavanca {} pó {lvl:?} lâmpada {} porta aberta {door} tocha {}", game.get(lever[0], lever[1], lever[2]), game.get(px + 4, py, pz + 3), game.get(px + 1, py + 1, pz + 2));
                        }
                    }
                    if showcase && frame_no % 120 == 0 && std::env::var("VITRINE_GOLEM").is_ok() {
                        let (px, py, pz) = (game.player.x.floor() as i32, game.player.y.floor() as i32, game.player.z.floor() as i32);
                        let _ = (px, py, pz);
                        let all: Vec<String> = game.chests.iter().filter(|(_, c)| c.iter().any(|s| !s.empty())).map(|(k, c)| format!("{k}: {}", c.iter().filter(|s| !s.empty()).map(|s| format!("{}x{}", s.id, s.count)).collect::<Vec<_>>().join(" "))).collect();
                        let (a, b) = (all.join(" | "), "");
                        let carry = game.mobs.iter().find(|m| m.t == mob::COPPER_GOLEM).map(|m| (m.carry.id, m.carry.count, m.body.x - game.player.x));
                        eprintln!("golem quadro {frame_no}: cobre [{a}] comum [{b}] carrega {carry:?}");
                    }
                    if showcase && frame_no == 30 {
                        // teste: vitrine dos blocos com modelo 3D na frente (+z) de quem olha para o yaw 0
                        let (px, py, pz) = (game.player.x.floor() as i32, game.player.y.floor() as i32, game.player.z.floor() as i32);
                        let y0 = py - 1;
                        for x in -7..=7 {
                            for z in 1..=8 {
                                for y in py..py + 6 {
                                    game.set(px + x, y, pz + z, block::AIR, 0);
                                }
                                game.set(px + x, y0, pz + z, block::STONE, 0);
                            }
                        }
                        let crops: [block::Block; 12] = [167, 168, 169, 219, 220, 221, 222, 223, 224, 225, 226, 227];
                        for (i, c) in crops.iter().enumerate() {
                            let x = px - 6 + i as i32;
                            game.set(x, y0, pz + 2, block::FARMLAND, 0);
                            game.set(x, y0 + 1, pz + 2, *c, 0);
                        }
                        let plants = [block::TORCH, block::TALL_GRASS, 26, 27, 163, 164, 242, block::SUGAR_CANE, block::TALL_GRASS, block::TORCH];
                        for (i, c) in plants.iter().enumerate() {
                            let x = px - 5 + i as i32 * 1;
                            game.set(x, y0, pz + 4, block::GRASS, 0);
                            game.set(x, y0 + 1, pz + 4, *c, 0);
                        }
                        if std::env::var("VITRINE_PLANTAS").is_ok() {
                            // plantas da fase 1 na fila da frente: grama seca, arbusto com vaga-lumes, flores
                            // silvestres, as duas mudas, bambu de 3 blocos e o cipó pendurado numa pedra
                            for (i, &c) in [263, 266, 267, 270, 271, 263, 267].iter().enumerate() {
                                let x = px - 4 + i as i32;
                                game.set(x, y0, pz + 2, block::GRASS, 0);
                                game.set(x, y0 + 1, pz + 2, c, 0);
                            }
                            for k in 1..=3 {
                                game.set(px + 4, y0 + k, pz + 2, block::BAMBOO, 0);
                            }
                            game.set(px + 5, y0 + 4, pz + 2, block::STONE, 0);
                            game.set(px + 5, y0 + 3, pz + 2, block::VINE, 0);
                            game.set(px + 5, y0 + 2, pz + 2, block::VINE, 0);
                        }
                        if std::env::var("VITRINE_SACOLA").is_ok() {
                            // estantes viradas para quem olha: uma cheia, uma com 3 livros, uma vazia
                            for (i, books) in [63u8, 0b10101, 0].iter().enumerate() {
                                game.set(px - 2 + i as i32 * 2, y0 + 1, pz + 3, bundle::SHELF, 2 | (books << 2));
                            }
                        }
                        if std::env::var("VITRINE_ARQUEOLOGIA").is_ok() {
                            // areia e cascalho antigos nos 4 estágios, os 6 vasos e uma areia antiga para o pincel;
                            // a armadura vestida com os 3 moldes (para ver no inventário)
                            let _ = VITRINE_AT.set([px, y0 + 1, pz]);
                            for s in 0..4 {
                                game.set(px - 6 + s, y0 + 1, pz + 4, archaeology::SAND + s as block::Block, 0);
                                game.set(px + 3 + s, y0 + 1, pz + 4, archaeology::GRAVEL + s as block::Block, 0);
                            }
                            for d in 0..6 {
                                game.set(px - 5 + d * 2, y0 + 1, pz + 6, archaeology::POT + d as block::Block, 0);
                            }
                            game.set(px, y0 + 1, pz + 2, archaeology::SAND, 0);
                            game.inv.s[game.slot] = inventory::Stack::new(archaeology::BRUSH, 1, 0);
                            let trimmed = |id: i32, tpl: i32, mat: i32| inventory::Stack::new(id, 1, (tpl << 4 | mat) << 16);
                            let pieces: Vec<i32> = (200..520).filter(|&id| items::info(id).map_or(false, |i| i.armor_piece >= 0 && items::name(id).ends_with("ferro"))).collect();
                            for (k, id) in pieces.iter().take(4).enumerate() {
                                let piece = items::info(*id).unwrap().armor_piece as usize;
                                game.inv.s[inventory::SIZE + piece] = trimmed(*id, [1, 2, 1, 2][k], [2, 6, 3, 4][k]);
                            }
                            game.inv.s[1] = trimmed(pieces[1], 3, 7);
                            if std::env::var("VITRINE_SOBREVIVENCIA").is_ok() {
                                game.creative = false; // para ver o boneco no inventário e o pincel gastar
                            }
                        }
                        if std::env::var("VITRINE_AUTOMACAO").is_ok() {
                            // baú com tábuas -> funil (bico para +x) -> bancada automática (molde 2x2 de tábuas, frente +x)
                            // -> baú; uma alavanca encostada na bancada dá os pulsos
                            let _ = VITRINE_AT.set([px, y0 + 1, pz]);
                            game.set(px - 3, y0 + 2, pz + 3, block::CHEST, 0);
                            let k = game.chest_for(px - 3, y0 + 2, pz + 3);
                            game.chests.get_mut(&k).unwrap()[0] = inventory::Stack::new(8, 12, 0);
                            game.set(px - 3, y0 + 1, pz + 3, automation::hopper_for(1, 0, 0), 0);
                            game.set(px - 2, y0 + 1, pz + 3, automation::CRAFTER, 3);
                            let k = game.chest_for(px - 2, y0 + 1, pz + 3);
                            for i in [0, 1, 3, 4] {
                                game.chests.get_mut(&k).unwrap()[i] = inventory::Stack::new(8, 1, 0);
                            }
                            game.set(px - 1, y0 + 1, pz + 3, block::CHEST, 0);
                            game.set(px - 2, y0 + 1, pz + 4, energy::LEVER, 0);
                        }
                        if std::env::var("VITRINE_ENERGIA").is_ok() {
                            // alavanca -> 9 pós -> lâmpada de cobre; ramo até uma porta de cobre; tocha num bloco ao lado do pó
                            let _ = VITRINE_AT.set([px, y0 + 1, pz]);
                            game.set(px - 6, y0 + 1, pz + 3, energy::LEVER, 0);
                            for x in -5..=3 {
                                game.set(px + x, y0 + 1, pz + 3, energy::DUST, 0);
                            }
                            game.set(px + 4, y0 + 1, pz + 3, copper::LAMP[0], 0);
                            game.set(px - 2, y0 + 1, pz + 4, energy::DUST, 0);
                            game.set(px - 2, y0 + 1, pz + 5, energy::DUST, 0);
                            game.set(px - 2, y0 + 1, pz + 6, block::variant(block::K_DOOR, copper::DOOR_MAT, 2, 0, 0), 0);
                            game.set(px - 2, y0 + 2, pz + 6, block::variant(block::K_DOOR, copper::DOOR_MAT, 2, 0, 1), 0);
                            game.set(px + 1, y0 + 1, pz + 2, block::STONE, 0);
                            game.set(px + 1, y0 + 2, pz + 2, energy::TORCH_ON, 0);
                        }
                        if std::env::var("VITRINE_BALEIA").is_ok() {
                            // baleia-nuvem com arreio no alto, um filhote e o filhote seco no chão
                            game.set(px + 2, y0 + 1, pz + 4, whale::CALF, 0);
                            if let Some(i) = game.add_mob(mob::WHALE, px as f64 + 3.5, (y0 + 4) as f64, pz as f64 + 4.5) {
                                game.mobs[i].harness = true;
                                game.mobs[i].yaw = 2.4;
                            }
                            if let Some(i) = game.add_mob(mob::WHALE, px as f64 - 3.5, (y0 + 1) as f64, pz as f64 + 5.5) {
                                game.mobs[i].set_baby(600.0);
                                game.mobs[i].yaw = -2.2;
                            }
                        }
                        if std::env::var("VITRINE_VENTO").is_ok() {
                            // os lançadores das armadilhas (de frente para quem olha), o redemoinho e o esqueleto do brejo
                            game.set(px + 1, y0 + 1, pz + 6, wind::ARROW_TRAP, 2);
                            game.set(px - 1, y0 + 1, pz + 6, wind::WIND_TRAP, 2);
                            game.add_mob(mob::BREEZE, px as f64 + 3.5, (y0 + 1) as f64, pz as f64 + 5.5);
                            game.add_mob(mob::BOGGED, px as f64 - 2.5, (y0 + 1) as f64, pz as f64 + 5.5);
                        }
                        if std::env::var("VITRINE_ABISMO").is_ok() {
                            // Abismo: chão de lodo-eco, um sensor apagado, um aceso e um gritador; atrás, ardósia
                            // para o lodo se espalhar quando o zumbi morrer (quadro 90)
                            for x in px - 4..=px + 4 {
                                for z in pz + 3..=pz + 8 {
                                    game.set(x, y0, z, if z >= pz + 6 { block::DEEPSLATE } else { abyss::SCULK }, 0);
                                }
                            }
                            game.set(px - 2, y0 + 1, pz + 4, abyss::SENSOR, 0);
                            game.set(px, y0 + 1, pz + 4, abyss::SENSOR_ON, 0);
                            game.set(px + 2, y0 + 1, pz + 4, abyss::SHRIEKER, abyss::NATURAL);
                            let _ = VITRINE_AT.set([px, y0 + 1, pz]);
                        }
                        if std::env::var("VITRINE_GOLEM").is_ok() {
                            // Golem de Cobre: baú de cobre com pedregulho e lingotes; o baú comum só tem pedregulho
                            game.set(px - 4, y0 + 1, pz + 3, block::COPPER_CHEST, 0);
                            game.set(px + 4, y0 + 1, pz + 3, block::CHEST, 0);
                            let k = game.chest_for(px - 4, y0 + 1, pz + 3);
                            game.chests.get_mut(&k).unwrap()[0] = inventory::Stack::new(4, 20, 0);
                            game.chests.get_mut(&k).unwrap()[1] = inventory::Stack::new(316, 5, 0);
                            let k = game.chest_for(px + 4, y0 + 1, pz + 3);
                            game.chests.get_mut(&k).unwrap()[5] = inventory::Stack::new(4, 1, 0);
                            game.set(px, y0 + 1, pz + 2, copper::BLOCK[0], 0);
                            game.set(px, y0 + 2, pz + 2, copper::PUMPKIN, 0);
                            game.try_copper_golem(px, y0 + 2, pz + 2);
                        }
                        if std::env::var("VITRINE_COBRE").is_ok() {
                            // cobre nos 4 estágios: bloco, cortado, grade, lâmpada acesa, escada e porta
                            for s in 0..4usize {
                                let x = px - 6 + s as i32 * 4;
                                game.set(x, y0 + 1, pz + 3, copper::BLOCK[s], 0);
                                game.set(x + 1, y0 + 1, pz + 3, copper::CUT[s], 0);
                                game.set(x + 2, y0 + 1, pz + 3, copper::GRATE[s], 0);
                                game.set(x, y0 + 2, pz + 3, copper::LAMP_ON[s], 0);
                                game.set(x + 2, y0 + 2, pz + 3, copper::LAMP[s], 0);
                                game.set(x + 1, y0 + 2, pz + 3, block::variant(block::K_STAIR, copper::CUT_MAT + s as u8, 2, 0, 0), 0);
                                game.set(x + 1, y0 + 1, pz + 5, block::variant(block::K_DOOR, copper::DOOR_MAT + s as u8, 2, 0, 0), 0);
                                game.set(x + 1, y0 + 2, pz + 5, block::variant(block::K_DOOR, copper::DOOR_MAT + s as u8, 2, 0, 1), 0);
                            }
                        }
                        if std::env::var("VITRINE_MADEIRAS").is_ok() {
                            // peças das madeiras novas: escada, laje, laje vertical e porta de cada uma
                            for (k, mat) in (6..10u8).enumerate() {
                                let x = px - 6 + k as i32 * 4;
                                game.set(x, y0 + 1, pz + 3, block::variant(block::K_STAIR, mat, 2, 0, 0), 0);
                                game.set(x + 1, y0 + 1, pz + 3, block::variant(block::K_SLAB, mat, 0, 0, 0), 0);
                                game.set(x + 2, y0 + 1, pz + 3, block::variant(block::K_VSLAB, mat, 0, 0, 0), 0);
                                game.set(x + 1, y0 + 1, pz + 5, block::variant(block::K_DOOR, mat - 4, 2, 0, 0), 0);
                                game.set(x + 1, y0 + 2, pz + 5, block::variant(block::K_DOOR, mat - 4, 2, 0, 1), 0);
                            }
                        }
                        for x in -7..=7 {
                            for y in 1..=4 {
                                game.set(px + x, y0 + y, pz + 7, block::STONE, 0);
                            }
                        }
                        for y in 1..=4 {
                            game.set(px - 4, y0 + y, pz + 6, block::LADDER, 0);
                            game.set(px - 3, y0 + y, pz + 6, block::LADDER, 0);
                        }
                        game.set(px - 1, y0 + 2, pz + 6, block::WALL_TORCH_BASE, 0);
                        game.set(px + 1, y0 + 2, pz + 6, block::WALL_TORCH_BASE, 0);
                        // escada de mão e tocha nas paredes de lado (as outras direções)
                        game.set(px + 4, y0 + 1, pz + 6, block::STONE, 0);
                        game.set(px + 3, y0 + 1, pz + 6, block::LADDER + 3, 0);
                        game.set(px + 4, y0 + 2, pz + 6, block::STONE, 0);
                        game.set(px + 3, y0 + 2, pz + 6, block::WALL_TORCH_BASE + 3, 0);
                        game.set(px + 6, y0 + 4, pz + 6, block::STONE, 0);
                        game.set(px + 6, y0 + 3, pz + 6, block::ICICLE, 0);
                        // VITRINE_MINERIOS=1: no lugar da parede, os minérios na ardósia (embaixo) e na pedra (em cima)
                        if std::env::var("VITRINE_MINERIOS").is_ok() {
                            for x in -7..=7 {
                                for y in 1..=4 {
                                    game.set(px + x, y0 + y, pz + 6, block::AIR, 0);
                                    game.set(px + x, y0 + y, pz + 7, if y <= 2 { block::DEEPSLATE } else { block::STONE }, 0);
                                }
                            }
                            for (i, &o) in textures::SLATE_ORES.iter().enumerate() {
                                game.set(px - 4 + i as i32, y0 + 2, pz + 7, o, 0);
                                game.set(px - 4 + i as i32, y0 + 3, pz + 7, o, 0);
                            }
                            // cristais: no chão (esquerda da tela), na parede e pendurados num bloco (direita)
                            let gems = [block::RUBY_ORE, block::SAPPHIRE_ORE, block::AMETHYST_ORE];
                            for (i, &c) in gems.iter().enumerate() {
                                game.set(px + 5 + i as i32 / 2, y0 + 1 + (i as i32 % 2) * 2, pz + 6, c, 0);
                                game.set(px - 5 - i as i32, y0 + 2, pz + 6, c, 0);
                            }
                            game.set(px - 7, y0 + 3, pz + 5, block::STONE, 0);
                            game.set(px - 7, y0 + 2, pz + 5, block::AMETHYST_ORE, 0);
                            game.set(px - 5, y0 + 1, pz + 4, block::RUBY_ORE, 0);
                        }
                        // VITRINE_CRISTAIS=1: 1, 2 e 3 cristais (da esquerda para a direita) de cada gema, no chão
                        if std::env::var("VITRINE_CRISTAIS").is_ok() {
                            for (g, &c) in [block::RUBY_ORE, block::SAPPHIRE_ORE, block::AMETHYST_ORE].iter().enumerate() {
                                for n in 0..3u8 {
                                    game.set(px + 1 - n as i32, y0 + 1, pz + 1 + g as i32, c, n);
                                }
                            }
                            // areia caindo em cima de um cristal: tem de se desfazer em item, sem apagar o cristal
                            game.set(px + 1, y0 + 4, pz + 1, block::SAND, 0);
                        }
                        game.player.yaw = 0.0;
                        game.player.y += 1.5;
                        game.player.z -= 1.5;
                        // VITRINE_CAM="dx dy dz pitch": câmera em outro lugar (para fotos de perto)
                        if let Ok(c) = std::env::var("VITRINE_CAM") {
                            let v: Vec<f64> = c.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                            if v.len() == 4 {
                                game.player.x += v[0];
                                game.player.y += v[1];
                                game.player.z += v[2];
                                game.player.pitch = v[3];
                            }
                        }
                    }
                    if zoo && frame_no == 100 {
                        // teste: um de cada criatura em duas filas na frente da câmera
                        let (fx, fz) = (game.player.yaw.sin(), game.player.yaw.cos());
                        let (rx, rz) = (-fz, fx);
                        // ZOO_TIPOS="31 32r 9a 0c1 33o2 ...": só esses (r enrolado, a com armadura, cN variante de clima, oN oxidação)
                        let picks: Vec<(usize, String)> = match std::env::var("ZOO_TIPOS") {
                            Ok(v) => v.split_whitespace().filter_map(|w| {
                                let n: String = w.chars().take_while(|c| c.is_ascii_digit()).collect();
                                Some((n.parse().ok()?, w[n.len()..].to_string()))
                            }).collect(),
                            Err(_) => (0..mob::TYPES).map(|t| (t, String::new())).collect(),
                        };
                        let per_row = if picks.len() <= 8 { picks.len() } else { 14 };
                        for (k, (t, flags)) in picks.into_iter().enumerate() {
                            if t >= mob::TYPES {
                                continue;
                            }
                            let (row, col) = ((k / per_row) as f64, (k % per_row) as f64 - (per_row as f64 - 1.0) / 2.0);
                            let (x, z) = (game.player.x + fx * (7.0 + row * 4.0) + rx * col * 2.2, game.player.z + fz * (7.0 + row * 4.0) + rz * col * 2.2);
                            let mut y = game.gen.build_top() - 1;
                            while y > 0 && !block::solid(game.get(x.floor() as i32, y, z.floor() as i32)) {
                                y -= 1;
                            }
                            let id = game.mob_id;
                            game.mob_id += 1;
                            let mut m = mob::Mob::new(t, x, y as f64 + 1.0, z, id, &mut game.rng);
                            m.yaw = game.player.yaw + std::f64::consts::PI;
                            if flags.contains('r') {
                                m.rolled = 1e9;
                            }
                            if let Some(c) = flags.split('o').nth(1).and_then(|c| c.get(..1)).and_then(|c| c.parse().ok()) {
                                m.copper = c; // Golem de Cobre: estágio de oxidação
                            }
                            if flags.contains('a') {
                                (m.tamed, m.armor) = (true, mob::WOLF_ARMOR_HP);
                            }
                            if let Some(c) = flags.split('c').nth(1).and_then(|c| c.get(..1)).and_then(|c| c.parse().ok()) {
                                m.climate = c;
                            }
                            game.mobs.push(m);
                        }
                    }
                    if let Some((f, t)) = &say {
                        if *f == frame_no {
                            game.open_chat();
                            game.chat_key(KeyCode::KeyA, Some(t));
                            game.chat_key(KeyCode::Enter, None);
                        }
                    }
                    if clear_test.map_or(false, |f| frame_no == f || frame_no == f + 30) {
                        let size = window.inner_size();
                        let (fw, fh) = (size.width as f32, size.height as f32);
                        if let Some(c) = game.clear_rect(fw, fh) {
                            game.inv_click(fw, fh, c[0] + c[2] / 2.0, c[1] + c[3] / 2.0, false, false);
                        }
                    }
                    if wear_test.map_or(false, |f| frame_no == f + 100) && game.screen == Screen::Inventory {
                        game.close_inventory(); // e depois fecha, para ver a mão
                    }
                    if wear_test == Some(frame_no) {
                        let size = window.inner_size();
                        let (fw, fh) = (size.width as f32, size.height as f32);
                        let (_, slots, sz) = game.inv_layout(fw, fh);
                        for i in 0..9 {
                            if let Some(&(_, x, y)) = slots.iter().find(|q| q.0 == screens::SlotRef::Inv(i)) {
                                game.inv_click(fw, fh, x + sz / 2.0, y + sz / 2.0, false, true);
                            }
                        }
                    }
                    if delete_test.map_or(false, |f| frame_no == f || frame_no == f + 60) {
                        game.delete_selected();
                    }
                    if let Some((f, p)) = &say_photo {
                        if *f == frame_no {
                            game.send_photo(PathBuf::from(p));
                        }
                    }
                    if hold_left == Some(frame_no) {
                        game.l_held = true; // teste: segura o botão esquerdo a partir daqui
                    }
                    if release_left == Some(frame_no) {
                        game.l_held = false;
                    }
                    for &(f, n) in &swaps {
                        if f == frame_no {
                            game.slot = n;
                        }
                    }
                    for &(f, b) in &clicks {
                        if f == frame_no {
                            if b == 'e' { game.l_pending = true } else { game.r_pending = true }
                        }
                    }
                    if auto_shot == Some(frame_no) {
                        game.screenshot = true;
                    }
                    unsafe { game.render(&mut g, size.width.max(1), size.height.max(1)) };
                    perf::mark(Some(&g.gl), "tela");
                    gl_surface.swap_buffers(&gl_ctx).unwrap();
                    perf::mark(None, "troca");
                    if perf::on() {
                        let quads: u64 = game.meshes.values().map(|m| m.quads as u64).sum();
                        perf::frame_end(&format!("{} pedaços na placa, {} mil faces, {} pedaços carregados, {} bichos", game.meshes.len(), quads / 1000, game.chunks.len(), game.mobs.len()));
                    }
                    game.frames += 1;
                    if game.fps_time.elapsed().as_secs_f64() >= 1.0 {
                        game.fps = game.frames;
                        game.frames = 0;
                        game.fps_time = Instant::now();
                        window.set_title(&game.title());
                        if auto_shot.is_some() {
                            println!("{} · chão: {} · mira: {:?} ({}) · flechas: {} · bichos: {} · vida: {:.1} · monstros: {} (mais perto {:.0})", game.title(), game.player.on_ground, game.aim.map(|h| h.b), game.aim.map_or(0, |h| game.get(h.b[0], h.b[1], h.b[2])), game.arrows.len(), game.mobs.len(), game.health, game.mobs.iter().filter(|m| m.hostile()).count(), game.mobs.iter().filter(|m| m.hostile()).map(|m| ((m.body.x - game.player.x).powi(2) + (m.body.z - game.player.z).powi(2)).sqrt()).fold(999.0f64, f64::min));
                        }
                    }
                    if auto_shot.map_or(false, |n| frame_no > n) {
                        game.save_all();
                        game.close_net("O anfitrião fechou o jogo");
                        elwt.exit();
                    }
                }
                _ => {}
            },
            Event::DeviceEvent { event: DeviceEvent::MouseMotion { delta }, .. } => {
                if game.grabbed {
                    let s = game.settings.sensitivity;
                    game.player.yaw -= delta.0 * s; // mouse para a direita gira para a direita
                    game.player.pitch = (game.player.pitch - delta.1 * s).clamp(-1.55, 1.55);
                }
            }
            Event::AboutToWait => {
                if game.release_mouse {
                    game.release_mouse = false;
                    game.grabbed = false;
                    game.l_held = false;
                    game.r_held = false;
                    let _ = window.set_cursor_grab(CursorGrabMode::None);
                    window.set_cursor_visible(true);
                }
                if game.grab_mouse {
                    game.grab_mouse = false;
                    game.grabbed = true;
                    let _ = window.set_cursor_grab(CursorGrabMode::Confined).or_else(|_| window.set_cursor_grab(CursorGrabMode::Locked));
                    window.set_cursor_visible(false);
                }
                window.request_redraw();
            }
            _ => {}
            }
            match menu_action {
                Some(menu::Action::Open(dir)) => {
                    let settings = game.settings.clone();
                    unsafe { game.free_gpu(&g) };
                    g.shadow.dirty = true;
                    game = load_game(save::read_world(&dir), None, settings, false);
                    game.save_all(); // marca como jogado agora (e guarda o ponto de nascimento de um mundo novo)
                    game.grab_mouse = true;
                }
                Some(menu::Action::Quit) => elwt.exit(),
                _ => {}
            }
        })
        .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_desenha_o_que_esta_na_frente_da_camera() {
        // câmera na origem olhando para -z (a matriz de vista é a identidade)
        let vp = perspective(1.0, 1.0, 0.05, 200.0);
        let p = frustum_planes(&vp);
        assert!(box_in_frustum(&p, [-8.0, -8.0, -40.0], [8.0, 8.0, -24.0]), "bem na frente");
        assert!(!box_in_frustum(&p, [-8.0, -8.0, 24.0], [8.0, 8.0, 40.0]), "atrás");
        assert!(!box_in_frustum(&p, [100.0, -8.0, -20.0], [116.0, 8.0, -4.0]), "muito para o lado");
        assert!(!box_in_frustum(&p, [-8.0, -8.0, -400.0], [8.0, 8.0, -300.0]), "longe demais");
        assert!(box_in_frustum(&p, [-500.0, -8.0, -30.0], [500.0, 8.0, -20.0]), "caixa larga que atravessa a visão");
    }
}
