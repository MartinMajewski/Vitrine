# Contract: Meshy REST (consumed) and `crates/meshy` API (provided)

## Consumed
`GET /openapi/<path>?page_num&page_size&sort_by=-created_at`, header `Authorization: Bearer <key>`. Paths: `v2/text-to-3d`, `v1/image-to-3d`, `v1/multi-image-to-3d`, `v1/remesh`, `v1/retexture`. Response: array (or object wrapping one) of tasks with `id`, `status`, `prompt`/`name`, `created_at`, `thumbnail_url`, `model_urls.glb`. 401 → key rejected; 429/5xx/network → retryable message. (Shape pending live confirmation, see research R1.)

## Provided
- `Client::new(key)`; `client.verify() -> Result<(), Error>`; `client.page(kind, page_num) -> Result<Vec<Item>, Error>`; `client.fetch(url) -> Result<Vec<u8>, Error>`.
- `parse_page(json: &str) -> Result<Vec<Item>, Error>` (pure); `merge(items, new)` (pure, sorts newest first, dedups by id).
- `keychain::{load, store, delete}`.
- `Error::{Unauthorized, Network, Server, Parse}` with plain-language `Display`; the key never appears in `Display`/`Debug`.
