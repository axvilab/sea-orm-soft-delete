use std::future::Future;

use chrono::{DateTime, Utc};
use sea_orm::{
    sea_query::Expr, ColumnTrait, Condition, ConnectionTrait, DbErr, DeleteResult, EntityTrait,
    FromQueryResult, Iterable, ModelTrait, PrimaryKeyToColumn, QueryFilter, Value,
};

use crate::entity::SoftDelete;

/// Trash operations on one row. Every `Model` of a [`SoftDelete`] entity gets them.
///
/// ```ignore
/// use sea_orm_soft_delete::SoftDeleteModel;
///
/// let post = post.soft_delete(db).await?;
/// assert!(post.is_trashed());
/// let post = post.restore(db).await?;
/// ```
pub trait SoftDeleteModel:
    ModelTrait<Entity: SoftDelete<Model = Self>> + FromQueryResult + Send
{
    /// Whether the row is in the trash.
    fn is_trashed(&self) -> bool {
        !is_null(&self.get(<Self::Entity as SoftDelete>::deleted_at_column()))
    }

    /// Moves the row to the trash and returns it as stored. A row that is
    /// already trashed is returned unchanged and keeps its original `deleted_at`.
    ///
    /// # Errors
    ///
    /// When the database query fails or the row no longer exists.
    fn soft_delete<C>(self, db: &C) -> impl Future<Output = Result<Self, DbErr>> + Send
    where
        C: ConnectionTrait,
    {
        async move {
            if self.is_trashed() {
                return Ok(self);
            }
            let row = primary_key_condition(&self);
            Self::Entity::update_many()
                .col_expr(
                    <Self::Entity as SoftDelete>::deleted_at_column(),
                    Expr::value(Utc::now()),
                )
                .filter(row.clone())
                .exec(db)
                .await?;
            reload::<Self, C>(db, row).await
        }
    }

    /// Takes the row out of the trash and returns it as stored.
    ///
    /// # Errors
    ///
    /// When the database query fails or the row no longer exists.
    fn restore<C>(self, db: &C) -> impl Future<Output = Result<Self, DbErr>> + Send
    where
        C: ConnectionTrait,
    {
        async move {
            let row = primary_key_condition(&self);
            Self::Entity::update_many()
                .col_expr(
                    <Self::Entity as SoftDelete>::deleted_at_column(),
                    Expr::value(None::<DateTime<Utc>>),
                )
                .filter(row.clone())
                .exec(db)
                .await?;
            reload::<Self, C>(db, row).await
        }
    }

    /// Deletes the row for good, trashed or not. Same as `SeaORM`'s `delete`,
    /// named to make the intent obvious next to [`soft_delete`](Self::soft_delete).
    ///
    /// # Errors
    ///
    /// When the database query fails.
    fn force_delete<C>(self, db: &C) -> impl Future<Output = Result<DeleteResult, DbErr>> + Send
    where
        C: ConnectionTrait,
    {
        async move {
            Self::Entity::delete_many()
                .filter(primary_key_condition(&self))
                .exec(db)
                .await
        }
    }
}

impl<M> SoftDeleteModel for M where
    M: ModelTrait<Entity: SoftDelete<Model = M>> + FromQueryResult + Send
{
}

/// `WHERE pk = <this row's pk>`, for any primary key shape.
fn primary_key_condition<M: ModelTrait>(model: &M) -> Condition {
    <<M::Entity as EntityTrait>::PrimaryKey as Iterable>::iter().fold(
        Condition::all(),
        |condition, key| {
            let column = key.into_column();
            condition.add(column.eq(model.get(column)))
        },
    )
}

async fn reload<M, C>(db: &C, row: Condition) -> Result<M, DbErr>
where
    M: ModelTrait<Entity: EntityTrait<Model = M>> + FromQueryResult,
    C: ConnectionTrait,
{
    M::Entity::find()
        .filter(row)
        .one(db)
        .await?
        .ok_or_else(|| DbErr::RecordNotFound("the soft-deleted row no longer exists".to_string()))
}

/// SQL `NULL` in a timestamp column, whichever chrono type the entity uses.
const fn is_null(value: &Value) -> bool {
    matches!(
        value,
        Value::ChronoDateTime(None)
            | Value::ChronoDateTimeUtc(None)
            | Value::ChronoDateTimeLocal(None)
            | Value::ChronoDateTimeWithTimeZone(None)
    )
}
