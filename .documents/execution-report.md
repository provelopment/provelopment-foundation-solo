# Execution report

**Work item:** R107 — Foundation content acquisition first: validated catalogue facts, retained body/graphic root, and the delivered extension taken from the one delivery authority.

```text
status=TWO_HOST_GREEN
start_revision=2ab4c51f8a4a1c56ac9e3843dd388bbe1b1ad0b4 (accepted, run 47813225502)
revision=1cb0fc6 (solo-wo-118-avif-v4-r01)
hosted_green=47824230113 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
advisory=serde_json 1.0.157 preserved; cargo-deny gate unchanged
merge=false
```

## 1. Transferred catalogue facts are validated, including the no-reference path

`transfer_catalogue_once_v1` previously accepted whatever facts a port reported. It now validates them: the reported length must be the length of the bytes that actually arrived, it must lie inside the catalogue bound the transfer asked for, and the object must be carried by at least one directory entry. Each refusal names its cause — `catalogue-facts-disagree: reported-length=… transferred=… bound=…`, `catalogue-has-no-directory-entry: links=…` — and the rule is applied unconditionally, so a candidate that declares no Platform reference is judged exactly as one that does: the catalogue is what proves the pin either way.

Evidence (`r107_transferred_catalogue_facts_are_validated`): honest facts accepted and carried through unchanged; short length, empty object, unlinked object and past-bound length each refused with their own cause. `r107_a_no_reference_candidate_still_transfers_and_validates_the_catalogue`: one catalogue transfer, **zero** Platform source reads, bytes preserved.

## 2. The settled body is bound to the retained root

`unify_candidate_over_ports_v1` agreed the Entity body root and the Entity graphic root **before** any transfer, then discarded that identity and re-read the live root after settling. It now retains the agreed root from the opening, binds the settled body to that retained value, and compares the closing evidence against it: a tree replaced during acquisition is refused as `entity-root-changed-during-acquisition: opened=… closing=…` instead of being bound to whichever object happens to be there. The pre-existing `root-disagreement` refusal for a body/graphic port disagreement is unchanged, so the distinct-root case is still refused before the acquisition opens, and the R57 two-pass mechanism is untouched — no extra live transfer was added, one comparison was.

## 3. Delivered extension from the one delivery authority

`GraphicImageFormatV3::canonical_extension` is now public and `delivered_extension_v1(mime)` derives the delivered spelling from that same enumeration and its canonical MIME authority — the authority that already covers PNG, JPEG, WebP, GIF, SVG and AVIF. The publication artefact's delivered-extension rule now reads only that: `.jpeg` (an authored source alternative) and a parameter tail such as `;charset=utf-8` are refused, while the delivered `svg` and `jpg` spellings are accepted because the authority covers them. **The narrower `GraphicImageFormatV1::canonical_extension` added in R106 is retired**, and authored source extension acceptance is untouched — it is judged where sources are read, not here.

Evidence (`r107_the_delivered_extension_comes_from_the_delivery_authority`): the six canonical pairs; `image/jpeg;charset=utf-8 → None`; `.jpeg` and parameter-tail keys refused with the key named; `.jpg` and `.svg` controls pass the extension rule and refuse only at the missing payload. The mixed SVG delivery is proven hosted by `r88_01` inside the green run above.

## 4. Windows owner containment

The owner SID is now proved to lie **inside** the self-relative descriptor — four-byte aligned, within the extent `GetSecurityDescriptorLength` reports, with its own length fitting — by the same bounded copy the ACL walk uses, before `EqualSid` is asked about it. An owner pointer outside the descriptor is a malformed read (`None`), never agreement. The extent is computed once and shared with `judge_aces_within`, keeping the R106 descriptor-extent rule and the R104/R106 SID bounds, `EqualSid` identity, privileged exclusion, Linux parent trust and exclusive relative handles unchanged.

## 5. Verification executed

Local: `cargo fmt --all --check` clean; workspace `clippy -D warnings` exit 0; **Windows-target** `clippy -D warnings` exit 0; architecture boundary fixtures **35** pass; **166** adapters lib tests pass with only the five documented `snapshot_proofs` reflink cases failing on this filesystem (green hosted); **3** domain lib tests; three new `r107_*` tests pass. One architecture violation was found and fixed during the run: a test double used `unimplemented!`, which the boundary contract refuses as `MacroUnsupported`; it is now a plain call.

Hosted at `1cb0fc6`: **run `47824230113` — `verify (ubuntu-24.04)`, `verify (windows-2025)` and `avif-reference-oracle` all success**, including the governed V2 package suite, the mixed SVG delivery and `cargo deny`, with `serde_json` 1.0.157 still locked.

## 6. Explicit remaining limitations

1. **Not advanced this run:** same-root inter-pass catalogue same-byte replacement / change / removal, the exact catalogue-unavailable cause and Platform counters on failure, missing Platform root and closing-model mismatch negatives, and the "two catalogue reads" count at the whole-candidate level. The mechanism and the new validations are in place; these are the next production steps, and the two-transfer/two-pass count is asserted only at the transfer boundary here, not end-to-end.
2. Route/media residuals (WIP line 11) and the remaining active list (line 12) are untouched.
3. Local-only limitations unchanged: `snapshot_proofs` reflink cases and the hosted-only `governed_v2_package`/`cargo deny` gates.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `1cb0fc6` is verified, not accepted.
