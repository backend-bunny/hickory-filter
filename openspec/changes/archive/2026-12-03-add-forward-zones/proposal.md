# Proposal

## Why

Every query the filter doesn't block goes to one place: the `upstreams`, or the root servers in recursive mode. A network whose own DNS server is the only one that knows a local zone (host names handed out with addresses, names of devices on the network) therefore can't use this server as its only resolver: in recursive mode, and with any public upstream, those names come back NXDOMAIN. Clients that list this server next to the local one fail at random, depending on which server they ask first. The usual answer in resolvers is conditional forwarding: names in a given zone go to a given resolver, everything else as before. Some names inside such a zone may still need the public answer, most commonly the `_acme-challenge` TXT records a certificate authority checks, which are published in public DNS and not on the local server.

## What Changes

- New `[[forward_zones]]` table, allowed in both modes: `zone`, `upstreams` (same resolver forms as the top-level key) and optional `exclude` lines.
- A name at or below a forward zone goes to that zone's resolvers. The most specific zone wins.
- A name that matches an `exclude` line of its zone (`domain`, `wildcard` or `regex`, as in rules but without an action) is resolved the default way.
- The filter runs first, as now: blocking and allow rules apply to forward-zone names unchanged, and the query log and metrics count them like other forwarded queries.
- Startup fails on an invalid zone name, the root as a zone, a zone listed twice, a zone without upstreams, or an invalid `exclude` line.
- The chart's values schema accepts `config.forward_zones`, and both READMEs and the example configuration document it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dns-forwarding`: queries in forward zones go to the zone's resolvers, in either mode.
- `helm-chart`: the schema accepts `config.forward_zones`.

## Impact

- Code: `src/config.rs` (the table and its validation), `src/rules.rs` (a matcher line parser shared with rule lines, and matching for short lists), `src/forward_zones.rs` (new), `src/forwarder.rs`, `src/filter_handler.rs`, `src/server.rs`.
- Tests: config validation, routing unit tests, an in-process forward-mode test and a recursive-mode test against the fake hierarchy; the README key checks.
- Chart: `values.schema.json`, the chart README, one golden case.
- Behaviour: none without `[[forward_zones]]`.
