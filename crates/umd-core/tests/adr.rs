//! The test cases of the ADR (`apps/docs/src/ja/guide/adr.md`, T01–T118).
//!
//! Cases about the editor, the formatter or the host have no test here.

use umd::parse;
use umd::parser::{ParserOptions, parse_to_html};

/// HTML of an inline source, without the paragraph around it.
fn inline(source: &str) -> String {
    let html = parse(source);
    html.strip_prefix("<p>")
        .and_then(|html| html.strip_suffix("</p>"))
        .unwrap_or(&html)
        .to_string()
}

#[track_caller]
fn same(a: &str, b: &str) {
    assert_eq!(parse(a), parse(b), "{a:?} and {b:?} differ");
}

// --- Shorthand -------------------------------------------------------------

#[test]
fn t108_shorthand_is_a_plugin_call() {
    for (markdown, plugin) in [
        ("**x**", "&strong(){x};"),
        ("*x*", "&em(){x};"),
        ("_x_", "&em(){x};"),
        ("__x__", "&u(){x};"),
        ("''x''", "&b(){x};"),
        ("'''x'''", "&i(){x};"),
        ("~~x~~", "&del(){x};"),
        ("%%x%%", "&s(){x};"),
        ("||x||", "&spoiler(){x};"),
    ] {
        same(markdown, plugin);
        assert_ne!(inline(markdown), markdown);
    }
    assert_eq!(inline("**x**"), "<strong>x</strong>");
}

#[test]
fn t24_t74_shorthand_and_plugins_nest() {
    assert_eq!(
        inline("&color(blue){**blue**};"),
        r#"<span class="umd-color-blue"><strong>blue</strong></span>"#
    );
    assert_eq!(
        inline("**文字 &color(red){赤};**"),
        r#"<strong>文字 <span class="umd-color-red">赤</span></strong>"#
    );
}

// --- Invalid standard plugins ----------------------------------------------

#[test]
fn t01_t03_t23_invalid_value_leaves_the_content() {
    for source in [
        "&color(reed){ content };",
        "&size(xl2){ content };",
        r#"&color("re\"d"){ content };"#,
        r#"&color("red blue"){ content };"#,
    ] {
        assert_eq!(inline(source), "content", "{source}");
    }
}

#[test]
fn t25_t26_content_of_an_invalid_call_is_parsed() {
    assert_eq!(inline("&color(reed){**red**};"), "<strong>red</strong>");
    assert_eq!(
        inline("&color(reed){ &size(lg){ text }; };"),
        r#"<span class="umd-text-size-lg">text</span>"#
    );
}

#[test]
fn t34_t35_t39_t43_t49_t50_t51_t52_malformed_arguments() {
    for source in [
        r#"&color(fg="red){content};"#,
        "&color(FG=red){content};",
        "&color(unknown=red){content};",
        "&color(bg=a=b){content};",
        "&color(foo--bar=red){content};",
        "&color(-bg=gray){content};",
        "&color(bg-=gray){content};",
    ] {
        assert_eq!(inline(source), "content", "{source}");
    }
    assert_eq!(
        inline(r#"&color(fg="red){ say "hi" };"#),
        "say &quot;hi&quot;"
    );
}

// --- Arguments ---------------------------------------------------------------

#[test]
fn t22_t37_t38_t109_t115_colors() {
    assert_eq!(
        inline("&color(blue){ content };"),
        r#"<span class="umd-color-blue">content</span>"#
    );
    same("&color(red, gray){x};", "&color(text=red, bg=gray){x};");
    same("&color(red, gray){x};", "&color(bg=gray, text=red){x};");
    same("&color(,gray){x};", "&color(bg=gray){x};");
    assert_eq!(
        inline("&color(,gray){x};"),
        r#"<span class="umd-bg-gray">x</span>"#
    );
}

#[test]
fn t47_t48_t114_bdi() {
    assert_eq!(
        inline("&bdi(ltr){ content };"),
        r#"<bdi dir="ltr">content</bdi>"#
    );
    same("&bdi(dir=ltr){x};", "&bdi(ltr){x};");
    assert_eq!(inline(r#"&bdi("l\"r"){content};"#), "content");
}

#[test]
fn t30_t40_t41_t42_t79_t82_host_arguments() {
    for (args, data) in [
        ("key=value", r#"<data value="key">value</data>"#),
        (
            "foo, arg=bar, buzz",
            r#"<data value="0">foo</data><data value="arg">bar</data><data value="1">buzz</data>"#,
        ),
        ("foo, 0=bar, 0=buzz", r#"<data value="0">buzz</data>"#),
        (r#"bg="a=b""#, r#"<data value="bg">a=b</data>"#),
        (
            "key=v1, n=2, key=v2",
            r#"<data value="key">v2</data><data value="n">2</data>"#,
        ),
        (
            r#"theme == "dark""#,
            r#"<data value="0">theme == "dark"</data>"#,
        ),
        (
            " a , b ",
            r#"<data value="0">a</data><data value="1">b</data>"#,
        ),
    ] {
        let expected = format!(
            r#"<template class="umd-plugin umd-plugin-inline umd-plugin-f">{data}x</template>"#
        );
        assert_eq!(parse(&format!("&f({args}){{x}};")), expected, "{args}");
    }
}

#[test]
fn t31_t32_t33_t36_quoted_arguments() {
    let html = parse(r#"&f("a, b", "say \"hi\"", ") } };"){x};"#);
    assert!(html.contains(r#"<data value="0">a, b</data>"#), "{html}");
    assert!(html.contains(r#"<data value="1">say "hi"</data>"#));
    assert!(html.contains(r#"<data value="2">) } };</data>x</template>"#));
    let html = parse("@f(Hello, World)");
    assert!(html.contains(r#"<data value="0">Hello</data><data value="1">World</data>"#));
    assert!(parse(r#"@f("Hello, World")"#).contains(r#"<data value="0">Hello, World</data>"#));
}

#[test]
fn t76_t77_t78_content_only_forms() {
    same("&strong(){x};", "&strong(x);");
    same("&strong(){x};", "&strong{x};");
    same("&f(){x};", "&f{x};");
    assert_eq!(inline("&strong(**bold**);"), "<strong>**bold**</strong>");
    assert_eq!(inline("&em{**bold**};"), "<em><strong>bold</strong></em>");
}

// --- Host plugins ------------------------------------------------------------

#[test]
fn t02_t57_t63_t110_t111_host_content_is_raw() {
    assert_eq!(
        parse("&colour(red){ content };"),
        r#"<template class="umd-plugin umd-plugin-inline umd-plugin-colour"><data value="0">red</data>content</template>"#
    );
    assert!(
        parse("&myplugin(){ **x** &color(red){ y }; };")
            .contains(">**x** &amp;color(red){ y };</template>")
    );
    assert!(parse("&function(){**content**};").contains(">**content**</template>"));
    assert!(parse("&function(){&color(red){x};};").contains(">&amp;color(red){x};</template>"));
}

#[test]
fn t04_t05_t92_t112_values_are_escaped() {
    let html = parse(r#"&function(note="a<b"){<img src=x onerror=alert(1)>};"#);
    assert!(
        html.contains(r#"<data value="note">a&lt;b</data>"#),
        "{html}"
    );
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    let html = parse("<script>alert(1)</script>");
    assert!(!html.contains("<script"), "{html}");
}

// --- Nesting -----------------------------------------------------------------

fn nest(source: &str, count: usize) -> String {
    (0..count).fold("x".to_string(), |inner, _| source.replace('_', &inner))
}

#[test]
fn t07_t08_t27_depth_limit() {
    let error = "umd-error-deep-recursive";
    assert!(!parse(&nest("&u(){_};", 5)).contains(error));
    assert!(parse(&nest("&u(){_};", 6)).contains(error));
    // Calls that were unwrapped do not count.
    let source = nest("&u(){_};", 5).replace('x', &nest("&color(reed){_};", 5));
    assert!(!parse(&source).contains(error));
    // Shorthand counts like any other call.
    assert!(parse(&nest("&u(){_};", 5).replace('x', "**x**")).contains(error));
}

#[test]
fn t61_t66_t67_nested_boxes() {
    let html = parse("@detail(a){{\n@detail(b){{\n**x**\n}}\n}}");
    assert_eq!(html.matches("<details>").count(), 2);
    assert!(html.contains("<strong>x</strong>"));
    let html = parse("@detail(a){{\n@function(){{\n@detail(b){{\n**x**\n}}\n}}\n}}");
    assert_eq!(html.matches("<details>").count(), 1);
    assert!(html.contains("umd-plugin-function"));
    assert!(
        html.contains("@detail(b){{\n**x**\n}}</template>"),
        "{html}"
    );
}

#[test]
fn t65_very_deep_nesting_terminates() {
    let options = ParserOptions {
        max_inline_nesting: None,
        ..Default::default()
    };
    for source in [
        nest("&color(reed){_};", 300),
        nest("&u(){_};", 300),
        "&color(reed){".repeat(5000) + "x" + &"};".repeat(5000),
        "@detail(a){{\n".repeat(5000) + "x\n" + &"}}\n".repeat(5000),
        ">".repeat(20_000) + " x",
        "**a *b ".repeat(5000),
        "[".repeat(20_000),
        (0..300).map(|n| " ".repeat(n * 2) + "- x\n").collect(),
    ] {
        parse(&source);
        parse_to_html(&source, &options);
    }
}

#[test]
fn t29_time_is_proportional_to_the_input() {
    let time = |source: &str| {
        let start = std::time::Instant::now();
        parse(source);
        start.elapsed().as_secs_f64()
    };
    for unit in [
        "@f(a){{\n",
        ":::note\n",
        "&f(a){x ",
        "&color(red){",
        "**a ",
        "`` a ` ",
        "[a](b ",
        "![a](b ",
        "[^a] ",
        "```\n@f(){{\n",
        "- a\n",
        "> a\n\n",
        "| a | b |\n",
        "||a ",
        "@f(\"a\n",
        "{{ ",
        "CENTER:\n",
    ] {
        let small = time(&unit.repeat(4_000)).max(0.002);
        let large = time(&unit.repeat(32_000));
        // 8 times the input; quadratic time would be a factor of 64.
        assert!(large / small < 32.0, "{unit:?}: {small:.4}s, {large:.4}s");
    }
}

// --- Boxes ---------------------------------------------------------------------

#[test]
fn t09_t10_t11_t28_code_takes_precedence() {
    let html = parse("@detail(a){{\n```go\nfunc f() {\n\treturn {{ x }}\n}}\n```\n}}\nafter");
    assert!(html.contains("\treturn {{ x }}\n}}\n"), "{html}");
    assert!(html.ends_with("</details>\n<p>after</p>"), "{html}");
}

#[test]
fn t13_nested_braces() {
    let html = parse("@f(){{\na {{ b }}\n@g(){{\nc\n}}\n}}\nafter");
    assert!(
        html.contains("a {{ b }}\n@g(){{\nc\n}}</template>"),
        "{html}"
    );
    assert!(html.ends_with("<p>after</p>"));
}

#[test]
fn t14_t15_t62_t104_unclosed_constructs() {
    assert_eq!(
        parse("@function(args){{\n\n**x**"),
        "<p>@function(args){{</p>\n<p><strong>x</strong></p>"
    );
    assert_eq!(
        parse(":::note info\n\n**x**"),
        "<p>:::note info</p>\n<p><strong>x</strong></p>"
    );
    let html = parse("@function(args){{\n```\ncode\n}}\n&f(){x};");
    assert!(html.starts_with("<p>@function(args){{</p>"), "{html}");
    assert!(!html.contains("<template"));
}

#[test]
fn t53_t68_t100_block_forms() {
    let forms = [
        "@f(a){ x }",
        "@f(a){{ x }}",
        "@f(a){{\nx\n}}",
        "@f(a) {{\nx\n}}",
        ":::f a\nx\n:::",
    ];
    for form in forms {
        assert_eq!(
            parse(form),
            r#"<template class="umd-plugin umd-block-plugin umd-plugin-f"><data value="0">a</data>x</template>"#,
            "{form}"
        );
    }
    assert!(parse("@f(a)").contains(r#"umd-plugin-f"><data value="0">a</data></template>"#));
    same(
        ":::note alert, title=\"Custom Title\"\nx\n:::",
        "@note(alert, title=\"Custom Title\"){{\nx\n}}",
    );
}

#[test]
fn t54_t55_t59_t69_t101_not_a_plugin() {
    for source in [
        "@function(arg), arg2){ x }",
        "&color(blue), red){ content };",
        "文章@function(){ x }文章",
        "@function()\n{{\nx\n}}",
        ":::note(alert)\nx\n:::",
    ] {
        let html = parse(source);
        let call = source.starts_with("@function()\n");
        assert_eq!(html.contains("<template"), call, "{html}");
        assert!(!html.contains("<span"), "{html}");
    }
}

#[test]
fn t56_t58_content_on_the_same_line() {
    assert!(parse(r#"@function(a){ f("x") }"#).contains(r#"</data>f("x")</template>"#));
    assert!(parse("@function(a){ x){ y }").contains("</data>x){ y</template>"));
}

#[test]
fn t102_t103_t105_fenced_blocks() {
    let html = parse(":::f\n:::tip\ntext\n:::\n\nafter\n\n:::");
    assert!(html.contains(">:::tip\ntext</template>"), "{html}");
    assert!(html.ends_with("<p>after</p>\n<p>:::</p>"), "{html}");
    let html = parse(":::f\n```\n:::\n```\n:::\nafter");
    assert!(html.contains("```\n:::\n```</template>"), "{html}");
}

#[test]
fn t45_t46_t60_escapes() {
    assert_eq!(
        inline(r"\}\} {{ x }} \\ \&strong(){x};"),
        r"}} {{ x }} \ &amp;strong(){x};"
    );
}

#[test]
fn t16_ideographic_space_is_not_indentation() {
    assert_eq!(parse("\u{3000}@f(a)"), "<p>\u{3000}@f(a)</p>");
}

#[test]
fn t06_t70_control_characters() {
    assert_eq!(inline("a\u{202e}b\u{0007}c"), "abc");
    assert!(!parse("```\na\u{202e}b\n```").contains('\u{202e}'));
    let options = ParserOptions {
        allow_bidi_in_code_blocks: true,
        ..Default::default()
    };
    assert!(parse_to_html("```\na\u{202e}b\n```", &options).contains('\u{202e}'));
    assert!(!parse_to_html("a&#x202e;b", &options).contains('\u{202e}'));
}

// --- Links -----------------------------------------------------------------------

#[test]
fn t71_idn_link() {
    assert_eq!(
        inline("[a](https://xn--80ak6aa92e.com)"),
        r#"<a href="https://xn--80ak6aa92e.com" class="umd-idn-warning-link">a</a>"#
    );
}

#[test]
fn t72_t73_t80_t81_t83_t86_schemes() {
    for url in [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "javascript:alert(1) foo",
        "java\tscript:alert(1)",
        "vbscript:x",
        "data:text/html,x",
        "blob:x",
        "file:///x",
    ] {
        assert!(!parse(&format!("[x]({url})")).contains("<a"), "{url}");
        assert!(!parse(&format!("<{url}>")).contains("<a"), "{url}");
        assert!(
            !parse(&format!("[x]\n\n[x]: {url}")).contains("<a"),
            "{url}"
        );
        assert!(!parse(&format!("![x]({url})")).contains("src="), "{url}");
    }
    let html = parse("[x](&#106;avascript:alert(1))");
    assert!(!html.contains("href=\"javascript"), "{html}");
    assert!(parse("[x](ftp://example.com)").contains(r#"href="ftp://example.com""#));

    let options = ParserOptions {
        allowed_schemes: vec!["data".into(), "javascript".into()],
        ..Default::default()
    };
    assert!(parse_to_html("[x](data:text/plain,x)", &options).contains("<a"));
    assert!(!parse_to_html("[x](javascript:x)", &options).contains("<a"));
}

#[test]
fn t84_t85_t87_t88_t93_destinations() {
    for (link, attributes) in [
        ("( /Markdown Link )", r#"href="/Markdown%20Link""#),
        (
            r#"(/Markdown Link "title")"#,
            r#"href="/Markdown%20Link" title="title""#,
        ),
        (r#"(/Say "hello")"#, r#"href="/Say" title="hello""#),
        (r#"(/x "a" "b")"#, r#"href="/x%20%22a%22" title="b""#),
        ("(/Markdown%20Link)", r#"href="/Markdown%20Link""#),
        ("(/p?x=1&y=2)", r#"href="/p?x=1&amp;y=2""#),
    ] {
        assert_eq!(
            inline(&format!("[a]{link}")),
            format!("<a {attributes}>a</a>")
        );
    }
}

#[test]
fn t21_integrity() {
    let html = parse("![a](a.mp4){sha256-abc123==} [b](b.js){sha384-def==}");
    assert!(html.contains(r#"integrity="sha256-abc123==""#), "{html}");
    assert!(
        html.contains(r#"<a href="b.js" integrity="sha384-def==">b</a>"#),
        "{html}"
    );
}

// --- Headings and footnotes -----------------------------------------------------

#[test]
fn t94_t95_t96_t97_t98_heading_ids() {
    assert_eq!(
        parse("# A\n\n## 見出し {#foo}\n\n[a](#foo) [b](#bar)"),
        "<h1 id=\"h1-1\">A</h1>\n<h2 id=\"h-foo\">見出し</h2>\n<p><a href=\"#h-foo\">a</a> <a href=\"#bar\">b</a></p>"
    );
    let html = parse("## 見出し {#見出し}\n\n[a](#見出し)");
    assert!(html.contains("id=\"h-見出し\""), "{html}");
    assert!(
        html.contains("href=\"#h-%E8%A6%8B%E5%87%BA%E3%81%97\""),
        "{html}"
    );
    assert_eq!(
        parse("# 見出し {#foo} {#bar}"),
        "<h1 id=\"h-bar\">見出し {#foo}</h1>"
    );
    assert_eq!(
        parse("## A {#foo}\n## B {#foo}").matches("h-foo").count(),
        2
    );
}

#[test]
fn t89_t90_t91_footnotes() {
    let html = parse("@detail(a){{\nx[^1]\n\n[^1]: **note**\n}}");
    assert!(html.contains(r##"href="#fn-1""##), "{html}");
    assert!(html.contains(r#"<li id="fn-1">"#) && html.contains("<strong>note</strong>"));
    assert_eq!(
        parse("@f(){{\n[^1]: note\n}}\nx[^1]")
            .matches("fn-1")
            .count(),
        0
    );
    assert!(!parse("x[^a b]\n\n[^a b]: note").contains("footnote"));
}

// --- Lists ------------------------------------------------------------------------

#[test]
fn t106_t107_t113_code_after_a_list_item() {
    for source in [
        "- item\n```\n- code\n```",
        "1. item\n  ```\n  - code\n  ```",
    ] {
        let html = parse(source);
        assert_eq!(html.matches("<li>").count(), 1, "{html}");
        assert!(html.contains("- code\n</pre></figure>\n</li>"), "{html}");
    }
}

// --- Colors -------------------------------------------------------------------------

#[test]
fn t116_t118_color_names_come_from_the_palette() {
    let options = ParserOptions {
        colors: vec!["brand".into()],
        ..Default::default()
    };
    assert!(parse_to_html("&color(brand){x};", &options).contains("umd-color-brand"));
    assert_eq!(parse_to_html("&color(red){x};", &options), "<p>x</p>");

    // The default list must match the stylesheet, which is not packaged.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/reference-css/src/palette.scss"
    );
    let Ok(palette) = std::fs::read_to_string(path) else {
        return;
    };
    let mut names: Vec<&str> = palette
        .lines()
        .filter_map(|line| line.strip_prefix('$')?.split_once(':'))
        .map(|(name, _)| name)
        .collect();
    let mut defaults = umd::parser::DEFAULT_COLORS.to_vec();
    names.sort_unstable();
    defaults.sort_unstable();
    assert_eq!(names, defaults);
}
