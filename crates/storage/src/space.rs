#[derive(Debug)]
pub struct Profile {
    pub id: String,
    pub pseudonym: String,
    pub email: Option<String>,
}

#[derive(Debug)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub number: i32,
    pub profile_id: String, // fk
}

#[derive(Debug)]
pub enum NodeType {
    Essential,
    Pin,
    Folder,
    Tab,
}

#[derive(Debug)]
pub struct Node {
    pub id: String,
    pub name: String,
    pub node_type: NodeType,
    pub url: String,
    pub favicon: String,
    pub created_at: i64,
    pub position: i32,
    pub parent_id: Option<String>,
    pub space_id: String,
}
