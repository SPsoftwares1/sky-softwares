fn main() {
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .warnings(true)
        .warnings_into_errors(true)
        .include("omen/include")
        .file("omen/src/engine.cpp")
        .compile("dk_omen_engine");
    println!("cargo:rerun-if-changed=omen/include/omen/engine.hpp");
    println!("cargo:rerun-if-changed=omen/src/engine.cpp");
}
