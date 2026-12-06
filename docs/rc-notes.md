# NonoDB 0.39 RC — sharded storage

Status: **release candidate**, nie stabilna. Linia stabilna bez shardingu to
`main` (0.38.x). Ten dokument jest wymagany przy każdym tagu `v0.39.0-rc.N`.

## Co to jest

`main` + warstwa sharding: katalog sharded, `ShardedCollection`, N niezależnych
`Store`/LMDB, segmenty `.seg` jako domyślny storage dla nowych kolekcji
kolumnowych.

## Parity — liczby, które trzeba znać przed włączeniem

Macierz Appendix B (`docs/appendix-b-report.md`) ma 219 pozycji:

| wynik | pozycji | znaczenie |
|---|---|---|
**parity** | 77 | działa identycznie jak single-collection |
**jawny brak wsparcia** (`unsupported_operation`) | 137 | **nie działa**; zwraca błąd z powodem, nie cichy fallback |
FAIL | 0 | brak regresji w tym przebiegu |

**137 to nie sukces** — to backlog. Nie wolno czytać „219 PASS" jako „wszystko
działa"; raport ma kolumnę `capability` (`tak`/`nie`), a nie binarny status.

Sekcja 15 (regresje single-collection): **8/8 PASS** — segmenty nie psują
standard/columnar/timeseries.

## Czego nie ma (świadomie, w RC)

- graf i Cypher (18 pozycji) — `cross_shard_traversal`
- streams, eventy, subskrypcje, webhooki (27) — brak globalnej sekwencji
- search: fuzzy / vector / BM25 / hybrid (15) — semantyka merge niezdefiniowana
- replikacja, PITR, branching, MongoDB shadow — po oplogu
- timeseries na sharded, workers, migracja z MongoDB, vault (per-field)
- `write_batch` na sharded — all-or-nothing wymaga 2PC
- Mongo wire: transakcje cross-shard

## Jak włączyć

Sharding jest **opt-in przez katalog**: kolekcja staje się sharded tylko gdy
istnieje katalog sharded. Reszta instancji zachowuje się jak 0.38.

## Rollback (sprawdzony przed tagiem)

1. Kolekcja sharded: usunięcie katalogu sharded — dane w shardach zostają na
   dysku, ale nie są już widoczne przez API. **Nie ma automatycznego scalenia
   z powrotem do jednego store'a.**
2. Kolumny: `storage=legacy` zamiast `segment` (rollback w obrębie kolekcji).
3. Backup: obraz z `docs/appendix-b-report.md` trzeba zachować razem z tagiem.

## Bramki promocji do 0.39.0 (stabilna)

1. `scripts/parity_gate.py --docs 20000 --runs 3` → exit 0.
2. Sekcja 15: 8/8 PASS.
3. Ten dokument aktualny (tabela 77/137 zgodna z raportem).
4. Tydzień dogfoodingu: dev123 + masdriv dev.
5. Rollback przećwiczony na kopii, nie tylko opisany.

## Wersjonowanie

- tag: `v0.39.0-rc.1`, `-rc.2`, … (`0.39.0rc1` w PEP 440)
- obrazy: `:rc`, nigdy `:latest`
- `main` pozostaje 0.38.x do promocji; hotfixy idą do `main` i są merge'owane
  w górę do `shard/integration`
