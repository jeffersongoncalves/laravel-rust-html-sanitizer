//! HTML sanitizer for Laravel for Rust (ammonia): safe elements only, separate allowed schemes
//! and relative-URL rules for links and media, extra allowed attributes, and an input-length cap.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Sanitizer config (defaults match the PHP package).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlSanitizer {
    /// Input longer than this many chars is truncated first. Default 2,000,000.
    pub max_input_length: usize,
    /// Allow `href="/path"` and other scheme-less links. Default true.
    pub allow_relative_links: bool,
    /// Allow `src="/img.png"` and other scheme-less media. Default true.
    pub allow_relative_medias: bool,
    /// Default `https`, `http`, `mailto`.
    pub link_schemes: Vec<String>,
    /// Default `https`, `http`.
    pub media_schemes: Vec<String>,
    /// Extra attribute → elements (empty = every element). Default `class`/`id` everywhere,
    /// `width`/`height` on `img`.
    pub attributes: HashMap<String, Vec<String>>,
}

impl Default for HtmlSanitizer {
    fn default() -> Self {
        Self {
            max_input_length: 2_000_000,
            allow_relative_links: true,
            allow_relative_medias: true,
            link_schemes: ["https", "http", "mailto"].map(String::from).to_vec(),
            media_schemes: ["https", "http"].map(String::from).to_vec(),
            attributes: HashMap::from([
                ("class".into(), vec![]),
                ("id".into(), vec![]),
                ("width".into(), vec!["img".into()]),
                ("height".into(), vec!["img".into()]),
            ]),
        }
    }
}

const MEDIA_ATTRIBUTES: [&str; 2] = ["src", "poster"];

impl HtmlSanitizer {
    /// Sanitize untrusted HTML.
    #[must_use]
    pub fn clean(&self, html: &str) -> String {
        let html: Cow<'_, str> = if html.chars().count() > self.max_input_length {
            Cow::Owned(html.chars().take(self.max_input_length).collect())
        } else {
            Cow::Borrowed(html)
        };

        let mut builder = ammonia::Builder::default();
        let generic: HashSet<&str> = self
            .attributes
            .iter()
            .filter(|(_, elements)| elements.is_empty())
            .map(|(name, _)| name.as_str())
            .collect();
        builder.add_generic_attributes(generic);
        for (name, elements) in &self.attributes {
            for element in elements {
                builder.add_tag_attributes(element.as_str(), [name.as_str()]);
            }
        }
        let schemes: HashSet<&str> = self
            .link_schemes
            .iter()
            .chain(&self.media_schemes)
            .map(String::as_str)
            .collect();
        // The filter must be 'static, so it owns copies of the rules.
        let media = (self.media_schemes.clone(), self.allow_relative_medias);
        let links = (self.link_schemes.clone(), self.allow_relative_links);
        builder
            .url_schemes(schemes)
            .url_relative(ammonia::UrlRelative::PassThrough)
            .attribute_filter(move |_element, attribute, value| {
                let (schemes, allow_relative) = if MEDIA_ATTRIBUTES.contains(&attribute) {
                    (&media.0, media.1)
                } else if attribute == "href" {
                    (&links.0, links.1)
                } else {
                    return Some(Cow::Borrowed(value));
                };
                let allowed = match scheme(value) {
                    Some(s) => schemes
                        .iter()
                        .any(|allowed| allowed.eq_ignore_ascii_case(s)),
                    None => allow_relative && !value.trim_start().starts_with("//"),
                };
                allowed.then_some(Cow::Borrowed(value))
            });
        builder.clean(&html).to_string()
    }
}

/// The URL scheme, if the value has one (`https` in `https://x`, `mailto` in `mailto:a@b`).
fn scheme(value: &str) -> Option<&str> {
    let value = value.trim_start();
    let end = value.find([':', '/', '?', '#'])?;
    (value.as_bytes()[end] == b':' && end > 0).then(|| &value[..end])
}

/// Registers a shared [`HtmlSanitizer`]; `HTML_SANITIZER_MAX_INPUT_LENGTH` overrides the cap.
pub struct HtmlSanitizerServiceProvider;

impl ServiceProvider for HtmlSanitizerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = HtmlSanitizer::default();
        config.set(HtmlSanitizer {
            max_input_length: env
                .get("HTML_SANITIZER_MAX_INPUT_LENGTH")
                .unwrap_or(defaults.max_input_length),
            ..defaults
        });
    }

    fn register(&self, app: &mut Registrar) {
        let sanitizer = app.config().section::<HtmlSanitizer>().clone();
        app.instance(sanitizer);
    }
}
