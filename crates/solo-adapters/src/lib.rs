//! Driving adapters for Foundation Solo.
//!
//! The CLI half translates raw operating-system command-line arguments into the
//! application's typed input, invokes the inbound use case through its interface, and
//! renders a deterministic result. It reads no environment variable, no file, no current
//! directory and no network location, so an authored value can never be silently
//! supplied for the operator.
//!
//! The manifest half strictly parses **already-supplied** publication-manifest bytes into
//! an inert syntactic candidate. It walks no content tree, opens no source and holds no
//! publication authority.
//!
//! The preflight half applies an inert byte check to one already-selected body and owns an
//! immutable copy of it. It still opens no file, proves no filesystem state and authorizes
//! nothing: the one documented in-memory pipeline is a trust boundary, not a publisher.
//!
//! The source-read half is the only code in the project that opens a file. It resolves a
//! declared `pages/…` locator, and — for the separate `R03.C2` graphic gate — an authored Entity
//! `assets/…` reference, both beneath an explicitly adopted content-root handle. It refuses
//! every symlink, reparse point, escape and identity collision, and returns owned bytes with
//! the physical identity of the object they came from. Neither namespace can reach the other,
//! and it publishes nothing.
//!
//! Dependency direction is strictly inward: this crate may depend on
//! `solo-application` and `solo-domain`, and neither of those may depend on it. The reviewed
//! external roots are normal dependencies of this outer adapter alone: `serde` and
//! `serde_json` for parsing, and the three target-gated native roots `rustix` and `libc` (Linux
//! only) and `windows-sys` (Windows only).
//!
//! **Unsafe isolation.** This crate denies `unsafe_code` rather than forbidding it, because
//! exactly two platform-gated modules must call the operating system directly: the Windows NT
//! source reader, and — from `SOLO-WO-076 R01`, and widened by `SOLO-WO-079 R01` — the Linux
//! limit boundary, which reads the calling process's existing `RLIMIT_AS` and `RLIMIT_CPU`
//! ceilings with `getrlimit`, and which in one fixed internal mode installs those ceilings and a
//! new session on a single trusted child inside `pre_exec`, before that child is executed. There
//! are therefore exactly two module-scoped allowances below, one Windows and one Linux; the
//! architecture guard fails the build if any other file, module or attribute acquires an unsafe
//! capability. The `R03.C3` protocol module added by `SOLO-WO-072 R01` holds no allowance of its
//! own: it parses supplied bytes only and starts no process, opens no file and holds no handle.
//! The safe `media_worker_host` façade added by `SOLO-WO-079 R01` holds no allowance either: it
//! is ordinary safe Rust that names no OS constant, no raw handle and no native root.
//!
//! The media-worker half strictly parses **already-supplied** worker metadata into an inert,
//! untrusted claim. It performs no I/O, cannot execute anything, and authorizes nothing.

#![deny(unsafe_code)]

mod bootstrap_cli;
mod governed_graphic_delivery;
mod graphic_avif_inspection;
mod graphic_gif_inspection;
mod graphic_image_inspection;
mod graphic_svg_inspection;
mod manifest_property_bridge;
mod manifest_request_resolution;
mod manifest_route_bidi;
mod manifest_route_bidi_table_v1;
mod manifest_route_confusable_table_v1;
mod manifest_route_confusables;
mod manifest_route_ledger;
mod manifest_route_visibility_policy;
mod manifest_site_addressing;
mod manifest_site_snapshot;
mod manifest_unicode_route_literals;
mod manifest_visibility_bridge;
mod media_worker_host;
pub mod publication_artefact;
// One reserved process-native file, available on both hosts. The `any(..)` gates *module
// availability* only; it is never a proof of the scope of an `unsafe` expression, and every
// process-native `unsafe` inside the file still sits in its own positive `#[cfg(target_os =
// "linux")]` or `#[cfg(windows)]` item, which is what the AST checker proves from real text.
mod candidate_seal;
mod entity_acquisition;
mod markdown_profile;
#[cfg(any(target_os = "linux", windows))]
#[cfg_attr(target_os = "linux", allow(unsafe_code))]
#[cfg_attr(windows, allow(unsafe_code))]
mod media_worker_host_native;
mod media_worker_protocol;
mod page_delivery_preparation;
mod page_projection;
mod platform_asset_catalogue;
mod platform_asset_read;
mod property_resolution;
mod publication_manifest;
mod source_body_preflight;
mod source_read;
#[cfg_attr(windows, allow(unsafe_code))]
mod source_read_native;
mod source_set_candidate;
mod source_set_staging;

pub use bootstrap_cli::{
    CliOutcome, CliRefusal, CliRefusalCode, EXIT_INTERNAL, EXIT_OK, EXIT_REFUSED, FLAG_BASE_URL,
    FLAG_ENTITY_ID, SUBCOMMAND, parse_request, run,
};
pub use candidate_seal::{
    CANDIDATE_SEAL_GRANTS_PUBLICATION_AUTHORITY, CANDIDATE_SEAL_GRANTS_SERVING_AUTHORITY,
    CANDIDATE_SEAL_IS_WHOLE_CANDIDATE, CANDIDATE_SEAL_PROFILE_V1,
    CANDIDATE_SEAL_PROVES_LATER_READS, CANDIDATE_SEAL_PROVES_OBSERVATION_STABILITY,
    CANDIDATE_SEAL_TRANSACTION_BOUNDARY_V1, CandidateSealRefusalKindV1, CandidateSealRefusalV1,
    MemberEvidenceV1, RepresentationSealV1, SealedCandidateV1, SealedPageDeliveryV1,
    physical_evidence_digest_v1, prepare_from_seal_v1, seal_whole_candidate_v1,
};
pub use entity_acquisition::{
    AcquiredMemberV1, AcquisitionRefusalV1, ENTITY_ACQUISITION_GRANTS_AUTHORITY_V1,
    ENTITY_ACQUISITION_IS_ATOMIC_SNAPSHOT_V1, ENTITY_ACQUISITION_PASSES_V1,
    ENTITY_ACQUISITION_RETAINS_CHECKED_BYTES_V1, EntityAcquisitionV1, acquire_whole_entity_v1,
    observe_whole_entity_v1, settle_whole_entity_v1,
};
/// The declared source kinds and locators a held source port answers for, re-exported so a caller can
/// implement the same port without another dependency edge.
pub use solo_domain::{SourceCandidateKind, SourceCandidatePathV1};

pub use governed_graphic_delivery::{
    ApprovedV2PackageV1, CandidateAssetsV1, GovernedGraphicDeliveryV1, GovernedGraphicPayloadV1,
    GovernedV2PackageRefusalV1, UnifiedCandidateRefusalV1, UnifiedCandidateV1,
    acquire_candidate_assets_v1, close_candidate_graphics_v1, graphic_obligation_plan_v1,
    open_asset_observation_v1, open_candidate_graphics_v1, prepare_governed_graphic_package_v1,
    prepare_v2_graphic_package_from_held_roots_v1, prepare_v2_graphic_package_from_roots_v1,
    settle_asset_observation_v1, unify_candidate_over_ports_v1, unify_candidate_v1,
    v2_graphic_cascade_input_v1, verify_inspection_against_observation_v1,
};
pub use graphic_avif_inspection::{AVIF_WORKER_TOKEN_V1, ConfinedAvifInspectAdapterV1};
pub use graphic_gif_inspection::{
    GIF_MIME_V1, GIF87A_SIGNATURE_V1, GIF89A_SIGNATURE_V1, GifAnimationEvidenceV1, GifDisposalV1,
    GifFrameEvidenceV1, GifInspectionRefusalV1, GifLoopV1, MAX_GIF_FRAMES_V1,
    MAX_GIF_ONE_CYCLE_DELAY_MS_V1, MAX_GIF_SOURCE_BYTES_V1, MAX_GIF_TOTAL_COMPOSITED_PIXELS_V1,
    MAX_GIF_TRACE_BYTES_V1,
};
pub use graphic_image_inspection::{
    ConfinedGraphicInspectAdapterV2, ConfinedImageInspectAdapterV1, EntityImageOutcomeV1,
    EntityImageOutcomeV2, EntityImageRefusalV1, EntityImageRefusalV2, GIF_WORKER_FRAME_PREFIX_V1,
    GIF_WORKER_TOKEN_V1, GifFrameEvidenceV2, GifWorkerObservationV1, GifWorkerRefusalV1,
    GifWorkerTestModeV1, IMAGE_WORKER_EXIT_DECODE_FAILED_V1, IMAGE_WORKER_EXIT_INVALID_MEDIA_V1,
    IMAGE_WORKER_EXIT_REFUSED_V1, IMAGE_WORKER_EXIT_UNCONFINED_V1, IMAGE_WORKER_FRAME_PREFIX_V1,
    IMAGE_WORKER_MODE_DECODE_V1, IMAGE_WORKER_MODE_HANG_V1, IMAGE_WORKER_MODE_REFUSE_V1,
    IMAGE_WORKER_MODE_SHORT_OUTPUT_V1, IMAGE_WORKER_MODE_TRAILING_V1,
    IMAGE_WORKER_MODE_WRONG_OUTPUT_V1, IMAGE_WORKER_MODE_WRONG_SOURCE_V1,
    INTERNAL_IMAGE_WORKER_FLAG_V1, MAX_GIF_WORKER_STDOUT_BYTES_V1, MAX_IMAGE_WORKER_FRAME_BYTES_V1,
    MAX_IMAGE_WORKER_STDOUT_BYTES_V1, TestMixedCandidateV1, TestMixedDeclarationV1,
    TestMixedFormatV1, TestOwnerV1, inspect_entity_graphic_images_v1,
    inspect_entity_graphic_images_v2, inspect_gif_bytes_v1, inspect_gif_bytes_with_executable_v1,
    inspect_gif_bytes_with_test_mode_v1, inspect_image_bytes_with_mode_v1,
    run_internal_image_worker_v1, test_inventory_suppressed_v1, test_inventory_v1,
    test_mixed_candidate_v1,
};
pub use graphic_image_inspection::{
    ConfinedGraphicInspectAdapterV3, ConfinedGraphicInspectAdapterV4, EntityImageOutcomeV3,
    EntityImageOutcomeV4, inspect_entity_graphic_images_v3, inspect_entity_graphic_images_v4,
    inspect_mixed_graphic_candidate_from_roots_v1,
};
pub use graphic_image_inspection::{
    MAX_SVG_WORKER_STDOUT_BYTES_V1, SVG_WORKER_FRAME_PREFIX_V1, SVG_WORKER_MODE_DECODE_V1,
    SVG_WORKER_MODE_WRONG_OUTPUT_V1, SVG_WORKER_MODE_WRONG_SOURCE_V1, SVG_WORKER_TOKEN_V1,
    SvgWorkerModeV1, SvgWorkerObservationV1, SvgWorkerRefusalV1, SvgWorkerTestModeV1,
    inspect_svg_bytes_with_executable_v1, inspect_svg_bytes_with_test_mode_v1,
};
pub use graphic_image_inspection::{
    TestPackageSeamV1, TestPreparedEntryV1, TestPreparedPackageV1,
    prepare_unpublished_graphic_package_from_roots_v1,
};
pub use graphic_svg_inspection::{
    MAX_SVG_ATTRS_V1, MAX_SVG_CANONICAL_BYTES_V1, MAX_SVG_ELEMENTS_V1, MAX_SVG_FILTER_ELEMENTS_V1,
    MAX_SVG_FILTER_OPERATIONS_V1, MAX_SVG_NESTING_V1, MAX_SVG_PATH_COMMANDS_V1,
    MAX_SVG_REFERENCES_V1, MAX_SVG_SOURCE_BYTES_V1, SVG_CURRENT_COLOR_V1, SVG_MIME_V1,
    SVG_NAMESPACE_V1, SvgRefusalV1, SvgSanitizedV1, SvgVectorFactsV1, sanitize_svg_v1,
};
pub use manifest_property_bridge::{
    PROPERTY_BRIDGE_PROFILE_V1, PROPERTY_OWNER_LEVELS_V1, V2PropertyInventoryV1, inventory_v1,
    resolve_page_properties_v1,
};
pub use manifest_request_resolution::{
    CacheIntentV1, CacheKeyFieldV1, LocaleSelectionSourceV1, MAX_ACCEPT_LANGUAGE_BYTES_V1,
    MAX_ACCEPT_LANGUAGE_ENTRIES_V1, MAX_REQUEST_PATH_BYTES_V1, MAX_REQUEST_SEGMENTS_V1,
    REQUEST_RESOLUTION_PROFILE_V1, RequestMethodV1, RequestRefusalKindV1, RequestResolutionV1,
    RequestResolverV1, ResolutionIntentV1, ResolutionStatusV1, ResolvedRepresentationV1,
    TrustedRequestV1, VaryHeaderV1, canonical_request_target_v1, canonical_route_url_v1,
};
pub use manifest_route_bidi::{
    BIDI_PROFILE_V1, BidiClassV1, BidiParagraphDirectionV1, BidiParagraphV1, SKELETON_PROFILE_V1,
    bidi_class_v1, bidi_mirroring_glyph_v1, bidi_paired_bracket_v1, bidi_skeleton_v1,
    resolve_bidi_paragraph_v1,
};
pub use manifest_route_bidi_table_v1::{
    BIDI_BRACKET_COUNT_V1, BIDI_BRACKETS_SOURCE_SHA256_V1, BIDI_BRACKETS_V1,
    BIDI_CLASS_RANGE_COUNT_V1, BIDI_CLASS_RANGES_V1, BIDI_CLASS_SOURCE_SHA256_V1,
    BIDI_DATA_VERSION_V1, BIDI_MIRRORING_COUNT_V1, BIDI_MIRRORING_SOURCE_SHA256_V1,
    BIDI_MIRRORING_V1,
};
pub use manifest_route_confusables::{
    CONFUSABLE_DATA_VERSION_V1, CONFUSABLE_MAPPING_COUNT_V1, CONFUSABLE_PROFILE_V1,
    CONFUSABLE_SOURCE_SHA256_V1, STANDARD_BIDI_SKELETON_IMPLEMENTED_V1,
    STANDARD_SKELETON_IMPLEMENTED_V1, confusable_mapping_v1, confusable_with_v1,
    internal_skeleton_v1, is_default_ignorable_v1, ltr_bidi_inert_v1,
    pinned_confusable_mappings_v1,
};
pub use manifest_route_ledger::{
    ROUTE_LEDGER_PROFILE_V1, RouteClaimIntentV1, RouteClaimKindV1, RouteClaimLedgerV1,
    RouteClaimV1, RouteLedgerRefusalKindV1, RouteLedgerRefusalV1, build_route_claim_ledger_v1,
};
pub use manifest_route_visibility_policy::{
    EntryPathsPolicyV1, LandingAvailabilityV1, LandingPolicyV1,
    MANIFEST_ROUTE_POLICY_LOCALE_PROFILE, ManifestRoutePolicyRefusalKindV1,
    ManifestRoutePolicyRefusalV1, ManifestRouteVisibilityPolicyV1, MissingTranslationPolicyV1,
    PageRoutePolicyV1, RepresentationRoutePolicyV1, RouteComparisonIntentV1,
    build_manifest_route_visibility_policy_v1,
};
pub use manifest_site_addressing::{
    CanonicalHostV1, IDNA_ADAPTER_VERSION_V1, IDNA_CRATE_VERSION_V1,
    MAX_REQUEST_TARGET_PATH_BYTES_V1, MAX_SITE_BINDING_ALIASES_V1, MAX_SITE_PREFIX_SEGMENTS_V1,
    MigratedSiteAddressV1, RESERVED_PREFIX_NAMESPACES_V1, SITE_ADDRESS_PROFILE_V1,
    SiteAddressMigrationRefusalKindV1, SiteAddressMigrationRefusalV1, SiteAddressRefusalKindV1,
    SiteAddressRefusalV1, SiteAddressSchemeV1, SiteBaseAddressV1, ValidatedSiteAddressIndexV1,
    ValidatedSiteBindingV1, canonicalize_host_v1, canonicalize_site_base_v1,
    coordinate_is_reachable_v1, coordinate_path_v1, encoded_path_bytes_v1,
    migrate_v1_single_site_address_v1, path_is_reachable_v1, validate_manifest_site_addresses_v1,
    validate_site_address_bindings_v1,
};
pub use manifest_site_snapshot::{
    IntegratedSiteSnapshotV1, IntegratedSiteV1, SITE_SNAPSHOT_PROFILE_V1, SiteManifestSourceV2,
    SiteSnapshotRefusalKindV1, SiteSnapshotRefusalV1,
};
pub use manifest_unicode_route_literals::{
    CLDR_DATA_VERSION_V1, MANIFEST_ROUTE_LITERAL_LOCALE_PROFILE, MAX_PAGE_SEGMENT_SCALARS_V1,
    MAX_PAGE_SEGMENTS_V1, MAX_PAGE_TOKEN_SCALARS_V1, RouteLiteralKindV1, RouteLiteralRefusalKindV1,
    RouteLiteralRefusalV1, UNICODE_DATA_VERSION_V1, ValidatedManifestRouteLiteralsV1,
    ValidatedRouteLiteralV1, pinned_allowed_route_scalar_v1, pinned_decomposed_spelling_v1,
    pinned_exact_spelling_v1, pinned_fold_key_v1, pinned_fold_v1, pinned_is_default_ignorable_v1,
    pinned_lowercase_v1, validate_manifest_unicode_route_literals_v1,
};
pub use manifest_visibility_bridge::{
    MANIFEST_VISIBILITY_GRANTS_PUBLICATION_AUTHORITY, MANIFEST_VISIBILITY_LOCALE_PROFILE,
    ManifestEfsScopeV1, ManifestVisibilityBridgeRefusalKindV1, ManifestVisibilityBridgeRefusalV1,
    ManifestVisibilitySnapshotV1, check_manifest_efs_scope_v1,
    parse_manifest_visibility_snapshot_v1,
};
pub use markdown_profile::{
    MARKDOWN_IMAGE_BASE_V1, MARKDOWN_LINK_SCHEMES_V1, MARKDOWN_PARSER_PIN_V1,
    MARKDOWN_PROFILE_TOKEN_V1, MarkdownRefusalKindV1, MarkdownRefusalV1, MarkdownRenderContextV1,
    RenderedMarkdownV1, anchor_of_v1, render_markdown_v1,
};
pub use media_worker_host::{
    CHILD_OBSERVATION_MARKER_V1, EXIT_INTERNAL_PROBE_REFUSED, INTERNAL_PROBE_CHILD_TOKEN_V1,
    INTERNAL_PROBE_FLAG_V1, INTERNAL_PROBE_PARENT_TOKEN_V1, INTERNAL_REFUSAL_PREFIX_V1,
    ImageWorkerConfinementV1, ImageWorkerHostV1, ImageWorkerRunRefusalV1, ImageWorkerRunV1,
    InternalProbeModeV1, InternalProbeReportV1, MAX_CHILD_STDERR_BYTES, MAX_CHILD_STDOUT_BYTES,
    PARENT_EVIDENCE_MARKER_V1, PROFILE_V1_AS_BYTES, PROFILE_V1_CPU_SECONDS, SMOKE_WALL_DEADLINE_MS,
    SmokeObservationV1, SmokeRefusalV1, child_image_worker_confinement_v1, classify_child_exit_v1,
    classify_internal_arguments_v1, parse_child_observation_v1, run_confined_image_worker_v1,
    run_internal_linux_limit_smoke_v1, run_internal_media_host_probe_v1, validate_observation_v1,
};
pub use media_worker_protocol::{
    MediaWorkerProtocolRefusalKindV1, MediaWorkerProtocolRefusalV1, parse_media_worker_envelope_v1,
};
pub use page_delivery_preparation::{
    PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1, PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1,
    PAGE_DELIVERY_JSON_MEDIA_TYPE_V1, PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1,
    PAGE_DELIVERY_PREPARATION_PROFILE_V1, PAGE_DELIVERY_RENDERS_ANY_BYTES_V1,
    PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1, PageDeliveryPreparationV1, PageDeliveryRefusalKindV1,
    PageDeliveryRefusalV1, PageDeliveryTargetV1, PageRevisionV1,
    prepare_provisional_page_delivery_v1,
};
pub use page_projection::{
    DeliveryIndexV1, DeliveryRecordV1, MAX_DELIVERED_ASSET_BYTES_V1,
    PAGE_PROJECTION_EMITS_RESERVED_MEDIA_PATHS_V1, PAGE_PROJECTION_GRANTS_PUBLICATION_AUTHORITY_V1,
    PAGE_PROJECTION_GRANTS_SERVING_AUTHORITY_V1, PAGE_PROJECTION_PROFILE_V1,
    PAGE_PROJECTION_PROJECTS_PROPERTIES_V1, PAGE_PROJECTION_RENDERS_JSON_BODIES_V1,
    PageProjectionRefusalKindV1, PageProjectionRefusalV1, ProjectedMediaV1, ProjectedPageV1,
    QualifiedPageFactsV1, RESERVED_MEDIA_ROUTE_PREFIX_V1, project_candidate_page_v1,
    project_provisional_page_v1,
};
pub use platform_asset_catalogue::{
    MAX_PLATFORM_CATALOGUE_BYTES_V1, parse_platform_asset_catalogue_v1,
};
pub use platform_asset_read::{
    PlatformInspectionRefusalV1, PlatformInspectionStageV1, PlatformLicensingDocumentV1,
    PlatformPinnedIconEvidenceV1, PlatformPinnedIconInspectionV1, PlatformPinnedIconSetV1,
    PlatformRootCapabilityV1, inspect_pinned_platform_icon_sources_v1,
};
pub use property_resolution::{
    ManifestPropertyCandidateV1, ManifestPropertyRefusalKind, ManifestPropertyRefusalV1,
    validate_manifest_property_candidate_v1,
};
pub use publication_manifest::{
    BaseDeclarationV1, DeclaredCaseMatching, DeclaredMissingTranslation, DeclaredNode,
    DeclaredVersionV1, DeclaredVisibility, EntityDeclarationV1, FacetDeclarationV1,
    InertPropertiesV1, MANIFEST_LOGICAL_IDENTITY, MAX_BASE_ALIASES, MAX_MANIFEST_BYTES,
    MAX_PROPERTY_DEPTH, MAX_PROPERTY_ENTRIES, ManifestError, ManifestErrorKind, PageDeclarationV1,
    ParsedManifestCandidateV1, ParsedManifestV2, QualifiedTargetV1, ROOT_KEYS, ROOT_KEYS_V2,
    ROOT_KEYS_V2_REQUIRED, RepresentationDeclarationV1, RouteAliasV1, RouteDeclarationV1,
    SUPPORTED_ADDRESS_VERSION, SUPPORTED_VERSION, SiteBindingOwnerV2, SiteBindingV2,
    SiteDeclarationV1, parse_manifest_bytes, parse_manifest_v2_bytes,
};
pub use source_body_preflight::{
    BODY_CONTENT_VERSION, BODY_ROOT_KEYS, BodyPreflightRefusal, BodyPreflightRefusalKind,
    CONTENT_VALIDITY_PROVEN, InMemorySourceRefusalV1, InMemorySourceRequestV1,
    InertBodyCandidateV1, MAX_BLOCKS, MAX_JSON_BODY_BYTES, MAX_MARKDOWN_BODY_BYTES,
    MAX_SUMMARY_SCALARS, MAX_TITLE_SCALARS, preflight_selected_body, run_in_memory_source_pipeline,
};
pub use source_read::{ContentRootCapability, RootProvenanceV1, TrustedDirectoryHandle};
pub use source_set_candidate::{
    QualifiedSourceLineageV1, SourceSetCandidateV1, SourceSetMemberV1, SourceSetRefusalV1,
    StagedSourceEvidenceV1, assemble_declared_source_set_v1,
};
pub use source_set_staging::{
    STAGE_READ_CHUNK_BYTES, STAGE_SHARD_TARGET_BYTES, SourceSetStagingV1, StageReaderV1,
    StagedBodyV1, StagingFaultV1, StagingFaultsV1, StagingRootCapability,
};

/// `SOLO-WO-104 R01` closed N102 test seam.
///
/// Exactly four bounded Windows facts cross this boundary, for the integration suite only: the
/// injection selector, the boundary that refused, the extra inheritable handle one canary holds
/// across a real spawn, and the two child-side isolation probes. None of them exposes a process,
/// command, limit or handle operation, and none adds an `unsafe` allowance.
#[cfg(windows)]
pub use media_worker_host::{
    N102ExtraInheritableV1, n102_probe_environment_v1, n102_probe_event_v1, n102_probe_handle_v1,
};

/// `SOLO-WO-104 R01` — the closed N102 probe surface the integration suite drives.
///
/// Four bounded facts and two typed refusals only: run one handle probe, run one environment
/// probe, run the isolated helper parent, and parse either bounded answer. No process, command,
/// limit or handle operation is exported, and no `unsafe` allowance is added.
pub use media_worker_host::{
    INTERNAL_N102_ENV_PARENT_FLAG_V1, N102_ENV_PARENT_PREFIX_V1, N102_LAST_FAULT_STEP_V1,
    N102EnvironmentProbeV1, N102EventProbeV1, N102FaultRunV1, N102HandleProbeV1,
    N102ProbeRefusalV1, parse_n102_environment_answer_v1, parse_n102_event_answer_v1,
    parse_n102_handle_answer_v1, run_internal_n102_environment_parent_v1,
    run_n102_environment_probe_v1, run_n102_event_probe_v1, run_n102_fault_attempt_v1,
    run_n102_handle_probe_v1,
};
