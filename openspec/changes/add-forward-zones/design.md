# Design

## Context

See proposal.md. The server answers through hickory's `Catalog`, which holds zone handlers by zone name and picks the most specific zone holding the queried name. Today it holds one handler on the root: a `ForwardZoneHandler` for the upstreams, or a `RecursiveZoneHandler`. `FilterHandler` sits in front and answers blocked names itself.

## Goals / Non-Goals

**Goals:**
- Names in a configured zone go to that zone's resolvers, in both modes, with no change to filtering.
- Names a zone excludes are resolved exactly as if the zone weren't configured.

**Non-Goals:**
- Serving zones from local data (records in the configuration or a zone file).
- Per-zone filtering, per-zone cache sizes or per-zone metrics labels.
- DNSSEC validation of forwarded zone answers in recursive mode.

## Decisions

### D1. One `ForwardZoneHandler` per zone in the existing catalog
Each zone gets a `ForwardZoneHandler` with the zone as its origin, built like the root forwarder (same timeout, attempts, cache size, never the hosts file), and is added to the catalog next to the root handler.
- *Why:* the catalog's longest-match lookup is exactly the routing needed, through the library's public API, and the forwarder already handles both resolver forms.
- *Alternative:* route in `FilterHandler` to separately held handlers. Duplicates what the catalog does.

### D2. Exclusions through a second catalog with the same root handler
A name that matches its zone's `exclude` lines is handed to a second `Catalog` holding only the root handler, the same `Arc`, so the cache, the recursion state and the metrics are shared. "Its zone" is the most specific forward zone holding the name; an excluded name goes to the root handler even when a wider forward zone also holds it.
- *Why:* the catalog can't express "this zone, except these names", and a zone per excluded name doesn't work for patterns such as `_acme-challenge.<any host>.<zone>`.
- *Alternative:* fall back to the next wider forward zone. More rules for a case no one has asked for; the simple rule is "excluded means default".

### D3. `exclude` lines reuse the rule matcher syntax
`domain x`, `wildcard *.x` and `regex <pattern>`, parsed by the same code as rule lines (without the action), and matched against the lower-case name without the trailing dot. Lists are expected to be short, so they're matched directly rather than built into an index.

### D4. Filtering stays in front
`FilterHandler` decides first, so blocked names in a forward zone are blocked and never reach its resolvers; the outcome labels (`allowed`, `passed`, `upstream_error`) and the query log are unchanged.

## Risks / Trade-offs

- [Recursive mode doesn't validate forwarded answers] → documented; forwarding a zone means trusting its resolvers, which is the point of a local zone.
- [A zone's resolvers are down] → its names get SERVFAIL after the usual timeout, like the upstreams; nothing falls back to the default resolution, so a private name never leaks to public resolvers.
