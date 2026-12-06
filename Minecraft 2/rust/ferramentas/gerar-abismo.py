"""Abismo Silencioso (Grande Atualização, fase 6, parte 1): texturas do lodo-eco, do sensor de eco (apagado e
aceso) e do gritador, e os sons do sensor e do grito. Rode na pasta do jogo: python rust/ferramentas/gerar-abismo.py

As caixas dos blocos de modelo pegam a textura pela posição (4 px por 1/16 de bloco): a base de meia altura usa a
metade de baixo das faces de lado, e as antenas do sensor usam as colunas delas na metade de cima.
"""
import math
import struct
import wave

import numpy as np
from PIL import Image

T = "textures/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]  # cima, 4 lados, baixo
yy, xx = np.mgrid[0:64, 0:64]
rng = np.random.default_rng(66)


def blocky(f):
    return f[(yy // 4) * 4, (xx // 4) * 4]


def smooth(seed, cells=((16, 0.6), (8, 0.3), (4, 0.1))):
    r = np.random.default_rng(seed)
    n = np.zeros((64, 64))
    for cell, w in cells:
        k = 64 // cell
        g = r.random((k, k))
        fy, fx = yy / cell, xx / cell
        y0, x0 = fy.astype(int), fx.astype(int)
        ty, tx = fy - y0, fx - x0
        ty, tx = ty * ty * (3 - 2 * ty), tx * tx * (3 - 2 * tx)
        a, b = g[y0 % k, x0 % k], g[y0 % k, (x0 + 1) % k]
        c, e = g[(y0 + 1) % k, x0 % k], g[(y0 + 1) % k, (x0 + 1) % k]
        n += w * ((a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + e * tx) * ty)
    n = blocky(n)
    return (n - n.mean()) / n.std()


DARK = np.array([9, 20, 28], float)
TEAL = np.array([14, 62, 74], float)
GLOW = np.array([64, 226, 236], float)
BONE = np.array([214, 208, 184], float)


def sculk_face(seed):
    """Lodo escuro com manchas turquesa e pintinhas que brilham."""
    n = smooth(seed)
    f = DARK[None, None] + (TEAL - DARK)[None, None] * np.clip((n[..., None] + 0.3) * 0.8, 0, 1)
    f = f * (1 + smooth(seed + 1, ((4, 1.0),))[..., None] * 0.06)
    spark = blocky(rng.random((64, 64)))
    f = np.where((spark > 0.965)[..., None] & (n > 0.2)[..., None], GLOW[None, None] * 0.85, f)
    return f


def cube(faces, name):
    im = np.zeros((192, 256, 4))
    for i, (fx, fy) in enumerate(FACES):
        f = faces(i)
        if f.shape[2] == 3:
            f = np.concatenate([f, np.full((64, 64, 1), 255.0)], axis=2)
        im[fy:fy + 64, fx:fx + 64] = f
    Image.fromarray(np.clip(im, 0, 255).astype(np.uint8)).save(T + name + ".png")


sculk = sculk_face(1)
cube(lambda i: sculk, "lodo_eco")


# ---------------------------------------------------------------- sensor de eco (base de meia altura + 4 antenas)
TENDRILS = [(12, 20, 0), (44, 52, 0), (44, 52, 8), (12, 20, 8)]  # colunas (px) e quanto mais baixa (px)


def sensor(name, lit):
    glow = GLOW if lit else np.array([30, 120, 132], float)
    base = sculk_face(7)

    def side(i):
        f = np.zeros((64, 64, 4))
        # metade de baixo: lodo com uma faixa turquesa em cima
        f[32:, :, :3] = base[32:]
        f[32:36, :, :3] = TEAL * 1.3 if not lit else GLOW * 0.7
        f[32:, :, 3] = 255
        # antenas (metade de cima): mais claras na ponta
        for a, b, drop in TENDRILS:
            top = drop
            f[top:32, a:b, :3] = glow * 0.55
            f[top:top + 8, a:b, :3] = glow
            f[top:32, a:a + 2, :3] = glow * 0.4
            f[top:32, a:b, 3] = 255
        return f

    def top(i):
        if i == 5:
            return base
        f = base.copy()
        d = np.maximum(abs(xx - 31.5), abs(yy - 31.5))
        f = np.where(((d > 22) & (d < 27))[..., None], TEAL * (1.6 if lit else 1.2), f)
        f = np.where((d < 8)[..., None], glow * (0.9 if lit else 0.5), f)
        for a, b, _ in TENDRILS:
            pass
        # pontas das antenas vistas de cima
        for (x0, z0) in [(12, 12), (44, 44), (44, 12), (12, 44)]:
            f[z0:z0 + 8, x0:x0 + 8] = glow
        return f

    cube(lambda i: top(i) if i in (0, 5) else side(i), name)


sensor("sensor_eco", False)
sensor("sensor_eco_ativo", True)


# ---------------------------------------------------------------- gritador (meia altura, boca de osso no topo)
def shrieker(i):
    base = sculk_face(11)
    if i == 5:
        return base
    if i == 0:
        f = base.copy()
        d = np.maximum(abs(xx - 31.5), abs(yy - 31.5))
        bone = BONE * (0.9 + 0.1 * smooth(12)[..., None] * 0.5)
        f = np.where((d > 12)[..., None] & (d < 27)[..., None], bone, f)
        f = np.where((d > 12)[..., None] & (d < 15)[..., None], BONE * 0.7, f)
        f = np.where((d <= 12)[..., None], np.array([4, 10, 14], float), f)
        f = np.where((d <= 6)[..., None], TEAL * 1.4, f)
        # dentes nos cantos de dentro
        for (x0, y0) in [(18, 18), (42, 18), (18, 42), (42, 42)]:
            f[y0:y0 + 4, x0:x0 + 4] = BONE
        return f
    f = np.zeros((64, 64, 4))
    f[:, :, :3] = base
    f[32:44, :, :3] = BONE * 0.92
    f[32:34, :, :3] = BONE
    f[42:44, :, :3] = BONE * 0.7
    # costelas de osso descendo
    for x0 in (8, 28, 48):
        f[44:56, x0:x0 + 8, :3] = BONE * 0.8
    f[:, :, 3] = 255
    return f


cube(shrieker, "gritador")


# ---------------------------------------------------------------- sons
def save(name, s, rate=44100):
    s = np.clip(s, -1, 1)
    with wave.open("sounds/" + name + ".wav", "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(b"".join(struct.pack("<h", int(v * 32000)) for v in s))


R = 44100
# sensor: estalos secos que viram um "tic-tic" vítreo
t = np.arange(int(R * 0.45)) / R
s = np.zeros_like(t)
for k, at in enumerate([0.0, 0.07, 0.13, 0.2]):
    m = t >= at
    tt = t[m] - at
    f0 = 1900 + k * 220
    s[m] += np.sin(2 * math.pi * f0 * tt) * np.exp(-tt * 40) * (0.5 - k * 0.08)
    s[m] += np.sin(2 * math.pi * f0 * 2.7 * tt) * np.exp(-tt * 70) * 0.2
noise_ = np.random.default_rng(3).standard_normal(len(t))
s += noise_ * np.exp(-t * 60) * 0.25
save("eco_sensor", s * 0.8)

# grito: um uivo agudo que sobe e treme, com ar por trás
t = np.arange(int(R * 1.6)) / R
env = np.minimum(t / 0.08, 1) * np.exp(-np.maximum(t - 0.9, 0) * 4)
f = 520 + 640 * np.minimum(t / 0.6, 1) + 40 * np.sin(2 * math.pi * 7 * t)
ph = 2 * math.pi * np.cumsum(f) / R
s = 0.45 * np.sin(ph) + 0.25 * np.sin(ph * 1.5 + 0.3) + 0.15 * np.sign(np.sin(ph * 0.5)) * 0.5
air = np.random.default_rng(4).standard_normal(len(t))
air = np.convolve(air, np.ones(6) / 6, mode="same")
s = (s + air * 0.18) * env
save("grito", s * 0.85)
print("ok")
