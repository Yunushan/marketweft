<!-- MarketWeft README · locale=sw -->

# MarketWeft

**0.418.0 · 0BSD**

**Lugha za mwongozo**

[English](../../README.md) · [简体中文](../../docs/readme/README.zh-Hans.md) · [हिन्दी](../../docs/readme/README.hi.md) · [Español](../../docs/readme/README.es.md) · [العربية الفصحى](../../docs/readme/README.ar.md) · [Français](../../docs/readme/README.fr.md) · [বাংলা](../../docs/readme/README.bn.md)
[Português](../../docs/readme/README.pt.md) · [Bahasa Indonesia](../../docs/readme/README.id.md) · [اردو](../../docs/readme/README.ur.md) · [Русский](../../docs/readme/README.ru.md) · [Deutsch](../../docs/readme/README.de.md) · [日本語](../../docs/readme/README.ja.md) · [Naijá](../../docs/readme/README.pcm.md)
[العربي المصري](../../docs/readme/README.arz.md) · [मराठी](../../docs/readme/README.mr.md) · [Tiếng Việt](../../docs/readme/README.vi.md) · [తెలుగు](../../docs/readme/README.te.md) · **Kiswahili** · [Hausa](../../docs/readme/README.ha.md) · [Türkçe](../../docs/readme/README.tr.md)

<!-- section:01 -->
## MarketWeft inafanya nini

MarketWeft ni kituo cha utafiti cha ndani kwa wachambuzi, wasanidi na waendeshaji. Hufungua OHLCV iliyoidhinishwa, huchora vinara na kiasi, hukokotoa SMA na EMA kwa nukta isiyohama, na huhifadhi orodha, chombo kilichochaguliwa na viashiria katika IndexedDB. Hufanya kazi bila mtandao baada ya kuhifadhi rasilimali. Bei na kiasi vya mfano ni vya kutungwa na havihitaji akaunti.

MarketWeft 0.307.0 hutoa kiasi linganishi cha biashara kupitia REST, WebSocket, gRPC na MCP ya kusoma tu. MarketWeft 0.7.0 inaongeza uchujaji na upangaji wa wanachama kwa faida ya bei kwa kutumia taarifa zilizojulikana wakati wa hoja. Rejeo la vipindi vya soko linajumuisha mgawanyo wa hisa, gawio la fedha taslimu, uanachama na kufutwa kwa orodha. Hazina ina kifuatiliaji cha TypeScript cha kusoma tu kwa huduma tofauti ya trading-bot na kifurushi cha majaribio cha Tauri. Milisho ya data, maagizo, visakinishi vilivyosainiwa na upangishaji wa watumiaji wengi vipo kwenye ramani ya kazi. Menyu ya Indicators sasa inaonyesha tete ya bei kwa mbinu za Garman–Klass na Rogers–Satchell kama asilimia kwa kila baa. Ukitumia kipindi cha baa mbili, mfano uliojumuishwa unaishia kwa 13.207976% na 13.417559%. [Garman–Klass · Rogers–Satchell](../chart-workspace.md#garmanklass-and-rogerssatchell-volatility) Katika Recorded footprint, mfano wa markout unaonyesha bei iliyojulikana sekunde mbili baada ya muamala na tofauti ya 1.0000005 kwa kila kitengo. [Recorded trade markouts](../recorded-footprint.md#recorded-trade-markouts) Amri asilia na SDK ya Python hutoa matokeo yale yale ya markout na ushahidi wa bei asili kama terminali. [Native and Python markouts](../recorded-footprint.md#native-and-python-trade-markouts) REST, WebSocket, gRPC na MCP ya kusoma pekee hurudisha kurasa zilezile za markout. [Trade markout service](../local-rest-research.md#recorded-trade-markouts) Menyu ya Indicators imeongeza tete za Parkinson, Yang–Zhang, Realized na Bipower zenye vipindi tofauti na CSV sahihi ya uchambuzi. [Rolling log volatility](../chart-workspace.md#rolling-log-volatility) Menyu ya Indicators imeongeza FRAMA, SuperSmoother, Two-Pole High-Pass Filter na Roofing Filter zenye mipangilio kwa kila kidirisha na CSV sahihi ya uchambuzi. [Adaptive and digital filters](../chart-workspace.md#adaptive-and-digital-filters) Zana za kuchora zimeongeza mikunjo ya Bézier ya daraja la pili na la tatu inayoweza kuhaririwa, yenye bei yenye ishara na muda sahihi wa UTC katikati. [Bézier curves](../chart-workspace.md#bézier-curves) Mchanganuo wa safu ya mshumaa unaonyesha vivuli viwili, mwili wenye alama na safu nzima, pamoja na CSV sahihi na mipaka tofauti ya muda. [Candle range breakdown](../chart-workspace.md#candle-range-breakdown) Regression Residual, One-Step Forecast Error na Mean Absolute Forecast Error huonyesha makosa yenye ishara, vipindi tofauti vya kuanza na CSV sahihi. [Forecast error studies](../chart-workspace.md#regression-residual-and-forecast-errors) Kifungashio asilia kinatumia Tauri 2.13 na GLib 0.22.11 kutoka kwa mradi asili kwenye Linux. [Native dependencies](../native-advisories.md#upstream-glib) Chati hutenganisha pengo la ufunguzi na mwili wa mshumaa wenye alama, kwa bei sahihi ya kufunga iliyotangulia na CSV inayorudiwa. [Gap and body contributions](../chart-workspace.md#gap-and-body-contributions) Uchezaji wa kihistoria hutambua pau za ndani na nje zinapofungwa na husafirisha mishumaa yote miwili kama ushahidi wa arifa. [Inside and outside bars](../candlestick-patterns.md#inside-and-outside-bars) Kichujio cha kundi la soko huhesabu wanachama waliopanda, walioshuka na waliobaki vilevile kwa kila muda wa kukata data, na huonyesha idadi inayokosa bei halisi ya kufunga. [Market breadth](../universe-screen.md#market-breadth) Amri asilia ya utafiti na SDK ya Python hurejesha idadi zilezile za upana wa soko na ushahidi wa bei za kufunga kwa kila muda wa kukata data. [Native and Python breadth](../research-universe-screen.md#native-and-python-market-breadth) REST, WebSocket, gRPC na MCP ya kusoma pekee zinaweza kurudisha upana wa soko kwa picha nzima ya data kwenye kila ukurasa wa orodha iliyopangwa. [Market breadth transports](../local-rest-research.md#market-breadth-in-universe-pages) Historia ya upana wa soko huchora jumla ya ongezeko halisi kutoka bei za kufunga za vipindi mfululizo na huhifadhi vipindi visivyo na data kwenye CSV. [Market breadth history](../universe-screen.md#market-breadth-history) Mistari ya ubadilishaji na msingi ya Ichimoku huchora katikati mbili za masafa ya juu na chini, kwa vipindi vya kila kidirisha na thamani sahihi zenye ishara kwenye CSV. [Ichimoku Conversion and Base](../chart-workspace.md#ichimoku-conversion-and-base) Amri asilia ya utafiti na SDK ya Python hurudia upana wa soko wa jumla kwenye gridi ileile ya UTC, pamoja na vipindi visivyo na data na sifuri halisi. [Native and Python breadth history](../research-universe-screen.md#native-and-python-cumulative-breadth) REST, WebSocket, gRPC na MCP ya kusoma tu hutoa historia ya upana wa soko wa jumla kwa kurasa na huhifadhi jumla kati ya kurasa. [Cumulative breadth API](../local-rest-research.md#cumulative-market-breadth) Wingu la Ichimoku huchora mistari miwili inayoongoza kwa baa 26 mbele na husafirisha thamani kwenye baa zilizotumika kuzihesabu. [Ichimoku Cloud](../chart-workspace.md#ichimoku-cloud) Mstari unaochelewa wa Ichimoku huonyesha bei ya kufunga baa 26 nyuma na husafirisha saa ya chanzo na ya kuonekana. [Ichimoku Lagging Span](../chart-workspace.md#ichimoku-lagging-span) Tao za Fibonacci huchora nusuduara nne zinazoweza kuhaririwa na huonyesha makutano sahihi na mstari wa msingi. [Fibonacci arcs](../chart-workspace.md#fibonacci-arcs) Chaneli ya regresi ya Raff hufaa bei za kufunga na hutumia bei ya juu au ya chini iliyo mbali zaidi kuweka upana. [Raff Regression Channel](../chart-workspace.md#raff-regression-channel) Mchoro wa Theil–Sen unalinganisha mstari na bei za kufunga zilizorekodiwa na kuonyesha thamani ya kati ya tofauti kamili. [Theil–Sen Regression](../chart-workspace.md#theilsen-regression) Mkondo wa urejeshi wa daraja la pili unalinganisha mviringo kati ya nanga za UTC zilizorekodiwa na kuonyesha tofauti kubwa zaidi ya bei ya kufunga. [Quadratic Regression Channel](../chart-workspace.md#quadratic-regression-channel) · [Ukanda wa kosa sanifu la wastani wa rejeshi](../chart-workspace.md#regression-mean-error-band) · [Regression Prediction Error Band](../chart-workspace.md#regression-prediction-error-band) Parabolic SAR huonyesha viwango vya kusimama kwa kila mwelekeo kwenye pau zilizorekodiwa na kusafirisha viwango sahihi vya mgeuko. [Parabolic SAR](../chart-workspace.md#parabolic-sar) Thamani ya kati ya tofauti kamili za bei za kufunga hupima umbali wa kawaida kutoka thamani ya kati inayosogea na huhifadhi sifuri kwenye CSV ya uchambuzi. [Close Median Absolute Deviation](../chart-workspace.md#close-median-absolute-deviation) Masafa ya robo za bei za kufunga hupima tofauti kati ya robo ya kwanza na ya tatu zilizokokotolewa kwa uingiliaji. [Close Interquartile Range](../chart-workspace.md#close-interquartile-range) · [R² ya rejeshi na mkengeuko sanifu wa mabaki](../chart-workspace.md#regression-r²-and-residual-standard-deviation) · [Alama ya Z ya mifululizo ya mwelekeo wa bei za kufunga](../chart-workspace.md#close-direction-runs-z-score) · [Alama ya Z ya mwenendo wa Mann–Kendall](../chart-workspace.md#mannkendall-trend-z-score) · [Forecast Oscillator](../chart-workspace.md#forecast-oscillator) Amri ya utafiti na SDK za Python na TypeScript huunda tena wasifu wa kiasi cha biashara na nafasi za muda na bei katika kila kikomo cha taarifa zilizojulikana. [Recorded price profiles](../price-profiles.md#research-interfaces) REST, WebSocket, gRPC na MCP ya kusoma pekee hutoa wasifu huo kwa kurasa, kila ukurasa ukiwa na maeneo yote mawili ya thamani. [Recorded price profile service](../local-rest-research.md#recorded-price-profiles) Faharasa ya Ulcer hukokotoa mzizi wa wastani wa miraba ya kushuka kutoka bei za juu za kufunga katika dirisha na hutofautisha nafasi tupu na sifuri. [Ulcer Index](../chart-workspace.md#ulcer-index) Chati ya mgawanyo wa mapato hupanga faida na hasara kati ya bei zinazofuatana za kufunga na kurudia hesabu katika kikomo cha UTC. [Return distribution](../chart-workspace.md#return-distribution-chart) [Mgawanyo limbikizi wa mapato](../chart-workspace.md#cumulative-return-distribution-chart) [Mchoro wa mtawanyiko wa mapato yaliyocheleweshwa](../chart-workspace.md#return-lag-scatter-chart) [Uwiano wa mapato yaliyocheleweshwa](../chart-workspace.md#return-lag-correlation-chart) [Vipindi vya kushuka kutoka kileleni](../chart-workspace.md#drawdown-episodes-chart) [Msimu wa kila mwezi](../chart-workspace.md#monthly-seasonality-chart) [Mienendo ya mapato ya kila mwaka](../chart-workspace.md#annual-return-paths-chart) [Normal Q–Q](../chart-workspace.md#normal-qq-chart) [CLI · Python](../chart-workspace.md#native-and-python-normal-qq) Amri ya utafiti na SDK ya Python hurudia vipindi vya mapato na idadi ya jozi kwa kila kikomo cha UTC. [Return distribution SDKs](../chart-workspace.md#native-and-python-return-distribution) REST, WebSocket, gRPC na MCP ya kusoma pekee hurudisha mgawanyo kwa kurasa zenye hesabu kamili katika kila ukurasa. [Return distribution service](../local-rest-research.md#return-distribution) Uchezaji wa historia hutambua miundo minne ya mishumaa yenye kivuli kirefu wakati wa kufunga na kuhifadhi bei tatu za awali za kufunga. [Long-shadow patterns](../candlestick-patterns.md#long-shadow-patterns) Amri ya utafiti na SDK ya Python hurudia uchunguzi wa miundo ya mishumaa pamoja na faharasa za muktadha na nyakati za kufunga. [Native and Python pattern scans](../candlestick-patterns.md#native-and-python-pattern-scans) [REST · WebSocket · gRPC · MCP](../local-rest-research.md#candlestick-scans)

[ROADMAP.md](../../ROADMAP.md) · [docs/coverage.md](../../docs/coverage.md) · [Session relative volume service](../local-rest-research.md#session-relative-volume) · [Mapato ya vipindi kwa siku ya biashara](../historical-replay.md#session-returns-by-weekday) · [Total return](../historical-replay.md#point-in-time-session-total-returns) · [Net session total returns](../historical-replay.md#net-session-total-returns) · [Net benchmark comparison](../historical-replay.md#net-benchmark-comparison) · [Net price observation replay](../historical-replay.md#net-returns-with-price-observations) · [Universe close withdrawals](../universe-screen.md#close-withdrawals) · [Compare withdrawn closes](../universe-screen.md#compare-withdrawn-closes) · [Linked return withdrawal evidence](../universe-screen.md#linked-return-withdrawal-evidence) · [Compare total-return ranks](../universe-screen.md#compare-total-return-ranks) · [Point-in-time valuation screen](../financial-statements.md#valuation-screen) · [Sector valuation ranks](../financial-statements.md#sector-valuation-ranks) · [Native / Python / MCP](../historical-replay.md#native-and-python-session-total-returns) · [Total return API](../local-rest-research.md#session-total-returns) · [Benchmark-relative total returns](../historical-replay.md#benchmark-relative-session-total-returns) · [Benchmark CLI, Python and MCP](../historical-replay.md#headless-benchmark-comparison) · [API ya kulinganisha na kipimo rejea](../local-rest-research.md#benchmark-relative-session-total-returns) · [Uchezaji upya wa uchunguzi wa bei](../historical-replay.md#price-observation-history-for-total-returns) · [CLI · Python · MCP](../historical-replay.md#native-price-observation-replay) · [REST · WebSocket · gRPC](../local-rest-research.md#observed-price-histories-for-session-total-returns) · [Gross total-return ranking](../universe-screen.md#gross-total-return-ranking) · [Net total-return ranking](../universe-screen.md#net-total-return-ranking) · [Net return API](../local-rest-research.md#universe-net-total-return-ranks) · [Net return MCP](../local-mcp-research.md#universe-net-total-return-ranks) · [Native · Python](../research-universe-screen.md#native-and-python-gross-total-return-ranking) · [MCP](../local-mcp-research.md#universe-gross-total-return-ranks) · [Research service](../local-rest-research.md#universe-gross-total-return-ranks) · [Gross total-return sector heatmap](../sector-heatmap.md#gross-total-return-sector-heatmap) · [Net total-return sector heatmap](../sector-heatmap.md#net-total-return-sector-heatmap) · [Net sector API](../local-rest-research.md#net-total-return-sector-heatmaps) · [Net sector MCP](../local-mcp-research.md#net-total-return-sector-heatmap) · [Native · Python · MCP](../sector-heatmap.md#native-and-python-gross-sector-heatmaps) · [REST · WebSocket · gRPC](../local-rest-research.md#gross-total-return-sector-heatmaps) · [Compare gross sector heatmaps](../sector-heatmap.md#compare-two-gross-sector-heatmaps) · [Compare net sector heatmaps](../sector-heatmap.md#compare-two-net-sector-heatmaps) · [Comparison API](../local-rest-research.md#compare-gross-total-return-sector-heatmaps) · [Python](../historical-replay.md#native-and-python-session-weekday-returns) · [REST / WebSocket / gRPC](../local-rest-research.md#session-returns-by-weekday) · [MCP](../local-mcp-research.md#session-returns-by-weekday) · [Equity target research SDKs](../portfolio-replay.md#equity-target-research-sdks) · [Uigaji wa biashara ya kihistoria kwa kutumia tathmini ya thamani](../cross-sectional-paper.md#valuation-ranked-paper-replay) · [Uthibitishaji wa tathmini kwa vipindi vinavyofuatana](../cross-sectional-walk-forward.md#valuation-walk-forward) · [Historia ya nafasi kwa jumla ya mapato](../universe-screen.md#total-return-ranking-history) · [Mgawanyo wa hisa katika leja ya majaribio](../paper-ledger.md#paper-ledger-splits) · [Uigaji wa mkakati unaozingatia mgawanyo wa hisa](../cross-sectional-paper.md#split-adjusted-strategy-replay) · [Mikakati ya majaribio ya jumla ya mapato](../cross-sectional-paper.md#total-return-paper-strategies) · [Malipo ya fedha kwa sehemu za hisa](../cross-sectional-paper.md#strategy-cash-in-lieu) · [Marekebisho ya uwiano wa mgawanyo wa hisa](../cross-sectional-paper.md#strategy-split-ratio-corrections) · [Kufuta na kupanga upya mgawanyo wa hisa](../cross-sectional-paper.md#strategy-split-cancellations-and-rescheduling) · [Marekebisho ya mgawanyo wa hisa baada ya utekelezaji](../cross-sectional-paper.md#strategy-split-revisions-after-fills) · [Marekebisho ya migawanyo mfululizo ya hisa](../cross-sectional-paper.md#strategy-revisions-across-later-splits) · [Mabadiliko ya tarehe ya mgawanyo wa hisa yaliyotangazwa baadaye](../cross-sectional-paper.md#strategy-backdated-split-replacements) · [Ripoti ya kwanza ya mgawanyo wa hisa iliyochelewa](../cross-sectional-paper.md#strategy-first-time-late-split-reports) · [Miamala iliyochelewa wakati wa mgawanyo wa hisa](../cross-sectional-paper.md#strategy-delayed-fills-across-splits) · [Malipo ya kufutwa kwenye orodha baada ya mgawanyo wa hisa](../cross-sectional-paper.md#strategy-delisting-cash-after-split-corrections) · [Uwasilishaji wa hisa za kampuni mrithi baada ya mgawanyo](../cross-sectional-paper.md#strategy-successor-deliveries-after-split-revisions) · [Marejesho ya mtaji baada ya mgawanyo wa hisa](../cross-sectional-paper.md#strategy-capital-returns-after-split-revisions) · [Marejesho ya mtaji katika viwango vya mapato ghafi](../universe-screen.md#gross-ranking-history-with-capital-returns) · [Uchujaji wenye marejesho ya mtaji](../universe-screen.md#gross-screening-with-capital-returns)

<!-- section:02 -->
## Anzisha kituo kinachobebeka

Pakua browser-terminal-attempt-N kutoka ukaguzi wa GitHub uliofaulu. Fungua MarketWeft-browser-0.418.0.zip, weka dist/ karibu na serve-terminal.mjs na endesha amri humo. Fungua http://127.0.0.1:4173/ kwa kivinjari kinachotumia WebAssembly, Canvas, BigInt na IndexedDB. Tumia Node.js 22.12 au mpya zaidi. Usakinishaji wa npm hauhitajiki. Subiri Offline ready kabla ya kukata mtandao.

```sh
node serve-terminal.mjs
```

[GitHub Actions](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml) · [docs/platforms.md](../../docs/platforms.md) · [Windows WebKit](../../docs/platforms.md#windows-webkit-portable-upgrade) · [Linux native verification](../../docs/platforms.md#linux-native-verification) · [Ubuntu desktop package](../../docs/platforms.md#ubuntu-desktop-package) · [Ubuntu upgrade verification](../../docs/platforms.md#verify-an-ubuntu-package-upgrade) · [Ubuntu package provenance](../../docs/platforms.md#verify-ubuntu-package-provenance)

<!-- section:03 -->
## Cheza mfano wa NYSE

Katika Historical replay chagua Start demo. Next event husonga, Previous event hurudi, Play na Pause hudhibiti uchezaji, na Reset hufuta historia iliyoonekana. Chati huanza tupu. Kinara huonekana baada ya muda wake. Event time ni mwanzo au mpaka wa kipindi. Observed at ni wakati habari inapopatikana. Kasi hubadili mwendo wa kuonyesha tu.

Oktoba 31, 2025 hufunguka 13:30 UTC (UTC−04:00), na Novemba 3 hufunguka 14:30 UTC (UTC−05:00). Sehemu iliyokosekana kuanzia 15:00 hujulikana 15:30. Thanksgiving haina sehemu za soko. Novemba 28 hufungwa mapema saa 18:00 UTC baada ya vinara saba vya dakika 30. Kuna vipindi 20, vinara 253 na matukio 294, bei za kutungwa na saa za NYSE zilizochapishwa.

Fungua Historical replay → Start split demo na badili Price basis kati ya Raw na Split-adjusted kwenye tukio moja. Mgawanyo wa 2 kwa 1 unatangazwa na kuonekana kabla ya kuanza kutumika. Hadi hapo mionekano inalingana. Ukianza kutumika, bei ya mwisho kabla yake inabadilika kutoka 106.50 asili hadi 53.25 iliyorekebishwa, na kiasi kinaongezeka mara mbili. Kinara cha kwanza baadaye kinabaki 53.00. Kwa data yako, pakia Corporate actions CSV ya chombo, thibitisha OHLCV asili na toa kalenda. Uwiano wa mwisho ulioonekana hutumika ukianza kuwa halali. Ripoti iliyochelewa au masahihisho hubadili mwonekano kuanzia wakati wa kuonekana. Historia asili inabaki.

```csv
instrument,announced_at,effective_at,observed_at,new_shares,old_shares
DEMO:SPLIT,2025-06-02T14:15:00Z,2025-06-03T14:00:00Z,2025-06-02T14:20:00Z,2,1
```

Fungua Historical replay → Start dividend demo ufuatilie hisa 100 zenye haki kwa kila gawio. Tarehe ya bila gawio huweka USD 25.00 ya kupokea. Marekebisho huifikisha USD 30.00 na tarehe mpya ya kulipa huchelewesha kuingia kwa pesa. Ripoti iliyochelewa huandika EUR 10.00 ikionekana. Sahihisho baada ya malipo huacha USD 28.00. Rudi nyuma kuona salio la awali. Kwa data yako pakia Cash dividends CSV na weka Entitled shares per distribution. Tumia kitambulisho kilekile unapofanya marekebisho. Leja hutenganisha sarafu na kuhifadhi maingizo ya awali pamoja na bei asili.

```csv
instrument,dividend_id,announced_at,ex_at,pay_at,observed_at,currency,amount_per_share
DEMO:DIVIDEND,ALPHA,2025-06-02T14:03:00Z,2025-06-03T14:00:00Z,2025-06-04T12:00:00Z,2025-06-02T14:05:00Z,USD,0.250000
```

Fungua Historical replay → Open universe replay → Start universe demo. Saa 14:05 UTC ALFA pekee ni mwanachama, na BETA hujiunga 14:10. Kuondolewa kwa ALFA kuanzia 14:20 kunajulikana 14:25. Kufutwa kwa orodha ya BETA kuanzia 14:30 kunajulikana 14:35. Rudi nyuma au uliza kwa Effective time na Known time tofauti. Pakia Universe membership CSV yako. Hifadhi kitambulisho cha badiliko unapokisahihisha na tumia kitambulisho kipya cha orodha alama ikitumika tena.

```csv
universe,change_id,listing_id,instrument,effective_at,observed_at,action
DEMO-BASKET,BETA-JOIN,BETA-001,DEMO:BETA,2025-06-02T14:10:00Z,2025-06-02T14:05:00Z,add
```

Katika Universe screen chagua Load demo prices na weka 14:00 UTC kama msingi. Saa 14:05 ALFA inaongoza kwa 1%. BETA inaingia 14:10 na haina nafasi hadi bei yake ya kufunga ijulikane 14:12. Tumia muda wa kuanza kutumika 14:10 na linganisha taarifa zilizojulikana 14:12 na 14:16. Faida ya BETA inashuka kutoka 12% hadi 1% baada ya marekebisho. Kwa muda wa 14:20, ALFA huondoka taarifa ya kuondolewa inapojulikana 14:25. Pakia Universe prices CSV yenye vitambulisho vya orodha na bei za muda kamili. Mwanachama hukosa nafasi ikiwa bei ya msingi au mwisho haipo.

```csv
universe,listing_id,price_at,observed_at,close
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:12:00Z,56
```

Baada ya kupakia bei za mfano, chagua Load demo sectors katika Sector heatmap. Saa 14:10 UTC ramani inafunika 60% ya uzito unaojulikana. Bei ya BETA ikijulikana 14:12, ufunikaji unafika 100% na mchango ulioangaliwa unapanda kutoka 1.2% hadi 6%. Marekebisho ya 14:16 yanahamisha BETA kutoka Financials hadi Technology. Fungua kigae kuona nafasi, mchango na nyakati za uainishaji. Pakia Sector and weight CSV kwa ripoti zako.

```csv
universe,listing_id,effective_at,observed_at,sector,weight
DEMO-BASKET,BETA-001,2025-06-02T14:05:00Z,2025-06-02T14:16:00Z,Technology,0.4
```

Fungua Historical replay → Open financial statements → Start financial demo. Original filing inaonyesha P/E ya 10×. Kwa wakati huohuo wa uthamini, Restatement observed inaonyesha 15× na ukosefu wa usawa wa hisa za kawaida. Revised capitalization inaongeza P/E hadi 20×. Pakia Annual filings CSV na Capitalization CSV ya hiari ili kutafuta mtoaji wako kwa muda uliochagua.

```csv
issuer_id,filing_id,fiscal_start,fiscal_end,published_at,observed_at,currency,revenue,common_net_income,common_equity,operating_cash_flow
DEMO-ALFA,ALFA-FY24-A1,2024-01-01,2024-12-31,2025-04-03T14:15:00Z,2025-04-03T14:20:00Z,USD,8000000000,800000000,,-250000000
```

```csv
issuer_id,source_id,valuation_at,observed_at,currency,market_cap
DEMO-ALFA,ALFA-CAP,2025-04-03T14:00:00Z,2025-04-03T14:01:00Z,USD,12000000000
```

Fungua Historical replay → Open economic calendar → Start calendar demo. Kabla ya kutolewa, matarajio ni 2.5% na matokeo halisi hayapatikani. Actual observed inaonyesha 2.7% saa 14:32 UTC. Revised actual inaonyesha 2.8% na Release evidence ina marekebisho yote mawili. Pakia Macro calendar CSV kwa matoleo yako yenye tarehe.

```csv
release_id,series_id,reference_date,unit,record_id,kind,published_at,observed_at,scheduled_at,value,supersedes
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A0,actual,2025-04-03T14:30:00Z,2025-04-03T14:32:00Z,,2.7,
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A1,revision,2025-04-03T14:40:00Z,2025-04-03T14:45:00Z,,2.6,CPI-A0
```

Fungua Historical replay → Open option chain → Start option demo. Jozi ya Aprili yenye bei ya utekelezaji 100 huanza karibu 20% IV. Late option quote huonyesha call ya bei 90 kwenye 25% IV, na Corrected spread hurejesha uthamini wa put. Fungua Implied volatility surface kulinganisha tarehe za kuisha. Pakia Underlying CSV na Option quotes CSV kwa nukuu zako.

```csv
underlying,currency,quote_at,observed_at,spot,rate,dividend_yield
DEMO:OPT,USD,2025-04-03T13:59:00Z,2025-04-03T13:59:00Z,100,0.03,0.01
```

```csv
contract_id,underlying,currency,side,expiry,strike,quote_at,observed_at,bid,ask
APR-C100,DEMO:OPT,USD,call,2026-04-03T14:00:00Z,100,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,8.807321,8.847321
```

Fungua Historical replay → Open replay alerts → Start alert demo. First crossing inaonyesha arifa moja ya kizingiti. Correction observed inaonyesha sampuli iliyorekebishwa na uvukaji wa wastani unaosonga. Full alert replay inaonyesha arifa nane. Tumia Save to alert inbox mara mbili. Mara ya kwanza inahifadhi rekodi nane na mara ya pili hakuna mpya. Pakia Alert rules CSV na Alert observations CSV kwa data yako.

```csv
rule_id,revision_id,series_id,effective_at,observed_at,kind,direction,operand
LEVEL,R1,DEMO.CLOSE,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,threshold,either,5
```

```csv
observation_id,series_id,measured_at,observed_at,value
O2,DEMO.CLOSE,2025-04-03T14:02:00Z,2025-04-03T14:02:00Z,6
```

Fungua Historical replay → Open paper ledger → Start paper demo. Songa kutoka akiba ya 503 hadi utekelezaji mmoja wa sehemu unaoacha 801.6. Final account inaonyesha 663.7 na faida iliyopatikana ya 13 baada ya kusimamisha. Pakia Paper events CSV kujaribu matukio yako.

```csv
event_id,observed_at,kind,order_id,instrument,side,shares,price,source_id,price_at
OPEN,2025-04-03T14:00:00Z,submit,BUY,DEMO:AAA,buy,10,50,,
FILL1,2025-04-03T14:02:00Z,fill,BUY,,,4,49,Q1,2025-04-03T14:01:00Z
```

Fungua Historical replay → Open bar backtest → Start backtest demo. Ishara ya 14:05 UTC inaweka agizo la kununua. Pengo la 14:06 halitekelezi agizo. Bei ya kufunga 14:07 inaruhusu hisa mbili. Final backtest inaonyesha thamani ya 957.8. Pakia CSV za vipindi na baa kwa historia yako.

Katika onyesho la majaribio kwa historia, endesha Walk-forward validation kwa vipindi sita vya mafunzo na viwili vya majaribio. Dirisha la kwanza kamili linaonekana saa 14:09 UTC. Jozi 1:2 inashinda katika mafunzo na inatumika katika vipindi vyote viwili vya majaribio, vinavyoanza na akaunti mpya.

Katika onyesho la majaribio kwa historia, endesha Seeded scenarios kwa mbegu 20250403, njia 256 na mabadiliko manane kwa kila njia. Thamani ya mwisho ya msingi ni 957.8 na mediani ya matukio ni 997.6. Tarehe ya mwisho, data na mbegu zilezile hutoa jedwali lilelile la hatari.

Kwenye onyesho la kundi, pakia Delisting proceeds kwa BETA-001 na weka mipaka yote miwili saa 14:35 UTC. Kiasi hakipatikani bado. Saa 14:37 hisa kumi zinastahili 70 USD, na fedha zinaandikwa saa 14:50. Marekebisho yanahifadhi maoni ya awali na kutenga BETA-002.

Fungua Start split revisions demo na uchague Split-adjusted. Tarehe 3 Juni saa 14:10 UTC muda uliorekebishwa unaondoa urekebishaji wa awali. Saa 14:20 uwiano wa matukio mawili unazidishwa. Kughairi SPLIT-A saa 14:30 kunaacha SPLIT-B na mishumaa asili.

Fungua Start dividend entitlement demo. ALPHA huanza na hisa 100 zinazostahili na kufika 120 baada ya taarifa ya kuchelewa. BETA hutumia hisa 40. Marekebisho ya ALPHA hadi hisa 110 yanarejesha 3 USD baada ya malipo. Rudi nyuma kuona salio la awali.

Kwenye onyesho la kundi, pakia Portfolio replay. Bei ya kufunga ya BETA-001 ya 14:10 UTC inaonekana ikijulikana saa 14:12. Saa 14:45, 70 USD zinazopokelewa zimetenganishwa na 225 EUR za hisa za BETA-002. Saa 14:50 thamani ya hisa na fedha zinafikia 284 USD.

Chagua Compare charts kisha chagua chombo cha kulinganisha. Link by UTC huonyesha muda uleule unaoonekana kwenye paneli zote. Kuza kila paneli kivyake. Nakala huhifadhi vyombo, viashiria na mpangilio wa kiungo.

Chagua Draw measurement, kisha pau iliyopo ya UTC na bei kwa kila ncha. Unapokuza au kusogeza chati, mstari huchorwa upya kwa kutumia viwianishi vilivyohifadhiwa. Nakala ya nafasi ya kazi huhifadhi viwianishi. Programu huonyesha muda kwa sekunde na mabadiliko ya bei kwa kiasi na asilimia.

Fungua Indicators na uweke vipindi vya SMA na EMA kwa idadi ya pau katika kila paneli. Bei za kufunga zikitosha, chati huonyesha thamani za pau iliyochaguliwa ya UTC. Vipindi hubaki ukibadili chombo, ukipakia upya, au ukirejesha nakala.

Fungua Export CSV chini ya chati. Pakua pau za OHLCV kwa uingizaji tena, au jumuisha taarifa za chanzo na wastani wa kusonga uliowashwa kwa uchambuzi. Wastani hubaki wazi hadi bei za kufunga zitoshe.

Chagua Close line kwenye paneli yoyote. Mstari hutumia bei za kufunga zilizorekodiwa na huonyesha kiasi pamoja na viashiria vilivyowashwa. Pau ya UTC ikikosekana, kiashiria kilichounganishwa hakionekani. Nakala huhifadhi aina za chati.

Chagua OHLC bars. Mstari wima unaonyesha bei ya juu na ya chini, alama ya kushoto bei ya kufungua na alama ya kulia bei ya kufunga. Kila paneli huhifadhi aina yake na kiashiria kilichounganishwa hufuata pau sahihi za UTC.

Fungua Timeframe katika paneli yoyote na uandike vipindi vya chanzo na lengwa kwa sekunde. Chati na CSV ya utafiti zinaonyesha pau zilizopatikana. Nakala huhifadhi mfululizo wa awali.

Ongeza CSV ya kalenda katika Timeframe. Vipindi vinaanzia wakati wa kufungua kila kikao na kipindi cha mwisho kinaishia wakati wa kufunga uliowekwa. CSV ya utafiti huandika kalenda na idadi ya pau za chanzo.

Fungua Recorded tick bars na uchague idadi ya miamala na muda wa mwisho wa uchunguzi. Chati huhifadhi mpangilio wa rekodi kwa muda sawa, hutambua pau zisizokamilika na husafirisha namba halisi za mfuatano.

Katika Portfolio replay pakia mfano wa gawio au ongeza CSV. Hoja hutumia hisa za kabla ya tarehe ya ex, huhesabu malipo siku ya kulipa na hutumia marekebisho yanapoonekana.

Baada ya kupakia bei, fungua Relative returns kwenye Universe screen. Chagua vitambulisho viwili vya orodha na wakati halisi wa msingi kwa UTC. Badilisha vikomo vya uchunguzi ili kuona bei za kufunga zinazokosekana na marekebisho, kisha pakua ulinganisho mzima kama CSV.

Fungua Recorded market depth na upakie CSV ya kina cha soko kwa kifaa ulichochagua. Pitia nyakati za uchunguzi ili kuona viwango vya kununua na kuuza, pengo la mfuatano na urejeshaji kwenye nakala inayofuata. Pakua viwango vyote kama CSV.

Fungua Recorded footprint na upakie miamala ya kifaa kilichochaguliwa. Weka dirisha la utekelezaji na kikomo cha uchunguzi ili kuona kiasi cha kununua, kuuza na kisichojulikana katika kila eneo la bei. Pakua alama kamili na tofauti limbikizi kama CSV.

Baada ya kuendesha hoja katika Recorded footprint, fungua Price profiles. Linganisha kiasi kwa bei na idadi ya vipindi vilivyokuwa na miamala katika kila eneo la bei. Weka lengo la eneo la thamani na upakue wasifu kamili kama CSV.

Fungua Rolling risk chini ya Relative returns. Weka kipindi cha UTC, urefu wa dirisha na kipimo cha tete ili kuona mapato yanayopatikana kwa kila orodha na idadi ya sampuli za jozi. Pakua utafiti mzima kama CSV.

Baada ya kupakia bei katika Universe screen, fungua Correlated portfolio scenarios. Weka uzani, mbegu na ada ya kusawazisha tena. Angalia ufunikaji wa mapato kamili na asilimia za njia, kisha pakua njia zote kama CSV.

Kwenye Universe screen, fungua Cross-sectional paper replay na upakie ripoti ya ukwasi. Weka wakati wa uamuzi wa kwanza na vigezo vya kupanga. Kagua chaguo, maagizo, fedha taslimu na thamani ya biashara au pakua historia nzima kama CSV.

Kwenye Cross-sectional paper replay, fungua Corporate cash reports na upakie CSV zinazohusika. Endesha uigaji kukagua haki ya malipo, marekebisho, nafasi zilizorejeshwa na stakabadhi. Pakua rekodi ya fedha kama CSV.

Kwenye Bar backtest, fungua Recorded trade execution na upakie CSV ya miamala. Weka mipaka ya muda wa utekelezaji na wa kujulikana ili kukagua utekelezaji wa sehemu, vitambulisho sahihi, fedha na thamani ya akaunti. Pakua historia yote kama CSV.

Baada ya kurudia viwango, fungua Cross-sectional walk-forward. Linganisha muda wa kutazama nyuma na idadi ya dhamana, kagua majaribio tofauti na thamani zinazokosekana, kisha hamisha alama na vyanzo kama CSV.

Chagua chati na ufungue Time-series formulas. Ingiza usemi wa OHLCV na muda wa mwisho wa uchunguzi, kagua thamani na safu zinazokosekana, kisha hamisha fomula, chanzo, toleo la lugha na matokeo kama CSV.

Pakia historia ya pau na ufungue Formula paper backtest. Weka fomula na mipaka miwili ya wakati. Linganisha utekelezaji wa kiasi cha pau na miamala iliyorekodiwa, kisha hamisha stakabadhi kama CSV.

Pakua kifurushi kutoka jaribio la fomula lililokubaliwa. Kipakie katika eneo jingine ili kurejesha fomula zote, njia ya utekelezaji na mipangilio sahihi ya akaunti. Tumia data na mipaka ileile kurudia matokeo.

[docs/historical-replay.md](../../docs/historical-replay.md) · [replay-sessions.csv](../../crates/core/tests/fixtures/nyse-2025-replay-sessions.csv) · [replay-ohlcv.csv](../../crates/core/tests/fixtures/nyse-2025-replay-ohlcv.csv) · [corporate-actions.md](../../docs/corporate-actions.md) · [split-actions.csv](../../crates/core/tests/fixtures/synthetic-split-actions.csv) · [split-sessions.csv](../../crates/core/tests/fixtures/synthetic-split-sessions.csv) · [split-ohlcv.csv](../../crates/core/tests/fixtures/synthetic-split-ohlcv.csv) · [cash-dividends.md](../../docs/cash-dividends.md) · [cash-dividends.csv](../../crates/core/tests/fixtures/synthetic-cash-dividends.csv) · [universe-membership.md](../../docs/universe-membership.md) · [universe-membership.csv](../../crates/core/tests/fixtures/synthetic-universe.csv) · [universe-screen.md](../../docs/universe-screen.md) · [Rank comparison](../../docs/universe-screen.md#compare-ranks-at-two-cutoffs) · [universe-prices.csv](../../crates/core/tests/fixtures/synthetic-universe-prices.csv) · [sector-heatmap.md](../../docs/sector-heatmap.md) · [Sector heatmap comparison](../../docs/sector-heatmap.md#compare-heatmaps-at-two-cutoffs) Ramani za joto za sekta huhesabu bei za kufunga zilizopanda, zilizoshuka, zisizobadilika na zinazokosekana kwa kila sekta na kundi zima katika nyakati zote mbili. [Sector breadth](../../docs/sector-heatmap.md#sector-breadth) Amri asili ya utafiti na SDK ya Python huzalisha tena ramani za joto za sekta na upana wa soko katika nyakati tofauti. [Native and Python sector heatmaps](../../docs/sector-heatmap.md#native-and-python-sector-heatmaps) Huduma ya utafiti ya ndani hutoa ramani za joto za sekta kupitia REST, WebSocket na gRPC, zikiwa na jumla kamili katika kila ukurasa. [Ramani za joto za sekta kwenye huduma ya ndani](../../docs/local-rest-research.md#sector-heatmaps) · [Ramani za joto za sekta kupitia MCP](../../docs/local-mcp-research.md#sector-heatmaps) · [universe-sectors.csv](../../crates/core/tests/fixtures/synthetic-universe-sectors.csv) · [financial-statements.md](../../docs/financial-statements.md) · [financial-filings.csv](../../crates/core/tests/fixtures/synthetic-financial-filings.csv) · [financial-market-caps.csv](../../crates/core/tests/fixtures/synthetic-financial-market-caps.csv) · [macro-calendar.md](../../docs/macro-calendar.md) · [macro-calendar.csv](../../crates/core/tests/fixtures/synthetic-macro-calendar.csv) · [option-chain.md](../../docs/option-chain.md) · [option-underlying.csv](../../crates/core/tests/fixtures/synthetic-option-underlying.csv) · [option-quotes.csv](../../crates/core/tests/fixtures/synthetic-option-quotes.csv) · [replay-alerts.md](../../docs/replay-alerts.md) · [alert-rules.csv](../../crates/core/tests/fixtures/synthetic-alert-rules.csv) · [alert-observations.csv](../../crates/core/tests/fixtures/synthetic-alert-observations.csv) · [paper-ledger.md](../../docs/paper-ledger.md) · [paper-events.csv](../../crates/core/tests/fixtures/synthetic-paper-events.csv) · [bar-backtest.md](../../docs/bar-backtest.md) · [backtest-sessions.csv](../../crates/core/tests/fixtures/synthetic-backtest-sessions.csv) · [backtest-bars.csv](../../crates/core/tests/fixtures/synthetic-backtest-bars.csv) · [walk-forward.md](../../docs/walk-forward.md) · [seeded-scenarios.md](../../docs/seeded-scenarios.md) · [delisting-proceeds.md](../../docs/delisting-proceeds.md) · [split-revisions.csv](../../crates/core/tests/fixtures/synthetic-split-revisions.csv) · [dividend-positions.csv](../../crates/core/tests/fixtures/synthetic-dividend-positions.csv) · [portfolio-replay.md](../../docs/portfolio-replay.md) · [portfolio-holdings.csv](../../crates/core/tests/fixtures/synthetic-portfolio-holdings.csv) · [chart-workspace.md](../../docs/chart-workspace.md) · [relative-returns.md](../../docs/relative-returns.md) · [recorded-depth.md](../../docs/recorded-depth.md) · [recorded-footprint.md](../../docs/recorded-footprint.md) · [price-profiles.md](../../docs/price-profiles.md) · [listing-risk.md](../../docs/listing-risk.md) · [portfolio-scenarios.md](../../docs/portfolio-scenarios.md) · [cross-sectional-paper.md](../../docs/cross-sectional-paper.md) · [paper-corporate-cash.md](../../docs/paper-corporate-cash.md) · [recorded-trade-execution.md](../../docs/recorded-trade-execution.md) · [cross-sectional-walk-forward.md](../../docs/cross-sectional-walk-forward.md) · [time-series-language.md](../../docs/time-series-language.md) · [formula-paper-backtest.md](../../docs/formula-paper-backtest.md) · [formula-strategy-packages.md](../../docs/formula-strategy-packages.md) · [formula-walk-forward.md](../../docs/formula-walk-forward.md) · [Lengo la kupanga mikakati wakati wa mafunzo](../../docs/formula-walk-forward.md#training-objective) · [formula-functions.md](../../docs/formula-functions.md) · [TypeScript SDK](../../packages/research/README.md) · [Python SDK](../../packages/python-research/README.md) · [MCP](../local-mcp-research.md) · [Research screen](../research-universe-screen.md) · [Rank comparison APIs](../research-universe-screen.md#compare-rank-snapshots) · [Local REST](../local-rest-research.md) · [REST rank comparison](../local-rest-research.md#compare-universe-ranks) · [Rank comparison stream](../local-rest-research.md#stream-rank-comparisons) · [gRPC rank comparison](../local-rest-research.md#rank-comparisons-over-grpc) · [WebSocket](../local-rest-research.md#websocket-streaming) · [gRPC](../local-rest-research.md#grpc-research) · [SQLite audit](../local-rest-research.md#sqlite-audit-receipts) · [Audit recovery](../local-rest-research.md#audit-backup-and-recovery) · [Concurrency](../local-rest-research.md#concurrency-and-retries) · [Managed credentials](../local-rest-research.md#managed-research-credentials) · [Localhost TLS](../local-rest-research.md#localhost-tls) · [Private research](../local-rest-research.md#private-interface-research) · [Research OCI image](../local-rest-research.md#research-oci-image) · [Docker Compose](../local-rest-research.md#private-docker-compose-deployment) · [Kubernetes](../local-rest-research.md#private-kubernetes-deployment) · [Health and metrics](../local-rest-research.md#loopback-health-and-metrics) · [Controlled shutdown](../local-rest-research.md#controlled-shutdown) · [Fresh-volume recovery](../local-rest-research.md#recover-audit-in-a-separate-compose-project) · [Audit snapshot verification](../local-rest-research.md#verify-a-portable-audit-snapshot) · [Restore with a SHA-256 digest](../local-rest-research.md#restore-with-a-trusted-sha-256-digest) · [Research readiness](../local-rest-research.md#research-readiness) · [Source permissions](../source-permissions.md) · [Chart export permission](../source-permissions.md#chart-csv-export) · [Formula use permission](../source-permissions.md#time-series-formulas) · [Formula export permission](../source-permissions.md#formula-csv-export) · [Provider history fixture](../provider-history-fixture.md) · [Provider CSV verification](../provider-history-fixture.md#verify-the-embedded-csv) · [Provider signature verification](../provider-history-fixture.md#verify-a-signed-provider-fixture) · [Provider verification records](../provider-history-fixture.md#provider-verification-records) · [Provider key registry](../provider-history-fixture.md#provider-key-registry) · [Provider key validity windows](../provider-history-fixture.md#provider-key-validity-windows) · [Provider revision replay](../provider-revisions.md) · [Provider bar withdrawals](../provider-revisions.md#withdraw-and-replace-a-bar) · [Provider replay chart](../provider-revisions.md#provider-replay-chart) · [Signed provider revisions](../provider-revisions.md#load-a-signed-provider-revision-fixture) · [Provider replay CSV](../provider-revisions.md#verify-the-source-and-download-the-replay) · [Quarterly financial filings](../financial-statements.md#quarterly-filings-and-trailing-twelve-months) · [Trailing valuation multiples](../financial-statements.md#choose-a-valuation-basis) · [Native financial snapshots](../../packages/python-research/README.md#financial-snapshots) · [MCP financial snapshots](../local-mcp-research.md#financial-snapshots) · [American exercise pricing](../option-chain.md#american-exercise-pricing) · [American implied volatility](../option-chain.md#american-implied-volatility) · [Discrete cash dividends](../option-chain.md#discrete-cash-dividends) · [Cash-dividend implied volatility](../option-chain.md#cash-dividend-implied-volatility) · [Native option snapshots](../../packages/python-research/README.md#option-chain-snapshots) · [Native American option valuations](../../packages/python-research/README.md#american-option-valuations) · [TypeScript option research](../../packages/research/README.md#option-snapshots-and-american-valuations) · [MCP option snapshots](../local-mcp-research.md#option-chain-snapshots) · [MCP American option valuations](../local-mcp-research.md#american-option-valuations) · [REST option snapshots](../local-rest-research.md#option-chain-snapshots) · [REST American option valuations](../local-rest-research.md#american-option-valuations) · [Option snapshots over WebSocket](../local-rest-research.md#option-snapshots-over-websocket) · [Option snapshots over gRPC](../local-rest-research.md#option-snapshots-over-grpc) · [American valuations over gRPC](../local-rest-research.md#american-valuations-over-grpc) · [Heikin-Ashi charts](../chart-workspace.md#heikin-ashi) · [Renko charts](../chart-workspace.md#renko) · [Three Line Break](../chart-workspace.md#three-line-break) · [Kagi charts](../chart-workspace.md#kagi) · [Point and Figure](../chart-workspace.md#point-and-figure) · [Recorded range bars](../chart-workspace.md#recorded-range-bars) · [Recorded volume bars](../chart-workspace.md#recorded-volume-bars) · [Wilder RSI](../chart-workspace.md#wilder-relative-strength-index) · [Wilder ATR](../chart-workspace.md#wilder-average-true-range) · [Bollinger Bands](../chart-workspace.md#bollinger-bands) · [Bollinger %B and BandWidth](../chart-workspace.md#bollinger-b-and-bandwidth) · [Donchian Channels](../chart-workspace.md#donchian-channels) · [Keltner Channels](../chart-workspace.md#keltner-channels) · [Stochastic Oscillator](../chart-workspace.md#stochastic-oscillator) · [Williams %R](../chart-workspace.md#williams-r) · [MACD](../chart-workspace.md#macd) · [On-Balance Volume and Accumulation/Distribution](../chart-workspace.md#cumulative-volume-studies) · [Chaikin studies](../chart-workspace.md#chaikin-studies) · [MFI and VWMA](../chart-workspace.md#money-flow-index-and-volume-weighted-moving-average) · [Directional Movement System](../chart-workspace.md#directional-movement-system) · [CCI and ROC](../chart-workspace.md#commodity-channel-index-and-rate-of-change) · [Aroon](../chart-workspace.md#aroon-and-aroon-oscillator) · [Price lines and UTC markers](../chart-workspace.md#horizontal-price-lines-and-utc-time-markers) · [Horizontal rays and trend lines](../chart-workspace.md#horizontal-rays-and-trend-lines) · [Rectangles and parallel channels](../chart-workspace.md#rectangles-and-parallel-channels) · [Polylines and Fibonacci retracements](../chart-workspace.md#polylines-and-fibonacci-retracements) · [Fibonacci price extensions](../chart-workspace.md#fibonacci-price-extensions) · [Fibonacci time zones](../chart-workspace.md#fibonacci-time-zones) · [Ellipses and triangles](../chart-workspace.md#ellipses-and-triangles) · [Chart notes and directional arrows](../chart-workspace.md#chart-notes-and-directional-arrows) · [Price and time ranges](../chart-workspace.md#price-and-time-range-highlights) · [Candlestick pattern replay](../candlestick-patterns.md) · [Candlestick pattern alerts](../replay-alerts.md#candlestick-pattern-alerts) · [Signed webhook delivery](../local-webhook-delivery.md) · [Webhook event export](../replay-alerts.md#export-a-webhook-event) · [Resume delivery](../local-webhook-delivery.md#resume-a-pending-delivery) · [Close area and step line](../chart-workspace.md#close-area-and-step-line) · [Baseline chart](../chart-workspace.md#baseline-chart) · [Close-change histogram](../chart-workspace.md#close-change-histogram) · [Volume-weighted candles](../chart-workspace.md#volume-weighted-candles) · [High-low band](../chart-workspace.md#high-low-band) · [Rebased percent change](../chart-workspace.md#rebased-percent-change) · [Peak-to-trough drawdown](../chart-workspace.md#peak-to-trough-drawdown) · [Confirmed close swings](../chart-workspace.md#confirmed-close-swings) · [Anchored VWAP](../chart-workspace.md#anchored-vwap) · [Pitchfork](../chart-workspace.md#pitchfork) · [Risk/reward drawing](../chart-workspace.md#riskreward-drawing) · [Regression channel](../chart-workspace.md#regression-channel)

<!-- section:04 -->
## Ingiza na cheza data yako

Katika Import CSV weka soko na alama, uchague OHLCV ya UTF-8 yenye ruhusa. Tumia sekunde za Unix, tarehe za UTC au muda wa UTC unaoishia Z kwa mpangilio mkali wa kuongezeka. Tumia hadi nafasi sita za desimali, kiasi kisicho hasi na viwango vya juu na chini vinavyofunika ufunguzi na kufungwa. Safu potovu hukataa uingizaji wote. Weka muda, chanzo, ruhusa na sera ya marekebisho katika Series details.

Weka saa ya mwanzo kwa kila kinara. Katika Historical replay chagua chombo na kalenda ya CSV, kisha sekunde kamili 1–86,400. Andika mipaka ya UTC, tofauti ya dakika wakati wa ufunguzi na regular au early. Gridi inaanza soko likifunguka. Sehemu ya mwisho inaweza kuwa fupi. Vinara nje ya kipindi au gridi hukataliwa. Pengo husogeza saa na huhifadhi bei iliyoonekana.

Kikomo cha msingi kwa faili ni baiti 1,500,000 na vinara 100,000. Usanidi wa ujenzi unaweza kufikia 8 MiB na safu 100,000. Kalenda hukubali 1 MiB, sehemu 10,000 zisizopishana na matukio 200,000. Mgao wa hifadhi ya kivinjari ni tofauti.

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
## Hifadhi nakala, hamisha na rejesha

Workspace backup → Export workspace huhifadhi JSON yenye toleo, CSV asili, chanzo, historia inayoonekana na iliyofichwa, mpangilio, chombo na viashiria. Katika wasifu lengwa chagua Backup file, kagua idadi na ubonyeze Restore workspace. Muamala mmoja hubadilisha katalogi lengwa. Hamisha katalogi iliyopo kwanza ikiwa unaihitaji.

Sasisha kwa skimu, seva, bandari na wasifu uleule. Nafasi ya 0.1.0 huhamia IndexedDB na kusomwa tena kwa uhakiki, huku thamani asili ikihifadhiwa. Funga vichupo vya zamani. Nakala ni maandishi wazi. SHA-256 hukagua ukamilifu. Tumia haki za data kuamua hifadhi, ufikiaji na muda wa kuhifadhi.

[docs/workspace-backup.md](../../docs/workspace-backup.md) · [SECURITY.md](../../SECURITY.md)

<!-- section:06 -->
## Muundo na kanuni za hesabu

Rust hukagua utambulisho, UTC na OHLCV, huhesabu kwa sehemu za milioni zilizo namba kamili na kuunda mpango wa vipindi. React hutumia Wasm hiyohiyo, Canvas kuchora, miamala ya IndexedDB na service worker ya akiba. Namba za marekebisho hugundua uandishi unaogongana. Hali inafungamana na wasifu na anwani asili.

SMA hutumia jumla inayosogea iliyo sahihi. EMA huanza kwenye dirisha kamili la kwanza na kuzungusha kila hatua hadi milioni moja ya sehemu, mbali na sufuri ikiwa sawa. Uchezaji hutumia bei za kufunga zilizofichuliwa. Mwisho wa nafasi ndio wakati wa upatikanaji. Muda halisi wa mtoa data, masahihisho na muda ndani ya kinara huhitaji ingizo tofauti. Safu asili hubaki.

[docs/adr/0002-transactional-history.md](../../docs/adr/0002-transactional-history.md) · [docs/adr/0003-session-replay.md](../../docs/adr/0003-session-replay.md)

<!-- section:07 -->
## Usambazaji na mipaka ya uendeshaji

Hudumia dist/ kwa HTTPS au tumia kizindua cha loopback. Dumisha anwani asili ili kuhifadhi nafasi ya kazi. Bandari, wasifu au dirisha la faragha tofauti lina hifadhi tofauti. Ili kujaribu Tauri jenga wavuti na sakinisha mahitaji ya mfumo. CI hujenga Windows Server 2022, macOS 15 na Ubuntu 24.04 na hukagua dirisha la Linux. Jedwali lina simu, ARM na BSD. Tumia Chromium ya kompyuta kupima.

Muundo wa sasa ni mtumiaji mmoja wa ndani kwa wasifu. Hifadhi data na nakala katika vifaa vilivyoidhinishwa. Uthibitisho wa utambulisho, utengaji, ufuatiliaji, muda wa kuhifadhi na malengo ya kurejesha huhitaji usanifu mwingine uliothibitishwa. ZIP ina taarifa za leseni na CycloneDX SBOM. Lebo ya toleo huanzisha uthibitisho wa kifurushi.

```sh
npm ci
npm run build
cargo run --locked --manifest-path apps/desktop/Cargo.toml
```

[docs/platforms.md](../../docs/platforms.md) · [Tauri](https://v2.tauri.app/start/prerequisites/) · [CycloneDX](../../docs/dependencies.cdx.json)

<!-- section:08 -->
## Angalia huduma ya nje

TradingBotObserverV1 husoma runtime, status, account na portfolio kutoka trading-bot iliyosanidiwa kando. Tumia chanzo kinachoaminika, HTTPS nje ya loopback na tokeni iliyoidhinishwa kutoka usanidi wa mchakato. Tumia wakati wa kila picha ya hali. Picha tupu au huduma iliyo sawa haitoi taarifa zaidi za salio na nafasi. Vitambulisho, maagizo na utekelezaji ni vya huduma ya nje.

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
## Jenga na thibitisha kutoka msimbo

Tumia Node.js 22.12 au mpya na npm, Rustup iliyowekwa rust-toolchain.toml, na Python 3.11 au mpya. Endesha kwenye mzizi wa hazina. Vite huonyesha anwani ya maendeleo, kawaida 5173. Toleo la uzalishaji hutumia 4173. Sakinisha Chromium iliyowekwa kabla ya majaribio.

Ukaguzi unahusu Rust, Wasm, kivinjari, SDK, seva, leseni, SBOM na arifa. Kila tukio hupima wastani zote dhidi ya sehemu ya mwanzo ya hesabu ya pamoja, pamoja na mabadiliko ya saa, pengo na kufungwa mapema. CI husubiri kitambulisho halisi cha ZIP na kulinganisha baiti za kupakua. Lebo inayolingana na toleo huanzisha uthibitisho.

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
## Tambua tatizo na lirudie

Ikiwa bandari inatumika, tumia --port 4174 na hamisha data kwa uhamishaji nje na urejeshaji. Kwa tatizo la nje ya mtandao, fungua toleo la uzalishaji ukiwa mtandaoni na subiri Offline ready. Faili ikikataliwa, kagua safu iliyotajwa, mwanzo wa muda na kalenda ya soko na tarehe.

Hifadhi CSV, kalenda, muda, marekebisho ya Git, kivinjari na saa ya tukio. Ripoti mfano wa kutungwa na hatua ya kwanza iliyoshindwa. Rekodi ya ukaguzi ina ushahidi wa majukwaa na mpango una malengo yanayofuata.

[docs/verification.md](../../docs/verification.md) · [ROADMAP.md](../../ROADMAP.md)

<!-- section:11 -->
## Hazina, michango na leseni

Injini na mifano ziko crates/core, kituo na majaribio apps/terminal, mwenyeji apps/desktop, SDK packages/trading-bot, na zana scripts. Fanya mabadiliko madogo yaliyopimwa. Heshimu haki na arifa, sasisha orodha baada ya kubadili vitegemezi, na toa taarifa ya udhaifu kwa faragha.

Msimbo asili una 0BSD. Vitegemezi vina leseni zao. Matoleo kamili yanafuata Ethnologue 2026 kwa jumla ya wazungumzaji wa lugha ya kwanza na ya pili, pamoja na lugha zote mbili zilizo sawa kwenye nafasi ya 20 baada ya kuzungusha. Miongozo iliyounganishwa na programu zinaweza kutumia Kiingereza.

[CONTRIBUTING.md](../../CONTRIBUTING.md) · [SECURITY.md](../../SECURITY.md) · [THIRD_PARTY_NOTICES](../../THIRD_PARTY_NOTICES) · [0BSD](../../LICENSE) · [Ethnologue 2026](https://www.ethnologue.com/insights/ethnologue200/) · [Ethnologue 2026 · L1 + L2](https://en.wikipedia.org/w/index.php?title=List_of_languages_by_total_number_of_speakers&oldid=1385320542#Ethnologue_(2026))
