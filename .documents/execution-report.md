# Execution report

**Work item:** R110 — bounded well-known SID copying, corrected ACL fixture, inherit-only foreign refusal, different-identity catalogue replacement, measured acquisition, and a case-sensitive route that stores and reloads exactly.

```text
status=TWO_HOST_GREEN
start_revision=928a50b5035547c1358807643829451531452f1a (accepted, run 47986965227)
revision=a995b1f (solo-wo-118-avif-v4-r01)
hosted_green=47992010188 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
superseded_red=47990590587 (3c072a4: inherit-only fixture used a selector with no INHERIT_ONLY bit; corrected)
advisory=serde_json 1.0.157 preserved; cargo-deny gate unchanged
merge=false
```

## 1. Windows persistent-write safety

**Bounded well-known SID copying (production change).** `well_known_sid` now records the capacity of the buffer it allocates and, after `CreateWellKnownSid`, requires the returned size to be at least the documented 8-byte SID header and **at most that capacity**, before `Sid::copy_from` reads the SID's own header. An undersized buffer therefore yields no SID instead of a truncated one. Evidence: `r110_a_well_known_sid_is_copied_within_its_own_buffer` — Administrators copies within its buffer; an 8-byte request yields `None`.

**The R109 malformed-ACL fixture is corrected.** `synthetic_acl` returns `Vec<u32>`, so index 1 is bytes 4..8 (`AceCount`, `Sbz2`), while `AclSize` is the 16-bit field at byte **2**, the high half of index 0. `r109_an_acl_whose_declared_size_exceeds_the_descriptor_is_never_walked` now mutates `AclSize` explicitly, **asserts it reads back as `0x7fff`**, asserts `AceCount` is still 1, uses the buffer's **actual allocated extent**, and keeps an unmutated control still judged `Some(true)`.

**Actual inherit-only foreign-file refusal** (`r110_an_inherit_only_foreign_grant_is_refused_on_the_descendant_half`): an inherit-only write grant to Everyone is refused on the **descendant** half; the same ACE is ignored, not refused, on the object half; a direct foreign write grant is refused on the object half as the control. The first hosted attempt was red (`47990590587`): I had used `0x13`, which is `INHERITED_ACE | CONTAINER_INHERIT | OBJECT_INHERIT` and carries no `INHERIT_ONLY` bit. The selector is now `0x0b`, the same correction R104 records, and the comment says why.

Preserved unchanged: R109 ACL pre-access containment, owner/token containment, SID bounds, privileged exclusion, exclusive relative-handle confinement, scoped anchor `READ_CONTROL`.

## 2. Catalogue lifecycle, without another acquisition round

`r109_02` now replaces the catalogue with a **different physical object** — identical bytes written beside it and renamed over — so a same-byte replacement carries a new identity instead of an in-place rewrite. Exact causes and counters are unchanged (`catalogue-unavailable` on removal, catalogue refusal on changed content, two transfers, zero Platform source reads). Identity and change-stamp policy untouched.

`r108_04` no longer takes an extra live body observation: the acquisition is measured **through a counting Entity port**, requiring two complete passes with every locator read exactly once per pass.

## 3. Representation and media

`r110_01_a_sensitive_route_projects_stores_and_reloads_exactly` adds the case-sensitive lifecycle: the resolver names `https://example.org/en-001/Contact`, the artefact publishes exactly that spelling, stores it, and after **every authored source is deleted** the reloaded artefact publishes that one URL, no other case of the path, and the same payload references. Alias `Location` exactness (`r91_03`), required-representation refusal (`r72_01`), public/unlisted separation, sensitive-route exactness (`r91_02`) and media provenance (`r90_01`) remain accepted and unchanged.

## 4. Verification executed

Local: fmt clean; workspace `clippy -D warnings` 0; **Windows-target** `clippy -D warnings` 0; architecture fixtures **35**; `solo-application` platform suites 11 + 1; adapters lib **166** pass with only the five documented `snapshot_proofs` reflink cases failing here.

Hosted at `a995b1f`: **run `47992010188` — ubuntu success, windows-2025 success, avif-reference-oracle success.**

## 5. Explicit remaining limitations

1. **Windows:** secure created-file and descendant authority, safe refusal residue and scoped anchor `READ_CONTROL` are preserved but **not extended**; the inherit-only refusal is proved at the ACL layer that decides, not through a real filesystem ACE written by the test.
2. **Representation/media:** no new public/unlisted, alias-`Location` or media-provenance evidence; those remain the accepted earlier proofs. Post-reload body exclusion and independent media provenance were not re-derived.
3. Opening-side catalogue-unavailable counters and a dedicated closing **model mismatch** case remain unseparated.
4. Whole-path suites require the verified fixture filesystem and run hosted only.
5. Local-only limits unchanged: `snapshot_proofs` reflink cases and the hosted-only `cargo deny` gate.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `a995b1f` is verified, not accepted.
