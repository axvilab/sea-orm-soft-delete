# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to
[Semantic Versioning](https://semver.org/).

## [0.1.3] - 2026-12-01

### Changed

- Crate metadata: the homepage points to the crate's page on axvi.dev.

## [0.1.2] - 2026-12-01

### Changed

- Docs: the README and crate description describe the crate on its own, without comparisons
  to other frameworks.

## [0.1.1] - 2026-11-30

### Fixed

- `is_trashed` and so `soft_delete` / `restore` work for `deleted_at` columns of any type,
  not only chrono ones; before, a `time` or `jiff` column always read as trashed and
  `soft_delete` did nothing.
- An out-of-date copy of a model no longer overwrites `deleted_at` or runs the after-hook
  a second time: trash and restore check the state in the `UPDATE` itself.
- `force_delete` and `prune_trashed` run `after_force_delete` only for rows that were
  actually deleted; pruning stops with an error instead of looping when a chunk of rows
  cannot be deleted, and goes through rows in primary-key order.
- A naive `timestamp` column gets UTC values, so Postgres no longer shifts them by the
  session's time zone.

### Changed

- Docs: `deny_hard_delete` cannot stop bulk deletes; `restore` can hit
  `unique_while_kept`.

## [0.1.0] - 2026-11-29

### Added

- `SoftDelete` trait for entities: `deleted_at_column`, optional `updated_at_column`,
  `find_without_trashed`, `find_only_trashed`, `soft_delete_many`, `restore_many`.
- `SoftDeleteModel` for every model of such an entity: `is_trashed`, `soft_delete`,
  `restore`, `force_delete` and their `*_quietly` variants.
- Hooks: `before_*` / `after_*` for soft delete, restore and force delete; an error from a
  `before_*` hook cancels the operation.
- `TrashedQuery`: `without_trashed` / `only_trashed` on any `Select`.
- Pruning: `prune_trashed` (row by row, with hooks), `mass_prune_trashed`, `count_prunable`.
- `deny_hard_delete` guard for `ActiveModelBehavior::before_delete`.
- Migration helpers: `deleted_at_column` and `unique_while_kept` (partial unique index).

[0.1.3]: https://github.com/axvilab/sea-orm-soft-delete/releases/tag/v0.1.3
[0.1.2]: https://github.com/axvilab/sea-orm-soft-delete/releases/tag/v0.1.2
[0.1.1]: https://github.com/axvilab/sea-orm-soft-delete/releases/tag/v0.1.1
[0.1.0]: https://github.com/axvilab/sea-orm-soft-delete/releases/tag/v0.1.0
