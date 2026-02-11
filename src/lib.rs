//! Svelte language support for the [tree-sitter][] parsing library.
//!
//! ```
//! let code = r#"<h1>Hello</h1>"#;
//! let mut parser = tree_sitter::Parser::new();
//! parser
//!     .set_language(&tree_sitter_svelte_next::LANGUAGE.into())
//!     .expect("Error loading Svelte parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

unsafe extern "C" {
    fn tree_sitter_svelte() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for this grammar.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_svelte) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("node-types.json");

/// The syntax highlighting query for this language.
pub const HIGHLIGHTS_QUERY: &str = include_str!("../queries/highlights.scm");

/// The injections query for this language.
pub const INJECTIONS_QUERY: &str = include_str!("../queries/injections.scm");

/// The local-variable syntax highlighting query for this language.
pub const LOCALS_QUERY: &str = include_str!("../queries/locals.scm");

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Svelte parser");
    }

    #[test]
    fn test_can_parse_svelte() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Svelte parser");

        let code = r#"
<script>
    let count = $state(0);
    let doubled = $derived(count * 2);

    function increment() {
        count++;
    }
</script>

{#snippet greeting(name)}
    <p>Hello {name}!</p>
{/snippet}

{#each items as item, i (item.id)}
    <div class="item">{item.name}</div>
{:else}
    <p>No items</p>
{/each}

{#if count > 0}
    <button onclick={increment}>
        Clicked {count} {count === 1 ? 'time' : 'times'}
    </button>
    {@render greeting('World')}
{:else}
    <p>Count is zero</p>
{/if}

{#await promise}
    <p>Loading...</p>
{:then data}
    <p>Success: {data}</p>
{:catch error}
    <p>Error: {error.message}</p>
{/await}

<style>
    .item {
        color: red;
        font-weight: bold;
    }
</style>
"#;

        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();
        assert!(
            !root.has_error(),
            "Parse tree has errors: {}",
            root.to_sexp()
        );
    }

    #[test]
    fn test_highlights_query_is_valid() {
        let language: tree_sitter::Language = super::LANGUAGE.into();
        tree_sitter::Query::new(&language, super::HIGHLIGHTS_QUERY)
            .expect("HIGHLIGHTS_QUERY should be a valid query for the Svelte grammar");
    }

    #[test]
    fn test_highlights_query_matches_html_nodes() {
        use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator as _};

        let language: tree_sitter::Language = super::LANGUAGE.into();
        let mut parser = Parser::new();
        parser.set_language(&language).unwrap();

        let code = r#"<h1 class="title">Hello</h1>"#;
        let tree = parser.parse(code, None).unwrap();

        let query = Query::new(&language, super::HIGHLIGHTS_QUERY).unwrap();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&query, tree.root_node(), code.as_bytes());

        let mut capture_names: Vec<String> = vec![];
        while let Some(m) = matches.next() {
            for cap in m.captures {
                let name = query.capture_names()[cap.index as usize].to_string();
                if !capture_names.contains(&name) {
                    capture_names.push(name);
                }
            }
        }

        assert!(
            capture_names.contains(&"tag".to_string()),
            "should match tag_name as @tag"
        );
        assert!(
            capture_names.contains(&"attribute".to_string()),
            "should match attribute_name as @attribute"
        );
        assert!(
            capture_names.contains(&"string".to_string()),
            "should match attribute_value as @string"
        );
    }

    #[test]
    fn test_injections_query_is_valid() {
        let language: tree_sitter::Language = super::LANGUAGE.into();
        tree_sitter::Query::new(&language, super::INJECTIONS_QUERY)
            .expect("INJECTIONS_QUERY should be a valid query for the Svelte grammar");
    }

    #[test]
    fn test_injections_query_matches_script_and_style() {
        use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator as _};

        let language: tree_sitter::Language = super::LANGUAGE.into();
        let mut parser = Parser::new();
        parser.set_language(&language).unwrap();

        let code = r#"
<script lang="ts">
    let x: number = 1;
</script>
<style>
    h1 { color: red; }
</style>
"#;
        let tree = parser.parse(code, None).unwrap();
        let query = Query::new(&language, super::INJECTIONS_QUERY).unwrap();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&query, tree.root_node(), code.as_bytes());

        let mut matched_languages: Vec<String> = vec![];
        while let Some(m) = matches.next() {
            for prop in query.property_settings(m.pattern_index) {
                if prop.key.as_ref() == "injection.language" {
                    if let Some(val) = &prop.value {
                        matched_languages.push(val.to_string());
                    }
                }
            }
        }

        assert!(
            matched_languages.contains(&"typescript".to_string()),
            "should inject TypeScript for script content"
        );
        assert!(
            matched_languages.contains(&"css".to_string()),
            "should inject CSS for style content"
        );
    }
}
