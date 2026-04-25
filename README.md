# Knit

Knit is a Rust terminal UI and CLI pattern generator that adapts topology concepts to knitting and crochet design. It turns gauge, dimensions, shape topology, and coarse curvature into a human-readable increase/decrease schedule.

Implemented core instruments:

- Gauge + dimension conversion from inches or centimeters to stitch/row counts.
- Topological classification for open panels, tubes, sphere-like hats/caps, tori, and sweater-like surfaces using genus, openings, and Euler characteristic.
- Curvature-driven shaping schedules with warnings for aggressive shaping.
- Text pattern rendering plus simple ASCII topology maps.
- TUI mode for interactive terminal viewing; non-TTY mode prints plain text for CI and scripts.

## Install

```bash
cargo install --path .
```

Or build locally:

```bash
cargo build --release
```

## Usage

Print a default hat/cap pattern:

```bash
knit --no-tui
```

Generate a compact sock/tube sample:

```bash
knit --shape tube --circumference 8 --height 6 --rows 12 --no-tui
```

Use metric dimensions for a panel:

```bash
knit --shape panel --circumference 30 --height 10 --unit cm --no-tui
```

Explore a torus-like topology:

```bash
knit --shape torus --circumference 18 --height 4 --rows 24 --no-tui
```

When run in an interactive terminal without `--no-tui`, Knit opens a ratatui/crossterm interface. Press `q` or `Esc` to quit. In non-TTY environments it automatically prints the text summary instead of entering raw mode.

## CLI options

```text
--shape <SHAPE>             hat/sphere, tube/sock, panel, torus, sweater
--circumference <NUMBER>    circumference or panel width
--height <NUMBER>           height/depth/length
--unit <cm|inch>            unit for dimensions
--stitches-per-inch <N>     stitch gauge
--rows-per-inch <N>         row gauge
--rows <N>                  override generated row count
--no-tui                    force text output
```

## Test

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test
cargo build --release
```

## Notes

This is a drafting aid, not a physical guarantee. Swatch, block, and fit-check before committing expensive yarn. The curvature warnings identify rows where shaping density may pucker, ruffle, or need redistribution.
