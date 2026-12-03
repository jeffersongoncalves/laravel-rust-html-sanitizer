![Laravel Rust HTML Sanitizer](banners/laravel-rust-html-sanitizer.png)

# Laravel Rust HTML Sanitizer

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-html-sanitizer?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-html-sanitizer/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-html-sanitizer/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-html-sanitizer/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-html-sanitizer?style=flat-square)](LICENSE.md)

Sanitize untrusted HTML in [Laravel for Rust](https://laravel.com/rust), built on [ammonia](https://crates.io/crates/ammonia). Only safe elements are kept. Links and media each have their own allowed URL schemes and relative-URL rule, you can allow extra attributes, and long input is capped.

Rust port of [jeffersongoncalves/laravel-html-sanitizer](https://github.com/jeffersongoncalves/laravel-html-sanitizer), which wraps Symfony's HtmlSanitizer with the same defaults.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-html-sanitizer = { git = "https://github.com/jeffersongoncalves/laravel-rust-html-sanitizer" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_html_sanitizer::HtmlSanitizerServiceProvider);
    })
```

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_html_sanitizer::HtmlSanitizer;

async fn show(sanitizer: Inject<HtmlSanitizer>, untrusted: String) -> String {
    sanitizer.clean(&untrusted)
}

// or without the container
let html = HtmlSanitizer::default().clean(r#"<p onclick="x">Hi <script>evil()</script></p>"#);
assert_eq!(html, "<p>Hi </p>");
```

## Defaults

| Option | Default |
|---|---|
| `max_input_length` | `2_000_000` chars (input is truncated first; env `HTML_SANITIZER_MAX_INPUT_LENGTH`) |
| `link_schemes` (`href`) | `https`, `http`, `mailto` |
| `media_schemes` (`src`, `poster`) | `https`, `http` |
| `allow_relative_links` / `allow_relative_medias` | `true` (protocol-relative `//host` URLs are never treated as relative) |
| `attributes` | `class` and `id` on every element, `width`/`height` on `img` |

```rust
use std::collections::HashMap;

let strict = HtmlSanitizer {
    allow_relative_medias: false,
    media_schemes: vec!["https".into()],
    attributes: HashMap::from([("class".into(), vec![])]),
    ..HtmlSanitizer::default()
};
```

Scripts, event handlers, `javascript:` URLs and unknown elements are always removed. ammonia also adds `rel="noopener noreferrer"` to links.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
