# norton-guide

[![crates.io](https://img.shields.io/crates/v/norton-guide.svg)](https://crates.io/crates/norton-guide)
[![docs.rs](https://docs.rs/norton-guide/badge.svg)](https://docs.rs/norton-guide)
[![CI](https://github.com/davep/norton-guide-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/davep/norton-guide-rs/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/davep/norton-guide-rs)](LICENSE)

`norton-guide` is a Rust library for reading Norton Guide (and Expert Help)
database files.

Norton Guide was a hypertext help and documentation system widely used under
MS-DOS in the late 1980s and 1990s. This library provides types and functions
for inspecting guide headers, reading menus, loading and iterating through
short and long entries, following links and "see also" references, and parsing
the embedded formatting codes and DOS text encoding.

## Installation

Add `norton-guide` to your project using Cargo:

```sh
cargo add norton-guide
```

Or add it to your `Cargo.toml`:

```toml
[dependencies]
norton-guide = "0.0.3"
```

## Basic usage

```rust
use norton_guide::{NortonGuide, NortonGuideError};

fn main() -> Result<(), NortonGuideError> {
    let mut guide = NortonGuide::open("example.ng")?;

    println!("Title: {}", guide.title());
    for menu in guide.menus() {
        println!("Menu: {}", menu.title());
    }

    let first = guide.load_first()?;
    println!("{}", first.plain_text());

    Ok(())
}
```

## Documentation

API documentation is available on [docs.rs](https://docs.rs/norton-guide), and
the crate is published on [crates.io](https://crates.io/crates/norton-guide).

## License

This project is licensed under the GNU General Public License v3.0. See
[LICENSE](LICENSE) for details.

[//]: # (README.md ends here)
