'use strict';
const motor = new WebAssembly.Instance(
  new WebAssembly.Module(new Uint8Array([/* PAINEL_WASM */])),
).exports;
const utf8 = new TextEncoder();
function enviarTexto(...partes) {
  const dados = utf8.encode(partes.map((s) => s.replaceAll('\0', ' ')).join('\0'));
  const inicio = motor.entrada(dados.length);
  new Uint8Array(motor.memory.buffer, inicio, dados.length).set(dados);
}
const valor = (n) => (Number.isFinite(n) ? n : NaN);
const opcional = (n) => (Number.isFinite(n) ? n : null);
const el = (id) => document.getElementById(id);
const ficheiro = location.protocol === 'file:';
const consulta = () => (ficheiro ? location.hash.slice(1) : location.search);
const campos = el('filtros').elements;
const normal = (s) =>
  String(s ?? '')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();
const dinheiro = new Intl.NumberFormat('pt-PT', {
  style: 'currency',
  currency: 'EUR',
  maximumFractionDigits: 2,
});
const numero = new Intl.NumberFormat('pt-PT', { maximumFractionDigits: 1 });
const euros = (n) => (Number.isFinite(n) ? dinheiro.format(n) : '—');
const pct = (n) => (Number.isFinite(n) ? numero.format(n) + ' %' : '—');
const colacao = new Intl.Collator('pt-PT', { numeric: true });
const favoritos = new Set(listaGuardada('favoritos', []));
const tabela = document.querySelector('.folha');
const tamanhos = {
  titulo: 300,
  local: 142,
  freguesia: 220,
  distrito: 134,
  modalidade: 162,
  tipo: 146,
  tipologia: 102,
  area: 130,
  desconto: 152,
  mercado: 136,
  minimoZona: 145,
  mediana: 144,
  fim: 128,
  variacao: 148,
  considerado: 152,
};
const direitas = new Set([
  'preco',
  'base',
  'lance',
  'variacao',
  'considerado',
  'area',
  'desconto',
  'metro',
  'mercado',
  'minimoZona',
  'mediana',
]);
const linhas = new Map();
let colunasAtuais = '';
let candidatos = [];
let catalogoOrdenado;
let colunaDoEndereco;

function listaGuardada(chave, alternativa) {
  try {
    const opcoes = JSON.parse(localStorage.getItem(chave));
    if (Array.isArray(opcoes)) return opcoes;
  } catch {
    localStorage.removeItem(chave);
  }
  return alternativa;
}
let lotes = [],
  itens = [],
  apenasFavoritos = false,
  pagina = 0,
  expandida = null,
  ordem = 'fim',
  sentido = 'asc';
let vista = 'leiloes';
function elemento(tag, texto, pai) {
  const no = document.createElement(tag);
  no.textContent = texto;
  pai.append(no);
  return no;
}
function atualizarTexto(no, valor) {
  if (no.textContent !== String(valor)) no.textContent = valor;
}
function preco(i) {
  return opcional(motor.preco(valor(i.valorMinimo), valor(i.lanceAtual)));
}
function reducao(i) {
  return opcional(motor.reducao(valor(i.valorMinimo), valor(i.valorBase)));
}
function data(s) {
  return s ? s.slice(0, 10).split('-').reverse().join('/') : '—';
}
function modalidade(i) {
  return (
    { 1: 'Leilão online', 2: 'Negociação particular' }[i.modalidadeId] || null
  );
}
function porMetro(i) {
  return opcional(motor.metro(valor(i.valorMinimo), valor(i.lanceAtual), valor(i.area)));
}
const colunas = {
  titulo: ['Imóvel', (i) => i.titulo],
  local: ['Concelho', (i) => i.moradaConcelho],
  freguesia: ['Freguesia', (i) => i.moradaFreguesia],
  distrito: ['Distrito', (i) => i.moradaDistrito],
  tipo: ['Tipo', (i) => i.subtipo],
  tipologia: ['Tipologia', (i) => i.tipologia],
  considerado: ['Preço comparado', preco, euros],
  variacao: [
    'Variação do lance',
    (i) =>
      Number.isFinite(i.anterior?.lanceAtual) && Number.isFinite(i.lanceAtual)
        ? i.lanceAtual - i.anterior.lanceAtual
        : null,
    euros,
  ],
  modalidade: ['Modalidade', modalidade],
  area: [
    'Área privativa',
    (i) => (i.area > 0 ? i.area : null),
    (n) => numero.format(n) + ' m²',
  ],
  base: ['Valor base', (i) => i.valorBase, euros],
  preco: ['Valor mínimo', (i) => i.valorMinimo, euros],
  lance: [
    'Lance atual',
    (i) => (i.lanceAtual > 0 ? i.lanceAtual : null),
    euros,
  ],
  desconto: ['Redução vs. base', reducao, pct],
  metro: ['Preço / m²', porMetro, euros],
  mediana: ['Mediana INE / m²', (i) => i.mercado?.taxa, euros],
  mercado: ['Desvio da zona', (i) => i.mercado?.desvio, pct],
  minimoZona: ['Ao mínimo / zona', (i) => i.mercado?.desvioMinimo, pct],
  fim: ['Encerramento', (i) => i.dataFim, data],
};
const vistas = {
  leiloes: ['preco', 'lance', 'desconto', 'local', 'fim'],
  mercado: ['mercado', 'metro', 'mediana', 'area', 'tipologia', 'minimoZona'],
  territorio: ['distrito', 'local', 'freguesia', 'tipo', 'modalidade'],
};
function visiveis() {
  let pessoal = listaGuardada('colunas-' + vista, vistas[vista]);
  if (colunaDoEndereco && !pessoal.includes(colunaDoEndereco))
    pessoal = [...pessoal, colunaDoEndereco];
  return [
    'titulo',
    ...pessoal.filter((k) => k !== 'titulo' && Object.hasOwn(colunas, k)),
  ];
}
function ordemDisponivel() {
  const chaves = visiveis();
  return chaves.includes(ordemInicial())
    ? ordemInicial()
    : chaves[1] || 'titulo';
}
function controlosColunas() {
  el('escolhas').replaceChildren();
  const ativos = visiveis();
  for (const [chave, [nome]] of Object.entries(colunas).slice(1)) {
    const label = elemento('label', '', el('escolhas'));
    const box = elemento('input', '', label);
    box.type = 'checkbox';
    box.checked = ativos.includes(chave);
    label.append(nome);
    box.onchange = () => {
      const novas = visiveis()
        .slice(1)
        .filter((k) => k !== chave);
      if (box.checked) novas.push(chave);
      colunaDoEndereco = null;
      localStorage.setItem('colunas-' + vista, JSON.stringify(novas));
      if (!box.checked && ordem === chave) ordenarPor(novas[0] || 'titulo');
      else desenhar();
    };
  }
  const repor = elemento('button', 'Repor colunas desta vista', el('escolhas'));
  repor.onclick = () => {
    colunaDoEndereco = null;
    localStorage.removeItem('colunas-' + vista);
    controlosColunas();
    if (!visiveis().includes(ordem)) ordenarPor(ordemInicial());
    else desenhar();
    el('colunas').open = false;
    el('colunas').querySelector('summary').focus();
  };
}
function ordemInicial() {
  return { mercado: 'mercado', territorio: 'local', leiloes: 'fim' }[vista];
}
function decrescente(chave) {
  return ['mercado', 'desconto', 'minimoZona'].includes(chave);
}
function guardarEndereco(params) {
  params.set('ordem', ordem);
  params.set('sentido', sentido);
  if ('?' + params !== consulta())
    history.replaceState(null, '', (ficheiro ? '#?' : '?') + params);
  const rotulo =
    localStorage.getItem('pesquisa') === consulta()
      ? 'Pesquisa guardada'
      : 'Guardar pesquisa';
  atualizarTexto(el('guardar'), rotulo);
}
function aplicar(p) {
  for (const k of ['texto', 'zona', 'limite']) campos[k].value = p.get(k) || '';
  prepararConcelhos(p.get('concelho'));
  vista = Object.hasOwn(vistas, p.get('vista')) ? p.get('vista') : 'leiloes';
  colunaDoEndereco = null;
  ordem = Object.hasOwn(colunas, p.get('ordem'))
    ? p.get('ordem')
    : ordemDisponivel();
  if (!visiveis().includes(ordem)) colunaDoEndereco = ordem;
  sentido =
    p.get('sentido') === 'desc' || (!p.has('sentido') && decrescente(ordem))
      ? 'desc'
      : 'asc';
  el('comparaveis').checked = p.get('comparaveis') === '1';
  controlosColunas();
  mostrar();
}
function mostrar(preservar = false) {
  prepararConcelhos(campos.concelho.value);
  if (preservar !== true) {
    pagina = 0;
    tabela.scrollTop = 0;
    recolherDetalhe();
  }
  const params = new URLSearchParams(new FormData(el('filtros')));
  params.set('vista', vista);
  const filtrarMercado = vista === 'mercado' && el('comparaveis').checked;
  if (filtrarMercado) params.set('comparaveis', '1');
  el('nota-mercado').hidden = vista !== 'mercado';
  guardarEndereco(params);
  const resumo = [
    campos.concelho.value || campos.zona.value,
    campos.texto.value,
    campos.limite.value && 'até ' + euros(Number(campos.limite.value)),
  ].filter(Boolean);
  el('ver-filtros').textContent = resumo.length
    ? 'Filtros · ' + resumo.join(' · ')
    : 'Filtros de pesquisa';
  const q = normal(campos.texto.value);
  const limite = campos.limite.value ? Number(campos.limite.value) : null;
  const distrito = normal(campos.zona.value);
  const concelho = normal(campos.concelho.value);
  // Ao escrever, filtrar a última ordenação completa mantém os empates e os valores em falta.
  const ordenados =
    catalogoOrdenado?.ordem === ordem && catalogoOrdenado.sentido === sentido;
  enviarTexto(distrito, concelho, q);
  motor.pesquisar(valor(limite), filtrarMercado, apenasFavoritos);
  candidatos = [];
  itens = [];
  for (const i of ordenados ? catalogoOrdenado.lotes : lotes) {
    const grupo = motor.selecionar(i.indice, favoritos.has(i.referencia));
    if (grupo) candidatos.push(i);
    if (grupo === 2) itens.push(i);
  }
  if (!el('atlas').hidden) atualizarMapa(candidatos);
  if (!ordenados) ordenar();
  pagina = Math.min(pagina, Math.max(0, Math.ceil(itens.length / 25) - 1));
  const kpis = [
    ['Imóveis na seleção', itens.length],
    [
      'Com referência de mercado',
      motor.comparaveis(),
    ],
    ['Menor valor mínimo', euros(motor.menor())],
    ['Mediana dos mínimos', euros(motor.mediana())],
  ];
  for (const [idx, [nome, valor]] of kpis.entries()) {
    let bloco = el('indicadores').children[idx];
    if (!bloco) {
      bloco = elemento('div', '', el('indicadores'));
      elemento('small', nome, bloco);
      elemento('strong', '', bloco);
    }
    atualizarTexto(bloco.lastChild, valor);
  }
  el('explorar').setAttribute('aria-pressed', String(!apenasFavoritos));
  el('favoritos').setAttribute('aria-pressed', String(apenasFavoritos));
  const legenda = apenasFavoritos
    ? 'Imóveis a acompanhar'
    : 'Catálogo de imóveis';
  atualizarTexto(el('contagem'), legenda);
  desenhar();
}
function ordenar() {
  const obter = colunas[ordem][1];
  itens.sort((a, b) => {
    const x = obter(a),
      y = obter(b);
    const desc = sentido === 'desc';
    const cmp = direitas.has(ordem)
      ? motor.ordenar(valor(x), valor(y), desc)
      : x == null || y == null
        ? Number(x == null) - Number(y == null)
        : colacao.compare(x, y) * (desc ? -1 : 1);
    return cmp || a.referencia.localeCompare(b.referencia);
  });
  if (itens.length === lotes.length)
    catalogoOrdenado = { ordem, sentido, lotes: itens };
}
function foto(i, pai) {
  if (pacote) return;
  if (i.capa?.includes('_Automaticas')) return;
  if (!/^files\/[^?#]+\.(jpe?g|png|webp)$/i.test(i.capa || '')) return;
  const caminho =
    'https://www.e-leiloes.pt/api/' +
    i.capa.split('/').map(encodeURIComponent).join('/');
  const link = elemento('a', '', pai);
  link.href = caminho;
  link.target = '_blank';
  link.rel = 'noopener noreferrer';
  link.className = 'abrir-foto';
  link.setAttribute('aria-label', 'Abrir fotografia de ' + i.referencia);
  const img = elemento('img', '', link);
  img.className = 'mini';
  img.alt = '';
  img.loading = 'lazy';
  img.decoding = 'async';
  img.referrerPolicy = 'no-referrer';
  img.onerror = () => link.remove();
  img.src = caminho;
}
function detalhes(i, pai, n) {
  const td = elemento('td', '', pai);
  td.colSpan = n;
  const painel = elemento('section', '', td);
  elemento('h3', i.titulo, painel);
  const dl = elemento('dl', '', painel);
  for (const [nome, valor] of [
    ['Referência', i.referencia],
    ['Concelho', i.moradaConcelho],
    ['Freguesia', i.moradaFreguesia],
    ['Modalidade', modalidade(i)],
    ['Área privativa', i.area > 0 ? numero.format(i.area) + ' m²' : null],
    ['Valor base', euros(i.valorBase)],
    ['Valor mínimo', euros(i.valorMinimo)],
    ['Lance atual', euros(i.lanceAtual)],
    ['Preço de comparação', euros(preco(i))],
    ['Referência estatística', euros(i.mercado?.referenciaZona)],
    ['Início', data(i.dataInicio)],
    [
      'Fim anunciado',
      i.dataFim && [data(i.dataFim), i.dataFim.slice(11, 16)].join(' '),
    ],
  ]) {
    const div = elemento('div', '', dl);
    elemento('dt', nome, div);
    elemento('dd', valor || 'Por confirmar', div);
  }
  if (i.mercado?.taxa) {
    elemento(
      'p',
      i.moradaConcelho +
        ' · ' +
        i.mercado.tipo +
        ' · ' +
        euros(i.mercado.taxa) +
        '/m² · 12 meses até ' +
        i.mercado.periodo +
        '. Desvio calculado sobre o maior entre mínimo e lance atual.',
      painel,
    );
    const fonte = elemento('a', 'Consultar indicador 0012241 do INE ↗', painel);
    fonte.href =
      'https://www.ine.pt/ine/json_indicador/pindica.jsp?op=2&varcd=0012241&lang=PT';
    fonte.target = '_blank';
    fonte.rel = 'noopener';
  } else
    elemento(
      'p',
      'Comparação com a zona: ' + (i.mercado?.motivo || 'sem dados') + '.',
      painel,
    );
  for (const [sinal, excerto] of Object.entries(i.sinais || {}))
    elemento('p', sinal + ' · «' + excerto + '»', painel);
  if (i.anterior) {
    elemento(
      'p',
      'Recolha anterior de ' +
        data(i.anterior.instante) +
        ' · Mínimo ' +
        euros(i.anterior.valorMinimo) +
        ' → ' +
        euros(i.valorMinimo) +
        ' · Lance ' +
        euros(i.anterior.lanceAtual) +
        ' → ' +
        euros(i.lanceAtual),
      painel,
    );
  }
}
function ordenarPor(chave) {
  if (ordem === chave) sentido = sentido === 'asc' ? 'desc' : 'asc';
  else sentido = decrescente(chave) ? 'desc' : 'asc';
  ordem = chave;
  pagina = 0;
  recolherDetalhe();
  ordenar();
  guardarEndereco(new URLSearchParams(consulta()));
  tabela.scrollTop = 0;
  desenhar();
}

function montarCabecalho(chaves) {
  linhas.clear();
  colunasAtuais = vista + ':' + chaves.join(',');
  tabela.scrollLeft = 0;
  const linha = el('cabecalho');
  linha.replaceChildren();
  let largura = 146;
  for (const chave of chaves) {
    const th = elemento('th', '', linha);
    th.scope = 'col';
    const tamanho = tamanhos[chave] || 136;
    largura += tamanho;
    if (chave !== 'titulo') th.style.width = tamanho + 'px';
    if (direitas.has(chave)) th.className = 'numero';
    const botao = elemento('button', colunas[chave][0], th);
    const seta = elemento('span', '', botao);
    seta.setAttribute('aria-hidden', 'true');
    botao.setAttribute('aria-label', 'Ordenar por ' + colunas[chave][0]);
    botao.dataset.ordem = chave;
    botao.onclick = () => ordenarPor(chave);
  }
  const acoes = elemento('th', 'Ações', linha);
  acoes.scope = 'col';
  acoes.style.width = '146px';
  tabela.querySelector('table').style.setProperty('--largura', largura + 'px');
}
function desenhar() {
  const chaves = visiveis();
  for (const b of document.querySelectorAll('[data-vista]'))
    b.setAttribute('aria-pressed', String(b.dataset.vista === vista));
  if (colunasAtuais !== vista + ':' + chaves.join(',')) montarCabecalho(chaves);
  for (const botao of el('cabecalho').querySelectorAll('button')) {
    const ativo = ordem === botao.dataset.ordem;
    if (ativo)
      botao.parentElement.setAttribute(
        'aria-sort',
        sentido === 'asc' ? 'ascending' : 'descending',
      );
    else botao.parentElement.removeAttribute('aria-sort');
    const seta = ativo ? (sentido === 'asc' ? '↑' : '↓') : '↕';
    atualizarTexto(botao.lastChild, seta);
  }
  const inicio = pagina * 25;
  const visiveisPagina = [];
  for (const i of itens.slice(inicio, inicio + 25)) {
    if (!linhas.has(i.referencia)) {
      if (linhas.size >= 100) linhas.delete(linhas.keys().next().value);
      linhas.set(i.referencia, criarLinha(i, chaves));
    }
    const linha = linhas.get(i.referencia);
    visiveisPagina.push(linha);
  }
  const lista = el('lista');
  const iguais =
    lista.children.length === visiveisPagina.length &&
    visiveisPagina.every((linha, idx) => linha === lista.children[idx]);
  if (!iguais) lista.replaceChildren(...visiveisPagina);
  if (expandida) {
    const linha = linhas.get(expandida);
    const item = itens.find((i) => i.referencia === expandida);
    if (item && linha?.isConnected) expandir(item, linha);
    else recolherDetalhe();
  }
  if (!itens.length)
    elemento(
      'td',
      'Sem imóveis para esta seleção.',
      elemento('tr', '', el('lista')),
    ).colSpan = chaves.length + 1;
  el('pagina').textContent = itens.length
    ? inicio +
      1 +
      '–' +
      Math.min(inicio + 25, itens.length) +
      ' de ' +
      itens.length +
      ' imóveis'
    : '0 imóveis';
  el('anterior').disabled = !pagina;
  el('seguinte').disabled = inicio + 25 >= itens.length;
}
function recolherDetalhe() {
  if (!expandida) return;
  el('lista').querySelector('.detalhes')?.remove();
  linhas
    .get(expandida)
    ?.querySelector('.titulo')
    .setAttribute('aria-expanded', 'false');
  expandida = null;
}
function expandir(i, tr) {
  expandida = i.referencia;
  tr.querySelector('.titulo').setAttribute('aria-expanded', 'true');
  const linha = document.createElement('tr');
  linha.className = 'detalhes';
  detalhes(i, linha, tr.cells.length);
  tr.after(linha);
}
function criarLinha(i, chaves) {
  const tr = document.createElement('tr');
  const td = elemento('td', '', tr);
  td.className = 'identidade';
  const ident = elemento('div', '', td);
  ident.className = 'ident';
  foto(i, ident);
  const texto = elemento('div', '', ident);
  const titulo = elemento('button', i.titulo || i.referencia, texto);
  titulo.className = 'titulo';
  titulo.setAttribute('aria-expanded', String(expandida === i.referencia));
  titulo.onclick = () => {
    const abrir = expandida !== i.referencia;
    recolherDetalhe();
    if (abrir) expandir(i, tr);
  };
  elemento(
    'small',
    [i.referencia, vista === 'mercado' ? i.moradaConcelho : null]
      .filter(Boolean)
      .join(' · '),
    texto,
  );
  const sinal = Object.keys(i.sinais || {})[0];
  if (sinal) {
    const indicio = elemento('small', sinal, texto);
    indicio.className = 'indicio';
    indicio.title = i.sinais[sinal];
  }
  for (const chave of chaves.slice(1)) {
    const [, obter, formatar] = colunas[chave];
    const val = obter(i);
    const cel = elemento(
      'td',
      val == null ? '—' : formatar ? formatar(val) : val,
      tr,
    );
    if (val == null) cel.className = 'ausente';
    if (chave === 'fim' && val?.includes('T'))
      elemento('small', val.slice(11, 16), cel);
    if (chave === 'local' && i.moradaDistrito)
      elemento('small', i.moradaDistrito, cel);
    if (chave === 'mercado') {
      cel.className =
        val == null
          ? 'ausente'
          : val >= 0
            ? 'positivo valor'
            : 'negativo valor';
      if (val == null) cel.title = i.mercado?.motivo || 'Sem dados';
      else {
        const marca = elemento('span', pct(val), cel);
        cel.replaceChildren(marca);
        marca.className = 'margem';
      }
    }
    if (chave === 'preco') {
      cel.classList.add('valor');
      if (!chaves.includes('base') && i.valorBase > 0)
        elemento('small', 'Base ' + euros(i.valorBase), cel);
    }
    if (chave === 'mercado' && val != null && !chaves.includes('considerado'))
      elemento('small', euros(i.mercado.preco), cel);
    if (direitas.has(chave)) cel.classList.add('numero');
  }
  const acoes = elemento('td', '', tr);
  const guardar = elemento('button', '', acoes);
  guardar.className = 'seguir';
  function assinalar() {
    const ativo = favoritos.has(i.referencia);
    guardar.textContent = ativo ? '★' : '☆';
    guardar.setAttribute('aria-pressed', String(ativo));
    guardar.setAttribute(
      'aria-label',
      (ativo ? 'Deixar de acompanhar ' : 'Acompanhar ') + i.referencia,
    );
  }
  assinalar();
  guardar.onclick = () => {
    if (favoritos.has(i.referencia)) favoritos.delete(i.referencia);
    else favoritos.add(i.referencia);
    localStorage.setItem('favoritos', JSON.stringify([...favoritos]));
    assinalar();
    if (apenasFavoritos) mostrar(true);
  };
  if (pacote?.dados.demonstracao) {
    const ver = elemento('button', 'Detalhes', acoes);
    ver.className = 'ver-exemplo';
    ver.onclick = () => titulo.click();
    return tr;
  }
  const link = elemento('a', 'Anúncio ↗', acoes);
  link.className = 'acao';
  link.href =
    'https://www.e-leiloes.pt/evento/' + encodeURIComponent(i.referencia);
  link.target = '_blank';
  link.rel = 'noopener';
  return tr;
}
async function iniciar() {
  const [dados, zonas] = pacote
    ? [pacote.dados, pacote.zonas]
    : await Promise.all([
        fetch('/api/catalogo').then((r) => r.json()),
        fetch('/api/zonas')
          .then((r) => r.json())
          .catch(() => ({})),
      ]);
  if (!Object.keys(zonas).length) {
    el('ver-mapa').disabled = true;
    el('ver-mapa').textContent = 'Mapa indisponível';
  }
  lotes = dados.lotes;
  for (const i of lotes) {
    i.distrito = normal(i.moradaDistrito);
    i.concelho = normal(i.moradaConcelho);
    const pesquisa = normal(
      [
        i.titulo,
        i.referencia,
        i.moradaConcelho,
        i.moradaDistrito,
        i.moradaFreguesia,
        i.subtipo,
        i.tipologia,
      ].join(' '),
    );
    enviarTexto(i.distrito, i.concelho, pesquisa);
    i.indice = motor.inserir(valor(i.valorMinimo), Number.isFinite(i.mercado?.desvio));
  }
  el('aviso-demo').hidden = !dados.demonstracao;
  el('estado').textContent = dados.demonstracao
    ? 'Exemplos interativos · Medianas municipais do INE'
    : dados.atualizado
      ? 'e-Leilões · Atualizado em ' +
        new Date(dados.atualizado).toLocaleString('pt-PT')
      : 'Catálogo local · Data de recolha indisponível';
  concelhosPorDistrito = zonas;
  for (const nome of [
    ...new Set([
      ...Object.keys(zonas),
      ...lotes.map((i) => i.moradaDistrito).filter(Boolean),
    ]),
  ].sort((a, b) => a.localeCompare(b, 'pt')))
    campos.zona.add(new Option(nome, nome));
  aplicar(new URLSearchParams(consulta()));
}
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && el('colunas').open) {
    el('colunas').open = false;
    el('colunas').querySelector('summary').focus();
  }
});
document.addEventListener('click', (e) => {
  if (!el('colunas').contains(e.target)) el('colunas').open = false;
});
el('comparaveis').onchange = mostrar;
el('ver-filtros').onclick = () => {
  const aberto = el('filtros').classList.toggle('aberto');
  el('ver-filtros').setAttribute('aria-expanded', String(aberto));
};
el('ver-mapa').onclick = async () => {
  const atlas = el('atlas');
  const botao = el('ver-mapa');
  if (!mapa) {
    botao.disabled = true;
    try {
      iniciarMapa(await carregarMapa());
    } catch {
      el('estado').textContent = 'Falha ao abrir o mapa. Tente novamente.';
      return;
    } finally {
      botao.disabled = false;
      botao.focus({ preventScroll: true });
    }
  }
  atlas.hidden = !atlas.hidden;
  botao.setAttribute('aria-expanded', String(!atlas.hidden));
  if (!atlas.hidden) {
    mapa.invalidateSize();
    ultimoEnquadramento = null;
    atualizarMapa(candidatos);
  }
};
el('anterior').onclick = () => {
  pagina--;
  recolherDetalhe();
  tabela.scrollTop = 0;
  desenhar();
};
el('seguinte').onclick = () => {
  pagina++;
  recolherDetalhe();
  tabela.scrollTop = 0;
  desenhar();
};
document.querySelectorAll('[data-vista]').forEach(
  (b) =>
    (b.onclick = () => {
      vista = b.dataset.vista;
      colunaDoEndereco = null;
      ordem = ordemDisponivel();
      sentido = decrescente(ordem) ? 'desc' : 'asc';
      controlosColunas();
      mostrar();
    }),
);
el('filtros').oninput = mostrar;
el('filtros').onsubmit = (e) => e.preventDefault();
el('filtros').onreset = () =>
  setTimeout(() => {
    el('comparaveis').checked = false;
    mostrar();
  }, 0);
el('explorar').onclick = () => {
  apenasFavoritos = false;
  mostrar();
};
el('favoritos').onclick = () => {
  apenasFavoritos = true;
  mostrar();
};
el('guardar').onclick = () => {
  localStorage.setItem('pesquisa', consulta());
  el('recuperar').hidden = false;
  el('guardar').textContent = 'Pesquisa guardada';
};
el('recuperar').hidden = !localStorage.getItem('pesquisa');
el('recuperar').onclick = () =>
  aplicar(new URLSearchParams(localStorage.getItem('pesquisa')));
iniciar().catch(
  () =>
    (el('estado').textContent =
      'Falha ao carregar o catálogo. Volte a tentar.'),
);
