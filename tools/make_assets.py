#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.
Cena: outdoor luminoso de praça à noite, marquise de lâmpadas que
alternam e contadores mecânicos cujos dígitos rolam até os valores
reais da demo (323.400 / 44.955 / 74.010)."""
import os, random
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
W, H = 820, 460

def fonte(tam, bold=False):
    caminhos = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if bold else
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for c in caminhos:
        if os.path.exists(c):
            return ImageFont.truetype(c, tam)
    return ImageFont.load_default()

def mono(tam):
    c = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
    return ImageFont.truetype(c, tam) if os.path.exists(c) else fonte(tam, True)

def contador(d, cx, y, rotulo, texto, progresso):
    d.text((cx, y), rotulo, font=mono(13), fill=(159, 176, 255), anchor="ma")
    larg = 27
    larguras = [12 if ch == "." else larg for ch in texto]
    total = sum(larguras) + 3 * (len(texto) - 1)
    x = cx - total // 2
    for ch, lw in zip(texto, larguras):
        if ch == ".":
            d.text((x + lw // 2, y + 52), ".", font=mono(28), fill=(255, 214, 10), anchor="ma")
        else:
            d.rounded_rectangle([x, y + 22, x + lw, y + 72], 6,
                                fill=(18, 18, 18), outline=(150, 150, 150), width=2)
            d.line([x + 2, y + 47, x + lw - 2, y + 47], fill=(70, 70, 70), width=2)
            alvo = int(ch)
            atual = int(round(alvo * progresso)) if progresso < 1 else alvo
            d.text((x + lw // 2, y + 30), str(atual), font=mono(30),
                   fill=(255, 255, 255), anchor="ma")
        x += lw + 3

def quadro(fase, progresso):
    img = Image.new("RGB", (W, H), (10, 13, 36))
    d = ImageDraw.Draw(img, "RGBA")
    for yy in range(H):  # céu noturno em degradê
        t = yy / H
        d.line([(0, yy), (W, yy)],
               fill=(int(43 - 33 * t), int(50 - 37 * t), int(104 - 68 * t)))
    random.seed(619)
    for _ in range(90):
        x, y = random.randrange(W), random.randrange(200)
        d.ellipse([x, y, x + 2, y + 2], fill=(219, 228, 255, 180))
    d.ellipse([716, 26, 762, 72], fill=(245, 240, 214))  # lua
    d.ellipse([704, 18, 748, 64], fill=(30, 36, 82))
    # Outdoor
    d.rounded_rectangle([46, 58, 774, 372], 18, fill=(23, 28, 66),
                        outline=(245, 179, 1), width=6)
    for i in range(24):  # marquise
        x = 72 + i * 29
        acesa = (i % 2) == fase
        cor = (255, 214, 10) if i % 2 == 0 else (255, 143, 163)
        if acesa:
            d.ellipse([x - 13, 66, x + 13, 92], fill=cor + (70,))
            d.ellipse([x - 7, 72, x + 7, 86], fill=cor)
        else:
            d.ellipse([x - 7, 72, x + 7, 86], fill=(92, 74, 18))
    d.text((410, 96), "PONTE SOCIAL", font=fonte(46, True),
           fill=(255, 233, 168), anchor="ma")
    d.text((410, 150), "métricas e posts num só lugar · outdoor nº 619",
           font=fonte(17), fill=(199, 205, 245), anchor="ma")
    contador(d, 190, 192, "ALCANCE", "323.400", progresso)
    contador(d, 410, 192, "ENGAJAMENTO", "44.955", progresso)
    contador(d, 632, 192, "SEGUIDORES", "74.010", progresso)
    d.rounded_rectangle([130, 292, 690, 348], 12, outline=(255, 214, 10), width=2)
    d.text((410, 302), "* Melhor post: “Praça à noite” (TikTok) — taxa 17,79%",
           font=fonte(19, True), fill=(255, 243, 214), anchor="ma")
    d.text((410, 326), "taxa geral 13,90% · seguidores 58.750 → 74.010 (+15.260)",
           font=mono(15), fill=(199, 205, 245), anchor="ma")
    # Postes, praça e banco
    for x in (150, 644):
        d.rectangle([x, 372, x + 26, 428], fill=(42, 46, 72))
    d.rectangle([0, 428, W, H], fill=(16, 20, 44))
    d.rectangle([300, 434, 520, 442], fill=(58, 63, 92))
    d.text((410, 444), "· BANCO DA PRAÇA · 127.0.0.1:6190 ·", font=mono(11),
           fill=(120, 130, 190), anchor="ma")
    return img

def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadro(0, 1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [quadro(i % 2, min(1.0, (i + 1) / 9)) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=260, loop=0)
    print("assets gerados: print.png + demo.gif (12 quadros, 820x460)")

if __name__ == "__main__":
    main()
