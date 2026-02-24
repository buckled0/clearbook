# Clearbook

UK contractor finance tracker — month-by-month revenue, tax, and personal budgeting, backed by a local SQLite database.

---

## Running in development

```bash
cargo run
```

---

## Building a macOS .app

### 1. Add your app icon

Place a **1024×1024 PNG** at `assets/icon.png`. The build script will generate all required sizes automatically using macOS's built-in `sips` tool.

### 2. Run the build script

```bash
chmod +x build_mac.sh
./build_mac.sh
```

This will:
- Install `cargo-packager` if not already present
- Resize your icon into all required sizes
- Compile a release binary
- Wrap it in a `.app` bundle at `target/release/bundle/macos/Clearbook.app`

### 3. Install it

Drag `Clearbook.app` to your `/Applications` folder. Done.

---

## Building a .dmg installer

Uncomment the `[macos.dmg]` section in `Packager.toml`, then re-run `./build_mac.sh`.

You'll get a `Clearbook.dmg` that opens with the standard drag-to-Applications installer window.

> **Code signing**: Without an Apple Developer certificate the app will show a Gatekeeper warning on first launch. Right-click → Open to bypass it, or sign with `codesign --deep --force --sign - Clearbook.app` for local use.

---

## Alternative: cargo-bundle

If you prefer `cargo-bundle` over `cargo-packager`:

```bash
cargo install cargo-bundle
cargo bundle --release
```

The `[package.metadata.bundle]` section in `Cargo.toml` is already configured for this.

---

## Database location

Data is stored at:
```
~/Library/Application Support/clearbook/clearbook.db
```

You can open this with any SQLite browser (e.g. [DB Browser for SQLite](https://sqlitebrowser.org/)) to inspect or back up your records.

---

## Project structure

```
clearbook/
├── Packager.toml          ← cargo-packager config
├── Cargo.toml             ← workspace root + cargo-bundle metadata
├── build_mac.sh           ← one-command build script
├── assets/
│   └── icon.png           ← your 1024x1024 source icon (add this)
├── frontend/
│   └── index.html         ← the entire UI (HTML/CSS/JS)
├── entity/                ← SeaORM entity (month_records table)
└── src/
    ├── main.rs            ← tao window + wry webview + IPC event loop
    ├── db.rs              ← SQLite init + CRUD helpers
    └── ipc.rs             ← JSON IPC message dispatcher
```
