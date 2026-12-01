# Current run — complete Site address safety and v2 snapshot integration

**Outcome:** Close the remaining N135 acceptance issues before building the route ledger. The delivered v2 parser, IDNA pins, global binding collision index, migration proposal and hosted N135 evidence are retained; do not rewrite working functionality.

**Start:** technical branch `solo-wo-118-avif-v4-r01` at `92a58af1ed1af43af18d57b03d3ba535acd1769f`. Synchronize main documentation.

1. Close browser-origin ambiguity in the existing host validator. Refuse noncanonical numeric IPv4 interpretations (abbreviated, integer, octal, hexadecimal, invalid numeric endings and normalized IDNA equivalents) instead of treating them as independent DNS origins. Preserve canonical IPv4, IPv6, valid DNS and U-label/A-label behavior. Use a browser-compatible host parsing reference or vetted algorithm; demonstrate representative browser-equivalence/refusal cases, including legitimate nonnumeric DNS names. See [Site addressing contract](../site-addressing.md).
2. Integrate the v2 manifest with the existing visibility and Unicode route-literal preflights through one immutable parsed snapshot with exact source digest. Address validation, ownership, visibility and route literals must be derived from that same source; do not accept separately supplied unrelated indexes or equate Entity ID with revision identity. Preserve v1 evidence and explicit migration semantics. Test same-Entity different-manifest revisions, v2 Site isolation, malformed/unsafe claims, and rejection of mixed snapshots. No full route ledger, serving, canonical URL generation or publication yet.

Run focused positive/refusal tests and existing two-host verification, preserving N134/N135 and all security gates. Do not add redundant CI log-verifier machinery for routine regression tests. If any remaining technical constraint prevents a coherent result, report the concrete issue.

Push verified work to the existing technical branch, unmerged; replace .documents/execution-report.md on main and provide exact revisions and CI links.
