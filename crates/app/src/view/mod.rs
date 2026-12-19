pub mod main_content;
pub mod space_content;

/// AI-USAGE: using Kimi 3.5 to generate this mocking module
mod mock {
    use context::node::Node;
    use context::space::{ProfileContext, ProfileId, SidebarContext, SpaceContext};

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

    pub fn profile(pseudonym: &str) -> ProfileContext {
        ProfileContext {
            id: ProfileId::new(),
            pseudonym: pseudonym.to_string(),
            email: None,
            essential: vec![],
        }
    }

    fn space(name: &str, position: usize, profile: &str, sidebar: SidebarContext) -> SpaceContext {
        let mut space = SpaceContext::new(name.to_string(), position, profile.to_string());
        space.sidebar = sidebar;
        space
    }

    pub fn spaces() -> Vec<SpaceContext> {
        vec![
            space("personal", 1, "profile1", personal_sidebar()),
            space("work", 2, "profile2", work_sidebar()),
            space("lab", 3, "profile3", lab_sidebar()),
        ]
    }
}
