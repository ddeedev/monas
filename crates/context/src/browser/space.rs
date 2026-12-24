use crate::node::{Node, NodeData, NodeId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SpaceId(pub String);

impl SpaceId {
    pub fn new() -> Self {
        SpaceId(Uuid::new_v4().to_string())
    }
}

impl Default for SpaceId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceContext {
    pub id: SpaceId,
    // number use for cmd + number to switch space
    pub name: String,
    pub number: usize,
    pub profile: ProfileId,
    #[serde(flatten)]
    pub sidebar: SidebarContext,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileContext {
    pub id: ProfileId,
    // user_name// name tag
    pub pseudonym: String,
    pub email: Option<String>,
    pub essential: Vec<NodeId>,
}

/// Context of ease space
/// Folder: collection of bookmark folder can be nested with folder and Pintab
///bookmark tab
/// Essential: Quick access to pintab that alway render at the top corner
/// Node: All available metadata of pintab (folder + pin + essential)
/// NOTE:: Owner of essential is user profile context,
/// we must copy that and append to this context
// AI-USAGE: custom Serialize/Deserialize by opencode (GLM-5.3), 2026-12-21 —
// keeps HashMap<NodeId, Node> as the domain type while the wire format stays
// an array-of-tables [[nodes]] keyed by each node's own `id` field
#[derive(Debug, Clone)]
pub struct SidebarContext {
    pub folder: Vec<NodeId>,
    pub essential: Vec<NodeId>,
    pub pinned: Vec<NodeId>,
    pub nodes: HashMap<NodeId, Node>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProfileId(pub String);

impl ProfileId {
    pub fn new() -> Self {
        ProfileId(Uuid::new_v4().to_string())
    }
}

impl Default for ProfileId {
    fn default() -> Self {
        Self::new()
    }
}

impl ProfileContext {
    pub fn new(name: String, email: Option<String>) -> Self {
        Self {
            id: ProfileId::default(),
            pseudonym: name,
            email,
            essential: vec![],
        }
    }
}

impl SidebarContext {
    pub fn new() -> Self {
        Self {
            folder: Vec::new(),
            essential: Vec::new(),
            pinned: Vec::new(),
            nodes: HashMap::new(),
        }
    }

    pub fn with_folder(mut self, folder: Vec<NodeId>) -> Self {
        self.folder = folder;
        self
    }

    pub fn with_pinned_tab(mut self, pinned: Vec<NodeId>) -> Self {
        self.pinned = pinned;
        self
    }

    pub fn with_essential(mut self, essential: Vec<NodeId>) -> Self {
        self.essential = essential;
        self
    }

    pub fn with_nodes(mut self, nodes: HashMap<NodeId, Node>) -> Self {
        self.nodes = nodes;
        self
    }

    pub fn new_sidebar(essential: Vec<NodeId>, folders: Vec<NodeId>, all: Vec<Node>) -> Self {
        let nodes = all.into_iter().map(|n| (n.id.clone(), n)).collect();

        Self::new()
            .with_nodes(nodes)
            .with_essential(essential)
            .with_folder(folders)
    }

    /// Uitl function provied for mutate context
    /// must prevent UI interfere with memory directly
    pub fn toggle_folder(&mut self, id: &NodeId) {
        if let Some(node) = self.nodes.get_mut(id)
            && let NodeData::Folder { expand, .. } = &mut node.data
        {
            *expand = !*expand;
        }
    }
}

impl Default for SidebarContext {
    fn default() -> Self {
        Self::new()
    }
}

// TODO:: remove after understand Deserialize and Serialize trait implementation

/// Wire shape: `folder`/`essential`/`pinned` id lists plus a `[[nodes]]`
/// array of tables — nodes are keyed by their own `id` field, so the map
/// keys never appear in the format.
#[derive(Deserialize)]
struct SidebarContextDe {
    folder: Vec<NodeId>,
    essential: Vec<NodeId>,
    pinned: Vec<NodeId>,
    nodes: Vec<Node>,
}

impl Serialize for SidebarContext {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;

        let mut nodes: Vec<&Node> = self.nodes.values().collect();
        nodes.sort_by(|a, b| a.id.0.cmp(&b.id.0));

        let mut state = serializer.serialize_struct("SidebarContext", 4)?;
        state.serialize_field("folder", &self.folder)?;
        state.serialize_field("essential", &self.essential)?;
        state.serialize_field("pinned", &self.pinned)?;
        state.serialize_field("nodes", &nodes)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for SidebarContext {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;

        let raw = SidebarContextDe::deserialize(deserializer)?;
        let mut nodes = HashMap::with_capacity(raw.nodes.len());
        for node in raw.nodes {
            if nodes.insert(node.id.clone(), node).is_some() {
                return Err(D::Error::custom("duplicate node id in [[nodes]]"));
            }
        }
        for id in raw.folder.iter().chain(&raw.essential).chain(&raw.pinned) {
            if !nodes.contains_key(id) {
                return Err(D::Error::custom(format!(
                    "sidebar references node \"{id}\" missing from [[nodes]]"
                )));
            }
        }
        Ok(Self {
            folder: raw.folder,
            essential: raw.essential,
            pinned: raw.pinned,
            nodes,
        })
    }
}

impl SpaceContext {
    pub fn new(name: String, number: usize, profile: String) -> Self {
        Self {
            id: SpaceId::default(),
            profile: ProfileId(profile),
            name,
            number,
            sidebar: SidebarContext::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SidebarContext {
        let tab = Node::tab_node("Example", 1, false, "https://example.com", None);
        let mut child = Node::tab_node("httpbin", 1, false, "https://httpbin.org", None);
        let tools = Node::folder_node("tools", false, None, &[&child]);
        child.parent = Some(tools.id.to_string());
        SidebarContext::new_sidebar(
            vec![tab.id.clone()],
            vec![tools.id.clone()],
            vec![tab, child, tools],
        )
    }

    #[test]
    fn roundtrips_as_array_of_tables() {
        let original = sample();
        let content = toml::to_string_pretty(&original).unwrap();
        assert!(
            content.contains("[[nodes]]"),
            "nodes must serialize as [[nodes]]:\n{content}"
        );

        let parsed: SidebarContext = toml::from_str(&content).unwrap();
        assert_eq!(parsed.folder, original.folder);
        assert_eq!(parsed.essential, original.essential);
        assert_eq!(parsed.pinned, original.pinned);
        assert_eq!(parsed.nodes.len(), original.nodes.len());
        for (id, node) in &parsed.nodes {
            let expected = original
                .nodes
                .get(id)
                .unwrap_or_else(|| panic!("unexpected node {id:?}"));
            assert_eq!(format!("{node:?}"), format!("{expected:?}"));
        }
    }

    #[test]
    fn duplicate_node_ids_are_rejected() {
        let raw = r#"
folder = []
essential = []
pinned = []

[[nodes]]
id = "a"
name = "one"
children = []
expand = false

[[nodes]]
id = "a"
name = "two"
children = []
expand = false
"#;
        let error = toml::from_str::<SidebarContext>(raw).unwrap_err();
        assert!(
            error.to_string().contains("duplicate node id"),
            "got: {error}"
        );
    }

    #[test]
    fn dangling_references_are_rejected() {
        let raw = r#"
folder = ["ghost"]
essential = []
pinned = []

[[nodes]]
id = "a"
name = "one"
children = []
expand = false
"#;
        let error = toml::from_str::<SidebarContext>(raw).unwrap_err();
        assert!(
            error.to_string().contains("missing from"),
            "got: {error}"
        );
    }
}
