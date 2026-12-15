//! Interface web do ARA 615: um boletim telegráfico impresso com carimbo.

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 615 · Relatórios Programados</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;background:#3d3428;background-image:radial-gradient(#4a4033 1px,transparent 1px);
    background-size:22px 22px;font-family:'Courier New',Courier,monospace;color:#33261a;padding:34px 14px 48px}
  .folha{max-width:860px;margin:0 auto;background:#f5edd8;position:relative;
    padding:34px 44px 40px;box-shadow:0 24px 48px rgba(0,0,0,.55);
    background-image:repeating-linear-gradient(180deg,transparent 0 27px,rgba(138,51,36,.10) 27px 28px)}
  .folha:before,.folha:after{content:"";position:absolute;top:0;bottom:0;width:18px;
    background-image:radial-gradient(circle,#3d3428 5px,transparent 6px);background-size:18px 34px;background-repeat:repeat-y}
  .folha:before{left:6px}.folha:after{right:6px}
  .cabecalho{text-align:center;border-bottom:4px double #8a3324;padding-bottom:14px}
  .cabecalho .via{letter-spacing:.42em;font-size:12px;color:#8a3324}
  h1{margin:8px 0 2px;font-size:32px;letter-spacing:.10em;text-transform:uppercase}
  .cabecalho p{margin:2px 0;font-size:13px;color:#7a6547}
  .carimbo{position:absolute;top:118px;right:52px;width:132px;height:132px;border:4px solid #8a3324;
    border-radius:50%;color:#8a3324;display:flex;flex-direction:column;align-items:center;justify-content:center;
    transform:rotate(-13deg);opacity:.82;text-align:center;font-weight:bold;background:rgba(245,237,216,.55)}
  .carimbo .hora{font-size:24px}.carimbo small{font-size:10px;letter-spacing:.14em}
  h2{font-size:16px;letter-spacing:.22em;text-transform:uppercase;color:#8a3324;margin:26px 0 8px}
  table{width:100%;border-collapse:collapse;font-size:14px}
  td,th{padding:6px 8px;border-bottom:1px dashed #b9a678;text-align:left}
  th{color:#7a6547;font-size:12px;letter-spacing:.12em}
  .quando{font-weight:bold;white-space:nowrap}
  pre{background:rgba(255,252,242,.75);border:1px solid #b9a678;padding:14px;overflow-x:auto;
    font-size:13px;line-height:1.55;white-space:pre-wrap}
  .formulario{border:2px solid #33261a;padding:16px;margin-top:8px;background:rgba(255,252,242,.6)}
  label{font-size:12px;letter-spacing:.12em;text-transform:uppercase;color:#7a6547}
  textarea{width:100%;height:118px;background:#fffdf4;border:1px dashed #8a3324;padding:10px;
    font-family:inherit;font-size:12.5px;margin:6px 0 12px}
  .linha{display:flex;gap:12px;flex-wrap:wrap;align-items:center}
  input{background:#fffdf4;border:1px dashed #8a3324;padding:8px;font-family:inherit}
  button{background:#8a3324;color:#f5edd8;border:none;padding:11px 22px;font-family:inherit;
    font-size:14px;letter-spacing:.10em;cursor:pointer;text-transform:uppercase}
  button:active{transform:translateY(2px)}
  .rodape{text-align:center;color:#cbbfa3;font-size:12.5px;margin-top:20px;letter-spacing:.08em}
  @media(max-width:640px){.folha{padding:26px 30px}.carimbo{display:none}h1{font-size:24px}}
</style></head><body>
<main class="folha">
  <div class="cabecalho">
    <div class="via">· via telégrafo local ·</div>
    <h1>Relatórios Programados</h1>
    <p>ARA 615 — resumos no e-mail/chat, agendados na sua máquina</p>
    <p id="referencia">expedindo a demonstração…</p>
  </div>
  <div class="carimbo" aria-hidden="true"><small>próximo envio</small>
    <span class="hora" id="carimbo-hora">--:--</span><small id="carimbo-data">--/--</small></div>

  <h2>Agenda de expedição</h2>
  <table><thead><tr><th>quando</th><th>relatório</th><th>canal</th><th>destino</th></tr></thead>
  <tbody id="agenda"><tr><td colspan="4">carregando…</td></tr></tbody></table>

  <h2>Boletim do período</h2>
  <pre id="boletim">carregando…</pre>

  <h2>Despachar nova agenda</h2>
  <div class="formulario">
    <label for="conf">relatorios.conf — nome|frequencia|hora|dia|canal|destino|fonte|ativo</label>
    <textarea id="conf" spellcheck="false"></textarea>
    <div class="linha">
      <label for="ref">referência</label>
      <input id="ref" value="2026-12-15 06:00" size="17">
      <button id="calcular">Carimbar agenda</button>
      <button id="demo" style="background:#33261a">Boletim de exemplo</button>
    </div>
    <p style="font-size:12.5px;color:#7a6547">Tudo roda em 127.0.0.1:6150, sem nuvem. Destinos aparecem
    mascarados. Envio real só pela CLI, com URL indicada por você — esta página nunca envia.</p>
  </div>
</main>
<p class="rodape">SIMULAÇÃO LOCAL ROTULADA · NENHUM ENVIO REAL NESTA PÁGINA</p>
<script>
const $=id=>document.getElementById(id);
function desenhar(d){
  $('referencia').textContent='referência '+d.referencia+' · '+d.ativos+' de '+d.total+' relatórios ativos';
  $('agenda').innerHTML=d.agenda.map(i=>`<tr><td class="quando">${i.quando}<br><small>${i.dia_semana}</small></td>
    <td><b>${i.nome}</b><br><small>${i.frequencia}</small></td><td>${i.canal}</td><td>${i.destino_mascarado}</td></tr>`).join('');
  $('boletim').textContent=d.boletim;
  if(d.agenda.length){const q=d.agenda[0].quando;
    $('carimbo-hora').textContent=q.slice(11);$('carimbo-data').textContent=q.slice(8,10)+'/'+q.slice(5,7);}
}
async function demo(){const r=await fetch('/api/demo');desenhar(await r.json());}
$('demo').onclick=demo;
$('calcular').onclick=async()=>{
  const r=await fetch('/api/agenda',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({relatorios:$('conf').value,referencia:$('ref').value})});
  const d=await r.json();
  if(!r.ok){$('boletim').textContent='ERRO: '+d.erro;return;}
  desenhar(d);};
demo();
$('conf').value=['resumo-vendas|diaria|07:30|-|email|equipe@vendas.example|metricas.csv|sim',
 'estoque-semanal|semanal|08:00|segunda|chat|#estoque-123456|metricas.csv|sim',
 'fechamento-mensal|mensal|09:00|1|email|financeiro@empresa.example|metricas.csv|sim',
 'alertas-operacao|diaria|18:45|-|chat|#operacao-987654|metricas.csv|sim'].join('\n');
</script></body></html>
"#;
