# Sharding — plan i status

> **Aktualny priorytet:** program „sharded = standard" — doprowadzenie sharded
> do tej samej użyteczności co single-collection. Wydajność 100M
> (insert/update/find/agregacja) jest zamknięta i opisana w `Stan bieżący`.
> Import 100M, backup i replikacja są świadomie później.
>
> Phase 0 (100M measurement) jest zakończone i służy jako punkt odniesienia.
> Testy: 646 `#[test]`/`#[tokio::test]` w `nonodb-core` i testach integracyjnych;
> clippy `-D warnings` czysty, GUI build OK.
> Macierz funkcji: `docs/aggregation-search-test-matrix.md`,
> stan akceptacji: `docs/appendix-b-report.md`.
>
> Legenda: `[x]` = parity z single-collection (działa); `[~]` = jawny,
> udokumentowany brak wsparcia na sharded (`unsupported_operation`); `[ ]` = FAIL
> albo brak przebiegu. W akceptacji Appendix B jawny typed `unsupported_operation`
> jest dopuszczalnym wynikiem; w programie „sharded = standard” `[~]` pozostaje
> backlogiem do zamknięcia parity.
> Sekcje „Appendix” są materiałem referencyjnym; wykonanie i status:
> `docs/appendix-b-report.md`.
>
> **100% pokrycia = Appendix B (operacje) + Appendix C (język, CLI, PITR,
> branching, workers, shadow, mTLS, limity, TCK).** Sam Appendix B obejmuje
> 219 operacji i nie wyczerpuje powierzchni; Appendix C domyka resztę i jest
> w całości `[ ]`.

## Kolejność nadrzędna

1. **Program „sharded = standard”** (fazy 0–8, sekcja na końcu pliku).
2. **Domknięcie sekcji 15** — zakończone: regresje single-collection z segmentowym storage naprawione, gate zielony.
3. Import 100M, backup, replikacja — dopiero po fazach 0–3 programu.
4. **Appendix C** — domknięcie werdyktów dla języka, CLI, PITR, branchingu,
   workers, shadow, mTLS, limitów i TCK. Bez tego „100% pokrycia" nie istnieje,
   bo Appendix B mierzy tylko operacje z dokumentacji API.

Faza 0 i sekcja 15 są zielone; ciężki import/backup uruchamiać świadomie,
z zachowaniem limitu pamięci i miejsca na dysku.

## Priorytety — stan

Wydajność 100M (insert/update/find/agregacja) jest **zamknięta** — liczby tylko
w `docs/sharding-perf-baseline.md`. Historyczne listy P0–P4 usunięto jako
duplikaty `Phase 0–5` (dwa razy to samo z przeciwnym statusem).

Otwarte kierunki, których nie pokrywa program parity:

- [ ] Import 100M single-pass: manifest/resume, `trusted_unique` tylko dla
      pustych staging shardów, deferred guard/locator build, atomowa publikacja
      katalogu (szczegóły: `Phase 3`).
- [ ] Backup/restore per shard + metryki per shard (`Phase 4`).
- [ ] Shard split / drain / rebalancing / multi-node placement (`Phase 5`).

## Stan bieżący

- Phase 0: **10/10 importów**, **10/10 compactów**, attach i benchmark 100M **PASS**.
- Raport: `docs/sharding-phase0-report.md`, dane: `data/shard-phase0`.
- Segmenty `.seg` są **wdrożone i domyślne** dla nowych kolekcji kolumnowych
  (`storage=segment`, commit `962acd0`); rollback to `storage=legacy`.
- Fixture 100M `data/shard-perf-write` jest po migracji i purge: 860 plików
  `.seg`, 21815 zweryfikowanych bucketów na shard, 59 GB katalogu całości
  (LMDB 29 GB + segmenty 27,5 GB + sidecary 3,2 GB). Wcześniej 99 GB.
- `seg verify` przechodzi na wszystkich shardach; usunięcie jednego pliku
  natychmiast zwalnia miejsce, a `verify` zgłasza brak pliku (dowód w baseline).
- Agregacja: partiale per bucket zamiast 122,6 s; liczby wyłącznie w
  `docs/sharding-perf-baseline.md`. Po update/delete/restarcie nadal poniżej
  bramki 5 s.
- Sidecary grup budują się automatycznie: pierwsze zapytanie rejestruje spec
  i startuje budowę w tle, a do czasu gotowości zwraca jawny
  `group spec not materialized` (bez cichego skanu); dotyczy to też kolekcji
  niesshardowanych. Plany filtrowane, z otwartymi bucketami lub z etapem przed
  `$group` innym niż `$match` również zwracają typed błąd; skan tylko przez
  `NONODB_AGGREGATE_ALLOW_SCAN=1`. Rejestr speców ma LRU/TTL, nieświeży
  `building` po śmierci procesu jest restartowany, a zbędne `colproj-*` są
  usuwane po gotowym sidecarze.
- Point/find działają na segmentach; `find_filter_sort` warm wraca do bramki
  ≤2× dzięki reverse index scan, batch fetch i cache readerów; liczby i
  szczegóły w baseline. Directory `min_ts/max_ts` jest już używane do pruning
  bucketów po zakresie `ts`; pozostaje rozszerzyć planner na kolejne kolumny.
- Baseline i wszystkie liczby: `docs/sharding-perf-baseline.md`.
- Kopia zapisów: `data/shard-perf-write` (po purge/compact 59 GB).

## Zrobione

- [x] Fundament `ShardedCollection`: `create`, `open`, `attach_existing`,
      `catalog.json`, atomowy zapis katalogu (`.tmp` + `rename`).
- [x] Routing `hash(_id) % N` oraz testowy `Suffix`.
- [x] `insert`, `insert_many` (równolegle per shard), `find_by_key`,
      `update`/`delete` po dokładnym `_id`.
- [x] Odrzucanie cross-shard writes (`Error::CrossShard`).
- [x] `count` jako suma.
- [x] Scatter-gather `find` z podstawowym globalnym sortem i limitem.
- [x] `find_stream` dla niesortowanych zapytań; poprawiony `skip + limit`.
- [x] Typed errors: `cross_shard`, `resource_exhausted`, `unsupported_operation`,
      `unavailable_shard`, `partial_commit`; testy przechodzą.
- [x] Trusted bulk path (`NONODB_COLUMNAR_TRUSTED`) — pomija sprawdzanie
      duplikatów w batchu; nadal zapisuje guard/locatory.
- [x] `shard_import` z manifestem, resume, pending-batch repair,
      `IMPORT_LIMIT`/`IMPORT_COMPACT` (smoke 1M i 3k resume).
- [x] `shard_attach`, `shard_bench`, `scripts/shard_phase0.py`.
- [x] Phase 0: 10/10 importów po 10M, 10/10 `reencode`, attach `docs`,
      `count = 100 000 000`, `shard_bench`, raport.
- [x] Dokumentacja: plan shardingu, kontrakt backendu, plan GUI,
      harness testowy, ten TODO.
- [x] Raport Phase 3: `docs/sharding-phase3-import.md`.
- [x] Harness `scripts/shard_parity_gate.py`.
- [x] Baseline 100M cold/warm: `count`, `find_limit`, point, filter — liczby
      tylko w `docs/sharding-perf-baseline.md`.
- [x] Indeksy per shard `(status, ts: -1)` + create/drop/list.
- [x] TopK/k-way merge, równoległy fan-out odczytu, indeksy w find.
- [x] Agregacje cross-shard: mergeowalne `$match`/`$project` przed `$group`/
      `$sort`/`$skip`/`$limit`, akumulatory sum/count/min/max/avg; inne plany
      odrzucane typed `unsupported_operation`.
- [x] Daemon `aggregate` + secondary-index fan-out.
- [x] Adaptacyjny limit dokumentów/grup z `MemoryBudget` + jawny typed błąd
      przy przekroczeniu kardynalności.
- [x] Segmenty `.seg`: append-only format, zstd-1/lz4/raw per blok, CRC,
      directory z min/max, `BucketSource`/`CompositeBuckets`.
- [x] Seal przez 256 bucketów/limit, fsync przed rejestrem, sieroty i GC.
- [x] Migrator online per shard, wznawialny, z weryfikacją checksumów.
- [x] Kompakcja pojedynczego segmentu + `seg verify|repair|gc|compact`.
- [x] Domyślne `storage=segment`; jawny rollback `storage=legacy`.
- [x] Purge legacy bucketów po `seg verify` + compact LMDB; fixture zmniejszony
      z 99 GB do 59 GB.
- [x] Pomiar RSS/swap: segmentowa ścieżka nie zwiększa peak RSS; liczby tylko
      w baseline.

## Nie zrobione / później

Jedyne aktualne otwarte pozycje (reszta jest w programie parity i Appendix B):

- [ ] Rollback poprzedniej wersji katalogu.
- [ ] Writery per shard z partial commit i eventami (`Appendix A`).
- [ ] Import 100M single-pass w finalnej wersji (`Phase 3`).
- [ ] Backup/restore, replikacja, maintenance per shard (`Phase 4`).
- [ ] Rebalancing/multi-node i sharding timeseries.
- [ ] Rozszerzyć planner o pruning po `min/max` z directory dla kolumn
      innych niż `ts`.

Zrobione, a wcześniej błędnie tu wymienione: cursor `_id` keyset i k-way merge
(`Phase 2A`), import z manifestem/resume w wersji smoke (`Phase 3`), pruning
po `min/max` dla `ts`.

## Phase 0 — measurement spike (zakończone, referencja)

- [x] Poczekać na import shardów 06–09.
- [x] Poczekać na `reencode` wszystkich 10 shardów.
- [x] Sprawdzić, że każdy `phase0-import-shard-XX.json` i
      `phase0-reencode-shard-XX.json` ma `exit_code: 0`.
- [x] Sprawdzić wolne miejsce na dysku przed attach/benchmarkiem.
- [x] Zrobić logical attach:

      SHARD_KEY=suffix \
      SHARD_MAP_SIZE=34359738368 \
      ./target/release/examples/shard_attach \
        data/shard-phase0 docs \
        $(pwd)/data/shard-phase0/shard-00 \
        ... \
        $(pwd)/data/shard-phase0/shard-09

- [x] Potwierdzić `count = 100000000`.
- [x] Uruchomić `shard_bench` na logicznej kolekcji 100M.
- [x] Zapisać raport:
      - `docs/sharding-phase0-report.md`
      - `data/shard-phase0/phase0-summary.json`
- [x] Porównać z zatrzymanym single-collection 30M:
      - import docs/s,
      - peak RSS,
      - rozmiar na dysku,
      - degradacja throughputu wraz z rozmiarem.
- [x] Ocenić bramkę Phase 0:
      - czy 100M mieści się w dysku,
      - czy peak RSS mieści się w budżecie,
      - czy nie ma OOM.

## Phase 1 — catalog + logical collection

- [x] Podstawowy katalog `catalog.json` + `create`/`open`/`attach_existing`.
- [x] Deterministyczny `hash(_id) % N`, routing point ops, cross-shard reject.
- [x] Testy point ops, duplicate, cross-shard, reopen (`tests/shard.rs`).
- [x] Udokumentowany kontrakt `ShardedCollection` w
      `docs/sharding-backend-contract.md` (do integracji z daemonem).
- [x] Wersjonowanie katalogu v2:
      - `schema`, `version`, `routing_epoch`, lifecycle state,
      - atomowa publikacja (`catalog.json` + META_DB registry).
- [ ] Zachowanie poprzedniej wersji do rollbacku.
- [x] Dodać recovery:
      - wykrywanie niekompletnego katalogu,
      - wykrywanie brakującego sharda (fail-closed),
      - `recover()` kończy `building`, usuwa stale `.tmp`, raportuje health.
- [x] Dodać blokadę przed dwoma writerami/procesami (`CATALOG.lock`, `flock`).
- [ ] Dodać walidację spójności:
      - liczba shardów,
      - map_size,
      - shard key,
      - count per shard.
- [x] Dodać testy:
      - uszkodzony katalog,
      - brakujący shard,
      - przerwane tworzenie/incomplete catalog,
      - reopen po crashu i recovery `building`.

## Phase 2 — wydajność zapisów

- [x] Baseline insert/update/delete na 100M (kopia; 10M reference w
      `docs/sharding-perf-baseline.md`).
- [x] Batchowanie `insert_many` i pomiar batchy.
- [x] Punktowy `update`/`delete` — jeden shard, bez scatter.
- [x] MemoryBudget na odczyt i batch zapisu (`ResourceExhausted`, test 1 KB).
- [x] Nested `$set`/`$unset` i większe dokumenty (parity path).
- [x] Wpływ seal/compact/durability — poza zakresem pomiaru.
- [x] Bramka porównawcza z 10M: insert 0,44×, update 0,42×, delete 0,80×.

## Phase 2A — wydajność odczytów i wyszukiwań

- [x] `count` jako suma po shardach.
- [x] Scatter-gather `find` z podstawowym sortem i limitem.
- [x] `find_stream` dla niesortowanych zapytań.
- [x] Naprawiony `skip + limit` (globalny skip, bez podwójnego offsetu).
- [x] Test skip+limit i puste shardy (`tests/shard.rs`).
- [x] Fan-out ograniczony `MemoryBudget` (find + find_stream + test 1 KB).
- [x] Jasne błędy cross-shard.
- [x] Wyjaśnić i naprawić `find_limit_2000` = 13,5 s → 21–35 ms.
- [x] Dodać per-shard secondary index `(status, ts: -1)` + fan-out create/drop.
      Daemon: `create_index`/`create_indexes`/`drop_index`/`list_indexes` routowane.
- [x] Dodać k-way merge dla globalnego sortu.
- [x] Dodać bounded scan dla raw/open/deleted rows (bez zbierania 100M).
- [x] Dodać równoległy scatter-gather zamiast sekwencyjnego.
- [x] Dodać cursor pagination `_id` keyset (daemon test + core keyset test).
- [ ] Ograniczyć cache uchwytów `ShardedCollection`: maks. liczba/bytes,
      LRU/weak refs, invalidacja po zewnętrznej zmianie katalogu i przy
      `create`/`drop`/restart. Obecny cache trzyma `CatalogLock` i przy 1000
      shardach zjada RAM; dziś 10 shardów jest bezpieczne.
- [ ] Dodać per-shard text/fuzzy/vector indexes (secondary `status,ts` gotowe).
- [ ] Dodać merge TopK dla text/fuzzy/vector.
- [x] Dodać targeted query po `_id` (shard key filter poza zakresem).
- [x] Dodać testy semantyki:
      - sort + skip + limit,
      - puste shardy,
      - różne typy sortowania,
      - duplikaty wyników,
      - anulowanie przy memory budget.

## Phase 2B — wydajność agregacji

- [x] Wykrywanie planów mergeowalnych.
- [x] Pushdown `$match`/`$sort`/`$limit`.
- [x] Partial aggregate + merge `$group` (sum/count/min/max/avg).
- [x] Daemon `aggregate` dla sharded (tylko mergeowalne; typed error reszty).
- [x] TopK/globalny sort po merge.
- [x] MemoryBudget na merge.
- [x] Benchmark 100M: `$group` — pierwotnie 132,5 s; po partialach i
      segmentach 271–337 ms. Liczby tylko w `docs/sharding-perf-baseline.md`.
- [x] Typed błąd dla niemergeowalnych planów.

## Czasy wszystkich zapytań — macierz pomiarów

Ta sekcja była trzecią listą tych samych pomiarów. Obowiązuje:

- **wykonanie i status:** Appendix B sekcja 17 poniżej + `docs/appendix-b-report.md`,
- **liczby:** wyłącznie `docs/sharding-perf-baseline.md`,
- **progi:** `scripts/shard_parity_gate.py` (`compare_value`: targeted ≤1,10x,
  scatter ≤1,25x, p95 >1,50x lub mediana >1,25x = regresja, >2,00x = fail).

Pozycje, których nadal brakuje w pomiarach, są oznaczone `[ ]` w sekcji 17.

## Phase 3 — trusted bulk import (później, po bramce wydajności)

- [x] Trusted path pomija sprawdzanie duplikatów w batchu.
- [x] `shard_import` z manifestem, resume, `IMPORT_LIMIT` i opcjonalnym
      `IMPORT_COMPACT` — smoke 3k/3 shardy, resume 2k→3k, powtórka idempotentna.
- [x] `shard_attach` dla istniejących shardów.
- [ ] Zrobić single-pass streaming partitioner:
      - czytać źródło raz,
      - routować po `hash(_id) % N`,
      - nie parsować źródła N razy.
- [ ] Ograniczyć `trusted_unique` wyłącznie do pustych staging shardów.
- [ ] Usunąć globalny `NONODB_COLUMNAR_TRUSTED` z ogólnej ścieżki insertu
      albo zrobić go per-import/per-store.
- [ ] Zaimplementować deferred build:
      - sekwencyjny zapis raw/open,
      - późniejsze budowanie guard/locatorów w posortowanej kolejności.
- [x] Crash-safe manifest: pending batch przed commitem; resume rozróżnia
      committed/not-committed i fail-closed przy częściowym batchu.
- [ ] Dodać resume po błędzie.
- [ ] Dodać seal + compact per shard.
- [ ] Dodać atomową publikację nowego katalogu po zakończeniu importu.
- [ ] Dodać równoległych readerów/partitioning dla 100M.
- [ ] Zbenchmarkować 100M single-pass vs 10× osobny import.
- [ ] Nie uruchamiać pełnego importu przed bramką wydajności zapisu.

## Phase 4 — operations: backup/replikacja (później)

- [ ] Backup/restore per shard.
- [ ] Replikacja per shard.
- [ ] TTL/history/index maintenance per shard.
- [ ] Metryki:
      - rows/bytes per shard,
      - import lag,
      - fan-out,
      - merge time,
      - catalog version,
      - memory pressure.
- [ ] Procedury recovery po awarii pojedynczego sharda.

## Phase 5 — później

- [ ] Shard split.
- [ ] Drain.
- [ ] Rebalancing.
- [ ] Multi-node placement.
- [ ] Distributed query planning.

## Później — sharding timeseries (osobny projekt)

Status: **nie włączać teraz**. Obecny `ShardedCollection` jest columnar-only
i nie obsługuje bucketów timeseries ani syntetycznych `_id`.

### Dlaczego to nie jest proste rozszerzenie

- Timeseries grupuje wiersze w buckety po `(metaField, time window)`.
- Syntetyczne `_id` koduje fizyczną lokalizację:
  `series_hash | salt | window | serial | seq`.
- `_id` zmienia się przy zmianie `timeField` lub `metaField`.
- Użytkownik może podać własne `_id`; wtedy shard nie da się wyliczyć z `_id`.
- Shardowanie po `hash(_id)` rozbija ten sam bucket na wiele shardów,
  psuje kompresję i bucket index.

### Rekomendowany shard key

- Domyślnie: `hash(metaField) % N`.
- Wymagany niepusty `metaField`.
- Wszystkie buckety jednej serii zostają na jednym shardzie.
- Zapytanie z `metaField` jest targeted.
- Zapytanie o zakres czasu używa bucket index per shard.
- Zapytanie bez `metaField` jest scatter.
- Odrzucić sharding timeseries bez `metaField`.
- Osobno rozważyć time partitioning z dynamicznymi zakresami; nie używać
  statycznego `hash(_id) % N` do czasu.

### Wymagane zmiany w core

- [ ] Dodać profil timeseries do katalogu shardów; obecnie katalog ma tylko
      `ColumnarSettings`.
- [ ] Dodać `create_timeseries_collection` per shard.
- [ ] Dodać `ShardedTimeSeries` albo rozszerzyć `ShardedCollection` o profil.
- [ ] Dodać routing insertu po `metaField`, a nie po `_id`.
- [ ] Dodać helper `timeseries::shard_key_for_doc` i `shard_key_for_id`.
- [ ] Obsłużyć dokumenty bez `_id`; nie wymagać `_id` przed insertem.
- [ ] Zdecydować, co z własnymi `_id`:
      globalna mapa `id -> shard` albo zakaz custom `_id`.
- [ ] Zachować locality bucketów: nie dzielić `(meta, window)` między shardy.
- [ ] Dodać targeted find po `metaField` i zakresie czasu.
- [ ] Dodać prune shardów po czasie, jeśli kiedyś będzie time partitioning.
- [ ] Obsłużyć zmianę `metaField` jako cross-shard move.
- [ ] Obsłużyć zmianę `timeField` bez zmiany serii jako lokalny move.
- [ ] Zapewnić stabilne/remapowane syntetyczne `_id` przy przenoszeniu.
- [ ] TTL `expire_after_seconds`: ten sam cutoff czasu na wszystkich shardach.
- [ ] `retain_timeseries`: fan-out i spójny raport.
- [ ] Bucket index, seal, compact, stats per shard.

### Query semantics

- [ ] `find` po `metaField` — targeted.
- [ ] `find` po czasie — bucket index per shard + merge.
- [ ] `find` po innych polach — scatter + merge.
- [ ] Sort po czasie — k-way merge.
- [ ] `count` — suma; wspólny `now` dla TTL.
- [ ] Agregacje — partial per shard + merge `$group`.
- [ ] Rollupy — partial state i merge.
- [ ] Text/fuzzy/vector — per-shard indeksy + global TopK.
- [ ] `$lookup` cross-shard — odrzucić albo osobny plan.
- [ ] Globalny unique — poza zakresem; unique tylko lokalny.

### History / events / GUI

- [ ] History per shard; route po `_id`.
- [ ] Events/watch per shard; globalna kolejność do zaprojektowania.
- [ ] GUI: opcja sharded timeseries tylko z `metaField`.
- [ ] GUI: pokazać shard key = `hash(metaField)`, nie `hash(_id)`.
- [ ] GUI: ostrzeżenie o hot series.
- [ ] GUI: TTL/retention jako ustawienie globalne.
- [ ] GUI: per-shard bucket stats.
- [ ] GUI: wyłączyć search/aggregate/events do czasu merge.
- [ ] GUI: cursor po `(time, _id)`, nie offset.

### Backup / replication / rebalancing

- [ ] Backup katalogu + wszystkich shardów; nie tylko `data.mdb`.
- [ ] Restore z zachowaniem syntetycznych `_id`.
- [ ] Replikacja per shard.
- [ ] Rebalancing: najpierw zaprojektować remap syntetycznych `_id`.
- [ ] Testy: zmiana `metaField`, zmiana czasu, TTL na granicy okna,
      crash w trakcie importu, restore, brakujące shardy.

### Acceptance criteria

- [ ] 100M wierszy z `metaField` rozłożone równomiernie.
- [ ] Jedna seria nie jest rozbita między shardy.
- [ ] Zapytanie o serię + zakres czasu nie skanuje wszystkich bucketów.
- [ ] Kompresja nie gorsza niż single-store poza naturalnym balansem.
- [ ] TTL/retention spójne na wszystkich shardach.
- [ ] Brak globalnego unique jest jawnie zgłoszone w GUI/API.

## Replikacja — co trzeba sprawdzić

Replikacja nie jest zaimplementowana per shard. Pełna lista wymagań jest
w `Phase 4` oraz w Appendix B sekcji 12 (wszystkie pozycje `[~]` jawnie
nieobsługiwane). Projekt: faza 8 `docs/sharded-parity-program.md` (WAL shipping
z oplogu, follower per shard, failover, rebalancing, read preference).

## Appendix A — Writerzy: stan obecny i docelowy

### Obecnie

- **Daemon:** jeden `DatabaseRuntime` = jeden `Store` = jedno LMDB `Env`.
  Jest jedna kolejka `write_tx` i jeden wątek `nonodb-writer-{database}`.
  Writer grupuje requesty w jeden batch i robi group commit w jednej transakcji.
- **Phase 0:** każdy shard importowany osobnym procesem `import_jsonl`, więc każdy
  proces ma własny `Store` i własny writer. Obecnie procesy idą `--parallel 1`.
- **`ShardedCollection::insert_many`:** grupuje dokumenty po shardach i tworzy
  doraźny scoped thread na shard. Każdy thread otwiera własny `write_txn`
  i commitnie. To nie są trwałe writery.
- **Brak trwałych writerów per shard w daemonie.**

### Dlaczego jeden writer na shard

LMDB dopuszcza tylko jedną aktywną transakcję zapisu na jedno `Env`.
Wiele wątków piszących do tego samego sharda będzie się blokować.
Różne shardy to różne `Env`, więc mogą pisać równolegle.

### Docelowo

- [ ] `ShardWriter` per shard: własna kolejka, batch, group commit, fsync, metryki.
- [ ] `ShardWriterPool` w `DatabaseRuntime`; nie jeden globalny writer dla całej bazy.
- [ ] Routing zapisu po shard key do właściwej kolejki.
- [ ] `insert_many` dzielony na N niezależnych transakcji, po jednej na shard.
- [ ] Brak atomowości cross-shard; jawny błąd częściowy i idempotentny retry.
- [ ] `write_batch` cross-shard odrzucany do czasu outbox/2PC.
- [ ] Bounded liczba otwartych shardów/writerów; eviction i limit pamięci.
- [ ] Testy: równoległość różnych shardów, serializacja tego samego sharda,
      group commit, fsync, backpressure, częściowy commit, restart, brak deadlocka.

## Appendix B — Macierz wszystkich funkcji: czy działa i czy nie pogarsza parametrów

> **Vault nie jest objęty tą macierzą.** `upstream/main` zmienił model vaulta
> na per-field encryption z jawnym tenantem i deterministycznymi indeksami
> równości; ten branch ma jeszcze model szyfrowania całego dokumentu i brak
> `field_vault.rs`. Pozycje vault dojdą po synchronizacji z `upstream/main`
> (blokada `vault-000` w `Znane słabe punkty`).

Jawne luki capability: [`sharding-capability-gaps.md`](sharding-capability-gaps.md).
Profil LMDB: [`sharding-lmdb-profile.md`](sharding-lmdb-profile.md).

Dla każdej funkcji obowiązują dwa testy:

- **F — funkcjonalny:** wynik identyczny z single-collection na tym samym zbiorze,
  albo jawny, udokumentowany błąd dla nieobsługiwanego przypadku.
- **P — parametrów:** p50/p95/p99, throughput, CPU, peak RSS, I/O, cold/warm cache;
  brak OOM, timeoutu i niekontrolowanego fan-outu.

Progi egzekwowane przez `scripts/shard_parity_gate.py` (`compare_value`);
stan bieżący — **niespełnione** względem oryginalnego baseline'u single-store.
Raport pokazuje gate-001..004 jako jawny FAIL; optymalizacja wydajności sharded
jest osobnym celem, bez redefiniowania baseline'u ani progów:

- [ ] targeted single-shard: mediana ≤ 1.10x baseline single-store,
- [ ] scatter/merge: ≤ 1.25x sumy baseline’ów shardów,
- [ ] p95 > 1.50x lub mediana > 1.25x = regresja do wyjaśnienia,
- [ ] > 2.00x = fail, chyba że jawnie zaakceptowany band środowiskowy,
- [x] każdy OOM, timeout, błędny wynik lub cichy partial commit = fail.

### 1. CRUD i podstawowe zapytania

- [x] `insert` — F/P.
- [x] `insert_many` — F/P, w tym wiele shardów i częściowy błąd.
- [x] `find` — F/P, targeted i scatter.
- [x] `find_one` — F/P.
- [x] `update` — F/P, exact `_id`, nested `$set`/`$unset`, upsert.
- [~] `find_and_modify` — F/P. — nie wspierane: `sharded_point_reader_not_wired`
- [x] `delete` — F/P, exact `_id` i multi.
- [x] `count` — F/P, filtr i bez filtra.
- [~] `batch` — F/P. — nie wspierane: `single_read_txn_cannot_span_shards`
- [~] `write_batch` — F/P; cross-shard musi być jawnie odrzucony. — nie wspierane: `sharded_point_reader_not_wired`

### 2. Query, cursor, lookup, watch

- [~] `lookup` — F/P. — nie wspierane: `sharded_point_reader_not_wired`
- [~] `explain_lookup` — F/P. — nie wspierane: `sharded_point_reader_not_wired`
- [~] `explain` — F/P; plan musi pokazać targeted/scatter i shardy. — nie wspierane: `no_global_plan`
- [x] `cursor_find` — F/P; stabilna kolejność i brak offsetu.
- [~] `cursor_aggregate` — F/P. — nie wspierane: `aggregate_cursor_needs_catalog_resume_token`
- [x] `get_more` — F/P.
- [x] `close_cursor` — F/P.
- [~] `watch` — F/P; kolejność zdarzeń i reconnect. — nie wspierane: `no_global_sequence`

### 3. Agregacje i SQL

- [x] `aggregate` — F/P; partial merge dla `$match`, `$group`, `$sort`, `$limit`.
- [~] `sql` — F/P; `SELECT`, `ORDER BY`, `LIMIT`, `OFFSET`. — nie wspierane: `sql_without_shard_key`
- [~] `explain_sql` — F/P. — nie wspierane: `sql_without_shard_key`
- [~] `$lookup` cross-shard — jawny błąd albo osobny plan. — nie wspierane: `unsupported_operation`
- [~] rollupy timeseries — tylko po wdrożeniu shardingu timeseries. — nie wspierane: `invalid_collection_profile`

### 4. Indeksy i wyszukiwanie

- [x] `create_index` — F/P; propagacja na wszystkie shardy.
- [x] `create_indexes` — F/P.
- [x] `drop_index` — F/P.
- [x] `list_indexes` — F/P; agregacja wyników.
- [~] `create_text_index` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `drop_text_index` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `list_text_indexes` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `index_status` — F/P; status per shard. — nie wspierane: `shard_index_progress_not_wired`
- [~] `create_fuzzy_index` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `drop_fuzzy_index` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `list_fuzzy_indexes` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `create_vector_index` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `drop_vector_index` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `list_vector_indexes` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `vector_search` — F/P; global TopK. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `search` — F/P; merge i deduplikacja. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `search_all` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `fuzzy` — F/P; global TopK. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `hybrid_search` — F/P. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] `reindex` — F/P; job w tle, partial failure. — nie wspierane: `merge_or_recall_semantics_undefined`
- [~] unique index — jawny typed błąd: `sharded: create_index not supported` (indeks unikalny byłby lokalny per shard).

### 5. Graf

- [~] `get_graph` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `traverse` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `shortest_path` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `cypher` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `all_shortest_paths` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `graph_match` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `graph_algorithm` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `start_graph_job` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `graph_job_status` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `graph_job_result` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `cancel_graph_job` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `export_graph_job` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `neighbors` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `set_graph` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `drop_graph` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `reindex_graph` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `graph_rebuild_status` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] `cancel_graph_rebuild` — F/P. — nie wspierane: `cross_shard_traversal`
- [~] Decyzja: graf cross-shard obsługiwany czy jawnie wyłączony. — nie wspierane: `cross_shard_traversal`

### 6. History i wersje

- [~] `history` — F/P; route po `_id`. — nie wspierane: `sharded_point_reader_not_wired`
- [~] `get_version` — F/P. — nie wspierane: `sharded_point_reader_not_wired`
- [~] `set_collection_history` — F/P; propagacja na shardy. — nie wspierane: `catalog_history_not_wired`
- [~] `get_collection_history` — F/P. — nie wspierane: `catalog_history_not_wired`
- [~] Historia po zmianie `metaField`/czasu w timeseries — F/P; syntetyczne `_id`. — nie wspierane: `sharded_point_reader_not_wired`

### 7. TTL, profil i ustawienia kolekcji

- [~] `get_collection_timeseries` — F/P. — nie wspierane: `shard_metadata_not_wired`
- [~] `get_collection_columnar` — F/P; settings + stats per shard. — nie wspierane: `shard_metadata_not_wired`
- [~] `set_collection_columnar` — F/P; propagacja i partial failure. — nie wspierane: `shard_metadata_not_wired`
- [~] `set_collection_timeseries` — F/P; tylko po wdrożeniu shardingu timeseries. — nie wspierane: `shard_metadata_not_wired`
- [~] `set_collection_ttl` — F/P. — nie wspierane: `catalog_ttl_not_wired`
- [~] `set_collection_ttl_after` — F/P. — nie wspierane: `catalog_ttl_not_wired`
- [~] `retain_timeseries` — F/P; fan-out i wspólny cutoff. — nie wspierane: `catalog_ttl_not_wired`
- [~] `backfill_collection_ttl` — F/P. — nie wspierane: `catalog_ttl_not_wired`
- [~] `get_collection_ttl` — F/P. — nie wspierane: `catalog_ttl_not_wired`
- [~] `set_collection_events` — F/P. — nie wspierane: `no_global_sequence`
- [~] `get_collection_events` — F/P. — nie wspierane: `no_global_sequence`
- [~] `get_collection_metrics` — F/P; sumowanie per shard. — nie wspierane: `shard_metadata_not_wired`

### 8. Streams

- [~] `create_stream` — F/P. — nie wspierane: `no_global_sequence`
- [~] `drop_stream` — F/P. — nie wspierane: `no_global_sequence`
- [~] `get_stream` — F/P. — nie wspierane: `no_global_sequence`
- [~] `list_streams` — F/P. — nie wspierane: `no_global_sequence`
- [~] `create_stream_group` — F/P. — nie wspierane: `no_global_sequence`
- [~] `reset_stream_group` — F/P. — nie wspierane: `no_global_sequence`
- [~] `delete_stream_group` — F/P. — nie wspierane: `no_global_sequence`
- [~] `stream_stats` — F/P. — nie wspierane: `no_global_sequence`
- [~] `commit_stream_group` — F/P. — nie wspierane: `no_global_sequence`
- [~] `claim_stream_group` — F/P. — nie wspierane: `no_global_sequence`
- [~] `nack_stream_group` — F/P. — nie wspierane: `no_global_sequence`
- [~] `stream_dead` — F/P. — nie wspierane: `no_global_sequence`
- [~] `retry_stream_dead` — F/P. — nie wspierane: `no_global_sequence`
- [~] `prune_stream` — F/P. — nie wspierane: `no_global_sequence`
- [~] `drop_stream_dead` — F/P. — nie wspierane: `no_global_sequence`
- [~] Decyzja: streams na sharded collection obsługiwane czy wyłączone. — nie wspierane: `no_global_sequence`

### 9. Subskrypcje i webhooki

- [~] `create_subscription` — F/P. — nie wspierane: `no_global_sequence`
- [~] `renew_subscription` — F/P. — nie wspierane: `no_global_sequence`
- [~] `delete_subscription` — F/P. — nie wspierane: `no_global_sequence`
- [~] `list_subscriptions` — F/P. — nie wspierane: `no_global_sequence`
- [~] `create_webhook` — F/P. — nie wspierane: `no_global_sequence`
- [~] `delete_webhook` — F/P. — nie wspierane: `no_global_sequence`
- [~] `list_webhooks` — F/P. — nie wspierane: `no_global_sequence`
- [~] `list_webhook_deliveries` — F/P. — nie wspierane: `no_global_sequence`
- [~] `retry_webhook_delivery` — F/P. — nie wspierane: `no_global_sequence`
- [~] Decyzja: eventy z wielu shardów — kolejność i deduplikacja. — nie wspierane: `no_global_sequence`

### 10. Administracja bazą i kolekcjami

- [x] `list_collections` — F/P; logical + metadata + shard health.
- [~] `database_stats` — nie wspierane dla baz z sharded: `sharded: database_stats not supported`.
- [~] `get_quota` — nie wspierane dla baz z sharded: `sharded: get_quota not supported`.
- [~] `set_quota` — nie wspierane dla baz z sharded: `sharded: set_quota not supported`.
- [x] `create_collection` — F/P; standard/columnar/timeseries/sharded.
- [x] `drop_collection` — F/P; katalog + wszystkie shardy.
- [x] `list_databases` — F/P.
- [x] `create_database` — F/P.
- [x] `drop_database` — F/P; brak osieroconych shardów.
- [~] `sync` — nie wspierane dla baz z sharded: `sharded: sync not supported`.
- [~] `map_info` — nie wspierane dla baz z sharded: `sharded: map_info not supported`.
- [~] `resize_map` — F/P; per shard albo jawny brak wsparcia. — nie wspierane: `unsupported_operation`

### 11. HTTP, backup, import, restore

- [ ] `/healthz`, `/readyz`, `/readyz/write` — F/P. — backlog: brak pomiaru single-vs-sharded (tylko ścieżka HTTP).
- [x] `/metrics`, `/metrics/prometheus` — F/P; metryki per shard.
- [x] `/v1/capabilities` — F/P; feature flag sharding.
- [ ] `/v1/server` — F/P. — backlog: brak pomiaru single-vs-sharded (tylko ścieżka HTTP).
- [ ] `/v1/network`, firewall — F/P. — backlog: brak pomiaru single-vs-sharded (tylko ścieżka HTTP).
- [~] `/v1/auth` — F/P; uprawnienia logical collection. — nie wspierane: `unsupported_operation`
- [~] `/v1/backups` — F/P; katalog + wszystkie shardy. — nie wspierane: `unsupported_operation`
- [~] `/v1/backups/jobs` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/backups/jobs/:id/run` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/backups/keygen`, `/secret` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/import` — F/P; sharded target. — nie wspierane: `unsupported_operation`
- [~] `/v1/import/browse`, `/run`, `/status` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/restore/preflight`, `/v1/restore` — F/P; wszystkie shardy. — nie wspierane: `unsupported_operation`
- [~] Backup/restore verification: count, checksum, katalog, brakujące shardy. — nie wspierane: `unsupported_operation`

### 12. Replikacja i klaster

- [~] `/v1/replication/status` — F/P; per shard. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/changes` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/snapshot` — F/P; wszystkie shardy. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/snapshot-sidecar` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/prune` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/ack`, `/acks` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/primary`, `/vote`, `/lease` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/pause`, `/resume`, `/promote`, `/demote` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/v1/replication/pair`, `/join`, `/disconnect`, `/source` — F/P. — nie wspierane: `unsupported_operation`
- [~] `/gui/cluster/status` — F/P; shardy jako topologia. — nie wspierane: `unsupported_operation`
- [~] Failover pojedynczego sharda — F/P. — nie wspierane: `unsupported_operation`
- [~] Split-brain, lag, read-your-writes — F/P. — nie wspierane: `unsupported_operation`

### 13. Mongo wire

- [~] `listCollections` — F/P; logical sharded. — nie wspierane: `unsupported_operation`
- [~] `create`, `drop` — F/P. — nie wspierane: `unsupported_operation`
- [~] `find`, `getMore`, `killCursors` — F/P. — nie wspierane: `unsupported_operation`
- [~] `insert`, `update`, `delete`, `findAndModify` — F/P. — nie wspierane: `unsupported_operation`
- [~] `count`, `distinct`, `aggregate` — F/P. — nie wspierane: `unsupported_operation`
- [~] `createIndexes`, `listIndexes`, `dropIndexes` — F/P. — nie wspierane: `unsupported_operation`
- [ ] `hello`, `buildInfo`, `getParameter` — F/P. — backlog: brak pomiaru single-vs-sharded (tylko komendy).
- [~] `listDatabases`, `dbStats`, `collStats` — F/P. — nie wspierane: `unsupported_operation`
- [~] Transakcje cross-shard — jawny błąd lub wsparcie. — nie wspierane: `unsupported_operation`

### 14. GUI — strony i zakładki

- [ ] Connect / profile / server info — F/P. — backlog: brak pomiaru single-vs-sharded (tylko ścieżka HTTP).
- [~] Dashboard — nie wspierane dla baz z sharded: `sharded: database_stats not supported`.
- [~] Storage — nie wspierane dla baz z sharded: `sharded: database_stats not supported`.
- [~] Playground SQL — F/P. — nie wspierane: `unsupported_operation`
- [x] Playground JSON — F/P.
- [~] Database settings — nie wspierane dla baz z sharded: `sharded: map_info not supported`.
- [~] Database export/import — import przez HTTP 501 `sharded: import not supported`; eksport pozostaje backlogiem GUI.
- [~] Backups — F/P. — nie wspierane: `unsupported_operation`
- [~] Import — F/P. — nie wspierane: `unsupported_operation`
- [~] Eventing — F/P. — nie wspierane: `unsupported_operation`
- [~] Streams — F/P. — nie wspierane: `unsupported_operation`
- [~] Graph — F/P. — nie wspierane: `unsupported_operation`
- [~] Replication — F/P. — nie wspierane: `unsupported_operation`
- [~] Cluster — F/P. — nie wspierane: `unsupported_operation`
- [ ] Network — F/P. — backlog: brak pomiaru single-vs-sharded (tylko ścieżka HTTP).
- [ ] Authorization — F/P; endpoint auth jest globalny i zwraca ten sam wynik niezależnie od shardingu. — backlog: brak pomiaru single-vs-sharded (tylko ścieżka HTTP).
- [ ] Sidebar / collection list / command palette — F/P. — backlog: brak pomiaru single-vs-sharded (tylko op list_collections).
- [x] New collection modal — F/P; sharded fields.
- [x] Collection Documents — F/P; cursor i targeted/scatter.
- [x] Collection Indexes — F/P; async i unique warning.
- [~] Collection Changes — F/P. — nie wspierane: `unsupported_operation`
- [~] Collection Search — F/P. — nie wspierane: `unsupported_operation`
- [x] Collection Aggregate — F/P.
- [x] Collection Schema — F/P.
- [~] Collection Metrics — F/P. — nie wspierane: `unsupported_operation`
- [~] Collection Settings — F/P. — nie wspierane: `unsupported_operation`
- [~] Collection History — F/P. — nie wspierane: `unsupported_operation`
- [ ] Collection Export JSON/CSV — F/P; bez offsetu. — backlog GUI: realny CSV bez offsetu (T17b).
- [~] Collection Import JSON/NDJSON/CSV — F/P. — nie wspierane: `unsupported_operation`
- [~] Bulk delete / bulk set field — F/P; batch po `_id`. — nie wspierane: `cross_shard`

### 15. Testy regresji single-collection

Sharding nie może pogorszyć obecnego standard/columnar/timeseries.

- [x] `api_matrix_bench` — `parity_gate.py` x3, 0 failures; API ratios w `target/parity-gate/summary.md`.
- [x] `parity_ops_bench` — exit 0; backup reopen 0.742x, bez paniki (`data/appendix-b/section15-parity-ops.log`).
- [x] `mutation_matrix` — `delete_multi_1000` 1.148x, `update_multi_1000` 0.986x (`parity-gate-final.log`).
- [x] `point_mutation_bench` — depth-3 nested `$set`/`$unset` i exact delete dopasowują 1 dokument.
- [x] `find_filter_probe` — 100 rows: standard 33.004 ms, columnar 16.425 ms.
- [x] `parity_gate.py` — exit 0, failures=0 (`data/appendix-b/parity-gate-final.log`).
- [x] 646 testów lib i integracyjnych — `cargo test --workspace`: 55 suites, 0 failures.
- [x] Clippy `-D warnings`, `cargo fmt --check` — czyste (`data/appendix-b/clippy-final.log`).

### 16. Testy sharded — funkcjonalne

- [x] 1 shard: wszystko jak single. — `nonodb-core/tests/shard.rs` 20/20.
- [x] 2 shardy: routing, duplicate, cross-shard reject. — `sharded_point_ops_and_scatter_find`.
- [x] 10 shardów: scatter, sort, limit, skip, cursor. — `sharded_skip_and_limit_are_applied_globally`.
- [x] Puste shardy. — `sharded_empty_shards_do_not_break_scans_or_reopen`.
- [x] Jeden shard niedostępny. — `sharded_open_reports_missing_corrupt_and_incomplete_catalogs`.
- [x] Restart i reopen katalogu. — `sharded_catalog_reopens_and_keeps_shards`.
- [x] Import przerwany i wznowiony. — `sharded_interrupted_batch_can_resume_after_reopen`.
- [x] Częściowy commit `insert_many` i retry. — `sharded_insert_many_partial_failure_can_be_retried`.
- [x] Zmiana shard keya — jawny błąd. — `sharded_shard_key_change_is_rejected_in_place`.
- [x] Dodanie/usunięcie sharda — tylko przez nowy katalog. — `sharded_add_or_remove_shard_requires_a_new_catalog`.

### 17. Testy sharded — parametry

Dla 10M i 100M, per shard i logical, cold/warm:

- [x] point read p50/p95/p99. — 1M p50 0.270/p95 0.493/p99 16.363 ms; 100M p50 0.014/p95 0.022/p99 12.654 ms (`s17-001-004-shard-*.log`).
- [x] `find` z limitem, sortem i skipem. — 1M find_limit_100 1.056 ms, find_sort_skip 1074.297 ms; 100M find_limit_100 19.329 ms, find_sort_skip 86927.599 ms.
- [x] cursor kolejne strony. — cursor drain w `functional-results-1m.json` (s02-006/007).
- [x] `count` i `aggregate`. — 1M count 0.226 ms, `$group` 44.613 ms; 100M count 25.986 ms, `$group` 325.690 ms.
- [x] `insert` i `insert_many` throughput. — sharded `insert_many`: 800 docs/batch w 69.174 ms (1M) i 10.742 ms (100M) (`s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log`).
- [x] `update`/`delete` per `_id` i multi. — 1M update p50 0.940 ms, delete 1.075 ms; 100M update 0.842 ms, delete 1.085 ms; multi update/delete → typed `sharded: update|delete not supported` (`s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log`).
- [x] index build time. — sharded index build 3178.226 ms na 1M i 246707.747 ms na 100M (`s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log`).
- [ ] search/fuzzy/vector TopK. — backlog T19b: realny fuzzy/vector poza capability probe; search zwraca typed `unsupported_operation`.
- [x] backup/restore czas i rozmiar. — sharded zwraca typed `unsupported_operation`.
- [x] replication lag. — sharded zwraca typed `unsupported_operation`.
- [ ] CPU, peak RSS, I/O, dysk. — backlog T19b: 1M CPU 3.402 s user + 0.175 s sys, peak RSS 351 MB; brak pomiaru CPU/RSS dla 100M (dysk 606 MB/1M i 59.7 GB/100M; `/proc/<pid>/io` niedostępny).
- [x] brak OOM i timeoutów. — shard_bench 1M/100M z limitem pamięci zakończony exit 0.
- [x] porównanie z 10M single i 10×10M shard baseline. — 10M single find 0.956 ms/agg 3254.876 ms; 100M sharded find100 15.377 ms/group 316.318 ms (`s17-013-*`).

## Znane słabe punkty / ryzyka

- [ ] `insert_many` nie jest atomowe między shardami: częściowy commit przy
      błędzie jednego sharda (do czasu outbox/2PC z fazy 0 programu).
- [ ] Brak globalnej unikalności `_id` poza lokalnym sprawdzaniem.
- [ ] Katalog jest widoczny przed zakończeniem importu.
- [ ] `trusted` (`NONODB_COLUMNAR_TRUSTED`) jest globalnym env, nie per-import.
- [ ] `Suffix` shard key jest tylko testowy; produkcja = `Hash`.
- [ ] Cache uchwytów `ShardedCollection` bez limitu/RAM — przy 1000 shardów
      zjada pamięć (`Phase 2A`).
- [ ] Kompakcja segmentu jest per plik, ale bez równoległości między shardami.
- [ ] Brak rebalancingu, splitów, replikacji i failover per shard.
- [ ] Deferred locator build jeszcze nie istnieje (`Phase 3`).
- [x] **Sekcja 15 — naprawiona (2026-12-06):** `parity_gate.py` exit 0,
      `delete_multi_1000` 1.148x, `update_multi_1000` 0.986x,
      `index_query/descending_ts` 1.017x; nested `$unset` i backup reopen
      przechodzą. Dowody: `docs/appendix-b-report.md`.
- [ ] 145 pozycje Appendix B to jawny typed brak wsparcia na sharded (`[~]`).
      W raporcie option C są liczone jako `unsupported_operation`, nie jako PASS;
      w programie parity pozostają backlogiem — patrz `docs/sharded-parity-program.md`.
- [ ] **`vault-000` — vault poza zakresem akceptacji do synchronizacji z
      `upstream/main`.** Ten branch ma stary model (szyfrowanie całego
      dokumentu, brak `field_vault.rs`); `upstream/main` ma **per-field
      encryption z jawnym polem tenanta i deterministycznymi indeksami
      równości**. Rozjazd: 90/170 commitów, `docs/vault.md` 188+/393-,
      vault-kod 3667+/6474-. Pozycje vault w macierzy testowałyby
      nieistniejącą implementację, więc ich nie ma.
      Konsekwencja projektowa: shard key dla kolekcji vault = jawne pole
      tenanta; decyzja należy do fazy 0/2 programu.

## Kolejność najbliższych prac

Wiążąca jest sekcja `Program: sharded = standard` poniżej oraz
`docs/sharded-parity-program.md`. Trwające prace są zawsze w pliku celu
`.pi/goals/`; ten dokument nie duplikuje kolejki.

Zakończone (2026-12-06): naprawa segmentowego write path i domknięcie sekcji 15
— dowody: [`appendix-b-report.md`](appendix-b-report.md).

## Program: sharded = standard (wiążący zakres dalszych prac)

Pełny program: [`docs/sharded-parity-program.md`](sharded-parity-program.md).

Zasada: w programie parity `expected_error` **nie jest PASS** — jest backlogiem;
w akceptacji Appendix B jawny typed `unsupported_operation` jest dopuszczalnym
wynikiem (zgodnie z objective).
Celem programu jest doprowadzenie sharded do tej samej użyteczności co single-collection
(0 `expected_error`, parity na 1M, bez regresji sekcji 15).

Stan wyjściowy (2026-12-06): 20 parity, **134 bez wsparcia** (92 `expected_error`,
25 `http_expected_error`, 9 `http_api_expected_error`, 8 `mongo_expected_error`,
1 `mongo`), 31 pending/luk pokrycia.

Kolejność faz:

| faza | zakres | sekcje | czas |
|---|---|---|---|
0 | fundament: router zdolności, oplog per shard, katalog ze statystykami, globalna unikalność, outbox/2PC | — | ~2 tyg. |
1 | broadcast: TTL, profil, ustawienia, administracja | s07, s10 | ~1 tyg. |
2 | indeksy i wyszukiwanie (unique cross-shard) | s04 | ~2 tyg. |
3 | query/cursor/lookup, agregacje nie-mergeowalne, `$out`/`$merge` | s02, s03 | ~2 tyg. |
4 | HTTP, Mongo wire, GUI, import z manifestem | s11, s13, s14 | ~2 tyg. |
5 | streams/watch/subskrypcje/webhooki na oplogu | s08, s09 | ~3 tyg. |
6 | history i wersje | s06 | ~2 tyg. |
7 | graf cross-shard (BFS scatter-gather, shortest_path, cypher-podzbiór) | s05 | ~5 tyg. |
8 | replikacja i klaster (WAL shipping, failover, rebalance) | s12 | ~5 tyg. |

Faza 0 blokuje wszystkie pozostałe. Faza 8 startuje dopiero po 0 i 3.

## Appendix C — pokrycie 100% powierzchni funkcji (luka względem Appendix B)

Appendix B mierzy **219 operacji**. To nie jest pełna powierzchnia produktu:
nie obejmuje języka zapytań (stages, operatory, funkcje okna), CLI, PITR,
branchingu, workers, shadow mode, mTLS, limitów, TCK ani klientów. Żeby mieć
**100% pokrycia**, każda pozycja poniżej musi dostać werdykt: `[x]` parity,
`[~]` jawny brak wsparcia (backlog), `[ ]` niezbadane/FAIL.

| obszar | w Appendix B | nowe pozycje C |
|---|---|---|
| C.1 stages agregacji | 3 | 25 |
| C.2 funkcje okna i analityczne | 0 | 12 |
| C.3 operatory wyrażeń | 0 | 12 |
| C.4 operatory filtrów | 4 | 11 |
| C.5 typy BSON | 0 | 10 |
| C.6 indeksy | 21 | 4 |
| C.7 SQL | 3 | 9 |
| C.8 Cypher | 1 | 8 |
| C.9 graf | 19 | 2 |
| C.10 streams/eventy | 26 | 2 |
| C.11 historia | 5 | 1 |
| C.12 TTL | 9 | 1 |
| C.13 backup/import/CLI ops | 14 | 8 |
| C.14 PITR | 0 | 6 |
| C.15 branching | 0 | 7 |
| C.16 workers | 0 | 8 |
| C.17 MongoDB shadow | 0 | 5 |
| C.18 replikacja/klaster | 12 | 2 |
| C.19 auth/mTLS/uprawnienia | 3 | 9 |
| C.20 multi-database | 3 | 2 |
| C.21 CLI | 0 | 12 |
| C.22 klienci + TCK | 0 | 6 |
| C.23 GUI | 30 | 2 |
| C.24 limity i durability | 0 | 16 |
| C.25 monitoring | 4 | 5 |
| C.26 szyfrowanie/wolumen | 0 | 6 |
| C.28 semantyka multi-write | 3 | 6 |
| C.29 timeseries na sharded | 3 | 12 |
| C.30 migracja z MongoDB | 0 | 7 |
| C.31 adaptive writer / profil zapisu | 0 | 5 |
| C.32 non-goals: identyczne odrzucenie | 0 | 8 |
| **razem** | **157** | **229** |

Pozostałe 62 pozycje Appendix B (progi gate, sekcje 15–17, wiersze HTTP/Mongo/GUI)
nie należą do żadnego obszaru C — dlatego kolumna B sumuje się do 157, a nie 219.

Jedna pozycja C może grupować rodzinę funkcji (np. „arytmetyka" = 11 operatorów),
więc liczba **linii C ≠ liczba funkcji**. Powierzchnia zmierzona w `upstream/main`:

| powierzchnia | sztuk | źródło |
|---|---|---|
| stages agregacji | 24 + 2 domenowe | tabela w `docs/api.md` + `$marketSession`, `$timeBucketGapfill` |
| unikalne nazwy `$...` w Expressions + Group accumulators | 148 | `docs/api.md` (liczone `sort -u`, zawiera też stages) |
| nagłówki API (operacje + endpointy) | 126 | `docs/api.md` |
| komendy CLI | 51 | `nonodb-cli/src/help.rs` |
| komendy Mongo wire | 25 | `nonodb-daemon/src/mongo_wire.rs` |
| strony GUI | 36 | `docs/gui.md` (nagłówki) + 30 wierszy Appendix B sekcji 14 |

Poniżej pozycje do domknięcia. Każda = „na sharded: ten sam wynik co
single-collection albo jawne `unsupported_operation` z wpisem w backlogu".

### C.1 Stages agregacji (24)

- [ ] `$match` z indeksem per shard (pushdown przed scatterem).
- [ ] `$project` (include/exclude/rename/wyrażenia) na sharded.
- [ ] `$addFields` / `$set`.
- [ ] `$unset` (pojedyncze pole i lista).
- [ ] `$unwind` (z `preserveNullAndEmptyArrays`).
- [ ] `$group` z routingiem po kluczu grupy (partial per shard + merge).
- [ ] `$bucket`.
- [ ] `$bucketAuto`.
- [ ] `$sortByCount`.
- [ ] `$replaceRoot` / `$replaceWith`.
- [ ] `$sample` (jednolity rozkład z N shardów).
- [ ] `$facet` (każdy facet osobno scatter-gather).
- [ ] `$lookup` (join cross-shard: budżet 64 MiB, 10 000 wartości, kierunek
      pushdown per shard).
- [ ] `$unionWith` (ta sama i inna kolekcja, też sharded).
- [ ] `$graphLookup` (cross-shard, limit głębokości).
- [ ] `$setWindowFields` (partycjonowanie cross-shard = kolejność globalna).
- [ ] `$densify`.
- [ ] `$fill` (`value`, `locf`, interpolacja liniowa).
- [ ] `$out` (zapis wyniku do kolekcji sharded — atomowość).
- [ ] `$merge` (matched/upsert/merge/replace/keepExisting per shard).
- [ ] `$sort` + `$skip` + `$limit` (globalny TopK i stabilność).
- [ ] `$count` jako stage.
- [ ] `$redact`.
- [ ] `$where` / `$function` (jeśli wspierane — inaczej jawne `[~]`).
- [ ] `$marketSession` (stages domenowe).

### C.2 Funkcje okna i analityczne (31)

- [ ] `$sma`, `$ema`, `$expMovingAvg`.
- [ ] `$rsi`, `$macd`, `$bollinger`, `$vwap`, `$atr`.
- [ ] `$drawdown`, `$maxDrawdown`, `$sharpe`, `$sortino`, `$logReturns`.
- [ ] `$derivative`, `$integral`.
- [ ] `$histogram`, `$percentile`, `$median`.
- [ ] `$corr`, `$covariance`, `$regression`.
- [ ] `$stdDevPop`, `$stdDevSamp`.
- [ ] `$shift`, `$rank`, `$denseRank`, `$documentNumber`.
- [ ] `$counterAgg`, `$gaugeAgg`.
- [ ] `$timeBucketGapfill`.
- [ ] `$first`, `$last` w oknie (kolejność globalna cross-shard).
- [ ] `$push`, `$addToSet`, `$mergeObjects` (kolejność i deduplikacja po merge).

Uwaga: funkcje okna zależą od **globalnej kolejności** — to najtrudniejsza
część parity, bo wymaga merge po posortowanym strumieniu z N shardów.

### C.3 Operatory wyrażeń (~90) — po jednej pozycji na rodzinę

- [ ] Arytmetyka: `$add $subtract $multiply $divide $mod $pow $abs $ceil $floor $round $sqrt`.
- [ ] Porównania: `$eq $ne $gt $gte $lt $lte $cmp`.
- [ ] Logiczne: `$and $or $not`.
- [ ] Warunkowe: `$cond $ifNull $switch`.
- [ ] String: `$concat $substr $substrCP $strLenCP $toLower $toUpper $trim $ltrim $rtrim $split $indexOfCP`.
- [ ] Tablice: `$size $arrayElemAt $slice $concatArrays $isArray $in $filter $map $reduce $arrayToObject $objectToArray`.
- [ ] Daty: `$dateAdd $dateSubtract $dateDiff $dateTrunc $dateToString $dateFromString $dateFromParts $dateToParts`.
- [ ] Typy: `$type $literal $toInt $toLong $toDouble $toDecimal $toString $toBool $toDate $toObjectId`.
- [ ] Literały BSON: `$oid $uuid $numberInt $numberLong $numberDouble $numberDecimal $timestamp $binary $regularExpression`.
- [ ] Zmienne: `$let $meta`.
- [ ] Regex: `$regexMatch $regexFind $regexFindAll`.
- [ ] `$elemMatch` w projekcji i filtrze.

### C.4 Operatory filtrów (21)

- [ ] `$in` / `$nin` (10k wartości, routing po wielu kluczach).
- [ ] `$exists`, `$type`, `$regex` + `$options`.
- [ ] `$size`, `$all`, `$elemMatch` (multikey per shard).
- [ ] `$not`, `$and`, `$or`, `$nor` (DNF pushdown).
- [ ] `$expr` (blokuje pushdown — musi działać poprawnie).
- [ ] `$jsonSchema` (walidacja przed routingiem czy po).
- [ ] `$text` (BM25 z wagami i sortowaniem po score).
- [ ] `$geoWithin`, `$geoIntersects` (cross-shard = bbox per shard).
- [ ] `$near` / `$nearSphere` + `$maxDistance` / `$centerSphere` (globalny sort po odległości).
- [ ] `$comment`, `$natural`.
- [ ] Semantyka braku pola i negacji (`$ne`/`$nin` a brak pola).

### C.5 Typy BSON (10)

- [ ] ObjectId: zakresy `_id`, sortowanie, generowanie per shard bez kolizji.
- [ ] UUID (binary subtype 4), binary, timestamp.
- [ ] Decimal128: dokładność, zakresy, sortowanie, agregacje.
- [ ] int32/int64: promocja i przepełnienie przy `$sum` z N shardów.
- [ ] Daty: precyzja ms, strefy, Extended JSON (`$date`).
- [ ] Extended JSON formy całkowite (`$numberInt` itd.) w kursorach i eksporcie.
- [ ] NaN/Infinity i „special doubles" w indeksach i sortowaniu.
- [ ] `$type` z aliasami (`number`, `int`, `long`, `double`, `decimal`).
- [ ] Klucze z kropką i `$` w nazwach pól.
- [ ] Dokumenty > 1 MiB → `document_too_large` także na sharded.

### C.6 Indeksy — brakujące 4

- [ ] `describe_collection` (plan, typy indeksów, statystyki per shard).
- [ ] `sparse`, `partial_filter_expression`, `include` (covering) na sharded.
- [ ] Geo indeks (GeoJSON Point, grid lon/lat) na sharded.
- [ ] `reindex` + backfill na sharded (blokada zapisów czy online).

### C.7 SQL (9)

- [ ] `SELECT`: projekcje, `WHERE`, `ORDER BY`, `LIMIT/OFFSET` cross-shard.
- [ ] `SELECT` z `GROUP BY` + `HAVING` (merge partiali).
- [ ] `SELECT` z JOIN (odpowiednik `$lookup`).
- [ ] `SELECT` z podzapytaniami.
- [ ] `INSERT` (VALUES, multi-row).
- [ ] `UPDATE`.
- [ ] `DELETE`.
- [ ] `EXPLAIN` / `explain_sql` (plan pokazuje scatter i merge).
- [ ] Składnia wspierana + limity (`docs/sql.md`) i autoryzacja.

### C.8 Cypher (8)

- [ ] `MATCH` z wzorcami i etykietami.
- [ ] `WHERE` (filtry na węzłach i krawędziach).
- [ ] `RETURN` z agregacją.
- [ ] Ścieżki o zmiennej długości (`*1..n`).
- [ ] `OPTIONAL MATCH`.
- [ ] `UNWIND`, `WITH`, `LIMIT`.
- [ ] Semantyka cross-shard (graf rozcięty między shardy).
- [ ] Jawne `[~]` jeśli read-only Cypher nie jest wspierany na sharded.

### C.9 Graf — brakujące 2

- [ ] Strategia cross-shard: cut graph, replicated edge index, albo jawne `[~]`.
- [ ] Parametry grafu na sharded (BFS/analytics): sekcja 17 nie ma wiersza grafowego.

### C.10 Streams/eventy (2)

- [ ] Kolejność i exactly-once po merge z N shardów (dziś `[~]`).
- [ ] Live subscription (connection-scoped), long-poll i continuous stream na sharded.

### C.11 Historia (1)

- [ ] `get_version` cross-shard: wersje per shard vs jedna oś czasu.

### C.12 TTL (0)

- [ ] (potwierdzić) TTL per shard: reclaim niezależny, brak duplikatów.

### C.13 Backup/restore/import/CLI (8)

- [ ] `backup-all` / `restore-all` dla kolekcji sharded (manifest N shardów).
- [ ] `verify-backup` (checksum + count per shard).
- [ ] `compact` per shard (online, bez blokady).
- [ ] Eksport JSON/CSV/NDJSON z sharded (jeden strumień, kolejność `_id`).
- [ ] Import manifest + resume dla sharded (`docs/sharding-phase3-import.md`).
- [ ] `restore` z walidacją katalogu i brakujących shardów.
- [ ] Klucze backupu (`backup-keygen`, `/v1/backups/keygen`, `/secret`) a shardy.
- [ ] Backup przy segmentach: sidecary i registry (`0x0f`) w obrazie.

### C.14 PITR (6)

- [ ] `pitr` enable + retention per shard.
- [ ] Restore to timestamp (spójny punkt w czasie dla N shardów).
- [ ] Metryki i alerty PITR.
- [ ] PITR a segmenty (`.seg` poza LMDB → cofanie).
- [ ] PITR a replikacja (snapshot + oplog per shard).
- [ ] Limity i zakres (`docs/pitr.md`).

### C.15 Branching (7)

- [ ] `branch` (CLI) / API: branch from snapshot.
- [ ] Copy-on-write na sharded (wspólne `.seg` czy kopie).
- [ ] Lista/usuwanie branchy.
- [ ] Izolacja zapisów branch vs main per shard.
- [ ] Limity (liczba branchy, miejsce).
- [ ] Branch a katalog shardów (mapa shard → plik per branch).
- [ ] Scenariusz CI (branch → testy → drop).

### C.16 Workers (8)

- [ ] Model job-document na sharded (kolejka rozproszona czy per shard).
- [ ] Indeksy kolejek (`status`, `run_at`, lease).
- [ ] Scheduling i lease/reclaim bez podwójnego wykonania.
- [ ] `events` z workerów a streams.
- [ ] Helper Python (powinien działać bez zmian).
- [ ] Bezpieczeństwo (uprawnienia joba na sharded).
- [ ] Retry i dead-letter.
- [ ] Limity przepustowości.

### C.17 MongoDB shadow (5)

- [ ] `mongodb-shadow` enable na sharded kolekcji.
- [ ] Kolejność i idempotencja zapisów do shadow.
- [ ] Limity (przepustowość, lag).
- [ ] Test porównawczy (count/checksum shadow vs NonoDB).
- [ ] Wyłączenie i drenaż.

### C.18 Replikacja/klaster (2)

- [ ] `instances` / `promote` / `demote` a shardy (per-shard primary).
- [ ] Read-your-writes i lag per shard.

### C.19 Auth / mTLS / uprawnienia (9)

- [ ] Role i uprawnienia per kolekcja **i per shard**.
- [ ] mTLS: rejestracja certyfikatu klienta, revocation, rotacja.
- [ ] Tokeny: scope'y (`scopes`) na sharded.
- [ ] Rate limiting / quotas per shard.
- [ ] Vault headers (3 nagłówki) — po `vault-000`.
- [ ] `rotate_vault_key` — po `vault-000`.
- [ ] Dziennik audytu: brak tokenów i materiału vault w logach.
- [ ] `authentication_failed` / `forbidden` spójne na sharded.
- [ ] `network`/firewall a ruch między shardami.

### C.20 Multi-database (2)

- [ ] Cross-database `$lookup`/`$unionWith` na sharded.
- [ ] `drop_database` z shardami (sprzątanie `.seg`, sidecarów, katalogu).

### C.21 CLI — 51 komend

Każda komenda musi mieć werdykt dla sharded (dziś: 0 pokrycia):

- [ ] `ping ready capabilities server instances`
- [ ] `databases collections create-collection`
- [ ] `count find sql search-all`
- [ ] `indexes reindex inspect exec`
- [ ] `history ttl events`
- [ ] `stream streams subscribe subscriptions unsubscribe subscription-ping webhooks`
- [ ] `backup backup-all backup-keygen restore restore-all verify verify-backup compact`
- [ ] `replication`
- [ ] `branch binds`
- [ ] `map resize quota sync`
- [ ] `gui docs shell`
- [ ] `auth`

### C.22 Klienci + TCK (6)

- [ ] Klient Rust (`nonodb-client`) na sharded: wszystkie metody.
- [ ] Klient Python (`docs/python-client.md`).
- [ ] Klient Node.js i Go (przykłady ze `docs/streams.md`).
- [ ] Routing zapisów do primary (klient).
- [ ] TCK: `docs/tck-report.json` + `tck-baseline.json` uruchomione na sharded.
- [ ] MongoDB compatibility matrix (`docs/mongodb-compatibility.md`) × sharded.

### C.23 GUI — brakujące 8

- [ ] Branching, Workers, PITR, Instances, Compact/Verify, Quota, Map resize, Shadow mode.
- [ ] Wskaźniki cross-shard: liczba shardów, rozmiar per shard, lag, błędy częściowe.

### C.24 Limity i durability (16)

- [ ] Body 4 MiB, timeout 30 s (`NONODB_REQUEST_TIMEOUT`).
- [ ] Dokument 1 MiB (`document_too_large`, 413).
- [ ] Search/fuzzy/vector limit: domyślnie 10, max 1000.
- [ ] `lookup` max 10 000 wartości, budżet 64 MiB (`result_too_large`).
- [ ] Fuzzy kandydaci 5 000, wektor 1–65 536 wymiarów.
- [ ] Graf: 10 000 start ids, `max_depth` 64, limity węzłów/krawędzi, budżet 64 MiB (`truncated`).
- [ ] `write_batch` ograniczony rozmiarem żądania (na sharded: rozbicie czy odrzucenie).
- [ ] LMDB 1024 named DB (`MDB_DBS_FULL`) — a N shardów × N baz.
- [ ] Durability `relaxed` vs flush: gwarancje przy N shardach.
- [ ] `map_info` / `resize_map` per shard (map size a N środowisk).
- [ ] Limit liczby shardów / otwartych `Env` (LMDB).
- [ ] Limit rozmiaru katalogu i czasu attach.
- [ ] Limit liczby indeksów per kolekcja.
- [ ] Limit długości nazw baz/kolekcji/shardów.
- [ ] Zachowanie przy przekroczeniu: kod błędu i HTTP status identyczne jak single.
- [ ] Brak cichych obcięć (truncation) wyników.

### C.25 Monitoring (5)

- [ ] `/metrics` i `/metrics/prometheus`: metryki per shard.
- [ ] Per-collection metrics na sharded (agregacja z shardów).
- [ ] `/readyz`, `/readyz/write` przy częściowej dostępności shardów.
- [ ] `capabilities` i `server` raportują tryb sharded.
- [ ] Alerty na partial commit i na brak sharda.

### C.26 Szyfrowanie / wolumen (6)

- [ ] Encryption at rest: LUKS/ZFS — czy `.seg` i sidecary są objęte.
- [ ] Volume compression (ZFS/Btrfs) — czy `.seg` się kompresuje i czy nie psuje CRC.
- [ ] Klucze backupu a shardy.
- [ ] `vault-000`: model per-field z `upstream/main` (poza zakresem do sync).
- [ ] Shard key = pole tenanta dla kolekcji vault (projekt fazy 0/2).
- [ ] Sprawdzenie, że materiał vault nie trafia do logów, eventów i zmian.

### C.28 Semantyka multi-write (6)

Stan dzisiaj (`nonodb-core/src/shard.rs:914`): `insert_many` grupuje po shardzie, każdej grupie robi **osobny `write_txn` i osobny commit**, zbiera błędy i zwraca
pierwszy z nich jako zwykły `Err`. Skutki: częściowy zapis bez informacji dla
klienta, `_id` zwracane w kolejności shardów (nie wejścia), retry po błędzie
tworzy duplikaty. Typ `partial_commit` istnieje w `protocol.rs`, ale sharded go
nie używa. Dodatkowo `write_batch` jest w grupie `point_read`
(`sharded_point_reader_not_wired`) — naprawa point readera „ożywiłaby"
nieatomowy zapis multi-shard po cichu.

- [ ] `partial_commit` z raportem per shard (`written: [{shard, ids}]`,
      `failed: {shard, code}`) zamiast gołego błędu w `insert_many`.
- [ ] Zwracane `_id` w kolejności wejścia, nie w kolejności shardów.
- [ ] Idempotencja: klient podaje `_id` lub `idempotency_key`; retry nie duplikuje.
- [ ] `write_batch` w osobnej grupie `multi_write` z werdyktem: best-effort +
      `partial_commit` (jak MongoDB) czy all-or-nothing po outbox/2PC.
- [ ] Cross-shard `update_multi` / `delete_multi`: raport per shard (ile
      zmienionych/usuniętych, które shardy padły).
- [ ] Limit operacji na batch i zachowanie przy przekroczeniu (rozbić czy
      odrzucić) — spójnie z C.24.

### C.29 Timeseries na sharded (12)

Parity znaczy: **te same operacje i te same ograniczenia co single** — m.in.
brak historii dokumentów i brak TTL na bucketach (`docs/timeseries.md`).

- [ ] `create_collection` z `timeseries: {timeField, metaField, granularity}`.
- [ ] `insert`/`insert_many`/`write_batch` do kolekcji timeseries (bucket per shard).
- [ ] `find`, `find_raw`, `count`, `explain`, projekcje, sort, `skip`/`limit`, `maxTimeMS`, hinty.
- [ ] `expireAfterSeconds` (read-time) per shard: brak duplikatów, brak wycieku.
- [ ] `retain_timeseries` + kompakcja bucketów na N shardach.
- [ ] Indeksy na timeseries: `create/drop/reindex`, unique, text/fuzzy/geo/vector.
- [ ] `$search`, `$searchMeta`, `$vectorSearch` jako stages na timeseries.
- [ ] `delete` po filtrze i `_id` (bitmap + locator) na sharded.
- [ ] `findAndModify` (`remove: true` i update z przeniesieniem wiersza).
- [ ] Rollupy/gapfill: `$timeBucketGapfill`, `$densify`, `$fill` cross-shard.
- [ ] `verify_data_dir`/`seg verify` na bucketach wszystkich shardów.
- [ ] Format bucketów i rozmiar na dysku: identyczna kompresja, brak split-bucketów.

### C.30 Migracja z MongoDB (7)

`docs/migration.md`: automatyczny importer NDJSON z manifestem. Na sharded musi
działać tak samo, włącznie z walidacją i cutover.

- [ ] NDJSON → sharded: partycjonowanie po shard key, nie po pliku.
- [ ] Manifest: checksumy, liczba dokumentów, resume po przerwaniu.
- [ ] Walidacja po imporcie: `count` + checksum per shard vs manifest.
- [ ] Cutover: brak zapisów w trakcie, spójny punkt startu.
- [ ] Migracja kolekcji vault (po `vault-000`).
- [ ] Migracja timeseries (bucketowanie po stronie docelowej).
- [ ] Limity i raport błędów (`docs/migration.md` → Important limits).

### C.31 Adaptive writer / wybór profilu zapisu (5)

`docs/adaptive-writer.md`: wybór ścieżki zapisu na podstawie obserwowanego
obciążenia. Na sharded decyzja musi być **spójna dla całej kolekcji**, nie per
shard według kaprysu.

- [ ] Wybór profilu (standard/columnar/segment) zapisywany w katalogu.
- [ ] Decyzja per kolekcja, propagowana na wszystkie shardy (brak dryfu).
- [ ] Metryki wyboru ścieżki per shard i w agregacie.
- [ ] Benchmark: tryb adaptacyjny na sharded nie jest gorszy niż ręczny wybór.
- [ ] Zmiana profilu w locie: brak utraty danych, brak mieszanych formatów.

### C.32 Non-goals: identyczne odrzucenie jak single (8)

`docs/roadmap.md` (Non-goals) i `docs/mongodb-compatibility.md` deklarują, czego
produkt **nie robi** także na single-collection. Na sharded kryterium nie jest
„ma działać", a **„odrzuca tak samo"**.

- [ ] `$where`, `$function` (brak JS) — ten sam błąd co single.
- [ ] Collation per query/index — ten sam błąd.
- [ ] Sessions, retryable writes, multi-document transactions — ten sam błąd.
- [ ] Change streams (jako Mongo feature) — ten sam błąd.
- [ ] Server-side JavaScript — ten sam błąd.
- [ ] Cross-database queries/transactions — ten sam błąd (dotyczy C.20).
- [ ] Network filesystem jako root instancji — ten sam błąd.
- [ ] `mongosh` jako klient — ta sama odpowiedź co single.

### C.27 Deployment (informacyjnie, bez pozycji)

`docs/docker-compose.md`, `systemd`, `raspberry-pi`, `free-tier` — nie są
funkcjami API, ale przy sharded wymagają N procesów: do sprawdzenia raz,
na końcu, nie per funkcja.
