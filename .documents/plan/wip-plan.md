# Current run — close two N135 regression defects

**Outcome:** Finish N135 acceptance by correcting the two remaining defects identified at MCA review. Preserve the shared v2 digest-bound snapshot, existing address validator, migration and all successful verification.

**Start:** technical branch `solo-wo-118-avif-v4-r01` at `108e2880a11698f3745420e2034d6a841cad18a7`. Synchronize the current main documentation.

1. In manifest_site_snapshot.rs, landing eligibility and per-Site route-literal counts currently match Site ID without Facet ID. Use fully qualified ownership consistently. Test identical Site and Page IDs under different Facets, including one public and one wholly unlisted landing candidate; the latter must refuse even when its sibling is public. Prove independent counts with unequal numbers of literals, and check the rest of the new integrated views for the same identity mistake.
2. In manifest_site_addressing.rs, is_ipv4_number excludes a bare 0x/0X whereas ipv4_number_value recognizes it as zero. Align classification with the WHATWG ends-in-a-number and IPv4 number rules, including bare hexadecimal prefixes in final components and normalization equivalents. Refuse ambiguous/noncanonical numeric hosts, preserve legitimate DNS and canonical IP literals. Prefer a shared classification implementation over duplicated inconsistent rules.

Add focused regression assertions to existing tests and run the existing two-host verification. No additional CI gate machinery, dependencies, route-ledger work or unrelated refactor required. Report any genuine blocker rather than guessing.

Push verified work to the existing technical branch, unmerged. Replace .documents/execution-report.md on main and return the exact revision and CI evidence.
