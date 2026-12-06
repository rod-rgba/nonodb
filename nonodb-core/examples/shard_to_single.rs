//! Copy one logical sharded collection into a single columnar collection.
//!
//! Usage: shard_to_single <sharded-root> <sharded-name> <single-root> [batch]
//!
//! This is a data-conversion helper for benchmarks that need the identical
//! document set in both layouts. It streams from the source, so the 1M/100M
//! datasets are never held in memory.

use nonodb_core::shard::ShardedCollection;
use nonodb_core::{FindQuery, Store};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let source_root = args
        .get(1)
        .ok_or("usage: <sharded-root> <name> <single-root> [batch]")?;
    let name = args.get(2).ok_or("missing sharded collection name")?;
    let target_root = args.get(3).ok_or("missing single root")?;
    let batch: usize = args
        .get(4)
        .and_then(|value| value.parse().ok())
        .unwrap_or(1_000);

    let source = ShardedCollection::open(source_root, name)?;
    let target = Store::open_with_map_size(target_root, source.catalog().map_size)?;
    if target
        .collections()?
        .iter()
        .any(|existing| existing == name)
    {
        return Err(format!("target collection {name} already exists").into());
    }
    target.create_columnar_collection(name, &source.catalog().settings)?;
    let mut rows = Vec::with_capacity(batch);
    let mut written = 0usize;
    let mut flush = |rows: &mut Vec<serde_json::Value>| -> nonodb_core::Result<()> {
        let count = rows.len();
        let mut wtxn = target.write_txn()?;
        let collection = target.collection_in(&mut wtxn, name)?;
        collection.insert_many_txn(&mut wtxn, rows)?;
        wtxn.commit()?;
        written += count;
        rows.clear();
        Ok(())
    };
    source.find_stream(&FindQuery::default(), |document| {
        rows.push(document);
        if rows.len() >= batch {
            flush(&mut rows)?;
        }
        Ok(())
    })?;
    if !rows.is_empty() {
        flush(&mut rows)?;
    }
    println!("copied {written} documents into {target_root}/{name}");
    Ok(())
}
