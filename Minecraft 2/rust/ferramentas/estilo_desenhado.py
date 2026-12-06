"""Funções do estilo "desenhado" (o das texturas antigas: 64 px, formas grandes e lisas, contorno fino escuro, luz em
cima à esquerda e sombra embaixo à direita, poucos tons) para os scripts gerar-*.py usarem nas texturas novas.

Vem tudo do estilizar-texturas.py (que tem hífen no nome, então é carregado por aqui). As cores lá vão de 0 a 1;
`face255` devolve a face em 0..255, como os gerar-*.py usam.
"""
import importlib.util
import os

import numpy as np

_spec = importlib.util.spec_from_file_location("estilizar_texturas", os.path.join(os.path.dirname(__file__), "estilizar-texturas.py"))
E = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(E)

N = E.N
yy, xx = E.yy, E.xx
C, rng_for, noise, worley, steps, paint, blobs = E.C, E.rng_for, E.noise, E.worley, E.steps, E.paint, E.blobs
cells_stone, stone, bricks, dirt = E.cells_stone, E.stone, E.bricks, E.dirt


def c01(rgb255):
    return np.asarray(rgb255, float) / 255


def face255(f):
    return np.clip(np.asarray(f, float) * 255, 0, 255)


def slab(base, bevel=4, outline=0.6, rng=None):
    """Placa lisa (pedra polida): moldura com luz em cima/esquerda e sombra embaixo/direita, contorno fino por dentro."""
    edge = np.minimum(np.minimum(xx, N - 1 - xx), np.minimum(yy, N - 1 - yy))
    t = np.where(edge < bevel, np.where(xx + yy < N - 1, 1.14, 0.78), 1.0 + 0.06 * ((N - xx - yy) / N))
    if rng is not None:
        t = t * (1 + 0.04 * (noise(rng, 3) - 0.5))
    col = paint(base, steps(t, 0.04))
    col[(edge >= bevel) & (edge < bevel + 1)] = np.asarray(base) * outline
    return col


def tiles(rng, base, n=4, mortar=0.5, bevel=0.14):
    """Ladrilhos quadrados (n x n), cada um num tom, com luz em cima/esquerda e junta escura."""
    w = N / n
    r, c = (yy // w).astype(int), (xx // w).astype(int)
    lx, ly = xx % w, yy % w
    tone = 1 + 0.09 * (rng.random((n, n)) * 2 - 1)
    t = tone[r, c] + bevel * ((lx < 3) | (ly < 3)) * 0.6 - bevel * ((lx > w - 4) | (ly > w - 4)) * 0.7
    t = t * (1 + 0.04 * (noise(rng, 5) - 0.5))
    col = paint(base, steps(t, 0.05))
    col[(lx < 1.5) | (ly < 1.5)] = np.asarray(base) * mortar
    return col


def columns(rng, base, widths=(10, 14, 8, 12, 10, 10)):
    """Lado de colunas verticais (basalto): cada coluna num tom, arredondada (clara à esquerda, escura à direita)."""
    edges = np.cumsum((0,) + tuple(widths))
    col_i = np.searchsorted(edges, xx, side="right") - 1
    lo, hi = edges[col_i], edges[col_i + 1]
    u = (xx - lo) / (hi - lo)
    tone = 1 + 0.08 * (rng.random(len(widths)) * 2 - 1)
    t = tone[col_i] * (1.08 - 0.2 * u)
    # emendas de lado nas colunas (rachaduras horizontais curtas)
    cut = rng.integers(0, N, len(widths))
    t = np.where(np.abs(yy - cut[col_i]) < 1, 0.7, t)
    out = paint(base, steps(t, 0.05))
    out[(xx - lo) < 1.2] = np.asarray(base) * 0.5
    return out


def cracked(rng, base, n=6, crack=0.62, sx=1.0, sy=1.2):
    """Placas grandes com rachaduras finas (nuvem seca, barro rachado)."""
    f1, f2, idx, vx, vy = worley(rng, n, sx, sy)
    e = (f2 - f1) / 2
    t = 1 + 0.06 * (rng.random(n)[idx] * 2 - 1) + 0.05 * (noise(rng, 3) - 0.5)
    t = t + 0.1 * np.clip((2.5 - e) / 2.5, 0, 1) * -np.sign(vx + vy)
    col = paint(base, steps(t, 0.05))
    col[e < 0.7] = np.asarray(base) * crack
    return col


def sculk(rng, dark, teal, glow, sparks=7):
    """Lodo-eco desenhado: placas escuras com contorno, umas mais turquesa, veias claras e pintinhas que brilham."""
    f1, f2, idx, vx, vy = worley(rng, 11, 1.0, 1.0)
    e = (f2 - f1) / 2
    pick = rng.random(11)[idx]
    base = np.where((pick > 0.55)[..., None], np.asarray(teal)[None, None], np.asarray(dark)[None, None])
    t = 1 + 0.18 * np.clip((3.0 - e) / 3.0, 0, 1) * -np.sign(vx + vy)
    col = base * steps(t, 0.06)[..., None]
    col[e < 1.0] = np.asarray(dark) * 0.55
    # veias: algumas emendas acendem em turquesa claro
    vein = (e < 0.9) & (noise(rng, 3) > 0.62)
    col[vein] = np.asarray(teal) * 1.7
    return blobs(col, rng, sparks, 1.1, 1.9, [np.asarray(glow)], outline=0.7, highlight=1.15)
