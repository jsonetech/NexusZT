# Diagrams (Graphviz)

This section contains the architecture diagrams rendered from Graphviz DOT source files.

## Diagrams

| Diagram | Description | DOT Source |
|---------|-------------|------------|
| [Workspace Architecture](./diagrams/workspace-architecture.md) | Invariant/mechanism layers, binaries, custody K2 | `docs/diagrams/workspace-architecture.dot` |
| [Receipt Evidence Chain](./diagrams/receipt-evidence-chain.md) | Hash-chained receipts, SessionClose + external anchor | `docs/diagrams/receipt-evidence-chain.dot` |
| [Tiers Model](./tiers-model.md) | E/I/A/K 0-3 model with probe()/declared() rule | `docs/diagrams/tiers-model.dot` |
| [Fencing & Lease](./diagrams/fencing-lease.md) | Ghost-writer threat, lease + fencing (G5) | `docs/diagrams/fencing-lease.dot` |
| [Packaging Split](./diagrams/packaging-split.md) | nexus-gateway vs nexus-sentinel, P2-09 gate | `docs/diagrams/packaging-split.dot` |

## Rendering

The DOT source files are in `docs/diagrams/`. Render them with Graphviz:

```bash
dot -Tpng docs/diagrams/workspace-architecture.dot -o workspace-architecture.png
dot -Tsvg docs/diagrams/receipt-evidence-chain.dot -o receipt-evidence-chain.svg
```

See [Graphviz DOT language](https://www.graphviz.org/doc/info/lang.html) for the full reference, including [subgraphs and clusters](https://www.graphviz.org/doc/info/lang.html#subgraphs-and-clusters).

## Gallery References

The diagrams follow patterns from the [Graphviz Gallery](https://graphviz.org/Gallery/):
* [Directed — profile](https://graphviz.org/Gallery/directed/profile.html)
* [Neato — softmaint](https://graphviz.org/Gallery/neato/softmaint.html)
* [Directed — bazel](https://graphviz.org/Gallery/directed/bazel.html)
* [Directed — cluster](https://graphviz.org/Gallery/directed/cluster.html)
* [Directed — datastruct](https://graphviz.org/Gallery/directed/datastruct.html)
