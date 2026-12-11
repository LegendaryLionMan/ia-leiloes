'use strict';
const el = id => document.getElementById(id);
const campos = el('filtros').elements;
const euros = n => n == null ? 'Por confirmar' : n.toLocaleString('pt-PT',{style:'currency',currency:'EUR'});
const normal = s => String(s ?? '').normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
const favoritos = new Set(JSON.parse(localStorage.getItem('favoritos') || '[]'));
let lotes = [], apenasFavoritos = false;
function elemento(tag, texto, pai) {
  const no = document.createElement(tag);
  no.textContent = texto;
  pai.append(no);
  return no;
}
function aplicar(valores) {
  for (const nome of ['zona','texto','limite','ordem']) campos[nome].value = valores.get(nome) || (nome === 'ordem' ? 'fim' : '');
  mostrar();
}
function mostrar() {
  const parametros = new URLSearchParams(new FormData(el('filtros')));
  history.replaceState(null,'','?' + parametros);
  const zona = campos.zona.value;
  const itens = lotes.filter(i => (!apenasFavoritos || favoritos.has(i.referencia))
    && (!zona || normal(i.moradaDistrito) === normal(zona))
    && normal([i.titulo,i.referencia,i.moradaConcelho].join(' ')).includes(normal(campos.texto.value))
    && (!campos.limite.value || (i.valorMinimo != null && i.valorMinimo <= Number(campos.limite.value))));
  const reducao = i => i.valorBase > 0 && i.valorMinimo != null ? 1-i.valorMinimo/i.valorBase : -Infinity;
  itens.sort((a,b) => campos.ordem.value === 'preco' ? (a.valorMinimo ?? Infinity)-(b.valorMinimo ?? Infinity)
    : campos.ordem.value === 'desconto' ? reducao(b)-reducao(a) : String(a.dataFim).localeCompare(String(b.dataFim)));
  el('contagem').textContent = (apenasFavoritos ? 'A acompanhar · ' : '') + itens.length + (itens.length === 1 ? ' imóvel' : ' imóveis');
  el('lista').replaceChildren();
  if (!itens.length) elemento('p','Sem imóveis para esta seleção.',el('lista'));
  for (const i of itens) {
    const cartao = elemento('button','',el('lista'));
    cartao.className = 'cartao';
    elemento('small',i.moradaDistrito+' / '+i.moradaConcelho,cartao);
    elemento('strong',i.titulo,cartao);
    elemento('span','Valor mínimo · '+euros(i.valorMinimo),cartao);
    cartao.onclick = () => abrir(i);
  }
  document.querySelectorAll('#mapa path').forEach(p => p.classList.toggle('ativo',normal(p.dataset.zona) === normal(zona)));
}
function abrir(i) {
  const painel = document.querySelector('article');
  painel.replaceChildren();
  elemento('small',i.referencia,painel);
  elemento('h2',i.titulo,painel);
  elemento('p',i.moradaConcelho+' · '+i.moradaDistrito,painel);
  elemento('p','Base: '+euros(i.valorBase)+' · Mínimo: '+euros(i.valorMinimo)+' · Lance atual: '+euros(i.lanceAtual),painel);
  elemento('p','Fim anunciado: '+String(i.dataFim).replace('T',' '),painel);
  const link = elemento('a','Abrir anúncio no e-Leilões ↗',painel);
  link.href = 'https://www.e-leiloes.pt/eventos/'+encodeURIComponent(i.referencia.toLowerCase());
  link.target = '_blank'; link.rel = 'noopener';
  const guardar = elemento('button',favoritos.has(i.referencia)?'Deixar de acompanhar':'Acompanhar imóvel',painel);
  guardar.onclick = () => {
    if (favoritos.has(i.referencia)) favoritos.delete(i.referencia); else favoritos.add(i.referencia);
    localStorage.setItem('favoritos',JSON.stringify([...favoritos]));
    guardar.textContent = favoritos.has(i.referencia)?'Deixar de acompanhar':'Acompanhar imóvel'; mostrar();
  };
  elemento('h3','Até quanto posso licitar?',painel);
  const entradas = ['Renda mensal (€)','Meses de ocupação por ano','Despesas anuais (€)','Obras e encargos de aquisição (€)','Rentabilidade pretendida (%)'].map((nome,k)=>{
    const campo = elemento('input','',elemento('label',nome,painel));
    campo.type='number'; campo.min=0; campo.step='any'; campo.value=['','11','','','6'][k]; return campo;
  });
  entradas[1].max=12;
  const resultado = elemento('p','Preencha os pressupostos para calcular o lance máximo.',painel);
  painel.oninput = () => {
    const [r,m,d,c,t] = entradas.map(e=>e.valueAsNumber);
    resultado.textContent = entradas.every(e=>e.value && e.checkValidity()) && t>0 ?
      'Lance máximo estimado: '+euros(Math.max(0,(r*m-d)*100/t-c)) : 'Verifique os pressupostos.';
  };
  el('ficha').showModal();
}
async function iniciar() {
  const [dados,zonas] = await Promise.all(['/api/catalogo','distritos.json'].map(async url=>(await fetch(url)).json()));
  lotes=dados.lotes;
  el('estado').textContent = dados.atualizado ? 'Amostra e-Leilões · Recolha de '+new Date(dados.atualizado).toLocaleString('pt-PT') : 'Ainda sem recolha. Execute o comando indicado no manual.';
  const ns='http://www.w3.org/2000/svg', svg=document.createElementNS(ns,'svg');
  svg.setAttribute('viewBox','0 0 260 530'); el('mapa').append(svg);
  for (const zona of zonas) {
    const path=document.createElementNS(ns,'path');
    path.setAttribute('d',zona.tracado); path.dataset.zona=zona.nome; svg.append(path);
    const titulo=document.createElementNS(ns,'title'); titulo.textContent=zona.nome; path.append(titulo);
    path.onclick=()=>{campos.zona.value=campos.zona.value===zona.nome?'':zona.nome; mostrar();};
  }
  const nomes = new Set([...zonas.map(z=>z.nome),...lotes.map(i=>i.moradaDistrito).filter(Boolean)]);
  for(const nome of [...nomes].sort((a,b)=>a.localeCompare(b,'pt'))) campos.zona.add(new Option(nome,nome));
  aplicar(new URLSearchParams(location.search));
}
el('filtros').oninput=mostrar;
el('filtros').onsubmit=e=>e.preventDefault();
el('filtros').onreset=()=>setTimeout(mostrar,0);
el('explorar').onclick=()=>{apenasFavoritos=false;mostrar();};
el('favoritos').onclick=()=>{apenasFavoritos=true;mostrar();};
el('fechar').onclick=()=>el('ficha').close();
el('guardar').onclick=()=>{localStorage.setItem('pesquisa',location.search);el('recuperar').hidden=false;el('guardar').textContent='Pesquisa guardada';};
el('recuperar').hidden=!localStorage.getItem('pesquisa');
el('recuperar').onclick=()=>aplicar(new URLSearchParams(localStorage.getItem('pesquisa')));
iniciar().catch(()=>{el('estado').textContent='Falha ao carregar o catálogo. Volte a tentar.';});
