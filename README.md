# Calcula

Scientific **RPN** calculator for Linux (GTK4). Stack display on the left, collapsible keypad on the right with Basic, Scientific, and Conversion tabs.

> Versão em português: [README.pt-BR.md](README.pt-BR.md)

## Requirements

- Stable Rust (`rustup`)
- GTK 4 (on Arch/CachyOS: `gtk4`)

## Run from source

```bash
./calcula.sh
# or
cargo run
```

If the `rustup` proxy fails in your environment, point PATH at the toolchain directly:

```bash
export PATH="$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH"
cargo run
```

The app is **single-instance** (`dev.calcula.Calcula`): a second launch only raises the existing window.

## Install (user-local)

```bash
make install
```

Installs into `~/.local` (binary, `.desktop` entry, and icon). Then:

```bash
calcula
```

Remove with:

```bash
make uninstall
```

Other options:

```bash
cargo install --path .
# or a local release binary
cargo build --release && ./target/release/calcula
```

## RPN usage

The stack grows upward; **X** is the top. Type a number and press **ENTER** to push it. Binary operators take Y and X and leave the result in X.

Example: `3 ENTER 4 +` → `7`.

Comma is the decimal separator. Integers are shown with a trailing comma (`5,`), as on classic RPN calculators.

### Tabs

| Tab | Contents |
|-----|----------|
| **Basic** | Four operations, %, Δ%, roots, powers, stack ops, memory, UNDO |
| **Scientific** | Trig, hyperbolics, logs, factorial, nCr/nPr, MOD, STO/RCL, … |
| **Conversion** | Units + physical constants (click to push onto the stack) |

The **⟩** / **⟨** button (or **Ctrl+0**) collapses the keypad so only the display remains.

### Stack with the mouse

- Left-click a level → copy it to X  
- Right-click → Copy, Move to X, Swap with X, Delete  

### Keyboard shortcuts

| Key | Action |
|-----|--------|
| `0`–`9`, numeric keypad | Digits |
| `,` `.` | Decimal |
| `Enter` | ENTER |
| `+` `-` `*` `/` | Arithmetic |
| `Backspace` | Delete digit / clear entry |
| `Esc` | Clear entry |
| `Delete` | DROP |
| `^` | yˣ |
| `!` | n! |
| `%` | % |
| `S` / `⇧S` | sin / asin |
| `C` / `⇧C` | cos / acos |
| `T` / `⇧T` | tan / atan |
| `L` / `⇧L` | ln / eˣ |
| `N` / `⇧N` | log / 10ˣ |
| `Q` / `⇧Q` | √x / x² |
| `R` | 1/x |
| `P` | π |
| `E` / `⇧E` | EXP / e |
| `X` / `⇧X` | X↔Y / LAST x |
| `U` | UNDO |
| `A` | ANS |
| `M` | MOD |
| `D` | Cycle DEG/RAD/GRAD |
| `F` | Cycle ALL/FIX/SCI/ENG |
| `Ctrl+C` / `Ctrl+V` | Copy / paste X |
| `Ctrl+Z` | UNDO |
| `Ctrl+Backspace` | CLS (clear stack) |
| `Ctrl+1` `2` `3` | Basic / Scientific / Conversion tab |
| `Ctrl+0` | Collapse or show the keypad |

Preferences (tab, collapsed panel, window size) are stored in `~/.config/calcula/settings.ini`.

## Tests

```bash
cargo test
make test
```

## License

MIT
