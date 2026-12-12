'use strict';
const pacote = document.getElementById('pacote')
  ? JSON.parse(document.getElementById('pacote').textContent)
  : null;
let territorio,
  concelhosPorDistrito,
  mapa,
  contornos,
  ruas,
  ultimoEnquadramento,
  distritoOpcoes,
  distritoDesenhado;
const paleta = ['#bddfc4', '#78b49c', '#36886f', '#176047', '#073f34'];
async function carregarMapa() {
  if (pacote) return pacote.limites;
  const estilo = document.createElement('link');
  estilo.rel = 'stylesheet';
  estilo.href = 'leaflet/leaflet.css';
  const biblioteca = document.createElement('script');
  biblioteca.src = 'leaflet/leaflet.js';
  const [limites] = await Promise.all([
    fetch('territorio.json').then((r) => r.json()),
    ...[estilo, biblioteca].map(
      (recurso) =>
        new Promise((resolve, reject) => {
          recurso.onload = resolve;
          recurso.onerror = reject;
          document.head.append(recurso);
        }),
    ),
  ]);
  return limites;
}

function iniciarMapa(dados) {
  territorio = dados;
  mapa = L.map('mapa', {
    zoomControl: false,
    attributionControl: false,
    zoomAnimation: !matchMedia('(prefers-reduced-motion: reduce)').matches,
    minZoom: 5,
    maxZoom: 16,
    zoomSnap: 0.25,
  });
  L.control
    .zoom({ zoomInTitle: 'Aproximar', zoomOutTitle: 'Afastar' })
    .addTo(mapa);
  L.control.scale({ imperial: false }).addTo(mapa);
  L.control.attribution({ prefix: false }).addTo(mapa);
  ruas = L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
    attribution:
      '© <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>',
    maxZoom: 19,
  });
  const alternar = document.createElement('button');
  alternar.textContent = 'Mostrar ruas';
  alternar.setAttribute('aria-pressed', 'false');
  if (!pacote) el('mapa').after(alternar);
  alternar.onclick = () => {
    if (mapa.hasLayer(ruas)) mapa.removeLayer(ruas);
    else ruas.addTo(mapa);
    alternar.textContent = mapa.hasLayer(ruas)
      ? 'Ocultar ruas'
      : 'Mostrar ruas';
    alternar.setAttribute('aria-pressed', String(mapa.hasLayer(ruas)));
  };
  el('continente').onclick = () => {
    campos.zona.value = '';
    campos.concelho.value = '';
    ultimoEnquadramento = null;
    mostrar();
  };
  el('metrica').onchange = () => atualizarMapa(candidatos);
  new ResizeObserver(() => mapa.invalidateSize()).observe(el('mapa'));
}
function prepararConcelhos(escolha) {
  if (!concelhosPorDistrito) return;
  const distrito = campos.zona.value;
  if (distritoOpcoes !== distrito) {
    distritoOpcoes = distrito;
    campos.concelho.replaceChildren(new Option('Todos os concelhos', ''));
    const codigo = normal(distrito);
    const unicos = new Map();
    for (const nome of concelhosPorDistrito[distrito] || []) {
      unicos.set(normal(nome), nome);
    }
    for (const i of lotes) {
      if (i.distrito === codigo && i.concelho && !unicos.has(i.concelho))
        unicos.set(i.concelho, i.moradaConcelho);
    }
    const nomes = [...unicos.values()];
    for (const nome of nomes.sort((a, b) => a.localeCompare(b, 'pt')))
      campos.concelho.add(new Option(nome, nome));
    campos.concelho.disabled = !distrito;
  }
  campos.concelho.value = escolha || '';
  if (campos.concelho.selectedIndex < 0) campos.concelho.selectedIndex = 0;
}
function indicador(itens, metrica) {
  if (metrica === 'total') return itens.length || null;
  const precos = itens.filter((i) => i.valorMinimo != null);
  if (metrica === 'preco')
    return precos.length ? Math.min(...precos.map((i) => i.valorMinimo)) : null;
  const reducoes = precos
    .filter((i) => i.valorBase > 0)
    .map((i) => 100 * (1 - i.valorMinimo / i.valorBase));
  return reducoes.length ? Math.max(...reducoes) : null;
}
function atualizarMapa(candidatos) {
  if (!mapa) return;
  const distrito = campos.zona.value,
    concelho = campos.concelho.value,
    metrica = el('metrica').value;
  const codigo = normal(distrito);
  const zonas = distrito
    ? territorio.concelhos.filter(
        (f) => normal(f.properties.distrito) === codigo,
      )
    : territorio.distritos;
  const grupos = new Map();
  for (const i of candidatos) {
    if (distrito && i.distrito !== codigo) continue;
    const chave = distrito ? i.concelho : i.distrito;
    if (!grupos.has(chave)) grupos.set(chave, []);
    grupos.get(chave).push(i);
  }
  const valores = new Map(
    zonas.map((f) => [
      f.properties.nome,
      indicador(grupos.get(normal(f.properties.nome)) || [], metrica),
    ]),
  );
  const serie = [...valores.values()].filter((v) => v !== null);
  const min = Math.min(...serie),
    max = Math.max(...serie);
  function formato(v) {
    if (v == null) return 'Sem dados';
    if (metrica === 'preco') return euros(v);
    if (metrica === 'reducao')
      return v.toLocaleString('pt-PT', { maximumFractionDigits: 1 }) + ' %';
    return v + (v === 1 ? ' imóvel' : ' imóveis');
  }
  if (distritoDesenhado !== distrito) {
    if (contornos) contornos.remove();
    contornos = L.geoJSON(zonas, {
      onEachFeature: (f, camada) => {
        const nome = f.properties.nome;
        camada.bindTooltip(nome, { sticky: true });
        camada.on('click', () => {
          if (distrito) campos.concelho.value = nome;
          else campos.zona.value = nome;
          mostrar();
        });
      },
    }).addTo(mapa);
    distritoDesenhado = distrito;
  }
  contornos.eachLayer((camada) => {
    const nome = camada.feature.properties.nome;
    const v = valores.get(nome);
    const pos = max > min ? (v - min) / (max - min) : 0.5;
    camada.setStyle({
      color: nome === concelho ? '#c77716' : '#64897c',
      weight: nome === concelho ? 4 : 1,
      fillOpacity: 0.8,
      fillColor:
        v == null
          ? '#e0e4db'
          : paleta[Math.round(4 * (metrica === 'preco' ? 1 - pos : pos))],
    });
    camada.setTooltipContent(nome + ' · ' + formato(v));
  });
  const enquadramento = distrito + '|' + concelho;
  if (ultimoEnquadramento !== enquadramento) {
    const alvo =
      contornos
        .getLayers()
        .find((c) => c.feature.properties.nome === concelho) || contornos;
    const limites = alvo.getBounds();
    if (limites.isValid())
      mapa.fitBounds(limites, { padding: [10, 10], animate: false });
    ultimoEnquadramento = enquadramento;
  }
  const classificacao = el('zonas-destaque');
  classificacao.replaceChildren();
  const ordenadas = [...valores]
    .filter(([, v]) => v != null)
    .sort((a, b) => (metrica === 'preco' ? a[1] - b[1] : b[1] - a[1]));
  for (const [nome, valor] of ordenadas.slice(0, 3)) {
    const botao = elemento(
      'button',
      nome + ' · ' + formato(valor),
      classificacao,
    );
    botao.onclick = () => {
      if (distrito) campos.concelho.value = nome;
      else campos.zona.value = nome;
      mostrar();
    };
  }
  el('regiao').textContent = concelho || distrito || 'Portugal continental';
  el('legenda').textContent = serie.length
    ? 'Claro → escuro · ' +
      formato(metrica === 'preco' ? max : min) +
      ' → ' +
      formato(metrica === 'preco' ? min : max) +
      ' · Cinzento: sem dados'
    : 'Sem valores para esta seleção';
  el('leitura').textContent = !zonas.length
    ? 'Zona fora da cobertura cartográfica.'
    : concelho
      ? concelho + ' · ' + formato(valores.get(concelho))
      : distrito
        ? 'Selecione um concelho para ver os imóveis.'
        : 'Selecione um distrito para explorar os concelhos.';
}
