# Changes from upstream

This is the Asciiverse packaging of [TheaTTYr](https://github.com/orhun/theattyr)
by Orhun Parmaksız: a terminal theatre for the VT100 animations of the 1980s
and early 1990s, collected at artscene.textfiles.com (Rust, Ratatui,
tui-term, vt100). Upstream is the `upstream` remote; the `asciiverse`
branch carries the changes below.

Built from upstream `master` at `209d377` (2024-10-26), one README commit
after the v0.1.10 tag. The version here is 0.1.10+20241026.

## Licence

MIT or Apache-2.0 at your option, "Copyright (c) 2024 Orhun Parmaksız" in
LICENSE-MIT (checked 2026-12-15). Its direct crates: clap, color-eyre,
ratatui, rust-embed, tachyonfx, tui-term, vt100, and signal-hook (added
here), all MIT, Apache-2.0 or both.

## Animations

- **Three are left out**: `dirty.vt`, `dogs.vt` and `safesex.vt`, with
  their descriptions in `src/animation.rs` and their rows in README.md.
  All 93 were played through a VT100 emulator and read, and those three
  are sexual. 90 remain.

## Code

- **Playback is paced by bytes, like a serial line.** Upstream fed the
  terminal one line per frame, and ten animations have no newlines at all
  (Don Bertino's Disneyland series, Beavis and Butt-Head, Bugs Bunny,
  Cartwheel and others), so they flashed past in a single frame. These
  files keep time by the speed of the line they were sent down. Now the
  terminal gets the bytes a line at `--baud` (default 19200, the VT100's
  fastest; ten bits a byte) would have delivered so far.
- **Each byte is fed once.** Every frame re-processed everything read so
  far into a terminal that had already seen it, which slowed playback as
  an animation went on.
- **The DEC Special Graphics set is drawn** (`src/charset.rs`). 43 of the
  animations switch to it, with `ESC ( 0`, or `ESC ) 0` and Shift Out, to
  draw lines, corners, scan lines and diamonds; the vt100 crate ignores
  character sets, so they showed `q`, `x` and `l` instead. A small
  translator in front of the parser follows G0, G1, SO and SI (and the UK
  set's pound sign). G1 starts as graphics, as on the Linux console:
  `xmas-04.vt` shifts to G1 without setting it.
- **Every film plays on a true 80x24.** The animations wrap at column 80
  and scroll at row 24; upstream sized the terminal to the pane, 76
  columns beside the list at 100x30, which broke the full-width ones. The
  terminal is now always 80x24, centred in the pane, untouched by a
  resize, and when the pane is narrower than 80 columns the list steps
  aside as a film starts (Tab brings it back).
- **`theattyr FILE` plays the file.** It selected it but never started.
- **SIGTERM and SIGHUP quit cleanly**, like q, with the terminal put back
  (before: echo and line editing left off).
- `bail!` written as a statement; rustc is phasing out the expression form.

## Packaging

- Upstream's workflows (`ci.yml`, `dist.yml`, `release.yml`) and
  `FUNDING.yml` are removed.
- `.github/workflows/release.yml`: static musl Linux (in Alpine), macOS and
  Windows MSVC, x86-64 and ARM64 each, packed as `theattyr-<target>` with
  both licences, README and this file, plus SHA256SUMS. Runs on our tags
  only (`*-av.*`).
- `asciiverse/record-preview.sh` records `asciiverse/theattyr.cast`, the
  catalog preview: 50 seconds at 100x30 of `theattyr` as av starts it,
  browsed down to Disneyland's Fantasy in the Sky, which plays.
  `asciiverse/drive.py` presses the keys.

av starts it as `theattyr` with no arguments: the list, then Enter plays.

## Checked

- Built, clippy clean, tests pass (seven new ones for the character sets);
  the Linux build in rust:1-alpine is static (2.2 MB).
- Linux, headless at 100x30: every animation's length matches its size at
  1,920 bytes a second (Fantasy in the Sky 65 s, The Twilight Zone 33 s);
  line drawing checked in The Twilight Zone, beer.vt and xmas-04.vt; q,
  Esc and Ctrl+C quit mid-film with status 0, and so do SIGTERM and SIGHUP
  with the terminal restored.
- macOS and Windows: not built here.

## Ours

- **How to play it, at the top of README.md.** A short note on installing
  and starting it with av; the original text follows unchanged.
