//! Os outros jogadores da LAN (Remote.writeModel do Java): o boneco com as cores do personagem, andando,
//! dando golpes e com o item na mão, e o nome em cima da cabeça.

use crate::hand::{apply, mul, rot_x, rot_y, scale, translate, Tf, SHIRT, SKIN};
use crate::net::Remote;
use crate::ui::{rgba, Ui};
use crate::Game;

const HAIR: [u32; 8] = [0x2B1B10, 0x6B4226, 0xE6C15A, 0xA0401E, 0xB0B0B0, 0x3060C0, 0xE070B0, 0x30A060];
const PANTS: [u32; 7] = [0x34495E, 0x2C3E8F, 0x6B4F2A, 0x222222, 0x777777, 0x3E5E2E, 0x8B1E3F];
/// Um "pixel" do boneco: o corpo tem 32 de altura, como uma figura de 1,8 bloco.
const P: f32 = 1.8 / 32.0;
const SHADE: [f32; 6] = [0.8, 0.8, 1.0, 0.55, 0.9, 0.65];

fn darker(c: u32, f: f32) -> u32 {
    let ch = |s: u32| (((c >> s) & 255) as f32 * f).min(255.0) as u32;
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

fn rgb(c: u32, l: f32) -> [f32; 4] {
    [((c >> 16) & 255) as f32 / 255.0 * l, ((c >> 8) & 255) as f32 / 255.0 * l, (c & 255) as f32 / 255.0 * l, 1.0]
}

/// Para onde vão as faces do boneco: o lote do mundo (outros jogadores) ou a lista do boneco do inventário.
pub type Sink<'a> = dyn FnMut([[f32; 3]; 4], [f32; 4]) + 'a;

fn bx(out: &mut Sink, t: &Tf, lo: [f32; 3], hi: [f32; 3], color: u32, light: f32) {
    let c = |i: usize| apply(t, [if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }]);
    let faces = [[1, 3, 7, 5], [0, 4, 6, 2], [2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [0, 2, 3, 1]];
    for (f, q) in faces.iter().enumerate() {
        out([c(q[0]), c(q[1]), c(q[2]), c(q[3])], rgb(color, SHADE[f] * light));
    }
}

fn limb(base: &Tf, px: f32, py: f32, angle: f32) -> Tf {
    mul(&mul(base, &translate(px, py, 0.0)), &rot_x(angle))
}

/// Posição dos membros e da cabeça (ângulos em radianos).
#[derive(Default, Clone, Copy)]
pub struct Pose {
    pub leg: f32,
    pub right_arm: f32,
    pub left_arm: f32,
    /// para cima é positivo
    pub head_pitch: f32,
    /// para a esquerda do boneco (direita de quem olha de frente) é positivo
    pub head_yaw: f32,
}

/// Cor de cada material de armadura (couro, ferro, diamante), pelo nome da peça. `v` é o id da peça com o enfeite
/// nos bits altos (como no desgaste): o molde de pintura troca a cor toda.
fn armor_color(v: i32) -> Option<u32> {
    let id = v & 0xFFFF;
    if id <= 0 {
        return None;
    }
    match crate::archaeology::trim(v & !0xFFFF) {
        Some((3, c)) => Some(c),
        _ => Some(crate::items::armor_color(&crate::items::name(id))),
    }
}

/// Cor dos enfeites de faixa (1) e de detalhes (2) da peça.
fn armor_trim(v: i32, kind: u8) -> Option<u32> {
    crate::archaeology::trim(v & !0xFFFF).filter(|t| t.0 == kind).map(|t| t.1)
}

/// O corpo do personagem (Remote.writeModel do Java) em `base` (pés na origem, de frente para +z), com a armadura
/// vestida por cima (capacete, peitoral, calças e botas: ids dos itens, 0 = nada). Devolve o braço direito.
pub fn body(out: &mut Sink, base: &Tf, persona: [usize; 4], pose: &Pose, light: f32, armor: [i32; 4]) -> Tf {
    let [sk, hr, sh, pa] = persona;
    let (skin, hair, shirt, pants) = (SKIN[sk.min(5)], HAIR[hr.min(7)], SHIRT[sh.min(8)], PANTS[pa.min(6)]);
    let (skin_d, shirt_d, pants_d, hair_d) = (darker(skin, 0.82), darker(shirt, 0.78), darker(pants, 0.8), darker(hair, 0.8));
    let (shoe, white, iris, mouth) = (0x3A2A1C, 0xF4F4F4, 0x3B5BA8, darker(skin, 0.6));
    let [helmet, chest, legs, boots] = armor.map(armor_color);
    let [band_h, band_c, band_l, band_b] = armor.map(|v| armor_trim(v, 1));
    let [det_h, det_c, det_l, det_b] = armor.map(|v| armor_trim(v, 2));
    for side in [-1.0f32, 1.0] {
        let a = if side < 0.0 { pose.leg } else { -pose.leg };
        let t = limb(base, side * 2.0 * P, 12.0 * P, a);
        // o que a armadura cobre não é desenhado (no boneco do inventário não há profundidade para esconder)
        let (lo_y, hi_y) = (if boots.is_some() { -8.6 } else { -12.0 }, if legs.is_some() { -8.0 } else { 0.3 });
        if lo_y < hi_y {
            bx(out, &t, [-2.0 * P, lo_y * P, -2.0 * P], [2.0 * P, hi_y * P, 2.0 * P], if side < 0.0 { pants } else { pants_d }, light);
        }
        if boots.is_none() {
            bx(out, &t, [-2.05 * P, -12.0 * P, -2.3 * P], [2.05 * P, -10.0 * P, 2.05 * P], shoe, light);
        }
        if let Some(c) = legs {
            bx(out, &t, [-2.3 * P, -8.0 * P, -2.3 * P], [2.3 * P, 0.6 * P, 2.3 * P], if side < 0.0 { c } else { darker(c, 0.88) }, light);
        }
        if let Some(c) = boots {
            bx(out, &t, [-2.35 * P, -12.25 * P, -2.65 * P], [2.35 * P, -8.6 * P, 2.35 * P], darker(c, 0.92), light);
            if let Some(e) = band_b {
                bx(out, &t, [-2.45 * P, -9.6 * P, -2.75 * P], [2.45 * P, -8.6 * P, 2.45 * P], e, light);
            }
            if let Some(e) = det_b {
                bx(out, &t, [-2.45 * P, -12.35 * P, 2.0 * P], [2.45 * P, -11.0 * P, 2.6 * P], e, light); // biqueira
            }
        }
        if legs.is_some() {
            if let Some(e) = band_l {
                bx(out, &t, [-2.4 * P, -5.0 * P, -2.4 * P], [2.4 * P, -3.8 * P, 2.4 * P], e, light);
            }
            if let Some(e) = det_l {
                bx(out, &t, [-1.5 * P, -6.2 * P, 2.3 * P], [1.5 * P, -3.4 * P, 2.55 * P], e, light); // joelheira
            }
        }
    }
    if chest.is_none() {
        bx(out, base, [-4.0 * P, 12.0 * P, -2.0 * P], [4.0 * P, 24.0 * P, 2.0 * P], shirt, light);
        bx(out, base, [-4.05 * P, 12.0 * P, -2.05 * P], [4.05 * P, 13.2 * P, 2.05 * P], 0x3A2A20, light);
        bx(out, base, [-1.2 * P, 22.6 * P, 2.0 * P], [1.2 * P, 24.0 * P, 2.15 * P], skin_d, light);
        bx(out, base, [-4.05 * P, 23.3 * P, -2.05 * P], [4.05 * P, 24.05 * P, 2.05 * P], shirt_d, light);
    }
    if let (Some(c), None) = (legs, chest) {
        bx(out, base, [-4.4 * P, 11.4 * P, -2.4 * P], [4.4 * P, 13.6 * P, 2.4 * P], darker(c, 0.85), light); // cinto da calça
    }
    if let Some(c) = chest {
        bx(out, base, [-4.5 * P, 12.6 * P, -2.5 * P], [4.5 * P, 24.4 * P, 2.5 * P], c, light);
        bx(out, base, [-2.6 * P, 15.0 * P, 2.5 * P], [2.6 * P, 21.5 * P, 2.7 * P], det_c.unwrap_or(darker(c, 1.12)), light); // placa do peito
        if let Some(e) = band_c {
            bx(out, base, [-4.6 * P, 13.4 * P, -2.6 * P], [4.6 * P, 14.6 * P, 2.6 * P], e, light); // faixa na cintura
            bx(out, base, [-4.6 * P, 22.2 * P, -2.6 * P], [4.6 * P, 23.2 * P, 2.6 * P], e, light);
        }
    }
    let arm_r = limb(base, -6.0 * P, 22.0 * P, pose.right_arm);
    let arm_l = limb(base, 6.0 * P, 22.0 * P, pose.left_arm);
    for t in [&arm_r, &arm_l] {
        if chest.is_none() {
            bx(out, t, [-2.0 * P, -4.0 * P, -2.0 * P], [2.0 * P, 2.0 * P, 2.0 * P], shirt, light);
        }
        bx(out, t, [-1.9 * P, -10.0 * P, -1.9 * P], [1.9 * P, -4.0 * P, 1.9 * P], skin, light);
        bx(out, t, [-1.95 * P, -10.6 * P, -1.95 * P], [1.95 * P, -9.4 * P, 1.95 * P], skin_d, light);
        if let Some(c) = chest {
            bx(out, t, [-2.45 * P, -4.6 * P, -2.45 * P], [2.45 * P, 2.45 * P, 2.45 * P], det_c.unwrap_or(darker(c, 0.93)), light); // ombreira
        }
    }
    let head = mul(&mul(&mul(base, &translate(0.0, 24.0 * P, 0.0)), &rot_y(pose.head_yaw)), &rot_x(-pose.head_pitch * 0.8));
    bx(out, &head, [-4.0 * P, 0.0, -4.0 * P], [4.0 * P, 8.0 * P, 4.0 * P], skin, light);
    if helmet.is_none() {
        bx(out, &head, [-4.25 * P, 6.3 * P, -4.25 * P], [4.25 * P, 8.4 * P, 4.25 * P], hair, light);
        bx(out, &head, [-4.25 * P, 2.5 * P, -4.25 * P], [4.25 * P, 6.4 * P, -3.2 * P], hair_d, light);
        bx(out, &head, [-4.25 * P, 4.5 * P, -4.25 * P], [-3.4 * P, 6.4 * P, 2.5 * P], hair_d, light);
        bx(out, &head, [3.4 * P, 4.5 * P, -4.25 * P], [4.25 * P, 6.4 * P, 2.5 * P], hair_d, light);
        bx(out, &head, [-4.25 * P, 5.6 * P, 3.6 * P], [1.5 * P, 6.4 * P, 4.25 * P], hair, light);
    }
    let (f, f2) = (4.0 * P, 4.12 * P);
    for side in [-1.0f32, 1.0] {
        let ex = side * 2.0 * P;
        bx(out, &head, [ex - 1.1 * P, 3.4 * P, f], [ex + 1.1 * P, 4.5 * P, f2], white, light);
        let ix = ex - side * 0.45 * P; // íris virada para o centro
        bx(out, &head, [ix - 0.55 * P, 3.4 * P, f2 - 0.02 * P], [ix + 0.55 * P, 4.5 * P, f2 + 0.06 * P], iris, light);
        bx(out, &head, [ex - 1.2 * P, 4.9 * P, f], [ex + 1.2 * P, 5.3 * P, f2], hair_d, light); // sobrancelha
    }
    bx(out, &head, [-0.6 * P, 2.4 * P, f], [0.6 * P, 3.4 * P, 4.5 * P], skin_d, light); // nariz
    bx(out, &head, [-1.5 * P, 1.3 * P, f], [1.5 * P, 1.8 * P, f2], mouth, light); // boca
    if let Some(c) = helmet {
        // capacete: em cima, atrás e dos lados; o rosto fica de fora
        bx(out, &head, [-4.6 * P, 5.6 * P, -4.6 * P], [4.6 * P, 8.9 * P, 4.6 * P], c, light);
        bx(out, &head, [-4.6 * P, 0.8 * P, -4.6 * P], [4.6 * P, 5.6 * P, -3.4 * P], darker(c, 0.9), light);
        for sx in [-1.0f32, 1.0] {
            let (a, b) = if sx < 0.0 { (-4.6 * P, -3.9 * P) } else { (3.9 * P, 4.6 * P) };
            bx(out, &head, [a, 1.6 * P, -3.4 * P], [b, 5.6 * P, 2.6 * P], darker(c, 0.94), light);
        }
        bx(out, &head, [-4.6 * P, 5.3 * P, 4.0 * P], [4.6 * P, 5.8 * P, 4.6 * P], det_h.unwrap_or(darker(c, 0.8)), light); // aba
        if let Some(e) = band_h {
            bx(out, &head, [-4.7 * P, 6.2 * P, -4.7 * P], [4.7 * P, 7.0 * P, 4.7 * P], e, light);
        }
        if let Some(e) = det_h {
            bx(out, &head, [-0.6 * P, 8.9 * P, -4.0 * P], [0.6 * P, 9.6 * P, 3.6 * P], e, light); // crista
        }
    }
    arm_r
}

/// Paraquedas aberto em cima de quem cai (pés em `p`): uma cúpula de 8 gomos vermelhos e brancos e 4 cordas.
pub fn draw_chute(ui: &mut Ui, p: [f64; 3], light: f32) {
    let (x, y, z) = (p[0] as f32, p[1] as f32, p[2] as f32);
    let (r_out, r_in, low, mid, top) = (1.7f32, 0.9f32, 3.0f32, 3.55f32, 3.75f32);
    let ring = |r: f32, h: f32, a: f32| [x + a.sin() * r, y + h, z + a.cos() * r];
    for k in 0..8 {
        let (a0, a1) = (k as f32 * std::f32::consts::TAU / 8.0, (k + 1) as f32 * std::f32::consts::TAU / 8.0);
        let c = if k % 2 == 0 { [0.86, 0.22, 0.2] } else { [0.95, 0.95, 0.92] };
        let col = |s: f32| [c[0] * light * s, c[1] * light * s, c[2] * light * s, 1.0];
        ui.solid_quad([ring(r_out, low, a0), ring(r_out, low, a1), ring(r_in, mid, a1), ring(r_in, mid, a0)], col(0.85));
        ui.solid_quad([ring(r_in, mid, a0), ring(r_in, mid, a1), ring(0.0, top, a1), ring(0.0, top, a0)], col(1.0));
    }
    // cordas: dos ombros até a borda
    let t = 0.02;
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
        let s = [x + a.sin() * 0.25, y + 1.4, z + a.cos() * 0.25];
        let e = ring(r_out, low, a);
        let col = [0.25 * light, 0.22 * light, 0.2 * light, 1.0];
        ui.solid_quad([[s[0] - t, s[1], s[2]], [s[0] + t, s[1], s[2]], [e[0] + t, e[1], e[2]], [e[0] - t, e[1], e[2]]], col);
        ui.solid_quad([[s[0], s[1], s[2] - t], [s[0], s[1], s[2] + t], [e[0], e[1], e[2] + t], [e[0], e[1], e[2] - t]], col);
    }
}

fn draw_one(ui: &mut Ui, r: &Remote, light: f32) {
    if r.chute {
        draw_chute(ui, r.pos, light);
    }
    let amount = (r.speed / 4.0).min(1.0) as f32;
    let phase = (r.walk * 2.6) as f32;
    let leg = phase.sin() * 0.75 * amount;
    let sw = if r.swing > 0.0 { ((1.0 - r.swing / 0.3) * std::f64::consts::PI).sin() as f32 } else { 0.0 };
    let mut right_arm = leg - sw * 1.6;
    let left_arm = -leg;
    if r.held > 0 && sw == 0.0 {
        right_arm = right_arm * 0.5 - 0.35; // segurando algo: braço um pouco para a frente
    }
    let base = mul(&translate(r.pos[0] as f32, r.pos[1] as f32, r.pos[2] as f32), &rot_y(r.yaw as f32));
    let pose = Pose { leg, right_arm, left_arm, head_pitch: r.pitch.clamp(-1.2, 1.2) as f32, head_yaw: 0.0 };
    let arm_r = body(&mut |q, c| ui.solid_quad(q, c), &base, r.persona, &pose, light, [0; 4]);

    // o item na mão direita (figura plana ou cubinho)
    if r.held > 0 && crate::items::exists(r.held) {
        let b = crate::block::block_of_item(r.held);
        let t = mul(&arm_r, &translate(0.0, -10.0 * P, 1.2 * P));
        let full = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        if b != crate::block::AIR && crate::block::shape(b) != crate::block::CROSS {
            let t = mul(&mul(&mul(&t, &translate(0.0, -0.1, 0.14)), &rot_y(0.6)), &scale(0.36));
            let tex = crate::block::tex_base(crate::block::texture(b)) as f32;
            let s = 0.5;
            let faces: [([[f32; 3]; 4], f32, f32); 6] = [
                ([[-s, s, -s], [s, s, -s], [s, s, s], [-s, s, s]], 2.0, 1.0),
                ([[-s, -s, s], [s, -s, s], [s, -s, -s], [-s, -s, -s]], 3.0, 0.5),
                ([[-s, s, s], [s, s, s], [s, -s, s], [-s, -s, s]], 4.0, 0.75),
                ([[s, s, -s], [-s, s, -s], [-s, -s, -s], [s, -s, -s]], 5.0, 0.75),
                ([[s, s, s], [s, s, -s], [s, -s, -s], [s, -s, s]], 0.0, 0.85),
                ([[-s, s, -s], [-s, s, s], [-s, -s, s], [-s, -s, -s]], 1.0, 0.6),
            ];
            for (pts, face, shade) in faces {
                let l = light * shade;
                ui.quad(pts.map(|p| apply(&t, p)), full, tex + face, [l, l, l, 1.0]);
            }
        } else {
            if let Some((kind, _)) = crate::tool_model::model_of(r.held) {
                // ferramenta: o cabo atravessa o punho e aponta para a frente (um pouco para cima), no plano do
                // braço; a cabeça fica lá na ponta, com a lâmina da enxada/machado virada para baixo
                // (desenho x -> cima, y -> frente, z -> lado; o rot_x abaixa a diagonal do desenho)
                let grip = if kind == crate::items::SWORD { -0.2 } else { -0.25 };
                let plane: Tf = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0];
                let mut m = mul(&arm_r, &translate(0.0, -8.6 * P, 0.0));
                m = mul(&mul(&m, &rot_x(0.55)), &plane);
                m = mul(&mul(&m, &scale(0.9)), &translate(-grip, -grip, 0.0));
                crate::tool_model::draw(ui, &m, r.held, light);
                return;
            }
            let t = mul(&mul(&mul(&t, &rot_y(-std::f32::consts::FRAC_PI_2 + 0.5)), &scale(0.85)), &translate(0.3, 0.3, 0.0));
            if crate::item_model::draw(ui, &t, r.held, light) {
                return;
            }
            let (layer, uv) = if b != crate::block::AIR {
                (crate::block::tex_base(crate::block::texture(b)) as f32 + 4.0, full)
            } else {
                let icon = crate::items::info(r.held).map_or(0, |i| i.icon);
                let (u0, v0) = crate::ui::item_uv(icon);
                let s = crate::ui::icon_span();
                (-1.0, [[u0, v0], [u0 + s, v0], [u0 + s, v0 + s], [u0, v0 + s]])
            };
            let s = 0.5;
            let pts = [[-s, s, 0.0], [s, s, 0.0], [s, -s, 0.0], [-s, -s, 0.0]];
            ui.quad(pts.map(|p| apply(&t, p)), uv, layer, [light, light, light, 1.0]);
        }
    }
}

impl Game {
    /// Os bonecos dos outros jogadores (no lote das criaturas).
    pub fn draw_players(&self, ui: &mut Ui, daylight: f32) {
        // teste das fotos: BONECO_TESTE="dx dz yaw" põe um boneco perto, segurando o item da mão
        if let Ok(v) = std::env::var("BONECO_TESTE") {
            let n: Vec<f64> = v.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            if n.len() >= 3 {
                let mut r = crate::net::Remote::new(99, String::new(), [1, 2, 3, 1]);
                r.pos = [self.player.x + n[0], self.player.y, self.player.z + n[1]];
                r.yaw = n[2];
                r.held = self.inv.s[self.slot].id;
                r.has_state = true;
                draw_one(ui, &r, 1.0);
            }
        }
        if self.ex.chute {
            let p = [self.player.x, self.player.y, self.player.z];
            let sky = self.sky_light(p[0].floor() as i32, (p[1] + 3.0).floor() as i32, p[2].floor() as i32) as f32 / 15.0 * (0.13 + 0.87 * daylight);
            draw_chute(ui, p, (sky * 0.95 + 0.05).min(1.0));
        }
        // teste das fotos: VITRINE_ITENS="id,id,..." põe os modelos 3D dos itens em fileiras de 8 na frente da câmera
        if let Ok(v) = std::env::var("VITRINE_ITENS") {
            let ids: Vec<i32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            let (s, c) = (self.player.yaw.sin() as f32, self.player.yaw.cos() as f32);
            let e = self.eye();
            for (k, &id) in ids.iter().enumerate() {
                let (col, row) = ((k % 8) as f32 - 3.5, (k / 8) as f32);
                // 3 blocos à frente, de lado a lado; cada fileira mais baixa
                let side = col * 0.42;
                let pos = [e[0] + s * 1.6 - c * side, e[1] + 0.55 - row * 0.42, e[2] + c * 1.6 + s * side];
                let t = mul(&mul(&translate(pos[0], pos[1], pos[2]), &rot_y(self.player.yaw as f32 + std::f32::consts::PI)), &scale(0.6));
                let b = crate::block::block_of_item(id);
                if b != crate::block::AIR && crate::block::shape(b) != crate::block::CROSS {
                    let t = mul(&mul(&t, &rot_y(0.6)), &scale(0.7));
                    for (pts, uv, layer, shade) in crate::hand::block_item_faces(b, [1.0, 0.5, 0.75, 0.75, 0.85, 0.6]) {
                        ui.quad(pts.map(|p| apply(&t, p)), uv, layer, [shade, shade, shade, 1.0]);
                    }
                    continue;
                }
                if !crate::tool_model::draw(ui, &t, id, 1.0) && !crate::item_model::draw(ui, &t, id, 1.0) {
                    eprintln!("sem modelo 3D: item {id}");
                }
            }
        }
        let Some(n) = &self.net else { return };
        for r in n.remotes.values().filter(|r| r.has_state && r.id != n.my_id) {
            let (x, y, z) = (r.pos[0].floor() as i32, (r.pos[1] + 1.0).floor() as i32, r.pos[2].floor() as i32);
            let sky = self.sky_light(x, y, z) as f32 / 15.0 * (0.13 + 0.87 * daylight);
            let blk = (self.lit_block(x, y, z) as f32 / 15.0).powf(1.5);
            draw_one(ui, r, (sky.max(blk) * 0.95 + 0.05).min(1.0));
        }
    }

    /// Nomes em cima das cabeças (na tela, depois do mundo). `vp` é a matriz da câmera.
    pub fn draw_name_tags(&self, ui: &mut Ui, vp: &[f32; 16], w: f32, h: f32) {
        let Some(n) = &self.net else { return };
        let k = Self::ui_scale(h as u32);
        for r in n.remotes.values().filter(|r| r.has_state && r.id != n.my_id) {
            let p = [r.pos[0] as f32, r.pos[1] as f32 + 2.15, r.pos[2] as f32];
            let c = [
                vp[0] * p[0] + vp[4] * p[1] + vp[8] * p[2] + vp[12],
                vp[1] * p[0] + vp[5] * p[1] + vp[9] * p[2] + vp[13],
                vp[3] * p[0] + vp[7] * p[1] + vp[11] * p[2] + vp[15],
            ];
            if c[2] <= 0.1 {
                continue; // atrás da câmera
            }
            let dist = ((r.pos[0] - self.player.x).powi(2) + (r.pos[2] - self.player.z).powi(2)).sqrt();
            if dist > 64.0 {
                continue;
            }
            let (sx, sy) = ((c[0] / c[2] * 0.5 + 0.5) * w, (0.5 - c[1] / c[2] * 0.5) * h);
            let px = 14.0 * k;
            let tw = ui.text_width(px, &r.name);
            ui.rect(sx - tw / 2.0 - 6.0 * k, sy - 18.0 * k, tw + 12.0 * k, 24.0 * k, rgba(0, 0, 0, 120));
            ui.centered(px, sx, sy, &r.name, rgba(255, 255, 255, 255));
        }
    }
}
