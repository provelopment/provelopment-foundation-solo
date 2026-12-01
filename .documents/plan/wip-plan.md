# Current run — validated concurrent Site address bindings

**Outcome:** Establish the versioned manifest-bound Site addressing foundation described in [site-addressing.md](../site-addressing.md), including safe canonical URL/IDNA validation and a global nonoverlapping binding index. This is the prerequisite to the complete route ledger, not an HTTP router.

**Start:** existing technical branch `solo-wo-118-avif-v4-r01` at `247ee47f3380a9a243eac1ca9b1386474cd463da`. Synchronize current main documentation; preserve accepted technical work.

Implement the new strict manifest address model and pure validated binding result using the existing parser, qualified EFS ownership and Unicode preflight wherever practical. Keep a single address authority; do not duplicate the parser or silently infer missing bindings. Preserve old fixture evidence and provide the explicit version transition/migration behavior in the contract. If staging is necessary, deliver the largest coherent verified boundary and identify what remains rather than claiming the entire outcome.

Choose the best vetted compatible URL/IDNA dependencies against the archived charter's exact technical selections; audit and pin them, update the lock and architecture allowlists where justified. If the old selection cannot satisfy the contract, report the actual discrepancy rather than silently weakening the contract. No new runtime framework, external provider, DNS operation or publication authority.

Prove the positive and refusal cases in the Site addressing contract, including IDNA conformance evidence appropriate to the selected profile, same-manifest binding, all-pairs/order-independent alias and prefix collision handling, and preservation of existing N134 behavior. Run the existing full two-host verification; use focused tests instead of additional redundant CI machinery.

Push verified technical work to the existing branch (unmerged). Replace the single execution report on main with exact revision, evidence, outcome and any remaining issues. No other report files.
