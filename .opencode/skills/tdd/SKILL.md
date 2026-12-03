---
name: tdd
description: Test-driven development in red-green slices at agreed seams. Use when building a feature or fixing a bug that has a test seam.
---

# TDD

Work in vertical slices: one failing test, the smallest code that passes it,
repeat.

## The loop

1. **Red.** Write one test for one behaviour at the seam named in the ticket or
   plan. Run it and confirm it fails for the right reason.
2. **Green.** Write only enough code to pass that test. No speculative
   features.
3. Repeat for the next behaviour.

Never write all the tests first and then all the code. Update existing tests
that the change legitimately breaks, and say so. Never weaken, skip or delete a
test to get green.

## What a good test is

- It checks behaviour through a public boundary and reads like a
  specification.
- It survives a refactor of internal details.
- Its expected value comes from an independent source, never recomputed the way
  the code computes it.

Mock only at system boundaries: network, clock, randomness and third-party
services. Prefer a real implementation or a small fake over a mock that records
calls.
