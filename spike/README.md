# spike: a throwaway app, kept as the record

Not the app. A Tauri 2 app made only to prove, before any code leans on it, what the design of Sketches assumed
(the pen in the window, two commands allowed at run time for one origin, the window to the front, a toast, a hidden
window's event stream, the updater with its address given at run time). What each proof showed: `docs/proofs.md`.

- `src/`: the app's own page (an address and "Go"; the updater's address and "Check for an update")
- `src-tauri/`: the app: a tray (Show, Check for an update, Quit), closing hides it, the commands `go`, `notify`,
  `front`, `update`; at "Go" a capability is added for that one origin with `notify` and `front` only
- `page/`: the stand-in's page: a button per command, an `EventSource` on `/events`, a log of what happened
- `standin.py`: a stand-in server (Python, standard library): the page, an event stream (`tick` every 20 s), `/emit`,
  `/log` (the page's log lines, kept in `standin-<port>.log`), `/app/` (the updater's files)

Built by `.github/workflows/release.yml` on a tag `spike-N`. Run the stand-in: `python3 standin.py 8765`.
