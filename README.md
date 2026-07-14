# deck

*Turn Markdown into terminal slides.*

`deck` splits a Markdown document on horizontal rules (`---`) into slides and
presents them one at a time, centered, with progress dots. Syntax-highlighted
code, tables, lists and quotes all render. Turn any notes file into a talk
without leaving the terminal.

Built with [ratatui](https://crates.io/crates/ratatui),
[pulldown-cmark](https://crates.io/crates/pulldown-cmark) and
[syntect](https://crates.io/crates/syntect).

## Features

- Slides delimited by `---` (or `***` / `___`)
- Centered rendering with progress dots and a slide counter
- Full Markdown: headings, code blocks, tables, lists, blockquotes
- Keyboard navigation

## Install

```bash
cargo install --path .
```

## Usage

```bash
deck slides.md                # present
```

| Key | Action |
|---|---|
| `→`/`↓`/`Space`/`j` | next slide |
| `←`/`↑`/`k` | previous slide |
| `g`/`G` | first / last · `q`/`Esc` quit |

### Example deck

```markdown
# Title slide

A short talk.

---

## Point one

- a
- b

---

# Thanks!
```

## Status

~2.8 MB binary, ~10 ms startup.

License: MIT.
