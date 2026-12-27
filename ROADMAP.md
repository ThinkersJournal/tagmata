# Tagmata roadmap

Tagmata is the name reserved on crates.io (0.0.0, no code) for what the Ant suite has in common. Nothing is built. The order is census, then proposal, then code.

T1. Census. Each Ant lists what it has today, by symbol or file:line and by the test that covers it, not by what its README says. Items: HEAD (CLI help, about, version and JSON output; HTTP about, version and health endpoints), MESOSOMA (CLI, HTTP and MCP wiring; error and exit-code conventions), METASOMA (config loading, logging, health, one source for the version and about text). One table per Ant: item, exists (yes, no, partly), symbol or file:line, test name or none. Open: ReleaseAnt's table was read at its `origin/main` 493b89b9 on 2026-12-27; the other Ants' tables are not in yet.

T2. Proposal. The common surface, written down and decided before any code. No code row starts before T2 is decided.
