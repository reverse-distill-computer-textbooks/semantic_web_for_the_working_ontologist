# Cross-chapter review

## Agree on identity before merging

Two publishers both use the local name `station7`. If their full IRIs differ, Turtle prefixes do not make the resources equal. Decide whether an identity statement is justified before merging facts about them; an identity assertion is stronger than a near-match.

## Tell an inference from an input error

Suppose `locatedIn` has range `Room`, and you assert `fixture1 locatedIn warehouse7`. An RDFS reasoner can infer that `warehouse7` is a `Room`. It does not reject the input just because the record lacked that type. A shape constraint could independently require that assertion in a declared validation view.

## Look for existence separately

A class whose fixtures have only LED bulbs can still contain a fixture with no bulbs. To require a bulb, add a qualified existential condition or equivalent positive minimum in the appropriate language. To require explicit stored evidence on a form, write a separate validation rule.

## Ask how a query sees the graph

A query over stored triples may return less than the same query over materialized entailments. Document the graph and entailment contract first, then compare performance under equivalent workloads. See [application design](04.md) and [inference](05.md).
