# Columnar-sharded measurement contract

Build commit: `86c5ce13f704049150a74c731b99092c628b4622`  
Daemon sha256: `053ec7cae9cb4f6a53afa8e9ae6138f0ae9559d1dbe36a0e09d663b20afc4106`  
Roots: 1M `data/comparable-1m`, 100M `data/coverage-work/tier-a-100m` (symlink view; no copied documents).

## Separate counts

| real pass (verified lane 1 <=3x) | expected_error | not-run | not_measured_reason | measured | not_compared |
|---:|---:|---:|---:|---:|---:|
| 6 | 5 | 0 | 215 | 37 | 5 |

`not_compared` rows are never folded into pass.

## Lane 1 (indexed) threshold buckets

Verified indexed rows only. Rows whose explain failed are shown separately as `indexed (unverified)` and are **not** admitted to the gate.

| lane 1 verified | <=3.00x | 3.00–5.00x | >5.00x |
|---|---:|---:|---:|
| 6 rows | 6 | 0 | 0 |

| id | lane | p50 1M ms | p50 100M ms | ratio | plan | index used | docs examined |
|---|---|---:|---:|---:|---|---:|---:|
| `s01-004` | indexed | 0.751998 | 0.800600 | 1.065000 | shard-lookup | True | 1 |
| `s02-001` | indexed | 0.811774 | 0.652537 | 0.804000 | lookup | True | 1 |
| `s02-004` | indexed | 0.758439 | 0.735643 | 0.970000 | shard-lookup | True | 1 |
| `s02-006` | indexed | 0.736988 | 0.732452 | 0.994000 | shard-lookup | True | 1 |
| `s02-007` | indexed | 0.724967 | 0.745728 | 1.029000 | shard-lookup | True | 1 |
| `s03-001` | indexed | 2.363020 | 2.552752 | 1.080000 | shard-lookup | True | 1 |
| `s01-009` | indexed (unverified) | 0.740093 | 0.737853 | 0.997000 | n/a | n/a | n/a |
| `s02-002` | indexed (unverified) | 0.761558 | 0.685109 | 0.900000 | n/a | n/a | n/a |

Unverified indexed rows: `s01-009`, `s02-002`. Their explain is an error (`invalid type: null, expected a sequence`), so index use and documents_examined are unproven.

## Lane 2 (scan) threshold buckets and every row

All **29** measured scan rows. These are reported beside lane 1, never folded into it.

| lane 2 scan | <=3.00x | 3.00–5.00x | >5.00x |
|---|---:|---:|---:|
| 29 rows | 28 | 0 | 1 |

| id | p50 1M ms | p50 100M ms | ratio | cold 1M ms | cold 100M ms |
|---|---:|---:|---:|---:|---:|
| `s01-001` | 1.559310 | 1.630322 | 1.046000 | 1.700236 | 1.706577 |
| `s01-002` | 2.511637 | 2.816029 | 1.121000 | 4.116164 | 3.092963 |
| `s01-003` | 1.208560 | 19.644369 | 16.254000 | 13.939301 | 107.976126 |
| `s01-005` | 1.813316 | 1.599535 | 0.882000 | 2.250650 | 1.666491 |
| `s01-006` | 1.476908 | 1.570792 | 1.064000 | 1.702318 | 1.860918 |
| `s01-007` | 1.438608 | 1.562568 | 1.086000 | 1.715255 | 1.735695 |
| `s01-008` | 0.658056 | 0.698175 | 1.061000 | 8.347592 | 1.645392 |
| `s04-001` | 2.095750 | 2.039553 | 0.973000 | 28.063409 | 20.580079 |
| `s04-002` | 1.885917 | 1.713893 | 0.909000 | 14.905009 | 15.388576 |
| `s04-003` | 0.877775 | 0.994848 | 1.133000 | 10.663824 | 10.439767 |
| `s04-004` | 0.719874 | 0.777144 | 1.080000 | 9.157273 | 3.769191 |
| `s04-008` | 1.315468 | 0.990009 | 0.753000 | 1.805108 | 1.279443 |
| `s06-001` | 0.680775 | 0.716126 | 1.052000 | 0.853385 | 0.810484 |
| `s06-002` | 0.662962 | 0.663055 | 1.000000 | 0.733675 | 0.727576 |
| `s06-003` | 2.983475 | 2.916181 | 0.977000 | 12.368795 | 10.851691 |
| `s06-004` | 0.718004 | 0.672351 | 0.936000 | 0.768342 | 0.841810 |
| `s07-001` | 0.677813 | 0.769797 | 1.136000 | 1.235643 | 1.314775 |
| `s07-002` | 0.786664 | 0.874283 | 1.111000 | 1.114175 | 7.770211 |
| `s07-003` | 2.898129 | 2.919538 | 1.007000 | 12.032929 | 11.165360 |
| `s07-004` | 3.133948 | 2.835650 | 0.905000 | 2.926967 | 2.920738 |
| `s07-005` | 2.806529 | 2.872631 | 1.024000 | 16.984901 | 11.288094 |
| `s07-006` | 2.927709 | 3.049580 | 1.042000 | 11.892598 | 11.482759 |
| `s07-007` | 1.715692 | 1.711068 | 0.997000 | 2.024886 | 1.751882 |
| `s07-008` | 2.423463 | 2.319086 | 0.957000 | 2.659291 | 2.511491 |
| `s07-009` | 0.755571 | 0.667949 | 0.884000 | 0.790890 | 0.716269 |
| `s07-012` | 0.937231 | 0.762013 | 0.813000 | 2.444419 | 1.102475 |
| `s10-001` | 1.286621 | 1.429510 | 1.111000 | 1.648248 | 1.637437 |
| `s10-005` | 4.317855 | 4.441603 | 1.029000 | 11.562154 | 11.234372 |
| `s10-006` | 0.934410 | 0.900071 | 0.963000 | 2.043174 | 1.993496 |

`s01-003` is the visible above-5x scan row: ratio **16.254x**, cold 13.939301 → 107.976126 ms, p50 1.208560 → 19.644369 ms, equal query sha on both sides. It is not hidden and not part of lane 1.

## Six former >5x rows and lookup

| id | lane | status | 1M ms | 100M ms | ratio | reason / owner |
|---|---|---|---:|---:|---:|---|
| `find_limit` | indexed | measured | 0.758439 | 0.735643 | 0.970000 | indexed _id find with limit 1 (the contract CASES request); scan limit-100 is the separate find_limit_scan row |
| `find_limit_scan` | scan | measured | 1.208560 | 19.644369 | 16.254000 | scan variant: filter {} limit 100; excluded from the indexed gate |
| `aggregate_group` | indexed | measured | 2.363020 | 2.552752 | 1.080000 | indexed $match _id + $group; full unfiltered group is the scan row |
| `aggregate_group_scan` | scan | measured | 2.185514 | 711298.186000 | 325460.366000 | full 100M $group scan measured previously; not folded into indexed lane |
| `find_filter_sort` | indexed | measured | 0.758439 | 0.735643 | 0.970000 | indexed _id find with limit 1; the request has no sort/skip. The full unindexed sort/skip is the separate scan row. |
| `find_filter_sort_scan` | scan | measured | 283.986108 | 708169.756000 | 2493.677000 | full unindexed sort/skip on 100M measured previously; excluded from indexed gate |
| `create_index` | declined | not_compared | 1571.534000 | 246370.490000 | n/a | index build on 100M is 100x the entries; absolute budget 246707.747 ms, measured 246370.490 ms; owner T19d accepts absolute threshold, no ratio |
| `s12-011` | declined | not_compared | n/a | n/a | n/a | hot call vs whole-root replication drill; different units; not a performance ratio |
| `s12-012` | declined | not_compared | n/a | n/a | n/a | hot call vs whole-root replication drill; different units; not a performance ratio |
| `lookup` | indexed | measured | 1.478338 | 7.016863 | 4.746000 | 100-id batch lookup; <=5x named REVIEW with T19d owner; 3x blocked by cross-shard fan-out |

## Measured rows: exact requests, hashes, runs and explain

| id | lane | 1M request | 100M request | sha256 1M / 100M | index | plan | docs examined | cold 1M / 100M ms | warm runs 1M ms | warm runs 100M ms | p50 / p95 1M ms | p50 / p95 100M ms | ratio | verdict |
|---|---|---|---|---|---|---|---:|---:|---|---|---|---:|---:|---|
| `s01-001` | scan | `{"coll":"contract-gap","doc":{"n":1},"op":"insert"}` | `{"coll":"contract-gap","doc":{"n":1},"op":"insert"}` | `92c5893ed4cbd9e01c2eefe11f06e0617ebc2adc7d55852147046df0f9e0d347` / `92c5893ed4cbd9e01c2eefe11f06e0617ebc2adc7d55852147046df0f9e0d347` (match) | `null` | n/a | n/a | 1.700236 / 1.706577 | `[1.55931, 1.545775, 1.970203]` | `[1.624614, 1.688187, 1.630322]` | 1.559310 / 1.970203 | 1.630322 / 1.688187 | 1.046000 | **PASS** |
| `s01-002` | scan | `{"coll":"contract-gap","docs":[{"n":0},{"n":1},{"n":2},{"n":3},{"n":4},{"n":5},{"n":6},{"n":7},{"n":8},{"n":9}],"op":"insert_many"}` | `{"coll":"contract-gap","docs":[{"n":0},{"n":1},{"n":2},{"n":3},{"n":4},{"n":5},{"n":6},{"n":7},{"n":8},{"n":9}],"op":"insert_many"}` | `91a89a09db90a06a6a4fdf0aaa539ddfa6a7925ac7dc69a5e925e65539114dea` / `91a89a09db90a06a6a4fdf0aaa539ddfa6a7925ac7dc69a5e925e65539114dea` (match) | `null` | n/a | n/a | 4.116164 / 3.092963 | `[3.097352, 2.511637, 2.326936]` | `[2.957715, 2.482493, 2.816029]` | 2.511637 / 3.097352 | 2.816029 / 2.957715 | 1.121000 | **PASS** |
| `s01-003` | scan | `{"coll":"docs","filter":{},"limit":100,"op":"find"}` | `{"coll":"docs","filter":{},"limit":100,"op":"find"}` | `b88a0808248f27916414f169e8208e0963e7c9efc77e7180e6b7f2a6ba377a24` / `b88a0808248f27916414f169e8208e0963e7c9efc77e7180e6b7f2a6ba377a24` (match) | `null` | n/a | n/a | 13.939301 / 107.976126 | `[1.310303, 1.20856, 1.179915]` | `[20.326978, 19.644369, 18.999402]` | 1.208560 / 1.310303 | 19.644369 / 20.326978 | 16.254000 | **FAIL** |
| `s01-004` | indexed | `{"coll":"docs","filter":{"_id":"u0000002"},"op":"find_one"}` | `{"coll":"docs","filter":{"_id":"u0000002"},"op":"find_one"}` | `8611836a3338baf07688c7ed6a2fc09b772ccf94a5d0bc30e42ff7547ca1bd5f` / `8611836a3338baf07688c7ed6a2fc09b772ccf94a5d0bc30e42ff7547ca1bd5f` (match) | `{"fields":["_id"],"primary":true}` | shard-lookup | 1 | 14.142482 / 12.356424 | `[1.347207, 0.751998, 0.739432]` | `[0.8006, 0.732287, 0.841229]` | 0.751998 / 1.347207 | 0.800600 / 0.841229 | 1.065000 | **PASS** |
| `s01-005` | scan | `{"coll":"contract-gap","filter":{"_id":"cg-contract"},"op":"update","update":{"$set":{"n":2}}}` | `{"coll":"contract-gap","filter":{"_id":"cg-contract"},"op":"update","update":{"$set":{"n":2}}}` | `f2f11d6ce0d8b9c2f2f9d36a0cf8e5b6bf96170f56571c0bbebfbd8c71985465` / `f2f11d6ce0d8b9c2f2f9d36a0cf8e5b6bf96170f56571c0bbebfbd8c71985465` (match) | `null` | n/a | n/a | 2.250650 / 1.666491 | `[1.833772, 1.813316, 1.642953]` | `[1.599535, 1.815153, 1.497825]` | 1.813316 / 1.833772 | 1.599535 / 1.815153 | 0.882000 | **PASS** |
| `s01-006` | scan | `{"coll":"contract-gap","filter":{"_id":"cg-contract"},"new":true,"op":"find_and_modify","update":{"$set":{"n":3}}}` | `{"coll":"contract-gap","filter":{"_id":"cg-contract"},"new":true,"op":"find_and_modify","update":{"$set":{"n":3}}}` | `0c7c3d248d2d2fa907b132d09d081e62aad0477fae46f3592eb8d3647d3183d6` / `0c7c3d248d2d2fa907b132d09d081e62aad0477fae46f3592eb8d3647d3183d6` (match) | `null` | n/a | n/a | 1.702318 / 1.860918 | `[1.476908, 1.456941, 1.484424]` | `[1.570792, 1.679429, 1.539744]` | 1.476908 / 1.484424 | 1.570792 / 1.679429 | 1.064000 | **PASS** |
| `s01-007` | scan | `{"coll":"contract-gap","filter":{"_id":"cg-contract"},"op":"delete"}` | `{"coll":"contract-gap","filter":{"_id":"cg-contract"},"op":"delete"}` | `4d9a60f7163b26648084a08f8251e747a8493f17128d3f824703582a33e02fe3` / `4d9a60f7163b26648084a08f8251e747a8493f17128d3f824703582a33e02fe3` (match) | `null` | n/a | n/a | 1.715255 / 1.735695 | `[1.458599, 1.423125, 1.438608]` | `[1.519186, 1.992382, 1.562568]` | 1.438608 / 1.458599 | 1.562568 / 1.992382 | 1.086000 | **PASS** |
| `s01-008` | scan | `{"coll":"docs","filter":{},"op":"count"}` | `{"coll":"docs","filter":{},"op":"count"}` | `6e9bcddc2a3124e09b63b442fa2f640220dc91461e3dee0707b4beced65d4ddb` / `6e9bcddc2a3124e09b63b442fa2f640220dc91461e3dee0707b4beced65d4ddb` (match) | `null` | n/a | n/a | 8.347592 / 1.645392 | `[0.713581, 0.658056, 0.630054]` | `[0.698175, 0.704559, 0.628021]` | 0.658056 / 0.713581 | 0.698175 / 0.704559 | 1.061000 | **PASS** |
| `s01-009` | indexed (unverified) | `{"coll":"docs","filter":{"_id":"u0000002"},"op":"find_one"}` | `{"coll":"docs","filter":{"_id":"u0000002"},"op":"find_one"}` | `8611836a3338baf07688c7ed6a2fc09b772ccf94a5d0bc30e42ff7547ca1bd5f` / `8611836a3338baf07688c7ed6a2fc09b772ccf94a5d0bc30e42ff7547ca1bd5f` (match) | `null` | n/a | n/a | 2.249521 / 2.089860 | `[0.796446, 0.740093, 0.723247]` | `[0.793437, 0.737853, 0.736854]` | 0.740093 / 0.796446 | 0.737853 / 0.793437 | 0.997000 | **PASS** |
| `s02-001` | indexed | `{"coll":"docs","op":"lookup","values":["u0000002"]}` | `{"coll":"docs","op":"lookup","values":["u0000002"]}` | `20b26749a2efd139336b530b9eb9e288414edaff5c5c66e63ca18d1a6b449d14` / `20b26749a2efd139336b530b9eb9e288414edaff5c5c66e63ca18d1a6b449d14` (match) | `{"fields":["_id"],"include":[],"name":"_id_","primary":true,"unique":true}` | lookup | 1 | 2.714308 / 0.800830 | `[0.84599, 0.717458, 0.811774]` | `[0.688331, 0.652537, 0.644018]` | 0.811774 / 0.845990 | 0.652537 / 0.688331 | 0.804000 | **PASS** |
| `s02-002` | indexed (unverified) | `{"coll":"docs","op":"explain_lookup","values":["u0000002"]}` | `{"coll":"docs","op":"explain_lookup","values":["u0000002"]}` | `8d433b2b598751c6099a46e06ba285abddc1b66222f79c1b87aa13d9faf22d82` / `8d433b2b598751c6099a46e06ba285abddc1b66222f79c1b87aa13d9faf22d82` (match) | `null` | n/a | n/a | 0.799885 / 0.716487 | `[0.78453, 0.761558, 0.690971]` | `[0.67696, 0.685109, 0.856193]` | 0.761558 / 0.784530 | 0.685109 / 0.856193 | 0.900000 | **PASS** |
| `s02-004` | indexed | `{"coll":"docs","filter":{"_id":"u0000002"},"limit":1,"op":"find"}` | `{"coll":"docs","filter":{"_id":"u0000002"},"limit":1,"op":"find"}` | `7b2670e249387a2a209b70131d9a3b91eb09dc5c578d925c1ea6043737b120df` / `7b2670e249387a2a209b70131d9a3b91eb09dc5c578d925c1ea6043737b120df` (match) | `{"fields":["_id"],"primary":true}` | shard-lookup | 1 | 0.814132 / 0.877640 | `[0.775394, 0.758439, 0.722232]` | `[0.757307, 0.735643, 0.734033]` | 0.758439 / 0.775394 | 0.735643 / 0.757307 | 0.970000 | **PASS** |
| `s02-006` | indexed | `{"coll":"docs","filter":{"_id":"u0000002"},"limit":1,"op":"find","skip":0}` | `{"coll":"docs","filter":{"_id":"u0000002"},"limit":1,"op":"find","skip":0}` | `0164dcafb4766e89e85bf2f569c6f14108a9f17d2b67684d9874860375874121` / `0164dcafb4766e89e85bf2f569c6f14108a9f17d2b67684d9874860375874121` (match) | `{"fields":["_id"],"primary":true}` | shard-lookup | 1 | 0.764153 / 0.787470 | `[0.719861, 0.761708, 0.736988]` | `[0.732452, 0.762718, 0.713516]` | 0.736988 / 0.761708 | 0.732452 / 0.762718 | 0.994000 | **PASS** |
| `s02-007` | indexed | `{"coll":"docs","filter":{"_id":"u0000002"},"limit":0,"op":"find"}` | `{"coll":"docs","filter":{"_id":"u0000002"},"limit":0,"op":"find"}` | `09fcc5457a2b7d006c462ba69d1f1cf1e2c2ac8503a486e92371bd21c39981b3` / `09fcc5457a2b7d006c462ba69d1f1cf1e2c2ac8503a486e92371bd21c39981b3` (match) | `{"fields":["_id"],"primary":true}` | shard-lookup | 1 | 0.788428 / 0.800604 | `[0.737156, 0.724967, 0.711054]` | `[0.745728, 1.087317, 0.739935]` | 0.724967 / 0.737156 | 0.745728 / 1.087317 | 1.029000 | **PASS** |
| `s03-001` | indexed | `{"coll":"docs","op":"aggregate","pipeline":[{"$match":{"_id":"u0000002"}},{"$group":{"_id":"$status","n":{"$sum":1}}}]}` | `{"coll":"docs","op":"aggregate","pipeline":[{"$match":{"_id":"u0000002"}},{"$group":{"_id":"$status","n":{"$sum":1}}}]}` | `a012d5981557ed760b7f8378a9ebc7b51c7145c135fff3fc7637d7bd46000298` / `a012d5981557ed760b7f8378a9ebc7b51c7145c135fff3fc7637d7bd46000298` (match) | `{"fields":["_id"],"primary":true}` | shard-lookup | 1 | 162.067258 / 716034.963961 | `[2.459717, 2.36302, 2.234547]` | `[12.379506, 2.552752, 2.206595]` | 2.363020 / 2.459717 | 2.552752 / 12.379506 | 1.080000 | **PASS** |
| `s04-001` | scan | `{"coll":"contract-gap","fields":["n"],"op":"create_index"}` | `{"coll":"contract-gap","fields":["n"],"op":"create_index"}` | `f8fee7a95933305c132cf2d51f7e76aa00ce73518ca571dea9d076f5000d1f4e` / `f8fee7a95933305c132cf2d51f7e76aa00ce73518ca571dea9d076f5000d1f4e` (match) | `null` | n/a | n/a | 28.063409 / 20.580079 | `[2.09575, 1.789111, 2.225247]` | `[2.294167, 2.006309, 2.039553]` | 2.095750 / 2.225247 | 2.039553 / 2.294167 | 0.973000 | **PASS** |
| `s04-002` | scan | `{"coll":"contract-gap","indexes":[{"fields":["n"],"name":"cg_n"}],"op":"create_indexes"}` | `{"coll":"contract-gap","indexes":[{"fields":["n"],"name":"cg_n"}],"op":"create_indexes"}` | `c68f9ac42d502135491212c8cf44be5e0e63d036e44f792ab4f8774b36d91f3b` / `c68f9ac42d502135491212c8cf44be5e0e63d036e44f792ab4f8774b36d91f3b` (match) | `null` | n/a | n/a | 14.905009 / 15.388576 | `[1.885917, 1.724479, 2.378638]` | `[1.823802, 1.703446, 1.713893]` | 1.885917 / 2.378638 | 1.713893 / 1.823802 | 0.909000 | **PASS** |
| `s04-003` | scan | `{"coll":"contract-gap","field":"cg_n","op":"drop_index"}` | `{"coll":"contract-gap","field":"cg_n","op":"drop_index"}` | `30e8a2c976cb1b8da6524f7058ebb0c56834adc7de595f056d80321c04488c97` / `30e8a2c976cb1b8da6524f7058ebb0c56834adc7de595f056d80321c04488c97` (match) | `null` | n/a | n/a | 10.663824 / 10.439767 | `[1.0484, 0.877775, 0.743083]` | `[1.142106, 0.994848, 0.930662]` | 0.877775 / 1.048400 | 0.994848 / 1.142106 | 1.133000 | **PASS** |
| `s04-004` | scan | `{"coll":"docs","op":"list_indexes"}` | `{"coll":"docs","op":"list_indexes"}` | `c4de2fe34875e4bb3fcaa597490ed520f6efea1007f7ba7d7f2c94e594c54054` / `c4de2fe34875e4bb3fcaa597490ed520f6efea1007f7ba7d7f2c94e594c54054` (match) | `null` | n/a | n/a | 9.157273 / 3.769191 | `[0.879834, 0.719874, 0.715834]` | `[0.848096, 0.777144, 0.729333]` | 0.719874 / 0.879834 | 0.777144 / 0.848096 | 1.080000 | **PASS** |
| `s04-008` | scan | `{"coll":"docs","op":"index_status"}` | `{"coll":"docs","op":"index_status"}` | `218a212c8aec52a0e7b610a3a958c9b7a60c1dff58b008b98be74b5cb0b10298` / `218a212c8aec52a0e7b610a3a958c9b7a60c1dff58b008b98be74b5cb0b10298` (match) | `null` | n/a | n/a | 1.805108 / 1.279443 | `[1.195883, 1.389225, 1.315468]` | `[0.990009, 1.094856, 0.979833]` | 1.315468 / 1.389225 | 0.990009 / 1.094856 | 0.753000 | **PASS** |
| `s06-001` | scan | `{"coll":"docs","id":"u0000002","include_docs":true,"op":"history"}` | `{"coll":"docs","id":"u0000002","include_docs":true,"op":"history"}` | `4a132198d49755d8c014fac95d63e717b7ca59809abd8d78ee354584ae7c7397` / `4a132198d49755d8c014fac95d63e717b7ca59809abd8d78ee354584ae7c7397` (match) | `null` | n/a | n/a | 0.853385 / 0.810484 | `[0.680775, 0.651476, 0.819671]` | `[0.716126, 0.726114, 0.695729]` | 0.680775 / 0.819671 | 0.716126 / 0.726114 | 1.052000 | **PASS** |
| `s06-002` | scan | `{"coll":"docs","op":"get_collection_history"}` | `{"coll":"docs","op":"get_collection_history"}` | `d83216476a0eb88f489de64ed5a8ca43104b7acbc872660e4a86538fb289c8ff` / `d83216476a0eb88f489de64ed5a8ca43104b7acbc872660e4a86538fb289c8ff` (match) | `null` | n/a | n/a | 0.733675 / 0.727576 | `[0.648205, 0.664438, 0.662962]` | `[0.667569, 0.663055, 0.655339]` | 0.662962 / 0.664438 | 0.663055 / 0.667569 | 1.000000 | **PASS** |
| `s06-003` | scan | `{"coll":"contract-gap","max_versions":5,"op":"set_collection_history"}` | `{"coll":"contract-gap","max_versions":5,"op":"set_collection_history"}` | `fae72eda8a9d41664c4687ecc2c2c1b9c90cb6ad7100f456eea2181a99c81b2d` / `fae72eda8a9d41664c4687ecc2c2c1b9c90cb6ad7100f456eea2181a99c81b2d` (match) | `null` | n/a | n/a | 12.368795 / 10.851691 | `[2.983475, 3.093813, 2.870171]` | `[2.906315, 2.954191, 2.916181]` | 2.983475 / 3.093813 | 2.916181 / 2.954191 | 0.977000 | **PASS** |
| `s06-004` | scan | `{"coll":"docs","op":"get_collection_history"}` | `{"coll":"docs","op":"get_collection_history"}` | `d83216476a0eb88f489de64ed5a8ca43104b7acbc872660e4a86538fb289c8ff` / `d83216476a0eb88f489de64ed5a8ca43104b7acbc872660e4a86538fb289c8ff` (match) | `null` | n/a | n/a | 0.768342 / 0.841810 | `[0.795917, 0.718004, 0.707492]` | `[0.808481, 0.672351, 0.67091]` | 0.718004 / 0.795917 | 0.672351 / 0.808481 | 0.936000 | **PASS** |
| `s07-001` | scan | `{"coll":"contract-gap","op":"get_collection_timeseries"}` | `{"coll":"contract-gap","op":"get_collection_timeseries"}` | `76826a665b760a6ef4495f532c28835ebce295d384a081a281c16c6cd6ff8002` / `76826a665b760a6ef4495f532c28835ebce295d384a081a281c16c6cd6ff8002` (match) | `null` | n/a | n/a | 1.235643 / 1.314775 | `[0.690142, 0.677813, 0.665953]` | `[0.769797, 0.787002, 0.698881]` | 0.677813 / 0.690142 | 0.769797 / 0.787002 | 1.136000 | **PASS** |
| `s07-002` | scan | `{"coll":"docs","op":"get_collection_columnar"}` | `{"coll":"docs","op":"get_collection_columnar"}` | `4e878039cf6801ab3b7d2b35433bfefa0a982ab88b211b59d1cba67a8c9b58bd` / `4e878039cf6801ab3b7d2b35433bfefa0a982ab88b211b59d1cba67a8c9b58bd` (match) | `null` | n/a | n/a | 1.114175 / 7.770211 | `[0.786664, 0.742188, 0.78751]` | `[0.920501, 0.79201, 0.874283]` | 0.786664 / 0.787510 | 0.874283 / 0.920501 | 1.111000 | **PASS** |
| `s07-003` | scan | `{"coll":"contract-gap","op":"set_collection_columnar","settings":{"bucketMaxBytes":65536,"bucketMaxDocs":64}}` | `{"coll":"contract-gap","op":"set_collection_columnar","settings":{"bucketMaxBytes":65536,"bucketMaxDocs":64}}` | `d669beb31fb1efb93263f6933499e3318de4b1e91ce7f9adf2c9b3338fd9c086` / `d669beb31fb1efb93263f6933499e3318de4b1e91ce7f9adf2c9b3338fd9c086` (match) | `null` | n/a | n/a | 12.032929 / 11.165360 | `[3.1403, 2.860724, 2.898129]` | `[3.009011, 2.860899, 2.919538]` | 2.898129 / 3.140300 | 2.919538 / 3.009011 | 1.007000 | **PASS** |
| `s07-004` | scan | `{"coll":"contract-gap","op":"set_collection_timeseries","settings":{"timeField":"ts"}}` | `{"coll":"contract-gap","op":"set_collection_timeseries","settings":{"timeField":"ts"}}` | `54eebcf56ff50e9998d7991d488911aed4604c397e8ee1768fb09bbd94862863` / `54eebcf56ff50e9998d7991d488911aed4604c397e8ee1768fb09bbd94862863` (match) | `null` | n/a | n/a | 2.926967 / 2.920738 | `[2.812435, 3.20009, 3.133948]` | `[2.83565, 2.770447, 2.986932]` | 3.133948 / 3.200090 | 2.835650 / 2.986932 | 0.905000 | **PASS** |
| `s07-005` | scan | `{"coll":"contract-gap","op":"set_collection_ttl","ttl_seconds":3600}` | `{"coll":"contract-gap","op":"set_collection_ttl","ttl_seconds":3600}` | `f6f9e6f155c140152d2813a344540d4a004ddd10506a3e022f373d2e692452ac` / `f6f9e6f155c140152d2813a344540d4a004ddd10506a3e022f373d2e692452ac` (match) | `null` | n/a | n/a | 16.984901 / 11.288094 | `[2.806529, 2.76701, 2.908553]` | `[2.75657, 2.872631, 3.030233]` | 2.806529 / 2.908553 | 2.872631 / 3.030233 | 1.024000 | **PASS** |
| `s07-006` | scan | `{"coll":"contract-gap","field":"n","op":"set_collection_ttl_after","ttl_seconds":3600}` | `{"coll":"contract-gap","field":"n","op":"set_collection_ttl_after","ttl_seconds":3600}` | `f0df9ece8d420d65c1403fa1bb248da68dbfe35823ea945f92808212cba81aea` / `f0df9ece8d420d65c1403fa1bb248da68dbfe35823ea945f92808212cba81aea` (match) | `null` | n/a | n/a | 11.892598 / 11.482759 | `[2.927709, 2.756551, 2.964083]` | `[3.091512, 2.831797, 3.04958]` | 2.927709 / 2.964083 | 3.049580 / 3.091512 | 1.042000 | **PASS** |
| `s07-007` | scan | `{"before":0,"coll":"contract-gap","op":"retain_timeseries"}` | `{"before":0,"coll":"contract-gap","op":"retain_timeseries"}` | `f567f457cbd1bd201d023e5fa9a1b434a7f0ba5f165db01f8203c68d8e4a50c4` / `f567f457cbd1bd201d023e5fa9a1b434a7f0ba5f165db01f8203c68d8e4a50c4` (match) | `null` | n/a | n/a | 2.024886 / 1.751882 | `[1.719421, 1.638326, 1.715692]` | `[1.705054, 1.77072, 1.711068]` | 1.715692 / 1.719421 | 1.711068 / 1.770720 | 0.997000 | **PASS** |
| `s07-008` | scan | `{"coll":"contract-gap","field":"n","op":"backfill_collection_ttl","ttl_seconds":3600}` | `{"coll":"contract-gap","field":"n","op":"backfill_collection_ttl","ttl_seconds":3600}` | `7c8f800ce1cf5b69f8009bae558aacf0a8bd9b4b37ed32bcb1d711255a7398db` / `7c8f800ce1cf5b69f8009bae558aacf0a8bd9b4b37ed32bcb1d711255a7398db` (match) | `null` | n/a | n/a | 2.659291 / 2.511491 | `[2.423463, 2.716737, 2.144393]` | `[2.514505, 2.319086, 2.232455]` | 2.423463 / 2.716737 | 2.319086 / 2.514505 | 0.957000 | **PASS** |
| `s07-009` | scan | `{"coll":"contract-gap","op":"get_collection_ttl"}` | `{"coll":"contract-gap","op":"get_collection_ttl"}` | `b4cfc2931979fb2fb77998d0a90f7612b22b6dfd7751ce24dcddbe5d62ba3d3f` / `b4cfc2931979fb2fb77998d0a90f7612b22b6dfd7751ce24dcddbe5d62ba3d3f` (match) | `null` | n/a | n/a | 0.790890 / 0.716269 | `[0.755571, 0.80337, 0.707489]` | `[0.643207, 0.667949, 0.674156]` | 0.755571 / 0.803370 | 0.667949 / 0.674156 | 0.884000 | **PASS** |
| `s07-012` | scan | `{"coll":"docs","op":"get_collection_metrics"}` | `{"coll":"docs","op":"get_collection_metrics"}` | `00bfc5b13809d3235f1e5723009e1e85d82610f8683ce6ab441e744c07bfada0` / `00bfc5b13809d3235f1e5723009e1e85d82610f8683ce6ab441e744c07bfada0` (match) | `null` | n/a | n/a | 2.444419 / 1.102475 | `[1.165242, 0.937231, 0.915785]` | `[0.762013, 1.302496, 0.701409]` | 0.937231 / 1.165242 | 0.762013 / 1.302496 | 0.813000 | **PASS** |
| `s10-001` | scan | `{"op":"list_collections"}` | `{"op":"list_collections"}` | `aa7dfabc24ea0ade92e12be5d0e2bb94b1c358ff840783dbf70450014bf416a5` / `aa7dfabc24ea0ade92e12be5d0e2bb94b1c358ff840783dbf70450014bf416a5` (match) | `null` | n/a | n/a | 1.648248 / 1.637437 | `[1.349081, 1.286621, 1.277641]` | `[1.42951, 1.386571, 1.491408]` | 1.286621 / 1.349081 | 1.429510 / 1.491408 | 1.111000 | **PASS** |
| `s10-005` | scan | `{"coll":"contract-tmp-v2","op":"create_collection","profile":"columnar","sharded":{"shard_key":"suffix","shards":3}}` | `{"coll":"contract-tmp-v2","op":"create_collection","profile":"columnar","sharded":{"shard_key":"suffix","shards":3}}` | `77f6213de882a850f154889704aa0c28278ca286f34517e6b5b61f1dec62b72d` / `77f6213de882a850f154889704aa0c28278ca286f34517e6b5b61f1dec62b72d` (match) | `null` | n/a | n/a | 11.562154 / 11.234372 | `[4.547586, 4.317855, 4.300345]` | `[4.602996, 4.196273, 4.441603]` | 4.317855 / 4.547586 | 4.441603 / 4.602996 | 1.029000 | **PASS** |
| `s10-006` | scan | `{"coll":"contract-tmp-v2","op":"drop_collection"}` | `{"coll":"contract-tmp-v2","op":"drop_collection"}` | `ee5e72589da82054cbdedda9e50353a3be86926d263ec6084a23bed2e32f38a5` / `ee5e72589da82054cbdedda9e50353a3be86926d263ec6084a23bed2e32f38a5` (match) | `null` | n/a | n/a | 2.043174 / 1.993496 | `[1.427474, 0.93441, 0.912641]` | `[1.355146, 0.900071, 0.886186]` | 0.934410 / 1.427474 | 0.900071 / 1.355146 | 0.963000 | **PASS** |

## All 257 rows: status and named reason

| id | status | lane | reason |
|---|---|---|---|
| `gate-001` | not_measured_reason | declined | replication/threshold gate row; it is a pass/fail gate, not a 1M/100M operation |
| `gate-002` | not_measured_reason | declined | replication/threshold gate row; it is a pass/fail gate, not a 1M/100M operation |
| `gate-003` | not_measured_reason | declined | replication/threshold gate row; it is a pass/fail gate, not a 1M/100M operation |
| `gate-004` | not_measured_reason | declined | replication/threshold gate row; it is a pass/fail gate, not a 1M/100M operation |
| `gate-005` | not_measured_reason | declined | replication/threshold gate row; it is a pass/fail gate, not a 1M/100M operation |
| `s01-001` | measured | scan |  |
| `s01-002` | measured | scan |  |
| `s01-003` | measured | scan |  |
| `s01-004` | measured | indexed |  |
| `s01-005` | measured | scan |  |
| `s01-006` | measured | scan |  |
| `s01-007` | measured | scan |  |
| `s01-008` | measured | scan |  |
| `s01-009` | measured | indexed (unverified) | explain did not prove index use and documents_examined; kept out of the verified lane-1 gate |
| `s01-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s02-001` | measured | indexed |  |
| `s02-002` | measured | indexed (unverified) | explain did not prove index use and documents_examined; kept out of the verified lane-1 gate |
| `s02-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s02-004` | measured | indexed |  |
| `s02-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s02-006` | measured | indexed |  |
| `s02-007` | measured | indexed |  |
| `s02-008` | not_compared | declined | expected_error / unsupported-by-design backlog; no performance ratio |
| `s03-001` | measured | indexed |  |
| `s03-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s03-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s03-004` | not_compared | declined | expected_error / unsupported-by-design backlog; no performance ratio |
| `s03-005` | not_compared | declined | expected_error / unsupported-by-design backlog; no performance ratio |
| `s04-001` | measured | scan |  |
| `s04-002` | measured | scan |  |
| `s04-003` | measured | scan |  |
| `s04-004` | measured | scan |  |
| `s04-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-006` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-008` | measured | scan |  |
| `s04-009` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-011` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-012` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-013` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-014` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-015` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-016` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-017` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-018` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-019` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-020` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s04-021` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-001` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-004` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-006` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-008` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-009` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-011` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-012` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-013` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-014` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-015` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-016` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-017` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-018` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s05-019` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s06-001` | measured | scan |  |
| `s06-002` | measured | scan |  |
| `s06-003` | measured | scan |  |
| `s06-004` | measured | scan |  |
| `s06-005` | not_compared | declined | expected_error / unsupported-by-design backlog; no performance ratio |
| `s07-001` | measured | scan |  |
| `s07-002` | measured | scan |  |
| `s07-003` | measured | scan |  |
| `s07-004` | measured | scan |  |
| `s07-005` | measured | scan |  |
| `s07-006` | measured | scan |  |
| `s07-007` | measured | scan |  |
| `s07-008` | measured | scan |  |
| `s07-009` | measured | scan |  |
| `s07-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s07-011` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s07-012` | measured | scan |  |
| `s08-001` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-004` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-006` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-008` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-009` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-011` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-012` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-013` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-014` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-015` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s08-016` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-001` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-004` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-006` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-008` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-009` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s09-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-001` | measured | scan |  |
| `s10-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-004` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-005` | measured | scan |  |
| `s10-006` | measured | scan |  |
| `s10-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-008` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-009` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-011` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s10-012` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-001` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-004` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-006` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-008` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-009` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-011` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-012` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-013` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s11-014` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-001` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-004` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-006` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-008` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-009` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-010` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-011` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s12-012` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-001` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-002` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-003` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-004` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-005` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-006` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-007` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-008` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `s13-009` | not_compared | declined | expected_error / unsupported-by-design backlog; no performance ratio |
| `s14-001` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-002` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-003` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-004` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-005` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-006` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-007` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-008` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-009` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-010` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-011` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-012` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-013` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-014` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-015` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-016` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-017` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-018` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-019` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-020` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-021` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-022` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-023` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-024` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-025` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-026` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-027` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-028` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-029` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s14-030` | not_measured_reason | declined | GUI/desktop row; no daemon 1M/100M client operation is defined |
| `s15-001` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s15-002` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s15-003` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s15-004` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s15-005` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s15-006` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s15-007` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s15-008` | not_measured_reason | declined | whole benchmark-suite row; the individual operations have their own timing rows |
| `s16-001` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-002` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-003` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-004` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-005` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-006` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-007` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-008` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-009` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s16-010` | not_measured_reason | declined | shard test-suite row; the shard binary test is not a client operation timing |
| `s17-001` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-002` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-003` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-004` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-005` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-006` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-007` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-008` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-009` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-010` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-011` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-012` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `s17-013` | not_measured_reason | declined | performance suite row; it needs its own 1M/100M suite run, not a generic operation timing |
| `x-cli-backup` | not_measured_reason | declined | whole-system CLI row (backup/import/restore/compact); separate Tier C session required |
| `x-cli-compact` | not_measured_reason | declined | whole-system CLI row (backup/import/restore/compact); separate Tier C session required |
| `x-cli-import` | not_measured_reason | declined | whole-system CLI row (backup/import/restore/compact); separate Tier C session required |
| `x-cli-inspect` | not_measured_reason | declined | whole-system CLI row (backup/import/restore/compact); separate Tier C session required |
| `x-cli-restore` | not_measured_reason | declined | whole-system CLI row (backup/import/restore/compact); separate Tier C session required |
| `x-cli-verify` | not_measured_reason | declined | whole-system CLI row (backup/import/restore/compact); separate Tier C session required |
| `x-cypher-allshortestpaths` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-call` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-distinct` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-gds-connectedcomponents-stream` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-gds-degree-stream` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-gds-degreedistribution-stream` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-gds-kcore-stream` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-gds-labelpropagation-stream` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-gds-nodesimilarity-stream` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-gds-pagerank-stream` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-limit` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-match` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-optional-match` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-order-by` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-return` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-shortestpath` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-skip` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-unwind` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-where` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-cypher-with` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-sql-delete` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-sql-explain` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-sql-insert` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-sql-select` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-sql-update` | not_measured_reason | declined | no single 1M/100M client operation is defined for this matrix row |
| `x-vault-create-collection` | not_measured_reason | declined | vault profile is out of scope for the sharded path (T5); no sharded timing |
| `x-vault-delete` | not_measured_reason | declined | vault profile is out of scope for the sharded path (T5); no sharded timing |
| `x-vault-find` | not_measured_reason | declined | vault profile is out of scope for the sharded path (T5); no sharded timing |
| `x-vault-history` | not_measured_reason | declined | vault profile is out of scope for the sharded path (T5); no sharded timing |
| `x-vault-insert` | not_measured_reason | declined | vault profile is out of scope for the sharded path (T5); no sharded timing |
| `x-vault-ttl` | not_measured_reason | declined | vault profile is out of scope for the sharded path (T5); no sharded timing |
| `x-vault-update` | not_measured_reason | declined | vault profile is out of scope for the sharded path (T5); no sharded timing |

## Coverage of the previously missing rows and paired probe

- All 257 enumerated rows are present in the status table above; none is blank. The previously missing read/write set is therefore covered by either `measured`, `not_compared` or a named `not_measured_reason`; the report does not claim a measurement for rows that only have a reason.
- Paired-probe artifact: `data/coverage/contract-paired-probe.json`. It records the frozen-golden verification as **pass** with `drift=[]`; that capture is from golden daemon `73c0ab7b…`. The measurement daemon is `053ec7ca…`. No product code was changed by this measurement work, but a same-daemon golden rerun is not claimed.
- `SHA256SUMS` verifies after the contract artifacts are added.
