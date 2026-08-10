//! DOM traversal, text extraction, and HTML cleaning utilities.
use scraper::{Html, Node};
use anyhow::Result;

pub struct DomWalker;

impl DomWalker {
    pub fn text_content(html: &str) -> String {
        let doc = Html::parse_document(html);
        doc.root_element().text().collect::<Vec<_>>().join(" ")
    }

    pub fn word_count(html: &str) -> usize {
        Self::text_content(html).split_whitespace().count()
    }

    pub fn strip_tags(html: &str) -> String {
        let doc = Html::parse_document(html);
        doc.root_element().text().collect::<Vec<_>>().join("")
    }

    pub fn meta_description(html: &str) -> Option<String> {
        let doc = Html::parse_document(html);
        let sel = scraper::Selector::parse("meta[name=description]").ok()?;
        doc.select(&sel).next().and_then(|e| e.value().attr("content")).map(|s| s.to_string())
    }

    pub fn meta_og(html: &str, property: &str) -> Option<String> {
        let doc = Html::parse_document(html);
        let sel = scraper::Selector::parse(&format!("meta[property='og:{}']", property)).ok()?;
        doc.select(&sel).next().and_then(|e| e.value().attr("content")).map(|s| s.to_string())
    }

    pub fn images(html: &str, base_url: &str) -> Vec<String> {
        let doc = Html::parse_document(html);
        let sel = scraper::Selector::parse("img[src]").unwrap();
        doc.select(&sel).filter_map(|e| e.value().attr("src")).map(|s| {
            if s.starts_with("http") { s.to_string() } else { format!("{}/{}", base_url.trim_end_matches('/'), s.trim_start_matches('/')) }
        }).collect()
    }

    pub fn clean_html(html: &str) -> String {
        let doc = Html::parse_document(html);
        let sel = scraper::Selector::parse("script, style, noscript, iframe").unwrap();
        let mut clean = doc.clone();
        for el in clean.select(&sel).map(|e| e.id()).collect::<Vec<_>>() {
            if let Some(mut node) = clean.tree.get_mut(el) { node.detach(); }
        }
        clean.html()
    }
}
