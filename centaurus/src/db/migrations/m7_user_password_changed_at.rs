use sea_orm_migration::{prelude::*, schema::*};

use crate::db::migrations::m3_user::User;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// When the password last changed: tokens issued before are no longer accepted.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager
      .alter_table(
        Table::alter()
          .table(User::Table)
          .add_column(timestamp_with_time_zone_null(User::PasswordChangedAt))
          .to_owned(),
      )
      .await
  }

  async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager
      .alter_table(
        Table::alter()
          .table(User::Table)
          .drop_column(User::PasswordChangedAt)
          .to_owned(),
      )
      .await
  }
}
