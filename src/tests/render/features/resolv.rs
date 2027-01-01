use crate::render::details::resolv;

#[test]
fn resolv_conf_parser_extracts_search_and_options() {
    let info = resolv::parse(
        "# comment\nsearch example.test local\noptions edns0 rotate\ndomain fallback.test\nnameserver 1.1.1.1\n",
    );
    assert!(info.readable);
    assert_eq!(info.search, vec!["example.test", "fallback.test", "local"]);
    assert_eq!(info.options, vec!["edns0", "rotate"]);
}
