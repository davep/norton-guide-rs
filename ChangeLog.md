# ChangeLog

## v1.0.0

**Released 2026-12-30**

- Bumped to "stable".

## v0.0.3

**Released 2026-12-29**

- Migrated to returning errors rather than allowing code to panic; also
  migrated various offsets to use `Option`.
  ([#8](https://github.com/davep/norton-guide-rs/pull/8))
- Added first-entry tracking and bounds-checked navigation.
  ([#9](https://github.com/davep/norton-guide-rs/pull/9))
- Add EOF-safe sequential entry iterator to `NortonGuide`.
  ([#10](https://github.com/davep/norton-guide-rs/pull/10))
- Added shared `Entry` accessors and paired `Link` items.
  ([#11](https://github.com/davep/norton-guide-rs/pull/11))
- Added plain-text helpers and structured DOS ColourAttribute.
  ([#12](https://github.com/davep/norton-guide-rs/pull/12))
- Exposed `Header` for lightweight guide inspection without loading menus.
  ([#13](https://github.com/davep/norton-guide-rs/pull/13))

## v0.0.2

**Released: 2026-12-29**

- Fixed the reading of see-also offsets.
  ([#6](https://github.com/davep/norton-guide-rs/pull/6))

## v0.0.1

**Released: 2026-11-26**

- Initial release.

[//]: # (ChangeLog.md ends here)
