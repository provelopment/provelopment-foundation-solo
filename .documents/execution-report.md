# Execution report

**Work item:** R119 — the transport-neutral response path over the sealed artefact, plus the yanked-dependency gate repair.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=8667d65 — run 48232807223: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=ac587e2 (accepted R119 increment 1); canonical docs synchronised from main 70ecb1c
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The response path, implemented

There was no response, transport or status-code type anywhere in the workspace — the Sealed Page ended at the artefact. It now has a real transport-neutral answer, in `solo_adapters::publication_artefact`:

- **`SealedRequestV1`** — host, port, path. No header, cookie, query, session or file handle exists in it, so an answer cannot depend on any of them.
- **`respond_v1(&PublicationArtefactV1, &SealedRequestV1) -> SealedResponseV1`** — a pure decision with the artefact's own authority order: exact Page address, then exact payload address, then a canonical redirect, then nothing.
- **`SealedPageResponseV1`** — canonical URL, decided visibility, `discoverable`, the qualified owner, `text/html; charset=utf-8`, the sealed body and its digest. Delivery and discovery stay separate facts: an unlisted Page answers and is not discoverable.
- **`SealedMediaResponseV1`** — the exact emitted address, the canonical MIME, the retained bytes and their digest — resolved by whole address, never by content key or filename.
- **`SealedResponseV1::Redirect { status: 308, location }`** — a Page asked for under a trailing-slash spelling is sent to the canonical address the artefact actually delivers, instead of being answered at a second address.
- **`SealedResponseV1::NotFound`** — one indistinguishable refusal for an unknown path and for a known path addressed at a host this artefact does not bind, because a more specific answer would disclose which addresses exist.

**No mutable-source fallback is structural, not policed:** the function holds no capability, no root and no handle, so there is no code path by which a deleted or mutated source could be served. The evidence exercises it *after* every authored source, page and asset in the fixture has been removed from disk.

Positive and refusal evidence, all in the verified lifecycle (`r47_02`): public Home → 200-shaped Page with `public` visibility, `discoverable`, exact content type, body bytes equal to the stored HTML and digest equal to its `html_sha256`; unlisted Guide → Page with `unlisted` visibility, **not** discoverable, own body; the payload → Media at its exact address, `image/png`, bytes equal to the authored PNG, digest equal to the record's; trailing slash → `308` to the canonical URL; unknown path and foreign host → the same `NotFound`.

## 2. The gate failure this run hit, and its cause

The first hosted run at `280fdff` failed in the **component security gate**, not in any test: `cargo-deny` reported `2 errors` — `error[yanked]: detected yanked crate` for **`serde` and `serde_core` 1.0.229**. `solo-adapters` pinned `serde = "=1.0.229"` exactly, and upstream yanked that release between the previous green run and this one; the gate fetches fresh advisory data on every run, so an unchanged locked graph went red on its own.

Repair: the pin moves to the published successor `=1.0.230` and the lock is updated for exactly `serde`, `serde_core` and `serde_derive` — six lines — with `serde_json` left at 1.0.157, so the RUSTSEC-2026-0649 fix is preserved and no other dependency moves. The gate then passed on both hosts at `8667d65`.

## 3. Remaining, stated plainly

1. **Multi-Site delivery with repeated local IDs is still unproven end to end.** The artefact-level two-Site URL pair is proven, and this round's responses are proven on one Site; the whole-path two-facet fixture (second Site with base `/s`, a Page reusing the first Site's local id) is not built.
2. **Slot-aware provenance and exact SVG geometry remain unmet.** The record-level provenance assertions cover the legacy envelope value; no slot-aware record and no authored SVG geometry is asserted.
3. **A missing canonical claim is still not proven to refuse.** The refusal exists and R117 fixed its propagation, but no test constructs the absent or disagreeing claim.
4. **Public intent is not yet independently verified** from the artefact (records and bytes of `public_intent()` versus discovery), and alias/entry separation beyond `public_discovery()` is unchanged.
5. Residuals unchanged: direct Markdown media, JSON modules, background presentation, private non-root coordinate collision, the reserved grammar proof, and the remaining acquisition and native items.

No live listener, deployment, activation, publication or release exists, and none was attempted.
