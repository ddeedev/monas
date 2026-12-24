pub mod main_content;
pub mod space_content;

/// AI-USAGE: mocking module generated with Kimi 3.5; file-based loading
/// (from embedded assets/mock/space/*.toml) added with opencode (GLM-5.3)
/// on 2026-12-21, per the AI_POLICY.md mocking allowance.
mod mock {
    use assets::Assets;
    use context::node::Node;
    use context::space::{SidebarContext, SpaceContext};

    /// nodes are built children-first, so a child is created with `parent: None`
    /// and its `parent` is backfilled once the owning folder (and its id) exists
    fn set_parents<'a>(children: impl IntoIterator<Item = &'a mut Node>, parent: &Node) {
        let id = parent.id.to_string();
        for child in children {
            child.parent = Some(id.clone());
        }
    }

    pub fn personal_sidebar() -> SidebarContext {
        // favorites (root level, no parent)
        let fav1 = Node::tab_node("Google", 1, false, "https://google.com", None);
        let fav2 = Node::tab_node("YouTube", 2, false, "https://youtube.com", None);
        let fav3 = Node::tab_node("Hacker News", 3, true, "https://news.ycombinator.com", None);

        // folder1 (expanded) and folder2 (collapsed)
        let (mut f1_t1, mut f1_t2, mut f1_t3) = (
            Node::tab_node("Rust docs", 1, true, "https://doc.rust-lang.org", None),
            Node::tab_node("crates.io", 2, false, "https://crates.io", None),
            Node::tab_node("docs.rs", 3, false, "https://docs.rs", None),
        );
        let mut f2_t1 = Node::tab_node("Wikipedia", 1, false, "https://wikipedia.org", None);
        let folder1 = Node::folder_node("dev", true, None, &[&f1_t1, &f1_t2, &f1_t3]);
        set_parents([&mut f1_t1, &mut f1_t2, &mut f1_t3], &folder1);
        let folder2 = Node::folder_node("reading", false, None, &[&f2_t1]);
        set_parents([&mut f2_t1], &folder2);

        // nested: folder3 -> sub1 -> subsub
        let mut blog = Node::tab_node("Blog", 1, false, "https://blog.rust-lang.org", None);
        let (mut issues, mut pulls) = (
            Node::tab_node(
                "Issues",
                1,
                false,
                "https://github.com/rust-lang/rust/issues",
                None,
            ),
            Node::tab_node(
                "Pull requests",
                2,
                false,
                "https://github.com/rust-lang/rust/pulls",
                None,
            ),
        );
        let mut subsub = Node::folder_node("github", true, None, &[&issues, &pulls]);
        set_parents([&mut issues, &mut pulls], &subsub);
        let mut sub1 = Node::folder_node("rust", true, None, &[&blog, &subsub]);
        set_parents([&mut blog, &mut subsub], &sub1);
        let folder3 = Node::folder_node("projects", true, None, &[&sub1]);
        set_parents([&mut sub1], &folder3);

        SidebarContext::new_sidebar(
            Node::ids(&[&fav1, &fav2, &fav3]),
            Node::ids(&[&folder1, &folder2, &folder3]),
            vec![
                fav1, fav2, fav3, f1_t1, f1_t2, f1_t3, f2_t1, folder1, folder2, blog, issues,
                pulls, subsub, sub1, folder3,
            ],
        )
    }

    pub fn work_sidebar() -> SidebarContext {
        let fav1 = Node::tab_node("Mail", 1, false, "https://mail.google.com", None);
        let fav2 = Node::tab_node("Calendar", 2, false, "https://calendar.google.com", None);
        let mut t1 = Node::tab_node("Repo", 1, false, "https://github.com/ddeedev/monas", None);
        let mut t2 = Node::tab_node(
            "Commits",
            2,
            false,
            "https://github.com/ddeedev/monas/commits",
            None,
        );
        let github = Node::folder_node("github", true, None, &[&t1, &t2]);
        set_parents([&mut t1, &mut t2], &github);

        SidebarContext::new_sidebar(
            Node::ids(&[&fav1, &fav2]),
            Node::ids(&[&github]),
            vec![fav1, fav2, t1, t2, github],
        )
    }

    pub fn lab_sidebar() -> SidebarContext {
        let fav = Node::tab_node("Example", 1, false, "https://example.com", None);
        let mut t1 = Node::tab_node("httpbin", 1, false, "https://httpbin.org", None);
        let tools = Node::folder_node("tools", false, None, &[&t1]);
        set_parents([&mut t1], &tools);

        SidebarContext::new_sidebar(
            Node::ids(&[&fav]),
            Node::ids(&[&tools]),
            vec![fav, t1, tools],
        )
    }

    // ---------- spaces / profiles ----------

    fn space(name: &str, position: usize, profile: &str, sidebar: SidebarContext) -> SpaceContext {
        let mut space = SpaceContext::new(name.to_string(), position, profile.to_string());
        space.sidebar = sidebar;
        space
    }

    /// Load mock spaces from the TOML files embedded at compile time
    /// (assets/mock/space/*.toml). Files that fail to parse are skipped with
    /// a warning so one broken mock never takes the app down.
    fn spaces_from_assets() -> Vec<SpaceContext> {
        let mut spaces: Vec<SpaceContext> = Assets::iter()
            .filter(|path| path.starts_with("mock/space/") && path.ends_with(".toml"))
            .filter_map(|path| {
                let file = Assets::get(path.as_ref())?;
                let content = String::from_utf8_lossy(&file.data);
                match toml::from_str(&content) {
                    Ok(space) => Some(space),
                    Err(error) => {
                        eprintln!("mock: skipping {path}: {error}");
                        None
                    }
                }
            })
            .collect();
        spaces.sort_by_key(|space| space.number);
        spaces
    }

    /// Source of truth for mock space content; the embedded TOML files are
    /// regenerated from this (tests::regenerate_mock_space_files).
    pub fn hardcoded_spaces() -> Vec<SpaceContext> {
        vec![
            space("personal", 1, "profile1", personal_sidebar()),
            space("work", 2, "profile2", work_sidebar()),
            space("lab", 3, "profile3", lab_sidebar()),
        ]
    }

    pub fn spaces() -> Vec<SpaceContext> {
        let loaded = spaces_from_assets();
        if loaded.is_empty() {
            eprintln!("mock: no embedded mock space files, using hardcoded fallback");
            return hardcoded_spaces();
        }
        loaded
    }
}

#[cfg(test)]
mod tests {
    use super::mock;
    use context::space::SpaceContext;
    use std::path::Path;

    /// AI-USAGE: opencode (GLM-5.3), 2026-12-21 — regenerates
    /// assets/mock/space/*.toml from the hardcoded mock spaces (source of
    /// truth, independent of what is currently embedded/parseable).
    /// Run explicitly: `cargo test -p monas regenerate -- --ignored`
    #[test]
    #[ignore]
    fn regenerate_mock_space_files() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mock/space");
        std::fs::create_dir_all(&dir).expect("create mock space dir");
        for space in mock::hardcoded_spaces() {
            let path = dir.join(format!("{}.toml", space.name));
            let content = toml::to_string_pretty(&space).expect("serialize mock space");
            std::fs::write(&path, content).expect("write mock space file");
        }
    }

    /// Guards the embedded mock files against schema drift:
    /// every file must deserialize into the current SpaceContext.
    #[test]
    fn embedded_mock_spaces_parse() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mock/space");
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).expect("read mock space dir") {
            let path = entry.expect("dir entry").path();
            if path.extension().is_some_and(|ext| ext == "toml") {
                let content = std::fs::read_to_string(&path).unwrap();
                let space: SpaceContext =
                    toml::from_str(&content).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                assert!(!space.name.is_empty());
                count += 1;
            }
        }
        assert!(
            count >= 3,
            "expected at least 3 mock space files, got {count}"
        );
    }

    /// spaces() must serve spaces ordered by their `number` (cmd+1/2/3 order).
    #[test]
    fn mock_spaces_are_ordered_by_number() {
        let numbers: Vec<usize> = mock::spaces().iter().map(|s| s.number).collect();
        let mut sorted = numbers.clone();
        sorted.sort_unstable();
        assert_eq!(numbers, sorted);
    }
}
