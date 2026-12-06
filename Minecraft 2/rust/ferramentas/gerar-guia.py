"""Gera GUIA-DO-JOGO.html (na pasta do jogo): o documento com tudo o que o Mundo de Blocos tem.

Os blocos, itens, receitas, fornalha e criaturas saem direto de rust/dados/*.txt, e os ícones das texturas,
então o guia acompanha o jogo: rode de novo depois de mudar algo (python rust/ferramentas/gerar-guia.py, na pasta
do jogo). Os textos das partes que não estão nos dados (controles, mundo, raridade...) ficam aqui embaixo.
"""
import base64
import io
import json
import os
import unicodedata

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DADOS = os.path.join(ROOT, "rust", "dados")
TEX = os.path.join(ROOT, "textures")


def rows(name):
    for line in open(os.path.join(DADOS, name), encoding="utf-8"):
        line = line.rstrip("\n")
        if line and not line.startswith("#"):
            yield line.split("|")


# ---------------------------------------------------------------- blocos
blocks, placers = {}, {}
for p in rows("blocos.txt"):
    if p[0] == "@item":
        placers[int(p[1])] = int(p[2])
        continue
    if len(p) < 19:
        continue
    blocks[int(p[0])] = dict(id=int(p[0]), shape=int(p[1]), light=int(p[3]), file=p[5], name=p[6], kind=int(p[8]),
                             drop=int(p[15]), hard=float(p[16]), mat=int(p[17]), tier=int(p[18]))

# ---------------------------------------------------------------- itens
items = {}
for p in rows("itens.txt"):
    items[int(p[0])] = dict(id=int(p[0]), name=p[1], stack=int(p[2]), dur=int(p[3]), tool=int(p[4]), mat=int(p[5]),
                            speed=float(p[6]), food=int(p[7]), piece=int(p[8]), armor=int(p[9]), icon=int(p[10]))


def name_of(i):
    if i < 200:
        return blocks[i]["name"] if i in blocks else f"#{i}"
    if i in items:
        return items[i]["name"]
    if i in placers and placers[i] in blocks:
        return blocks[placers[i]]["name"]
    return f"#{i}"


def icon_file(name):
    s = "".join(c for c in unicodedata.normalize("NFD", name.lower()) if unicodedata.category(c) != "Mn")
    return "".join(c if c.isalnum() else "_" for c in s).strip("_") + ".png"


# ---------------------------------------------------------------- folha de ícones (um só PNG)
CELL = 32
icons, tiles = {}, []


def block_tile(b):
    path = os.path.join(TEX, blocks[b]["file"] + ".png")
    if not os.path.exists(path):
        return None
    img = Image.open(path).convert("RGBA")
    c = img.width // 4
    if c == 0:
        return None
    face = img.crop((c, c, 2 * c, 2 * c)) if img.height >= 3 * c else img
    return face.resize((CELL, CELL), Image.NEAREST)


def item_tile(i):
    path = os.path.join(TEX, "itens", icon_file(items[i]["name"]))
    if os.path.exists(path):
        return Image.open(path).convert("RGBA").resize((CELL, CELL), Image.NEAREST)
    return None


def key_of(i):
    """Chave do ícone de um id (bloco, item ou item que coloca bloco)."""
    if i < 200 or (i not in items and i in placers):
        b = i if i < 200 else placers[i]
        k = f"b{b}"
        if k not in icons:
            t = block_tile(b) if b in blocks else None
            icons[k] = len(tiles) if t else -1
            if t:
                tiles.append(t)
        return k
    k = f"i{i}"
    if k not in icons:
        t = item_tile(i) if i in items else None
        icons[k] = len(tiles) if t else -1
        if t:
            tiles.append(t)
    return k


# ---------------------------------------------------------------- tabelas para a página
TOOL = {1: "pá", 2: "machado", 3: "picareta", 4: "espada"}
SKIP = ("Água corrente", "Lajes empilhadas", "Porta (textura", "Porta de bétula (textura", "Ar")
seen, block_rows = set(), []
for b in sorted(blocks):
    info = blocks[b]
    if info["name"] in seen or info["name"].startswith(SKIP):
        continue
    seen.add(info["name"])
    drop = info["drop"]
    block_rows.append(dict(k=key_of(b), n=info["name"], h=info["hard"], t=TOOL.get(info["mat"], "qualquer"),
                           lv=info["tier"], l=info["light"],
                           d="nada" if drop == 0 else ("ele mesmo" if drop == b else name_of(drop))))

KIND = {0: "Picareta", 1: "Machado", 2: "Pá", 3: "Espada", 4: "Enxada"}
PIECE = {0: "Capacete", 1: "Peitoral", 2: "Calças", 3: "Botas"}
item_rows = []
for i in sorted(items):
    it = items[i]
    if it["tool"] >= 0:
        cat, info = "Ferramenta", f"nível {it['mat']} · {it['dur']} usos · velocidade {it['speed']:g}"
    elif it["piece"] >= 0:
        cat, info = "Armadura", f"{PIECE[it['piece']].lower()} · defesa {it['armor']} · {it['dur']} usos"
    elif it["food"] > 0:
        cat, info = "Comida", f"recupera {it['food']} de fome"
    elif it["name"].startswith("Ovo de"):
        cat, info = "Ovo de criatura", "só no criativo: faz nascer a criatura"
    else:
        cat, info = "Material e outros", f"pilha de {it['stack']}" if it["stack"] > 1 else "não empilha"
    item_rows.append(dict(k=key_of(i), n=it["name"], c=cat, i=info))

recipes = []
for p in rows("receitas.txt"):
    out, cnt, w, h, shapeless = int(p[0]), int(p[1]), int(p[2]), int(p[3]), p[4] == "1"
    cells = [int(x) for x in p[6].split(",")] if p[6] else []
    recipes.append(dict(o=key_of(out), on=name_of(out), c=cnt, w=w, h=h, s=shapeless,
                        g=[[key_of(x), name_of(x)] if x else None for x in cells]))

furnace = []
for p in rows("fornalha.txt"):
    i, res, fuel = int(p[0]), int(p[1]), int(p[2])
    furnace.append(dict(k=key_of(i), n=name_of(i), r=[key_of(res), name_of(res)] if res else None, f=fuel))

# criaturas: vida, velocidade e tamanho dos dados; onde vivem, o que soltam e o que comem (para ter filhotes)
# vêm do código (mobs.rs, mob.rs e breeding.rs)
MOBS = {
    "Porco": ("Planícies e florestas", "carne de porco crua (1–2)", "maçã, cenoura, batata ou beterraba", "animal"),
    "Ovelha": ("Planícies e montanhas", "lã e carne de carneiro crua (1–2)", "trigo", "animal"),
    "Galinha": ("Planícies", "frango cru e penas (0–2)", "sementes", "animal"),
    "Morto-vivo": ("No escuro, de noite e nas cavernas", "às vezes carvão, ferro, cenoura ou batata", "—", "monstro"),
    "Aranha": ("No escuro", "fio (0–2) e às vezes carvão", "—", "monstro"),
    "Peixe": ("Água", "peixe cru", "sementes", "aquático"),
    "Vaca": ("Planícies e florestas", "carne crua (1–3) e couro (0–2)", "trigo", "animal"),
    "Creeper": ("No escuro", "pólvora (0–2); explode quebrando blocos", "—", "monstro"),
    "Esqueleto": ("No escuro", "ossos (0–2) e flechas", "—", "monstro"),
    "Lobo": ("Florestas, tundra e montanhas", "osso (0–1); domado com osso", "qualquer carne (domado)", "animal"),
    "Raposa": ("Florestas, tundra e planícies", "couro (0–1)", "frango cru", "animal"),
    "Cervo": ("Florestas, tundra e planícies", "carne crua (1–3) e couro (0–2)", "maçã ou cenoura", "animal"),
    "Coelho": ("Quase todos os biomas", "carne crua", "flor amarela, cenoura ou cenoura dourada", "animal"),
    "Urso": ("Florestas e tundra (raro)", "carne crua (2–4) e couro (1–2)", "peixe cru", "animal"),
    "Pássaro": ("Em bandos sobre as árvores (menos no deserto)", "penas (1–2)", "sementes", "animal"),
    "Peixe tropical": ("Água do deserto e das planícies", "peixe cru", "sementes", "aquático"),
    "Salmão": ("Água fria, das florestas e das montanhas", "peixe cru (1–2)", "sementes", "aquático"),
    "Tubarão": ("Mar fundo; caça peixes e briga com o narval", "peixe cru (3–5) e osso (0–1)", "carne crua", "aquático"),
    "Tigre-de-bengala": ("Florestas (raro)", "carne crua (1–3) e couro (1–2)", "carne crua", "animal"),
    "Tigre-de-bengala branco": ("Tundra (raro)", "carne crua (1–3) e couro (1–2)", "carne crua", "animal"),
    "Gato": ("Planícies", "fio (0–1)", "peixe cru", "animal"),
    "Escorpião amarelo": ("Deserto", "fio (0–1)", "frango cru", "monstro"),
    "Escorpião-imperador": ("Deserto (raro)", "fio (1–2), osso e pólvora", "frango cru", "monstro"),
    "Urso-polar": ("Tundra e icebergs", "carne, peixe cru e couro", "peixe cru", "animal"),
    "Pinguim": ("Tundra e icebergs", "penas (1–2) e peixe cru", "peixe cru", "animal"),
    "Boi-almiscarado": ("Tundra", "carne (2–3), couro e lã", "pão", "animal"),
    "Narval": ("Mar frio e campo de gelo", "peixe cru (2–4) e osso", "peixe cru", "aquático"),
    "Foca": ("Tundra e icebergs", "peixe cru e couro", "peixe cru", "animal"),
    "Aldeão": ("Vilas (fazendeiro, bibliotecário, ferreiro, açougueiro, clérigo)", "nada", "—", "vila"),
    "Golem de ferro": ("Vilas; protege os moradores", "lingotes de ferro (3–5)", "—", "vila"),
    "Enderman": ("No escuro (raro); fica bravo se for olhado", "pérola do End (0–1)", "—", "monstro"),
    "Vigia de Casca": ("Bosque Cinzento, de noite, perto de um Cerne; só anda quando ninguém olha", "nada (quebre o Cerne no tronco pálido para ele se desfazer)", "—", "monstro"),
    "Redemoinho": ("Geradores de desafio dos Salões de Cobre", "hastes de vento (1–2)", "—", "monstro"),
    "Baleia-nuvem": ("Choca do filhote seco do deserto encostado na água; com arreio, voa com você nas costas", "o arreio, se estiver com um", "balde de água (o filhote cresce mais depressa)", "animal"),
    "Guardião Cego": ("Abismo Silencioso: sai do chão no 4º aviso dos gritadores; não enxerga e caça pelo som", "diamantes (2–4), sensores de eco (1–2) e 50 de experiência", "—", "chefe"),
    "Esqueleto do brejo": ("Pântano, no escuro, e geradores dos Salões de Cobre; as flechas envenenam", "ossos (0–2) e flechas (1–2)", "—", "monstro"),
    "Golem de Cobre": ("Feito por você: abóbora em cima de um bloco de cobre", "lingotes de cobre (1–3) e o que estiver carregando", "—", "ajudante"),
    "Tatu": ("Savana; se enrola quando alguém chega perto", "escama de tatu (0–1); também solta escamas sozinho de tempos em tempos", "sementes", "animal"),
}
mobs = []
for p in rows("bichos.txt"):
    if p[0] != "@bicho":
        continue
    where, drops, food, group = MOBS.get(p[2], ("", "", "", ""))
    mobs.append(dict(n=p[2], hp=float(p[5]), v=float(p[6]), sz=f"{float(p[3]) * 2:g} × {float(p[4]):g}",
                     w=where, d=drops, f=food, g=group))

# ---------------------------------------------------------------- folha de ícones em base64
sheet = Image.new("RGBA", (CELL * 32, CELL * ((len(tiles) + 31) // 32 or 1)))
for n, t in enumerate(tiles):
    sheet.paste(t, ((n % 32) * CELL, (n // 32) * CELL))
buf = io.BytesIO()
sheet.save(buf, "PNG", optimize=True)
sprite = base64.b64encode(buf.getvalue()).decode()

data = dict(icons=icons, blocks=block_rows, items=item_rows, recipes=recipes, furnace=furnace, mobs=mobs)
counts = dict(blocks=len(block_rows), items=len(item_rows), recipes=len(recipes), mobs=len(mobs))

tpl = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "guia-modelo.html"), encoding="utf-8").read()
html = (tpl.replace("/*DADOS*/", json.dumps(data, ensure_ascii=False).replace("</", "<\\/"))
        .replace("SPRITE_B64", sprite)
        .replace("{{BLOCOS}}", str(counts["blocks"])).replace("{{ITENS}}", str(counts["items"]))
        .replace("{{RECEITAS}}", str(counts["recipes"])).replace("{{BICHOS}}", str(counts["mobs"])))
out = os.path.join(ROOT, "GUIA-DO-JOGO.html")
open(out, "w", encoding="utf-8", newline="\n").write(html)
print(out, counts, f"{len(tiles)} ícones", f"{len(html) // 1024} KB")
