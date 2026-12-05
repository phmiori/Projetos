//! Lê e grava os mundos no formato do jogo Java (pasta worlds/<mundo>/meta.properties e chunks/).
//! Só as chaves que esta versão conhece são trocadas; o resto do arquivo fica como o Java deixou.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct WorldInfo {
    pub dir: PathBuf,
    pub name: String,
    pub seed: i32,
    pub biome_scale: f64,
    /// blocos a mais embaixo da terra ("alturaExtra"): 0 nos mundos clássicos
    pub lift: i32,
    /// gerado com a atualização das vilas ("geracao=2")
    pub modern: bool,
    /// gerado com a Grande Atualização ("geracao=3"): biomas novos
    pub climate: bool,
    pub xp: i32,
    pub weather: String,
    pub villages: Vec<String>,
    pub boats: Vec<String>,
    pub player: Option<[f64; 5]>, // x, y, z, yaw, pitch
    pub last_played: i64,
    /// quando o mundo foi criado (ms desde 1970; 0 se não souber)
    pub created: i64,
    pub creative: bool,
    pub flying: bool,
    /// hora do dia em segundos (0 = nascer do sol; o dia inteiro dura DAY_LENGTH)
    pub time: f64,
    pub day: i32,
    /// o inventário salvo (texto "id:qtd:desgaste,..." do Java)
    pub inventory: String,
    pub health: f64,
    pub food: f64,
    /// onde o jogador renasce
    pub spawn: Option<[f64; 3]>,
    /// baús e fornalhas: "x,y,z" -> conteúdo (o texto do Java)
    pub chests: Vec<(String, String)>,
    pub furnaces: Vec<(String, String)>,
    /// criaturas ("criatura.N") e lobos domesticados ("lobo.N"), no texto do Java
    pub mobs: Vec<String>,
    pub wolves: Vec<String>,
    /// nome do personagem (o dono dos lobos)
    pub player_name: String,
    /// pele, cabelo, camisa e calça do personagem (índices do Persona.java)
    pub persona: [usize; 4],
    /// amigos da LAN: estado salvo de cada um ("lan.<nome>")
    pub lan_players: HashMap<String, String>,
    /// geradores de desafio descansando ("gerador.x,y,z") e cofres já abertos ("cofre.x,y,z")
    pub spawners: Vec<(String, String)>,
    pub vaults: Vec<(String, String)>,
}

/// Duração de um dia inteiro (dia e noite), em segundos: 48 minutos, como no Java.
pub const DAY_LENGTH: f64 = 2880.0;

/// Lê um arquivo .properties do Java (chave=valor, com escapes \uXXXX).
pub fn read_properties(path: &Path) -> Option<HashMap<String, String>> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        let mut key = String::new();
        let mut value = String::new();
        let mut in_value = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            let ch = if c == '\\' {
                match chars.next() {
                    Some('u') => {
                        let hex: String = (0..4).filter_map(|_| chars.next()).collect();
                        u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or('?')
                    }
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some(o) => o,
                    None => break,
                }
            } else if !in_value && (c == '=' || c == ':') {
                in_value = true;
                continue;
            } else {
                c
            };
            if in_value { value.push(ch) } else { key.push(ch) }
        }
        map.insert(key.trim().to_string(), value);
    }
    Some(map)
}

pub fn read_world(dir: &Path) -> Option<WorldInfo> {
    let p = read_properties(&dir.join("meta.properties"))?;
    let num = |k: &str| p.get(k).and_then(|v| v.trim().parse::<f64>().ok());
    let player = match (num("jogador.x"), num("jogador.y"), num("jogador.z")) {
        (Some(x), Some(y), Some(z)) => Some([x, y, z, num("jogador.yaw").unwrap_or(0.0), num("jogador.pitch").unwrap_or(0.0)]),
        _ => None,
    };
    Some(WorldInfo {
        dir: dir.to_path_buf(),
        name: p.get("nome").cloned().unwrap_or_else(|| dir.file_name().unwrap_or_default().to_string_lossy().into()),
        seed: p.get("semente").and_then(|v| v.trim().parse().ok()).unwrap_or(0),
        biome_scale: num("tamanhoBiomas").unwrap_or(1.0),
        lift: if num("alturaExtra").unwrap_or(0.0) > 0.0 { crate::world::DEEP } else { 0 },
        modern: num("geracao").unwrap_or(0.0) >= 2.0,
        climate: num("geracao").unwrap_or(0.0) >= 3.0,
        xp: num("jogador.xp").unwrap_or(0.0) as i32,
        weather: p.get("clima").cloned().unwrap_or_default(),
        villages: p.iter().filter(|(k, _)| k.starts_with("vila.")).map(|(_, v)| v.clone()).collect(),
        boats: p.iter().filter(|(k, _)| k.starts_with("barco.")).map(|(_, v)| v.clone()).collect(),
        player,
        created: p.get("criado").and_then(|v| v.trim().parse().ok()).unwrap_or(0),
        last_played: p.get("ultimoJogo").and_then(|v| v.trim().parse().ok()).unwrap_or(0),
        creative: p.get("modo").map_or(false, |m| m.trim() == "criativo"),
        flying: p.get("jogador.voando").map_or(false, |v| v.trim() == "true"),
        time: {
            // como no Java: se o dia mudou de duração desde que o mundo foi salvo, mantém a hora do dia
            let saved_day = num("diaDuracao").unwrap_or(720.0);
            let t = num("hora").unwrap_or(DAY_LENGTH * 0.3);
            if saved_day > 0.0 { t / saved_day * DAY_LENGTH } else { t }
        },
        day: p.get("dia").and_then(|v| v.trim().parse().ok()).unwrap_or(1),
        inventory: p.get("inventario").cloned().unwrap_or_default(),
        health: num("jogador.vida").unwrap_or(20.0),
        food: num("jogador.fome").unwrap_or(20.0),
        mobs: p.iter().filter(|(k, _)| k.starts_with("criatura.")).map(|(_, v)| v.clone()).collect(),
        wolves: p.iter().filter(|(k, _)| k.starts_with("lobo.")).map(|(_, v)| v.clone()).collect(),
        player_name: p.get("personagem.nome").cloned().unwrap_or_default(),
        persona: ["personagem.pele", "personagem.cabelo", "personagem.camisa", "personagem.calca"]
            .map(|k| p.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(0)),
        lan_players: p.iter().filter_map(|(k, v)| k.strip_prefix("lan.").map(|k| (k.to_string(), v.clone()))).collect(),
        chests: p.iter().filter_map(|(k, v)| k.strip_prefix("bau.").map(|k| (k.to_string(), v.clone()))).collect(),
        furnaces: p.iter().filter_map(|(k, v)| k.strip_prefix("fornalha.").map(|k| (k.to_string(), v.clone()))).collect(),
        spawners: p.iter().filter_map(|(k, v)| k.strip_prefix("gerador.").map(|k| (k.to_string(), v.clone()))).collect(),
        vaults: p.iter().filter_map(|(k, v)| k.strip_prefix("cofre.").map(|k| (k.to_string(), v.clone()))).collect(),
        spawn: match (num("spawn.x"), num("spawn.y"), num("spawn.z")) {
            (Some(x), Some(y), Some(z)) => Some([x, y, z]),
            _ => None,
        },
    })
}

/// O mundo jogado por último na pasta worlds (o mesmo que o Java mostra primeiro).
pub fn latest_world(worlds: &Path) -> Option<WorldInfo> {
    let mut best: Option<WorldInfo> = None;
    for e in std::fs::read_dir(worlds).ok()?.flatten() {
        if let Some(w) = read_world(&e.path()) {
            if best.as_ref().map_or(true, |b| w.last_played > b.last_played) {
                best = Some(w);
            }
        }
    }
    best
}

/// Um pedaço salvo (pedaços que nunca foram mexidos não têm arquivo: o gerador refaz igualzinho).
pub fn read_chunk(dir: &Path, cx: i32, cz: i32) -> Option<Vec<u8>> {
    std::fs::read(dir.join("chunks").join(format!("{cx}_{cz}.dat"))).ok()
}

/// As configurações do jogo Java (settings.properties): a versão Rust usa as mesmas.
#[derive(Clone)]
pub struct Settings {
    pub view_dist: i32,
    pub fov: f32,
    pub sensitivity: f64,
    pub ao: bool,
    pub reflections: bool,
    pub vsync: bool,
    pub shadows: bool,
    /// sensibilidade do mouse como o Java guarda (1..20)
    pub sens_level: i32,
    /// 0..1 (o Java guarda 0..10)
    pub volume: f32,
}

pub fn read_settings() -> Settings {
    let p = read_properties(Path::new("settings.properties")).unwrap_or_default();
    let int = |k: &str, d: i32, lo: i32, hi: i32| p.get(k).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(d).clamp(lo, hi);
    let flag = |k: &str| p.get(k).map_or(true, |v| v.trim() != "false");
    Settings {
        view_dist: int("distancia", 96, 32, 384),
        fov: int("fov", 70, 50, 110) as f32,
        sensitivity: int("sensibilidade", 5, 1, 20) as f64 * 0.00044,
        ao: flag("oclusao"),
        reflections: flag("reflexos"),
        vsync: flag("vsync"),
        shadows: flag("sombras"),
        sens_level: int("sensibilidade", 5, 1, 20),
        volume: int("volume", 8, 0, 10) as f32 / 10.0,
    }
}

/// Muda só algumas chaves do meta.properties do mundo, deixando todo o resto (baús, fornalhas, bichos...) como está.
/// `groups`: prefixos (como "bau.") cujas linhas são todas trocadas pelas dadas (chave sem o prefixo, valor).
pub fn update_meta(dir: &Path, values: &[(&str, String)], groups: &[(&str, Vec<(String, String)>)]) -> std::io::Result<()> {
    let path = dir.join("meta.properties");
    let text = std::fs::read_to_string(&path)?;
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    for (prefix, entries) in groups {
        lines.retain(|l| !l.starts_with(prefix));
        for (k, v) in entries {
            lines.push(format!("{prefix}{k}={v}"));
        }
    }
    for (k, v) in values {
        let prefix = format!("{k}=");
        let line = format!("{k}={v}");
        match lines.iter().position(|l| l.starts_with(&prefix)) {
            Some(i) => lines[i] = line,
            None => lines.push(line),
        }
    }
    let tmp = dir.join("meta.properties.tmp");
    std::fs::write(&tmp, lines.join("\n") + "\n")?;
    std::fs::rename(&tmp, &path)
}
