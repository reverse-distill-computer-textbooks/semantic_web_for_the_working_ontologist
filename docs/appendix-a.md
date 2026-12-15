# Appendix. Modeling questions and answers

This independent quick reference follows the question order on printed pp. 313–315. The miniature examples and answers are new.

## 1. Translate a table into a graph

Give each equipment row a stable resource, assert its type, and use predicates for the fields. A repeated column value need not identify the row.

## 2. Express a class-level implication

Declare `Cutter ⊑ Machine`; every cutter is inferred to be a machine. The implication does not run in reverse.

## 3. Combine narrower predicates under one

Declare both `laserCuts` and `waterjetCuts` subproperties of `cuts`. A broad query then sees facts from both sources.

## 4. Treat two predicates as extensionally equal

Use property equivalence or mutual subproperty statements when every pair should transfer both ways. Do not infer identity of the IRIs from extension equality.

## 5. Gather records under a common type

Map each source's tool class below `Machine`. This unifies query results without identifying duplicate records as one individual.

## 6. Expose a specialized label to generic clients

Set `preferredDisplayName` below `rdfs:label` when every instance really is a label. Metadata such as “display language selector” would not be a label.

## 7. Select objects with a specified property value

Define `UrgentJob ≡ hasStatus value urgent` to classify known urgent jobs. For two required values combine two conditions.

## 8. Infer types from how a resource participates

The domain of `operates` can imply an Operator type for its subjects. Use an existential restriction when classification instead needs a known qualifying filler.

## 9. Align graph schemas with different edge directions

One catalog asserts `maintainedBy`, the other `maintains`. Inverse properties bridge directions, while subproperties bridge specialization.

## 10. Handle incompatible predicate interpretations

Do not declare a property equivalence if one source’s “owns” means holds legal title and the other's means physically stores. Introduce a weaker common relationship if useful.

## 11. Reach earlier or later generations

Keep direct `parentOf` separate from its transitive superproperty `ancestorOf`. Two direct edges imply one ancestor edge, not a new direct parent.

## 12. Read indirect dependencies in a workflow

Keep `directPrerequisite` below transitive `prerequisite`. A chain of setup steps implies reachability; a schedule still needs resource and duration constraints.

## 13. Combine descriptions of a single entity

Use equality only after confirming shared identity, or model a reliable object-valued identifier as inverse functional where appropriate. Equality propagates facts, including unwanted ones.

## 14. Describe permitted requirements

A universal restriction says every listed or unlisted prerequisite is of the permitted kind; it does not require one. Add an existential condition for required existence.

## 15. Capture necessary facts about a kind

State that every `StudioDevice` has only qualified custodians if that is an intended universal constraint. This alone does not identify or establish a custodian.

## 16. Classify records from one imported table

Use a value restriction to infer `OutOfServiceMachine` from an imported status. A blank cell need not classify the machine as in service.

## 17. Construct a type hierarchy

Place `PortableMeter` below `Meter` for reuse of all Meter memberships. Do not encode a part relationship as subclass.

## 18. Use subclass links to approximate set expressions

`Cutter ⊑ Tool` and `Drill ⊑ Tool` provide a common upper bound, not an exhaustive union. A common lower bound gives some intersection members, not necessarily all.

## 19. Use subproperties to approximate relationship sets

Two relations below a superproperty give a lower bound on that superproperty's pairs. A predicate below both can identify some shared pairs, without claiming the full intersection.

## 20. Understand several domains and ranges

Two domains on `services` require the subject to belong to both classes. To express an alternative, use a union rather than two domain axioms.

## 21. Choose the right kind of equivalence

Individual equality, class-extension equality, and property-extension equality concern distinct semantic categories. Matching printed labels does not establish any of them.

## 22. Filter records missing a stated field

Query for records having an explicit or inferable fitting edge under a declared dataset policy. Missing data does not establish negative existence in an open-world ontology.

## 23. Derive identity from functional constraints

If one object has two fillers for a functional property, the fillers are inferred equal; an inverse-functional property works on subjects with a shared filler.

## 24. Select individuals tied to one specific object

Define the class of items stored on Bay3 with an exact value restriction on `storedOn`; “some Bay” would accept other bays.

## 25. Compose the classes needed for group membership

Intersect `Technician` with those assigned to Crew7 to exclude visitors assigned to the same crew. Use union if either condition is sufficient.

## 26. Transfer a relationship via a defined class

Classify items using a specific bench as members of `Bench7Jobs`, then state that members are tracked by the Bench7 coordinator. This handles one named bench, not an arbitrary two-variable transfer.

## 27. Explicitly enumerate a closed class

Define `CalibrationState` with `oneOf` for the listed states. This closes the class extension, not all facts about any state.

## 28. Eliminate alternatives by identity and difference

If a state is one of two named choices and known different from the first, it is equal to the second. Without the negative identity fact the elimination is not licensed.

## 29. Count distinct individuals rather than names

Two fillers satisfy a minimum of two only if distinctness follows. A maximum of one may force equality where a database validator would flag duplicate records.

## 30. Diagnose an unsatisfiable class

A class defined under disjoint types can be forced empty without collapsing the whole ontology; explicitly asserting a member makes the combined theory inconsistent.
