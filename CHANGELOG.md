# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to
[Semantic Versioning](https://semver.org/).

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

[0.1.0]: https://github.com/axvilab/sea-orm-soft-delete/releases/tag/v0.1.0
