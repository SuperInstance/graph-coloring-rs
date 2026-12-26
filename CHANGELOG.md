# Changelog

## [0.2.0]
### Fixed
- `chromatic_upper_bound` could be below the true number on a disconnected graph.
- Exact search no longer overflows the stack on large graphs, and skips
  colorings that only rename colors.
- A partial or out-of-range greedy order, or a coloring of the wrong length, no
  longer gives an invalid result or panics.

### Changed
- `add_edge` returns `bool`; `num_colors` counts distinct colors.
- License is MIT.
## [0.1.0] - 2026-06-08
### Added
- Initial release
