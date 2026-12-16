use assemble_core::docs::{
    DiagramEdge, DiagramLayout, DiagramNode, extract_section, parse_markdown, render_ascii_diagram,
};
use assemble_core::storage::Storage;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const SAMPLE: &str = r#"# Test Document

Intro paragraph with a [link to spec](docs/SPEC.md).

## Getting started

Steps here.

### Details

More details.

```ascii
A --> B --> C
```

| col1 | col2 |
| --- | --- |
| a | b |
| c | d |

## References

See [architecture](docs/ARCHITECTURE.md) and https://example.com.
"#;

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "assemble-docs-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&path).expect("temp root");
    path
}

#[test]
fn parses_headings_hierarchy_and_anchors() {
    let parsed = parse_markdown("docs/TEST.md", SAMPLE, "spec", "markdown");
    assert_eq!(parsed.title, "Test Document");

    let headings: Vec<(u32, &str, &str)> = parsed
        .sections
        .iter()
        .map(|section| {
            (
                section.level,
                section.heading.as_str(),
                section.anchor.as_str(),
            )
        })
        .collect();
    assert_eq!(
        headings,
        vec![
            (1, "Test Document", "test-document"),
            (2, "Getting started", "getting-started"),
            (3, "Details", "details"),
            (2, "References", "references"),
        ]
    );
    assert_eq!(parsed.sections[0].parent, None);
    assert_eq!(parsed.sections[1].parent, Some(0));
    assert_eq!(parsed.sections[2].parent, Some(1));
    assert_eq!(parsed.sections[3].parent, Some(0));
}

#[test]
fn parses_diagrams_tables_and_path_references() {
    let parsed = parse_markdown("docs/TEST.md", SAMPLE, "spec", "markdown");

    let element_types: Vec<&str> = parsed
        .elements
        .iter()
        .map(|element| element.element_type.as_str())
        .collect();
    assert_eq!(element_types, vec!["diagram", "table"]);
    // Both elements sit under the "Details" section (order 2, after the H1 and H2).
    assert!(parsed.elements.iter().all(|e| e.section_order == Some(2)));

    assert_eq!(
        parsed.references,
        vec![
            "docs/SPEC.md".to_string(),
            "docs/ARCHITECTURE.md".to_string()
        ]
    );
    assert_eq!(parsed.tags, vec!["spec".to_string(), "test".to_string()]);
}

#[test]
fn extracts_a_bounded_section_body() {
    let (heading, body) = extract_section(SAMPLE, "details").expect("section found");
    assert_eq!(heading, "Details");
    assert!(body.contains("More details."));
    assert!(body.contains("A --> B --> C"));
    assert!(!body.contains("## References"));
}

#[test]
fn indexes_queries_and_serves_documents() {
    let root = temp_root("roundtrip");
    let docs = root.join("docs");
    fs::create_dir_all(&docs).expect("docs dir");
    fs::write(docs.join("SPEC.md"), SAMPLE).expect("spec");
    fs::write(
        docs.join("ARCHITECTURE.md"),
        "# Architecture\n\n## Pack verification\n\nPack verification signs catalogs.\n",
    )
    .expect("architecture");

    let storage = Storage::open(root.join("assemble.sqlite3")).expect("storage opens");

    let summary = storage
        .reindex_roots(std::slice::from_ref(&docs))
        .expect("reindex");
    assert_eq!(summary.indexed, 2);
    assert_eq!(summary.skipped, 0);
    assert_eq!(summary.pruned, 0);

    // Idempotent: unchanged files are skipped.
    let second = storage
        .reindex_roots(std::slice::from_ref(&docs))
        .expect("reindex again");
    assert_eq!(second.indexed, 0);
    assert_eq!(second.skipped, 2);

    let map = storage.get_document_map("verification", 5).expect("map");
    assert_eq!(map.hits.len(), 1);
    assert_eq!(map.hits[0].title, "Architecture");

    let hit_path = map.hits[0].path.clone();
    let section = storage
        .get_document_section(&hit_path, "pack-verification")
        .expect("section lookup")
        .expect("section exists");
    assert_eq!(section.heading, "Pack verification");
    assert!(section.body.contains("signs catalogs"));

    // A deleted file is pruned on the next reindex.
    fs::remove_file(docs.join("ARCHITECTURE.md")).expect("remove architecture");
    let third = storage
        .reindex_roots(std::slice::from_ref(&docs))
        .expect("reindex after delete");
    assert_eq!(third.pruned, 1);

    drop(storage);
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn renders_top_down_tree() {
    let nodes = vec![
        DiagramNode {
            id: "a".into(),
            label: "A".into(),
        },
        DiagramNode {
            id: "b".into(),
            label: "B".into(),
        },
        DiagramNode {
            id: "c".into(),
            label: "C".into(),
        },
        DiagramNode {
            id: "d".into(),
            label: "D".into(),
        },
    ];
    let edges = vec![
        DiagramEdge {
            from: "a".into(),
            to: "b".into(),
        },
        DiagramEdge {
            from: "a".into(),
            to: "c".into(),
        },
        DiagramEdge {
            from: "b".into(),
            to: "d".into(),
        },
    ];
    let output = render_ascii_diagram(&nodes, &edges, DiagramLayout::TopDown);
    assert_eq!(output, "A\n├── B\n│   └── D\n└── C");
}

#[test]
fn renders_left_to_right_chain() {
    let nodes = vec![
        DiagramNode {
            id: "a".into(),
            label: "Initiate".into(),
        },
        DiagramNode {
            id: "b".into(),
            label: "Gradient".into(),
        },
        DiagramNode {
            id: "c".into(),
            label: "Propagate".into(),
        },
    ];
    let edges = vec![
        DiagramEdge {
            from: "a".into(),
            to: "b".into(),
        },
        DiagramEdge {
            from: "b".into(),
            to: "c".into(),
        },
    ];
    let output = render_ascii_diagram(&nodes, &edges, DiagramLayout::LeftToRight);
    assert_eq!(output, "[Initiate] --> [Gradient] --> [Propagate]");
}

#[test]
fn renders_section_tree_for_indexed_document() {
    let root = temp_root("diagram");
    let docs = root.join("docs");
    fs::create_dir_all(&docs).expect("docs dir");
    fs::write(docs.join("SPEC.md"), SAMPLE).expect("spec");

    let storage = Storage::open(root.join("assemble.sqlite3")).expect("storage opens");
    storage
        .reindex_roots(std::slice::from_ref(&docs))
        .expect("reindex");

    let map = storage.get_document_map("document", 1).expect("map");
    assert_eq!(map.hits.len(), 1);
    let tree = storage
        .diagram_from_sections(&map.hits[0].path)
        .expect("diagram")
        .expect("tree exists");
    assert_eq!(
        tree,
        "Test Document\n├── Getting started\n│   └── Details\n└── References"
    );

    drop(storage);
    fs::remove_dir_all(&root).expect("cleanup");
}
