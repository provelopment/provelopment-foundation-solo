# Execution report

**Work item:** R74 — authoritative media mapping, discriminating negatives and isolated mixed reload.

```text
status=AUTHORITATIVE_MEDIA_MAPPING_AND_MIXED_RELOAD_EXECUTED_PARTIAL
start_revision=66c458c
verified_head=45624a2
verified_run=47476914169
media_expected_url=derived_from_media_path_and_site_route_emitted
media_tail_learned=no
assemble=private_checked_seam
url_lookup=every_exact_url_to_retained_payload
mixed_entity_platform_reload=ok_on_ubuntu_and_windows
resolver_owned_origin_helper=not_done
visibility_mapping=not_persisted
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47476914169`** at `45624a2`, all three jobs success. Every case below
appears as `... ok` **twice** in the log, once per host:

```text
test r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted ... ok
test r72_01_a_nonpreferred_required_page_that_cannot_render_refuses_the_whole_artefact ... ok
test r74_01_mixed_entity_and_platform_sources_are_deleted_and_the_artefact_still_reloads ... ok
test publication_artefact::artefact_tests::the_derived_media_address_is_the_only_one_accepted ... ok
test publication_artefact::artefact_tests::a_record_in_another_reserved_namespace_is_refused ... ok
test publication_artefact::artefact_tests::a_consistently_wrong_tail_is_still_refused ... ok
test publication_artefact::artefact_tests::a_wrong_base_and_a_lookalike_origin_are_refused ... ok
test publication_artefact::artefact_tests::a_record_with_the_wrong_key_suffix_is_refused ... ok
test publication_artefact::artefact_tests::a_shared_payload_resolves_at_every_exact_url_it_is_emitted_at ... ok
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `66c458c` |
| Derived media URL, URL lookup, negatives, mixed case | `45624a2` (**verified**) |
| `main` before this report | `572aa36` |

## 2. The expected URL is derived, not learned

`assemble` no longer infers a media tail from the records it validates. The expected address is built from the platform's
own functions:

```text
expected = SiteRouteV1::new(checked Page origin, checked Page site_base).emitted(media_path("", content_key))
```

`media_path` was widened to crate visibility rather than duplicated, so the reserved namespace, the key grammar (64
lowercase hex plus the approved extension) and the shape of the address all come from the accepted projection. The record
must equal that whole string: nothing is stripped and nothing is inferred. `assemble` is now the **private checked
seam**; no public arbitrary constructor remains.

## 3. The lookup resolves every exact URL

`emitted_url` returned one path per content identity. It is replaced by `emitted_urls`, which retains **every distinct
Site URL** a shared payload is served at in Page order, and by `payload_at_url`, which resolves a **whole emitted URL** to
its retained payload. There is no fallback by content key and no prefix match: a path that is not a record of this
artefact resolves to nothing.


## 4. Discriminating negatives, each with the same valid payload

| Case | The only altered input | Result |
|---|---|---|
| Single record in another reserved namespace | `/other/media/<key>` | typed `CorruptRecord`, detail is the exact refused path |
| All records consistently wrong tail | `/wrong/_solo/media/<key>` twice | typed `CorruptRecord` |
| Wrong base | a `/s` Site addressed at the origin root | typed `CorruptRecord`; the exact base still assembles |
| Lookalike origin | `https://example.org.attacker.test/...` | typed `CorruptRecord` |
| Wrong key suffix | the path ends in another delivered key | typed `CorruptRecord` |
| Control | the derived address | assembles, and both the URL list and the URL lookup answer |

The consistent-tail case is the one the previous revision could not catch, because the expectation had been learned from
the records themselves; it is now derived before the records are looked at.

## 5. Mixed Entity/Platform reload, isolated

`r74_01` builds a fresh candidate from one authored Entity graphic and one Platform graphic over two Sites, with its own
Entity root (`r74-mixed-entity`), its own Platform root label (`r74-mixed-artifact`) and its own store root. It records,
before releasing anything, the exact expected inventory digest, every Page's bytes, and for each of the **two** payloads
every exact emitted URL with its bytes. It then stores, drops the candidate, the snapshot and the artefact, deletes both
authored bodies, the Entity graphic **and the Platform source**, and reloads with the externally held digest: both Pages
reproduce byte for byte and each payload resolves at each of its exact URLs, while a foreign path resolves to nothing.

**On the previous failure.** `PlatformRoot::new(label)` copies the tracked tree to
`scratch_parent()/solo-r40-platform-<pid>-<label>/platform`, so it is not inherently process-shared, and the literal
labels at the verified head are distinct. The R73 regression happened inside a case's own `remove_source` expectation and
did not reproduce once the mixed evidence had its own label, its own Entity root and its own store root. This case deletes
no tracked source and touches no sibling fixture. The earlier collision is therefore **not** explained by label sharing,
and nothing here claims it is.

## 6. Unmet acceptance criteria

1. **`split_origin_v1` still exists.** The authorized resolver-owned canonical-owner resolution helper was not added, so
   the origin is still split locally from the claim's already validated origin string.
2. **Per-Page visibility is not persisted**, and the required inventory is still owner names only rather than an
   independent owner + URL + visibility mapping.
3. **The canonical claim set is not cross-checked in reverse**: a canonical claim that no sealed representation required
   is undetected (two canonical claims for one owner are refused).
4. **The trusted expectation is still compared after payload reads**, and the reads remain guarded direct `std::fs` reads
   rather than confined held-root bounded transfers. Integrity of the stored artefact is proven; authenticity of the
   store is not.
5. **Namespace proofs and the N135_11 repeated-identifier fixture remain outstanding**, as do alias/canonical separation
   and HTTP-scheme, nondefault-port and Unicode origin cases against the derived-URL rule.
6. **Unsupported required outputs still refuse rather than render**: unlisted and JSON representations are refused
   outright. That is the accepted behaviour, and it is still not support.
7. All earlier residuals are unchanged: legacy envelope, slot/exposure/origin/operation provenance, exact physical
   mapping, independent candidate digest framing, retained catalogue/source/root, opened-to-close revisions, Entity
   namespace, body mutation, catalogue replacement, foreign or absent root, `r58` causes and counters. No listener,
   activation, publication, deployment or merge exists.
