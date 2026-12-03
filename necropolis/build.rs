fn main() {
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .flag_if_supported("-pthread")
        .warnings(true)
        .warnings_into_errors(true)
        .include("omen/include")
        .file("omen/src/engine.cpp")
        .compile("dk_omen_engine");
    println!("cargo:rustc-link-lib=pthread");
    println!("cargo:rerun-if-changed=omen/include/omen/engine.hpp");
    println!("cargo:rerun-if-changed=omen/src/engine.cpp");
}
