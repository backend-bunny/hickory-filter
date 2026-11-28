# Tasks

## 1. Configuration

- [x] 1.1 Add `[[forward_zones]]` (`zone`, `upstreams`, `exclude`) to `Config` with `deny_unknown_fields`, allowed in both modes; validate the zone name (not the root), duplicates, at least one upstream and each `exclude` line; verify config unit tests for a valid entry in both modes and one error per rule, each naming the key
- [x] 1.2 Parse `exclude` lines with a matcher parser shared with rule lines; verify the existing rule tests pass unchanged

## 2. Routing

- [x] 2.1 Add one `ForwardZoneHandler` per zone to the catalog, built like the root forwarder, and a second catalog with only the root handler for excluded names; verify unit tests for most-specific-zone and exclusion routing
- [x] 2.2 Route in `FilterHandler` after the filter; verify an in-process forward-mode test (zone, excluded name, other name, blocked name in the zone) and a recursive-mode test against the fake hierarchy, which fails when the exclusion is removed

## 3. Chart and documentation

- [x] 3.1 Accept `config.forward_zones` in `values.schema.json` and add a golden case; verify `hack/chart-test.sh` passes with the existing goldens unchanged and the rendered configuration passes `--check`
- [x] 3.2 Document the keys in the README reference, a Forward zones section, the example configuration and the chart README; verify the README tests and the policy check pass

## Workflow follow-up

- Released through the release PR (a `feat` commit makes a minor release).
- Archive after the release, and check the main `dns-forwarding` and `helm-chart` specs.
