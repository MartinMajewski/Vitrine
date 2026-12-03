# Data Model

- **Session**: `LoggedOut | Verifying | LoggedIn`; key held in memory only while logged in, persisted solely in Keychain.
- **Kind**: `Text | Image | MultiImage | Remesh | Retexture`; each maps to one list endpoint and has `{next_page, exhausted}`.
- **Item**: `{ id: String, kind: Kind, title: String (name, else prompt, else id), created_at: i64 ms, thumbnail_url: Option<String>, glb_url: Option<String> }`. Only `SUCCEEDED` tasks become Items. Identity = `id`.
- **Thumb state** (app): `NotRequested | Loading | Ready(TextureHandle) | Failed` per Item id.
- **Download**: `{ item id, path under temp folder }`; lifecycle: created on "Show in Vitrine", removed on quit/Log out.
- Transitions: LoggedOut → Verifying (Log in) → LoggedIn | LoggedOut+error; LoggedIn → LoggedOut (Log out, or 401 on any call).
