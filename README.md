# Rust Graph Forge

A directed graph implementation in Rust. This was a homework assignment focused on ownership, borrowing, and working with structs.

The graph stores nodes in a `HashMap`. Each node has a string value and a vector of outgoing neighbors. Nodes are accessed through a `NodeId`, so edges store IDs instead of references to other nodes.

## How it works

1. Adding a node assigns it a new ID and inserts it into the map.
2. Connecting two nodes adds the destination ID to the source's neighbors. Repeated connections do not add duplicate edges.
3. Removing a node also removes any edges pointing to it.
4. Values can be borrowed either immutably or mutably through `value` and `value_mut`.

The other methods check whether a node exists, list node IDs, return outgoing neighbors, and disconnect nodes. Methods that access a specific node panic if its ID is invalid. The order of `ids()` is not guaranteed because the nodes are stored in a hash map.

## Example

```rust
use rust_graph_forge::Graph;

let mut graph = Graph::new();
let a = graph.add("A".to_string());
let b = graph.add("B".to_string());

graph.connect(a, b);
assert_eq!(graph.neighbors(a), vec![b]);

graph.value_mut(b).push_str(" updated");
assert_eq!(graph.value(b), "B updated");

graph.remove(b);
assert!(graph.neighbors(a).is_empty());
```

## Build

With a Rust toolchain that supports edition 2024:

```sh
cargo check
cargo test --doc
```

`graph.rs` is the original submitted source. The Cargo manifest was added to make it usable as a library. The submission did not include a test suite.
