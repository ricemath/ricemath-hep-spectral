Read the plan and source rules before changes.
Fix the retained type errors in Python replay tests and the fixture generator.
Keep generated fixture values unchanged unless regeneration is needed.
Run focused checks and the declared project gate to prove the criteria.
Reproduced all five reported type errors. The fixture coverage test already passes. Added exception type assertions and made generator row arguments a covariant sequence; fixture data is unchanged.
