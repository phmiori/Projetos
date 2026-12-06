"""Cidade Esquecida e Guardião Cego (Grande Atualização, fase 6, parte 2): texturas dos tijolos e ladrilhos de
ardósia e do basalto, e os sons do Guardião (rosnado, saindo do chão, carga e estrondo).
Rode na pasta do jogo: python rust/ferramentas/gerar-cidade.py
"""
import math
import struct
import wave

import numpy as np
from PIL import Image

T = "textures/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]  # cima, 4 lados, baixo
yy, xx = np.mgrid[0:64, 0:64]
rng = np.random.default_rng(67)
BASE = np.array([62, 62, 70], float)


def blocky(f):
    return f[(yy // 4) * 4, (xx // 4) * 4]


def grain(seed, amp):
    r = np.random.default_rng(seed)
    return blocky(r.standard_normal((64, 64)))[..., None] * amp


def cube(faces, name):
    im = np.zeros((192, 256, 4))
    for i, (fx, fy) in enumerate(FACES):
        f = faces(i)
        im[fy:fy + 64, fx:fx + 64, :3] = f
        im[fy:fy + 64, fx:fx + 64, 3] = 255
    Image.fromarray(np.clip(im, 0, 255).astype(np.uint8)).save(T + name + ".png")


def bricks(seed):
    """Tijolos de ardósia: fileiras de 16 px, juntas escuras, cada tijolo num tom."""
    f = np.zeros((64, 64, 3))
    r = np.random.default_rng(seed)
    for row in range(4):
        off = 16 if row % 2 else 0
        for col in range(-1, 3):
            x0 = col * 32 + off
            tone = 0.85 + r.random() * 0.25
            xs = slice(max(x0, 0), min(x0 + 32, 64))
            f[row * 16:(row + 1) * 16, xs] = BASE * tone
    f += grain(seed + 1, 5)
    mortar = (yy % 16 < 4) | (((xx + np.where((yy // 16) % 2 == 1, 16, 0)) % 32) < 4)
    f[mortar] = BASE * 0.45
    # rachaduras
    for _ in range(3):
        x, y = r.integers(4, 60), r.integers(4, 60)
        for _ in range(5):
            f[y // 4 * 4:y // 4 * 4 + 4, x // 4 * 4:x // 4 * 4 + 4] = BASE * 0.5
            x += r.integers(-4, 5)
            y += 4
            x, y = int(np.clip(x, 0, 60)), int(np.clip(y, 0, 60))
    return f


def tiles(seed):
    """Ladrilhos: quadrados de 16 px com borda escura e um brilho em cima."""
    f = BASE[None, None] * (0.95 + 0.0 * yy[..., None])
    r = np.random.default_rng(seed)
    for ty in range(4):
        for tx in range(4):
            f[ty * 16:(ty + 1) * 16, tx * 16:(tx + 1) * 16] *= 0.88 + r.random() * 0.2
    f = f + grain(seed + 1, 4)
    edge = (yy % 16 < 4) | (xx % 16 < 4)
    f[edge] = BASE * 0.55
    hi = ((yy % 16) >= 4) & ((yy % 16) < 8) & ((xx % 16) >= 4)
    f[hi] = f[hi] * 1.12
    return f


def basalt(i):
    """Basalto: colunas verticais nos lados, anéis em cima e embaixo; cinza-escuro quase preto."""
    b = np.array([52, 50, 56], float)
    if i in (0, 5):
        d = np.maximum(abs(xx - 31.5), abs(yy - 31.5))
        f = b * (0.8 + 0.25 * ((d // 8) % 2))[..., None]
        return f + grain(90 + i, 4)
    stripes = ((xx // 8) % 3)
    f = b * (0.78 + 0.13 * stripes)[..., None]
    f += grain(91 + i, 4)
    f[(xx % 24) < 4] = b * 0.55
    return f


br = bricks(1)
cube(lambda i: br, "tijolos_ardosia")
tl = tiles(3)
cube(lambda i: tl, "ladrilhos_ardosia")
cube(basalt, "basalto")


# ---------------------------------------------------------------- sons
def save(name, s, rate=44100):
    s = np.clip(s, -1, 1)
    with wave.open("sounds/" + name + ".wav", "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(b"".join(struct.pack("<h", int(v * 32000)) for v in s))


R = 44100


def lowpass(x, k):
    return np.convolve(x, np.ones(k) / k, mode="same")


# rosnado: grave que treme, com respiração
t = np.arange(int(R * 1.3)) / R
env = np.minimum(t / 0.15, 1) * np.exp(-np.maximum(t - 0.7, 0) * 5)
f = 62 + 10 * np.sin(2 * math.pi * 3 * t)
ph = 2 * math.pi * np.cumsum(f) / R
s = 0.55 * np.sin(ph) + 0.3 * np.sign(np.sin(ph)) * 0.4 + 0.2 * np.sin(ph * 2.02)
s *= 0.75 + 0.25 * np.sin(2 * math.pi * 11 * t)
breath = lowpass(np.random.default_rng(5).standard_normal(len(t)), 30) * 1.4
save("guardiao", (s + breath * 0.5) * env * 0.85)

# saindo do chão: estrondo de pedra rolando, longo
t = np.arange(int(R * 2.6)) / R
rum = lowpass(np.random.default_rng(6).standard_normal(len(t)), 60) * 4
env = np.minimum(t / 0.4, 1) * np.exp(-np.maximum(t - 1.8, 0) * 4)
crack = np.zeros_like(t)
for at in np.random.default_rng(7).uniform(0.1, 2.0, 14):
    m = t >= at
    tt = t[m] - at
    crack[m] += np.random.default_rng(int(at * 1000)).standard_normal(m.sum()) * np.exp(-tt * 60) * 0.5
s = (rum + crack + 0.3 * np.sin(2 * math.pi * 38 * t)) * env
save("guardiao_sai", s * 0.8)

# carga do estrondo: zumbido que sobe por 1,7 s
t = np.arange(int(R * 1.7)) / R
f = 180 + 900 * (t / 1.7) ** 2
ph = 2 * math.pi * np.cumsum(f) / R
env = np.minimum(t / 0.2, 1)
s = (0.4 * np.sin(ph) + 0.25 * np.sin(ph * 1.5) + 0.12 * np.sin(ph * 3.01)) * env * (0.5 + 0.5 * t / 1.7)
save("estrondo_carga", s * 0.7)

# estrondo: batida grave e um chicote agudo
t = np.arange(int(R * 1.2)) / R
boom = np.sin(2 * math.pi * (55 * t + 40 * (1 - np.exp(-t * 8)) / 8)) * np.exp(-t * 3.5)
whip = np.sin(2 * math.pi * (2400 * t - 1500 * t * t)) * np.exp(-t * 14) * 0.35
noise_ = lowpass(np.random.default_rng(8).standard_normal(len(t)), 4) * np.exp(-t * 9) * 0.6
save("estrondo", (boom + whip + noise_) * 0.9)
print("ok")
