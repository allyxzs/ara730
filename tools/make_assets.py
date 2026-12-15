#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 730.

Cena: parque de demolição controlada — guindaste com bola balançando,
prédios-alvo das réplicas, cordões de isolamento e placa com os valores
reais da demo (seed 730): disponibilidade 99,55%, p95 224,5 ms,
queima 91,0% do orçamento, veredito CONFIRMADA.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W, H = 820, 460

CEU = (183, 211, 232)
CHAO = (203, 178, 127)
PAPEL = (247, 242, 228)
TINTA = (43, 33, 24)
VERMELHO = (217, 58, 43)
LARANJA = (224, 123, 36)
AMARELO = (242, 194, 48)
AZUL = (32, 83, 110)
CINZA = (60, 67, 74)


def fonte(nome, tam):
    caminhos = [
        f"/usr/share/fonts/truetype/dejavu/{nome}",
        f"/usr/share/fonts/truetype/liberation/{nome}",
    ]
    for c in caminhos:
        if os.path.exists(c):
            return ImageFont.truetype(c, tam)
    return ImageFont.load_default()


def cordao(d, y):
    for i in range(0, W, 40):
        d.polygon([(i, y + 20), (i + 20, y), (i + 40, y), (i + 20, y + 20)], fill=VERMELHO)
        d.polygon([(i + 20, y + 20), (i + 40, y), (i + 60, y), (i + 40, y + 20)], fill=PAPEL)
    d.line([(0, y), (W, y)], fill=TINTA, width=3)
    d.line([(0, y + 20), (W, y + 20)], fill=TINTA, width=3)


def alvo(d, cx, cy, r):
    for raio, cor in [(r, PAPEL), (int(r * 0.72), VERMELHO), (int(r * 0.46), PAPEL), (int(r * 0.2), VERMELHO)]:
        d.ellipse([cx - raio, cy - raio, cx + raio, cy + raio], fill=cor, outline=TINTA, width=2)


def predio(d, x, y, w, h, rotulo, falha):
    d.rectangle([x, y, x + w, y + h], fill=(232, 221, 196), outline=TINTA, width=3)
    for wy in range(y + 12, y + h - 50, 26):
        for wx in range(x + 10, x + w - 18, 30):
            d.rectangle([wx, wy, wx + 16, wy + 14], fill=(140, 175, 200), outline=TINTA, width=1)
    alvo(d, x + w // 2, y + h - 52, 30)
    f = fonte("DejaVuSansMono-Bold.ttf", 11)
    d.rectangle([x + 6, y + h - 18, x + w - 6, y + h - 2], fill=PAPEL)
    d.text((x + w // 2, y + h - 10), f"{rotulo} · {falha}", font=f, fill=TINTA, anchor="mm")


def cena(angulo_graus, tremor=0):
    img = Image.new("RGB", (W, H), CEU)
    d = ImageDraw.Draw(img)
    d.rectangle([0, 300, W, H], fill=CHAO)
    # entulho no chão
    for i in range(28):
        x = (i * 97) % W
        y = 392 + (i * 31) % 40
        d.polygon([(x, y), (x + 16, y - 7), (x + 30, y)], fill=(150, 128, 92), outline=TINTA)
    # prédios-alvo (réplicas)
    predio(d, 36, 196 + tremor, 138, 196, "réplica 1", "latência")
    predio(d, 196, 168, 138, 224, "réplica 2", "erros")
    predio(d, 640, 184 - tremor, 138, 208, "réplica 3", "queda")
    # guindaste
    d.rectangle([486, 96, 502, 392], fill=LARANJA, outline=TINTA, width=3)
    for y in range(110, 390, 34):
        d.line([(486, y), (502, y + 20)], fill=TINTA, width=2)
    d.rectangle([356, 82, 560, 98], fill=LARANJA, outline=TINTA, width=3)
    d.line([(494, 82), (366, 96)], fill=TINTA, width=2)
    d.rectangle([452, 392, 538, 408], fill=CINZA, outline=TINTA, width=3)
    # cabo + bola de demolição balançando a partir do braço
    px, py, comp = 392, 98, 150
    a = math.radians(angulo_graus)
    bx, by = px + comp * math.sin(a), py + comp * math.cos(a)
    d.line([(px, py), (bx, by)], fill=TINTA, width=4)
    d.ellipse([bx - 42, by - 42, bx + 42, by + 42], fill=CINZA, outline=TINTA, width=4)
    d.ellipse([bx - 26, by - 30, bx - 4, by - 12], fill=(154, 163, 171))
    # placa da obra
    d.rectangle([28, 34, 452, 128], fill=PAPEL, outline=TINTA, width=4)
    d.text((44, 46), "ARA 730 · CHAOS TESTING", font=fonte("DejaVuSansMono-Bold.ttf", 25), fill=TINTA)
    d.text((44, 80), "parque de demolição controlada", font=fonte("DejaVuSans.ttf", 16), fill=AZUL)
    d.text((44, 102), "alvo: api-pedidos · seed 730 · simulação local", font=fonte("DejaVuSansMono.ttf", 13), fill=TINTA)
    # placa de perigo
    d.rectangle([560, 36, 792, 76], fill=AMARELO, outline=TINTA, width=3)
    d.text((676, 56), "⚠ DEMOLIÇÃO SIMULADA", font=fonte("DejaVuSansMono-Bold.ttf", 16), fill=TINTA, anchor="mm")
    # quadro de resultados (valores reais da demo)
    d.rectangle([344, 316, 636, 424], fill=PAPEL, outline=TINTA, width=3)
    linhas = [
        ("disp. 99,55% (SLO 99,50%)", AZUL),
        ("p95 224,5 ms · erro 0,45%", AZUL),
        ("queima 91,0% do orçamento", (180, 90, 18)),
        ("veredito: CONFIRMADA", (30, 107, 58)),
    ]
    for i, (txt, cor) in enumerate(linhas):
        d.text((358, 330 + i * 24), txt, font=fonte("DejaVuSansMono-Bold.ttf", 14), fill=cor)
    cordao(d, 0)
    cordao(d, H - 20)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(-14).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = []
    for i in range(12):
        ang = -26 + 52 * (i / 11) if i < 6 else 26 - 52 * ((i - 6) / 5)
        tremor = 2 if i in (5, 6) else 0
        quadros.append(cena(ang, tremor))
    quadros[0].save(
        os.path.join(RAIZ, "assets", "demo.gif"),
        save_all=True,
        append_images=quadros[1:],
        duration=160,
        loop=0,
    )
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
