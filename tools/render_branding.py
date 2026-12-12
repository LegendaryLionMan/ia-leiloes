"""Renderizar o cabeçalho do README a 2240 × 720 com a cartografia do painel."""

import json
from pathlib import Path

from playwright.sync_api import sync_playwright

RAIZ = Path(__file__).resolve().parents[1]
DESTINO = RAIZ / "04. Documentation" / "header-banner.png"


def mapa():
    limites = json.loads((RAIZ / "site/territorio.json").read_bytes())
    elementos = []
    paleta = ("#20685c", "#43846d", "#2e7e69", "#619f79", "#3c937c")
    for n, zona in enumerate(limites["distritos"]):
        g = zona["geometry"]
        poligonos = (
            g["coordinates"] if g["type"] == "MultiPolygon" else [g["coordinates"]]
        )
        cor = paleta[n % len(paleta)]
        if zona["properties"]["nome"] in {"Faro", "Porto", "Lisboa"}:
            cor = "#b9dc83"
        for poligono in poligonos:
            pontos = " ".join(
                f"{828 + (x + 8) * 43:.1f},{19 + (42.15 - y) * 60:.1f}"
                for x, y in poligono[0]
            )
            elementos.append(
                f'<polygon points="{pontos}" fill="{cor}" stroke="#b3e5bf" stroke-width=".65"/>'
            )
    for nome, x, y, d in [
        ("Porto", 801, 78, 153),
        ("Lisboa", 783, 224, -108),
        ("Faro", 829, 320, 121),
    ]:
        ancora = "start" if d > 0 else "end"
        apoio = x + d + (9 if d > 0 else -9)
        elementos.append(f"""<path d="M{x} {y}h{d}" stroke="#d9efaa" stroke-width="1.2"/>
          <circle cx="{x}" cy="{y}" r="10" fill="#effaaa55"/>
          <circle cx="{x}" cy="{y}" r="5" fill="#102c29" stroke="#e1ff9e" stroke-width="2.5"/>
          <text x="{apoio}" y="{y + 5}" text-anchor="{ancora}" fill="#f4f8dd" font-size="14">{nome}</text>""")
    return "".join(elementos)


def renderizar(destino=DESTINO):
    cfg = json.loads((RAIZ / "tools/branding.json").read_bytes())
    with sync_playwright() as motor:
        navegador = motor.chromium.launch()
        pagina = navegador.new_page(
            viewport={"width": 1120, "height": 360}, device_scale_factor=2
        )
        pagina.set_content(
            """<!doctype html><html lang="pt-PT"><meta charset="utf-8">
        <style>
          html,body {height:100%}
          body {margin:0;color:#f4f5eb;font:500 16px 'Segoe UI',system-ui,sans-serif;
            background:radial-gradient(ellipse 42% 110% at 79% 50%,#194c40,#0b2724 95%);}
          svg {position:absolute;inset:0;width:100%;height:100%}
          section {position:absolute;top:41px;left:56px;width:564px}
          b {font-size:12px;letter-spacing:.18em;color:#acd4c3;white-space:pre}
          b:before {content:"";display:inline-block;width:28px;margin-right:11px;vertical-align:middle;border-top:2px solid #dbfc91}
          h1 {font:normal 87px/1.11 Georgia,'DejaVu Serif',serif;margin:11px 0 7px;letter-spacing:-.035em}
          h1 span {color:#daf594}
          h2 {font-size:23px;margin:0;letter-spacing:-.02em}
          p {color:#c3d7cc;max-width:476px;font-size:17px;line-height:1.45;margin:9px 0 21px}
          small {display:inline-block;margin-right:8px;padding:6px 13px;border:1px solid #518274;border-radius:20px;font-size:13px}
          small:last-of-type {background:#d9f596;color:#133b29;font-weight:700}
        </style>
        <svg viewBox="0 0 1120 360"><defs>
          <pattern id="g" width="32" height="32" patternUnits="userSpaceOnUse">
          <path d="M0 32V0H32" fill="none" stroke="#83c9af" stroke-opacity=".18"/></pattern>
          <linearGradient id="fade"><stop stop-color="#0b2724"/><stop offset="1" stop-color="#0b2724" stop-opacity="0"/></linearGradient>
        </defs>
        <rect width="1120" height="360" fill="url(#g)"/>
        <rect width="710" height="360" fill="url(#fade)"/>
        <g stroke="#b2e6cc" stroke-opacity=".18" fill="none" stroke-dasharray="3 5">
          <circle cx="828" cy="183" r="140"/><circle cx="828" cy="183" r="215"/>
        </g>"""
            + mapa()
            + """</svg>
        <section><b></b><h1></h1><h2></h2><p></p></section></html>"""
        )
        pagina.evaluate(
            """cfg => {
          const el=q=>document.querySelector(q);
          el('b').textContent=cfg.eyebrow;
          el('h1').textContent=cfg.title_white+' ';
          const nome=document.createElement('span');
          nome.textContent=cfg.title_gold;
          el('h1').append(nome);
          el('h2').textContent=cfg.subtitle;
          el('p').textContent=cfg.description;
          for(const s of [...cfg.pills,'v'+cfg.version]){
            const no=document.createElement('small');
            no.textContent=s;el('section').append(no);
          }
        }""",
            cfg,
        )
        pagina.screenshot(path=str(destino))
        navegador.close()


if __name__ == "__main__":
    renderizar()
