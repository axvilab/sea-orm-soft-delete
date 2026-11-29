//! Soft deletes for [SeaORM](https://www.sea-ql.org/SeaORM/): a row is moved to the
//! trash by setting `deleted_at`, can be restored, and is pruned for good later.
//!
//! ```ignore
//! use sea_orm_soft_delete::{SoftDelete, SoftDeleteModel};
//!
//! impl SoftDelete for posts::Entity {
//!     fn deleted_at_column() -> Self::Column {
//!         posts::Column::DeletedAt
//!     }
//! }
//!
//! let post = post.soft_delete(db).await?;      // deleted_at = now
//! let live = posts::Entity::find_without_trashed().all(db).await?;
//! let post = post.restore(db).await?;          // deleted_at = NULL
//! ```
//!
//! `SeaORM` has no global query scopes, so `Entity::find()` still returns trashed
//! rows. Use [`SoftDelete::find_without_trashed`] or
//! [`TrashedQuery::without_trashed`] wherever trashed rows must stay hidden.

mod entity;
mod guard;
mod model;
mod query;
mod row;
mod schema;

pub use entity::SoftDelete;
pub use guard::deny_hard_delete;
pub use model::SoftDeleteModel;
pub use query::TrashedQuery;
pub use schema::{deleted_at_column, unique_while_kept};
