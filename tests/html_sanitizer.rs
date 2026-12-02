use laravel_rust_html_sanitizer::HtmlSanitizer;

#[test]
fn strips_scripts_and_handlers_keeps_safe_markup() {
    let s = HtmlSanitizer::default();
    let html = s.clean(
        r#"<p class="lead" id="x" onclick="evil()">Hi <script>alert(1)</script><b>there</b></p>"#,
    );
    assert!(html.contains(r#"class="lead""#) && html.contains(r#"id="x""#));
    assert!(!html.contains("onclick") && !html.contains("<script"));
    assert!(html.contains("<b>there</b>"));
}

#[test]
fn link_and_media_schemes_are_separate() {
    let s = HtmlSanitizer::default();
    let html = s.clean(
        r#"<a href="mailto:a@b.c">m</a><a href="javascript:alert(1)">j</a><a href="/docs">r</a><img src="mailto:x" width="10"><img src="/a.png">"#,
    );
    assert!(html.contains(r#"href="mailto:a@b.c""#));
    assert!(!html.contains("javascript:"));
    assert!(html.contains(r#"href="/docs""#));
    assert!(
        !html.contains(r#"src="mailto:x""#),
        "mailto isn't a media scheme"
    );
    assert!(html.contains(r#"width="10""#));
    assert!(html.contains(r#"src="/a.png""#));

    let strict = HtmlSanitizer {
        allow_relative_links: false,
        allow_relative_medias: false,
        ..HtmlSanitizer::default()
    };
    let html =
        strict.clean(r#"<a href="/docs">r</a><img src="/a.png"><img src="https://x/a.png">"#);
    assert!(!html.contains("/docs") && !html.contains(r#"src="/a.png""#));
    assert!(html.contains(r#"src="https://x/a.png""#));
}

#[test]
fn truncates_long_input() {
    let s = HtmlSanitizer {
        max_input_length: 5,
        ..HtmlSanitizer::default()
    };
    assert_eq!(s.clean("abcdefgh"), "abcde");
}
