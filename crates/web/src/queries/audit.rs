use anyhow::Result;
use entity::audit_log;
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, DatabaseConnection, EntityTrait, QueryOrder, QuerySelect,
    Set,
};

/// Writes one line into the audit log: who did what to what.
/// Pass a transaction as `db`, so the change and its log line are one unit:
/// either both happen or neither.
pub async fn log_action<C: ConnectionTrait>(
    db: &C,
    actor_id: Option<i32>,
    action: &str,
    target_type: &str,
    target_id: &str,
    detail: &str,
) -> Result<()> {
    audit_log::ActiveModel {
        actor_id: Set(actor_id),
        action: Set(action.to_string()),
        target_type: Set(target_type.to_string()),
        target_id: Set(target_id.to_string()),
        detail: Set(detail.to_string()),
        ..Default::default()
    }
    .insert(db)
    .await?;

    Ok(())
}

/// The newest lines first.
pub async fn recent_audit(db: &DatabaseConnection, limit: u64) -> Result<Vec<audit_log::Model>> {
    let rows = audit_log::Entity::find()
        .order_by_desc(audit_log::Column::Id)
        .limit(limit)
        .all(db)
        .await?;

    Ok(rows)
}
