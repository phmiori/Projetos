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

T = "textures/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]  # cima, 4 lados, baixo
yy, xx = np.mgrid[0:64, 0:64]
DRY = np.array([196, 182, 158], float)    # nuvem seca, cor de areia
DARK = np.array([120, 104, 84], float)
EYE = np.array([52, 44, 40], float)


def blocky(f):
    return f[(yy // 4) * 4, (xx // 4) * 4]


def dry_face(seed, face=False):
    r = np.random.default_rng(seed)
    n = blocky(r.random((64, 64)))
    f = DRY[None, None] * (0.86 + 0.18 * n[..., None])
    # rachaduras de nuvem seca
    cr = blocky(r.random((64, 64))) > 0.9
    f[cr] = DARK
    if face:
        # olhos fechados (risquinhos) e boca, na faixa de baixo (o corpo ocupa a metade de baixo da face)
        for x0 in (20, 40):
            f[44:48, x0:x0 + 8] = EYE
        f[52:56, 28:40] = EYE * 1.4
    return f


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

# ---------------------------------------------------------------- arreio (32 x 32)
im = np.zeros((32, 32, 4), np.uint8)
L = (138, 90, 50, 255)
LL = (176, 124, 72, 255)
WOOL = (232, 232, 236, 255)
GOLD = (230, 190, 70, 255)
a = np.array(im)
a[6:12, 4:28] = L            # tira de cima
a[7:9, 4:28] = LL
a[12:26, 6:10] = L           # alças
a[12:26, 22:26] = L
a[22:28, 4:12] = WOOL        # almofadas de lã
a[22:28, 20:28] = WOOL
a[8:11, 14:18] = GOLD        # fivela
a[9, 15:17] = (120, 90, 30, 255)
Image.fromarray(a).save(T + "itens/arreio.png")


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
