<!-- MarketWeft README · locale=ru -->

# MarketWeft

**0.418.0 · 0BSD**

**Языки документации**

[English](../../README.md) · [简体中文](../../docs/readme/README.zh-Hans.md) · [हिन्दी](../../docs/readme/README.hi.md) · [Español](../../docs/readme/README.es.md) · [العربية الفصحى](../../docs/readme/README.ar.md) · [Français](../../docs/readme/README.fr.md) · [বাংলা](../../docs/readme/README.bn.md)
[Português](../../docs/readme/README.pt.md) · [Bahasa Indonesia](../../docs/readme/README.id.md) · [اردو](../../docs/readme/README.ur.md) · **Русский** · [Deutsch](../../docs/readme/README.de.md) · [日本語](../../docs/readme/README.ja.md) · [Naijá](../../docs/readme/README.pcm.md)
[العربي المصري](../../docs/readme/README.arz.md) · [मराठी](../../docs/readme/README.mr.md) · [Tiếng Việt](../../docs/readme/README.vi.md) · [తెలుగు](../../docs/readme/README.te.md) · [Kiswahili](../../docs/readme/README.sw.md) · [Hausa](../../docs/readme/README.ha.md) · [Türkçe](../../docs/readme/README.tr.md)

<!-- section:01 -->
## Возможности MarketWeft

MarketWeft — локальный исследовательский терминал для аналитиков, разработчиков и операторов. Он открывает разрешённые файлы OHLCV, показывает свечи и объёмы, рассчитывает SMA и EMA с фиксированной точкой и сохраняет список наблюдения, инструмент и индикаторы в IndexedDB. После кэширования работает офлайн. Встроенные цены и объёмы синтетические, учётная запись поставщика не нужна.

MarketWeft 0.307.0 предоставляет относительный объём сессии через REST, WebSocket, gRPC и MCP в режиме чтения. MarketWeft 0.7.0 добавляет отбор по ценовой доходности среди участников с учётом данных, известных на момент запроса. Воспроизведение торговых сессий учитывает дробления, денежные дивиденды, состав выборки и делистинги. В репозитории также есть модуль TypeScript с доступом для чтения к отдельному сервису trading-bot и экспериментальная оболочка Tauri. Подключение поставщиков данных, заявки, подписанные установщики и многопользовательский режим остаются в плане. В меню Indicators теперь доступна волатильность Гармана–Класса и Роджерса–Сатчелла в процентах на бар. При окне из двух баров последние значения в прилагаемом примере равны 13,207976% и 13,417559%. [Garman–Klass · Rogers–Satchell](../chart-workspace.md#garmanklass-and-rogerssatchell-volatility) В Recorded footprint пример показывает котировку, известную через две секунды после сделки, и маркаут 1,0000005 на единицу. [Recorded trade markouts](../recorded-footprint.md#recorded-trade-markouts) Нативная команда и Python SDK возвращают те же маркауты сделок и сведения об исходных котировках, что и терминал. [Native and Python markouts](../recorded-footprint.md#native-and-python-trade-markouts) REST, WebSocket, gRPC и MCP только для чтения возвращают одинаковые страницы маркаутов. [Trade markout service](../local-rest-research.md#recorded-trade-markouts) В Indicators доступны волатильность Паркинсона, Янга–Чжана, реализованная и бистепенная волатильность с отдельными периодами и точным CSV. [Rolling log volatility](../chart-workspace.md#rolling-log-volatility) В Indicators доступны FRAMA, SuperSmoother, двухполюсный фильтр верхних частот и Roofing Filter с отдельными настройками для каждой панели и точным CSV. [Adaptive and digital filters](../chart-workspace.md#adaptive-and-digital-filters) В инструментах рисования доступны редактируемые квадратичные и кубические кривые Безье с точной ценой со знаком и временем UTC в средней точке. [Bézier curves](../chart-workspace.md#bézier-curves) Разбивка диапазона свечи показывает обе тени, тело со знаком и полный диапазон, с точным CSV и независимыми отсечками истории. [Candle range breakdown](../chart-workspace.md#candle-range-breakdown) Остаток регрессии, ошибка одношагового прогноза и средняя абсолютная ошибка показывают ошибки со знаком, отдельные периоды накопления и точный CSV. [Forecast error studies](../chart-workspace.md#regression-residual-and-forecast-errors) Нативная оболочка использует Tauri 2.13 и официальную GLib 0.22.11 в Linux. [Native dependencies](../native-advisories.md#upstream-glib) График разделяет гэп открытия и тело свечи со знаком, сохраняет точную предыдущую цену закрытия и воспроизводит CSV при перемотке. [Gap and body contributions](../chart-workspace.md#gap-and-body-contributions) Историческое воспроизведение выявляет строгие внутренние и внешние бары при наблюдаемом закрытии и экспортирует обе свечи как доказательство для оповещения. [Inside and outside bars](../candlestick-patterns.md#inside-and-outside-bars) Скринер на каждый момент отсечения подсчитывает выросшие, снизившиеся и неизменившиеся инструменты и показывает, для скольких недостаёт цены закрытия на заданное время. [Market breadth](../universe-screen.md#market-breadth) Нативная команда исследования и Python SDK возвращают одинаковые показатели ширины рынка и исходные цены закрытия для каждого момента отсечения. [Native and Python breadth](../research-universe-screen.md#native-and-python-market-breadth) REST, WebSocket, gRPC и MCP в режиме чтения могут включать ширину рынка по всему снимку в каждую страницу ранжирования. [Market breadth transports](../local-rest-research.md#market-breadth-in-universe-pages) История ширины рынка строит накопленный чистый рост по точным последовательным ценам закрытия и сохраняет непокрытые интервалы в CSV. [Market breadth history](../universe-screen.md#market-breadth-history) Линии конверсии и базы Ишимоку показывают середины двух недавних диапазонов с отдельными периодами в каждой панели и точными знаковыми значениями CSV. [Ichimoku Conversion and Base](../chart-workspace.md#ichimoku-conversion-and-base) Нативная команда исследования и Python SDK воспроизводят накопленную ширину рынка на той же сетке UTC с пропущенными интервалами и действительным нулём. [Native and Python breadth history](../research-universe-screen.md#native-and-python-cumulative-breadth) REST, WebSocket, gRPC и MCP только для чтения возвращают историю накопленной ширины рынка по страницам со сквозным итогом. [Cumulative breadth API](../local-rest-research.md#cumulative-market-breadth) Облако Ишимоку сдвигает две опережающие линии на 26 баров вперёд и экспортирует значения на исходных барах. [Ichimoku Cloud](../chart-workspace.md#ichimoku-cloud) Запаздывающая линия Ишимоку рисует цену закрытия на 26 баров назад и экспортирует время источника и отображения. [Ichimoku Lagging Span](../chart-workspace.md#ichimoku-lagging-span) Дуги Фибоначчи рисуют четыре редактируемые полуокружности с точными пересечениями базовой линии. [Fibonacci arcs](../chart-workspace.md#fibonacci-arcs) Регрессионный канал Раффа строит линию по закрытиям, а ширину определяет по самому далёкому наблюдаемому максимуму или минимуму. [Raff Regression Channel](../chart-workspace.md#raff-regression-channel) Инструмент Тейла — Сена строит линию по наблюдаемым ценам закрытия и показывает медиану абсолютных остатков. [Theil–Sen Regression](../chart-workspace.md#theilsen-regression) Канал квадратичной регрессии строит кривую между наблюдаемыми отметками UTC и показывает наибольший остаток цены закрытия. [Quadratic Regression Channel](../chart-workspace.md#quadratic-regression-channel) · [Полоса стандартной ошибки среднего регрессии](../chart-workspace.md#regression-mean-error-band) · [Regression Prediction Error Band](../chart-workspace.md#regression-prediction-error-band) Параболический SAR отмечает уровни стопа для каждого направления и экспортирует точные уровни разворота. [Parabolic SAR](../chart-workspace.md#parabolic-sar) Медианное абсолютное отклонение цен закрытия измеряет типичное расстояние до скользящей медианы и сохраняет нули в аналитическом CSV. [Close Median Absolute Deviation](../chart-workspace.md#close-median-absolute-deviation) Межквартильный размах цен закрытия измеряет разность между интерполированными первым и третьим квартилями. [Close Interquartile Range](../chart-workspace.md#close-interquartile-range) · [R² регрессии и стандартное отклонение остатков](../chart-workspace.md#regression-r²-and-residual-standard-deviation) · [Z-оценка серий направлений цены закрытия](../chart-workspace.md#close-direction-runs-z-score) · [Z-оценка тренда Манна–Кендалла](../chart-workspace.md#mannkendall-trend-z-score) · [Forecast Oscillator](../chart-workspace.md#forecast-oscillator) Нативная исследовательская команда и SDK для Python и TypeScript воспроизводят профили объёма и возможностей времени и цены на каждый момент наблюдения. [Recorded price profiles](../price-profiles.md#research-interfaces) REST, WebSocket, gRPC и MCP только для чтения возвращают те же профили постранично, с обеими полными зонами стоимости на каждой странице. [Recorded price profile service](../local-rest-research.md#recorded-price-profiles) Индекс Ulcer вычисляет среднеквадратичную просадку от скользящего максимума закрытий и различает пропуски и нули. [Ulcer Index](../chart-workspace.md#ulcer-index) Диаграмма распределения группирует доходности со знаком между последовательными закрытиями и воспроизводит подсчёты для заданного момента UTC. [Return distribution](../chart-workspace.md#return-distribution-chart) [Накопленное распределение доходности](../chart-workspace.md#cumulative-return-distribution-chart) [Диаграмма рассеяния доходностей с лагом](../chart-workspace.md#return-lag-scatter-chart) [Корреляция доходностей с лагом](../chart-workspace.md#return-lag-correlation-chart) [Эпизоды просадки](../chart-workspace.md#drawdown-episodes-chart) [Месячная сезонность](../chart-workspace.md#monthly-seasonality-chart) [Годовые траектории доходности](../chart-workspace.md#annual-return-paths-chart) [Normal Q–Q](../chart-workspace.md#normal-qq-chart) [CLI · Python](../chart-workspace.md#native-and-python-normal-qq) Нативная исследовательская команда и SDK для Python воспроизводят те же интервалы доходности и число пар на каждый момент UTC. [Return distribution SDKs](../chart-workspace.md#native-and-python-return-distribution) REST, WebSocket, gRPC и MCP только для чтения возвращают распределение постранично и сохраняют полные счётчики на каждой странице. [Return distribution service](../local-rest-research.md#return-distribution) Воспроизведение находит четыре свечных паттерна с длинной тенью к моменту закрытия и сохраняет три предыдущих закрытия для классификации. [Long-shadow patterns](../candlestick-patterns.md#long-shadow-patterns) Нативная исследовательская команда и SDK для Python воспроизводят свечные сканы с исходными индексами контекста и наблюдаемым временем закрытия. [Native and Python pattern scans](../candlestick-patterns.md#native-and-python-pattern-scans) [REST · WebSocket · gRPC · MCP](../local-rest-research.md#candlestick-scans)

[ROADMAP.md](../../ROADMAP.md) · [docs/coverage.md](../../docs/coverage.md) · [Session relative volume service](../local-rest-research.md#session-relative-volume) · [Доходность сессий по дням торговой недели](../historical-replay.md#session-returns-by-weekday) · [Total return](../historical-replay.md#point-in-time-session-total-returns) · [Net session total returns](../historical-replay.md#net-session-total-returns) · [Net benchmark comparison](../historical-replay.md#net-benchmark-comparison) · [Net price observation replay](../historical-replay.md#net-returns-with-price-observations) · [Universe close withdrawals](../universe-screen.md#close-withdrawals) · [Compare withdrawn closes](../universe-screen.md#compare-withdrawn-closes) · [Linked return withdrawal evidence](../universe-screen.md#linked-return-withdrawal-evidence) · [Compare total-return ranks](../universe-screen.md#compare-total-return-ranks) · [Point-in-time valuation screen](../financial-statements.md#valuation-screen) · [Sector valuation ranks](../financial-statements.md#sector-valuation-ranks) · [Native / Python / MCP](../historical-replay.md#native-and-python-session-total-returns) · [Total return API](../local-rest-research.md#session-total-returns) · [Benchmark-relative total returns](../historical-replay.md#benchmark-relative-session-total-returns) · [Benchmark CLI, Python and MCP](../historical-replay.md#headless-benchmark-comparison) · [API сравнения с бенчмарком](../local-rest-research.md#benchmark-relative-session-total-returns) · [Переигрывание наблюдений цен](../historical-replay.md#price-observation-history-for-total-returns) · [CLI · Python · MCP](../historical-replay.md#native-price-observation-replay) · [REST · WebSocket · gRPC](../local-rest-research.md#observed-price-histories-for-session-total-returns) · [Gross total-return ranking](../universe-screen.md#gross-total-return-ranking) · [Net total-return ranking](../universe-screen.md#net-total-return-ranking) · [Net return API](../local-rest-research.md#universe-net-total-return-ranks) · [Net return MCP](../local-mcp-research.md#universe-net-total-return-ranks) · [Native · Python](../research-universe-screen.md#native-and-python-gross-total-return-ranking) · [MCP](../local-mcp-research.md#universe-gross-total-return-ranks) · [Research service](../local-rest-research.md#universe-gross-total-return-ranks) · [Gross total-return sector heatmap](../sector-heatmap.md#gross-total-return-sector-heatmap) · [Net total-return sector heatmap](../sector-heatmap.md#net-total-return-sector-heatmap) · [Net sector API](../local-rest-research.md#net-total-return-sector-heatmaps) · [Net sector MCP](../local-mcp-research.md#net-total-return-sector-heatmap) · [Native · Python · MCP](../sector-heatmap.md#native-and-python-gross-sector-heatmaps) · [REST · WebSocket · gRPC](../local-rest-research.md#gross-total-return-sector-heatmaps) · [Compare gross sector heatmaps](../sector-heatmap.md#compare-two-gross-sector-heatmaps) · [Compare net sector heatmaps](../sector-heatmap.md#compare-two-net-sector-heatmaps) · [Comparison API](../local-rest-research.md#compare-gross-total-return-sector-heatmaps) · [Python](../historical-replay.md#native-and-python-session-weekday-returns) · [REST / WebSocket / gRPC](../local-rest-research.md#session-returns-by-weekday) · [MCP](../local-mcp-research.md#session-returns-by-weekday) · [Equity target research SDKs](../portfolio-replay.md#equity-target-research-sdks) · [Симуляция торговли по оценке компаний](../cross-sectional-paper.md#valuation-ranked-paper-replay) · [Пошаговая проверка стратегий оценки](../cross-sectional-walk-forward.md#valuation-walk-forward) · [История ранжирования по полной доходности](../universe-screen.md#total-return-ranking-history) · [Дробление акций в журнале симуляции](../paper-ledger.md#paper-ledger-splits) · [Симуляция стратегии с учётом дробления акций](../cross-sectional-paper.md#split-adjusted-strategy-replay) · [Имитация стратегий полной доходности](../cross-sectional-paper.md#total-return-paper-strategies) · [Денежный расчёт за дробные акции](../cross-sectional-paper.md#strategy-cash-in-lieu) · [Исправления коэффициентов сплита](../cross-sectional-paper.md#strategy-split-ratio-corrections) · [Отмена и перенос сплитов](../cross-sectional-paper.md#strategy-split-cancellations-and-rescheduling) · [Исправления сплитов после исполнения сделок](../cross-sectional-paper.md#strategy-split-revisions-after-fills) · [Исправления последовательных сплитов](../cross-sectional-paper.md#strategy-revisions-across-later-splits) · [Ретроспективные изменения даты сплита](../cross-sectional-paper.md#strategy-backdated-split-replacements) · [Позднее первое сообщение о сплите](../cross-sectional-paper.md#strategy-first-time-late-split-reports) · [Запоздалые сделки на границе сплита](../cross-sectional-paper.md#strategy-delayed-fills-across-splits) · [Расчёт при делистинге после сплита](../cross-sectional-paper.md#strategy-delisting-cash-after-split-corrections) · [Поставка акций правопреемника после сплита](../cross-sectional-paper.md#strategy-successor-deliveries-after-split-revisions) · [Возврат капитала после сплита](../cross-sectional-paper.md#strategy-capital-returns-after-split-revisions) · [Возврат капитала в рейтинге валовой доходности](../universe-screen.md#gross-ranking-history-with-capital-returns) · [Скрининг с возвратом капитала](../universe-screen.md#gross-screening-with-capital-returns)

<!-- section:02 -->
## Запуск переносимого терминала

Откройте успешный запуск GitHub, скачайте browser-terminal-attempt-N и извлеките MarketWeft-browser-0.418.0.zip. Оставьте dist/ рядом с serve-terminal.mjs и выполните команду в этой папке. Откройте http://127.0.0.1:4173/ в актуальном браузере с WebAssembly, Canvas, BigInt и IndexedDB. Нужен Node.js 22.12 или новее. Установка npm не нужна. Перед отключением дождитесь Offline ready.

```sh
node serve-terminal.mjs
```

[GitHub Actions](https://github.com/Yunushan/marketweft/actions/workflows/verify.yml) · [docs/platforms.md](../../docs/platforms.md) · [Windows WebKit](../../docs/platforms.md#windows-webkit-portable-upgrade) · [Linux native verification](../../docs/platforms.md#linux-native-verification) · [Ubuntu desktop package](../../docs/platforms.md#ubuntu-desktop-package) · [Ubuntu upgrade verification](../../docs/platforms.md#verify-an-ubuntu-package-upgrade) · [Ubuntu package provenance](../../docs/platforms.md#verify-ubuntu-package-provenance)

<!-- section:03 -->
## Воспроизведение примера NYSE

В Historical replay выберите Start demo. Next event продвигает на шаг, Previous event возвращает назад, Play и Pause управляют запуском, Reset очищает показанную историю. График начинается пустым. Свеча появляется при завершении интервала. Event time означает начало интервала или границу сессии. Observed at показывает время доступности. Скорость влияет лишь на темп отображения.

Открытие 31 октября 2025 года в 13:30 UTC (UTC−04:00) сменяется открытием 3 ноября в 14:30 UTC (UTC−05:00). Отсутствие свечи с 15:00 видно в 15:30. В День благодарения интервалов нет. 28 ноября сессия заканчивается в 18:00 UTC после семи получасовых свечей. Пример содержит 20 сессий, 253 свечи и 294 события, синтетические данные и опубликованные часы NYSE.

Откройте Historical replay → Start split demo и переключите Price basis между Raw и Split-adjusted на одном событии. Дробление 2 к 1 объявлено и наблюдается до вступления в силу. До этого виды совпадают. В момент вступления последнее закрытие до дробления меняется с 106.50 в исходном виде на 53.25 в скорректированном, а объём удваивается. Первая свеча после остаётся 53.00. Для своих данных загрузите Corporate actions CSV выбранного инструмента и календарь сессий, подтвердите исходный OHLCV. После вступления применяется последний наблюдаемый коэффициент. Поздние сообщения и исправления меняют вид с момента наблюдения. Исходная история сохраняется.

```csv
instrument,announced_at,effective_at,observed_at,new_shares,old_shares
DEMO:SPLIT,2025-06-02T14:15:00Z,2025-06-03T14:00:00Z,2025-06-02T14:20:00Z,2,1
```

Откройте Historical replay → Start dividend demo для сценария со 100 акциями, дающими право на каждую выплату. В экс-дивидендную дату возникает требование USD 25.00. Пересмотр увеличивает его до USD 30.00, а новая дата выплаты сдвигает зачисление. Запоздавший отчёт зачисляет EUR 10.00 при наблюдении. Коррекция после выплаты оставляет USD 28.00. Вернитесь назад для просмотра прежнего остатка. Для своих данных загрузите Cash dividends CSV и введите Entitled shares per distribution. Используйте один ID выплаты во всех ревизиях. Регистр разделяет валюты и сохраняет проводки и исходные цены.

```csv
instrument,dividend_id,announced_at,ex_at,pay_at,observed_at,currency,amount_per_share
DEMO:DIVIDEND,ALPHA,2025-06-02T14:03:00Z,2025-06-03T14:00:00Z,2025-06-04T12:00:00Z,2025-06-02T14:05:00Z,USD,0.250000
```

Откройте Historical replay → Open universe replay → Start universe demo. В 14:05 UTC входит только ALFA, а в 14:10 добавляется BETA. Об исключении ALFA с 14:20 становится известно в 14:25. О делистинге BETA с 14:30 становится известно в 14:35. Вернитесь назад или задайте независимые Effective time и Known time. Загрузите свой Universe membership CSV. Для исправлений используйте прежний ID изменения, а при повторном использовании тикера задавайте разные идентификаторы листинга.

```csv
universe,change_id,listing_id,instrument,effective_at,observed_at,action
DEMO-BASKET,BETA-JOIN,BETA-001,DEMO:BETA,2025-06-02T14:10:00Z,2025-06-02T14:05:00Z,add
```

В Universe screen нажмите Load demo prices и оставьте базу 14:00 UTC. В 14:05 ALFA лидирует с 1%. В 14:10 входит BETA, но получает место только после появления цены закрытия в 14:12. Задайте эффективное время 14:10 и сравните время знания 14:12 и 14:16. Доходность BETA меняется с 12% на 1%. При эффективном времени 14:20 ALFA исчезает, когда его исключение известно в 14:25. Для своих цен загрузите Universe prices CSV с идентификаторами листинга и точным временем закрытия. При отсутствии начальной или конечной цены участник остаётся без места.

```csv
universe,listing_id,price_at,observed_at,close
DEMO-BASKET,BETA-001,2025-06-02T14:10:00Z,2025-06-02T14:12:00Z,56
```

После загрузки цен нажмите Load demo sectors в Sector heatmap. В 14:10 UTC карта покрывает 60% известного веса. Когда в 14:12 появляется цена BETA, покрытие достигает 100%, а наблюдаемый вклад растёт с 1,2% до 6%. В 14:16 уточнение переводит BETA из Financials в Technology. Откройте плитку, чтобы увидеть место, вклад и время классификации. Для своих данных загрузите Sector and weight CSV.

```csv
universe,listing_id,effective_at,observed_at,sector,weight
DEMO-BASKET,BETA-001,2025-06-02T14:05:00Z,2025-06-02T14:16:00Z,Technology,0.4
```

Откройте Historical replay → Open financial statements → Start financial demo. Original filing показывает P/E 10×. Для того же времени оценки Restatement observed меняет P/E на 15× и показывает отсутствие обыкновенного капитала. Revised capitalization повышает P/E до 20×. Загрузите Annual filings CSV и при необходимости Capitalization CSV для своего эмитента и времени знания.

```csv
issuer_id,filing_id,fiscal_start,fiscal_end,published_at,observed_at,currency,revenue,common_net_income,common_equity,operating_cash_flow
DEMO-ALFA,ALFA-FY24-A1,2024-01-01,2024-12-31,2025-04-03T14:15:00Z,2025-04-03T14:20:00Z,USD,8000000000,800000000,,-250000000
```

```csv
issuer_id,source_id,valuation_at,observed_at,currency,market_cap
DEMO-ALFA,ALFA-CAP,2025-04-03T14:00:00Z,2025-04-03T14:01:00Z,USD,12000000000
```

Откройте Historical replay → Open economic calendar → Start calendar demo. Перед публикацией виден прогноз 2,5%, фактическое значение отсутствует. Actual observed показывает 2,7% в 14:32 UTC. Revised actual выводит 2,8%, а обе поправки можно проследить в Release evidence. Для своих датированных выпусков загрузите Macro calendar CSV.

```csv
release_id,series_id,reference_date,unit,record_id,kind,published_at,observed_at,scheduled_at,value,supersedes
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A0,actual,2025-04-03T14:30:00Z,2025-04-03T14:32:00Z,,2.7,
INFLATION-MAR,DEMO.CPI,2025-03-01,percent,CPI-A1,revision,2025-04-03T14:40:00Z,2025-04-03T14:45:00Z,,2.6,CPI-A0
```

Откройте Historical replay → Open option chain → Start option demo. Апрельская пара со страйком 100 начинает с IV около 20%. Late option quote показывает колл со страйком 90 и IV 25%. Corrected spread восстанавливает расчёт для пута. Откройте Implied volatility surface для сравнения сроков. Свои котировки загружайте через Underlying CSV и Option quotes CSV.

```csv
underlying,currency,quote_at,observed_at,spot,rate,dividend_yield
DEMO:OPT,USD,2025-04-03T13:59:00Z,2025-04-03T13:59:00Z,100,0.03,0.01
```

```csv
contract_id,underlying,currency,side,expiry,strike,quote_at,observed_at,bid,ask
APR-C100,DEMO:OPT,USD,call,2026-04-03T14:00:00Z,100,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,8.807321,8.847321
```

Откройте Historical replay → Open replay alerts → Start alert demo. First crossing показывает одно пересечение порога. Correction observed показывает исправление и пересечение скользящей средней. Full alert replay выдаёт восемь уведомлений. Дважды нажмите Save to alert inbox. Сначала сохраняются восемь записей, при повторе новых записей ноль. Для своих данных загрузите Alert rules CSV и Alert observations CSV.

```csv
rule_id,revision_id,series_id,effective_at,observed_at,kind,direction,operand
LEVEL,R1,DEMO.CLOSE,2025-04-03T14:00:00Z,2025-04-03T14:00:00Z,threshold,either,5
```

```csv
observation_id,series_id,measured_at,observed_at,value
O2,DEMO.CLOSE,2025-04-03T14:02:00Z,2025-04-03T14:02:00Z,6
```

Откройте Historical replay → Open paper ledger → Start paper demo. Перейдите от резерва 503 к единственному частичному исполнению с остатком 801,6. Final account показывает остаток 663,7 и прибыль 13 после остановки. Загрузите Paper events CSV для своих смоделированных событий.

```csv
event_id,observed_at,kind,order_id,instrument,side,shares,price,source_id,price_at
OPEN,2025-04-03T14:00:00Z,submit,BUY,DEMO:AAA,buy,10,50,,
FILL1,2025-04-03T14:02:00Z,fill,BUY,,,4,49,Q1,2025-04-03T14:01:00Z
```

Откройте Historical replay → Open bar backtest → Start backtest demo. Сигнал в 14:05 UTC выставляет покупку. Пропущенный интервал 14:06 не даёт исполнения. Закрытие в 14:07 позволяет исполнить две акции. Final backtest показывает капитал 957,8. Загрузите CSV сессий и баров для своей истории.

В демо бэктеста запустите Walk-forward validation с шестью барами обучения и двумя барами проверки. Первое полное окно появится в 14:09 UTC. На обучении выигрывает пара 1:2, которая остаётся неизменной на двух проверочных барах. Проверка начинается с нового счёта.

В демо бэктеста запустите Seeded scenarios с начальным значением 20250403, 256 траекториями и восемью изменениями на траекторию. Конечный капитал базового прогона равен 957,8, медиана сценариев — 997,6. Одинаковые данные, время отсечения и начальное значение дают ту же таблицу рисков.

В демо состава загрузите Delisting proceeds для BETA-001 и задайте оба среза на 14:35 UTC. Сумма пока неизвестна. В 14:37 по десяти акциям положено 70 USD, а в 14:50 деньги отражаются в журнале. Более поздние корректировки сохраняют ранние срезы, а BETA-002 учитывается отдельно.

Откройте Start split revisions demo и выберите Split-adjusted. 3 июня в 14:10 UTC перенос времени снимает прежнюю поправку. В 14:20 перемножаются коэффициенты двух действий. Отмена SPLIT-A в 14:30 сохраняет действие SPLIT-B и исходные свечи.

Откройте Start dividend entitlement demo. Позиция ALPHA с правом на выплату растёт со 100 до 120 акций после позднего отчёта. Для BETA учитываются 40 акций. Коррекция ALPHA до 110 акций после выплаты сторнирует 3 USD. Перемотайте к прежнему балансу.

В демо состава загрузите Portfolio replay. Закрытие BETA-001 на 14:10 UTC становится видимым в 14:12. В 14:45 его требование на 70 USD отделено от 225 EUR стоимости BETA-002. В 14:50 стоимость акций и полученные выплаты составляют 284 USD.

Выберите Compare charts и инструмент сравнения. Link by UTC выделяет одно видимое время на обеих панелях. Масштаб каждой панели меняется отдельно. Резервная копия сохраняет инструменты, наложения и настройку связи.

Выберите Draw measurement и укажите существующую свечу UTC и цену для каждой точки. При смене масштаба или прокрутке график перестраивает линию по сохранённым координатам. Резервная копия сохраняет координаты. Приложение показывает время в секундах и изменение цены в абсолютном и процентном выражении.

Откройте Indicators и задайте периоды SMA и EMA в свечах для каждой панели. Когда цен закрытия достаточно, график показывает значения для выбранной свечи UTC. Периоды сохраняются при смене инструмента, перезагрузке и восстановлении из копии.

Откройте Export CSV под графиком. Скачайте свечи OHLCV для повторного импорта или добавьте сведения об источнике и включённые скользящие средние для анализа. Значения средних остаются пустыми, пока цен закрытия недостаточно.

Выберите Close line в любом селекторе типа графика. Линия строится по наблюдаемым ценам закрытия и сохраняет объём и включённые индикаторы. Отсутствующей свече UTC не соответствует связанное перекрестие. Резервная копия сохраняет выбранные типы.

Выберите OHLC bars. Вертикальный отрезок показывает максимум и минимум, отметка слева — открытие, справа — закрытие. Панели сохраняют свои типы графика, а связанное перекрестие совпадает по точному времени UTC.

Откройте Timeframe в любой панели и укажите исходный и целевой интервалы в секундах. График и исследовательский CSV показывают покрытие данными. Резервная копия сохраняет исходный ряд.

Добавьте CSV сессий в Timeframe. Интервалы отсчитываются от открытия каждой сессии, а последний заканчивается в указанное время закрытия. Исследовательский CSV сохраняет календарь и покрытие исходными данными.

Откройте Recorded tick bars и выберите число сделок и отсечку наблюдения. График сохраняет порядок записи при одинаковом времени, отмечает неполные бары и экспортирует точные номера последовательности.

В Portfolio replay загрузите пример дивидендов или добавьте CSV. Запрос использует позиции до экс-даты, учитывает выплату в дату платежа и применяет исправления во время их наблюдения.

Загрузите цены и откройте Relative returns в Universe screen. Выберите два идентификатора листинга и точное базовое время UTC. Сдвигайте границы запроса, чтобы увидеть пропуски цен и исправления, затем скачайте полное сравнение в CSV.

Откройте Recorded market depth и загрузите CSV глубины для выбранного инструмента. Переключайте моменты наблюдения, чтобы проверить уровни спроса и предложения, пропуск очередного обновления и восстановление по следующему снимку. Скачайте все уровни в CSV.

Откройте Recorded footprint и загрузите сделки выбранного инструмента. Укажите окно исполнения и границу наблюдения, чтобы увидеть объёмы покупок, продаж и сделок с неизвестной стороной в каждом ценовом интервале. Скачайте полный футпринт и кумулятивную дельту в CSV.

После запроса в Recorded footprint откройте Price profiles. Сравните объём по ценам с числом временных интервалов, в которых торговали в каждом ценовом диапазоне. Задайте целевую долю области стоимости и скачайте полные профили в CSV.

Откройте Rolling risk под Relative returns. Задайте интервал UTC, длину окна и масштаб волатильности, чтобы проверить доступные доходности и число парных наблюдений. Скачайте полное исследование в CSV.

Загрузите цены в Universe screen и откройте Correlated portfolio scenarios. Задайте веса, начальное число генератора и комиссию ребалансировки. Проверьте полноту доходностей и перцентили, затем скачайте все траектории в CSV.

На экране Universe screen откройте Cross-sectional paper replay и загрузите отчёт о ликвидности. Задайте время первого решения и параметры ранжирования, затем проверьте отбор, заявки, денежный остаток и оборот или скачайте полный журнал в CSV.

В Cross-sectional paper replay откройте Corporate cash reports и загрузите нужные CSV. Запустите воспроизведение, чтобы проверить право на выплаты, пересмотры, восстановленные позиции и кассовые записи, затем скачайте журнал в CSV.

В Bar backtest откройте Recorded trade execution и загрузите CSV со сделками. Задайте отсечки исполнения и наблюдения, чтобы проверить поздние частичные исполнения, точные номера записи, деньги и капитал. Скачайте полный журнал в CSV.

После исторического ранжирования откройте Cross-sectional walk-forward. Сравните периоды и количество бумаг, проверьте непересекающиеся тесты и неполные оценки. Экспортируйте результаты и источники в CSV.

Выберите график и откройте Time-series formulas. Введите выражение OHLCV и отсечку наблюдения, проверьте точные значения и недоступные строки. Экспортируйте формулу, источник, версию языка и результаты в CSV.

Загрузите историю баров и откройте Formula paper backtest. Задайте выражения и обе отсечки, сравните исполнение по объёму баров и записанным сделкам, затем выгрузите журнал в CSV.

Скачайте пакет из принятого бэктеста. Загрузите его в другом рабочем пространстве, чтобы восстановить обе формулы, режим исполнения и точные настройки счёта. Повторите результат с теми же данными и отсечками.

[docs/historical-replay.md](../../docs/historical-replay.md) · [replay-sessions.csv](../../crates/core/tests/fixtures/nyse-2025-replay-sessions.csv) · [replay-ohlcv.csv](../../crates/core/tests/fixtures/nyse-2025-replay-ohlcv.csv) · [corporate-actions.md](../../docs/corporate-actions.md) · [split-actions.csv](../../crates/core/tests/fixtures/synthetic-split-actions.csv) · [split-sessions.csv](../../crates/core/tests/fixtures/synthetic-split-sessions.csv) · [split-ohlcv.csv](../../crates/core/tests/fixtures/synthetic-split-ohlcv.csv) · [cash-dividends.md](../../docs/cash-dividends.md) · [cash-dividends.csv](../../crates/core/tests/fixtures/synthetic-cash-dividends.csv) · [universe-membership.md](../../docs/universe-membership.md) · [universe-membership.csv](../../crates/core/tests/fixtures/synthetic-universe.csv) · [universe-screen.md](../../docs/universe-screen.md) · [Rank comparison](../../docs/universe-screen.md#compare-ranks-at-two-cutoffs) · [universe-prices.csv](../../crates/core/tests/fixtures/synthetic-universe-prices.csv) · [sector-heatmap.md](../../docs/sector-heatmap.md) · [Sector heatmap comparison](../../docs/sector-heatmap.md#compare-heatmaps-at-two-cutoffs) Тепловые карты секторов подсчитывают растущие, падающие, неизменные и отсутствующие цены закрытия по секторам и всей выборке на обе даты. [Sector breadth](../../docs/sector-heatmap.md#sector-breadth) Нативная исследовательская команда и Python SDK воспроизводят тепловые карты секторов и ширину рынка на независимые даты. [Native and Python sector heatmaps](../../docs/sector-heatmap.md#native-and-python-sector-heatmaps) Локальный исследовательский сервис выдаёт секторные тепловые карты через REST, WebSocket и gRPC с полными итогами на каждой странице. [Секторные тепловые карты в локальном сервисе](../../docs/local-rest-research.md#sector-heatmaps) · [Секторные тепловые карты через MCP](../../docs/local-mcp-research.md#sector-heatmaps) · [universe-sectors.csv](../../crates/core/tests/fixtures/synthetic-universe-sectors.csv) · [financial-statements.md](../../docs/financial-statements.md) · [financial-filings.csv](../../crates/core/tests/fixtures/synthetic-financial-filings.csv) · [financial-market-caps.csv](../../crates/core/tests/fixtures/synthetic-financial-market-caps.csv) · [macro-calendar.md](../../docs/macro-calendar.md) · [macro-calendar.csv](../../crates/core/tests/fixtures/synthetic-macro-calendar.csv) · [option-chain.md](../../docs/option-chain.md) · [option-underlying.csv](../../crates/core/tests/fixtures/synthetic-option-underlying.csv) · [option-quotes.csv](../../crates/core/tests/fixtures/synthetic-option-quotes.csv) · [replay-alerts.md](../../docs/replay-alerts.md) · [alert-rules.csv](../../crates/core/tests/fixtures/synthetic-alert-rules.csv) · [alert-observations.csv](../../crates/core/tests/fixtures/synthetic-alert-observations.csv) · [paper-ledger.md](../../docs/paper-ledger.md) · [paper-events.csv](../../crates/core/tests/fixtures/synthetic-paper-events.csv) · [bar-backtest.md](../../docs/bar-backtest.md) · [backtest-sessions.csv](../../crates/core/tests/fixtures/synthetic-backtest-sessions.csv) · [backtest-bars.csv](../../crates/core/tests/fixtures/synthetic-backtest-bars.csv) · [walk-forward.md](../../docs/walk-forward.md) · [seeded-scenarios.md](../../docs/seeded-scenarios.md) · [delisting-proceeds.md](../../docs/delisting-proceeds.md) · [split-revisions.csv](../../crates/core/tests/fixtures/synthetic-split-revisions.csv) · [dividend-positions.csv](../../crates/core/tests/fixtures/synthetic-dividend-positions.csv) · [portfolio-replay.md](../../docs/portfolio-replay.md) · [portfolio-holdings.csv](../../crates/core/tests/fixtures/synthetic-portfolio-holdings.csv) · [chart-workspace.md](../../docs/chart-workspace.md) · [relative-returns.md](../../docs/relative-returns.md) · [recorded-depth.md](../../docs/recorded-depth.md) · [recorded-footprint.md](../../docs/recorded-footprint.md) · [price-profiles.md](../../docs/price-profiles.md) · [listing-risk.md](../../docs/listing-risk.md) · [portfolio-scenarios.md](../../docs/portfolio-scenarios.md) · [cross-sectional-paper.md](../../docs/cross-sectional-paper.md) · [paper-corporate-cash.md](../../docs/paper-corporate-cash.md) · [recorded-trade-execution.md](../../docs/recorded-trade-execution.md) · [cross-sectional-walk-forward.md](../../docs/cross-sectional-walk-forward.md) · [time-series-language.md](../../docs/time-series-language.md) · [formula-paper-backtest.md](../../docs/formula-paper-backtest.md) · [formula-strategy-packages.md](../../docs/formula-strategy-packages.md) · [formula-walk-forward.md](../../docs/formula-walk-forward.md) · [Критерий выбора стратегии при обучении](../../docs/formula-walk-forward.md#training-objective) · [formula-functions.md](../../docs/formula-functions.md) · [TypeScript SDK](../../packages/research/README.md) · [Python SDK](../../packages/python-research/README.md) · [MCP](../local-mcp-research.md) · [Research screen](../research-universe-screen.md) · [Rank comparison APIs](../research-universe-screen.md#compare-rank-snapshots) · [Local REST](../local-rest-research.md) · [REST rank comparison](../local-rest-research.md#compare-universe-ranks) · [Rank comparison stream](../local-rest-research.md#stream-rank-comparisons) · [gRPC rank comparison](../local-rest-research.md#rank-comparisons-over-grpc) · [WebSocket](../local-rest-research.md#websocket-streaming) · [gRPC](../local-rest-research.md#grpc-research) · [SQLite audit](../local-rest-research.md#sqlite-audit-receipts) · [Audit recovery](../local-rest-research.md#audit-backup-and-recovery) · [Concurrency](../local-rest-research.md#concurrency-and-retries) · [Managed credentials](../local-rest-research.md#managed-research-credentials) · [Localhost TLS](../local-rest-research.md#localhost-tls) · [Private research](../local-rest-research.md#private-interface-research) · [Research OCI image](../local-rest-research.md#research-oci-image) · [Docker Compose](../local-rest-research.md#private-docker-compose-deployment) · [Kubernetes](../local-rest-research.md#private-kubernetes-deployment) · [Health and metrics](../local-rest-research.md#loopback-health-and-metrics) · [Controlled shutdown](../local-rest-research.md#controlled-shutdown) · [Fresh-volume recovery](../local-rest-research.md#recover-audit-in-a-separate-compose-project) · [Audit snapshot verification](../local-rest-research.md#verify-a-portable-audit-snapshot) · [Restore with a SHA-256 digest](../local-rest-research.md#restore-with-a-trusted-sha-256-digest) · [Research readiness](../local-rest-research.md#research-readiness) · [Source permissions](../source-permissions.md) · [Chart export permission](../source-permissions.md#chart-csv-export) · [Formula use permission](../source-permissions.md#time-series-formulas) · [Formula export permission](../source-permissions.md#formula-csv-export) · [Provider history fixture](../provider-history-fixture.md) · [Provider CSV verification](../provider-history-fixture.md#verify-the-embedded-csv) · [Provider signature verification](../provider-history-fixture.md#verify-a-signed-provider-fixture) · [Provider verification records](../provider-history-fixture.md#provider-verification-records) · [Provider key registry](../provider-history-fixture.md#provider-key-registry) · [Provider key validity windows](../provider-history-fixture.md#provider-key-validity-windows) · [Provider revision replay](../provider-revisions.md) · [Provider bar withdrawals](../provider-revisions.md#withdraw-and-replace-a-bar) · [Provider replay chart](../provider-revisions.md#provider-replay-chart) · [Signed provider revisions](../provider-revisions.md#load-a-signed-provider-revision-fixture) · [Provider replay CSV](../provider-revisions.md#verify-the-source-and-download-the-replay) · [Quarterly financial filings](../financial-statements.md#quarterly-filings-and-trailing-twelve-months) · [Trailing valuation multiples](../financial-statements.md#choose-a-valuation-basis) · [Native financial snapshots](../../packages/python-research/README.md#financial-snapshots) · [MCP financial snapshots](../local-mcp-research.md#financial-snapshots) · [American exercise pricing](../option-chain.md#american-exercise-pricing) · [American implied volatility](../option-chain.md#american-implied-volatility) · [Discrete cash dividends](../option-chain.md#discrete-cash-dividends) · [Cash-dividend implied volatility](../option-chain.md#cash-dividend-implied-volatility) · [Native option snapshots](../../packages/python-research/README.md#option-chain-snapshots) · [Native American option valuations](../../packages/python-research/README.md#american-option-valuations) · [TypeScript option research](../../packages/research/README.md#option-snapshots-and-american-valuations) · [MCP option snapshots](../local-mcp-research.md#option-chain-snapshots) · [MCP American option valuations](../local-mcp-research.md#american-option-valuations) · [REST option snapshots](../local-rest-research.md#option-chain-snapshots) · [REST American option valuations](../local-rest-research.md#american-option-valuations) · [Option snapshots over WebSocket](../local-rest-research.md#option-snapshots-over-websocket) · [Option snapshots over gRPC](../local-rest-research.md#option-snapshots-over-grpc) · [American valuations over gRPC](../local-rest-research.md#american-valuations-over-grpc) · [Heikin-Ashi charts](../chart-workspace.md#heikin-ashi) · [Renko charts](../chart-workspace.md#renko) · [Three Line Break](../chart-workspace.md#three-line-break) · [Kagi charts](../chart-workspace.md#kagi) · [Point and Figure](../chart-workspace.md#point-and-figure) · [Recorded range bars](../chart-workspace.md#recorded-range-bars) · [Recorded volume bars](../chart-workspace.md#recorded-volume-bars) · [Wilder RSI](../chart-workspace.md#wilder-relative-strength-index) · [Wilder ATR](../chart-workspace.md#wilder-average-true-range) · [Bollinger Bands](../chart-workspace.md#bollinger-bands) · [Bollinger %B and BandWidth](../chart-workspace.md#bollinger-b-and-bandwidth) · [Donchian Channels](../chart-workspace.md#donchian-channels) · [Keltner Channels](../chart-workspace.md#keltner-channels) · [Stochastic Oscillator](../chart-workspace.md#stochastic-oscillator) · [Williams %R](../chart-workspace.md#williams-r) · [MACD](../chart-workspace.md#macd) · [On-Balance Volume and Accumulation/Distribution](../chart-workspace.md#cumulative-volume-studies) · [Chaikin studies](../chart-workspace.md#chaikin-studies) · [MFI and VWMA](../chart-workspace.md#money-flow-index-and-volume-weighted-moving-average) · [Directional Movement System](../chart-workspace.md#directional-movement-system) · [CCI and ROC](../chart-workspace.md#commodity-channel-index-and-rate-of-change) · [Aroon](../chart-workspace.md#aroon-and-aroon-oscillator) · [Price lines and UTC markers](../chart-workspace.md#horizontal-price-lines-and-utc-time-markers) · [Horizontal rays and trend lines](../chart-workspace.md#horizontal-rays-and-trend-lines) · [Rectangles and parallel channels](../chart-workspace.md#rectangles-and-parallel-channels) · [Polylines and Fibonacci retracements](../chart-workspace.md#polylines-and-fibonacci-retracements) · [Fibonacci price extensions](../chart-workspace.md#fibonacci-price-extensions) · [Fibonacci time zones](../chart-workspace.md#fibonacci-time-zones) · [Ellipses and triangles](../chart-workspace.md#ellipses-and-triangles) · [Chart notes and directional arrows](../chart-workspace.md#chart-notes-and-directional-arrows) · [Price and time ranges](../chart-workspace.md#price-and-time-range-highlights) · [Candlestick pattern replay](../candlestick-patterns.md) · [Candlestick pattern alerts](../replay-alerts.md#candlestick-pattern-alerts) · [Signed webhook delivery](../local-webhook-delivery.md) · [Webhook event export](../replay-alerts.md#export-a-webhook-event) · [Resume delivery](../local-webhook-delivery.md#resume-a-pending-delivery) · [Close area and step line](../chart-workspace.md#close-area-and-step-line) · [Baseline chart](../chart-workspace.md#baseline-chart) · [Close-change histogram](../chart-workspace.md#close-change-histogram) · [Volume-weighted candles](../chart-workspace.md#volume-weighted-candles) · [High-low band](../chart-workspace.md#high-low-band) · [Rebased percent change](../chart-workspace.md#rebased-percent-change) · [Peak-to-trough drawdown](../chart-workspace.md#peak-to-trough-drawdown) · [Confirmed close swings](../chart-workspace.md#confirmed-close-swings) · [Anchored VWAP](../chart-workspace.md#anchored-vwap) · [Pitchfork](../chart-workspace.md#pitchfork) · [Risk/reward drawing](../chart-workspace.md#riskreward-drawing) · [Regression channel](../chart-workspace.md#regression-channel)

<!-- section:04 -->
## Импорт и воспроизведение своих данных

В Import CSV укажите площадку и символ и выберите разрешённый UTF-8 OHLCV. Используйте строго возрастающие секунды Unix, даты UTC или метки UTC с Z. Допустимо до шести знаков после запятой. Объём неотрицателен, максимум и минимум охватывают цены открытия и закрытия. Ошибка строки отменяет весь импорт. В Series details укажите интервал, источник, право и способ корректировки.

Для воспроизведения отметьте свечи временем начала. В Historical replay укажите инструмент, календарь CSV и целые секунды интервала (1–86 400). В календаре укажите границы UTC, смещение при открытии и regular или early. Сетка начинается при открытии, последняя ячейка может быть короче. Свечи вне сессии или сетки отклоняются. Пропуск продвигает время и сохраняет показанные цены.

По умолчанию файл ограничен 1 500 000 байт и 100 000 свечей. При сборке можно настроить до 8 МиБ и 100 000 строк. Календарь допускает 1 МиБ, 10 000 непересекающихся отрезков и 200 000 событий. Квота браузера действует отдельно.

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
## Резервное копирование, миграция и восстановление

Workspace backup → Export workspace сохраняет версионный JSON с исходными CSV, происхождением, видимыми и скрытыми историями, порядком списка, выбором и индикаторами. В целевом профиле выберите Backup file, проверьте итоговые числа и вызовите Restore workspace. Одна транзакция заменяет каталог. При необходимости сначала экспортируйте целевой каталог.

При обновлении сохраните схему, хост, порт и профиль. Миграция с 0.1.0 в IndexedDB проверяет записанные данные и оставляет исходное значение. Закройте старые вкладки. Копия содержит открытый текст. SHA-256 проверяет целостность. Разрешение на данные определяет доступ, хранение и срок хранения.

[docs/workspace-backup.md](../../docs/workspace-backup.md) · [SECURITY.md](../../SECURITY.md)

<!-- section:06 -->
## Архитектура и точность

Rust проверяет инструмент, время UTC и OHLCV, выполняет расчёт в целых миллионных и формирует события сессии. React использует тот же Wasm, Canvas для графика, транзакции IndexedDB и сервис-воркер для статических файлов. Ревизии выявляют параллельную запись. Состояние привязано к профилю и источнику.

SMA использует точную скользящую сумму. EMA начинается с первого полного окна и округляется на каждом шаге до миллионной, при равном расстоянии от нуля. Воспроизведение использует только открытые наблюдателю цены закрытия. Доступность определяется концом интервала. Задержки поставщика, исправления и время внутри свечи требуют отдельных сведений. Исходные строки сохраняются.

[docs/adr/0002-transactional-history.md](../../docs/adr/0002-transactional-history.md) · [docs/adr/0003-session-replay.md](../../docs/adr/0003-session-replay.md)

<!-- section:07 -->
## Развёртывание и эксплуатация

Публикуйте dist/ через HTTPS или запускайте локальный сервер. Чтобы сохранить состояние, сохраните источник. Другой порт, профиль или приватное окно используют другое хранилище. Для проверки Tauri сначала соберите веб-клиент и установите системные зависимости. CI строит Windows Server 2022, macOS 15 и Ubuntu 24.04 и проверяет окно Linux. Матрица описывает мобильные платформы, ARM и BSD. Тесты воспроизводятся в настольном Chromium.

Сейчас поддерживается один локальный пользователь на профиль. Храните данные на разрешённых устройствах. Аутентификация, изоляция, наблюдение, сроки хранения и восстановление требуют проверенного плана внедрения. ZIP включает уведомления и CycloneDX SBOM. Поток выпуска по тегу предусматривает аттестацию.

```sh
npm ci
npm run build
cargo run --locked --manifest-path apps/desktop/Cargo.toml
```

[docs/platforms.md](../../docs/platforms.md) · [Tauri](https://v2.tauri.app/start/prerequisites/) · [CycloneDX](../../docs/dependencies.cdx.json)

<!-- section:08 -->
## Наблюдение внешнего сервиса

TradingBotObserverV1 читает runtime, status, account и portfolio из отдельного trading-bot. Используйте доверенный адрес, HTTPS за пределами loopback и разрешённый токен из конфигурации процесса. Проверяйте время каждого наблюдения. Пустой снимок и нормальная работа сервиса не дают дополнительных данных о балансах и позициях. Учётные данные, заявки и исполнение относятся к внешнему сервису.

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
## Сборка и проверка исходников

Используйте Node.js от 22.12 с npm, Rustup из rust-toolchain.toml и Python от 3.11. Запускайте из корня. Vite выводит адрес разработки, обычно порт 5173. Режим выпуска использует 4173. Установите закреплённую версию Chromium перед браузерными тестами.

Проверяются Rust, Wasm, браузер, SDK, локальная раздача, лицензии, SBOM и бюллетени. Обе средние сравниваются с соответствующим префиксом пакетного расчёта после каждого события, включая смену времени, пропуск и раннее закрытие. CI ждёт точный ID артефакта и побайтово сверяет скачанный ZIP. Аттестацию запускает совпадающий тег версии.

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
## Диагностика и воспроизведение

Если порт занят, используйте --port 4174 и перенесите данные через экспорт и восстановление. Перед офлайн-запуском откройте рабочую сборку онлайн и дождитесь Offline ready. При отказе проверьте строку из ошибки, времена начала и календарь для указанной биржи и дат.

Сохраните CSV, календарь, интервал, ревизию Git, версию браузера и время события. Приложите синтетический пример и первый неудачный шаг. Запись проверок содержит сведения по платформам, а дорожная карта — следующие критерии.

[docs/verification.md](../../docs/verification.md) · [ROADMAP.md](../../ROADMAP.md)

<!-- section:11 -->
## Репозиторий, участие и лицензия

В crates/core находятся движок и тестовые данные, в apps/terminal браузер и тесты, в apps/desktop оболочка, в packages/trading-bot SDK, в scripts инструменты. Делайте небольшие проверяемые изменения. Соблюдайте права и уведомления, обновляйте инвентарь зависимостей и сообщайте об уязвимостях приватно.

Оригинальный код лицензирован по 0BSD. У зависимостей собственные лицензии. Полные издания следуют рейтингу Ethnologue 2026 по числу говорящих на первом и втором языке и включают оба языка с округлённым двадцатым местом. Интерфейс и связанные руководства могут быть на английском.

[CONTRIBUTING.md](../../CONTRIBUTING.md) · [SECURITY.md](../../SECURITY.md) · [THIRD_PARTY_NOTICES](../../THIRD_PARTY_NOTICES) · [0BSD](../../LICENSE) · [Ethnologue 2026](https://www.ethnologue.com/insights/ethnologue200/) · [Ethnologue 2026 · L1 + L2](https://en.wikipedia.org/w/index.php?title=List_of_languages_by_total_number_of_speakers&oldid=1385320542#Ethnologue_(2026))
