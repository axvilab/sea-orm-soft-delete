# sea-orm-soft-delete

Soft deletes for [SeaORM](https://www.sea-ql.org/SeaORM/): move rows to the trash,
restore them, prune old ones, and query without trashed rows.

- `post.soft_delete(db)`, `post.restore(db)`, `post.force_delete(db)`, `post.is_trashed()`
- hooks around each of them, like Laravel's model events, plus `*_quietly` variants
- `Posts::find_without_trashed()`, `Posts::find_only_trashed()`, `.without_trashed()` on any query
- bulk `soft_delete_many` / `restore_many`
- pruning like `Prunable` and `MassPrunable`
- a guard that turns SeaORM's hard `delete()` into an error
- migration helpers: the `deleted_at` column and a unique index that ignores trashed rows

## Installation

```toml
[dependencies]
sea-orm-soft-delete = "0.1"
```

## Usage

Add a nullable `deleted_at` column (see [Migrations](#migrations)) and mark the entity:

```rust
use sea_orm_soft_delete::SoftDelete;

impl SoftDelete for posts::Entity {
    fn deleted_at_column() -> Self::Column {
        posts::Column::DeletedAt
    }
}
```

Every `posts::Model` now has trash operations:

```rust
use sea_orm_soft_delete::SoftDeleteModel;

let post = post.soft_delete(&db).await?;   // deleted_at = now
assert!(post.is_trashed());

let post = post.restore(&db).await?;       // deleted_at = NULL
post.force_delete(&db).await?;            // DELETE, for good
```

Trashing a row twice keeps its original `deleted_at`. If the table has an
`updated_at` column, set it together with `deleted_at`, as Laravel does:

```rust
impl SoftDelete for posts::Entity {
    fn deleted_at_column() -> Self::Column {
        posts::Column::DeletedAt
    }

    fn updated_at_column() -> Option<Self::Column> {
        Some(posts::Column::UpdatedAt)
    }
}
```

## Hooks

Override any of them in the same `impl SoftDelete` block. An error from a `before_*`
hook cancels the operation.

| Hook | Laravel event | Runs |
|---|---|---|
| `before_soft_delete` | `deleting` | before a row goes to the trash |
| `after_soft_delete` | `trashed` | after it went there |
| `before_restore` | `restoring` | before a row leaves the trash |
| `after_restore` | `restored` | after it left |
| `before_force_delete` | `forceDeleting` | before a row is deleted for good |
| `after_force_delete` | `forceDeleted` | after that |

```rust
impl SoftDelete for posts::Entity {
    fn deleted_at_column() -> Self::Column {
        posts::Column::DeletedAt
    }

    async fn before_force_delete<C: ConnectionTrait>(post: &posts::Model, db: &C) -> Result<(), DbErr> {
        remove_cover_image(post).await;
        Ok(())
    }
}
```

`soft_delete_quietly`, `restore_quietly` and `force_delete_quietly` skip the hooks.
Bulk operations and `mass_prune_trashed` never run them, as Laravel's mass deletes
fire no events. Pass a `DatabaseTransaction` as `db` to make a hook and its change atomic.

## Guarding against hard deletes

In Laravel `delete()` on a soft-deleting model is soft. In SeaORM `post.delete(db)`
removes the row for good, so one forgotten call erases data. Make it an error:

```rust
#[async_trait::async_trait]
impl ActiveModelBehavior for posts::ActiveModel {
    async fn before_delete<C: ConnectionTrait>(self, _db: &C) -> Result<Self, DbErr> {
        sea_orm_soft_delete::deny_hard_delete()?;
        Ok(self)
    }
}
```

`force_delete` keeps working: it does not go through `ActiveModelBehavior`.

## Queries

```rust
use sea_orm_soft_delete::{SoftDelete, TrashedQuery};

let live = posts::Entity::find_without_trashed().all(&db).await?;
let trash = posts::Entity::find_only_trashed().all(&db).await?;

let in_category = posts::Entity::find()
    .filter(posts::Column::CategoryId.eq(1))
    .without_trashed()
    .all(&db)
    .await?;

let by_id = posts::Entity::find_by_id(5).without_trashed().one(&db).await?;
let comments = post.find_related(comments::Entity).without_trashed().all(&db).await?;
```

**Read this before using the package:** SeaORM has no global query scopes, so a plain
`posts::Entity::find()` still returns trashed rows. Laravel hides them automatically;
here you ask for it with `find_without_trashed()` or `.without_trashed()`. Keeping all
queries for an entity in one place (a repository module) makes that easy to get right.

There is no `with_trashed()`: a plain query already includes trashed rows.

## Many rows at once

```rust
let condition = Condition::all().add(posts::Column::CategoryId.eq(1));

let trashed = posts::Entity::soft_delete_many(&db, condition.clone()).await?;  // count
let restored = posts::Entity::restore_many(&db, condition).await?;             // count
```

## Pruning

Delete for good everything that has been in the trash longer than a given time,
for example from a scheduled task:

```rust
use chrono::Duration;

// How many rows would go, like `model:prune --pretend`
let pending = posts::Entity::count_prunable(&db, Duration::days(30)).await?;

// Like `Prunable`: one row at a time, with the force-delete hooks (to remove files, ...)
let removed = posts::Entity::prune_trashed(&db, Duration::days(30)).await?;

// Like `MassPrunable`: one DELETE query, no hooks
let removed = posts::Entity::mass_prune_trashed(&db, Duration::days(30)).await?;
```

## Migrations

The column, a nullable `timestamp with time zone`:

```rust
manager
    .alter_table(
        Table::alter()
            .table("posts")
            .add_column(sea_orm_soft_delete::deleted_at_column("deleted_at"))
            .to_owned(),
    )
    .await?;
```

A unique index that only covers rows outside the trash, so a trashed `hello` no longer
blocks a new `hello`:

```rust
manager
    .create_index(sea_orm_soft_delete::unique_while_kept(
        "posts_slug_kept",
        "posts",
        ["slug"],
        "deleted_at",
    ))
    .await?;
// CREATE UNIQUE INDEX posts_slug_kept ON posts (slug) WHERE deleted_at IS NULL
```

This is cleaner than Laravel's usual `unique(slug, deleted_at)`, which lets two live rows
share a slug because `NULL` never equals `NULL`. Partial indexes work in Postgres and
SQLite; MySQL does not support them.

## Testing

The package tests run against in-memory SQLite, no database server needed:

```sh
cargo test
```

## License

MIT
