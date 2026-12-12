use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use lol_html::html_content::ContentType;
use lol_html::{doc_comments, doctype, element, text, HtmlRewriter, Settings};
use url::Url;

#[derive(Debug, Clone, Default)]
pub struct ExtractResult {
    pub title: String,
    pub description: String,
    pub clean_text: String,
    pub word_count: usize,
    pub links: Vec<String>,
}

const SKIP_TAGS: &[&str] = &[
    "script", "style", "noscript", "nav", "footer", "aside", "svg", "canvas", "iframe", "template",
    "form",
];

const BLOCK_TAGS: &[&str] = &[
    "p",
    "div",
    "li",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "article",
    "section",
    "tr",
    "blockquote",
];

/// ينظّف صفحة HTML بتمريرة تدفقية واحدة عبر lol_html دون بناء شجرة DOM في الذاكرة.
pub fn clean_html_stream(html_bytes: &[u8], base_url: Option<&Url>) -> Result<ExtractResult, String> {
    let title_buf = Rc::new(RefCell::new(String::new()));
    let desc_buf = Rc::new(RefCell::new(String::new()));
    let links_buf = Rc::new(RefCell::new(Vec::<String>::new()));
    let seen_links = Rc::new(RefCell::new(HashSet::<String>::new()));
    let skip_current_link = Rc::new(Cell::new(false));
    let base_owned = base_url.cloned();

    let title_for_text = Rc::clone(&title_buf);
    let desc_for_el = Rc::clone(&desc_buf);
    let links_for_el = Rc::clone(&links_buf);
    let seen_for_el = Rc::clone(&seen_links);
    let skip_link_mark = Rc::clone(&skip_current_link);
    let skip_link_read = Rc::clone(&skip_current_link);

    let mut raw_text_out = Vec::with_capacity(html_bytes.len() / 2);

    {
        let mut rewriter = HtmlRewriter::new(
            Settings {
                element_content_handlers: vec![
                    text!("title", move |t| {
                        title_for_text.borrow_mut().push_str(t.as_str());
                        t.remove();
                        Ok(())
                    }),
                    // وسم الروابط الموجودة داخل وسوم الضوضاء لتجاهلها قبل الملتقط العام
                    element!(
                        "nav a, footer a, aside a, form a, template a, noscript a, script a, style a, svg a, canvas a, iframe a",
                        move |_| {
                            skip_link_mark.set(true);
                            Ok(())
                        }
                    ),
                    element!("*", move |el| {
                        let tag = el.tag_name().to_ascii_lowercase();

                        if tag == "meta" {
                            let key = el
                                .get_attribute("name")
                                .or_else(|| el.get_attribute("property"))
                                .unwrap_or_default()
                                .trim()
                                .to_ascii_lowercase();
                            if (key == "description" || key == "og:description")
                                && desc_for_el.borrow().is_empty()
                            {
                                if let Some(content) = el.get_attribute("content") {
                                    let trimmed = content.trim();
                                    if !trimmed.is_empty() {
                                        *desc_for_el.borrow_mut() = collapse_spaces(trimmed);
                                    }
                                }
                            }
                            el.remove();
                            return Ok(());
                        }

                        if tag == "a" {
                            let skip_this = skip_link_read.replace(false);
                            if skip_this {
                                el.remove();
                                return Ok(());
                            }
                            if let Some(href) = el.get_attribute("href") {
                                if let Some(resolved) = resolve_link(base_owned.as_ref(), &href) {
                                    if seen_for_el.borrow_mut().insert(resolved.clone()) {
                                        links_for_el.borrow_mut().push(resolved);
                                    }
                                }
                            }
                            el.after(" ", ContentType::Text);
                            el.remove_and_keep_content();
                            return Ok(());
                        }

                        if tag == "br" {
                            el.replace("\n", ContentType::Text);
                            return Ok(());
                        }

                        if SKIP_TAGS.contains(&tag.as_str()) {
                            el.remove();
                            return Ok(());
                        }

                        if BLOCK_TAGS.contains(&tag.as_str()) {
                            el.before("\n", ContentType::Text);
                            el.after("\n", ContentType::Text);
                            el.remove_and_keep_content();
                            return Ok(());
                        }

                        el.remove_and_keep_content();
                        Ok(())
                    }),
                ],
                document_content_handlers: vec![
                    doctype!(|d| {
                        d.remove();
                        Ok(())
                    }),
                    doc_comments!(|c| {
                        c.remove();
                        Ok(())
                    }),
                ],
                ..Settings::new()
            },
            |chunk: &[u8]| raw_text_out.extend_from_slice(chunk),
        );

        rewriter
            .write(html_bytes)
            .map_err(|e| format!("lol_html write error: {e}"))?;
        rewriter
            .end()
            .map_err(|e| format!("lol_html end error: {e}"))?;
    }

    let decoded_title = decode_basic_entities(&title_buf.borrow());
    let decoded_desc = decode_basic_entities(&desc_buf.borrow());
    let raw_str = String::from_utf8_lossy(&raw_text_out);
    let decoded_body = decode_basic_entities(&raw_str);
    let clean_text = normalize_text_lines(&decoded_body);
    let word_count = clean_text.split_whitespace().count();
    let links = links_buf.take();

    Ok(ExtractResult {
        title: collapse_spaces(&decoded_title),
        description: collapse_spaces(&decoded_desc),
        clean_text,
        word_count,
        links,
    })
}

fn resolve_link(base: Option<&Url>, raw_href: &str) -> Option<String> {
    let href = raw_href.trim();
    if href.is_empty() || href.starts_with('#') {
        return None;
    }
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
        || lower.starts_with("data:")
    {
        return None;
    }

    let mut resolved = match base {
        Some(b) => b.join(href).ok()?,
        None => Url::parse(href).ok()?,
    };
    if resolved.scheme() != "http" && resolved.scheme() != "https" {
        return None;
    }
    if resolved.host_str().is_none() {
        return None;
    }
    resolved.set_fragment(None);
    Some(resolved.into())
}

fn collapse_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize_text_lines(s: &str) -> String {
    s.lines()
        .map(collapse_spaces)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn decode_basic_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lol_html_streaming_cleaner_arabic_and_links() {
        let html = r#"<!DOCTYPE html>
        <html lang="ar">
        <head>
            <title>الزاحف القانوني &amp; الذكي</title>
            <meta name="description" content="وصف الصفحة للتجربة">
            <style>body { color: red; }</style>
        </head>
        <body>
            <nav><a href="/nav-ignored">قائمة محذوفة</a></nav>
            <article>
                <h1>مرحباً بك في محرك Rust</h1>
                <p>محتوى تقني نظيف تماماً بدون شجرة DOM.</p>
                <a href="/article-1#top">مقال أول</a>
                <a href="javascript:void(0)">رابط جافاسكربت</a>
                <a href="https://example.org/docs">توثيق خارجي</a>
            </article>
            <script>const leaked = "must_not_appear";</script>
            <footer>تذييل محذوف</footer>
        </body>
        </html>"#
        .as_bytes();

        let base = Url::parse("https://example.com/start/").unwrap();
        let res = clean_html_stream(html, Some(&base)).unwrap();

        assert_eq!(res.title, "الزاحف القانوني & الذكي");
        assert_eq!(res.description, "وصف الصفحة للتجربة");
        assert!(res.clean_text.contains("مرحباً بك في محرك Rust"));
        assert!(res.clean_text.contains("محتوى تقني نظيف تماماً"));
        assert!(!res.clean_text.contains("must_not_appear"));
        assert!(!res.clean_text.contains("قائمة محذوفة"));
        assert!(!res.clean_text.contains("تذييل محذوف"));
        assert_eq!(
            res.links,
            vec![
                "https://example.com/article-1".to_string(),
                "https://example.org/docs".to_string(),
            ]
        );
    }
}
