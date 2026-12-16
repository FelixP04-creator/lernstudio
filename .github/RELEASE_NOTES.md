## macOS-Download

1. Die `.dmg` unter **Assets** herunterladen und öffnen.
2. **Lernstudio** in den Ordner **Programme** ziehen.
3. App per Doppelklick starten.

### Erster Start: macOS blockt die App

Die App ist nicht bei Apple notarisiert (dafür braucht es ein kostenpflichtiges
Developer-Konto). macOS zeigt beim ersten Start deshalb eine Warnung. So
startet sie trotzdem:

**macOS 15 (Sequoia) und neuer**

1. Doppelklick auf **Lernstudio** → Hinweis „Apple konnte nicht überprüfen …" → **Fertig**.
2. **Systemeinstellungen → Datenschutz & Sicherheit** öffnen.
3. Nach unten scrollen zu „Lernstudio wurde blockiert" → **Trotzdem öffnen**.
4. Bestätigen und die App noch einmal starten.

**macOS 14 und älter**

Rechtsklick auf **Lernstudio** → **Öffnen** → im Dialog noch einmal **Öffnen**.

### Terminal-Alternative

Wer die Warnung dauerhaft für diese App abschalten will:

```bash
xattr -dr com.apple.quarantine /Applications/Lernstudio.app
```

### Systemvoraussetzungen

- macOS 11 oder neuer
- Apple Silicon und Intel (Universal-Binary)
- Keine Internetverbindung nötig, alle Daten bleiben lokal
