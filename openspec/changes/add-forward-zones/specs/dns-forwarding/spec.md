# Spec Delta

## ADDED Requirements

### Requirement: Forward zones
The configuration SHALL accept `[[forward_zones]]` entries in both modes, each with a `zone` and its `upstreams` (in the forms of the top-level `upstreams`). A query the filter doesn't block, for a name at or below a forward zone, SHALL go to that zone's resolvers. When several forward zones hold a name, the most specific SHALL decide.

#### Scenario: Name in a forward zone
- **GIVEN** a forward zone `home.example` with resolver `192.0.2.1`
- **WHEN** a client queries `nas.home.example`
- **THEN** the query goes to `192.0.2.1` and the client receives its answer

#### Scenario: Recursive mode
- **GIVEN** recursive mode and a forward zone `home.example`
- **WHEN** a client queries `nas.home.example`
- **THEN** the zone's resolvers answer and no root, TLD or authoritative server is asked for it

#### Scenario: Blocked name in a forward zone
- **GIVEN** a forward zone `home.example` and the rule `block domain ads.home.example`
- **WHEN** a client queries `ads.home.example`
- **THEN** it gets the blocked answer and the zone's resolvers aren't asked

### Requirement: Forward zone exclusions
A forward zone MAY list `exclude` lines (`domain`, `wildcard` or `regex`, as in rules but without an action). A name matching one of the lines of the most specific forward zone holding it SHALL be resolved as if no forward zone were configured.

#### Scenario: Excluded name
- **GIVEN** a forward zone `home.example` excluding `regex ^_acme-challenge\.`
- **WHEN** a client queries `_acme-challenge.nas.home.example`
- **THEN** it is resolved the default way (the upstreams, or from the root servers) and the zone's resolvers aren't asked

### Requirement: Forward zone validation
An invalid zone name, the root as a zone, a zone listed twice, a zone without upstreams and an invalid `exclude` line SHALL fail startup with an error naming the key.

#### Scenario: Root as a forward zone
- **WHEN** a forward zone is `.`
- **THEN** startup fails with an error naming `forward_zones.zone`
