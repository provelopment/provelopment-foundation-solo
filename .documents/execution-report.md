# Execution report

**Work item:** R105 — restore canonical inventory roundtrip and verified identity; correct the ordering regression, restore both withdrawn identity validators, settle the Windows bounds and keep the advisory remediation.

```text
status=TWO_HOST_GREEN
start_revision=7665a4515f051e44aa6f6ba7ec765c10b66ffa57 (unaccepted)
ordering_fix=3e1cfc2
identity_and_windows=2fbc98e
branch_head=2fbc98e (solo-wo-118-avif-v4-r01)
hosted_run=47805830815 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
advisory=serde_json 1.0.157 (RUSTSEC-2026-0649 patch) preserved, cargo-deny gate unchanged
last_accepted_baseline=4175fda72a4e0e2bb36a9d066e3a119ce58b20a0 (R104, run 47654911476)
merge=false
```

## 1. The ordering regression, corrected (`3e1cfc2`)

R104's ordering rule was a **flat ranking**: Page five, record six. The canonical serializer interleaves — each Page is written, then **its own** records, then the next Page, and media last — so the second Page of any multi-Page artefact arrived as a "late line" and was refused. That is exactly the failure that refused six governed reloads.

The rule is now structural and matches the serializer:

- Pages repeat, and a Page may follow the previous Page's records; a Page may not appear before the header is complete, nor after media began.
- A record must belong to the Page **immediately** before it; a record naming an earlier Page is refused, as is any record after media.
- Media closes the inventory and may repeat.

Three tests pin it: a Page before the header is complete, a record naming an earlier Page, and a two-Page interleaved store that must reach the payload stage rather than the ordering refusal. The aggregate-bound fixture was reordered to a canonical body so its own bound stays the fact under test.

## 2. Both identity validators restored (`2fbc98e`)

Their withdrawal in R104 was a **misdiagnosis**: the governed failures were the ordering regression refusing the serializer's own output, not identity. Restored, unchanged in substance:

- **Catalogue pin** compared with `solo_application::APPROVED_PLATFORM_CATALOGUE_SHA256_V1` — the same authority `approved_platform_graphic_binding_v1` uses, so no second authority exists.
- **Content-key embedded digest equality**: the digest a record's key embeds must equal the digest that record declares.

Each has a discriminating test: `r105_a_catalogue_digest_outside_the_approved_one_is_refused` refuses a wrong catalogue while the approved pin assembles; `r105_a_key_that_embeds_another_digest_is_refused` refuses a key naming other bytes and, as the control, shows the honest key passing that rule and being refused later for the missing payload. Fixtures already carried the approved catalogue and per-payload keys.

## 3. Windows bounds and clippy (`2fbc98e`)

- ACL and entry alignment, the lower bound and the remaining extent from the ACE's own offset are decided **before** the typed `ACE_HEADER` is read; only then is any field trusted, and the declared size is bounded by that remaining extent.
- `% 4` comparisons became `is_multiple_of(4)`, so the **Windows-target clippy gate** passes: `cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings` exit 0.
- Preserved untouched: the `ACE_SID_OFFSET + 1` sub-authority count, aligned `u32` SID storage, `EqualSid` identity, no raw SID dumps, scoped `READ_CONTROL`, parent authority before a persistent create, the R98 policy, and the corrected synthetic selectors (`0x1b` carries `INHERIT_ONLY_ACE`, `0x73` does not).

## 4. Verification actually executed

Local, per increment: `cargo fmt --all --check`; workspace `clippy -D warnings` exit 0; Windows-target `clippy -D warnings` exit 0; Windows all-target `cargo check` clean; **53** artefact tests and **161** adapters lib tests pass. The only local failures are the five documented `snapshot_proofs` reflink cases, which need a reflink-capable filesystem and pass on the hosted runners.

Hosted, normal locked two-host verification at the pushed head `2fbc98e`: **run `47805830815` — `verify (ubuntu-24.04)=success`, `verify (windows-2025)=success`, `avif-reference-oracle=success`**, with the unchanged `cargo-deny` advisory gate included (and `serde_json` 1.0.157 still the locked patched release).

## 5. Not done in this run — explicit unmet criteria

1. **Canonical delivered extension/MIME narrowing** did not land. `extension_matches_mime_v1` still accepts every *accepted* extension of a format (e.g. `.jpg` and `.jpeg`) and rejects parameter tails only by exact-MIME equality. Narrowing it to one canonical delivered spelling needs the format's canonical extension exposed by the application layer rather than duplicated in the adapter; changing it blind would have risked fixture-wide churn and a red head.
2. **Content-acquisition residuals** (WIP line 10: confined authored content, Platform catalogue facts, candidate identity — root/fingerprint bindings, distinct body/graphic roots, catalogue replacement/removal, counters) did not advance. Nothing in this run touched acquisition, and no new transfer, provider, credential or allowance exists.
3. The **last accepted baseline is still `4175fda`**; `2fbc98e` is verified, not accepted.

## 6. Scope correction honoured

The unrelated tenth diagnostic acquisition preflight, cTrader/cBot/OAuth/tick-reference/allowance/callback-port/external-digest material is **outside Foundation Solo**: it was not executed and is not incorporated. The previous report's blocker text about it has been removed, which is the stale status block this replacement drops.

No merge, activation, publication, deployment, release, credential, provider contact or allowance change exists, and none was attempted.
