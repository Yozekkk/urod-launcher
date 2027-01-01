# Source and licensing

UrodLauncher 1.0.0 is a separate GPL-3.0-only derivative of NCreate Launcher.
It keeps the existing Rust/Tauri/Vue architecture and adapted NCreate code. The
skin manager was informed by the open-source Millida Launcher; no Millida
service, account infrastructure, keys or branded artwork are included.
The UrodLauncher interface uses assets exported from the
owner's Figma file `nxRBVO5kqVue97M5fgKDvZ`, including the launcher mark at
node `3:1175`. See apps/app-frontend/public/brand/PROVENANCE.md and
docs/FIGMA_IMPLEMENTATION_MAP.md. The earlier UrodLauncher logo and city
illustration are historical assets. The old NCreate branding described below
is provenance only and is not shipped in this UI.

NCreate Launcher is a modified version of the GPL-3.0-only desktop application
Modrinth App, copyright Rinth, Inc. and upstream contributors.
Source: https://github.com/modrinth/code at commit 0e817be41cebdb0e140866e87e727c2101fe0e6b (main, initial Stage 2 source audit); latest upstream main reviewed at 23ab5cdc331e40712f12b9026979359aec1e404d (2026-09-28).
Modified by NCreate contributors in September 2026. Distributed without warranty.
Original license and COPYING notices are preserved. Historical NCreate branding
was owned by NCreate and copied from Yozekkk/ncreate-site commit 85c9eb0992411e8f40d7a6d12ac5695aec66b0c6.
See LICENSE for redistribution terms, docs/UPSTREAM-AUDIT.md for the original extraction boundary and docs/STAGE2-UPSTREAM-AUDIT.md for Stage 2 reuse.

The Vue visual layer was recreated using OneLauncher as a visual reference
(Polyfrost/OneLauncher, commit 7a6a7cbc0bbc9cf7a27e74fb700b4cbec4c995b9),
with the permission stated by the NCreate project owner. No OneLauncher runtime,
backend or product services are included. Generic Poppins font files were
converted to WOFF2 from that reference's bundled fonts; their SIL Open Font License
is retained in apps/app-frontend/public/fonts/Poppins-OFL.txt.
The new interface embeds Geologica and Inter variable fonts from the Google
Fonts repositories. Their SIL Open Font License notices are retained at
apps/app-frontend/public/fonts/OFL-Geologica.txt and OFL-Inter.txt.
The historical seasonal artwork has been removed from UrodLauncher.

Pre-Release 2.0.0: screenshot chronological sorting in GalleryPage.vue is adapted
from Modrinth `apps/app-frontend/src/components/ui/screenshots-page/index.vue`,
Copyright Rinth, Inc. and contributors, GPL-3.0-only. Local upstream revision:
1d0aac58b5f22a00d921e9b68db574ea82ede8cb

Local playtime checkpoints in packages/launcher-core/src/statistics.rs adapt the
monotonic process timing in Modrinth packages/app-lib/src/state/process.rs at the
same revision, Copyright Rinth, Inc. and contributors, GPL-3.0-only. Persistence
and per-account aggregation are UrodLauncher adaptations.

Interface redesign, December 2026 (unreleased). The following files contain or adapt
Modrinth App code, Copyright Rinth, Inc. and contributors, GPL-3.0-only, taken from
https://github.com/modrinth/code at 85152a911e0b7850f758339d1ccd7560364c82a4
(2026-12-16) and modified for UrodLauncher. Each file repeats its own source path.

- Skin rendering, `apps/app-frontend/src/skins/*`, `components/skins/*`,
  `components/SkinsPage.vue`: `packages/ui/src/composables/skin-rendering/*`,
  `packages/ui/src/components/skin/*`, `packages/ui/src/utils/webgl/skin-rendering.ts`,
  `apps/app-frontend/src/pages/Skins.vue`,
  `apps/app-frontend/src/components/ui/skin/EditSkinModal.vue`,
  `apps/app-frontend/src/helpers/skins.ts`; player models from
  `packages/assets/models/{classic,slim}-player.gltf`, repacked as GLB.
- Skin service, `apps/app/src/skin_texture.rs`, `skin_profile.rs`, `skin_library.rs`:
  `packages/modrinth-skin-rendering/src/texture.rs`,
  `packages/app-lib/src/api/minecraft_skins.rs`,
  `packages/app-lib/src/api/minecraft_skins/png_util.rs`,
  `packages/app-lib/src/state/minecraft_skins/mojang_api.rs`.
- Shell, menus, notifications, dialogs and motion,
  `components/{shell,ui,library}/*`, `instance-menu.ts`, `notifications.ts`,
  `shell.css`: `apps/app-frontend/src/components/ui/QuickInstanceSwitcher.vue`,
  `components/ui/NavButton.vue`, `features/instances/use-instance-menu.ts`,
  `app/shell/title-bar/window-controls.vue`, and in `packages/ui/src/components`
  `base/buttons/ContextMenu.vue`, `base/{LoadingBar,PageLoadingBar,ReadyTransition}.vue`,
  `modal/NewModal.vue`, `nav/NotificationPanel.vue`.
- World list fields in `packages/launcher-core/src/worlds.rs` follow
  `packages/app-lib/src/api/worlds.rs`; the bounded NBT reader is original.

Catalog, December 2026. The layout and behaviour of the project browser are adapted from
Modrinth App, Copyright Rinth, Inc. and contributors, GPL-3.0-only, taken from
https://github.com/modrinth/code at 40db6f53103793ff08b8b725e09094a7091bba91
(2026-12-21), and rewritten for UrodLauncher:

- `components/ContentPage.vue`, `catalog/filters.ts`:
  `packages/ui/src/layouts/shared/browse-tab/*`,
  `apps/app-frontend/src/features/browse/*`, `packages/ui/src/utils/search.ts`,
  `packages/ui/src/components/base/Pagination.vue`.
- `components/catalog/{FilterPanel,FilterSection}.vue`: `SearchSidebarFilter.vue`,
  `SearchFilterOption.vue`; `components/catalog/ProjectRow.vue`: `ProjectCard.vue`.
- `components/catalog/InstallDialog.vue`:
  `packages/ui/src/layouts/shared/content-tab/components/modals/ContentInstallModal.vue`.
- `catalog/tag-icons.ts`: category and loader icons from `packages/assets/icons/tags`;
  category names in `catalog/tags.ts`: the Russian locale of `packages/ui`.

Modrinth names, logos, default skin packs and other artwork are not included.
