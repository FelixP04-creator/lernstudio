# Lernstudio für Apple-Geräte

Hier liegt alles, was aus dem Quellcode eine macOS-App macht. Gebaut wird auf
einem Mac – eine macOS-App lässt sich nicht von Windows aus erzeugen, weil
dafür Apples Compiler und Bibliotheken nötig sind.

## In vier Schritten auf dem Mac

1. **Werkzeuge einmalig installieren** (Terminal öffnen, Zeilen einzeln
   eingeben und Enter drücken):

   ```bash
   xcode-select --install
   ```

   Danach, falls Rust noch fehlt:

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   Das Terminal danach einmal schließen und neu öffnen.

2. **In den App-Ordner wechseln.** Der Ordner `app` muss auf dem Mac liegen
   (z. B. per AirDrop, USB-Stick oder iCloud Drive kopiert):

   ```bash
   cd pfad/zum/ordner/app
   ```

3. **Bauen:**

   ```bash
   bash apple/build-macos.sh
   ```

   Das Skript holt sich die nötigen Bausteine, baut die App für Apple Silicon
   **und** Intel und legt sie unter `apple/dist/Lernstudio.app` ab.

4. **Starten:** Im Finder `apple/dist` öffnen und doppelt auf **Lernstudio**
   klicken. Beim allerersten Mal blockt macOS die App, weil sie nicht bei
   Apple registriert ist: **Rechtsklick → Öffnen → Öffnen**. Danach startet sie
   normal.

## Optionen

| Befehl | Ergebnis |
| --- | --- |
| `bash apple/build-macos.sh` | Universal-App (Apple Silicon + Intel) |
| `bash apple/build-macos.sh arm64` | nur Apple Silicon, schneller gebaut |
| `bash apple/build-macos.sh x86_64` | nur Intel-Macs |
| `bash apple/build-macos.sh universal --dmg` | zusätzlich `Lernstudio-1.0.0-universal.dmg` zum Weitergeben |
| `bash apple/build-macos.sh universal --open` | baut und startet die App sofort |

## Wo die Sammlung liegt

Unter macOS speichert Lernstudio in:

```
~/Library/Application Support/Lernstudio/collection.lernstudio
```

Der Ordner `media` daneben enthält Bilder und Audio. Wer die Sammlung sichern
will, kopiert den ganzen Ordner `Lernstudio`. Mit der Umgebungsvariable
`LERNSTUDIO_HOME` lässt sich ein anderer Ort erzwingen.

## Weitergeben an andere

Die App ist **ad-hoc signiert** – das reicht, damit sie auf dem eigenen Mac
startet. Für andere Personen ohne Warnung braucht es ein Apple Developer-Konto
(99 €/Jahr):

```bash
export CODESIGN_IDENTITY="Developer ID Application: Dein Name (TEAMID)"
bash apple/build-macos.sh universal --dmg
```

Anschließend muss die `.dmg` noch bei Apple **notarisiert** werden
(`xcrun notarytool submit … --wait`, dann `xcrun stapler staple …`). Ohne diesen
Schritt zeigt macOS bei fremden Rechnern weiterhin die Warnung.

## iPhone und iPad

Eine echte iOS-App entsteht hier nicht: Sie braucht Xcode und eine
Swift-Oberfläche, und die verwendete Oberflächen-Bibliothek (egui) zeichnet
nicht auf iOS. Die App ist aber auf schmale Fenster eingeordnet (eine Spalte,
große Tippflächen, keine Hover-Abhängigkeiten).

Der übliche Weg zu iPhone und iPad wäre ein Web-Build (Rust → WebAssembly) und
dann „Zum Home-Bildschirm“ in Safari. Dafür müsste die Speicherung von Dateien
auf Browser-Speicher umgestellt werden; das ist noch nicht gebaut. Die
Vorbereitung dafür steckt schon drin: Das App-Symbol wird im Code gezeichnet
(`src/icon.rs`) und lässt sich in jeder Größe ausgeben, und die Pfade sind nach
Plattform getrennt (`src/platform.rs`).

## Was das Skript im Einzelnen tut

1. `cargo build --release` für `aarch64-apple-darwin` und `x86_64-apple-darwin`.
2. Beide Programme mit `lipo` zu einem Universal-Binary zusammenführen.
3. `Lernstudio.app` bauen: `Info.plist`, `PkgInfo`, Symbol
   (`apple/icon/Lernstudio.icns`) und Programm.
4. Ad-hoc signieren und die Signatur prüfen.
5. Auf Wunsch ein `.dmg` erzeugen.

Das Symbol wird von `cargo run --release --example gen_apple_icons` aus
`src/icon.rs` erzeugt – dieselbe Zeichnung wie das Fenstersymbol unter Windows,
nur mit dem Rand, den Apple für App-Symbole vorgibt. Die Dateien liegen fertig
in `apple/icon/`.
