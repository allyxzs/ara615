"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Desenha o boletim telegráfico impresso com o carimbo de horário; a
animação faz o carimbo descer e as linhas do boletim aparecerem.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parents[1]
LARG, ALT = 820, 460
LINHAS = [
    "vendas:  soma 9920  media 1417,14",
    "         variacao +45,8% (7 dias)",
    "pedidos: soma 342   media 48,86",
    "erros:   soma 25    media 3,57",
    "--------------------------------",
    "15/12 07:30 resumo-vendas",
    "      -> e••••@vendas.example",
    "15/12 18:45 alertas-operacao",
    "21/12 08:00 estoque-semanal",
    "01/01 09:00 fechamento-mensal",
]


def fonte(tamanho, negrito=False):
    candidatos = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for caminho in candidatos:
        if Path(caminho).exists():
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(quadro=12, total_quadros=12):
    img = Image.new("RGB", (LARG, ALT), (61, 52, 40))
    d = ImageDraw.Draw(img)
    for x in range(11, LARG, 22):
        for y in range(11, ALT, 22):
            d.ellipse([x - 1, y - 1, x + 1, y + 1], fill=(74, 64, 51))
    # folha do boletim com furos laterais
    d.rectangle([110, 26, 710, 434], fill=(245, 237, 216), outline=(150, 130, 95), width=2)
    for y in range(44, 430, 34):
        for x in (128, 692):
            d.ellipse([x - 6, y - 6, x + 6, y + 6], fill=(61, 52, 40))
    for y in range(120, 430, 28):
        d.line([(150, y), (670, y)], fill=(232, 216, 190), width=1)
    d.text((410, 44), "· VIA TELÉGRAFO LOCAL ·", font=fonte(12), fill=(138, 51, 36), anchor="ma")
    d.text((410, 62), "RELATÓRIOS PROGRAMADOS", font=fonte(27, True), fill=(51, 38, 26), anchor="ma")
    d.text((410, 96), "ARA 615 · boletim de 15/12/2026 06:00 (terça)",
           font=fonte(13), fill=(122, 101, 71), anchor="ma")
    d.line([(170, 116), (650, 116)], fill=(138, 51, 36), width=3)
    d.line([(170, 122), (650, 122)], fill=(138, 51, 36), width=1)
    visiveis = max(1, round(len(LINHAS) * quadro / total_quadros))
    for i, linha in enumerate(LINHAS[:visiveis]):
        cor = (138, 51, 36) if i == 4 else (51, 38, 26)
        d.text((180, 140 + i * 27), linha, font=fonte(15, i in (0, 5)), fill=cor)
    # carimbo descendo e assentando
    progresso = min(1.0, quadro / 8)
    escala = 1.55 - 0.55 * progresso
    cx, cy = 596, 356
    r = int(62 * escala)
    if quadro >= 3:
        carimbo = Image.new("RGBA", (2 * r + 8, 2 * r + 8), (0, 0, 0, 0))
        cd = ImageDraw.Draw(carimbo)
        alfa = int(90 + 130 * progresso)
        cd.ellipse([4, 4, 2 * r + 4, 2 * r + 4], outline=(138, 51, 36, alfa), width=max(2, int(4 * escala)))
        cd.ellipse([14, 14, 2 * r - 6, 2 * r - 6], outline=(138, 51, 36, alfa), width=2)
        cd.text((r + 4, r - int(30 * escala)), "PRÓXIMO", font=fonte(max(9, int(12 * escala)), True),
                fill=(138, 51, 36, alfa), anchor="ma")
        cd.text((r + 4, r - int(14 * escala)), "07:30", font=fonte(max(14, int(24 * escala)), True),
                fill=(138, 51, 36, alfa), anchor="ma")
        cd.text((r + 4, r + int(14 * escala)), "15/12", font=fonte(max(9, int(12 * escala)), True),
                fill=(138, 51, 36, alfa), anchor="ma")
        carimbo = carimbo.rotate(13, expand=True, resample=Image.BICUBIC)
        img.paste(carimbo, (cx - carimbo.width // 2, cy - carimbo.height // 2), carimbo)
    d = ImageDraw.Draw(img)
    d.text((410, 440), "", font=fonte(10), fill=(203, 191, 163), anchor="ma")
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena(12, 12).save(assets / "print.png")
    quadros = [cena(i, 12) for i in range(1, 13)]
    quadros[0].save(assets / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=180, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
