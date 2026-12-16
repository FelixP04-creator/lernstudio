# Lernstudio

Lern-App für Karteikarten mit FSRS-6-Planung — lokal, offline, ohne Konto.
Geschrieben in Rust mit egui, läuft auf Windows, macOS und Linux.

## Download

**Mac:** [Aktuelle Version herunterladen](https://github.com/FelixP04-creator/lernstudio/releases/latest) — `.dmg` öffnen,
App nach **Programme** ziehen. Beim ersten Start blockt macOS die App, weil sie
nicht bei Apple notarisiert ist. Die Anleitung dazu steht in den
[Release-Notes](https://github.com/FelixP04-creator/lernstudio/releases/latest).

**Windows / Linux:** selbst bauen (siehe unten).

## Funktionen

- Deckbaum mit beliebiger Tiefe, Kartenvorlagen mit Feldern
- FSRS-6-Planung mit einstellbaren Parametern
- Volltextsuche über alle Karten
- Statistik: Wiederholungen, Trefferquote, Fälligkeit, Streak
- Sammlung als eine Datei (`collection.lernstudio`), Medien in einem Ordner daneben
- Bildschirmfotos über `--screenshot <pfad>` (für Tests)

## Selbst bauen

Voraussetzung: [Rust](https://rustup.rs) (stable).

```bash
cargo build --release
cargo run --release
```

Tests:

```bash
cargo test --release
```

### macOS

Auf einem Mac, mit Xcode Command Line Tools:

```bash
xcode-select --install
bash apple/build-macos.sh            # Universal-App: Apple Silicon + Intel
bash apple/build-macos.sh --dmg      # zusätzlich eine .dmg
```

Ergebnis liegt unter `apple/dist/Lernstudio.app`. Details stehen in
[`apple/README.md`](apple/README.md).

Ein fertiges macOS-Binary entsteht auch automatisch über GitHub Actions: Ein Tag
`v1.0.0` pushen baut die App auf einem macOS-Runner und hängt die `.dmg` an das
Release.

## Wo die Daten liegen

| System | Ort |
| --- | --- |
| Windows | `%APPDATA%\Lernstudio\` |
| macOS | `~/Library/Application Support/Lernstudio/` |
| Linux | `~/.local/share/Lernstudio/` |

Mit der Umgebungsvariable `LERNSTUDIO_HOME` lässt sich ein anderer Ort erzwingen.
Zum Sichern reicht es, den ganzen Ordner zu kopieren.

## iPhone und iPad

Aktuell nicht unterstützt. egui zeichnet nicht auf iOS; der Weg dorthin wäre ein
WebAssembly-Build mit „Zum Home-Bildschirm" in Safari, wofür die Speicherung auf
Browser-Speicher umgestellt werden müsste.

## Lizenz

Noch nicht festgelegt.
