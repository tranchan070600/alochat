use zalo_store::DbMessage;

#[derive(Debug, Clone, Default)]
pub struct RemovedArchive {
    pub request_id: u64,
    pub loading: bool,
    pub loaded: bool,
    pub has_more: bool,
    pub error: Option<String>,
    pub messages: Vec<DbMessage>,
    pub query: String,
    pub kind: u8,
    pub erase_days: u16,
    pub confirming_erase: bool,
    pub erasing: bool,
    pub notice: Option<String>,
}
