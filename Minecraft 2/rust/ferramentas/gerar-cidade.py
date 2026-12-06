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


# no estilo desenhado das texturas antigas (estilo_desenhado.py)
import estilo_desenhado as S

B01 = S.c01(BASE) * 1.05

# tijolos de ardósia: 4 fileiras de 2 tijolos desencontrados, juntas escuras e umas rachaduras finas
br = S.bricks(S.rng_for("tijolos_ardosia"), B01, 4, 2, B01 * 0.45, bevel=0.16)
r = S.rng_for("tijolos_ardosia", "r")
for _ in range(3):
    x, y = r.random() * 60 + 2, r.random() * 50 + 2
    for _ in range(6):
        nx, ny = x + (r.random() - 0.5) * 6, y + 2
        S.E._line(br, np.zeros((64, 64)), x, y, nx, ny, B01 * 0.55, 1.2)
        x, y = nx, ny
br = S.face255(br)
cube(lambda i: br, "tijolos_ardosia")

# ladrilhos: 4 x 4 quadrados, cada um num tom, com luz em cima e junta escura
tl = S.face255(S.tiles(S.rng_for("ladrilhos_ardosia"), B01, 4, mortar=0.5))
cube(lambda i: tl, "ladrilhos_ardosia")


# basalto: colunas verticais nos lados; em cima e embaixo, a ponta das colunas (placas de contorno escuro)
BAS = S.c01((56, 54, 60))


def basalt(i):
    if i in (0, 5):
        return S.face255(S.cells_stone(S.rng_for("basalto", i), BAS * 1.05, 7, mortar=0.5, var=0.08, bevel=0.18, gap=1.0))
    return S.face255(S.columns(S.rng_for("basalto", i), BAS))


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
