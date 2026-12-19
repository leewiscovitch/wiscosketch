# wiscosketch

Sketches: a conversation with pictures, in rounds. An AI session puts a drawing in front of a person; the person
draws over it with a pen, adds a note and sends it back; the session reads the drawing and the note. Round after
round, live or later.

The parts (built in this order; only the spike exists so far):

| Path | What |
|---|---|
| `server/` | `sketchd`: the store on disk, the API, the page (Python 3, standard library) |
| `web/` | the page: Excalidraw's component with rounds, the draft and "Send round" |
| `app/` | a thin Tauri 2 app: a window on the server's page, with a tray, toasts and coming to the front |
| `sketchx/` | the client sessions use (Python 3, standard library) |
| `spike/` | the throwaway app that proved what the design leans on (`spike/README.md`, `docs/proofs.md`) |

Nothing here names the place it runs in: the server's address reaches the app and `sketchx` through their settings.
`tests/no_lab_values_test.sh` checks every tracked file for that, on every push.

Builds: GitHub Actions. A tag builds the app for Windows (NSIS) and Linux (AppImage, deb) and attaches the files
to a release (`.github/workflows/release.yml`).

MIT licence.
