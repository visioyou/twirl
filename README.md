# Twirl

Twirl is a name wheel. Paste a list of names, spin the wheel, and let luck
decide. Teachers picking a student, giveaways, door prizes, arisan, who buys
coffee today. No sign up, no account, just spin.

The winner is picked by the Rust server, not by the browser, so every spin
stays fair and nobody can rig the result from the console.

## Screenshot

![Twirl on desktop](docs/screenshots/desktop.png)

## Features

- Type or paste names, one per line. The wheel updates as you type.
- Big colorful canvas wheel with a smooth spin that slows down and lands
  exactly on the winner the server picked.
- Tick sounds as slices pass the pointer and a short win sound, made with
  WebAudio. No audio files. Mute it any time.
- Save several name lists, one per class or event. Create, switch, rename,
  and delete lists. They live in your browser.
- Import names from a CSV or TXT file, or paste rows from a spreadsheet
  straight into the names box. Tabs, commas, and new lines all work. Choose
  to replace the current names or add to them.
- Weighted names: write a name twice and it gets two slices, so its chance
  doubles.
- Five wheel color palettes, dark and light mode, and your own image in the
  center of the wheel, saved on your device.
- Nine interface languages, switchable in the header: English, Bahasa Indonesia, Bahasa Melayu, Español, Nederlands, 한국어, 日本語, 中文, and العربية (right-to-left). The first visit follows the browser language.
- Winner announcement with confetti, spin again, or remove the winner from
  the wheel for the next round.
- Winner history with the time of each pick.
- Shuffle the list, sort it A to Z, load example names, or clear everything.
- Share a list with a link. The names travel inside the URL, nothing is
  stored on the server.
- Fullscreen mode for projectors and big screens.
- Works on phones and desktops. Press space to spin.

## Tech

- Backend: Rust with Axum and Tokio
- Random pick: `rand` crate, server side
- Frontend: plain HTML, CSS, and JavaScript with a canvas wheel. No build
  step, no framework.
- The Rust server serves both the page and the API from one binary.

## Run it

You need Rust installed. Then:

```bash
cargo run
```

Open http://localhost:3000 in your browser.

To use another port:

```bash
PORT=8080 cargo run
```

For a release build:

```bash
cargo build --release
./target/release/twirl
```

## API

Pick a winner:

```bash
curl -X POST http://localhost:3000/api/spin \
  -H "Content-Type: application/json" \
  -d '{"names": ["Ava", "Bima", "Citra"]}'
```

Response:

```json
{ "winner": "Bima", "index": 1, "total": 3 }
```

Health check: `GET /api/health`

## Deployment

Twirl is one Rust binary plus the `static/` folder, so hosting it later is
simple. Nothing is hosted yet. When you are ready:

1. Build the release binary: `cargo build --release`
2. Copy `target/release/twirl` and the `static/` folder to a small VPS or a
   container host, keeping them side by side.
3. Run it behind a reverse proxy such as Caddy or nginx for HTTPS, and set
   the port with the `PORT` environment variable.

There is no database to manage. Lists, settings, and the center image stay
in each visitor's browser.

## Project layout

```
twirl/
├── Cargo.toml
├── src/
│   └── main.rs        Rust server and spin API
├── static/
│   └── index.html     The whole frontend
└── docs/
    └── screenshots/
```

## License

Twirl is released under the [MIT License](LICENSE). Use it, copy it, change
it, ship it. Just keep the copyright notice.
