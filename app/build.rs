fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Soundyh");
        res.set(
            "FileDescription",
            "Soundyh - Zero-Latency Live Keyboard Sampler",
        );
        res.compile()
            .expect("Falha ao embutir o ícone Windows (assets/icon.ico) no executável");
    }
}
