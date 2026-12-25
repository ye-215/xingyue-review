use uuid::Uuid;

pub type BookId = String;
pub type ChapterId = String;

/// 新实体统一使用稳定 TEXT 标识（UUIDv7），与 XY-SPEC-007 v2.0 对齐。
pub fn new_entity_id() -> String {
    Uuid::now_v7().to_string()
}
