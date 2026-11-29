use sea_orm::{ColumnTrait, QueryFilter, Select};

use crate::entity::SoftDelete;

/// Trash filters for any query on a [`SoftDelete`] entity.
///
/// ```ignore
/// use sea_orm_soft_delete::TrashedQuery;
///
/// let posts = posts::Entity::find()
///     .filter(posts::Column::CategoryId.eq(1))
///     .without_trashed()
///     .all(db)
///     .await?;
/// ```
///
/// There is no `with_trashed()`: a plain query already includes trashed rows.
pub trait TrashedQuery {
    /// Keeps only rows that are not in the trash.
    #[must_use]
    fn without_trashed(self) -> Self;

    /// Keeps only rows that are in the trash.
    #[must_use]
    fn only_trashed(self) -> Self;
}

impl<E: SoftDelete> TrashedQuery for Select<E> {
    fn without_trashed(self) -> Self {
        self.filter(E::deleted_at_column().is_null())
    }

    fn only_trashed(self) -> Self {
        self.filter(E::deleted_at_column().is_not_null())
    }
}
