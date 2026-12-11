# IA Leilões

Encontre imóveis em vendas públicas portuguesas, selecione uma zona e estime o lance máximo compatível com o seu objetivo de rentabilidade.

## Começar

Com Python 3.11 ou superior, execute na pasta do projeto:

```sh
python servidor.py recolher
python servidor.py servir
```

Abra http://127.0.0.1:8765. A recolha percorre as páginas anunciadas pela API até ao total comunicado e conserva os imóveis por referência, excluindo lotes terminados ou cancelados. O painel apresenta indicadores e uma tabela paginada de 25 imóveis. Repita o primeiro comando para atualizar e recarregue a página. Uma falha durante a consulta preserva a recolha anterior.

## Explorar

Selecione um distrito no mapa ou na lista. Pode combinar zona, concelho ou referência e valor mínimo máximo. Ordene pelo prazo, preço ou redução face ao valor base. Selecione o título de um imóvel na tabela para consultar o anúncio original, acompanhar o imóvel e simular um lance. Introduza as suas próprias estimativas de obras, impostos e despesas. Os favoritos e a última pesquisa guardada ficam neste navegador. O endereço permite recuperar os filtros.

## Desenvolvimento

Execute `python -m pip install pytest playwright`, `python -m playwright install chromium`, `python -m pytest` e `python tools/security_audit.py`. Consulte [a organização](docs/STRUCTURE-POLICY.md) e [o estado de implementação](docs/PROJETO.md).

A representação distrital deriva dos [limites CAOP disponibilizados em GeoJSON](https://github.com/nmota/caop_GeoJSON). Os polígonos representam distritos do continente. O catálogo identifica a localização comunicada pela fonte.

## Atlas imobiliário
Explore os 18 distritos e 278 concelhos do continente com zoom e arrastamento. Selecione a camada de quantidade, menor valor mínimo ou maior redução face à base. As três zonas em destaque acompanham os filtros ativos. O fundo de ruas opcional usa OpenStreetMap e requer Internet. A seleção de concelho fica guardada na ligação de pesquisa.

