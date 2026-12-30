//! Medidor do tempo de cada quadro (para achar o que deixa o jogo lento). Ligue com `PERFIL=1`: a cada segundo
//! mostra no terminal quantos milissegundos cada parte gastou, em média por quadro. Com ele ligado, cada marca
//! espera a placa de vídeo terminar (`finish`), para o tempo da placa entrar na parte certa (o jogo fica um pouco
//! mais lento só por estar medindo).
use glow::HasContext;
use std::cell::RefCell;
use std::time::Instant;

struct Prof {
    last: Instant,
    since: Instant,
    frames: u32,
    parts: Vec<(&'static str, f64)>,
}

thread_local! {
    static P: RefCell<Option<Prof>> = RefCell::new(std::env::var("PERFIL").ok().map(|_| Prof { last: Instant::now(), since: Instant::now(), frames: 0, parts: Vec::new() }));
}

pub fn on() -> bool {
    P.with(|p| p.borrow().is_some())
}

/// Fecha a parte `name`: o tempo desde a marca anterior vai para ela.
pub fn mark(gl: Option<&glow::Context>, name: &'static str) {
    P.with(|p| {
        let mut p = p.borrow_mut();
        let Some(p) = p.as_mut() else { return };
        if let Some(gl) = gl {
            unsafe { gl.finish() };
        }
        let now = Instant::now();
        let ms = (now - p.last).as_secs_f64() * 1000.0;
        p.last = now;
        match p.parts.iter_mut().find(|q| q.0 == name) {
            Some(q) => q.1 += ms,
            None => p.parts.push((name, ms)),
        }
    });
}

/// Fim do quadro: a cada segundo escreve a média de cada parte.
pub fn frame_end(extra: &str) {
    P.with(|p| {
        let mut p = p.borrow_mut();
        let Some(p) = p.as_mut() else { return };
        p.frames += 1;
        if p.since.elapsed().as_secs_f64() >= 1.0 {
            let n = p.frames as f64;
            let total: f64 = p.parts.iter().map(|q| q.1).sum::<f64>() / n;
            let list: Vec<String> = p.parts.iter().map(|(k, v)| format!("{k} {:.1}", v / n)).collect();
            println!("perfil: {} quadros, {:.1} ms/quadro · {} · {}", p.frames, total, list.join(" · "), extra);
            p.parts.clear();
            p.frames = 0;
            p.since = Instant::now();
        }
    });
}
