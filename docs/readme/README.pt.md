<!-- MarketWeft README · locale=pt -->

# MarketWeft

**0.418.0 · 0BSD**

**Idiomas da documentação**

[English](../../README.md) · [简体中文](../../docs/readme/README.zh-Hans.md) · [हिन्दी](../../docs/readme/README.hi.md) · [Español](../../docs/readme/README.es.md) · [العربية الفصحى](../../docs/readme/README.ar.md) · [Français](../../docs/readme/README.fr.md) · [বাংলা](../../docs/readme/README.bn.md)
**Português** · [Bahasa Indonesia](../../docs/readme/README.id.md) · [اردو](../../docs/readme/README.ur.md) · [Русский](../../docs/readme/README.ru.md) · [Deutsch](../../docs/readme/README.de.md) · [日本語](../../docs/readme/README.ja.md) · [Naijá](../../docs/readme/README.pcm.md)
[العربي المصري](../../docs/readme/README.arz.md) · [मराठी](../../docs/readme/README.mr.md) · [Tiếng Việt](../../docs/readme/README.vi.md) · [తెలుగు](../../docs/readme/README.te.md) · [Kiswahili](../../docs/readme/README.sw.md) · [Hausa](../../docs/readme/README.ha.md) · [Türkçe](../../docs/readme/README.tr.md)

<!-- section:01 -->
## O que o MarketWeft faz

MarketWeft é um terminal de pesquisa local para analistas, desenvolvedores e operadores. Abre arquivos OHLCV autorizados, exibe velas e volume, calcula SMA e EMA em ponto fixo e guarda a lista, o instrumento selecionado e os indicadores em IndexedDB. Após armazenar os recursos em cache, funciona sem conexão. As cotações e volumes fornecidos são sintéticos e dispensam conta.

O MarketWeft 0.307.0 disponibiliza o volume relativo da sessão via REST, WebSocket, gRPC e MCP somente leitura. MarketWeft 0.7.0 acrescenta a triagem do universo por retorno de preço com os dados conhecidos no instante da consulta. A reprodução por sessões inclui desdobramentos, dividendos em dinheiro, composição do universo e cancelamentos de listagem. O repositório traz um observador TypeScript somente leitura para o serviço independente trading-bot e um invólucro experimental Tauri. Feeds de fornecedores, ordens, instaladores assinados e hospedagem multiusuário permanecem no roteiro. O menu Indicators agora mostra as volatilidades de Garman–Klass e Rogers–Satchell como porcentagens por barra. Com janelas de duas barras, o exemplo incluído termina em 13,207976% e 13,417559%. [Garman–Klass · Rogers–Satchell](../chart-workspace.md#garmanklass-and-rogerssatchell-volatility) Em Recorded footprint, a demonstração mostra a cotação conhecida dois segundos após a execução e um markout de 1,0000005 por unidade. [Recorded trade markouts](../recorded-footprint.md#recorded-trade-markouts) O comando nativo e o SDK Python retornam os mesmos markouts e registros da cotação original que o terminal. [Native and Python markouts](../recorded-footprint.md#native-and-python-trade-markouts) REST, WebSocket, gRPC e MCP somente leitura retornam as mesmas páginas de markouts. [Trade markout service](../local-rest-research.md#recorded-trade-markouts) Indicators inclui volatilidade de Parkinson, Yang–Zhang, realizada e bipotência com períodos independentes e CSV de análise exato. [Rolling log volatility](../chart-workspace.md#rolling-log-volatility) Indicators inclui FRAMA, SuperSmoother, o filtro passa-alta de dois polos e o Roofing Filter, com configurações por painel e CSV de análise exato. [Adaptive and digital filters](../chart-workspace.md#adaptive-and-digital-filters) As ferramentas de desenho incluem curvas de Bézier quadráticas e cúbicas editáveis, com preço com sinal e hora UTC exatos no ponto médio. [Bézier curves](../chart-workspace.md#bézier-curves) A decomposição da amplitude das velas mostra os dois pavios, o corpo com sinal e a amplitude total, com CSV exato e cortes históricos independentes. [Candle range breakdown](../chart-workspace.md#candle-range-breakdown) O resíduo da regressão, o erro de previsão de um passo e o erro absoluto médio mostram valores com sinal, períodos iniciais separados e CSV exato. [Forecast error studies](../chart-workspace.md#regression-residual-and-forecast-errors) O aplicativo nativo usa Tauri 2.13 e GLib 0.22.11 da origem no Linux. [Native dependencies](../native-advisories.md#upstream-glib) O gráfico separa o gap de abertura e o corpo com sinal, com fechamento anterior exato e CSV reproduzível ao retroceder. [Gap and body contributions](../chart-workspace.md#gap-and-body-contributions) A reprodução histórica detecta barras internas e externas estritas nos fechamentos observados e exporta ambas as velas como evidência de alerta. [Inside and outside bars](../candlestick-patterns.md#inside-and-outside-bars) O filtro do universo conta, a cada corte, os membros em alta, em baixa ou estáveis e mostra quantos estão sem um preço de fechamento no horário exato. [Market breadth](../universe-screen.md#market-breadth) O comando nativo de pesquisa e o SDK Python retornam as mesmas contagens de amplitude e os preços de fechamento usados em cada corte. [Native and Python breadth](../research-universe-screen.md#native-and-python-market-breadth) REST, WebSocket, gRPC e MCP somente leitura podem incluir a amplitude do recorte inteiro em cada página de ativos classificados. [Market breadth transports](../local-rest-research.md#market-breadth-in-universe-pages) O histórico de amplitude traça os avanços líquidos acumulados com fechamentos consecutivos exatos e mantém no CSV os intervalos sem cobertura. [Market breadth history](../universe-screen.md#market-breadth-history) As linhas de conversão e base do Ichimoku traçam os pontos médios dos dois intervalos recentes, com períodos por painel e valores exatos com sinal no CSV. [Ichimoku Conversion and Base](../chart-workspace.md#ichimoku-conversion-and-base) O comando nativo de pesquisa e o SDK Python reproduzem a amplitude acumulada na mesma grade UTC, incluindo intervalos sem dados e zeros reais. [Native and Python breadth history](../research-universe-screen.md#native-and-python-cumulative-breadth) REST, WebSocket, gRPC e MCP somente leitura fornecem o histórico da amplitude acumulada em páginas e preservam o total entre elas. [Cumulative breadth API](../local-rest-research.md#cumulative-market-breadth) A nuvem Ichimoku traça as duas linhas 26 barras à frente e exporta os valores nas barras de origem. [Ichimoku Cloud](../chart-workspace.md#ichimoku-cloud) A linha atrasada de Ichimoku traça o fechamento 26 barras para trás e exporta os horários de origem e exibição. [Ichimoku Lagging Span](../chart-workspace.md#ichimoku-lagging-span) Os arcos de Fibonacci desenham quatro semicírculos editáveis com interseções exatas na linha de base. [Fibonacci arcs](../chart-workspace.md#fibonacci-arcs) O canal de regressão de Raff ajusta os fechamentos e usa a máxima ou mínima observada mais distante para definir a largura. [Raff Regression Channel](../chart-workspace.md#raff-regression-channel) O desenho de Theil–Sen ajusta os fechamentos observados e exibe a mediana dos resíduos absolutos. [Theil–Sen Regression](../chart-workspace.md#theilsen-regression) O canal de regressão quadrática ajusta uma curva entre âncoras UTC observadas e exibe o maior resíduo dos fechamentos. [Quadratic Regression Channel](../chart-workspace.md#quadratic-regression-channel) · [Faixa de erro-padrão da média da regressão](../chart-workspace.md#regression-mean-error-band) · [Regression Prediction Error Band](../chart-workspace.md#regression-prediction-error-band) O SAR parabólico desenha os stops direcionais nas barras observadas e exporta os níveis exatos de reversão. [Parabolic SAR](../chart-workspace.md#parabolic-sar) O desvio absoluto mediano dos fechamentos mede a distância típica à mediana móvel e preserva os zeros no CSV de análise. [Close Median Absolute Deviation](../chart-workspace.md#close-median-absolute-deviation) A amplitude interquartil dos fechamentos mede a distância entre o primeiro e o terceiro quartis interpolados. [Close Interquartile Range](../chart-workspace.md#close-interquartile-range) · [R² e desvio-padrão dos resíduos](../chart-workspace.md#regression-r²-and-residual-standard-deviation) · [Escore Z das sequências de direção do fechamento](../chart-workspace.md#close-direction-runs-z-score) · [Escore Z da tendência de Mann–Kendall](../chart-workspace.md#mannkendall-trend-z-score) · [Forecast Oscillator](../chart-workspace.md#forecast-oscillator) O comando de pesquisa nativo e os SDKs de Python e TypeScript reproduzem os perfis de volume e de oportunidades de tempo e preço em cada corte de conhecimento. [Recorded price profiles](../price-profiles.md#research-interfaces) REST, WebSocket, gRPC e MCP somente leitura retornam os mesmos perfis em páginas, com ambas as áreas de valor completas em cada página. [Recorded price profile service](../local-rest-research.md#recorded-price-profiles) O Ulcer Index calcula a raiz quadrática média das quedas desde as máximas móveis de fechamento e distingue lacunas de zeros. [Ulcer Index](../chart-workspace.md#ulcer-index) O gráfico de distribuição agrupa retornos com sinal entre fechamentos consecutivos e reproduz as contagens em um corte UTC. [Return distribution](../chart-workspace.md#return-distribution-chart) [Distribuição acumulada de retornos](../chart-workspace.md#cumulative-return-distribution-chart) [Dispersão de retornos defasados](../chart-workspace.md#return-lag-scatter-chart) [Correlação de retornos defasados](../chart-workspace.md#return-lag-correlation-chart) [Episódios de drawdown](../chart-workspace.md#drawdown-episodes-chart) [Sazonalidade mensal](../chart-workspace.md#monthly-seasonality-chart) [Trajetórias anuais de retorno](../chart-workspace.md#annual-return-paths-chart) [Normal Q–Q](../chart-workspace.md#normal-qq-chart) [CLI · Python](../chart-workspace.md#native-and-python-normal-qq) O comando de pesquisa nativo e o SDK Python reproduzem as faixas de retorno e as contagens de pares em cada corte UTC. [Return distribution SDKs](../chart-workspace.md#native-and-python-return-distribution) REST, WebSocket, gRPC e MCP somente leitura retornam a distribuição em páginas com as contagens completas em cada página. [Return distribution service](../local-rest-research.md#return-distribution) A reprodução detecta quatro padrões de vela com sombra longa no fechamento e guarda os três fechamentos anteriores usados na classificação. [Long-shadow patterns](../candlestick-patterns.md#long-shadow-patterns) O comando de pesquisa nativo e o SDK Python reproduzem padrões de vela com os índices de contexto e horários de fechamento observados. [Native and Python pattern scans](../candlestick-patterns.md#native-and-python-pattern-scans) [REST · WebSocket · gRPC · MCP](../local-rest-research.md#candlestick-scans)

[ROADMAP.md](../../ROADMAP.md) · [docs/coverage.md](../../docs/coverage.md) · [Session relative volume service](../local-rest-research.md#session-relative-volume) · [Retornos de sessão por dia de negociação](../historical-replay.md#session-returns-by-weekday) · [Total return](../historical-replay.md#point-in-time-session-total-returns) · [Net session total returns](../historical-replay.md#net-session-total-returns) · [Net benchmark comparison](../historical-replay.md#net-benchmark-comparison) · [Net price observation replay](../historical-replay.md#net-returns-with-price-observations) · [Universe close withdrawals](../universe-screen.md#close-withdrawals) · [Compare withdrawn closes](../universe-screen.md#compare-withdrawn-closes) · [Linked return withdrawal evidence](../universe-screen.md#linked-return-withdrawal-evidence) · [Compare total-return ranks](../universe-screen.md#compare-total-return-ranks) · [Point-in-time valuation screen](../financial-statements.md#valuation-screen) · [Sector valuation ranks](../financial-statements.md#sector-valuation-ranks) · [Native / Python / MCP](../historical-replay.md#native-and-python-session-total-returns) · [Total return API](../local-rest-research.md#session-total-returns) · [Benchmark-relative total returns](../historical-replay.md#benchmark-relative-session-total-returns) · [Benchmark CLI, Python and MCP](../historical-replay.md#headless-benchmark-comparison) · [API de comparação com o índice de referência](../local-rest-research.md#benchmark-relative-session-total-returns) · [Reprodução de observações de preços](../historical-replay.md#price-observation-history-for-total-returns) · [CLI · Python · MCP](../historical-replay.md#native-price-observation-replay) · [REST · WebSocket · gRPC](../local-rest-research.md#observed-price-histories-for-session-total-returns) · [Gross total-return ranking](../universe-screen.md#gross-total-return-ranking) · [Net total-return ranking](../universe-screen.md#net-total-return-ranking) · [Net return API](../local-rest-research.md#universe-net-total-return-ranks) · [Net return MCP](../local-mcp-research.md#universe-net-total-return-ranks) · [Native · Python](../research-universe-screen.md#native-and-python-gross-total-return-ranking) · [MCP](../local-mcp-research.md#universe-gross-total-return-ranks) · [Research service](../local-rest-research.md#universe-gross-total-return-ranks) · [Gross total-return sector heatmap](../sector-heatmap.md#gross-total-return-sector-heatmap) · [Net total-return sector heatmap](../sector-heatmap.md#net-total-return-sector-heatmap) · [Net sector API](../local-rest-research.md#net-total-return-sector-heatmaps) · [Net sector MCP](../local-mcp-research.md#net-total-return-sector-heatmap) · [Native · Python · MCP](../sector-heatmap.md#native-and-python-gross-sector-heatmaps) · [REST · WebSocket · gRPC](../local-rest-research.md#gross-total-return-sector-heatmaps) · [Compare gross sector heatmaps](../sector-heatmap.md#compare-two-gross-sector-heatmaps) · [Compare net sector heatmaps](../sector-heatmap.md#compare-two-net-sector-heatmaps) · [Comparison API](../local-rest-research.md#compare-gross-total-return-sector-heatmaps) · [Python](../historical-replay.md#native-and-python-session-weekday-returns) · [REST / WebSocket / gRPC](../local-rest-research.md#session-returns-by-weekday) · [MCP](../local-mcp-research.md#session-returns-by-weekday) · [Equity target research SDKs](../portfolio-replay.md#equity-target-research-sdks) · [Simulação histórica por avaliação](../cross-sectional-paper.md#valuation-ranked-paper-replay) · [Validação temporal por avaliação](../cross-sectional-walk-forward.md#valuation-walk-forward) · [Histórico de classificação por retorno total](../universe-screen.md#total-return-ranking-history) · [Desdobramentos no livro-razão simulado](../paper-ledger.md#paper-ledger-splits) · [Simulação de estratégia ajustada por desdobramentos](../cross-sectional-paper.md#split-adjusted-strategy-replay) · [Estratégias simuladas de retorno total](../cross-sectional-paper.md#total-return-paper-strategies) · [Liquidação em dinheiro de frações](../cross-sectional-paper.md#strategy-cash-in-lieu) · [Correções do rácio de desdobramento](../cross-sectional-paper.md#strategy-split-ratio-corrections) · [Cancelamento e reagendamento de desdobramentos](../cross-sectional-paper.md#strategy-split-cancellations-and-rescheduling) · [Revisões de desdobramentos após execução](../cross-sectional-paper.md#strategy-split-revisions-after-fills) · [Revisões de desdobramentos sucessivos](../cross-sectional-paper.md#strategy-revisions-across-later-splits) · [Alterações retroativas da data de desdobramento](../cross-sectional-paper.md#strategy-backdated-split-replacements) · [Primeiro aviso tardio de desdobramento](../cross-sectional-paper.md#strategy-first-time-late-split-reports) · [Execuções atrasadas em desdobramentos de ações](../cross-sectional-paper.md#strategy-delayed-fills-across-splits) · [Liquidação de saída da bolsa após desdobramento](../cross-sectional-paper.md#strategy-delisting-cash-after-split-corrections) · [Entrega de ações da sucessora após desdobramento](../cross-sectional-paper.md#strategy-successor-deliveries-after-split-revisions) · [Restituições de capital após desdobramentos](../cross-sectional-paper.md#strategy-capital-returns-after-split-revisions) · [Restituições de capital no ranking de retornos brutos](../universe-screen.md#gross-ranking-history-with-capital-returns) · [Seleção com devoluções de capital](../universe-screen.md#gross-screening-with-capital-returns)

<!-- section:02 -->
## Iniciar o terminal portátil

Baixe browser-terminal-attempt-N de uma verificação bem-sucedida no GitHub. Extraia MarketWeft-browser-0.418.0.zip, mantenha dist/ junto de serve-terminal.mjs e execute o comando na pasta. Acesse http://127.0.0.1:4173/ em navegador atual com WebAssembly, Canvas, BigInt e IndexedDB. Use Node.js 22.12 ou superior. O pacote dispensa instalação npm. Espere Offline ready para desconectar.

```sh
node serve-terminal.mjs
```

[GitHub Actions](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml) · [docs/platforms.md](../../docs/platforms.md) · [Windows WebKit](../../docs/platforms.md#windows-webkit-portable-upgrade) · [Linux native verification](../../docs/platforms.md#linux-native-verification) · [Ubuntu desktop package](../../docs/platforms.md#ubuntu-desktop-package) · [Ubuntu upgrade verification](../../docs/platforms.md#verify-an-ubuntu-package-upgrade) · [Ubuntu package provenance](../../docs/platforms.md#verify-ubuntu-package-provenance)

<!-- section:03 -->
## Reproduzir o exemplo da NYSE

Abra Historical replay e escolha Start demo. Next event avança, Previous event recua, Play e Pause controlam a reprodução e Reset zera o trecho visível. O gráfico começa vazio e revela cada vela no fim do intervalo. Event time identifica o início ou o limite da sessão. Observed at indica quando o evento está disponível. A velocidade altera apenas o ritmo na tela.

A abertura passa de 13:30 UTC (UTC−04:00) em 31/10/2025 para 14:30 UTC (UTC−05:00) em 03/11. A falta da vela de 15:00 é anunciada às 15:30. O feriado de Ação de Graças não gera intervalos. Em 28/11 o fechamento ocorre às 18:00 UTC após sete velas de 30 minutos. São 20 sessões, 253 velas e 294 eventos, com dados sintéticos e horários públicos da NYSE.

Abra Historical replay → Start split demo e mude Price basis entre Raw e Split-adjusted no mesmo evento. O desdobramento de 2 por 1 é anunciado e observado antes de vigorar. As duas visões coincidem até lá. Quando entra em vigor, o fechamento anterior passa de 106.50 bruto para 53.25 ajustado e o volume dobra. A primeira vela posterior mantém 53.00. Para seus dados, envie o Corporate actions CSV do instrumento, confirme o OHLCV bruto e forneça o calendário de sessões. A proporção observada mais recente vale após entrar em vigor. Avisos atrasados e correções alteram a visão a partir da observação. O histórico original permanece intacto.

```csv
instrument,announced_at,effective_at,observed_at,new_shares,old_shares
DEMO:SPLIT,2025-06-02T14:15:00Z,2025-06-03T14:00:00Z,2025-06-02T14:20:00Z,2,1
```

Abra Historical replay → Start dividend demo para acompanhar 100 ações elegíveis por distribuição. A data ex cria USD 25.00 a receber. A revisão eleva o valor a USD 30.00 e a nova data de pagamento posterga o crédito. Um relatório atrasado credita EUR 10.00 quando observado. Uma correção após o pagamento deixa USD 28.00. Volte para ver os saldos anteriores. Nos seus dados, envie Cash dividends CSV e preencha Entitled shares per distribution. Mantenha o ID da distribuição nas revisões. O razão separa moedas e preserva lançamentos anteriores e preços originais.

```csv
instrument,dividend_id,announced_at,ex_at,pay_at,observed_at,currency,amount_per_share
DEMO:DIVIDEND,ALPHA,2025-06-02T14:03:00Z,2025-06-03T14:00:00Z,2025-06-04T12:00:00Z,2025-06-02T14:05:00Z,USD,0.250000
```

Abra Historical replay → Open universe replay → Start universe demo. Às 14:05 UTC apenas ALFA integra o universo e às 14:10 BETA entra. A remoção de ALFA às 14:20 torna-se conhecida às 14:25. A deslistagem de BETA às 14:30 fica conhecida às 14:35. Volte para recuperar a composição anterior ou consulte Effective time e Known time separadamente. Envie seu Universe membership CSV. Mantenha o ID da mudança nas revisões e use IDs de listagem distintos ao reutilizar um ticker.

```csv
universe,change_id,listing_id,instrument,effective_at,observed_at,action
DEMO-BASKET,BETA-JOIN,BETA-001,DEMO:BETA,2025-06-02T14:10:00Z,2025-06-02T14:05:00Z,add
```

Em Universe screen, escolha Load demo prices e mantenha a base de 14:00 UTC. Às 14:05, ALFA lidera com 1%. BETA entra às 14:10 e fica sem classificação até seu fechamento ser conhecido às 14:12. Consulte o instante efetivo 14:10 com os horários conhecidos 14:12 e 14:16 para comparar o retorno de BETA de 12% com o 1% revisado. No instante efetivo 14:20, ALFA sai quando sua remoção é conhecida às 14:25. Importe um Universe prices CSV com o ID da listagem e fechamentos em horários exatos. Um fechamento inicial ou final ausente deixa o membro sem classificação.

```csv
universe,listing_id,price_at,observed_at,close
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:12:00Z,56
```

Após carregar os preços de demonstração, selecione Load demo sectors em Sector heatmap. Às 14:10 UTC o mapa cobre 60% do peso conhecido. Quando o preço de BETA é conhecido às 14:12, a cobertura sobe a 100% e a contribuição observada passa de 1,2% a 6%. Às 14:16 a revisão transfere BETA de Financials para Technology. Abra um bloco para ver a posição, a contribuição e os horários de classificação. Para seus dados, importe um Sector and weight CSV.

```csv
universe,listing_id,effective_at,observed_at,sector,weight
DEMO-BASKET,BETA-001,2025-06-02T14:05:00Z,2025-06-02T14:16:00Z,Technology,0.4
```

Abra Historical replay → Open financial statements → Start financial demo. Original filing mostra P/L de 10×. No mesmo instante de avaliação, Restatement observed eleva o múltiplo a 15× e mostra que falta o patrimônio ordinário. Revised capitalization eleva o P/L a 20×. Importe um Annual filings CSV e opcionalmente um Capitalization CSV para consultar seu emissor e horário de conhecimento.

```csv
issuer_id,filing_id,fiscal_start,fiscal_end,published_at,observed_at,currency,revenue,common_net_income,common_equity,operating_cash_flow
DEMO-ALFA,ALFA-FY24-A1,2024-01-01,2024-12-31,2025-04-03T14:15:00Z,2025-04-03T14:20:00Z,USD,8000000000,800000000,,-250000000
```

```csv
issuer_id,source_id,valuation_at,observed_at,currency,market_cap
DEMO-ALFA,ALFA-CAP,2025-04-03T14:00:00Z,2025-04-03T14:01:00Z,USD,12000000000
```

Abra Historical replay → Open economic calendar → Start calendar demo. Antes da divulgação, a previsão é 2,5% e o valor observado está ausente. Actual observed mostra 2,7% às 14:32 UTC. Revised actual mostra 2,8% e Release evidence registra as duas revisões. Importe um Macro calendar CSV para usar suas próprias divulgações datadas.

```csv
release_id,series_id,reference_date,unit,record_id,kind,published_at,observed_at,scheduled_at,value,supersedes
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A0,actual,2025-04-03T14:30:00Z,2025-04-03T14:32:00Z,,2.7,
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A1,revision,2025-04-03T14:40:00Z,2025-04-03T14:45:00Z,,2.6,CPI-A0
```

Abra Historical replay → Open option chain → Start option demo. O par de abril com exercício 100 começa com IV de cerca de 20%. Late option quote mostra a call de exercício 90 com 25%, e Corrected spread restaura o cálculo de uma put. Abra Implied volatility surface para comparar vencimentos. Carregue Underlying CSV e Option quotes CSV para suas cotações.

```csv
underlying,currency,quote_at,observed_at,spot,rate,dividend_yield
DEMO:OPT,USD,2025-04-03T13:59:00Z,2025-04-03T13:59:00Z,100,0.03,0.01
```

```csv
contract_id,underlying,currency,side,expiry,strike,quote_at,observed_at,bid,ask
APR-C100,DEMO:OPT,USD,call,2026-04-03T14:00:00Z,100,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,8.807321,8.847321
```

Abra Historical replay → Open replay alerts → Start alert demo. First crossing mostra um alerta de limiar. Correction observed mostra a observação corrigida e seu cruzamento de média móvel. Full alert replay mostra oito alertas. Use Save to alert inbox duas vezes para salvar oito registros na primeira e zero novos na segunda. Para dados próprios, importe Alert rules CSV e Alert observations CSV.

```csv
rule_id,revision_id,series_id,effective_at,observed_at,kind,direction,operand
LEVEL,R1,DEMO.CLOSE,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,threshold,either,5
```

```csv
observation_id,series_id,measured_at,observed_at,value
O2,DEMO.CLOSE,2025-04-03T14:02:00Z,2025-04-03T14:02:00Z,6
```

Abra Historical replay → Open paper ledger → Start paper demo. Avance da reserva de 503 até a execução parcial única que deixa 801,6 em caixa. Final account mostra 663,7 em caixa e 13 de lucro realizado após a interrupção. Importe Paper events CSV para suas ordens, execuções e controles simulados.

```csv
event_id,observed_at,kind,order_id,instrument,side,shares,price,source_id,price_at
OPEN,2025-04-03T14:00:00Z,submit,BUY,DEMO:AAA,buy,10,50,,
FILL1,2025-04-03T14:02:00Z,fill,BUY,,,4,49,Q1,2025-04-03T14:01:00Z
```

Abra Historical replay → Open bar backtest → Start backtest demo. Às 14:05 UTC o sinal coloca uma compra. A barra ausente das 14:06 não gera execução. O fechamento das 14:07 permite duas ações. Final backtest mostra patrimônio de 957,8. Importe os CSVs de sessões e barras para usar dados locais.

Na demonstração de backtest, execute Walk-forward validation com seis barras de treino e duas de teste. A primeira janela completa aparece às 14:09 UTC. O par 1:2 vence no treino e permanece fixo nas duas barras de teste, que partem de uma conta nova.

Na demonstração de backtest, execute Seeded scenarios com a semente 20250403, 256 trajetórias e oito movimentos por trajetória. O patrimônio final de referência é 957,8 e a mediana dos cenários é 997,6. O mesmo corte, dados e semente reproduzem a tabela de risco.

Na demonstração do universo, carregue Delisting proceeds para BETA-001 e defina os dois cortes em 14:35 UTC para ver o valor indisponível. Às 14:37, dez ações dão 70 USD a receber, lançados em caixa às 14:50. As correções posteriores preservam as consultas anteriores e mantêm BETA-002 separado.

Abra Start split revisions demo e escolha Split-adjusted. Em 3 de junho às 14:10 UTC, o novo horário de vigência retira o ajuste anterior. Às 14:20, dois fatores se combinam. O cancelamento de SPLIT-A às 14:30 mantém SPLIT-B e preserva as velas brutas.

Abra Start dividend entitlement demo. ALPHA começa com 100 ações elegíveis e sobe para 120 após um relatório tardio. BETA usa 40 ações. Uma correção posterior para 110 ações ALPHA reverte 3 USD depois do pagamento. Volte para ver o saldo anterior.

Na demonstração do universo, carregue Portfolio replay. O fechamento de BETA-001 às 14:10 UTC aparece quando é conhecido às 14:12. Às 14:45, seus 70 USD a receber ficam separados dos 225 EUR em ações BETA-002. Às 14:50, ações e caixa de deslistagem somam 284 USD.

Escolha Compare charts e selecione um instrumento de comparação. Link by UTC destaca o mesmo instante visível nos dois painéis. O zoom é independente. O backup preserva os instrumentos, as sobreposições e a opção de ligação.

Escolha Draw measurement e selecione uma barra UTC existente e um preço para cada ponto. Ao ampliar ou deslocar o gráfico, a linha é redesenhada com as coordenadas salvas. O backup guarda essas coordenadas. O aplicativo mostra o tempo em segundos e a variação do preço em valor e percentual.

Abra Indicators e ajuste os períodos de SMA e EMA em barras para cada painel. Quando há fechamentos suficientes, o gráfico mostra os valores da barra UTC selecionada. Os períodos são preservados ao trocar de instrumento, recarregar ou restaurar o backup.

Abra Export CSV abaixo do gráfico. Baixe barras OHLCV para reimportação ou inclua a procedência e as médias móveis ativas para análise. As médias ficam em branco até haver fechamentos suficientes.

Escolha Close line no seletor de tipo de qualquer painel. A linha usa os fechamentos observados e mantém o volume e os indicadores ativos. Uma barra UTC ausente fica sem cursor vinculado. O backup guarda os tipos escolhidos.

Escolha OHLC bars para ver a máxima e a mínima na haste vertical, a abertura à esquerda e o fechamento à direita. Cada painel mantém seu tipo e o cursor vinculado segue as barras UTC exatas.

Abra Timeframe em um painel e informe os intervalos de origem e destino em segundos. O gráfico e o CSV de pesquisa mostram a cobertura observada. O backup preserva a série original.

Adicione um CSV de sessões em Timeframe. As barras seguem a abertura de cada sessão e a última termina no fechamento indicado. O CSV de pesquisa registra o calendário e a cobertura da origem.

Abra Recorded tick bars e escolha a quantidade e o corte de observação. O gráfico mantém a ordem de captura para horários iguais, identifica barras parciais e exporta seus limites exatos de sequência.

Em Portfolio replay, carregue o exemplo de dividendos ou adicione um CSV. A consulta usa as posições anteriores à data ex, liquida na data de pagamento e aplica revisões nos horários de observação.

Após carregar os preços, abra Relative returns em Universe screen. Escolha dois IDs de listagem e um horário UTC exato como base. Ajuste os cortes do universo para acompanhar fechamentos ausentes e revisões e baixe a comparação completa em CSV.

Abra Recorded market depth e carregue um CSV de profundidade para o instrumento selecionado. Percorra os horários de observação para conferir os níveis de compra e venda, uma lacuna na sequência e a recuperação no instantâneo seguinte. Baixe todos os níveis em CSV.

Abra Recorded footprint e carregue as negociações do instrumento selecionado. Defina a janela de execução e o corte de observação para inspecionar volumes de compra, venda e lado desconhecido por faixa de preço. Baixe o footprint completo e o delta acumulado em CSV.

Em Recorded footprint, execute uma consulta e abra Price profiles. Compare o volume por preço com o número de intervalos em que houve negociação em cada faixa. Defina o alvo da área de valor e baixe os perfis completos em CSV.

Abra Rolling risk em Relative returns. Ajuste o intervalo UTC, o tamanho da janela e a escala de volatilidade para examinar os retornos disponíveis de cada listagem e o número de pares. Baixe o estudo completo em CSV.

Após carregar os preços, abra Correlated portfolio scenarios em Universe screen. Defina os pesos da carteira, a semente e o custo de rebalanceamento. Confira a cobertura de retornos completos e os percentis e baixe todas as trajetórias em CSV.

Em Universe screen, abra Cross-sectional paper replay e carregue um relatório de liquidez. Defina a primeira decisão e os critérios de classificação. Confira seleções, ordens, caixa e volume financeiro ou baixe a reprodução completa em CSV.

Em Cross-sectional paper replay, abra Corporate cash reports e carregue os CSVs correspondentes. Execute a simulação para conferir direitos, revisões de pagamento, posições restauradas e recibos. Baixe o registro de caixa em CSV.

Em Bar backtest, abra Recorded trade execution e carregue o CSV de negócios. Defina os cortes efetivo e de conhecimento para conferir execuções parciais, identificadores exatos, caixa e patrimônio. Baixe o histórico completo em CSV.

Depois de executar a classificação, abra Cross-sectional walk-forward. Compare horizontes e quantidades de ativos, confira testes separados e avaliações incompletas e exporte resultados e fontes em CSV.

Selecione um gráfico e abra Time-series formulas. Informe uma expressão OHLCV e um corte de observação para ver valores exatos e linhas indisponíveis. Exporte fórmula, fonte, versão e resultados em CSV.

Carregue o histórico de barras e abra Formula paper backtest. Defina as expressões e os dois cortes. Compare o volume das barras com negócios registrados, examine sinais ausentes e exporte todos os recibos em CSV.

Baixe o pacote de um backtest aceito. Carregue-o em outro espaço para restaurar as duas fórmulas, o modo de execução e os ajustes exatos da conta. Reproduza o resultado com os mesmos dados e cortes.

[docs/historical-replay.md](../../docs/historical-replay.md) · [replay-sessions.csv](../../crates/core/tests/fixtures/nyse-2025-replay-sessions.csv) · [replay-ohlcv.csv](../../crates/core/tests/fixtures/nyse-2025-replay-ohlcv.csv) · [corporate-actions.md](../../docs/corporate-actions.md) · [split-actions.csv](../../crates/core/tests/fixtures/synthetic-split-actions.csv) · [split-sessions.csv](../../crates/core/tests/fixtures/synthetic-split-sessions.csv) · [split-ohlcv.csv](../../crates/core/tests/fixtures/synthetic-split-ohlcv.csv) · [cash-dividends.md](../../docs/cash-dividends.md) · [cash-dividends.csv](../../crates/core/tests/fixtures/synthetic-cash-dividends.csv) · [universe-membership.md](../../docs/universe-membership.md) · [universe-membership.csv](../../crates/core/tests/fixtures/synthetic-universe.csv) · [universe-screen.md](../../docs/universe-screen.md) · [Rank comparison](../../docs/universe-screen.md#compare-ranks-at-two-cutoffs) · [universe-prices.csv](../../crates/core/tests/fixtures/synthetic-universe-prices.csv) · [sector-heatmap.md](../../docs/sector-heatmap.md) · [Sector heatmap comparison](../../docs/sector-heatmap.md#compare-heatmaps-at-two-cutoffs) Os mapas setoriais contam fechamentos em alta, em baixa, estáveis e ausentes por setor e para todo o universo nos dois cortes. [Sector breadth](../../docs/sector-heatmap.md#sector-breadth) O comando de pesquisa nativo e o SDK Python reproduzem mapas setoriais e sua amplitude de mercado em cortes independentes. [Native and Python sector heatmaps](../../docs/sector-heatmap.md#native-and-python-sector-heatmaps) O serviço de pesquisa local oferece mapas de calor setoriais por REST, WebSocket e gRPC, com os totais completos em cada página. [Mapas de calor setoriais no serviço local](../../docs/local-rest-research.md#sector-heatmaps) · [Mapas de calor setoriais via MCP](../../docs/local-mcp-research.md#sector-heatmaps) · [universe-sectors.csv](../../crates/core/tests/fixtures/synthetic-universe-sectors.csv) · [financial-statements.md](../../docs/financial-statements.md) · [financial-filings.csv](../../crates/core/tests/fixtures/synthetic-financial-filings.csv) · [financial-market-caps.csv](../../crates/core/tests/fixtures/synthetic-financial-market-caps.csv) · [macro-calendar.md](../../docs/macro-calendar.md) · [macro-calendar.csv](../../crates/core/tests/fixtures/synthetic-macro-calendar.csv) · [option-chain.md](../../docs/option-chain.md) · [option-underlying.csv](../../crates/core/tests/fixtures/synthetic-option-underlying.csv) · [option-quotes.csv](../../crates/core/tests/fixtures/synthetic-option-quotes.csv) · [replay-alerts.md](../../docs/replay-alerts.md) · [alert-rules.csv](../../crates/core/tests/fixtures/synthetic-alert-rules.csv) · [alert-observations.csv](../../crates/core/tests/fixtures/synthetic-alert-observations.csv) · [paper-ledger.md](../../docs/paper-ledger.md) · [paper-events.csv](../../crates/core/tests/fixtures/synthetic-paper-events.csv) · [bar-backtest.md](../../docs/bar-backtest.md) · [backtest-sessions.csv](../../crates/core/tests/fixtures/synthetic-backtest-sessions.csv) · [backtest-bars.csv](../../crates/core/tests/fixtures/synthetic-backtest-bars.csv) · [walk-forward.md](../../docs/walk-forward.md) · [seeded-scenarios.md](../../docs/seeded-scenarios.md) · [delisting-proceeds.md](../../docs/delisting-proceeds.md) · [split-revisions.csv](../../crates/core/tests/fixtures/synthetic-split-revisions.csv) · [dividend-positions.csv](../../crates/core/tests/fixtures/synthetic-dividend-positions.csv) · [portfolio-replay.md](../../docs/portfolio-replay.md) · [portfolio-holdings.csv](../../crates/core/tests/fixtures/synthetic-portfolio-holdings.csv) · [chart-workspace.md](../../docs/chart-workspace.md) · [relative-returns.md](../../docs/relative-returns.md) · [recorded-depth.md](../../docs/recorded-depth.md) · [recorded-footprint.md](../../docs/recorded-footprint.md) · [price-profiles.md](../../docs/price-profiles.md) · [listing-risk.md](../../docs/listing-risk.md) · [portfolio-scenarios.md](../../docs/portfolio-scenarios.md) · [cross-sectional-paper.md](../../docs/cross-sectional-paper.md) · [paper-corporate-cash.md](../../docs/paper-corporate-cash.md) · [recorded-trade-execution.md](../../docs/recorded-trade-execution.md) · [cross-sectional-walk-forward.md](../../docs/cross-sectional-walk-forward.md) · [time-series-language.md](../../docs/time-series-language.md) · [formula-paper-backtest.md](../../docs/formula-paper-backtest.md) · [formula-strategy-packages.md](../../docs/formula-strategy-packages.md) · [formula-walk-forward.md](../../docs/formula-walk-forward.md) · [Objetivo de seleção no treinamento](../../docs/formula-walk-forward.md#training-objective) · [formula-functions.md](../../docs/formula-functions.md) · [TypeScript SDK](../../packages/research/README.md) · [Python SDK](../../packages/python-research/README.md) · [MCP](../local-mcp-research.md) · [Research screen](../research-universe-screen.md) · [Rank comparison APIs](../research-universe-screen.md#compare-rank-snapshots) · [Local REST](../local-rest-research.md) · [REST rank comparison](../local-rest-research.md#compare-universe-ranks) · [Rank comparison stream](../local-rest-research.md#stream-rank-comparisons) · [gRPC rank comparison](../local-rest-research.md#rank-comparisons-over-grpc) · [WebSocket](../local-rest-research.md#websocket-streaming) · [gRPC](../local-rest-research.md#grpc-research) · [SQLite audit](../local-rest-research.md#sqlite-audit-receipts) · [Audit recovery](../local-rest-research.md#audit-backup-and-recovery) · [Concurrency](../local-rest-research.md#concurrency-and-retries) · [Managed credentials](../local-rest-research.md#managed-research-credentials) · [Localhost TLS](../local-rest-research.md#localhost-tls) · [Private research](../local-rest-research.md#private-interface-research) · [Research OCI image](../local-rest-research.md#research-oci-image) · [Docker Compose](../local-rest-research.md#private-docker-compose-deployment) · [Kubernetes](../local-rest-research.md#private-kubernetes-deployment) · [Health and metrics](../local-rest-research.md#loopback-health-and-metrics) · [Controlled shutdown](../local-rest-research.md#controlled-shutdown) · [Fresh-volume recovery](../local-rest-research.md#recover-audit-in-a-separate-compose-project) · [Audit snapshot verification](../local-rest-research.md#verify-a-portable-audit-snapshot) · [Restore with a SHA-256 digest](../local-rest-research.md#restore-with-a-trusted-sha-256-digest) · [Research readiness](../local-rest-research.md#research-readiness) · [Source permissions](../source-permissions.md) · [Chart export permission](../source-permissions.md#chart-csv-export) · [Formula use permission](../source-permissions.md#time-series-formulas) · [Formula export permission](../source-permissions.md#formula-csv-export) · [Provider history fixture](../provider-history-fixture.md) · [Provider CSV verification](../provider-history-fixture.md#verify-the-embedded-csv) · [Provider signature verification](../provider-history-fixture.md#verify-a-signed-provider-fixture) · [Provider verification records](../provider-history-fixture.md#provider-verification-records) · [Provider key registry](../provider-history-fixture.md#provider-key-registry) · [Provider key validity windows](../provider-history-fixture.md#provider-key-validity-windows) · [Provider revision replay](../provider-revisions.md) · [Provider bar withdrawals](../provider-revisions.md#withdraw-and-replace-a-bar) · [Provider replay chart](../provider-revisions.md#provider-replay-chart) · [Signed provider revisions](../provider-revisions.md#load-a-signed-provider-revision-fixture) · [Provider replay CSV](../provider-revisions.md#verify-the-source-and-download-the-replay) · [Quarterly financial filings](../financial-statements.md#quarterly-filings-and-trailing-twelve-months) · [Trailing valuation multiples](../financial-statements.md#choose-a-valuation-basis) · [Native financial snapshots](../../packages/python-research/README.md#financial-snapshots) · [MCP financial snapshots](../local-mcp-research.md#financial-snapshots) · [American exercise pricing](../option-chain.md#american-exercise-pricing) · [American implied volatility](../option-chain.md#american-implied-volatility) · [Discrete cash dividends](../option-chain.md#discrete-cash-dividends) · [Cash-dividend implied volatility](../option-chain.md#cash-dividend-implied-volatility) · [Native option snapshots](../../packages/python-research/README.md#option-chain-snapshots) · [Native American option valuations](../../packages/python-research/README.md#american-option-valuations) · [TypeScript option research](../../packages/research/README.md#option-snapshots-and-american-valuations) · [MCP option snapshots](../local-mcp-research.md#option-chain-snapshots) · [MCP American option valuations](../local-mcp-research.md#american-option-valuations) · [REST option snapshots](../local-rest-research.md#option-chain-snapshots) · [REST American option valuations](../local-rest-research.md#american-option-valuations) · [Option snapshots over WebSocket](../local-rest-research.md#option-snapshots-over-websocket) · [Option snapshots over gRPC](../local-rest-research.md#option-snapshots-over-grpc) · [American valuations over gRPC](../local-rest-research.md#american-valuations-over-grpc) · [Heikin-Ashi charts](../chart-workspace.md#heikin-ashi) · [Renko charts](../chart-workspace.md#renko) · [Three Line Break](../chart-workspace.md#three-line-break) · [Kagi charts](../chart-workspace.md#kagi) · [Point and Figure](../chart-workspace.md#point-and-figure) · [Recorded range bars](../chart-workspace.md#recorded-range-bars) · [Recorded volume bars](../chart-workspace.md#recorded-volume-bars) · [Wilder RSI](../chart-workspace.md#wilder-relative-strength-index) · [Wilder ATR](../chart-workspace.md#wilder-average-true-range) · [Bollinger Bands](../chart-workspace.md#bollinger-bands) · [Bollinger %B and BandWidth](../chart-workspace.md#bollinger-b-and-bandwidth) · [Donchian Channels](../chart-workspace.md#donchian-channels) · [Keltner Channels](../chart-workspace.md#keltner-channels) · [Stochastic Oscillator](../chart-workspace.md#stochastic-oscillator) · [Williams %R](../chart-workspace.md#williams-r) · [MACD](../chart-workspace.md#macd) · [On-Balance Volume and Accumulation/Distribution](../chart-workspace.md#cumulative-volume-studies) · [Chaikin studies](../chart-workspace.md#chaikin-studies) · [MFI and VWMA](../chart-workspace.md#money-flow-index-and-volume-weighted-moving-average) · [Directional Movement System](../chart-workspace.md#directional-movement-system) · [CCI and ROC](../chart-workspace.md#commodity-channel-index-and-rate-of-change) · [Aroon](../chart-workspace.md#aroon-and-aroon-oscillator) · [Price lines and UTC markers](../chart-workspace.md#horizontal-price-lines-and-utc-time-markers) · [Horizontal rays and trend lines](../chart-workspace.md#horizontal-rays-and-trend-lines) · [Rectangles and parallel channels](../chart-workspace.md#rectangles-and-parallel-channels) · [Polylines and Fibonacci retracements](../chart-workspace.md#polylines-and-fibonacci-retracements) · [Fibonacci price extensions](../chart-workspace.md#fibonacci-price-extensions) · [Fibonacci time zones](../chart-workspace.md#fibonacci-time-zones) · [Ellipses and triangles](../chart-workspace.md#ellipses-and-triangles) · [Chart notes and directional arrows](../chart-workspace.md#chart-notes-and-directional-arrows) · [Price and time ranges](../chart-workspace.md#price-and-time-range-highlights) · [Candlestick pattern replay](../candlestick-patterns.md) · [Candlestick pattern alerts](../replay-alerts.md#candlestick-pattern-alerts) · [Signed webhook delivery](../local-webhook-delivery.md) · [Webhook event export](../replay-alerts.md#export-a-webhook-event) · [Resume delivery](../local-webhook-delivery.md#resume-a-pending-delivery) · [Close area and step line](../chart-workspace.md#close-area-and-step-line) · [Baseline chart](../chart-workspace.md#baseline-chart) · [Close-change histogram](../chart-workspace.md#close-change-histogram) · [Volume-weighted candles](../chart-workspace.md#volume-weighted-candles) · [High-low band](../chart-workspace.md#high-low-band) · [Rebased percent change](../chart-workspace.md#rebased-percent-change) · [Peak-to-trough drawdown](../chart-workspace.md#peak-to-trough-drawdown) · [Confirmed close swings](../chart-workspace.md#confirmed-close-swings) · [Anchored VWAP](../chart-workspace.md#anchored-vwap) · [Pitchfork](../chart-workspace.md#pitchfork) · [Risk/reward drawing](../chart-workspace.md#riskreward-drawing) · [Regression channel](../chart-workspace.md#regression-channel)

<!-- section:04 -->
## Importar e reproduzir seus dados

Em Import CSV informe mercado e símbolo e selecione um OHLCV UTF-8 autorizado. Use segundos Unix, datas UTC ou horários UTC terminados em Z, em ordem crescente estrita. Use até seis casas decimais, volume não negativo e máxima e mínima que contenham abertura e fechamento. Uma linha inválida rejeita tudo. Em Series details informe intervalo, fonte, direito de uso e política de ajuste.

Para reproduzir, carimbe as velas no início do intervalo. Em Historical replay selecione o ativo, adicione o calendário CSV e digite o intervalo em segundos inteiros (1–86 400). Cada linha fornece limites UTC, desvio em minutos na abertura e regular ou early. A grade começa na abertura e o último intervalo pode terminar mais cedo. Velas fora da sessão ou grade são rejeitadas. Uma lacuna avança o relógio e mantém os preços anteriores.

O limite padrão por arquivo é 1 500 000 bytes e 100 000 velas. A compilação pode ajustar até 8 MiB e 100 000 linhas. O calendário aceita 1 MiB, 10 000 segmentos sem sobreposição e 200 000 eventos. Também se aplicam as cotas do navegador.

```csv
time,open,high,low,close,volume
2025-11-28T14:30:00Z,10,12,9,11,200.000001
2025-11-28T15:00:00Z,11,13,10,12,150
```

```csv
date,open_utc,close_utc,utc_offset_minutes,kind
2025-11-28,2025-11-28T14:30:00Z,2025-11-28T18:00:00Z,-300,early
```

[apps/terminal/README.md](../../apps/terminal/README.md) · [crates/core/README.md](../../crates/core/README.md)

<!-- section:05 -->
## Fazer backup, migrar e restaurar

Em Workspace backup → Export workspace salve o JSON versionado com CSV original, proveniência, históricos visíveis e ocultos, ordem da lista, seleção e indicadores. No destino selecione Backup file, confira contagens e clique Restore workspace. Uma transação substitui o catálogo. Exporte antes o destino se precisar preservá-lo.

Use o mesmo esquema, host, porta e perfil na atualização. Os espaços 0.1.0 migram para IndexedDB com releitura de verificação e preservação do valor original. Feche as abas antigas. O backup contém texto simples. SHA-256 verifica integridade. Controle armazenamento, acesso e retenção conforme a licença de dados.

[docs/workspace-backup.md](../../docs/workspace-backup.md) · [SECURITY.md](../../SECURITY.md)

<!-- section:06 -->
## Arquitetura e precisão

Rust valida instrumentos, UTC e OHLCV, calcula milionésimos inteiros e cria eventos de sessão. O terminal React roda o mesmo motor em Wasm, usa Canvas, transações IndexedDB e um service worker para arquivos. Revisões detectam gravações concorrentes. O estado pertence ao perfil e à origem.

A SMA usa soma móvel exata. A EMA parte da primeira janela completa e arredonda cada passo ao milionésimo, afastando de zero nos empates. A reprodução usa os fechamentos que já apareceram. O fim do intervalo é o instante de disponibilidade histórica. Chegadas do provedor, revisões e tempos intravela exigem dados próprios. As linhas originais permanecem intactas.

[docs/adr/0002-transactional-history.md](../../docs/adr/0002-transactional-history.md) · [docs/adr/0003-session-replay.md](../../docs/adr/0003-session-replay.md)

<!-- section:07 -->
## Implantação e operação

Sirva dist/ via HTTPS ou pelo lançador local. Mantenha a origem para conservar o espaço. Outra porta, perfil ou janela anônima usa armazenamento distinto. Para avaliar Tauri, compile a interface e instale os pré-requisitos. CI compila em Windows Server 2022, macOS 15 e Ubuntu 24.04 e abre a janela Linux. A matriz registra suporte móvel, ARM e BSD. Use Chromium de desktop nos testes.

O modelo atual é um usuário local por perfil. Guarde dados em dispositivos aprovados. Autenticação, separação entre usuários, monitoramento, retenção e recuperação exigem arquitetura de implantação validada. O ZIP inclui avisos e SBOM CycloneDX. O fluxo de tags de versão prevê atestação.

```sh
npm ci
npm run build
cargo run --locked --manifest-path apps/desktop/Cargo.toml
```

[docs/platforms.md](../../docs/platforms.md) · [Tauri](https://v2.tauri.app/start/prerequisites/) · [CycloneDX](../../docs/dependencies.cdx.json)

<!-- section:08 -->
## Observar serviço externo

TradingBotObserverV1 consulta runtime, status, account e portfolio de um trading-bot configurado à parte. Use uma origem confiável, HTTPS fora de loopback e token autorizado na configuração do processo. Avalie cada observação pelo próprio horário. Estado saudável ou instantâneo vazio não determina saldos e posições adicionais. Credenciais, ordens e execução ficam no serviço externo.

```js
import { TradingBotObserverV1 } from "@marketweft/trading-bot";

const observer = new TradingBotObserverV1({
  baseUrl: process.env.TRADING_BOT_URL ?? "http://127.0.0.1:8000",
  token: process.env.TRADING_BOT_TOKEN,
});
const snapshot = await observer.account();
console.log(snapshot.observedAt, snapshot.totalBalance, snapshot.currency);
```

[docs/trading-bot.md](../../docs/trading-bot.md) · [trading-bot](https://github.com/Yunushan/trading-bot)

<!-- section:09 -->
## Compilar e verificar

Use Node.js 22.12 ou superior com npm, a versão do Rustup definida em rust-toolchain.toml e Python 3.11 ou superior. Execute a partir da raiz. Vite mostra a URL de desenvolvimento, em geral na porta 5173. A produção usa 4173. Instale o Chromium fixado antes dos testes.

A verificação cobre Rust nativo, Wasm, navegador, SDK, servidor local, licenças, SBOM e avisos. Cada prefixo das duas médias coincide com o cálculo em lote, incluindo horário de verão, lacuna e fechamento antecipado. CI aguarda o ID exato do ZIP e compara seus bytes após o download. Só tags compatíveis com a versão acionam atestação.

```sh
git clone https://github.com/Yunushan/marketweft.git
cd marketweft
npm ci
npm run dev
```

```sh
node scripts/build-wasm.mjs
npm run build
node scripts/serve-terminal.mjs
```

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace --locked
node --experimental-strip-types --test scripts/core-wasm.test.mjs
node --test scripts/serve-terminal.test.mjs
npx --no-install playwright install chromium
npm test
cargo fetch --locked --manifest-path apps/desktop/Cargo.toml
python -B scripts/test_supply_chain.py
python -B scripts/supply_chain.py --check
python -B scripts/check_readmes.py
npm audit --audit-level=high
python -B scripts/advisories.py
python -B scripts/package_browser.py
```

[verify.yml](../../.github/workflows/verify.yml) · [docs/native-advisories.md](../../docs/native-advisories.md)

<!-- section:10 -->
## Diagnosticar e reproduzir

Se a porta estiver ocupada, use --port 4174 e mova os dados por exportação e restauração. Para problemas offline, abra produção online e espere Offline ready. Em caso de rejeição, confira a linha indicada, o início das velas e o calendário correto para mercado e datas.

Registre CSV, calendário, intervalo, revisão Git, navegador e hora do evento. Envie um caso sintético com o primeiro passo que falha. Consulte evidências por plataforma e próximos marcos.

[docs/verification.md](../../docs/verification.md) · [ROADMAP.md](../../ROADMAP.md)

<!-- section:11 -->
## Repositório, contribuições e licença

Motor e fixtures ficam em crates/core, terminal em apps/terminal, host em apps/desktop, SDK em packages/trading-bot e ferramentas em scripts. Faça alterações pequenas e testadas. Respeite direitos e avisos, regenere o inventário após mudanças de dependências e informe vulnerabilidades em privado.

O código original usa 0BSD. Dependências mantêm suas licenças. As edições integrais seguem o total de falantes de primeira e segunda língua no Ethnologue 2026 e incluem ambos os idiomas empatados no vigésimo lugar arredondado. Manuais vinculados e interface podem estar em inglês.

[CONTRIBUTING.md](../../CONTRIBUTING.md) · [SECURITY.md](../../SECURITY.md) · [THIRD_PARTY_NOTICES](../../THIRD_PARTY_NOTICES) · [0BSD](../../LICENSE) · [Ethnologue 2026](https://www.ethnologue.com/insights/ethnologue200/) · [Ethnologue 2026 · L1 + L2](https://en.wikipedia.org/w/index.php?title=List_of_languages_by_total_number_of_speakers&oldid=1385320542#Ethnologue_(2026))
