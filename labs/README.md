# Run the labs

From the repo root:

```sh
python3 examples/python/closure.py --test
rustc --edition=2021 -D warnings --test examples/rust/closure.rs -o /tmp/sw-closure-test
/tmp/sw-closure-test
rustc --edition=2021 -D warnings examples/rust/closure.rs -o /tmp/sw-closure
python3 examples/python/closure.py
/tmp/sw-closure
python3 examples/python/validation.py --test
rustc --edition=2021 -D warnings --test examples/rust/validation.rs -o /tmp/sw-validation-test
/tmp/sw-validation-test
rustc --edition=2021 -D warnings examples/rust/validation.rs -o /tmp/sw-validation
python3 examples/python/validation.py
/tmp/sw-validation
```

Both labs implement explicit, small contracts. They do not claim full RDF parsing, OWL reasoning or SHACL conformance.
