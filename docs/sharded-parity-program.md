# Program: sharded = standard (pełna użyteczność)

Cel: sharded collection musi osiągnąć **tę samą użyteczność co single-collection**.
`expected_error` nie jest wynikiem PASS w programie parity — jest backlogiem. W akceptacji Appendix B jawny typed `unsupported_operation` jest dopuszczalny.

Stan wyjściowy (Appendix B, 2026-12-06):

| wynik | ile |
|---|---:|
parity (identyczny wynik) | 20 |
`expected_error` (jawny brak wsparcia) | 134 |
pending / luki pokrycia | 31 |
pozostałe (exec/api/shape/metadata) | 29 |

Rozkład `expected_error` per sekcja Appendix B:

| sekcja | poz. | zakres | trudność |
|---|---:|---|---|
s01 CRUD | 3 | resztki CRUD na sharded | niska |
s02 query/cursor/lookup/watch | 5 | cursor pagination, $lookup, watch | średnia |
s03 agregacje | 4 | $lookup/$out/$merge, aggs poza partialami | średnia |
s04 indeksy i wyszukiwanie | 16 | indeksy per shard, unique cross-shard, search/vector | średnia–wysoka |
s05 graf | 19 | get_graph, traverse, shortest_path, cypher, neighbors | wysoka |
s06 history i wersje | 5 | wersje per shard + merge | średnia |
s07 TTL/profil/ustawienia | 12 | broadcast per shard | niska |
s08 streams | 16 | change streams, resume token | wysoka |
s09 subskrypcje i webhooki | 10 | coordinator, dedupe, kolejność | wysoka |
s10 administracja | 1 | resztka | niska |
s11 HTTP/backup/import/restore | 8 | endpointy sharded, import z manifestem | średnia |
s12 replikacja i klaster | 12 | WAL shipping, failover, rebalance | bardzo wysoka |
s13 Mongo wire | 8 | routing, cursory, $lookup broadcast | średnia–wysoka |
s14 GUI | 15 | endpointy HTTP wołane przez GUI | niska (po HTTP) |

## Faza 0 — fundament (blokuje wszystko)

Bez tego każda funkcja będzie łatana osobno.

1. **Router zapytań** — rejestr zdolności per operacja: `single-shard`, `scatter-gather`,
   `needs-coordinator`, `unsupported`. Dziś decyzja jest rozsiana po `shard.rs`/`columnar.rs`.
2. **Oplog per shard** — uporządkowany log zmian (seq, ts, op, doc id, payload, retention).
   Fundament dla s08 (streams), s09 (webhooks), s12 (replikacja), s06 (history).
3. **Globalny katalog ze statystykami** — per shard: rows, min/max per kolumna, rozmiar,
   strefy (zone maps). Fundament dla pruning i planisty.
4. **Globalna unikalność** — rezerwacja klucza (distributed unique) dla unique index
   i `_id` cross-shard; bez tego s04 i s13 nie mają sensu.
5. **Cross-shard write protocol** — outbox + idempotent retry (albo 2PC) dla `write_batch`,
   `$out`, `$merge`, transakcji.

Bramka fazy 0: `capability` dla każdej pozycji Appendix B jest policzalne z kodu
(jeden rejestr), nie z dokumentu.

## Faza 1 — broadcast (s07, s10) ~3–5 dni

TTL, profil, ustawienia kolekcji, administracja bazami: wykonanie na wszystkich shardach,
agregacja odpowiedzi, jawne różnice (np. TTL per shard może się różnić o sekundy).
Bramka: 0 `expected_error`, parity odpowiedzi.

## Faza 2 — indeksy i wyszukiwanie (s04) ~1–2 tygodnie

Indeksy per shard z routingiem po polu, `create/drop/list`, unikalność przez rezerwację
globalną, wyszukiwanie tekstowe/wektorowe jako scatter-gather z k-way merge.
Wyszukiwanie porównuje **dokumenty i wartości score** (BM25), nie tylko zbiór `_id`.
Bramka: parity planu i wyników, unique cross-shard egzekwowane.

**Vault: poza zakresem do synchronizacji z `upstream/main`** (`vault-000`).
`upstream/main` ma per-field encryption z jawnym polem tenanta i
deterministycznymi indeksami równości — dla sharded oznacza to shard key =
pole tenanta i indeksy równości per shard. Ten branch ma jeszcze model
szyfrowania całego dokumentu i nie ma `field_vault.rs`; pozycje vault
wchodzą do macierzy dopiero po merge z `upstream/main`.

## Faza 3 — query, cursor, lookup, agregacje (s02, s03) ~2 tygodnie

Cursor pagination z k-way merge i stabilnym sortowaniem, `$lookup` jako broadcast join
(dla małych prawych stron) albo hash-join z materializacją, `$out`/`$merge` przez
outbox, agregacje nie-mergeowalne przez coordinator.
Bramka: parity na 1M dla wszystkich kształtów, `$lookup` cross-shard z testem na 2 shardach.

## Faza 4 — HTTP, GUI, Mongo wire (s11, s14, s13) ~2 tygodnie

Wystawienie routera przez HTTP i Mongo wire: routing zapytań, cursory, `getMore`,
`$lookup`, błędy. GUI dostaje to samo, bo woła te endpointy.
Import z manifestem i resume; backup/restore per shard z globalnym snapshotem.
Bramka: parity ciał odpowiedzi HTTP i Mongo dla tych samych zapytań.

## Faza 5 — streams, watch, subskrypcje, webhooki (s08, s09) ~3 tygodnie

Na oplogu z fazy 0: change streams z resume token, watch (single i cross-shard),
subskrypcje z dedupe i gwarancją kolejności per shard, webhooki z retry i DLQ.
Bramka: brak zgubionych i zduplikowanych zdarzeń przy restarcie; resume po zerwaniu.

## Faza 6 — history i wersje (s06) ~2 tygodnie

Wersje per shard, zapytania time-travel z merge po ts, retencja.
Bramka: parity dla `as_of` i listy wersji.

## Faza 7 — graf cross-shard (s05) ~4–6 tygodni

To nie jest `expected_error` do odkręcenia, tylko nowy komponent:
- krawędzie shardowane po `from`, z repliką odwrotną (albo indeksem dwukierunkowym),
- BFS scatter-gather z limitem hopów i budżetem (fan-out control),
- `shortest_path`/`all_shortest_paths` przez bidirekcyjne BFS z koordynatorem,
- `cypher` jako podzbiór: MATCH z ograniczonym wzorcem, bez nieograniczonych ścieżek.
Bramka: parity wyników na grafie 1M węzłów / 5M krawędzi, p95 ≤ 2× single.

## Faza 8 — replikacja i klaster (s12) ~4–6 tygodni

WAL shipping z oplogu, follower per shard, failover, rebalancing, read preference.
Bramka: utrata jednego węzła bez utraty danych, failover < 30 s, brak split-brain.

## Zasady programu

- Każda faza: 0 `expected_error` w swojej sekcji, parity na 1M, progi z Appendix B.
- Nie wolno regresować sekcji 15 (single-collection) — bramka przed każdą fazą.
- `expected_error` w programie parity = backlog, nie PASS; w akceptacji Appendix B jest dopuszczalnym wynikiem.
- Replikacja (faza 8) startuje dopiero po fazie 0 (oplog) i fazie 3 (query).
