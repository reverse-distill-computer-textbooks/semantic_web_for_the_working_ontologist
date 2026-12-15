# Start here

A lighting inventory can say that a fixture is installed in a room. A vocabulary may also imply that the subject counts as equipment. Neither fact by itself guarantees the installation record is complete. Before building a semantic-web pipeline, decide which questions are about entailment and which are about the quality of a particular data snapshot.

[Chapter index](../CHAPTERS.md) · [First-edition contents](https://staff.um.edu.mt/alexiei.dingli/IntroductionToWS/Resources/SWWorkingOntologist.pdf#page=7) · [Cross-chapter review](review.md)

![A graph snapshot feeds separate entailment and validation operations](../diagrams/two-contracts.svg)

## Closure lab

Watch the interaction of subclass, subproperty, domain and range rules on a small graph. This restricted implementation is not full RDFS. [Python](../examples/python/closure.py) · [Rust](../examples/rust/closure.rs)

## Validation lab

Check record obligations against a supplied data snapshot. A completeness violation is not a new logical conclusion about the world. [Python](../examples/python/validation.py) · [Rust](../examples/rust/validation.rs)

[Run both labs](../labs/README.md), then compare [RDFS](06.md), [OWL restrictions](09.md), and [modeling choices](12.md). For standards beyond the book’s era, consult [RDF Schema 1.1](https://www.w3.org/TR/rdf-schema/), [OWL 2 Overview](https://www.w3.org/TR/owl2-overview/) and [SHACL](https://www.w3.org/TR/shacl/).
