# ProZipHL, UCS Labs and the Craft / ArtCraft ecosystem

Analysis written on 2026-12-21 from the public GitHub pages of
[UCS Labs](https://github.com/UCSLabs) and [storytold](https://github.com/storytold)
(ArtCraft and the Craft apps). It is based only on public information read on
that date; nothing here describes an agreement, partnership or affiliation.
ProZipHL is an independent project of Hacking Labs APS.

## What the two organisations publish

**UCS Labs** — "open-source desktop software, written from scratch in Rust"
(software arm of UCS Care Group, United Kingdom). Public repositories: `veil`
(encrypted video calls), `mailcraft` (mail/calendar), `projectcraft` (project
scheduling), `metriccraft` (business intelligence), a `winit` fork and
`release-verify` (post-quantum signed release manifests). Apps are Rust,
mostly Apache-2.0. No GitHub Discussions; no archive manager.

**storytold (ArtCraft / Craft apps)** — "open source tools and models for
makers, builders and creatives", about 100 repositories: `artcraft` (crafting
engine), `craft-anything` (engine, egui desktop app, CLI and MCP server),
`craft-libs` (shared libraries) and many apps (`photocraft`, `filmcraft`,
`vectorcraft`, `loopcraft`, `figcraft`, ...). The `craft-anything` README lists
a "Craft App Suite" (about two dozen apps, including one community app) and an
ArtCraft Launcher to discover and install them.

## Is there already an archive manager?

No archive manager **application** appears in the Craft App Suite list or in
the UCS Labs repositories. At **library** level, `craft-libs` already contains
pure-Rust archive crates used to read container formats inside other apps:
`craft-zip` (bounded reading of untrusted ZIPs, deterministic writing, ZIP64,
optional bzip2/LZMA/XZ/Zstandard), `craft-tar`, `craft-gzip` and
`craft-snappy`. No 7Z, RAR, ISO or CAB crate was found in its workspace
dependencies.

## Technical compatibility

| Topic | Craft ecosystem | ProZipHL today | Gap |
|---|---|---|---|
| Language | Rust 2024 | Rust 2024 | none |
| GUI | egui 0.36 via the `craft-ui` framework; Rust ≥ 1.95 | egui/eframe 0.33; MSRV 1.89 | egui upgrade; UI would have to be rebuilt on `craft-ui` components |
| Unsafe code | "safe Rust only" (one Windows exception) | libarchive through C FFI (`src/archive_sys.rs`) | **major**: a Craft app would need a pure-Rust back end |
| Native dependencies | pure Rust preferred | needs system libarchive (bundled DLLs on Windows) | same as above |
| Licence | MIT OR Apache-2.0; contributions licensed the same way | MIT only | owner decision (see below) |
| Contribution model | roadmap items in `docs/ROADMAP.md`, claimed on issues; one change per PR; squash merge; no CLA mentioned | similar (issues, squash merge) | small |
| CLI / MCP / agents | engine shared by egui app, CLI and MCP server | GUI only | ProZipHL would need a library + CLI split first |
| WebAssembly | not assessed | not possible with libarchive FFI | needs pure-Rust back end |

### What this means

1. **Reusable engine.** The most useful step regardless of any collaboration
   is to split ProZipHL into a library crate (list, verify, extract with the
   safety limits, create, edit) and thin front ends (GUI, then a CLI). This is
   also a prerequisite for a CLI, MCP integration or agent use.
2. **Back end.** Joining the Craft model would require replacing (or making
   optional) libarchive with pure-Rust decoders. `craft-zip`/`craft-tar`/
   `craft-gzip` could cover ZIP, TAR and GZIP; 7Z creation/editing, RAR and
   ISO have no pure-Rust equivalent in that workspace today. This is a large
   change and would temporarily reduce format coverage; it should not be done
   just to fit another ecosystem.
3. **Security.** Both projects treat archives as hostile input with explicit
   limits. ProZipHL's extraction protections (path traversal, links, skip by
   default, decompression-bomb limits, free-space reserve) are a reasonable
   technical contribution to discuss.

## Licensing

Craft code is MIT OR Apache-2.0 and contributions are accepted under both.
ProZipHL is MIT. Code can flow from ProZipHL into an MIT OR Apache-2.0 project
only if its copyright holders agree to the Apache-2.0 option. Adopting
"MIT OR Apache-2.0" for ProZipHL is **only the owner's decision** and needs the
consent of every contributor; nothing has been changed. Third-party
contributions so far: none merged (PR #11 is pending).

## Where a proposal could go

Neither organisation has GitHub Discussions enabled. The `craft-anything`
README asks for bug reports as issues and for feedback and wishes on its
Discord; its CONTRIBUTING describes issues as the place to claim roadmap
items, and does not name a channel for collaboration proposals. A proposal
issue would therefore be the closest fit, in `storytold/craft-anything`
(which hosts the app catalogue) rather than in a library repository.

**Not posted.** This maintainer's GitHub access is limited to the ProZipHL
repository, so it cannot open an issue elsewhere. The owner can post the text
below manually (or decide not to). It has not been published anywhere.

## Draft proposal (for the owner to post, once)

> **Collaboration proposal — ProZipHL, an open-source Rust archive manager**
>
> Hello UCS Labs and ArtCraft team,
>
> Hacking Labs APS is developing ProZipHL
> (https://github.com/hackinglabs-stack/proziphl), an open-source archive
> manager written in Rust (MIT), designed for local processing, privacy and
> cross-platform compatibility. It works fully offline with no telemetry.
>
> Current state: an egui desktop app that opens and extracts the formats
> supported by libarchive and creates and edits ZIP and 7Z archives, with
> hardened extraction (no path traversal or writes through links, existing
> files kept by default, decompression-bomb limits and a free-disk-space
> reserve, each covered by tests). Packages: Windows installer and portable
> ZIP, Debian `.deb` and Fedora `.rpm`, built and smoke-tested in CI. Windows
> 10/11 support is built and tested in CI but not yet confirmed on real
> machines.
>
> We noticed that the Craft App Suite has no archive manager and that
> `craft-libs` already has ZIP/TAR/GZIP crates. We would like to explore
> whether a dedicated archive manager could fit your ecosystem, aligned with
> your open-source philosophy and Rust-native architecture. We are aware of
> the main gaps (ProZipHL currently uses libarchive via FFI, egui 0.33, and is
> MIT-licensed) and would welcome your technical feedback, suggestions and
> contributions before planning any change.
>
> Thank you for your work and for your contribution to the open-source
> community.
>
> Best regards,
> Hacking Labs APS
