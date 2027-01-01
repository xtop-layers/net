#[derive(Clone, Debug)]
pub(crate) struct ConnectionRow {
    pub protocol: String,
    pub local: String,
    pub remote: String,
    pub state: String,
    pub uid: Option<u32>,
}

#[derive(Clone, Debug)]
pub(crate) struct NeighborRow {
    pub ip: String,
    pub mac: String,
    pub interface: String,
    pub state: String,
    pub router: bool,
}
