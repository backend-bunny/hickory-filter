# Spec Delta

## ADDED Requirements

### Requirement: Forward zones in the configuration values
The chart's values schema SHALL accept `config.forward_zones`, a list of objects with a required `zone`, required non-empty `upstreams` and optional `exclude`, and SHALL reject other keys in those objects. The chart SHALL render the list into the configuration file unchanged.

#### Scenario: Forward zone rendered
- **GIVEN** `config.forward_zones` with one zone, its upstreams and an exclusion
- **WHEN** the chart is rendered
- **THEN** the configuration file has a matching `[[forward_zones]]` entry
