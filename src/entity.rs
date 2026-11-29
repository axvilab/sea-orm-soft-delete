use std::future::Future;

use chrono::{DateTime, Duration, Utc};
use sea_orm::{
    sea_query::Expr, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, QueryFilter,
    Select,
};

use crate::query::TrashedQuery;

/// Marks an entity as soft-deletable and adds table-wide trash operations.
///
/// The column must be a nullable timestamp, preferably with a time zone
/// (`timestamp with time zone` in Postgres). [`deleted_at_column`](crate::deleted_at_column)
/// builds it in a migration.
pub trait SoftDelete: EntityTrait {
    /// The `deleted_at` column: `NULL` while the row is kept, a timestamp once trashed.
    fn deleted_at_column() -> Self::Column;

    /// `find()` without trashed rows: what most queries want.
    #[must_use]
    fn find_without_trashed() -> Select<Self> {
        Self::find().without_trashed()
    }

    /// `find()` limited to trashed rows, e.g. for a trash view.
    #[must_use]
    fn find_only_trashed() -> Select<Self> {
        Self::find().only_trashed()
    }

    /// Moves every kept row matching `condition` to the trash and returns how many
    /// moved. Rows already in the trash keep their original `deleted_at`.
    ///
    /// # Errors
    ///
    /// When the database query fails.
    fn soft_delete_many<C>(
        db: &C,
        condition: Condition,
    ) -> impl Future<Output = Result<u64, DbErr>> + Send
    where
        C: ConnectionTrait,
    {
        async move {
            let result = Self::update_many()
                .col_expr(Self::deleted_at_column(), Expr::value(Utc::now()))
                .filter(condition)
                .filter(Self::deleted_at_column().is_null())
                .exec(db)
                .await?;
            Ok(result.rows_affected)
        }
    }

    /// Restores every trashed row matching `condition` and returns how many came back.
    ///
    /// # Errors
    ///
    /// When the database query fails.
    fn restore_many<C>(
        db: &C,
        condition: Condition,
    ) -> impl Future<Output = Result<u64, DbErr>> + Send
    where
        C: ConnectionTrait,
    {
        async move {
            let result = Self::update_many()
                .col_expr(
                    Self::deleted_at_column(),
                    Expr::value(None::<DateTime<Utc>>),
                )
                .filter(condition)
                .filter(Self::deleted_at_column().is_not_null())
                .exec(db)
                .await?;
            Ok(result.rows_affected)
        }
    }

    /// Deletes for good every row that has been in the trash longer than `older_than`,
    /// like Laravel's `Prunable`. Returns how many rows were removed.
    ///
    /// # Errors
    ///
    /// When the database query fails.
    fn prune_trashed<C>(
        db: &C,
        older_than: Duration,
    ) -> impl Future<Output = Result<u64, DbErr>> + Send
    where
        C: ConnectionTrait,
    {
        async move {
            let cutoff = Utc::now() - older_than;
            let result = Self::delete_many()
                .filter(Self::deleted_at_column().lt(cutoff))
                .exec(db)
                .await?;
            Ok(result.rows_affected)
        }
    }
}
