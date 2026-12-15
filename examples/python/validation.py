import sys

def failures(rows):
    """Policy: every catalogued item needs exactly one distinct recorded shelf."""
    items = {s for s,p,o in rows if p == "type" and o == "Item"}
    return sorted(s for s in items if len({o for x,p,o in rows if x == s and p == "shelf"}) != 1)

ROWS = [("kit","type","Item"),("kit","shelf","A"),("kit","shelf","A"),("meter","type","Item")]
if __name__ == "__main__":
    if "--test" in sys.argv:
        for item in [False,True]:
            for a in range(3):
                for b in range(3):
                    rows = ([("kit","type","Item")] if item else []) + [("kit","shelf","A")]*a + [("kit","shelf","B")]*b
                    assert bool(failures(rows)) == (item and ((a==0)==(b==0)))
        print("18 catalog snapshots verified")
    else:
        print("invalid:", *failures(ROWS))
