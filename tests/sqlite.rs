//! Runs against an in-memory SQLite database, so the package needs no server to test.

use chrono::{Duration, Utc};
use sea_orm::{
    entity::prelude::*, sea_query::Expr, ActiveValue::Set, Condition, Database, DatabaseConnection,
    Schema,
};
use sea_orm_soft_delete::{unique_while_kept, SoftDelete, SoftDeleteModel, TrashedQuery};

#[allow(clippy::empty_enums)] // the test table has no relations
mod post {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "posts")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub slug: String,
        pub deleted_at: Option<DateTimeWithTimeZone>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

impl SoftDelete for post::Entity {
    fn deleted_at_column() -> Self::Column {
        post::Column::DeletedAt
    }
}

async fn db() -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    let table = Schema::new(db.get_database_backend()).create_table_from_entity(post::Entity);
    db.execute(&table).await.unwrap();
    db.execute(&unique_while_kept(
        "posts_slug_kept",
        post::Entity,
        [post::Column::Slug],
        post::Column::DeletedAt,
    ))
    .await
    .unwrap();
    db
}

async fn create(db: &DatabaseConnection, slug: &str) -> post::Model {
    post::ActiveModel {
        slug: Set(slug.to_string()),
        ..Default::default()
    }
    .insert(db)
    .await
    .unwrap()
}

async fn slugs(query: Select<post::Entity>, db: &DatabaseConnection) -> Vec<String> {
    query
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|post| post.slug)
        .collect()
}

#[tokio::test]
async fn soft_delete_hides_the_row_from_kept_queries() {
    let db = db().await;
    create(&db, "kept").await;
    let trashed = create(&db, "trashed").await.soft_delete(&db).await.unwrap();

    assert!(trashed.is_trashed());
    assert_eq!(
        slugs(post::Entity::find_without_trashed(), &db).await,
        ["kept"]
    );
    assert_eq!(
        slugs(post::Entity::find_only_trashed(), &db).await,
        ["trashed"]
    );
    assert_eq!(slugs(post::Entity::find(), &db).await, ["kept", "trashed"]);
}

#[tokio::test]
async fn filters_combine_with_other_conditions() {
    let db = db().await;
    create(&db, "a").await;
    create(&db, "b").await.soft_delete(&db).await.unwrap();

    let query = post::Entity::find()
        .filter(post::Column::Slug.is_in(["a", "b"]))
        .without_trashed();

    assert_eq!(slugs(query, &db).await, ["a"]);
}

#[tokio::test]
async fn restore_brings_the_row_back() {
    let db = db().await;
    let post = create(&db, "hello").await.soft_delete(&db).await.unwrap();

    let post = post.restore(&db).await.unwrap();

    assert!(!post.is_trashed());
    assert_eq!(
        slugs(post::Entity::find_without_trashed(), &db).await,
        ["hello"]
    );
}

#[tokio::test]
async fn trashing_twice_keeps_the_first_timestamp() {
    let db = db().await;
    let first = create(&db, "hello").await.soft_delete(&db).await.unwrap();

    let second = first.clone().soft_delete(&db).await.unwrap();

    assert_eq!(first.deleted_at, second.deleted_at);
}

#[tokio::test]
async fn force_delete_removes_the_row() {
    let db = db().await;
    let post = create(&db, "hello").await;

    let result = post.force_delete(&db).await.unwrap();

    assert_eq!(result.rows_affected, 1);
    assert_eq!(post::Entity::find().count(&db).await.unwrap(), 0);
}

#[tokio::test]
async fn trashes_and_restores_many_rows() {
    let db = db().await;
    for slug in ["a", "b", "c"] {
        create(&db, slug).await;
    }
    let ab = Condition::all().add(post::Column::Slug.is_in(["a", "b"]));

    let trashed = post::Entity::soft_delete_many(&db, ab.clone())
        .await
        .unwrap();
    let again = post::Entity::soft_delete_many(&db, ab.clone())
        .await
        .unwrap();
    assert_eq!((trashed, again), (2, 0));
    assert_eq!(
        slugs(post::Entity::find_without_trashed(), &db).await,
        ["c"]
    );

    let restored = post::Entity::restore_many(&db, ab).await.unwrap();
    assert_eq!(restored, 2);
    assert_eq!(
        slugs(post::Entity::find_without_trashed(), &db).await,
        ["a", "b", "c"]
    );
}

#[tokio::test]
async fn prunes_only_rows_trashed_long_ago() {
    let db = db().await;
    create(&db, "kept").await;
    create(&db, "recent").await.soft_delete(&db).await.unwrap();
    create(&db, "old").await.soft_delete(&db).await.unwrap();
    post::Entity::update_many()
        .col_expr(
            post::Column::DeletedAt,
            Expr::value(Utc::now() - Duration::days(40)),
        )
        .filter(post::Column::Slug.eq("old"))
        .exec(&db)
        .await
        .unwrap();

    let pruned = post::Entity::prune_trashed(&db, Duration::days(30))
        .await
        .unwrap();

    assert_eq!(pruned, 1);
    assert_eq!(slugs(post::Entity::find(), &db).await, ["kept", "recent"]);
}

#[tokio::test]
async fn a_trashed_slug_can_be_used_again() {
    let db = db().await;
    create(&db, "hello").await.soft_delete(&db).await.unwrap();

    create(&db, "hello").await;

    assert_eq!(slugs(post::Entity::find(), &db).await, ["hello", "hello"]);
}

#[tokio::test]
async fn two_kept_rows_cannot_share_a_slug() {
    let db = db().await;
    create(&db, "hello").await;

    let duplicate = post::ActiveModel {
        slug: Set("hello".to_string()),
        ..Default::default()
    }
    .insert(&db)
    .await;

    assert!(duplicate.is_err());
}
