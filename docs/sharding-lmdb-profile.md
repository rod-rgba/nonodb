# Profile pozostałości LMDB w shardach (0x00–0x0f)

Narzędzie: `nonodb-core/examples/lmdb_prefix_profile.rs`.
Dane: `data/shard-perf-write/shard-00` (10M dokumentów w shardzie),
baza `colb:docs` (segment-backed collection; bucket payloads są w `.seg`).

```text
database=colb:docs keys=20000095 bytes=560015846
| prefix | keys | bytes | bytes/key | share |
|---|---:|---:|---:|---:|
| 0x00 | 0 | 0 | 0.0 | 0.0% |
| 0x01 | 0 | 0 | 0.0 | 0.0% |
| 0x02 | 10000000 | 250000864 | 25.0 | 44.6% |
| 0x03 | 1 | 17 | 17.0 | 0.0% |
| 0x04 | 5 | 5928 | 1185.6 | 0.0% |
| 0x05 | 5 | 65 | 13.0 | 0.0% |
| 0x06 | 0 | 0 | 0.0 | 0.0% |
| 0x07 | 1 | 9 | 9.0 | 0.0% |
| 0x08 | 0 | 0 | 0.0 | 0.0% |
| 0x09 | 0 | 0 | 0.0 | 0.0% |
| 0x0a | 9999995 | 309999845 | 31.0 | 55.4% |
| 0x0b | 0 | 0 | 0.0 | 0.0% |
| 0x0c | 0 | 0 | 0.0 | 0.0% |
| 0x0d | 1 | 1 | 1.0 | 0.0% |
| 0x0e | 1 | 1 | 1.0 | 0.0% |
| 0x0f | 86 | 9116 | 106.0 | 0.0% |
id+pointer share: 44.6%
```

Dla porównania shard 1M (`data/perf-1m/docs/shard-0000`, ~100k
dokumentów): 0x01 = 81.7% (buckety jeszcze w LMDB), 0x02 = 7.8%,
0x0a = 9.6%; po migracji do `.seg` bucketowy 0x01 znika, a zostają
per-dokumentowe 0x02 (`KEY_ID`, 25 B) i 0x0a (`KEY_GUARD`, 31 B).

## Wyjaśnienie 285 B/dokument

`data.mdb` sharda ma 2.9 GB przy 10M dokumentów, czyli **~290 B/dokument**
(historycznie ~285 B). To nie jest suma żywych kluczy/wartości:

- żywe rekordy `colb:docs` to 560 MB, czyli 56 B/dokument;
- reszta to narzut LMDB: strony B-tree, copy-on-write, wolne strony po
  compact/migracji oraz metadane env. `du` pokazuje allocating file size,
  nie live payload.

Live per-dokument w `colb:docs`:

| element | bajty/dok |
|---|---:|
| `0x02` ID index (`KEY_ID`) | 25 |
| `0x0a` guard (`KEY_GUARD`) | 31 |
| razem | 56 |

Payload bucketów jest w `.seg` (2.8 GB dla 10M, ~280 B/dok), więc
całościowy koszt sharda ~560 B/dok.

## Decyzja o indeksie `_id` w segmentach

Warunek z zadania: jeśli `0x02`+`0x03` > 50% bajtów, zaprojektować indeks
`_id` w segmentach. Tutaj `0x02`+`0x03` = **44.6%**, poniżej progu.
`0x03` (`KEY_POINTER`) ma 1 wpis; nie ma więc potrzeby przenosić ID indexu
do segmentów. Uwaga: `0x0a` guard (31 B/dok) jest większy niż ID (25 B/dok)
i razem z nim odpowiada za cały live payload; przyszła optymalizacja
powinna raczej połączyć guard z ID niż dodawać kolejny indeks.

Dowody: `data/appendix-b/lmdb-prefix-100m-shard00.txt`,
`data/appendix-b/lmdb-prefix-1m-shard0.txt`.
