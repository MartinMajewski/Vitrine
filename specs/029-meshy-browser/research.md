# Research: Meshy Library Gallery

## R1 Meshy list API
- Decision: call `GET https://api.meshy.ai/openapi/{v2/text-to-3d | v1/image-to-3d | v1/multi-image-to-3d | v1/remesh | v1/retexture}?page_num=N&page_size=M&sort_by=-created_at` with `Authorization: Bearer <key>`; keep `status == "SUCCEEDED"`; use `thumbnail_url`, `model_urls.glb`, `prompt`/`name`, `created_at`.
- Confirmed live 2026-12-03 with the owner's key: all five list endpoints (and `v2/tasks`, `v1/rigging`, `v1/animations`, `v1/text-to-image`, `v1/image-to-image`, `v1/print/multi-color`) answer 200 with `[]` although the account has models made on meshy.ai. The API lists only tasks generated through the API; web-app models are not reachable with an API key. Owner decision: keep the API, explain this in the empty state with a link to meshy.ai.
- Earlier status: NOT confirmed live. The installed CLI's account returned empty lists for all five types, and a raw `meshy api GET` returned 404 for the paths tried. Parsing therefore tolerates a bare array or an object with `result`/`items`, treats every field except `id` as optional, and a fixture-based test pins the assumed shape. The first task re-checks it with the owner's real key.
- Alternatives: shell out to the `meshy` CLI (rejected: must be installed, separate credential store, conflicts with Keychain rule).

## R2 Paging across five kinds
- Decision: each kind keeps its own page cursor; "load more" fetches the next page of every non-exhausted kind and merge-sorts new items into the list by `created_at` desc. Page size 24. Simple and keeps newest-first approximately correct within each fetch.
- Alternative: fetch all, then sort (rejected by clarification: slow on large libraries).
- shortcut: an old item from a lagging kind may appear below newer ones loaded later; acceptable, upgrade if reported.

## R3 HTTP client
- Decision: `ureq` 3 with rustls (blocking; matches thread + `mpsc` job style). Alternatives: `reqwest` (pulls tokio), macOS NSURLSession via objc2 (more unsafe glue).

## R4 Keychain
- Decision: `security-framework` generic password get/set/delete. Alternative `keyring` crate (extra layer, same backend).

## R5 Thumbnails
- Decision: worker thread fetches bytes, `image::load_from_memory` → `egui::ColorImage` → `ctx.load_texture`, requested only when a card is visible, max 4 in flight, handle kept in a map by item id. Mirrors `scene_tree.rs` preview code.

## R6 Open and save semantics
- Decision: download GLB to `<temp>/vitrine-meshy-<pid>/<id>.glb` via the single `App::job` slot, then `open(path)`. `save()` routes any path under that folder to `save_as()`; `push_recent` skips it; folder removed in `on_exit` and on Log out.

## R7 Logo
- Decision: draw a simple monochrome mark with egui painter paths (no asset file), coloured via tokens.

## R8 Entitlements
- Outbound network needs no entitlement for the non-sandboxed app; confirmed in the bundle test (quickstart).
