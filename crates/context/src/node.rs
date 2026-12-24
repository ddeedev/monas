use crate::TabData;
use crate::{BrowserData, BrowserParams};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub String);

impl std::fmt::Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl NodeId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for NodeId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NodeData {
    Folder {
        children: Vec<NodeId>,
        expand: bool,
    },
    Tab {
        #[serde(flatten)]
        data: TabData,
        open: bool,
    },
}

impl NodeData {
    pub fn new_tab_node(data: TabData, open: bool) -> Self {
        Self::Tab { data, open }
    }

    pub fn new_folder_node(children: Vec<NodeId>, expand: bool) -> Self {
        Self::Folder { children, expand }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub name: String,
    #[serde(flatten)]
    pub data: NodeData,
    pub parent: Option<String>,
}

impl Node {
    pub fn new(name: String, data: NodeData, parent: Option<String>) -> Self {
        Self {
            id: NodeId::default(),
            name,
            data,
            parent,
        }
    }

    pub fn children(&self) -> &[NodeId] {
        match &self.data {
            NodeData::Folder { children, .. } => children,
            NodeData::Tab { .. } => &[],
        }
    }

    pub fn ids(nodes: &[&Node]) -> Vec<NodeId> {
        nodes.iter().map(|n| n.id.clone()).collect()
    }

    pub fn next_position(&self) -> u8 {
        u8::try_from(self.children().len() + 1).unwrap_or(u8::MAX)
    }

    pub fn tab_node(
        name: &str,
        position: u8,
        open: bool,
        url: &str,
        parent: Option<String>,
    ) -> Self {
        let params = BrowserParams {
            url: url.to_string(),
            favicon: BrowserData::favicon_for(url),
        };
        Node::new(
            name.to_string(),
            NodeData::new_tab_node(TabData::new::<BrowserData>(params), open),
            parent,
        )
    }

    pub fn folder_node(
        name: &str,
        expand: bool,
        parent: Option<String>,
        children: &[&Node],
    ) -> Self {
        Node::new(
            name.to_string(),
            NodeData::new_folder_node(Self::ids(children), expand),
            parent,
        )
    }
}

impl NodeId {
    pub fn new() -> Self {
        NodeId(Uuid::new_v4().to_string())
    }
}

pub trait Folder {
    fn has_child_folder(&self) -> bool;
    fn list_child_folder(&self) -> Vec<NodeId>;
}

impl Folder for Node {
    fn has_child_folder(&self) -> bool {
        match &self.data {
            NodeData::Tab { data: _, open: _ } => false,
            NodeData::Folder {
                children: _,
                expand: _,
            } => true,
        }
    }

    fn list_child_folder(&self) -> Vec<NodeId> {
        match &self.data {
            NodeData::Folder { children, .. } => children.clone(),
            NodeData::Tab { .. } => Vec::new(),
        }
    }
}
