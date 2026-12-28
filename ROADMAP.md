# Tagmata roadmap

Tagmata is the name reserved on crates.io (0.0.0, no code) for what the Ant suite has in common. The order was census, then proposal, then code.

T1. Census. Done 2026-12-27 (pm-ants, nine Ants' tables).

T2. Proposal. Done 2026-12-27: product identity first, then the exit-code convention, then HTTP handlers.

T3. Product identity: `Identity`, `identity!` and `check::one_sentence`. Built, not yet published.

T4. Exit codes: `Exit`, `exit_codes!` and `check::exit_table`. Built, not yet published.

T5. HTTP about and health handlers: `http::about` and `http::health`. Built, not yet published.

T6. Adoption: offer each Ant's lane a small pull request, through pm-ants, once T3 and T4 are on crates.io. No Ant uses tagmata yet.

Next rows, from the census (pm-ants, 2026-12-28). None is built.

T7. CLI help and version wiring: an Ant's `--help` about and `--version` come from its `Identity`. Four Ants have a command line; persistant parses its own.

T8. `--json`: one shape for machine-readable output, starting with `--version --json`. No Ant has a `--json` flag.

T9. MCP `serverInfo` helper: name and version from `Identity`, with no dependency on an MCP crate unless a feature asks for one. secretant sets none today.

T10. Error convention: what an Ant prints when it fails and which exit code goes with it. Every Ant has typed errors; three end some messages with advice.

Not first: logging, config loading.
