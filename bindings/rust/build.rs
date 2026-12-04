fn main() {
    let src_dir = std::path::Path::new("src");

    let mut c_config = cc::Build::new();
    c_config
        .std("c11")
        .include(src_dir)
        .flag_if_supported("-Wno-unused-parameter");

    #[cfg(target_env = "msvc")]
    c_config.flag("-utf-8");

    // wasm32-unknown-unknown has no libc. tree-sitter-language ships a
    // freestanding header set for it and exports the path as build metadata;
    // the libc functions themselves come from the tree-sitter runtime (0.27+
    // ships its own wasm libc). The C files tree-sitter-language advertises as
    // `wasm-src` are not compiled here: from 0.1.9 they are a hard error, kept
    // only to stop the 0.26 runtime, which compiled them itself.
    if let Ok(wasm_headers) = std::env::var("DEP_TREE_SITTER_LANGUAGE_WASM_HEADERS") {
        c_config.include(wasm_headers);
    }

    let parser_path = src_dir.join("parser.c");
    c_config.file(&parser_path);
    println!("cargo:rerun-if-changed={}", parser_path.to_str().unwrap());

    let scanner_path = src_dir.join("scanner.c");
    if scanner_path.exists() {
        c_config.file(&scanner_path);
        println!("cargo:rerun-if-changed={}", scanner_path.to_str().unwrap());
    }

    c_config.compile("tree-sitter-css");
}
