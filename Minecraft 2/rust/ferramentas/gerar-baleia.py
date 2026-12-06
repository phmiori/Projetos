"""Baleia-nuvem (Grande Atualização, fase 7): textura do filhote seco, desenho do arreio e o canto da baleia.
Rode na pasta do jogo: python rust/ferramentas/gerar-baleia.py

O filhote seco é um modelo de caixas (corpo baixo e uma barbatana): cada face pega a textura pela posição (4 px por
1/16), então o rosto fica na metade de baixo da face da frente (a 2ª face de lado).
"""
import math
import struct
import wave

import numpy as np
from PIL import Image

import estilo_desenhado as S

T = "textures/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]  # cima, 4 lados, baixo
yy, xx = np.mgrid[0:64, 0:64]
DRY = np.array([196, 182, 158], float)    # nuvem seca, cor de areia
DARK = np.array([120, 104, 84], float)
EYE = np.array([52, 44, 40], float)


def dry_face(seed, face=False):
    """Nuvem seca no estilo desenhado das texturas antigas: placas lisas cor de areia com rachaduras finas."""
    f = S.cracked(S.rng_for("filhote_seco", seed), DRY / 255, n=6, crack=0.68)
    if face:
        # olhos fechados (arquinhos) e boquinha, na faixa de baixo (o corpo ocupa a metade de baixo da face)
        for ex in (22, 42):
            arc = (np.abs(np.hypot(xx - ex, (yy - 44) * 1.6) - 5) < 1.1) & (yy > 44)
            f[arc] = EYE / 255
        mouth = (np.abs(np.hypot(xx - 32, (yy - 51) * 2.2) - 4) < 1.0) & (yy > 51)
        f[mouth] = EYE / 255 * 1.3
        for ex in (14, 50):  # bochechas
            f[np.hypot(xx - ex, yy - 50) < 2.6] = np.array([226, 160, 140]) / 255
    return S.face255(f)


def cube(faces, name):
    im = np.zeros((192, 256, 4))
    for i, (fx, fy) in enumerate(FACES):
        im[fy:fy + 64, fx:fx + 64, :3] = faces(i)
        im[fy:fy + 64, fx:fx + 64, 3] = 255
    Image.fromarray(np.clip(im, 0, 255).astype(np.uint8)).save(T + name + ".png")


faces = {i: dry_face(10 + i) for i in range(6)}
faces[1] = dry_face(20, True)  # o lado que fica de frente (o modelo não gira)
faces[2] = dry_face(21, True)
cube(lambda i: faces[i], "filhote_seco")

# ---------------------------------------------------------------- arreio (32 x 32), no estilo dos ícones antigos
def icon_outline(a):
    """Contorno escuro de 1 px em volta do desenho (como nos ícones antigos)."""
    m = a[..., 3] > 0
    ring = np.zeros_like(m)
    for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
        ring |= np.roll(np.roll(m, dy, 0), dx, 1)
    ring &= ~m
    a[ring] = (58, 34, 20, 255)
    return a


iy, ix = np.mgrid[0:32, 0:32]
a = np.zeros((32, 32, 4), np.uint8)
L, LL, LD = (150, 94, 52, 255), (190, 128, 76, 255), (104, 62, 34, 255)
WOOL, WOOL_D = (236, 236, 240, 255), (184, 184, 196, 255)
GOLD, GOLD_D = (240, 196, 72, 255), (170, 120, 30, 255)
# a tira de couro em arco (vai por cima das costas da baleia)
r = np.hypot(ix - 15.5, (iy - 24) * 1.25)
band = (r > 10.5) & (r < 15.5) & (iy < 25)
a[band] = L
a[band & (r > 14.2)] = LL      # luz por fora, em cima
a[band & (r < 11.7)] = LD      # sombra por dentro
# almofadas de lã nas pontas
for x0 in (1, 23):
    pad = (ix >= x0) & (ix < x0 + 8) & (iy >= 23) & (iy < 29)
    a[pad] = WOOL
    a[pad & ((iy == 28) | (ix == x0 + 7))] = WOOL_D
# fivela dourada no meio do arco
buck = (np.abs(ix - 15.5) < 3) & (np.abs(iy - 10.5) < 3)
a[buck] = GOLD
a[buck & ((ix == 18) | (iy == 13))] = GOLD_D
a[(np.abs(ix - 15.5) < 1) & (np.abs(iy - 10.5) < 1)] = LD
a = icon_outline(a)
Image.fromarray(a).save(T + "itens/arreio.png")


# ---------------------------------------------------------------- ovos da Grande Atualização, na forma dos antigos
def egg(name, base, spot, seed):
    """Mesma forma e luz do ovo de lobo, nas cores do bicho, com pintas."""
    ref = np.asarray(Image.open(T + "itens/ovo_de_lobo.png").convert("RGBA")).astype(float)
    lum = ref[..., :3].mean(2) / 255
    m = ref[..., 3] > 0
    inner = m & (lum > 0.55)
    out = np.zeros((32, 32, 4))
    out[..., :3] = np.asarray(base, float)[None, None] * (0.45 + 0.62 * lum)[..., None]
    rr = np.random.default_rng(seed)
    for _ in range(6):
        cx, cy, rad = 10 + rr.random() * 12, 9 + rr.random() * 16, 1.3 + rr.random() * 1.4
        sp = inner & (np.hypot(ix - cx, iy - cy) < rad)
        out[sp, :3] = np.asarray(spot, float) * (0.75 + 0.35 * lum[sp])[..., None]
    out[..., 3] = ref[..., 3]
    Image.fromarray(np.clip(out, 0, 255).astype(np.uint8)).save(T + "itens/" + name + ".png")


egg("ovo_de_tatu", (176, 112, 96), (236, 176, 156), 31)
egg("ovo_de_vigia_de_casca", (70, 66, 62), (244, 132, 36), 32)
egg("ovo_de_golem_de_cobre", (190, 104, 60), (96, 172, 150), 33)
egg("ovo_de_redemoinho", (176, 200, 236), (246, 250, 255), 34)
egg("ovo_de_esqueleto_do_brejo", (150, 160, 124), (74, 96, 52), 35)
egg("ovo_de_guardiao_cego", (24, 46, 58), (70, 226, 236), 36)
egg("ovo_de_baleia_nuvem", (236, 238, 246), (140, 182, 232), 37)


# ---------------------------------------------------------------- canto da baleia
def save(name, s, rate=44100):
    s = np.clip(s, -1, 1)
    with wave.open("sounds/" + name + ".wav", "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(b"".join(struct.pack("<h", int(v * 32000)) for v in s))


R = 44100
t = np.arange(int(R * 2.2)) / R
env = np.minimum(t / 0.4, 1) * np.exp(-np.maximum(t - 1.3, 0) * 3)
f = 150 + 70 * np.sin(math.pi * t / 2.2) + 12 * np.sin(2 * math.pi * 4 * t)
ph = 2 * math.pi * np.cumsum(f) / R
s = 0.5 * np.sin(ph) + 0.22 * np.sin(ph * 2.01) + 0.12 * np.sin(ph * 3.02)
air = np.convolve(np.random.default_rng(9).standard_normal(len(t)), np.ones(40) / 40, mode="same") * 1.2
save("baleia", (s + air * 0.25) * env * 0.6)
print("ok")
