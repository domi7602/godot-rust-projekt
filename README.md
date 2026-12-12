# GodotRustStarter

Starterprojekt für **godot-rust (gdext)** — Rust-Bindings für Godot 4.

## Struktur

- `godot/` — Godot-Projekt (4.8), lädt die Rust-Extension über `HelloWorld.gdextension`
- `rust/` — Rust-Crate (cdylib), baut `libgodot_rust_starter.so`

## Bauen & Starten

```sh
cd rust && cargo build          # Extension bauen
godot --path ../godot           # Projekt im Editor öffnen
```

Oder mit cargo-godot (installiert): `cargo godot run` aus `rust/`.

## Testen (headless)

```sh
godot --headless --path godot --quit-after 3
```

Erwartete Ausgabe: `GDScript: Scene gestartet` + `Hallo aus Rust (gdext 0.5)!`

## Wie es zusammenhängt

1. `rust/src/lib.rs`: `#[gdextension]` registriert den Entry-Point `gdext_rust_init`;
   `Greeter` ist eine in Godot registrierte Klasse (basis: Node2D) mit `#[func] hello()`.
2. `godot/HelloWorld.gdextension` sagt Godot, wo die `.so` liegt.
3. `godot/main.gd` instanziiert `Greeter` und ruft `hello()` auf.

Docs: https://godot-rust.github.io/book/
