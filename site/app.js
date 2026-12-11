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
  prepararConcelhos(valores.get("concelho"));
  mostrar();
}
function mostrar() {
  prepararConcelhos(campos.concelho.value);
  const parametros = new URLSearchParams(new FormData(el('filtros')));
  history.replaceState(null,'','?' + parametros);
  const zona = campos.zona.value;
  const candidatos = lotes.filter(i => (!apenasFavoritos || favoritos.has(i.referencia))
    && normal([i.titulo,i.referencia,i.moradaConcelho].join(' ')).includes(normal(campos.texto.value))
    && (!campos.limite.value || (i.valorMinimo != null && i.valorMinimo <= Number(campos.limite.value))));
  const itens = candidatos.filter(i => (!zona || normal(i.moradaDistrito) === normal(zona)) && (!campos.concelho.value || normal(i.moradaConcelho) === normal(campos.concelho.value)));
  atualizarMapa(candidatos);
  const reducao = i => i.valorBase > 0 && i.valorMinimo != null ? 1-i.valorMinimo/i.valorBase : -Infinity;
  itens.sort((a,b) => campos.ordem.value === 'preco' ? (a.valorMinimo ?? Infinity)-(b.valorMinimo ?? Infinity)
    : campos.ordem.value === 'desconto' ? reducao(b)-reducao(a) : String(a.dataFim).localeCompare(String(b.dataFim)));
  el('contagem').textContent = (apenasFavoritos ? 'A acompanhar · ' : '') + itens.length + (itens.length === 1 ? ' imóvel' : ' imóveis');
  const minimos = itens.map(i=>i.valorMinimo).filter(Number.isFinite).sort((a,b)=>a-b);
  const meio = Math.floor(minimos.length/2);
  const mediana = minimos.length ? (minimos[meio]+minimos[Math.floor((minimos.length-1)/2)])/2 : null;
  const kpis = [['Imóveis na seleção',itens.length],['Distritos com imóveis',new Set(itens.map(i=>i.moradaDistrito).filter(Boolean)).size],
    ['Menor valor mínimo',euros(minimos[0])],['Mediana dos mínimos',euros(mediana)]];
  el('indicadores').replaceChildren();
  for(const [nome,valor] of kpis) {
    const bloco=elemento('div','',el('indicadores'));
    elemento('small',nome,bloco);
    elemento('strong',valor,bloco);
  }
  let pagina = 0;
  function desenharPagina() {
    const inicio = pagina * 25;
    el('lista').replaceChildren();
    for (const i of itens.slice(inicio,inicio+25)) {
      const linha=elemento('tr','',el('lista'));
      const primeira=elemento('td','',linha);
      const abrirFicha=elemento('button',i.titulo,primeira);
      abrirFicha.onclick=()=>abrir(i);
      elemento('small',i.referencia,primeira);
      elemento('td',i.moradaConcelho||'Por confirmar',linha);
      elemento('td',euros(i.valorMinimo),linha);
      elemento('td',euros(i.lanceAtual),linha);
      elemento('td',i.dataFim?i.dataFim.slice(0,10).split('-').reverse().join('/'):'Por confirmar',linha);
    }
    if(!itens.length) elemento('td','Sem imóveis para esta seleção.',elemento('tr','',el('lista'))).colSpan=5;
    el('pagina').textContent=itens.length ? (inicio+1)+'–'+Math.min(inicio+25,itens.length)+' de '+itens.length : '0 resultados';
    el('anterior').disabled=pagina===0;
    el('seguinte').disabled=inicio+25>=itens.length;
  }
  el('anterior').onclick=()=>{pagina--;desenharPagina();};
  el('seguinte').onclick=()=>{pagina++;desenharPagina();};
  desenharPagina();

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
  const [dados,zonas] = await Promise.all(['/api/catalogo','territorio.json'].map(async url=>(await fetch(url)).json()));
  lotes=dados.lotes;
  el('estado').textContent = dados.atualizado ? 'e-Leilões · Última recolha: '+new Date(dados.atualizado).toLocaleString('pt-PT') : 'Ainda sem recolha. Execute o comando indicado no manual.';
  iniciarMapa(zonas);
  for(const nome of [...new Set([...zonas.distritos.map(f=>f.properties.nome), ...lotes.map(i=>i.moradaDistrito).filter(Boolean)])].sort((a,b)=>a.localeCompare(b,'pt'))) campos.zona.add(new Option(nome,nome));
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
