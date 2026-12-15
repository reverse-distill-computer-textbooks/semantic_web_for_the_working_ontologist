import sys
def closure(facts, rules):
    result = set(facts)
    while True:
        delta = {b for a, b in rules if a in result} - result
        if not delta:
            return result
        result.update(delta)

# Ground a deliberately small ontology for a workshop inventory.
# 0: lends, 1: handles (subproperty), 2: subject Workshop (domain),
# 3: object Instrument (range), 4: object Asset (superclass).
RULES = [(0,1),(1,2),(1,3),(3,4)]

if __name__ == "__main__":
    if "--test" in sys.argv:
        for seed in range(32):
            facts = {i for i in range(5) if seed >> i & 1}
            models = [{i for i in range(5) if m >> i & 1} for m in range(32)]
            valid = [m for m in models if facts <= m and all(a not in m or b in m for a,b in RULES)]
            assert closure(facts,RULES) == set.intersection(*valid)
        print("32 seeds verified against model enumeration")
    else:
        print("derived:", *sorted(closure({0},RULES)))
